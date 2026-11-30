//! 2-dimensional simplicial complexes (triangle squads) for the HDX upgrade (§7 of the note):
//! Kaufman-Oppenheim coset complexes, triangulated tori and clique complexes of the graphs in
//! `graph.rs`, with link and skeleton spectra and an exact H^1(X; F2) solver.
use crate::graph::parse;
use nalgebra::{DMatrix, SymmetricEigen};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Serialize;
use std::collections::VecDeque;

pub struct Complex {
    pub spec: String,
    pub n: usize,
    /// sorted vertex triples, deduplicated
    pub tri: Vec<[u32; 3]>,
    /// 1-skeleton in CSR form: neighbours of v are nbr[off[v]..off[v+1]], sorted
    pub off: Vec<usize>,
    pub nbr: Vec<u32>,
    /// number of triangles on each skeleton edge (CSR-aligned with `nbr`)
    pub w: Vec<u32>,
    /// triangles through each vertex (CSR)
    pub toff: Vec<usize>,
    pub tv: Vec<u32>,
}

/// `ko:<f>` (q = 2, R = F2[t]/(f), f in binary, highest bit first, deg f in 2..=3),
/// `torus:m`, `clique:<graph spec>`.
pub fn parse_complex(spec: &str) -> Result<Complex, String> {
    let (kind, rest) = spec
        .split_once(':')
        .ok_or(format!("{spec}: expected kind:args"))?;
    let tri = match kind {
        "ko" => ko(u32::from_str_radix(rest, 2).map_err(|e| format!("{spec}: {e}"))?)?,
        "torus" => torus(rest.parse().map_err(|e| format!("{spec}: {e}"))?),
        "clique" => clique(&parse(rest)?.adj),
        "rand3" => {
            let a: Vec<u64> = rest
                .split(':')
                .map(|x| x.parse().map_err(|e| format!("{spec}: {e}")))
                .collect::<Result<_, _>>()?;
            rand3(a[0] as usize, a[1] as usize, a[2])
        }
        k => return Err(format!("unknown complex kind {k}")),
    };
    Ok(build(spec, tri))
}

pub fn build(spec: &str, mut tri: Vec<[u32; 3]>) -> Complex {
    for t in tri.iter_mut() {
        t.sort_unstable();
    }
    tri.sort_unstable();
    tri.dedup();
    // compact labels: only vertices that lie in a squad
    let mut used: Vec<u32> = tri.iter().flatten().copied().collect();
    used.sort_unstable();
    used.dedup();
    for t in tri.iter_mut() {
        for v in t.iter_mut() {
            *v = used.binary_search(v).unwrap() as u32;
        }
    }
    let n = used.len();
    let mut e: Vec<u64> = Vec::with_capacity(tri.len() * 6);
    for t in &tri {
        for (a, b) in [(t[0], t[1]), (t[0], t[2]), (t[1], t[2])] {
            e.push((a as u64) << 32 | b as u64);
            e.push((b as u64) << 32 | a as u64);
        }
    }
    e.sort_unstable();
    let mut off = vec![0usize; n + 1];
    let (mut nbr, mut w) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < e.len() {
        let mut j = i;
        while j < e.len() && e[j] == e[i] {
            j += 1;
        }
        off[(e[i] >> 32) as usize + 1] += 1;
        nbr.push(e[i] as u32);
        w.push((j - i) as u32);
        i = j;
    }
    for v in 0..n {
        off[v + 1] += off[v];
    }
    let mut toff = vec![0usize; n + 1];
    for t in &tri {
        for &v in t {
            toff[v as usize + 1] += 1;
        }
    }
    for v in 0..n {
        toff[v + 1] += toff[v];
    }
    let mut fill = toff.clone();
    let mut tv = vec![0u32; toff[n]];
    for (k, t) in tri.iter().enumerate() {
        for &v in t {
            tv[fill[v as usize]] = k as u32;
            fill[v as usize] += 1;
        }
    }
    Complex {
        spec: spec.to_string(),
        n,
        tri,
        off,
        nbr,
        w,
        toff,
        tv,
    }
}

