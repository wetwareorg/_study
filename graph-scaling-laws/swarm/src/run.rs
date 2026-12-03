//! One swarm experiment: n mini-agents on a graph, synchronous rounds, every call traced.
use crate::agent::{exact, parse as parse_reply, Agent, Kind, Reply, Task, LABELS};
use crate::graph::{flood_time, parse, Graph};
use crate::measure::{measure, operator, Metrics, Operator};
use crate::mech::{boundary, check, moved, prune, Mech};
use crate::trace::{read, verify_chain, Trace};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub graph: String,
    pub task: Task,
    pub agent: String,
    pub rounds: u64,
    pub seed: u64,
    #[serde(default)]
    pub why: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mech: Option<Mech>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub config: Config,
    pub metrics: Metrics,
    pub prediction: Value,
    pub result: Value,
    pub head: String,
    pub trace: String,
}

pub fn initial_values(n: usize, seed: u64) -> Vec<i64> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    (0..n).map(|_| rng.gen_range(0..1000)).collect()
}

fn inputs(g: &Graph, x: &[i64], i: usize) -> Vec<i64> {
    std::iter::once(x[i]).chain(g.adj[i].iter().map(|&j| x[j])).collect()
}

/// rounds for the real-valued operator W = (D+I)^-1 (I+A) to shrink this x0's disagreement by `frac`
fn float_rounds(g: &crate::graph::Graph, pi: &[f64], x0: &[i64], frac: f64, cap: u64) -> Option<u64> {
    let mut x: Vec<f64> = x0.iter().map(|&v| v as f64).collect();
    let msd = |x: &[f64]| {
        let m: f64 = pi.iter().zip(x).map(|(p, v)| p * v).sum();
        pi.iter().zip(x).map(|(p, v)| p * (v - m).powi(2)).sum::<f64>()
    };
    let m0 = msd(&x);
    (1..=cap).find(|_| {
        x = (0..x.len()).map(|i| (x[i] + g.adj[i].iter().map(|&j| x[j]).sum::<f64>()) / (g.adj[i].len() + 1) as f64).collect();
        msd(&x) <= frac * frac * m0
    })
}

fn pi_stats(pi: &[f64], x: &[i64]) -> (f64, f64) {
    let mean: f64 = pi.iter().zip(x).map(|(p, &v)| p * v as f64).sum();
    let msd = pi.iter().zip(x).map(|(p, &v)| p * (v as f64 - mean).powi(2)).sum();
    (mean, msd)
}

/// One agent's turn: the calls it made as (tier, inputs sent, reply) and its accepted value
/// (None: keep its own value).
struct Turn {
    calls: Vec<(usize, Vec<i64>, Reply)>,
    value: Option<i64>,
    skipped: bool,
    /// false when every rung failed the local check: the agent kept its value and retries
    accepted: bool,
}

fn turn(agents: &[Agent], tiers: &[String], m: Option<&Mech>, task: Task, round: u64, i: usize, inp: Vec<i64>, last: Option<&Vec<i64>>) -> Turn {
    let Some(m) = m else {
        let rep = agents[0].call(task, round, i, &inp);
        return Turn { calls: vec![(0, inp, rep)], value: None, skipped: false, accepted: true };
    };
    let skip = Turn { calls: vec![], value: None, skipped: true, accepted: true };
    let inp = if m.boundary {
        match boundary(task, &inp) {
            Some(b) if last != Some(&b) => b,
            _ => return skip,
        }
    } else {
        inp
    };
    if let Some(theta) = m.event {
        if !moved(task, &inp, last, theta) {
            return skip;
        }
    }
    let mut t = m.start_tier(tiers, inp.len());
    let mut calls = vec![];
    let mut j = 0;
    loop {
        let rep = agents[t].call(task, round, i, &inp);
        let raw = rep.raw.clone();
        calls.push((t, inp.clone(), rep));
        let Some(tau) = m.verify else { return Turn { calls, value: None, skipped: false, accepted: true } };
        let (_, err, pass) = check(task, &inp, &raw, tau);
        if pass {
            return Turn { calls, value: None, skipped: false, accepted: true };
        }
        if t + 1 >= agents.len() || err <= m.threshold(j) {
            return Turn { calls, value: Some(inp[0]), skipped: false, accepted: false };
        }
        t += 1;
        j += 1;
    }
}

