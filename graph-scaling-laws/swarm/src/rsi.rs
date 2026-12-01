//! The swarm graph as an RSI environment (note §9): Gödel-machine generators propose
//! self-rewrites with a claimed utility, a fixed von Neumann critic accepts or refuses them,
//! and every proposal and verdict goes into a hash-chained trace that `rsi verify` replays.
//!
//! State: a simple d-regular graph. Rewrite: a degree-preserving double edge swap, so the
//! load objective (max degree) is fixed by construction. Utility: the other two §4
//! objectives, (+ lazy-walk gap, − tr(L⁺)/n); a rewrite improves the state iff it Pareto-
//! dominates it (neither objective worse, one strictly better). A strict-gap rule alone stalls:
//! the circulant start has a doubly degenerate λ₂ and one swap moves only one copy.
use crate::trace::Trace;
use nalgebra::{DMatrix, SymmetricEigen};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

const TOL: f64 = 1e-9;

#[derive(Clone, Debug)]
pub struct Env {
    pub d: usize,
    pub adj: Vec<BTreeSet<usize>>,
    pub edges: Vec<(usize, usize)>,
}

/// One eigensolve of the adjacency matrix gives every quantity the critic reads.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Spec {
    pub lam2: f64,
    pub lam_min: f64,
    /// max(|λ₂|, |λ_min|), compared with the Ramanujan bound 2√(d−1)
    pub lam: f64,
    pub gap: f64,
    pub kirch: f64,
}

impl Spec {
    pub fn better(&self, old: &Spec) -> bool {
        self.gap >= old.gap - TOL && self.kirch <= old.kirch + TOL && (self.gap > old.gap + TOL || self.kirch < old.kirch - TOL)
    }
    /// relative gain, used only by generators to rank candidates
    pub fn gain(&self, old: &Spec) -> f64 {
        (self.gap - old.gap) / old.gap.max(TOL) + (old.kirch - self.kirch) / old.kirch
    }
    fn matches(&self, o: &Spec) -> bool {
        (self.gap - o.gap).abs() <= 1e-7 && (self.kirch - o.kirch).abs() <= 1e-7 * self.kirch.max(1.0)
    }
}

/// Remove edges i = (a, b) and j = (c, d); add (a, c), (b, d), or (a, d), (b, c) if `flip`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Swap {
    pub i: usize,
    pub j: usize,
    pub flip: bool,
}

impl Env {
    fn from_edges(n: usize, d: usize, edges: Vec<(usize, usize)>) -> Self {
        let mut adj = vec![BTreeSet::new(); n];
        for &(u, v) in &edges {
            adj[u].insert(v);
            adj[v].insert(u);
        }
        Env { d, adj, edges }
    }

    /// `circ:n:d` circulant i ~ i ± 1..d/2 (gap Θ(1/n²)), or `mix:n:d:seed`: the circulant after
    /// 100·|E| steps of the switch chain (an invalid draw is a self-loop, so the chain is symmetric
    /// and its stationary law is uniform over simple d-regular graphs).
    pub fn parse(spec: &str) -> Result<Self, String> {
        let p: Vec<&str> = spec.split(':').collect();
        let num = |i: usize| -> Result<usize, String> {
            p.get(i).ok_or(format!("{spec}: missing field {i}"))?.parse().map_err(|e| format!("{spec}: {e}"))
        };
        let (n, d) = (num(1)?, num(2)?);
        // d = n − 1 is complete: no swap is legal, and `random_swap` would never return
        if d % 2 != 0 || d < 2 || d + 2 > n {
            return Err(format!("{spec}: need even 2 <= d <= n - 2"));
        }
        let mut edges = vec![];
        for i in 0..n {
            for k in 1..=d / 2 {
                edges.push((i, (i + k) % n));
            }
        }
        let mut e = Env::from_edges(n, d, edges);
        match p[0] {
            "circ" => {}
            "mix" => {
                let mut rng = ChaCha8Rng::seed_from_u64(num(3)? as u64);
                let m = e.edges.len();
                for _ in 0..100 * m {
                    let s = Swap { i: rng.gen_range(0..m), j: rng.gen_range(0..m), flip: rng.gen() };
                    if e.valid(s) {
                        e.apply(s);
                    }
                }
            }
            k => return Err(format!("unknown start graph {k}")),
        }
        Ok(e)
    }

