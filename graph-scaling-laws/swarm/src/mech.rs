//! Token-efficiency mechanics (note §8): five switches layered on the round loop of `run`.
//! AGENT minimal boundary, SIMPLEX local-first verification, ESCALATION over a model ladder with
//! an increasing breakthrough threshold, PRUNING under a von Neumann entropy condition, and
//! COMPLEXITY model choice by the call's simplex size k.
use crate::agent::{exact, parse, Task};
use crate::graph::Adj;
use crate::measure::svn_gap;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Prune {
    /// keep S_vn(G') >= S_vn(G) - svn_loss bits
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub svn_loss: Option<f64>,
    /// keep the lazy-walk spectral gap of G' >= gap_min
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap_min: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Mech {
    #[serde(default)]
    pub name: String,
    /// AGENT: call only when the boundary carries new information (max: only larger neighbours
    /// are sent; no call if none; any task: no call if the inputs equal the agent's last call)
    #[serde(default)]
    pub boundary: bool,
    /// SIMPLEX: accept a reply only if it passes the check on its own input simplex
    /// (avg: |v - mean| <= tau; max: v = max)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify: Option<f64>,
    /// ESCALATION: agents above `Config::agent`, cheapest first
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ladder: Vec<String>,
    /// the j-th escalation of a call needs |error| > tau * gamma^j
    #[serde(default = "one")]
    pub gamma: f64,
    /// PRUNING: sparsify the graph before the run
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prune: Option<Prune>,
    /// COMPLEXITY: start each call at the cheapest tier whose calibrated |error|(k) <= eps
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eps: Option<f64>,
    /// EVENT (issue #8): an agent calls only when one of its inputs moved since its last call:
    /// by more than theta (avg) or up (max). `Some(0.0)` skips only exactly repeated inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<f64>,
    /// OCC (issue #8): dispatch batches in a seeded order and commit before dispatching the next.
    /// Each reply is based on the
    /// revisions of its own neighbourhood when it was read; if any of them moved before it commits
    /// it is dropped (stale) and re-planned next round. Revisions are per agent, so the check is
    /// local to N(i) and there is no global counter to contend on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub occ: bool,
    /// calibrated mean |error| by inputs k per agent: [[k, err], ...] (from `swarm curve`)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub curve: BTreeMap<String, Vec<(usize, f64)>>,
}

/// Piecewise-linear interpolation of a calibrated curve, flat beyond its ends.
pub fn interp(pts: &[(usize, f64)], k: usize) -> f64 {
    let k = k as f64;
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    if k <= first.0 as f64 {
        return first.1;
    }
    for w in pts.windows(2) {
        let (a, b) = ((w[0].0 as f64, w[0].1), (w[1].0 as f64, w[1].1));
        if k <= b.0 {
            return a.1 + (b.1 - a.1) * (k - a.0) / (b.0 - a.0);
        }
    }
    last.1
}

impl Mech {
    /// Tier a call of k inputs starts at: the first tier whose curve is <= eps; tiers without a
    /// curve are unknown and skipped; the top tier if none qualifies.
    pub fn start_tier(&self, tiers: &[String], k: usize) -> usize {
        let Some(eps) = self.eps else { return 0 };
        tiers
            .iter()
            .position(|a| {
                self.curve
                    .get(a)
                    .is_some_and(|c| !c.is_empty() && interp(c, k) <= eps)
            })
            .unwrap_or(tiers.len() - 1)
    }

    /// Escalation threshold after j escalations.
    pub fn threshold(&self, j: usize) -> f64 {
        self.verify.unwrap_or(f64::INFINITY) * self.gamma.powi(j as i32)
    }
}

/// Local-first check of one reply against its own inputs: (parsed value, |error|, pass).
pub fn check(task: Task, inp: &[i64], raw: &str, tau: f64) -> (Option<i64>, f64, bool) {
    let Some(v) = parse(task, raw) else {
        return (None, f64::INFINITY, false);
    };
    let err = (v as f64 - exact(task, inp)).abs();
    let pass = match task {
        Task::Avg => err <= tau,
        Task::Max | Task::Mode => err == 0.0,
    };
    (Some(v), if task == Task::Mode { (err > 0.0) as u8 as f64 } else { err }, pass)
}

/// EVENT gate: true when the call can change something, i.e. an input moved since `last`
/// (by more than theta for avg, upwards for max). No previous call, or a different input
/// shape, always calls.
pub fn moved(task: Task, inp: &[i64], last: Option<&Vec<i64>>, theta: f64) -> bool {
    let Some(prev) = last.filter(|p| p.len() == inp.len()) else { return true };
    match task {
        Task::Avg => inp.iter().zip(prev).any(|(a, b)| (a - b).abs() as f64 > theta),
        Task::Max => inp.iter().zip(prev).any(|(a, b)| a > b),
        Task::Mode => inp != prev.as_slice(),
    }
}

/// Minimal boundary of agent i: its own value first, then only the neighbours that can change
/// its answer. `None` means the call is unnecessary.
pub fn boundary(task: Task, inp: &[i64]) -> Option<Vec<i64>> {
    let own = inp[0];
    match task {
        Task::Max => {
            let up: Vec<i64> = inp[1..].iter().copied().filter(|&v| v > own).collect();
            (!up.is_empty()).then(|| std::iter::once(own).chain(up).collect())
        }
        Task::Avg | Task::Mode => inp.iter().any(|&v| v != own).then(|| inp.to_vec()),
    }
}

fn edges(adj: &Adj) -> Vec<(usize, usize)> {
    let mut e = vec![];
    for (u, vs) in adj.iter().enumerate() {
        let mut loops = 0;
        for &v in vs {
            if u < v {
                e.push((u, v));
            } else if u == v {
                loops += 1;
            }
        }
        e.extend(std::iter::repeat((u, u)).take(loops / 2));
    }
    e
}

fn build(n: usize, e: &[(usize, usize)]) -> Adj {
    let mut a = vec![vec![]; n];
    for &(u, v) in e {
        a[u].push(v);
        a[v].push(u);
    }
    a
}

fn connected(adj: &Adj) -> bool {
    let mut seen = vec![false; adj.len()];
    seen[0] = true;
    let mut q = VecDeque::from([0]);
    let mut c = 1;
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                c += 1;
                q.push_back(v);
            }
        }
    }
    c == adj.len()
}

