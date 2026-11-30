//! The measure agent: spectra, entropies and the three objectives of graph-scaling-laws.md,
//! plus predictions for the averaging operator W = (D + I)^-1 (I + A) the swarm runs.
use crate::graph::{diameter, Graph};
use nalgebra::{DMatrix, SymmetricEigen};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metrics {
    pub spec: String,
    pub n: usize,
    pub m: usize,
    pub dmax: usize,
    pub dbar: f64,
    pub regular: bool,
    /// largest non-trivial |adjacency eigenvalue| (regular graphs only)
    pub lam: Option<f64>,
    /// Ramanujan bound 2 sqrt(d - 1)
    pub ram: Option<f64>,
    /// second walk eigenvalue of D^-1 A
    pub nu2: f64,
    /// spectral gap of the lazy walk (I + D^-1 A) / 2: the + objective (reach)
    pub gap: f64,
    pub t_rel: f64,
    pub cutoff: Option<f64>,
    pub diam: usize,
    /// tr(L^+)/n: the - objective (noise)
    pub kirch: f64,
    pub h_deg: f64,
    pub s_vn: f64,
    pub h_rw: f64,
    pub h_top: Option<f64>,
    /// second-largest |eigenvalue| of W
    pub w_slem: f64,
    /// asymptotic rounds for W to shrink disagreement 100x: ln 100 / ln(1 / w_slem)
    pub w_rounds: f64,
    /// steady-state pi-MSD per unit i.i.d. per-call noise variance (Xiao-Boyd-Kim, pi-weighted)
    pub w_gain: f64,
}

/// Per-node noise coefficients c_i: steady-state pi-MSD = sum_i c_i sigma_i^2 for x <- W x + e.
#[derive(Clone, Debug)]
pub struct Operator {
    pub pi: Vec<f64>,
    pub coef: Vec<f64>,
    /// non-trivial modes (lambda_k, a_k), a_k = sum_i pi_i u_k(i)^2: for i.i.d. initial values
    /// E[pi-MSD_t] / E[pi-MSD_0] = sum_k a_k lambda_k^(2t) / sum_k a_k
    pub modes: Vec<(f64, f64)>,
}

impl Operator {
    /// Expected number of rounds until RMS disagreement falls to `frac` of its start.
    pub fn decay_rounds(&self, frac: f64) -> Option<u64> {
        let tot: f64 = self.modes.iter().map(|m| m.1).sum();
        (0..=200_000u64).find(|&t| {
            let e: f64 = self.modes.iter().map(|&(l, a)| a * (l * l).powi(t as i32)).sum();
            e <= frac * frac * tot
        })
    }
}

fn matrix(g: &Graph) -> DMatrix<f64> {
    let n = g.adj.len();
    let mut a = DMatrix::zeros(n, n);
    for (u, vs) in g.adj.iter().enumerate() {
        for &v in vs {
            a[(u, v)] += 1.0;
        }
    }
    a
}

fn sorted_eigs(m: DMatrix<f64>) -> Vec<f64> {
    let mut ev: Vec<f64> = m.symmetric_eigenvalues().iter().copied().collect();
    ev.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ev
}

fn shannon(p: impl Iterator<Item = f64>) -> f64 {
    -p.filter(|&x| x > 1e-15).map(|x| x * x.log2()).sum::<f64>()
}

/// S = Dt^-1/2 (I + A) Dt^-1/2 with Dt = D + I, similar to W and self-adjoint in the pi inner product.
fn w_sym(a: &DMatrix<f64>, deg: &[f64]) -> DMatrix<f64> {
    let n = deg.len();
    let s: Vec<f64> = deg.iter().map(|d| 1.0 / (d + 1.0).sqrt()).collect();
    DMatrix::from_fn(n, n, |i, j| (a[(i, j)] + if i == j { 1.0 } else { 0.0 }) * s[i] * s[j])
}

pub fn pi_of(g: &Graph) -> Vec<f64> {
    let tot: f64 = g.adj.iter().map(|v| v.len() as f64 + 1.0).sum();
    g.adj.iter().map(|v| (v.len() as f64 + 1.0) / tot).collect()
}