fn call_batch(agents: &[Agent], tiers: &[String], m: Option<&Mech>, task: Task, round: u64, g: &Graph, x: &[i64], last: &[Option<Vec<i64>>], work: &[usize], threads: usize) -> Vec<Turn> {
    let n = work.len();
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<Turn>>> = Mutex::new((0..n).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..threads.clamp(1, n) {
            s.spawn(|| loop {
                let j = next.fetch_add(1, Ordering::Relaxed);
                if j >= n {
                    break;
                }
                let i = work[j];
                let r = turn(agents, tiers, m, task, round, i, inputs(g, x, i), last[i].as_ref());
                out.lock().unwrap()[j] = Some(r);
            });
        }
    });
    out.into_inner().unwrap().into_iter().map(Option::unwrap).collect()
}

/// Validator applied to every reply (recorded as `ok` / `clamped`): avg replies are clamped
/// to [min, max] of the inputs; a max or mode reply that is not one of the inputs is rejected.
/// Unparseable or rejected replies leave the agent's value unchanged.
fn accept(task: Task, inp: &[i64], raw: &str) -> (i64, bool, bool) {
    let own = inp[0];
    let (lo, hi) = (*inp.iter().min().unwrap(), *inp.iter().max().unwrap());
    let parsed = parse_reply(task, raw);
    match (parsed, task) {
        (None, _) => (own, false, false),
        (Some(v), Task::Avg) => (v.clamp(lo, hi), true, v < lo || v > hi),
        (Some(v), Task::Max | Task::Mode) if inp.contains(&v) => (v, true, false),
        (Some(_), Task::Max | Task::Mode) => (own, false, false),
    }
}

/// Agents of every tier: `Config::agent` first, then the escalation ladder.
/// rms-disagreement targets (fraction of the start) for `tokens_to_error` / `cost_to_error`
pub const ERROR_TARGETS: [f64; 3] = [0.3, 0.1, 0.03];

pub fn tiers(cfg: &Config) -> Vec<String> {
    std::iter::once(cfg.agent.clone()).chain(cfg.mech.iter().flat_map(|m| m.ladder.clone())).collect()
}

pub fn run(cfg: &Config, agents: &[Agent], trace_path: Option<&Path>, threads: usize) -> Result<Outcome, String> {
    run_scheduled(cfg, agents, trace_path, threads, false)
}