impl Complex {
    pub fn edges(&self) -> usize {
        self.nbr.len() / 2
    }
    pub fn nbrs(&self, v: usize) -> &[u32] {
        &self.nbr[self.off[v]..self.off[v + 1]]
    }
    /// CSR position of the directed edge (u, v)
    pub fn pos(&self, u: u32, v: u32) -> usize {
        self.off[u as usize] + self.nbrs(u as usize).binary_search(&v).expect("edge")
    }
    /// undirected edge id = CSR position of (min, max)
    pub fn eid(&self, u: u32, v: u32) -> usize {
        self.pos(u.min(v), u.max(v))
    }
    pub fn tris(&self, v: usize) -> &[u32] {
        &self.tv[self.toff[v]..self.toff[v + 1]]
    }
    pub fn tri_edges(&self, t: &[u32; 3]) -> [usize; 3] {
        [
            self.eid(t[0], t[1]),
            self.eid(t[0], t[2]),
            self.eid(t[1], t[2]),
        ]
    }
}

// ---------- constructions ----------

/// m x m triangulated torus (6-regular, links are hexagons, H^1(F2) = F2^2).
pub fn torus(m: usize) -> Vec<[u32; 3]> {
    let id = |i: usize, j: usize| ((i % m) * m + j % m) as u32;
    let mut t = vec![];
    for i in 0..m {
        for j in 0..m {
            t.push([id(i, j), id(i + 1, j), id(i, j + 1)]);
            t.push([id(i + 1, j), id(i, j + 1), id(i + 1, j + 1)]);
        }
    }
    t
}

/// Triangles of a graph (its clique 2-complex). Isolated edges are dropped by `build`.
/// `k` rounds of random partition of `n` agents into squads of three (the unstructured baseline).
pub fn rand3(n: usize, k: usize, seed: u64) -> Vec<[u32; 3]> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut v: Vec<u32> = (0..(n - n % 3) as u32).collect();
    let mut out = Vec::new();
    for _ in 0..k {
        v.shuffle(&mut rng);
        for t in v.chunks(3) {
            let mut t = [t[0], t[1], t[2]];
            t.sort_unstable();
            out.push(t);
        }
    }
    out
}