/// Greedy sparsification: remove edges between the highest-degree agents first, in halving
/// batches, while the graph stays connected and every condition in `p` holds. Deterministic.
pub fn prune(adj: &Adj, p: &Prune) -> Adj {
    let n = adj.len();
    let (s0, _) = svn_gap(adj);
    let ok = |a: &Adj| {
        if !connected(a) {
            return false;
        }
        let (s, g) = svn_gap(a);
        p.svn_loss.map_or(true, |l| s >= s0 - l - 1e-12)
            && p.gap_min.map_or(true, |m| g >= m - 1e-12)
    };
    let mut keep = edges(adj);
    let mut frozen: Vec<(usize, usize)> = vec![];
    let mut batch = (keep.len() / 4).max(1);
    let mut fails = 0;
    while !keep.is_empty() && fails < 32 {
        let all: Vec<(usize, usize)> = keep.iter().chain(&frozen).copied().collect();
        let deg: Vec<usize> = build(n, &all).iter().map(Vec::len).collect();
        // stable sort: ties keep construction order
        keep.sort_by_key(|&(u, v)| std::cmp::Reverse(deg[u] + deg[v]));
        let b = batch.min(keep.len());
        let rest: Vec<(usize, usize)> = keep[b..].iter().chain(&frozen).copied().collect();
        if ok(&build(n, &rest)) {
            keep.drain(..b);
            fails = 0;
        } else if b > 1 {
            batch = b / 2;
        } else {
            frozen.push(keep.remove(0));
            fails += 1;
        }
    }
    // drop the removed edges from the original lists, so surviving neighbours keep their order
    let mut left: HashMap<(usize, usize), usize> = HashMap::new();
    for (u, v) in keep.into_iter().chain(frozen) {
        *left.entry((u, v)).or_default() += 1;
        if u != v {
            *left.entry((v, u)).or_default() += 1;
        } else {
            *left.entry((u, u)).or_default() += 1;
        }
    }
    adj.iter()
        .enumerate()
        .map(|(u, vs)| {
            vs.iter()
                .copied()
                .filter(|&v| match left.get_mut(&(u, v)) {
                    Some(c) if *c > 0 => {
                        *c -= 1;
                        true
                    }
                    _ => false,
                })
                .collect()
        })
        .collect()
}