fn run_scheduled(cfg: &Config, agents: &[Agent], trace_path: Option<&Path>, threads: usize, legacy: bool) -> Result<Outcome, String> {
    let tiers = tiers(cfg);
    for a in &tiers {
        Kind::parse(a)?;
    }
    if agents.len() != tiers.len() {
        return Err(format!("{} agents for {} tiers", agents.len(), tiers.len()));
    }
    let mech = cfg.mech.as_ref();
    let mut g = parse(&cfg.graph)?;
    if let Some(p) = mech.and_then(|m| m.prune.as_ref()) {
        g.adj = prune(&g.adj, p);
    }
    let n = g.adj.len();
    let metrics = measure(&g);
    let op: Operator = operator(&g);
    let mut x0 = initial_values(n, cfg.seed);
    if cfg.task == Task::Mode {
        x0.iter_mut().for_each(|v| *v %= LABELS.len() as i64);
    }
    let true_mean = x0.iter().sum::<i64>() as f64 / n as f64;
    // the value every agent should end with: the max, or the global plurality label (ties: lowest)
    let max0 = match cfg.task {
        Task::Mode => (0..LABELS.len() as i64).max_by_key(|&l| (x0.iter().filter(|&&v| v == l).count(), -l)).unwrap(),
        _ => *x0.iter().max().unwrap(),
    };
    let (_, msd0) = pi_stats(&op.pi, &x0);
    let sources: Vec<usize> = (0..n).filter(|&i| x0[i] == max0).collect();
    let pred_ecc = flood_time(&g.adj, &sources);
    let prediction = match cfg.task {
        Task::Avg => json!({
            "rounds_10pct_x0": float_rounds(&g, &op.pi, &x0, 0.1, cfg.rounds.max(5000)),
            "rounds_10pct": op.decay_rounds(0.1),
            "rounds_1pct": op.decay_rounds(0.01),
            "rounds_1pct_asym": metrics.w_rounds,
            "w_slem": metrics.w_slem,
            "msd_per_sigma2": op.coef.iter().sum::<f64>(),
            "pi2": op.pi.iter().map(|p| p * p).sum::<f64>(),
        }),
        Task::Max => json!({"rounds_all": pred_ecc}),
        Task::Mode => json!({"labels": LABELS.len(), "share0": x0.iter().filter(|&&v| v == max0).count() as f64 / n as f64}),
    };
    let mut tr = Trace::new(trace_path).map_err(|e| e.to_string())?;
    tr.push("config", json!({"config": cfg, "metrics": metrics, "x0": x0}));
    tr.push("prediction", prediction.clone());

    let mut x = x0.clone();
    let (mut tokens, mut cost, mut calls, mut fails, mut clamps) = (0u64, 0f64, 0u64, 0u64, 0u64);
    let mut active = 0u64;
    // (msd, cumulative tokens, $, calls, inputs sent) after round r
    let mut series: Vec<(f64, f64, f64, f64, f64)> = vec![(msd0, 0.0, 0.0, 0.0, 0.0)];
    let occ = mech.is_some_and(|m| m.occ);
    let (mut rev, mut stale) = (vec![0u64; n], 0u64);
    let mut errs: Vec<Vec<(u64, f64)>> = vec![vec![]; n]; // per node: (round, got - exact)
    // agents that start in agreement are already done (Max: everyone holds the max) and make no calls
    let done0 = x0.iter().all(|&v| v == x0[0]);
    let mut r_all: Option<u64> = (done0 && cfg.task != Task::Avg).then_some(0);
    let mut stopped = if done0 { 0 } else { cfg.rounds };
    let mut last: Vec<Option<Vec<i64>>> = vec![None; n];
    let (mut skips, mut by_tier, mut k_sum) = (0u64, vec![0u64; tiers.len()], 0u64);
    for r in 1..=stopped {
        let calls_at_start = calls;
        let mut nx = x.clone();
        let mut order: Vec<usize> = (0..n).collect();
        if occ {
            use rand::seq::SliceRandom;
            order.shuffle(&mut ChaCha8Rng::seed_from_u64(cfg.seed ^ (r << 24) ^ 0x0cc));
        }
        // Fixed logical batch width makes dispatch/replanning independent of worker count.
        for work in order.chunks(if occ && !legacy { 16 } else { n }) {
            let read = nx.clone();
            let read_rev = rev.clone();
            let turns = call_batch(agents, &tiers, mech, cfg.task, r, &g, &read, &last, work, threads);
            for (&i, tu) in work.iter().zip(&turns) {
                let inp = inputs(&g, &read, i);
                let scope: Vec<(usize, u64)> = if occ && !tu.calls.is_empty() {
                    std::iter::once(i).chain(g.adj[i].iter().copied()).map(|j| (j, read_rev[j])).collect()
                } else { vec![] };
                let is_stale = scope.iter().any(|&(j, revision)| rev[j] != revision);
                let ex = exact(cfg.task, &inp);
                skips += tu.skipped as u64;
                let (mut got, mut fin_ok) = (read[i], true);
                active += !tu.calls.is_empty() as u64;
                for (c, (t, sent, rep)) in tu.calls.iter().enumerate() {
                    let (g1, ok, clamped) = accept(cfg.task, sent, &rep.raw);
                    let fin = c + 1 == tu.calls.len();
                    if fin {
                        got = tu.value.unwrap_or(g1);
                        fin_ok = ok;
                    }
                    tokens += rep.ptok + rep.ctok;
                    cost += rep.cost;
                    calls += 1;
                    by_tier[*t] += 1;
                    k_sum += sent.len() as u64;
                    fails += !ok as u64;
                    clamps += clamped as u64;
                    let mut body = json!({
                        "r": r, "i": i, "k": sent.len(), "exact": exact(cfg.task, sent), "got": if fin { got } else { g1 }, "ok": ok, "clamped": clamped,
                        "raw": rep.raw, "ptok": rep.ptok, "ctok": rep.ctok, "cost": rep.cost, "ms": rep.ms,
                    });
                    if mech.is_some() {
                        body["t"] = json!(t);
                        body["final"] = json!(fin);
                    }
                    if occ && fin {
                        body["stale"] = json!(is_stale);
                        if !legacy {
                            body["basedOnRevision"] = json!(scope);
                        }
                    }
                    tr.push("call", body);
                }
                if is_stale {
                    // dropped: keep the value and force a fresh read next round
                    stale += 1;
                    last[i] = None;
                    errs[i].push((r, nx[i] as f64 - ex));
                    continue;
                }
                if mech.is_some_and(|m| m.boundary || m.event.is_some()) && !tu.calls.is_empty() {
                    last[i] = (tu.accepted && fin_ok).then(|| tu.calls[0].1.clone());
                }
                if got != nx[i] {
                    rev[i] += 1;
                }
                nx[i] = got;
                errs[i].push((r, got as f64 - ex));
            }
        }
        x = nx;
        let (pm, msd) = pi_stats(&op.pi, &x);
        let correct = x.iter().filter(|&&v| v == max0).count() as f64 / n as f64;
        series.push((msd, tokens as f64, cost, calls as f64, k_sum as f64));
        tr.push("round", json!({
            "r": r, "msd": msd, "rms_rel": (msd / msd0).sqrt(), "pi_mean": pm, "err_true": pm - true_mean,
            "frac_max": correct, "tokens": tokens, "cost": cost,
        }));
        if cfg.task != Task::Avg && correct == 1.0 && r_all.is_none() {
            r_all = Some(r);
        }
        let done = match cfg.task {
            Task::Avg => x.iter().all(|&v| v == x[0]),
            Task::Max => correct == 1.0,
            // mode can lock into a wrong consensus, which no later round changes
            Task::Mode => x.iter().all(|&v| v == x[0]),
        };
        if done || (!legacy && calls == calls_at_start && mech.is_some_and(|m| m.event.is_some())) {
            stopped = r;
            break;
        }
    }
    // after an exact stop nothing changes any more, so the series is extended with its last value
    while (series.len() as u64) <= cfg.rounds {
        series.push(*series.last().unwrap());
    }
    let first_below = |f: f64| (1..series.len()).find(|&r| (series[r].0 / msd0).sqrt() <= f);
    let mut result = json!({
        "rounds_run": stopped, "calls": calls, "tokens": tokens, "cost": cost,
        "fail_rate": fails as f64 / calls.max(1) as f64, "clamp_rate": clamps as f64 / calls.max(1) as f64,
        "final_err_true": pi_stats(&op.pi, &x).0 - true_mean,
    });
    // equal-budget scoring (issue #10): tokens and $ spent until the rms disagreement first falls
    // to each target fraction of its start (avg), or until every agent holds the max (max)
    let reach_at = |r: Option<usize>| r.map(|r| (series[r].1, series[r].2));
    let mut tte = serde_json::Map::new();
    let mut cte = serde_json::Map::new();
    let mut kte = serde_json::Map::new();
    let targets: Vec<(String, Option<usize>)> = match cfg.task {
        Task::Avg => ERROR_TARGETS.iter().map(|&f| (format!("{f}"), first_below(f))).collect(),
        Task::Max | Task::Mode => vec![("all".into(), r_all.map(|r| r as usize))],
    };
    for (key, r) in targets {
        let (t, c) = reach_at(r).unzip();
        tte.insert(key.clone(), json!(t));
        cte.insert(key.clone(), json!(c));
        // calls and inputs sent: the token proxy that also counts local (zero-token) agents
        kte.insert(key, json!(r.map(|r| [series[r].3, series[r].4])));
    }
    result["tokens_to_error"] = Value::Object(tte);
    result["cost_to_error"] = Value::Object(cte);
    result["calls_inputs_to_error"] = Value::Object(kte);
    // consensus drift: W preserves the pi-weighted mean, so every bit of drift is injected agent error;
    // independent errors predict E[drift^2] = sum_t sum_i pi_i^2 e_it^2
    let pm0 = pi_stats(&op.pi, &x0).0;
    let drift_pred2: f64 = errs.iter().enumerate().map(|(i, e)| op.pi[i].powi(2) * e.iter().map(|v| v.1 * v.1).sum::<f64>()).sum();
    result["drift"] = json!(pi_stats(&op.pi, &x).0 - pm0);
    result["drift_pred"] = json!(drift_pred2.sqrt());
    match cfg.task {
        Task::Avg => {
            let r10 = first_below(0.1);
            let r01 = first_below(0.01);
            result["r10"] = json!(r10);
            result["r01"] = json!(r01);
            result["tokens_r10"] = json!(r10.map(|r| series[r].1));
            // steady-state window: after the expected 1% round and the first half of the run
            let w0 = (op.decay_rounds(0.01).unwrap_or(u64::MAX / 4) + 1).max(cfg.rounds / 2).max(1);
            if cfg.rounds >= w0 + 2 {
                let win: Vec<f64> = (w0 as usize..=cfg.rounds as usize).map(|r| series[r].0).collect();
                let msd_ss = win.iter().sum::<f64>() / win.len() as f64;
                // per-call noise second moment in the window, pooled by input count k
                let mut by_k: HashMap<usize, (f64, f64)> = HashMap::new();
                for (i, e) in errs.iter().enumerate() {
                    for &(_, v) in e.iter().filter(|(r, _)| *r >= w0) {
                        let s = by_k.entry(g.adj[i].len() + 1).or_default();
                        s.0 += v * v;
                        s.1 += 1.0;
                    }
                }
                // calls that never happened (exact stop) had zero error
                let missing = (cfg.rounds - stopped.max(w0 - 1).min(cfg.rounds)) as f64;
                let sig2 = |k: usize| by_k.get(&k).map_or(0.0, |s| {
                    let cnt = (0..n).filter(|&i| g.adj[i].len() + 1 == k).count() as f64;
                    s.0 / (s.1 + missing * cnt)
                });
                let pred: f64 = (0..n).map(|i| op.coef[i] * sig2(g.adj[i].len() + 1)).sum();
                let mut ks: Vec<(usize, f64)> = by_k.keys().map(|&k| (k, sig2(k))).collect();
                ks.sort_by_key(|p| p.0);
                result["window"] = json!(w0);
                result["msd_ss"] = json!(msd_ss);
                result["msd_pred"] = json!(pred);
                result["sigma2_by_k"] = json!(ks);
            }
        }
        Task::Mode => {
            result["r_all"] = json!(r_all);
            result["frac_mode_final"] = json!(x.iter().filter(|&&v| v == max0).count() as f64 / n as f64);
            result["consensus"] = json!(x.iter().all(|&v| v == x[0]));
        }
        Task::Max => {
            result["r_all"] = json!(r_all);
            result["frac_max_final"] = json!(x.iter().filter(|&&v| v == max0).count() as f64 / n as f64);
        }
    }
    // all-calls noise second moment by k (load objective)
    let mut all_k: HashMap<usize, (f64, f64, f64)> = HashMap::new();
    for (i, e) in errs.iter().enumerate() {
        let s = all_k.entry(g.adj[i].len() + 1).or_default();
        for &(_, v) in e {
            s.0 += v * v;
            s.1 += v.abs();
            s.2 += 1.0;
        }
    }
    let mut ak: Vec<(usize, f64, f64, f64)> = all_k.into_iter().map(|(k, s)| (k, s.0 / s.2, s.1 / s.2, s.2)).collect();
    ak.sort_by_key(|p| p.0);
    result["err_by_k"] = json!(ak);
    if mech.is_some() {
        result["skips"] = json!(skips);
        result["calls_by_tier"] = json!(by_tier);
        result["k_sum"] = json!(k_sum);
        result["m_used"] = json!(g.adj.iter().map(Vec::len).sum::<usize>() / 2);
        // effective parallelism: mean nodes called per executed round = N^lambda (sync without skips: lambda = 1);
        // a node counts once per round whatever tier it starts at or escalates to
        let per_round = active as f64 / stopped.max(1) as f64;
        result["lambda"] = json!(if per_round > 0.0 && n > 1 { per_round.ln() / (n as f64).ln() } else { 0.0 });
        if !legacy && mech.is_some_and(|m| m.event.is_some() || m.occ) {
            result["effective_width"] = json!(per_round);
            result["normalized_token_overhead"] = json!((per_round > 0.0).then(|| n as f64 / per_round));
        }
        if occ {
            result["stale"] = json!(stale);
        }
    }
    tr.push("result", result.clone());
    tr.flush();
    Ok(Outcome {
        config: cfg.clone(),
        metrics,
        prediction,
        result,
        head: tr.head.clone(),
        trace: trace_path.map(|p| p.display().to_string()).unwrap_or_default(),
    })
}

