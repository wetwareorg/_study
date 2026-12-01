//! ICE for Gödel machines on the 🦋 graph (note §10): a gate that a walker passes only by
//! proving, in zero knowledge, that it holds a proper 3-colouring of the gate's lock graph.
//! Two isolated provers (one Gödel machine split in two) and BGKW commitments make soundness and
//! zero knowledge information-theoretic: no hash, no one-way function, so ASSUME P == NP leaves
//! them standing. The Lean package `../ice` proves the round lemmas and re-checks every transcript
//! this module writes; `Desc::judge` can ask its `ice-verify bound` for the adoption verdict.
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Write;

/// colour c ∈ {0, 1, 2} as committed bits (lo, hi); (1, 1) is not a colour
pub fn enc(c: u8) -> [bool; 2] {
    [c % 2 == 1, c / 2 == 1]
}
pub fn dec(b: [bool; 2]) -> Option<u8> {
    match b {
        [false, false] => Some(0),
        [true, false] => Some(1),
        [false, true] => Some(2),
        _ => None,
    }
}

pub fn width_mask(k: u32) -> u64 {
    if k >= 64 { u64::MAX } else { (1u64 << k) - 1 }
}
/// BGKW: c = w ⊕ (b · r)
pub fn commit(w: u64, r: u64, b: bool) -> u64 {
    w ^ if b { r } else { 0 }
}
pub fn opens(c: u64, r: u64, b: bool, w: u64) -> bool {
    c == commit(w, r, b)
}

#[derive(Clone, Debug)]
pub struct Lock {
    pub n: usize,
    pub edges: Vec<(usize, usize)>,
    pub key: Vec<u8>,
}

impl Lock {
    /// `m` distinct edges drawn uniformly among the bichromatic pairs of a balanced planted 3-colouring
    pub fn planted(n: usize, m: usize, seed: u64) -> Lock {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut key: Vec<u8> = (0..n).map(|i| (i % 3) as u8).collect();
        key.shuffle(&mut rng);
        let mut pairs: Vec<(usize, usize)> = (0..n).flat_map(|u| (u + 1..n).map(move |v| (u, v))).filter(|&(u, v)| key[u] != key[v]).collect();
        assert!(m <= pairs.len(), "lock: m = {m} > {} bichromatic pairs", pairs.len());
        pairs.shuffle(&mut rng);
        let mut edges = pairs[..m].to_vec();
        edges.sort();
        Lock { n, edges, key }
    }
    pub fn degrees(&self) -> Vec<u64> {
        let mut d = vec![0u64; self.n];
        for &(u, v) in &self.edges {
            d[u] += 1;
            d[v] += 1;
        }
        d
    }
    /// pairs of openings of one committed bit through two different edges (2 bits per vertex)
    pub fn q(&self) -> u64 {
        self.degrees().iter().map(|&x| x * x.saturating_sub(1)).sum()
    }
    pub fn conflicts(&self, col: &[u8]) -> usize {
        self.edges.iter().filter(|&&(u, v)| col[u] == col[v]).count()
    }
    /// the key with one vertex recoloured, choosing the recolouring with the fewest (≥ 1) conflicts
    pub fn near_key(&self) -> Vec<u8> {
        let mut nb = vec![vec![]; self.n];
        for &(u, v) in &self.edges {
            nb[u].push(v);
            nb[v].push(u);
        }
        let mut best = (usize::MAX, 0, 0u8);
        for v in 0..self.n {
            for c in 0..3u8 {
                let k = nb[v].iter().filter(|&&w| self.key[w] == c).count();
                if c != self.key[v] && k >= 1 && k < best.0 {
                    best = (k, v, c);
                }
            }
        }
        let mut col = self.key.clone();
        col[best.1] = best.2;
        col
    }
}

/// a gate description: `m` lock edges, `q` opening pairs, `k`-bit commitments, `r` rounds, target error 2^-s
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Desc {
    pub m: u64,
    pub q: u64,
    pub k: u32,
    pub r: u64,
    pub s: u32,
}