pub fn operator(g: &Graph) -> Operator {
    let a = matrix(g);
    let deg: Vec<f64> = g.adj.iter().map(|v| v.len() as f64).collect();
    let pi = pi_of(g);
    let eig = SymmetricEigen::new(w_sym(&a, &deg));
    let top = (0..deg.len()).max_by(|&i, &j| eig.eigenvalues[i].partial_cmp(&eig.eigenvalues[j]).unwrap()).unwrap();
    let mut coef = vec![0.0; deg.len()];
    let mut modes = vec![];
    for k in 0..deg.len() {
        if k == top {
            continue;
        }
        let l = eig.eigenvalues[k];
        let col = eig.eigenvectors.column(k);
        let mut a = 0.0;
        for i in 0..deg.len() {
            coef[i] += pi[i] * col[i] * col[i] / (1.0 - l * l);
            a += pi[i] * col[i] * col[i];
        }
        modes.push((l, a));
    }
    Operator { pi, coef, modes }
}

pub fn measure(g: &Graph) -> Metrics {
    let n = g.adj.len();
    let a = matrix(g);
    let deg: Vec<f64> = g.adj.iter().map(|v| v.len() as f64).collect();
    let two_m: f64 = deg.iter().sum();
    let dmax = deg.iter().cloned().fold(0.0, f64::max);
    let regular = deg.iter().all(|&d| (d - dmax).abs() < 1e-9);
    let (mut lam, mut ram, mut cutoff, mut h_top) = (None, None, None, None);
    if regular {
        let ev = sorted_eigs(a.clone());
        let nontriv = if g.bipartite { &ev[1..n - 1] } else { &ev[..n - 1] };
        lam = Some(nontriv.iter().map(|x| x.abs()).fold(0.0, f64::max));
        ram = Some(2.0 * (dmax - 1.0).sqrt());
        if dmax > 2.0 {
            h_top = Some((dmax - 1.0).log2());
            cutoff = Some(dmax / (dmax - 2.0) * (n as f64).ln() / (dmax - 1.0).ln());
        }
    }
    let s: Vec<f64> = deg.iter().map(|d| 1.0 / d.sqrt()).collect();
    let nu = sorted_eigs(DMatrix::from_fn(n, n, |i, j| a[(i, j)] * s[i] * s[j]));
    let nu2 = nu[n - 2];
    let lap = DMatrix::from_fn(n, n, |i, j| if i == j { deg[i] } else { 0.0 } - a[(i, j)]);
    let mu = sorted_eigs(lap);
    let kirch = mu[1..].iter().map(|x| 1.0 / x).sum::<f64>() / n as f64;
    let w = sorted_eigs(w_sym(&a, &deg));
    let w_slem = w[n - 2].abs().max(w[0].abs());
    let w_gain = w[..n - 1].iter().map(|l| 1.0 / (1.0 - l * l)).sum::<f64>() / n as f64;
    Metrics {
        spec: g.spec.clone(),
        n,
        m: (two_m / 2.0) as usize,
        dmax: dmax as usize,
        dbar: two_m / n as f64,
        regular,
        lam,
        ram,
        nu2,
        gap: (1.0 - nu2) / 2.0,
        t_rel: 2.0 / (1.0 - nu2),
        cutoff,
        diam: diameter(&g.adj),
        kirch,
        h_deg: shannon(deg.iter().map(|d| d / two_m)),
        // tr L = 2m only without self-loops
        s_vn: { let tr: f64 = mu.iter().map(|x| x.max(0.0)).sum(); shannon(mu.iter().map(|x| x.max(0.0) / tr)) },
        h_rw: deg.iter().map(|d| d / two_m * d.log2()).sum(),
        h_top,
        w_slem,
        w_rounds: 100f64.ln() / (1.0 / w_slem).ln(),
        // exact for regular graphs; operator().coef gives the pi-weighted value for any graph
        w_gain,
    }
}

/// (S_vn, lazy-walk gap) of an adjacency list: the two quantities the pruning conditions read.
pub fn svn_gap(adj: &crate::graph::Adj) -> (f64, f64) {
    let n = adj.len();
    let mut a = DMatrix::<f64>::zeros(n, n);
    for (u, vs) in adj.iter().enumerate() {
        for &v in vs {
            a[(u, v)] += 1.0;
        }
    }
    let deg: Vec<f64> = adj.iter().map(|v| v.len() as f64).collect();
    let mu = sorted_eigs(DMatrix::from_fn(n, n, |i, j| if i == j { deg[i] } else { 0.0 } - a[(i, j)]));
    let tr: f64 = mu.iter().map(|x| x.max(0.0)).sum();
    let s: Vec<f64> = deg.iter().map(|d| 1.0 / d.sqrt()).collect();
    let nu = sorted_eigs(DMatrix::from_fn(n, n, |i, j| a[(i, j)] * s[i] * s[j]));
    (shannon(mu.iter().map(|x| x.max(0.0) / tr)), (1.0 - nu[n - 2]) / 2.0)
}