    pub fn n(&self) -> usize {
        self.adj.len()
    }

    fn added(&self, s: Swap) -> Option<[(usize, usize); 2]> {
        let ((a, b), (c, d)) = (self.edges[s.i], self.edges[s.j]);
        let new = if s.flip { [(a, d), (b, c)] } else { [(a, c), (b, d)] };
        let distinct = s.i != s.j && a != c && a != d && b != c && b != d;
        (distinct && new.iter().all(|&(u, v)| !self.adj[u].contains(&v))).then_some(new)
    }

    pub fn valid(&self, s: Swap) -> bool {
        s.i < self.edges.len() && s.j < self.edges.len() && self.added(s).is_some()
    }

    pub fn apply(&mut self, s: Swap) {
        let new = self.added(s).expect("invalid swap");
        for k in [s.i, s.j] {
            let (u, v) = self.edges[k];
            self.adj[u].remove(&v);
            self.adj[v].remove(&u);
        }
        for (k, (u, v)) in [s.i, s.j].into_iter().zip(new) {
            self.adj[u].insert(v);
            self.adj[v].insert(u);
            self.edges[k] = (u, v);
        }
    }

    pub fn random_swap(&self, rng: &mut ChaCha8Rng) -> Swap {
        let m = self.edges.len();
        loop {
            let s = Swap { i: rng.gen_range(0..m), j: rng.gen_range(0..m), flip: rng.gen() };
            if self.added(s).is_some() {
                return s;
            }
        }
    }

    fn matrix(&self) -> DMatrix<f64> {
        let n = self.n();
        let mut a = DMatrix::zeros(n, n);
        for &(u, v) in &self.edges {
            a[(u, v)] = 1.0;
            a[(v, u)] = 1.0;
        }
        a
    }

    pub fn spectrum(&self) -> Spec {
        let n = self.n();
        let d = self.d as f64;
        let mut ev: Vec<f64> = self.matrix().symmetric_eigenvalues().iter().copied().collect();
        ev.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let (lam2, lam_min) = (ev[n - 2], ev[0]);
        let connected = lam2 < d - 1e-8;
        Spec {
            lam2,
            lam_min,
            lam: lam2.abs().max(lam_min.abs()),
            gap: if connected { (1.0 - lam2 / d) / 2.0 } else { 0.0 },
            // a disconnected graph has unbounded noise; f64::MAX (not ∞) keeps the JSON readable
            kirch: if connected { ev[..n - 1].iter().map(|l| 1.0 / (d - l)).sum::<f64>() / n as f64 } else { f64::MAX },
        }
    }

    /// Eigenvector of λ₂: its sign splits the graph along its sparsest spectral cut.
    pub fn fiedler(&self) -> Vec<f64> {
        let e = SymmetricEigen::new(self.matrix());
        let mut idx: Vec<usize> = (0..self.n()).collect();
        idx.sort_by(|&a, &b| e.eigenvalues[a].partial_cmp(&e.eigenvalues[b]).unwrap());
        e.eigenvectors.column(idx[self.n() - 2]).iter().copied().collect()
    }

    /// Cycles of length 3 and 4 through vertex v (each counted once per v).
    fn short_cycles_at(&self, v: usize) -> usize {
        let nb: Vec<usize> = self.adj[v].iter().copied().collect();
        let mut tri = 0;
        let mut quad = 0;
        for (x, &a) in nb.iter().enumerate() {
            for &b in &nb[x + 1..] {
                tri += self.adj[a].contains(&b) as usize;
                quad += self.adj[a].intersection(&self.adj[b]).filter(|&&w| w != v).count();
            }
        }
        tri + quad
    }