impl Desc {
    /// log₂ of the per-round pass bound (m − 1)/m + q·2⁻ᵏ (see `Ice.Engine`)
    fn log2_pass(&self) -> f64 {
        let x = 1.0 / self.m as f64 - self.q as f64 * 2f64.powi(-(self.k as i32));
        if x <= 0.0 { f64::INFINITY } else { (-x).ln_1p() / std::f64::consts::LN_2 }
    }
    /// the f64 version of `Ice.boundOk`
    pub fn bound_ok(&self) -> bool {
        let l = self.log2_pass();
        self.m >= 1 && l < 0.0 && self.r as f64 * l + self.s as f64 <= 0.0
    }
    /// smallest r the f64 bound accepts (plus one round of margin for the exact check)
    pub fn rounds_for(m: u64, q: u64, k: u32, s: u32) -> Option<u64> {
        let d = Desc { m, q, k, r: 0, s };
        let l = d.log2_pass();
        if l >= 0.0 { None } else { Some((s as f64 / -l).ceil() as u64 + 1) }
    }
    pub fn bound(&self) -> f64 {
        (self.r as f64 * self.log2_pass()).exp2().min(1.0)
    }
    /// adoption verdict: Lean's exact `ice-verify bound` when given, else the f64 check
    pub fn judge(&self, lean: Option<&str>) -> bool {
        match lean {
            Some(exe) => {
                let o = std::process::Command::new(exe).args(["bound", &self.m.to_string(), &self.q.to_string(), &self.k.to_string(), &self.r.to_string(), &self.s.to_string()]).output().expect("ice-verify");
                String::from_utf8_lossy(&o.stdout).trim() == "1"
            }
            None => self.bound_ok(),
        }
    }
    /// bits sent per gate pass: P₁ commits 2n bits of k, V sends 2n challenges, P₂ opens 4 (bit + pad)
    pub fn bits(&self, n: usize) -> u64 {
        self.r * (2 * n as u64 * 2 * self.k as u64 + 4 * (1 + self.k as u64) + 64)
    }
}

/// the Gödel machine's two provers
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Prover {
    /// holds the key
    Honest,
    /// no key: a uniform colouring
    Keyless,
    /// the key with one vertex recoloured (fewest conflicts): the hardest bound cheater
    Near,
    /// `near`, and on a conflict edge P₂ re-opens one endpoint, guessing the pads (no access to r)
    Equivocate,
    /// `equivocate`, but P₂ hears r from P₁: the provers communicate
    Collude,
}

pub struct RoundLog {
    pub e: usize,
    pub c: [u64; 4],
    pub r: [u64; 4],
    pub w: [u64; 4],
    pub b: [bool; 4],
    pub ok: bool,
}