fn approx(a: &Value, b: &Value, path: &str) -> Result<(), String> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            if (x - y).abs() <= 1e-6 * (1.0 + x.abs().max(y.abs())) {
                Ok(())
            } else {
                Err(format!("{path}: {x} != {y}"))
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().try_for_each(|(k, (u, v))| approx(u, v, &format!("{path}[{k}]")))
        }
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            x.iter().try_for_each(|(k, u)| approx(u, y.get(k).unwrap_or(&Value::Null), &format!("{path}.{k}")))
        }
        _ if a == b => Ok(()),
        _ => Err(format!("{path}: {a} != {b}")),
    }
}

/// Verifies the hash chain, then re-executes the run from the recorded config and replies
/// (no network) and checks every event body matches (floats to 1e-6 relative).
pub fn verify(path: &Path) -> Result<String, String> {
    let ev = read(path)?;
    let head = verify_chain(&ev)?;
    let cfg: Config = serde_json::from_value(ev.first().ok_or("empty trace")?.body["config"].clone())
        .map_err(|e| e.to_string())?;
    let mut replies: Vec<HashMap<(u64, usize), Reply>> = vec![HashMap::new(); tiers(&cfg).len()];
    for e in ev.iter().filter(|e| e.kind == "call") {
        let b = &e.body;
        let rep: Reply = serde_json::from_value(b.clone()).map_err(|e| e.to_string())?;
        let t = b["t"].as_u64().unwrap_or(0) as usize;
        replies.get_mut(t).ok_or("tier out of range")?.insert((b["r"].as_u64().unwrap(), b["i"].as_u64().unwrap() as usize), rep);
    }
    // fresh private dir: create_dir fails if the name exists, so a planted symlink is never followed
    let dir = std::env::temp_dir().join(format!("replay-{}-{}", std::process::id(), &head[..16]));
    std::fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = dir.join("replay.jsonl");
    let agents: Vec<Agent> = replies.into_iter().map(Agent::Replay).collect();
    let legacy = ev.last().is_some_and(|e| e.kind == "result" && e.body.get("effective_width").is_none());
    let res = run_scheduled(&cfg, &agents, Some(&tmp), 1, legacy);
    let re = res.and_then(|_| read(&tmp));
    let _ = std::fs::remove_dir_all(&dir);
    let re = re?;
    if re.len() != ev.len() {
        return Err(format!("replay has {} events, trace has {}", re.len(), ev.len()));
    }
    for (a, b) in ev.iter().zip(&re) {
        if a.kind != b.kind {
            return Err(format!("event {}: kind {} != {}", a.i, a.kind, b.kind));
        }
        // predictions and results may gain keys in newer versions; every recorded key must still replay
        let mut want = b.body.clone();
        if a.kind == "prediction" || a.kind == "result" {
            if let (Some(o), Some(w)) = (a.body.as_object(), want.as_object_mut()) {
                w.retain(|k, _| o.contains_key(k));
            }
        }
        approx(&a.body, &want, &format!("event {} ({})", a.i, a.kind))?;
    }
    Ok(head)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_round_snapshot_occ_traces() {
        let cfg: Config = serde_json::from_value(json!({
            "graph": "rand:32:6:1", "task": "avg", "agent": "exact", "rounds": 3, "seed": 1,
            "mech": {"occ": true, "event": 2}
        })).unwrap();
        let path = std::env::temp_dir().join(format!("legacy-occ-{}.jsonl", std::process::id()));
        let old = run_scheduled(&cfg, &[Agent::Exact], Some(&path), 2, true).unwrap();
        let current = run(&cfg, &[Agent::Exact], None, 2).unwrap();
        assert_ne!(old.result["stale"], current.result["stale"]);
        let result = verify(&path);
        std::fs::remove_file(path).unwrap();
        assert_eq!(result.unwrap(), old.head);
    }
}