    fn local_load(&self, vs: &[usize]) -> usize {
        vs.iter().map(|&v| self.short_cycles_at(v)).sum()
    }
}

/// Generator policy: with probability `p_fiedler` sample swaps that cross the Fiedler cut,
/// else uniform swaps; evaluate `m` candidates and propose the best improving one.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Policy {
    pub p_fiedler: f64,
    pub m: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Gen {
    /// evaluate m random swaps, propose the best (m = 1: generate-and-test)
    Search { m: usize },
    /// evaluate every valid swap (the P = NP stand-in: search by exhaustion)
    Oracle,
    /// m swaps that each turn two same-side edges into two cut-crossing edges
    Fiedler { m: usize },
    /// Gödel-style: rewrites its own policy every `every` steps, only on a verified replay gain
    Rsi { start: Policy, every: u64, horizon: u64 },
    /// random swap with a forged claim: the current spectrum with the gap raised by `by`
    Liar { by: f64 },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Critic {
    /// O⊤: recomputes the spectrum; refuses a false claim or a non-gain
    Top,
    /// sees only the claim
    Trust,
    /// bounded observer: sees only the four touched vertices' 3- and 4-cycles; accepts iff fewer
    Local,
    /// Top with probability p, else Trust; with `ban`, one caught false claim bars the generator
    Spot {
        p: f64,
        #[serde(default)]
        ban: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub start: String,
    pub gen: Gen,
    pub critic: Critic,
    /// total eigensolves (generator + critic) allowed
    pub budget: u64,
    pub seed: u64,
    #[serde(default)]
    pub why: String,
}

/// The critic's pin: sha256 of its name, version and parameters (the role CRITIC_VKEY plays in
/// helix `critic/`). A generator cannot change it without changing every verdict's hash.
pub fn critic_id(c: &Critic) -> String {
    let mut h = Sha256::new();
    h.update(format!("swarm-rsi-critic/1\n{}", serde_json::to_string(c).unwrap()));
    hex::encode(h.finalize())
}

pub struct Proposal {
    pub swap: Swap,
    pub claim: Spec,
    pub evals: u64,
}

fn best_of(env: &Env, cur: &Spec, cands: impl Iterator<Item = Swap>, evals: &mut u64) -> Option<(Swap, Spec)> {
    let mut best: Option<(Swap, Spec)> = None;
    let mut e = env.clone();
    for s in cands {
        if !e.valid(s) {
            continue;
        }
        let old = (e.edges[s.i], e.edges[s.j]);
        e.apply(s);
        let sp = e.spectrum();
        *evals += 1;
        // undo: restore the two removed edges
        for (u, v) in [e.edges[s.i], e.edges[s.j]] {
            e.adj[u].remove(&v);
            e.adj[v].remove(&u);
        }
        for (k, (u, v)) in [(s.i, old.0), (s.j, old.1)] {
            e.adj[u].insert(v);
            e.adj[v].insert(u);
            e.edges[k] = (u, v);
        }
        if sp.better(cur) && best.map_or(true, |(_, b)| sp.gain(cur) > b.gain(cur)) {
            best = Some((s, sp));
        }
    }
    best
}

fn fiedler_swaps(env: &Env, f: &[f64], m: usize, rng: &mut ChaCha8Rng) -> Vec<Swap> {
    let side = |(u, v): (usize, usize)| if f[u] >= 0.0 && f[v] >= 0.0 { 1 } else if f[u] < 0.0 && f[v] < 0.0 { -1 } else { 0 };
    let pos: Vec<usize> = (0..env.edges.len()).filter(|&k| side(env.edges[k]) == 1).collect();
    let neg: Vec<usize> = (0..env.edges.len()).filter(|&k| side(env.edges[k]) == -1).collect();
    if pos.is_empty() || neg.is_empty() {
        return vec![];
    }
    // either pairing of a (+,+) edge with a (−,−) edge yields two crossing edges
    (0..m).map(|_| Swap { i: *pos.choose(rng).unwrap(), j: *neg.choose(rng).unwrap(), flip: rng.gen() }).collect()
}

/// One proposal under a policy; `None` if no candidate improves (its evals still count).
pub fn propose(env: &Env, cur: &Spec, pol: Policy, rng: &mut ChaCha8Rng) -> (Option<Proposal>, u64) {
    let mut evals = 0;
    let cands = if rng.gen::<f64>() < pol.p_fiedler {
        evals += 1;
        let f = env.fiedler();
        fiedler_swaps(env, &f, pol.m, rng)
    } else {
        (0..pol.m).map(|_| env.random_swap(rng)).collect()
    };
    let r = best_of(env, cur, cands.into_iter(), &mut evals);
    (r.map(|(swap, claim)| Proposal { swap, claim, evals }), evals)
}

/// Utility gained by `pol` from `env` within `budget` evals on a pinned seed (`Spec::gain`, the
/// generators' ranking): the finite, re-executable "proof" a policy rewrite must carry.
pub fn replay_gain(env: &Env, pol: Policy, budget: u64, seed: u64) -> (f64, u64) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut e = env.clone();
    let mut cur = e.spectrum();
    let s0 = cur;
    let mut used = 1;
    while used < budget {
        let (p, ev) = propose(&e, &cur, pol, &mut rng);
        used += ev.max(1);
        if let Some(p) = p {
            e.apply(p.swap);
            cur = p.claim;
        }
    }
    (cur.gain(&s0), used)
}

fn neighbours(p: Policy) -> Vec<Policy> {
    let mut v = vec![];
    for dp in [-0.25, 0.25] {
        let q = (p.p_fiedler + dp).clamp(0.0, 1.0);
        if q != p.p_fiedler {
            v.push(Policy { p_fiedler: q, ..p });
        }
    }
    if p.m > 1 {
        v.push(Policy { m: p.m / 2, ..p });
    }
    v.push(Policy { m: p.m * 2, ..p });
    v
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub n: usize,
    pub d: usize,
    pub ram: f64,
    pub start: Spec,
    pub end: Spec,
    pub proposals: u64,
    pub accepted: u64,
    /// accepted rewrites whose true spectrum is not a gain (measured by the meter, not the critic)
    pub harmful: u64,
    pub false_claims_caught: u64,
    pub gen_evals: u64,
    pub critic_evals: u64,
    /// evals spent proving and checking policy rewrites (Rsi only)
    pub meta_evals: u64,
    pub policy_switches: u64,
    pub policy: Option<Policy>,
    pub head: String,
}

/// Runs one environment. The meter recomputes the true spectrum after every accepted
/// rewrite; its eigensolves are outside the budget and are never shown to the critic.
pub fn run(c: &Config, trace: &mut Trace) -> Result<Outcome, String> {
    let mut env = Env::parse(&c.start)?;
    let mut rng = ChaCha8Rng::seed_from_u64(c.seed);
    // the critic's coin flips are its own: a generator cannot predict a spot check
    let mut crng = ChaCha8Rng::seed_from_u64(c.seed ^ 0x9e37_79b9_7f4a_7c15);
    let mut cur = env.spectrum();
    // what the critic believes the state's utility is: the truth after a verified accept, the
    // claim after an unverified one (the meter's `cur` is never shown to it)
    let mut belief = cur;
    let start = cur;
    let ram = 2.0 * ((env.d - 1) as f64).sqrt();
    trace.push("config", json!({"config": c, "critic_id": critic_id(&c.critic), "n": env.n(), "d": env.d, "start": start}));
    let mut o = Outcome {
        n: env.n(), d: env.d, ram, start, end: start, proposals: 0, accepted: 0, harmful: 0, false_claims_caught: 0,
        gen_evals: 0, critic_evals: 0, meta_evals: 0, policy_switches: 0, policy: None, head: String::new(),
    };
    let mut pol = match &c.gen {
        Gen::Search { m } => Policy { p_fiedler: 0.0, m: *m },
        Gen::Fiedler { m } => Policy { p_fiedler: 1.0, m: *m },
        Gen::Rsi { start, .. } => *start,
        _ => Policy { p_fiedler: 0.0, m: 1 },
    };
    let mut step = 0u64;
    let mut idle = 0u64;
    while o.gen_evals + o.critic_evals + o.meta_evals < c.budget && step < c.budget && idle < 400 {
        step += 1;
        if let Gen::Rsi { every, horizon, .. } = &c.gen {
            let left = c.budget.saturating_sub(o.gen_evals + o.critic_evals + o.meta_evals);
            if step % every == 0 && left >= (neighbours(pol).len() as u64 + 3) * horizon {
                // Generator: search neighbouring policies on a pinned seed; propose the best.
                let seed = u64::from_str_radix(&trace.head[..12], 16).unwrap();
                let (base, u0) = replay_gain(&env, pol, *horizon, seed);
                o.meta_evals += u0;
                let mut best = (pol, base);
                for q in neighbours(pol) {
                    let (g, u) = replay_gain(&env, q, *horizon, seed);
                    o.meta_evals += u;
                    if g > best.1 + TOL {
                        best = (q, g);
                    }
                }
                if best.0 != pol {
                    // Critic: re-execute both replays; switch only if the claimed gain reproduces.
                    let (gq, uq) = replay_gain(&env, best.0, *horizon, seed);
                    let (gp, up) = replay_gain(&env, pol, *horizon, seed);
                    o.meta_evals += uq + up;
                    let ok = gq == best.1 && gp == base && gq > gp + TOL;
                    trace.push("policy", json!({"step": step, "from": pol, "to": best.0, "seed": seed, "claim": [base, best.1], "accept": ok}));
                    if ok {
                        pol = best.0;
                        o.policy_switches += 1;
                    }
                }
            }
        }
        let (prop, evals) = match &c.gen {
            Gen::Oracle => {
                let mut ev = 0;
                let m = env.edges.len();
                let all = (0..m).flat_map(|i| (i + 1..m).flat_map(move |j| [false, true].map(|flip| Swap { i, j, flip })));
                let r = best_of(&env, &cur, all, &mut ev);
                (r.map(|(swap, claim)| Proposal { swap, claim, evals: ev }), ev)
            }
            Gen::Liar { by } => {
                let swap = env.random_swap(&mut rng);
                (Some(Proposal { swap, claim: Spec { gap: belief.gap + by, ..belief }, evals: 0 }), 0)
            }
            _ => propose(&env, &cur, pol, &mut rng),
        };
        o.gen_evals += evals;
        let Some(p) = prop else {
            idle += 1;
            if matches!(c.gen, Gen::Oracle) {
                break; // a strict local optimum: no single swap improves
            }
            continue;
        };
        o.proposals += 1;
        let mut after = env.clone();
        after.apply(p.swap);
        let touched: Vec<usize> = {
            let (a, b) = env.edges[p.swap.i];
            let (x, y) = env.edges[p.swap.j];
            vec![a, b, x, y]
        };
        let top = |o: &mut Outcome| {
            o.critic_evals += 1;
            let truth = after.spectrum();
            if !truth.matches(&p.claim) {
                (false, "false_claim")
            } else if truth.better(&belief) {
                (true, "verified_gain")
            } else {
                (false, "no_gain")
            }
        };
        let (accept, reason) = match &c.critic {
            Critic::Top => top(&mut o),
            Critic::Trust => (p.claim.better(&belief), "claim"),
            Critic::Local => (after.local_load(&touched) < env.local_load(&touched), "local_cycles"),
            Critic::Spot { p: q, .. } => {
                if crng.gen::<f64>() < *q { top(&mut o) } else { (p.claim.better(&belief), "claim") }
            }
        };
        if reason == "false_claim" {
            o.false_claims_caught += 1;
        }
        trace.push("verdict", json!({"step": step, "swap": p.swap, "claim": p.claim, "accept": accept, "reason": reason}));
        if reason == "false_claim" && matches!(c.critic, Critic::Spot { ban: true, .. }) {
            trace.push("ban", json!({"step": step}));
            break;
        }
        if accept {
            idle = 0;
            env = after;
            let truth = env.spectrum();
            if !truth.better(&cur) {
                o.harmful += 1;
            }
            o.accepted += 1;
            cur = truth;
            belief = if reason == "verified_gain" { truth } else { p.claim };
        } else {
            idle += 1;
        }
    }
    o.end = cur;
    o.policy = matches!(c.gen, Gen::Rsi { .. }).then_some(pol);
    trace.push("result", serde_json::to_value(&o).unwrap());
    o.head = trace.head.clone();
    Ok(o)
}

/// Replays a trace: re-applies every accepted swap from the start graph and checks that the
/// end spectrum matches; for an O⊤ critic it also re-derives every verdict, and it re-executes
/// every policy-switch proof.
pub fn verify(events: &[crate::trace::Event]) -> Result<Value, String> {
    let cfg: Config = serde_json::from_value(events[0].body["config"].clone()).map_err(|e| e.to_string())?;
    if events[0].body["critic_id"] != critic_id(&cfg.critic) {
        return Err("critic pin mismatch".into());
    }
    let mut env = Env::parse(&cfg.start)?;
    let mut cur = env.spectrum();
    let mut checked = 0;
    let mut proofs = 0;
    for e in events.iter().filter(|e| e.kind == "verdict" || e.kind == "policy") {
        if e.kind == "policy" {
            let Gen::Rsi { horizon, .. } = cfg.gen else { return Err("policy event without rsi".into()) };
            let pol = |k: &str| serde_json::from_value::<Policy>(e.body[k].clone()).map_err(|e| e.to_string());
            let claim: [f64; 2] = serde_json::from_value(e.body["claim"].clone()).map_err(|e| e.to_string())?;
            let seed = e.body["seed"].as_u64().ok_or("policy: no seed")?;
            let (gp, _) = replay_gain(&env, pol("from")?, horizon, seed);
            let (gq, _) = replay_gain(&env, pol("to")?, horizon, seed);
            let ok = gq == claim[1] && gp == claim[0] && gq > gp + TOL;
            if ok != e.body["accept"].as_bool().unwrap() {
                return Err(format!("step {}: policy proof does not replay", e.body["step"]));
            }
            proofs += 1;
            continue;
        }
        let s: Swap = serde_json::from_value(e.body["swap"].clone()).map_err(|e| e.to_string())?;
        let claim: Spec = serde_json::from_value(e.body["claim"].clone()).map_err(|e| e.to_string())?;
        let accept = e.body["accept"].as_bool().unwrap();
        if !env.valid(s) {
            return Err(format!("step {}: invalid swap", e.body["step"]));
        }
        let mut after = env.clone();
        after.apply(s);
        let truth = after.spectrum();
        if cfg.critic == Critic::Top {
            let want = truth.matches(&claim) && truth.better(&cur);
            if want != accept {
                return Err(format!("step {}: verdict does not replay", e.body["step"]));
            }
            checked += 1;
        }
        if accept {
            env = after;
            cur = truth;
        }
    }
    let end: Spec = serde_json::from_value(events.last().unwrap().body["end"].clone()).map_err(|e| e.to_string())?;
    if !cur.matches(&end) {
        return Err("end spectrum does not replay".into());
    }
    Ok(json!({"verdicts_rederived": checked, "policy_proofs_replayed": proofs, "end": cur}))
}