/// One gate pass. `pv` is the provers' shared randomness, `vv` the verifier's (never shared).
/// `zk = false` drops the permutation (the non-ZK baseline of E3).
pub fn gate(lock: &Lock, d: &Desc, prover: Prover, zk: bool, pv: &mut ChaCha8Rng, vv: &mut ChaCha8Rng, mut log: Option<&mut dyn FnMut(&RoundLog, &[u8])>) -> (bool, u64) {
    let mask = width_mask(d.k);
    let base: Vec<u8> = match prover {
        Prover::Honest => lock.key.clone(),
        Prover::Keyless => (0..lock.n).map(|_| pv.gen_range(0..3u8)).collect(),
        _ => lock.near_key(),
    };
    let nb = 2 * lock.n;
    let (mut w, mut r, mut c) = (vec![0u64; nb], vec![0u64; nb], vec![0u64; nb]);
    for round in 0..d.r {
        let mut perm = [0u8, 1, 2];
        if zk {
            perm.shuffle(pv);
        }
        let col: Vec<u8> = base.iter().map(|&x| perm[x as usize]).collect();
        // P₁: sees the challenges, commits every bit of π ∘ col
        for i in 0..nb {
            w[i] = pv.gen::<u64>() & mask;
            r[i] = vv.gen::<u64>() & mask;
            c[i] = commit(w[i], r[i], enc(col[i / 2])[i % 2]);
        }
        // V: a uniform edge; P₂ (sees only the edge) opens its endpoints
        let e = vv.gen_range(0..lock.edges.len());
        let (u, v) = lock.edges[e];
        let idx = [2 * u, 2 * u + 1, 2 * v, 2 * v + 1];
        let mut bits = [enc(col[u])[0], enc(col[u])[1], enc(col[v])[0], enc(col[v])[1]];
        let mut pads = idx.map(|i| w[i]);
        if col[u] == col[v] && matches!(prover, Prover::Equivocate | Prover::Collude) {
            // re-open v to the colour ≠ col[u] that flips the fewest bits
            let target = (0..3u8).filter(|&x| x != col[u]).min_by_key(|&x| (enc(x)[0] != enc(col[v])[0]) as u8 + (enc(x)[1] != enc(col[v])[1]) as u8).unwrap();
            for j in 0..2 {
                if enc(target)[j] != bits[2 + j] {
                    bits[2 + j] = enc(target)[j];
                    pads[2 + j] = match prover {
                        Prover::Collude => w[idx[2 + j]] ^ r[idx[2 + j]],
                        _ => pv.gen::<u64>() & mask,
                    };
                }
            }
        }
        let cs = idx.map(|i| c[i]);
        let rs = idx.map(|i| r[i]);
        let opened = (0..4).all(|j| opens(cs[j], rs[j], bits[j], pads[j]));
        let ok = opened && matches!((dec([bits[0], bits[1]]), dec([bits[2], bits[3]])), (Some(x), Some(y)) if x != y);
        if let Some(f) = log.as_mut() {
            f(&RoundLog { e, c: cs, r: rs, w: pads, b: bits, ok }, &col);
        }
        if !ok {
            return (false, round + 1);
        }
    }
    (true, d.r)
}

/// A gate pass with its Lean-checkable transcript appended to `out`.
pub fn gate_logged(id: &str, lock: &Lock, d: &Desc, prover: Prover, pv: &mut ChaCha8Rng, vv: &mut ChaCha8Rng, out: &mut Vec<u8>) -> (bool, u64) {
    writeln!(out, "gate {id} {} {} {} {} {}", d.m, d.q, d.k, d.r, d.s).unwrap();
    for &(u, v) in &lock.edges {
        writeln!(out, "edge {u} {v}").unwrap();
    }
    let mut lines = Vec::new();
    let mut f = |x: &RoundLog, _: &[u8]| {
        let (u, v) = lock.edges[x.e];
        let j = |a: &[u64; 4]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
        let b = x.b.iter().map(|&b| (b as u8).to_string()).collect::<Vec<_>>().join(" ");
        lines.push(format!("round {} {u} {v} {} {} {} {b} {}", x.e, j(&x.c), j(&x.r), j(&x.w), x.ok as u8));
    };
    let res = gate(lock, d, prover, true, pv, vv, Some(&mut f));
    for l in lines {
        writeln!(out, "{l}").unwrap();
    }
    writeln!(out, "verdict {} {}", res.0 as u8, res.1).unwrap();
    res
}

