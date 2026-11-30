//! Communication graphs as adjacency lists (multigraphs allowed), mirroring ../scaling.py.
use rand::seq::SliceRandom;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeSet, HashMap, VecDeque};

pub type Adj = Vec<Vec<usize>>;

#[derive(Clone, Debug)]
pub struct Graph {
    pub spec: String,
    pub adj: Adj,
    pub bipartite: bool,
}

/// `ring:n`, `star:n`, `tree:n`, `complete:n`, `exp:n`, `rand:n:d:seed`, `lps:p:q`.
pub fn parse(spec: &str) -> Result<Graph, String> {
    let parts: Vec<&str> = spec.split(':').collect();
    let num = |i: usize| -> Result<usize, String> {
        parts
            .get(i)
            .ok_or(format!("{spec}: missing field {i}"))?
            .parse::<usize>()
            .map_err(|e| format!("{spec}: {e}"))
    };
    let (adj, bipartite) = match parts[0] {
        "ring" => (ring(num(1)?), num(1)? % 2 == 0),
        "star" => (star(num(1)?), true),
        "tree" => (tree(num(1)?), true),
        "complete" => (complete(num(1)?), false),
        "exp" => (exponential(num(1)?), false),
        "rand" => (random_regular(num(1)?, num(2)?, num(3)? as u64)?, false),
        "lps" => lps(num(1)?, num(2)?)?,
        k => return Err(format!("unknown graph kind {k}")),
    };
    if adj.len() < 2 {
        return Err(format!("{spec}: need n >= 2"));
    }
    Ok(Graph { spec: spec.to_string(), adj, bipartite })
}

pub fn ring(n: usize) -> Adj {
    (0..n).map(|i| vec![(i + n - 1) % n, (i + 1) % n]).collect()
}

pub fn star(n: usize) -> Adj {
    let mut a = vec![vec![]; n];
    for i in 1..n {
        a[0].push(i);
        a[i].push(0);
    }
    a
}

pub fn tree(n: usize) -> Adj {
    let mut a = vec![vec![]; n];
    for i in 1..n {
        let p = (i - 1) / 2;
        a[i].push(p);
        a[p].push(i);
    }
    a
}

pub fn complete(n: usize) -> Adj {
    (0..n).map(|i| (0..n).filter(|&j| j != i).collect()).collect()
}

/// Undirected static exponential graph i ~ i +- 2^k (Ying et al. 2021).
pub fn exponential(n: usize) -> Adj {
    let mut a = vec![BTreeSet::new(); n];
    let mut k = 1;
    while k < n {
        for i in 0..n {
            let j = (i + k) % n;
            if j != i {
                a[i].insert(j);
                a[j].insert(i);
            }
        }
        k *= 2;
    }
    a.into_iter().map(|s| s.into_iter().collect()).collect()
}

/// Friedman's model: union of d/2 uniform permutations and their inverses (loops and
/// multi-edges kept, so the graph is exactly d-regular).
pub fn random_regular(n: usize, d: usize, seed: u64) -> Result<Adj, String> {
    if d % 2 != 0 || d == 0 {
        return Err(format!("rand: d must be even and positive, got {d}"));
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut a = vec![vec![]; n];
    for _ in 0..d / 2 {
        let mut p: Vec<usize> = (0..n).collect();
        p.shuffle(&mut rng);
        for i in 0..n {
            a[i].push(p[i]);
            a[p[i]].push(i);
        }
    }
    Ok(a)
}

fn is_prime(x: usize) -> bool {
    x >= 2 && (2..).take_while(|d| d * d <= x).all(|d| x % d != 0)
}

fn pow_mod(mut b: i64, mut e: i64, m: i64) -> i64 {
    let mut r = 1;
    b = b.rem_euclid(m);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    r
}

/// Lubotzky-Phillips-Sarnak X^{p,q}: Cayley graph of PSL(2,q) ((p/q) = 1) or PGL(2,q)
/// ((p/q) = -1, bipartite). Returns (adjacency, bipartite).
pub fn lps(p: usize, q: usize) -> Result<(Adj, bool), String> {
    if !(is_prime(p) && is_prime(q) && p % 4 == 1 && q % 4 == 1 && p != q) {
        return Err(format!("lps: need distinct primes = 1 mod 4, got {p},{q}"));
    }
    let (p, q) = (p as i64, q as i64);
    let i = (0..q).find(|x| (x * x + 1) % q == 0).unwrap();
    let r = (p as f64).sqrt() as i64;
    let mut gens = vec![];
    for a0 in -r..=r {
        for a1 in -r..=r {
            for a2 in -r..=r {
                for a3 in -r..=r {
                    if a0 * a0 + a1 * a1 + a2 * a2 + a3 * a3 == p
                        && a0 > 0
                        && a0 % 2 == 1
                        && a1 % 2 == 0
                        && a2 % 2 == 0
                        && a3 % 2 == 0
                    {
                        gens.push([
                            (a0 + i * a1).rem_euclid(q),
                            (a2 + i * a3).rem_euclid(q),
                            (-a2 + i * a3).rem_euclid(q),
                            (a0 - i * a1).rem_euclid(q),
                        ]);
                    }
                }
            }
        }
    }
    assert_eq!(gens.len() as i64, p + 1);
    let norm = |m: [i64; 4]| -> [i64; 4] {
        let s = *m.iter().find(|&&x| x != 0).unwrap();
        let inv = pow_mod(s, q - 2, q);
        m.map(|x| x * inv % q)
    };
    let mul = |x: [i64; 4], y: [i64; 4]| -> [i64; 4] {
        let [a, b, c, d] = x;
        let [e, f, g, h] = y;
        norm([(a * e + b * g) % q, (a * f + b * h) % q, (c * e + d * g) % q, (c * f + d * h) % q])
    };
    let gens: Vec<[i64; 4]> = gens.into_iter().map(norm).collect();
    let start = [1, 0, 0, 1];
    let mut index = HashMap::from([(start, 0usize)]);
    let mut order = vec![start];
    let mut queue = VecDeque::from([start]);
    while let Some(x) = queue.pop_front() {
        for &g in &gens {
            let y = mul(x, g);
            if !index.contains_key(&y) {
                index.insert(y, order.len());
                order.push(y);
                queue.push_back(y);
            }
        }
    }
    let adj = order.iter().map(|&x| gens.iter().map(|&g| index[&mul(x, g)]).collect()).collect();
    Ok((adj, pow_mod(p, (q - 1) / 2, q) == q - 1))
}

/// BFS distances from `s`; panics if disconnected.
pub fn bfs(adj: &Adj, s: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; adj.len()];
    dist[s] = 0;
    let mut q = VecDeque::from([s]);
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    assert!(dist.iter().all(|&d| d != usize::MAX), "disconnected graph");
    dist
}

pub fn eccentricity(adj: &Adj, s: usize) -> usize {
    *bfs(adj, s).iter().max().unwrap()
}

/// Rounds until every vertex is reached from the nearest of several sources (multi-source BFS).
pub fn flood_time(adj: &Adj, sources: &[usize]) -> usize {
    let mut dist = vec![usize::MAX; adj.len()];
    let mut q = std::collections::VecDeque::new();
    for &s in sources {
        dist[s] = 0;
        q.push_back(s);
    }
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    *dist.iter().max().unwrap()
}

pub fn diameter(adj: &Adj) -> usize {
    (0..adj.len()).map(|s| eccentricity(adj, s)).max().unwrap()
}