pub fn clique(adj: &[Vec<usize>]) -> Vec<[u32; 3]> {
    let s: Vec<Vec<usize>> = adj
        .iter()
        .enumerate()
        .map(|(u, vs)| {
            let mut v: Vec<usize> = vs.iter().copied().filter(|&x| x > u).collect();
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();
    let mut t = vec![];
    for (u, vs) in s.iter().enumerate() {
        for (a, &v) in vs.iter().enumerate() {
            for &x in &vs[a + 1..] {
                if s[v].binary_search(&x).is_ok() {
                    t.push([u as u32, v as u32, x as u32]);
                }
            }
        }
    }
    t
}

/// Kaufman-Oppenheim coset complex X(G; K0, K1, K2) for G = EL_3(F2[t]/(f)) and
/// K_i = < e_{j,j+1}(a + b t) : j != i (indices mod 3) >. Vertices are cosets g K_i; every
/// g in G gives the triangle {g K0, g K1, g K2} (G acts simply transitively on triangles).
pub fn ko(f: u32) -> Result<Vec<[u32; 3]>, String> {
    let s = 31 - f.leading_zeros();
    if !(2..=3).contains(&s) {
        return Err(format!("ko: need deg f in 2..=3, got {s}"));
    }
    let r = 1u32 << s;
    let mut mt = vec![0u32; (r * r) as usize];
    for a in 0..r {
        for b in 0..r {
            let mut p = 0u32;
            for k in 0..s {
                if b >> k & 1 == 1 {
                    p ^= a << k;
                }
            }
            for k in (s..2 * s).rev() {
                if p >> k & 1 == 1 {
                    p ^= f << (k - s);
                }
            }
            mt[(a * r + b) as usize] = p;
        }
    }
    let mask = r - 1;
    let get = |m: u32, i: usize, j: usize| m >> ((3 * i + j) as u32 * s) & mask;
    // right-multiply by e_{ij}(c): column j += column i * c
    let op = |m: u32, i: usize, j: usize, c: u32| -> u32 {
        let mut m = m;
        for k in 0..3 {
            let add = mt[(get(m, k, i) * r + c) as usize];
            m ^= add << ((3 * k + j) as u32 * s);
        }
        m
    };
    let id: u32 = (0..3).map(|k| 1u32 << ((4 * k) as u32 * s)).sum();
    let bits = 9 * s;
    let words = (1usize << bits).div_ceil(64);
    let mut seen = vec![0u64; words];
    let mark = |seen: &mut Vec<u64>, m: u32| -> bool {
        let (w, b) = ((m >> 6) as usize, m & 63);
        let new = seen[w] >> b & 1 == 0;
        seen[w] |= 1 << b;
        new
    };
    let gens: Vec<(usize, usize, u32)> = (0..3)
        .flat_map(|i| {
            (0..3)
                .filter(move |&j| j != i)
                .flat_map(move |j| [(i, j, 1), (i, j, 2)])
        })
        .collect();
    let mut elems = vec![id];
    mark(&mut seen, id);
    let mut head = 0;
    while head < elems.len() {
        let g = elems[head];
        head += 1;
        for &(i, j, c) in &gens {
            let h = op(g, i, j, c);
            if mark(&mut seen, h) {
                elems.push(h);
            }
        }
    }
    let mut rank = vec![0u32; words + 1];
    for w in 0..words {
        rank[w + 1] = rank[w] + seen[w].count_ones();
    }
    let idx = |m: u32| -> usize {
        rank[(m >> 6) as usize] as usize
            + (seen[(m >> 6) as usize] & ((1u64 << (m & 63)) - 1)).count_ones() as usize
    };
    let mut sorted = elems;
    sorted.sort_unstable();
    let order = sorted.len();
    let mut labels: Vec<Vec<u32>> = vec![];
    let mut base = 0u32;
    for i in 0..3 {
        let kg: Vec<(usize, usize, u32)> = (0..3)
            .filter(|&j| j != i)
            .flat_map(|j| [(j, (j + 1) % 3, 1), (j, (j + 1) % 3, 2)])
            .collect();
        let mut lab = vec![u32::MAX; order];
        let mut next = 0u32;
        let mut q = VecDeque::new();
        for start in 0..order {
            if lab[start] != u32::MAX {
                continue;
            }
            lab[start] = next;
            q.push_back(start);
            while let Some(x) = q.pop_front() {
                for &(a, b, c) in &kg {
                    let y = idx(op(sorted[x], a, b, c));
                    if lab[y] == u32::MAX {
                        lab[y] = next;
                        q.push_back(y);
                    }
                }
            }
            next += 1;
        }
        lab.iter_mut().for_each(|l| *l += base);
        base += next;
        labels.push(lab);
    }
    Ok((0..order)
        .map(|g| [labels[0][g], labels[1][g], labels[2][g]])
        .collect())
}

// ---------- spectra ----------

/// Second-largest and smallest eigenvalue of the walk D^-1 W on a weighted graph given by
/// (n, neighbours, weights), via Lanczos with full reorthogonalisation against sqrt(deg).
pub fn walk_extremes(
    n: usize,
    adj: &dyn Fn(usize, &mut dyn FnMut(usize, f64)),
    iters: usize,
    seed: u64,
) -> (f64, f64) {
    let mut deg = vec![0.0; n];
    for (u, d) in deg.iter_mut().enumerate() {
        adj(u, &mut |_, w| *d += w);
    }
    let sq: Vec<f64> = deg.iter().map(|d: &f64| d.sqrt()).collect();
    let norm = |x: &[f64]| x.iter().map(|a| a * a).sum::<f64>().sqrt();
    let mut top: Vec<f64> = sq.clone();
    let tn = norm(&top);
    top.iter_mut().for_each(|x| *x /= tn);
    let apply = |x: &[f64], y: &mut [f64]| {
        for u in 0..n {
            let mut acc = 0.0;
            adj(u, &mut |v, w| acc += w * x[v] / sq[v]);
            y[u] = acc / sq[u];
        }
    };
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut q: Vec<Vec<f64>> = vec![];
    let mut v: Vec<f64> = (0..n).map(|_| rng.gen::<f64>() - 0.5).collect();
    let (mut alpha, mut beta) = (vec![], vec![]);
    let k = iters.min(n.saturating_sub(1)).max(1);
    for _ in 0..k {
        for b in std::iter::once(&top).chain(q.iter()) {
            let d: f64 = b.iter().zip(&v).map(|(a, c)| a * c).sum();
            v.iter_mut().zip(b).for_each(|(c, a)| *c -= d * a);
        }
        let nv = norm(&v);
        if nv < 1e-10 {
            break;
        }
        if !q.is_empty() {
            beta.push(nv);
        }
        v.iter_mut().for_each(|x| *x /= nv);
        q.push(v.clone());
        let mut y = vec![0.0; n];
        apply(&v, &mut y);
        alpha.push(y.iter().zip(&v).map(|(a, c)| a * c).sum::<f64>());
        v = y;
    }
    let m = alpha.len();
    let t = DMatrix::from_fn(m, m, |i, j| {
        if i == j {
            alpha[i]
        } else if i + 1 == j {
            beta[i]
        } else if j + 1 == i {
            beta[j]
        } else {
            0.0
        }
    });
    let ev = t.symmetric_eigenvalues();
    (ev.max(), ev.min())
}

fn dense_walk(nodes: usize, edges: &[(usize, usize)]) -> (Vec<f64>, DMatrix<f64>) {
    let mut a = DMatrix::<f64>::zeros(nodes, nodes);
    for &(x, y) in edges {
        a[(x, y)] += 1.0;
        a[(y, x)] += 1.0;
    }
    let d: Vec<f64> = (0..nodes).map(|i| a.row(i).sum().max(1e-12)).collect();
    let s = DMatrix::from_fn(nodes, nodes, |i, j| a[(i, j)] / (d[i] * d[j]).sqrt());
    let e = SymmetricEigen::new(s);
    let mut order: Vec<usize> = (0..nodes).collect();
    order.sort_by(|&i, &j| e.eigenvalues[j].partial_cmp(&e.eigenvalues[i]).unwrap());
    let vals = order.iter().map(|&i| e.eigenvalues[i]).collect();
    let vecs = DMatrix::from_fn(nodes, nodes, |r, c| {
        e.eigenvectors[(r, order[c])] / d[r].sqrt()
    });
    (vals, vecs)
}

/// Link of v: vertices = neighbours of v, edges = triangles through v. Returns the walk
/// eigenvalues (descending) and the number of link components.
pub fn link(c: &Complex, v: usize) -> (Vec<f64>, usize) {
    let nb = c.nbrs(v);
    let at = |x: u32| nb.binary_search(&x).unwrap();
    let edges: Vec<(usize, usize)> = c
        .tris(v)
        .iter()
        .map(|&t| {
            let o: Vec<u32> = c.tri[t as usize]
                .iter()
                .copied()
                .filter(|&x| x as usize != v)
                .collect();
            (at(o[0]), at(o[1]))
        })
        .collect();
    let (vals, _) = dense_walk(nb.len(), &edges);
    let comps = vals.iter().filter(|&&x| x > 1.0 - 1e-9).count();
    (vals, comps)
}

// ---------- cohomology ----------
/// Dense peeling stores up to one `free`-bit row per edge; past this many bytes `h1` gives up
/// (returns `None`) instead of exhausting memory, as on ko:1000.
const H1_MEM_BUDGET: u64 = 4 << 30;

/// dim H^1(X; F2) by gauge-fixed propagation: cocycles vanishing on a BFS spanning tree
/// represent H^1 exactly; triangle constraints are propagated, a fresh free variable is
/// introduced whenever propagation stalls, and the leftover linear constraints on the free
/// variables are eliminated at the end (sparse bitset Gaussian elimination, no size cap).
/// Returns (dim, one nontrivial cocycle if dim > 0).
pub fn h1(c: &Complex) -> Option<(usize, Option<Vec<bool>>)> {
    let ne = c.nbr.len();
    let mut val: Vec<Vec<u64>> = vec![vec![]; ne];
    let mut known = vec![false; ne];
    let mut seen = vec![false; c.n];
    let mut q = VecDeque::new();
    let mut work: Vec<u32> = vec![];
    for s in 0..c.n {
        if seen[s] {
            continue;
        }
        seen[s] = true;
        q.push_back(s);
        while let Some(u) = q.pop_front() {
            for &v in c.nbrs(u) {
                if !seen[v as usize] {
                    seen[v as usize] = true;
                    let e = c.eid(u as u32, v);
                    known[e] = true;
                    work.extend_from_slice(c.tris(v as usize));
                    q.push_back(v as usize);
                }
            }
        }
    }
    let mut free = 0usize;
    let mut cursor = 0usize;
    loop {
        while let Some(t) = work.pop() {
            let es = c.tri_edges(&c.tri[t as usize]);
            let unk: Vec<usize> = es.iter().copied().filter(|&e| !known[e]).collect();
            if unk.len() == 1 {
                let mut x = vec![];
                for &e in es.iter().filter(|&&e| known[e]) {
                    xor_into(&mut x, &val[e]);
                }
                trim(&mut x);
                val[unk[0]] = x;
                known[unk[0]] = true;
                let (a, b) = (upper_src(c, unk[0]), c.nbr[unk[0]]);
                let (ta, tb) = (c.tris(a as usize), c.tris(b as usize));
                let (mut i, mut j) = (0, 0);
                while i < ta.len() && j < tb.len() {
                    match ta[i].cmp(&tb[j]) {
                        std::cmp::Ordering::Less => i += 1,
                        std::cmp::Ordering::Greater => j += 1,
                        std::cmp::Ordering::Equal => {
                            work.push(ta[i]);
                            i += 1;
                            j += 1;
                        }
                    }
                }
            }
        }
        while cursor < ne && (known[cursor] || c.nbr[cursor] < upper_src(c, cursor)) {
            cursor += 1;
        }
        if cursor == ne {
            break;
        }
        // rows are kept for one direction of each edge only
        if (free / 64 + 1) as u64 * 8 * (ne as u64 / 2) > H1_MEM_BUDGET {
            return None;
        }
        let mut x = vec![0u64; free / 64 + 1];
        x[free / 64] = 1u64 << (free % 64);
        val[cursor] = x;
        known[cursor] = true;
        free += 1;
        let u = upper_src(c, cursor);
        let v = c.nbr[cursor];
        work.extend(
            c.tris(u as usize)
                .iter()
                .filter(|t| c.tri[**t as usize].contains(&v)),
        );
    }
    // echelon basis keyed by pivot (highest set bit)
    let mut basis: std::collections::BTreeMap<usize, Vec<u64>> = Default::default();
    for t in &c.tri {
        let es = c.tri_edges(t);
        let mut x = val[es[0]].clone();
        xor_into(&mut x, &val[es[1]]);
        xor_into(&mut x, &val[es[2]]);
        trim(&mut x);
        while let Some(p) = top(&x) {
            match basis.get(&p) {
                Some(b) => {
                    xor_into(&mut x, b);
                    trim(&mut x);
                }
                None => {
                    basis.insert(p, x);
                    break;
                }
            }
        }
    }
    let dim = free - basis.len();
    if dim == 0 {
        return Some((0, None));
    }
    // a nonzero free-variable assignment in the kernel: set one non-pivot bit, then
    // back-substitute pivots from the lowest up (row p has no bits above p)
    let fv = (0..free).find(|p| !basis.contains_key(p)).unwrap();
    let mut x = vec![0u64; free / 64 + 1];
    x[fv / 64] |= 1u64 << (fv % 64);
    for (&p, b) in &basis {
        if dot(b, &x) {
            x[p / 64] ^= 1u64 << (p % 64);
        }
    }
    let z: Vec<bool> = (0..ne).map(|e| dot(&val[e], &x)).collect();
    Some((dim, Some(z)))
}

fn xor_into(x: &mut Vec<u64>, y: &[u64]) {
    if x.len() < y.len() {
        x.resize(y.len(), 0);
    }
    for (a, b) in x.iter_mut().zip(y) {
        *a ^= b;
    }
}

fn trim(x: &mut Vec<u64>) {
    while x.last() == Some(&0) {
        x.pop();
    }
}

fn top(x: &[u64]) -> Option<usize> {
    let w = x.iter().rposition(|&w| w != 0)?;
    Some(w * 64 + 63 - x[w].leading_zeros() as usize)
}

fn dot(a: &[u64], b: &[u64]) -> bool {
    a.iter().zip(b).fold(0u32, |s, (x, y)| s + (x & y).count_ones()) % 2 == 1
}

/// source vertex of CSR position e
fn upper_src(c: &Complex, e: usize) -> u32 {
    (c.off.partition_point(|&o| o <= e) - 1) as u32
}

// ---------- squad audits ----------

/// Per-vertex "squad split": the squads (triangles) through v form a graph by sharing an
/// edge at v. If the squads on one side of its Fiedler cut misreport v, the edge-agreement
/// audit (pick an edge, two squads on it, compare) rejects at rate `rej`, while the report
/// is wrong for a `dist` fraction of the reports on v. Returns min over sampled v of
/// rej / dist (a soundness ratio; 0 means a corruption no audit sees).
pub fn split_soundness(c: &Complex, samples: usize, seed: u64) -> f64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut vs: Vec<usize> = (0..c.n).collect();
    vs.shuffle(&mut rng);
    vs.truncate(samples);
    let mut worst = f64::INFINITY;
    for v in vs {
        let ts = c.tris(v);
        if ts.len() < 2 {
            continue;
        }
        // squad graph at v: two squads adjacent iff they share an edge (v, w)
        let mut by_w: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
        for (k, &t) in ts.iter().enumerate() {
            for &w in &c.tri[t as usize] {
                if w as usize != v {
                    by_w.entry(w).or_default().push(k);
                }
            }
        }
        let mut edges = vec![];
        for g in by_w.values() {
            for a in 0..g.len() {
                for b in a + 1..g.len() {
                    edges.push((g[a], g[b]));
                }
            }
        }
        let (_, vecs) = dense_walk(ts.len(), &edges);
        // sweep the Fiedler vector for the best (lowest-ratio) cut
        let mut ord: Vec<usize> = (0..ts.len()).collect();
        ord.sort_by(|&a, &b| vecs[(a, 1)].partial_cmp(&vecs[(b, 1)]).unwrap());
        let tot_pairs = edges.len() as f64;
        let mut side = vec![false; ts.len()];
        for (k, &x) in ord.iter().enumerate().take(ts.len() - 1) {
            side[x] = true;
            let small = (k + 1).min(ts.len() - k - 1) as f64 / ts.len() as f64;
            let cross = edges.iter().filter(|&&(a, b)| side[a] != side[b]).count() as f64;
            worst = worst.min((cross / tot_pairs) / small);
        }
    }
    worst
}

/// Edge-parity audit on a Z2 relation f: E -> F2 (e.g. "agents u, w agree"): pick a random
/// squad and check f(uv) + f(vw) + f(wu) = 0. Returns the rejection rate.
pub fn parity_reject(c: &Complex, f: &[bool]) -> f64 {
    let bad = c
        .tri
        .iter()
        .filter(|t| c.tri_edges(t).iter().filter(|&&e| f[e]).count() % 2 == 1)
        .count();
    bad as f64 / c.tri.len() as f64
}

/// Greedy upper bound on min_g |f + delta g| (flip vertices while it lowers the count).
pub fn dist_to_coboundary(c: &Complex, f: &[bool]) -> usize {
    let mut f = f.to_vec();
    loop {
        let mut improved = false;
        for v in 0..c.n {
            let ones = c.nbrs(v).iter().filter(|&&w| f[c.eid(v as u32, w)]).count();
            if 2 * ones > c.nbrs(v).len() {
                for &w in c.nbrs(v) {
                    let e = c.eid(v as u32, w);
                    f[e] = !f[e];
                }
                improved = true;
            }
        }
        if !improved {
            break;
        }
    }
    (0..f.len())
        .filter(|&e| f[e] && (c.nbr[e] > upper_src(c, e)))
        .count()
}

#[derive(Serialize)]
pub struct Report {
    pub spec: String,
    pub n: usize,
    pub edges: usize,
    pub squads: usize,
    pub deg_max: usize,
    pub squads_per_agent: usize,
    pub squads_per_edge: (u32, u32),
    /// every vertex and edge lies in a squad and every link is connected
    pub pure: bool,
    /// max over sampled vertices of the second link walk eigenvalue (one-sided local expansion)
    pub link_l2: f64,
    /// Oppenheim trickling-down bound on the skeleton, if link_l2 < 1/2
    pub trickle: Option<f64>,
    /// second-largest and smallest eigenvalue of the squad-weighted skeleton walk
    pub skel_l2: f64,
    pub skel_lmin: f64,
    pub h1: Option<usize>,
    /// min soundness ratio of the per-vertex squad-split corruption
    pub split: f64,
    /// rejection of a nontrivial H^1 class (0 by construction) and its greedy distance to B^1
    pub seam: Option<(f64, usize)>,
}

pub fn report(c: &Complex, samples: usize, seed: u64) -> Report {
    if c.tri.is_empty() {
        return Report {
            spec: c.spec.clone(),
            n: 0,
            edges: 0,
            squads: 0,
            deg_max: 0,
            squads_per_agent: 0,
            squads_per_edge: (0, 0),
            pure: false,
            link_l2: 1.0,
            trickle: None,
            skel_l2: 1.0,
            skel_lmin: -1.0,
            h1: None,
            split: 0.0,
            seam: None,
        };
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut vs: Vec<usize> = (0..c.n).collect();
    vs.shuffle(&mut rng);
    vs.truncate(samples);
    let mut link_l2: f64 = 0.0;
    let mut pure = c.toff.windows(2).all(|w| w[1] > w[0]) && c.w.iter().all(|&x| x > 0);
    for &v in &vs {
        let (vals, comps) = link(c, v);
        pure &= comps == 1;
        link_l2 = link_l2.max(*vals.get(1).unwrap_or(&1.0));
    }
    let adj = |u: usize, f: &mut dyn FnMut(usize, f64)| {
        for p in c.off[u]..c.off[u + 1] {
            f(c.nbr[p] as usize, c.w[p] as f64);
        }
    };
    let (skel_l2, skel_lmin) = walk_extremes(c.n, &adj, 120, seed);
    let h = h1(c);
    let seam = h
        .as_ref()
        .and_then(|(_, z)| z.as_ref())
        .map(|z| (parity_reject(c, z), dist_to_coboundary(c, z)));
    Report {
        spec: c.spec.clone(),
        n: c.n,
        edges: c.edges(),
        squads: c.tri.len(),
        deg_max: (0..c.n).map(|v| c.nbrs(v).len()).max().unwrap_or(0),
        squads_per_agent: (0..c.n).map(|v| c.tris(v).len()).max().unwrap_or(0),
        squads_per_edge: (
            *c.w.iter().min().unwrap_or(&0),
            *c.w.iter().max().unwrap_or(&0),
        ),
        pure,
        link_l2,
        trickle: (link_l2 < 0.5).then(|| link_l2 / (1.0 - link_l2)),
        skel_l2,
        skel_lmin,
        h1: h.map(|x| x.0),
        split: split_soundness(c, samples.min(64), seed),
        seam,
    }
}

/// Squads sharing an edge with squad `t`.
pub fn squad_nbrs(c: &Complex, t: usize, out: &mut Vec<u32>) {
    out.clear();
    let [a, b, d] = c.tri[t];
    for (x, y) in [(a, b), (a, d), (b, d)] {
        for &u in c.tris(x as usize) {
            if u as usize != t && c.tri[u as usize].contains(&y) {
                out.push(u);
            }
        }
    }
}

/// Planted-coalition audit. A coalition is a connected ball of squads (BFS over shared edges)
/// whose members all report a consistent but wrong view. The auditor samples a uniformly random
/// pair of squads sharing an edge and rejects iff exactly one is in the coalition.
/// Returns, for each coalition size `frac` (fraction of squads), the least exact rejection
/// probability over `seeds` ball centres, divided by `frac`. Since `frac` upper-bounds the
/// distance to a consistent assignment, this lower-bounds rej/dist for that coalition.
pub fn audit(c: &Complex, fracs: &[f64], seeds: u64) -> Vec<f64> {
    let nt = c.tri.len();
    let pairs: f64 = (0..c.nbr.len())
        .filter(|&e| c.nbr[e] > upper_src(c, e))
        .map(|e| (c.w[e] as f64) * (c.w[e] as f64 - 1.0) / 2.0)
        .sum();
    let mut best = vec![f64::INFINITY; fracs.len()];
    if pairs == 0.0 {
        return vec![0.0; fracs.len()];
    }
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let mut buf = Vec::new();
    for _ in 0..seeds {
        let mut seen = vec![false; nt];
        let mut order: Vec<u32> = Vec::with_capacity(nt);
        let mut head = 0;
        let mut start = rng.gen_range(0..nt);
        let mut ins = vec![0u32; c.nbr.len()];
        let mut cross: i64 = 0;
        let mut fi = 0;
        while fi < fracs.len() {
            if head == order.len() {
                while seen[start] {
                    start = (start + 1) % nt;
                }
                seen[start] = true;
                order.push(start as u32);
            }
            let t = order[head] as usize;
            head += 1;
            for e in c.tri_edges(&c.tri[t]) {
                // adding t to the coalition: pairs (t, inside) stop crossing, (t, outside) start
                let (i, w) = (ins[e] as i64, c.w[e] as i64);
                cross += (w - 1 - i) - i;
                ins[e] += 1;
            }
            squad_nbrs(c, t, &mut buf);
            for &u in &buf {
                if !seen[u as usize] {
                    seen[u as usize] = true;
                    order.push(u);
                }
            }
            while fi < fracs.len() && head as f64 >= fracs[fi] * nt as f64 {
                best[fi] = best[fi].min(cross as f64 / pairs / (head as f64 / nt as f64));
                fi += 1;
            }
        }
    }
    best
}