/// E3: what a curious verifier learns from `rounds` honest rounds. Returns
/// (I(opened colour; key colour) in bits per opening, I(same opened; same key) in bits for
/// openings of two different vertices in different rounds, TV distance of the opened ordered
/// pair from the simulator's uniform distinct pair).
pub fn leakage(lock: &Lock, zk: bool, rounds: u64, seed: u64) -> (f64, f64, f64) {
    let d = Desc { m: lock.edges.len() as u64, q: lock.q(), k: 64, r: rounds, s: 0 };
    let mut pv = ChaCha8Rng::seed_from_u64(seed);
    let mut vv = ChaCha8Rng::seed_from_u64(seed ^ 0x5eed);
    let mut joint = [[0f64; 3]; 3];
    let mut pairs = [[0f64; 6]; 1];
    let mut seen: Vec<(usize, u8)> = vec![];
    let mut f = |x: &RoundLog, _: &[u8]| {
        let (u, v) = lock.edges[x.e];
        let a = dec([x.b[0], x.b[1]]).unwrap();
        let b = dec([x.b[2], x.b[3]]).unwrap();
        joint[lock.key[u] as usize][a as usize] += 1.0;
        joint[lock.key[v] as usize][b as usize] += 1.0;
        pairs[0][(a * 2 + if b > a { b - 1 } else { b }) as usize] += 1.0;
        seen.push((u, a));
    };
    gate(lock, &d, Prover::Honest, zk, &mut pv, &mut vv, Some(&mut f));
    let mi = |t: &[[f64; 2]]| -> f64 {
        let n: f64 = t.iter().flatten().sum();
        let row: Vec<f64> = t.iter().map(|r| r.iter().sum()).collect();
        let col: Vec<f64> = (0..2).map(|j| t.iter().map(|r| r[j]).sum()).collect();
        let mut s = 0.0;
        for i in 0..t.len() {
            for j in 0..2 {
                if t[i][j] > 0.0 {
                    s += t[i][j] / n * (t[i][j] * n / (row[i] * col[j])).log2();
                }
            }
        }
        s
    };
    let n: f64 = joint.iter().flatten().sum();
    let mut i1 = 0.0;
    for a in 0..3 {
        for b in 0..3 {
            let (p, pa, pb) = (joint[a][b] / n, joint[a].iter().sum::<f64>() / n, (0..3).map(|x| joint[x][b]).sum::<f64>() / n);
            if p > 0.0 {
                i1 += p * (p / (pa * pb)).log2();
            }
        }
    }
    let mut t = [[0f64; 2]; 2];
    for w in seen.windows(2) {
        let ((u, a), (v, b)) = (w[0], w[1]);
        if u != v {
            t[(lock.key[u] == lock.key[v]) as usize][(a == b) as usize] += 1.0;
        }
    }
    let total: f64 = pairs[0].iter().sum();
    let tv = 0.5 * pairs[0].iter().map(|&x| (x / total - 1.0 / 6.0).abs()).sum::<f64>();
    (i1, mi(&t), tv)
}

/// E5: a walker on the 🦋 graph; guarded nodes are entered only through their gate, and one
/// rejection bars the walker from that gate (R14).
pub struct Walk {
    pub attempts: u64,
    pub passed: u64,
    pub refused: u64,
    pub rounds: u64,
}

pub fn walk(adj: &[Vec<usize>], guards: &[Option<(Lock, Desc)>], prover: Prover, steps: u64, seed: u64) -> Walk {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut pv = ChaCha8Rng::seed_from_u64(seed ^ 0xa11ce);
    let mut vv = ChaCha8Rng::seed_from_u64(seed ^ 0xb0b);
    let mut at = (0..adj.len()).find(|&v| guards[v].is_none()).unwrap();
    let mut barred = BTreeSet::new();
    let mut inside = BTreeSet::new();
    let mut w = Walk { attempts: 0, passed: 0, refused: 0, rounds: 0 };
    for _ in 0..steps {
        let next = *adj[at].choose(&mut rng).unwrap();
        if let Some((lock, d)) = &guards[next] {
            if inside.contains(&next) {
                at = next;
                continue;
            }
            if barred.contains(&next) {
                continue;
            }
            w.attempts += 1;
            let (ok, r) = gate(lock, d, prover, true, &mut pv, &mut vv, None);
            w.rounds += r;
            if ok {
                w.passed += 1;
                inside.insert(next);
                at = next;
            } else {
                w.refused += 1;
                barred.insert(next);
            }
        } else {
            at = next;
        }
    }
    w
}
