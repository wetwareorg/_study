//! Objective tests over the ledger of runs. Each test compares a prediction the measure agent
//! wrote before the run with what the swarm did, and passes or fails on a fixed threshold.
use crate::agent::{parse, Task};
use crate::run::Outcome;
use crate::trace::read;
use std::path::Path;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn ranks(v: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|&a, &b| v[a].partial_cmp(&v[b]).unwrap());
    let mut r = vec![0.0; v.len()];
    let mut i = 0;
    while i < idx.len() {
        let mut j = i;
        while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[i]] {
            j += 1;
        }
        for &k in &idx[i..=j] {
            r[k] = (i + j) as f64 / 2.0;
        }
        i = j + 1;
    }
    r
}

pub fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let cov: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let vx: f64 = x.iter().map(|a| (a - mx).powi(2)).sum();
    let vy: f64 = y.iter().map(|b| (b - my).powi(2)).sum();
    if vx == 0.0 || vy == 0.0 {
        return f64::NAN;
    }
    cov / (vx * vy).sqrt()
}

pub fn spearman(x: &[f64], y: &[f64]) -> f64 {
    pearson(&ranks(x), &ranks(y))
}

fn f(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn is_llm(o: &Outcome) -> bool {
    o.config.agent.starts_with("llm:")
}

pub struct Test {
    pub id: &'static str,
    pub claim: &'static str,
    pub stat: String,
    pub n: usize,
    pub pass: Option<bool>,
}

pub fn tests(runs: &[Outcome]) -> Vec<Test> {
    // the objective tests are about the plain round loop; mechanics are scored by `mech_table`
    let runs: Vec<Outcome> = runs.iter().filter(|o| o.config.mech.is_none()).cloned().collect();
    let runs = &runs[..];
    let mut out = vec![];
    let avg: Vec<&Outcome> = runs.iter().filter(|o| o.prediction.get("rounds_1pct").is_some()).collect();
    let max: Vec<&Outcome> = runs.iter().filter(|o| o.prediction.get("rounds_all").is_some()).collect();
    // unfinished runs rank after every finisher: censor at the largest round limit in the ledger
    let cap = runs.iter().map(|o| o.config.rounds).max().unwrap_or(0) as f64 + 1.0;
    let censor = |_: &Outcome, v: &Value| f(v).unwrap_or(cap);

    // T1 reach (max): exact agents finish in exactly ecc(argmax) rounds
    let ex: Vec<_> = max.iter().filter(|o| !is_llm(o)).collect();
    let eq = ex.iter().filter(|o| o.result["r_all"] == o.prediction["rounds_all"]).count();
    out.push(Test { id: "T1a", claim: "max flooding (exact agents) finishes in ecc(argmax) rounds", stat: format!("{eq}/{} equal", ex.len()), n: ex.len(), pass: (!ex.is_empty()).then_some(eq == ex.len()) });
    let ll: Vec<_> = max.iter().filter(|o| is_llm(o)).collect();
    let done = ll.iter().filter(|o| o.result["r_all"].is_number()).count();
    let frac = ll.iter().map(|o| f(&o.result["frac_max_final"]).unwrap_or(0.0)).sum::<f64>() / ll.len().max(1) as f64;
    out.push(Test { id: "T1b", claim: "LLM max flooding reaches every agent within the run (>= 70% of runs)", stat: format!("{done}/{} complete, mean final fraction holding the max = {frac:.2}", ll.len()), n: ll.len(), pass: (ll.len() >= 4).then_some(done * 10 >= ll.len() * 7) });
    let cl: Vec<_> = ll.iter().filter(|o| o.result["r_all"].is_number()).collect();
    let (p, y): (Vec<f64>, Vec<f64>) = cl.iter().map(|o| (f(&o.prediction["rounds_all"]).unwrap(), f(&o.result["r_all"]).unwrap())).unzip();
    let rho = spearman(&p, &y);
    out.push(Test { id: "T1c", claim: "completed LLM max runs: rounds rank with ecc(argmax) (rho >= 0.7)", stat: format!("rho = {rho:.2}"), n: cl.len(), pass: (cl.len() >= 4).then_some(rho >= 0.7) });

    // T2 reach (avg): rounds to 1% match ln100 / ln(1/slem) for noise-free agents
    let ex: Vec<_> = avg.iter().filter(|o| o.config.agent == "exact" && o.result["r10"].is_number()).collect();
    let ok = ex.iter().filter(|o| (f(&o.result["r10"]).unwrap() - f(&o.prediction["rounds_10pct_x0"]).unwrap_or(f64::INFINITY)).abs() <= 1.0).count();
    out.push(Test { id: "T2a", claim: "exact (integer-rounded) averaging: rounds to 10% within 1 round of the real-valued operator on the same x0", stat: format!("{ok}/{} within 1", ex.len()), n: ex.len(), pass: (!ex.is_empty()).then_some(ok * 10 >= ex.len() * 9) });
    let ok = ex.iter().filter(|o| {
        let (y, p) = (f(&o.result["r10"]).unwrap(), f(&o.prediction["rounds_10pct"]).unwrap_or(f64::INFINITY));
        (y - p).abs() <= 1.0f64.max(0.25 * p)
    }).count();
    out.push(Test { id: "T2a'", claim: "exact averaging: rounds to 10% within max(1, 25%) of the eigenmode expectation over random x0", stat: format!("{ok}/{} within", ex.len()), n: ex.len(), pass: (!ex.is_empty()).then_some(ok * 10 >= ex.len() * 9) });
    let ll: Vec<_> = avg.iter().filter(|o| is_llm(o)).collect();
    let (p, y): (Vec<f64>, Vec<f64>) = ll.iter().map(|o| (f(&o.prediction["rounds_10pct"]).unwrap_or(1e9), censor(o, &o.result["r10"]))).unzip();
    let rho = spearman(&p, &y);
    out.push(Test { id: "T2b", claim: "LLM averaging: rounds to 10% rank with the spectral prediction (rho >= 0.7)", stat: format!("rho = {rho:.2}"), n: ll.len(), pass: (ll.len() >= 4).then_some(rho >= 0.7) });
    // S_vn is recomputed from the graph so ledgers written before the trace(L) fix score correctly
    let svn = |o: &Outcome| crate::graph::parse(&o.config.graph).map(|g| crate::measure::measure(&g).s_vn).unwrap_or(o.metrics.s_vn);
    let (s, y2): (Vec<f64>, Vec<f64>) = ll.iter().map(|o| (svn(o) - (o.metrics.n as f64).log2(), censor(o, &o.result["r10"]))).unzip();
    let rho_s = spearman(&s, &y2);
    let (gp, y3): (Vec<f64>, Vec<f64>) = ll.iter().map(|o| (o.metrics.gap, censor(o, &o.result["r10"]))).unzip();
    let rho_g = spearman(&gp, &y3);
    out.push(Test { id: "T2c", claim: "control: S_vn - log2 n predicts rounds worse than the spectral prediction (|rho_S| < rho_pred); raw gap shown for reference", stat: format!("rho_S = {rho_s:.2} vs rho_pred = {rho:.2} (raw gap rho = {rho_g:.2})"), n: ll.len(), pass: (ll.len() >= 4).then_some(rho_s.abs() < rho) });

    // T3 noise: steady-state disagreement = sum_i c_i sigma_i^2 (Xiao-Boyd-Kim, pi-weighted)
    for (id, claim, pick, tol) in [
        ("T3a", "noisy:sigma agents: steady MSD within 1.5x of prediction", false, 1.5f64),
        ("T3b", "LLM agents: steady MSD within 3x of prediction", true, 3.0),
    ] {
        let rs: Vec<_> = avg.iter().filter(|o| is_llm(o) == pick && o.config.agent != "exact"
            && f(&o.result["msd_pred"]).map_or(false, |p| p > 1e-9)).collect();
        let lr: Vec<f64> = rs.iter().map(|o| (f(&o.result["msd_ss"]).unwrap().max(1e-9) / f(&o.result["msd_pred"]).unwrap()).ln()).collect();
        let ok = lr.iter().filter(|l| l.abs() <= tol.ln()).count();
        let med = { let mut s = lr.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap()); s.get(s.len() / 2).copied().unwrap_or(f64::NAN) };
        out.push(Test { id, claim, stat: format!("{ok}/{} within, median obs/pred = {:.2}", rs.len(), med.exp()), n: rs.len(), pass: (!rs.is_empty()).then_some(ok * 10 >= rs.len() * 7) });
    }
    let rs: Vec<_> = avg.iter().filter(|o| is_llm(o) && o.result["msd_pred"].is_number()).collect();
    let (p, y): (Vec<f64>, Vec<f64>) = rs.iter().map(|o| (f(&o.result["msd_pred"]).unwrap(), f(&o.result["msd_ss"]).unwrap())).unzip();
    let rho = spearman(&p, &y);
    out.push(Test { id: "T3c", claim: "LLM agents: steady MSD ranks with prediction (rho >= 0.7)", stat: format!("rho = {rho:.2}"), n: rs.len(), pass: (rs.len() >= 4).then_some(rho >= 0.7) });
    let (p, y): (Vec<f64>, Vec<f64>) = rs.iter().map(|o| (o.metrics.kirch, f(&o.result["msd_ss"]).unwrap())).unzip();
    let rho_k = spearman(&p, &y);
    out.push(Test { id: "T3d", claim: "LLM agents: steady MSD ranks with tr(L+)/n alone (rho >= 0.5)", stat: format!("rho = {rho_k:.2}"), n: rs.len(), pass: (rs.len() >= 4).then_some(rho_k >= 0.5) });

    // T6 consensus drift: LLM errors shrink once neighbours agree, so they move the consensus value instead
    let rs: Vec<_> = avg.iter().filter(|o| is_llm(o) && f(&o.result["drift_pred"]).map_or(false, |p| p > 1e-9)).collect();
    let lr: Vec<f64> = rs.iter().map(|o| (f(&o.result["drift"]).unwrap().abs().max(1e-3) / f(&o.result["drift_pred"]).unwrap()).ln()).collect();
    let ok = lr.iter().filter(|l| l.abs() <= 3f64.ln()).count();
    let med = { let mut s = lr.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap()); s.get(s.len() / 2).copied().unwrap_or(f64::NAN) };
    out.push(Test { id: "T6a", claim: "LLM drift |pi-mean(final) - pi-mean(x0)| within 3x of independent-error sqrt(sum pi_i^2 e_it^2)", stat: format!("{ok}/{} within, median obs/pred = {:.2}", rs.len(), med.exp()), n: rs.len(), pass: (rs.len() >= 4).then_some(ok * 10 >= rs.len() * 7) });
    let (p, y): (Vec<f64>, Vec<f64>) = rs.iter().map(|o| (f(&o.prediction["pi2"]).unwrap_or(0.0), f(&o.result["drift"]).unwrap().abs())).unzip();
    let rho = spearman(&p, &y);
    out.push(Test { id: "T6b", claim: "LLM drift ranks with sum pi_i^2 (hubs concentrate error; rho >= 0.5)", stat: format!("rho = {rho:.2}"), n: rs.len(), pass: (rs.len() >= 4).then_some(rho >= 0.5) });

    // T4 load: round-1 inputs are iid uniform on every graph, so round-1 error depends only on k (read from traces)
    let mut by_model: BTreeMap<String, BTreeMap<usize, (f64, f64, f64)>> = BTreeMap::new();
    for o in avg.iter().filter(|o| is_llm(o)) {
        let Ok(ev) = read(Path::new(&o.trace)) else { continue };
        for b in ev.iter().filter(|e| e.kind == "call" && e.body["r"] == 1).map(|e| &e.body) {
            let err = f(&b["got"]).unwrap() - f(&b["exact"]).unwrap();
            let s = by_model.entry(o.config.agent.clone()).or_default().entry(b["k"].as_u64().unwrap() as usize).or_default();
            *s = (s.0 + err.abs(), s.1 + err, s.2 + 1.0);
        }
    }
    for (m, ks) in &by_model {
        let (k, e): (Vec<f64>, Vec<f64>) = ks.iter().map(|(&k, s)| (k as f64, s.0 / s.2)).unzip();
        let rho = spearman(&k, &e);
        let pts: Vec<String> = ks.iter().map(|(k, s)| format!("{k}:{:.0}/{:+.0}", s.0 / s.2, s.1 / s.2)).collect();
        out.push(Test { id: "T4", claim: "load: round-1 mean |error| per call rises with inputs k (rho >= 0.7)", stat: format!("{m}: rho = {rho:.2} [k: |err|/bias {}]", pts.join(" ")), n: ks.len(), pass: (ks.len() >= 4).then_some(rho >= 0.7) });
    }

    // T5 token-optimal degree on random regular graphs (ideal: d = 7 -> 6 or 8 for even d)
    let mut groups: BTreeMap<(String, usize), Vec<(usize, f64)>> = BTreeMap::new();
    for o in avg.iter().filter(|o| is_llm(o) && o.config.graph.starts_with("rand:")) {
        if let Some(t) = f(&o.result["tokens_r10"]) {
            groups.entry((o.config.agent.clone(), o.metrics.n)).or_default().push((o.metrics.dmax, t));
        }
    }
    for ((a, n), v) in groups {
        let mut by_d: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
        for (d, t) in v {
            by_d.entry(d).or_default().push(t);
        }
        if by_d.len() < 3 {
            continue;
        }
        let means: Vec<(usize, f64)> = by_d.iter().map(|(&d, t)| (d, t.iter().sum::<f64>() / t.len() as f64)).collect();
        let best = means.iter().min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap().0;
        let pts: Vec<String> = means.iter().map(|(d, t)| format!("{d}:{t:.0}")).collect();
        out.push(Test { id: "T5", claim: "tokens to 10% on rand:n:d is lowest at d in 4..=10", stat: format!("{a} n={n}: best d = {best} [d:tokens {}]", pts.join(" ")), n: means.len(), pass: Some((4..=10).contains(&best)) });
    }
    out
}

pub fn table(runs: &[Outcome]) -> String {
    let mut s = String::from("| id | ok | n | claim | statistic |\n|---|---|---|---|---|\n");
    for t in tests(runs) {
        let ok = match t.pass { Some(true) => "pass", Some(false) => "FAIL", None => "-" };
        s += &format!("| {} | {} | {} | {} | {} |\n", t.id, ok, t.n, t.claim, t.stat);
    }
    s
}

pub fn runs_table(runs: &[Outcome]) -> String {
    let mut s = String::from("| # | graph | task | agent | rounds | pred | r10/r_all | msd_ss | msd_pred | drift | drift_pred | tokens | $ |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (k, o) in runs.iter().enumerate() {
        let r = &o.result;
        let num = |v: &Value| v.as_f64().map_or("-".into(), |x| if x.fract() == 0.0 && x.abs() < 1e9 { format!("{x}") } else { format!("{x:.3}") });
        let pred = o.prediction.get("rounds_1pct").or(o.prediction.get("rounds_all")).cloned().unwrap_or(json!(null));
        let reach = if r.get("r10").is_some() { &r["r10"] } else { &r["r_all"] };
        s += &format!("| {k} | {} | {:?} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.4} |\n",
            o.config.graph, o.config.task, o.config.agent.trim_start_matches("llm:"), r["rounds_run"], num(&pred), num(reach),
            num(&r["msd_ss"]), num(&r["msd_pred"]), num(&r["drift"]), num(&r["drift_pred"]), r["tokens"], r["cost"].as_f64().unwrap_or(0.0));
    }
    s
}

/// Robust statistic of a sample of |error|s for `curve`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Stat {
    /// the raw mean (the original calibration, sensitive to unclamped outliers)
    Mean,
    /// mean after dropping the top and bottom 10%
    Trimmed,
    Median,
    P90,
}

pub fn robust(v: &mut [f64], stat: Stat) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    let q = |p: f64| v[((p * (n - 1) as f64).round() as usize).min(n - 1)];
    match stat {
        Stat::Mean => v.iter().sum::<f64>() / n as f64,
        Stat::Trimmed => {
            let cut = n / 10;
            let w = &v[cut..n - cut];
            w.iter().sum::<f64>() / w.len() as f64
        }
        Stat::Median => q(0.5),
        Stat::P90 => q(0.9),
    }
}

/// Calibrated |error| by inputs k per agent and task, from round-1 calls (round-1 inputs are
/// iid, so error depends only on k). Feeds `Mech::curve`.
///
/// With `post_prune`, read only runs whose mechanics prune the graph, so the curve is
/// measured at the degrees the pruned graph actually has (issue #10); only each node's first
/// call counts, keyed by the tier it was routed to.
pub fn curve(runs: &[Outcome], task: Task, stat: Stat, post_prune: bool) -> BTreeMap<String, Vec<(usize, f64)>> {
    let mut acc: BTreeMap<String, BTreeMap<usize, Vec<f64>>> = BTreeMap::new();
    for o in runs.iter().filter(|o| o.config.task == task) {
        let pruned = o.config.mech.as_ref().is_some_and(|m| m.prune.is_some());
        if if post_prune { !pruned } else { o.config.mech.is_some() } {
            continue;
        }
        let tiers = crate::run::tiers(&o.config);
        let Ok(ev) = read(Path::new(&o.trace)) else { continue };
        let mut seen = std::collections::HashSet::new();
        for b in ev.iter().filter(|e| e.kind == "call" && e.body["r"] == 1).map(|e| &e.body) {
            // a node's first call of the round, at whatever tier it was routed to; later calls are
            // escalations, which see only replies the rung below failed (a biased sample)
            if !seen.insert(b["i"].as_u64()) {
                continue;
            }
            // the unclamped reply, as the local check (M2) parses it; failed calls carry no error
            let Some(v) = b["raw"].as_str().and_then(|r| parse(task, r)) else { continue };
            let agent = tiers[b["t"].as_u64().unwrap_or(0) as usize].clone();
            acc.entry(agent).or_default().entry(b["k"].as_u64().unwrap() as usize).or_default()
                .push({
                    let e = (v as f64 - f(&b["exact"]).unwrap()).abs();
                    if task == Task::Mode { (e > 0.0) as u8 as f64 } else { e }
                });
        }
    }
    acc.into_iter().map(|(a, ks)| (a, ks.into_iter().map(|(k, mut e)| (k, robust(&mut e, stat))).collect())).collect()
}

/// Mean and 95% normal-approximation half-width.
fn ci(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    if v.len() < 2 {
        return (m, f64::NAN);
    }
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    (m, 1.96 * sd / n.sqrt())
}

/// tokens and $ to reach `target` (avg: rms fraction such as "0.1"; max: "all"). Ledgers written
/// before `tokens_to_error` existed fall back to `tokens_r10` and the run's mean $/token.
fn to_error(o: &Outcome, target: &str) -> Option<(f64, f64)> {
    let r = &o.result;
    if let (Some(t), Some(c)) = (f(&r["tokens_to_error"][target]), f(&r["cost_to_error"][target])) {
        return Some((t, c));
    }
    if r.get("tokens_to_error").is_some() {
        return None;
    }
    let t = match (o.config.task, target) {
        (Task::Avg, "0.1") => f(&r["tokens_r10"])?,
        (Task::Max | Task::Mode, "all") if r["r_all"].is_number() => f(&r["tokens"])?,
        _ => return None,
    };
    let per = f(&r["cost"]).unwrap_or(0.0) / f(&r["tokens"]).filter(|x| *x > 0.0).unwrap_or(1.0);
    Some((t, t * per))
}

/// Equal-budget comparison of mechanics (issue #10): for each (graph, task, first agent) and
/// mechanic, over all seeds, the share of runs that reach the target and the mean tokens and $
/// to get there with 95% intervals. A row is on the Pareto front when no other mechanic on the
/// same graph reaches the target at least as often for at most the same mean $, strictly better
/// in one.
/// Whether the run's ledger row can say if it reached `target` (older rows only know 0.1 / all).
fn measured(o: &Outcome, target: &str) -> bool {
    o.result.get("tokens_to_error").is_some() || matches!((o.config.task, target), (Task::Avg, "0.1") | (Task::Max | Task::Mode, "all"))
}

pub fn pareto_table(runs: &[Outcome], target: &str) -> String {
    pareto_table_with_budget(runs, target, None)
}

pub fn pareto_table_with_budget(runs: &[Outcome], target: &str, budget: Option<u64>) -> String {
    let mut groups: BTreeMap<(String, String, String), BTreeMap<String, Vec<&Outcome>>> = BTreeMap::new();
    for o in runs.iter().filter(|o| o.config.mech.is_some()) {
        let c = &o.config;
        let tgt_ok = matches!((c.task, target), (Task::Max | Task::Mode, "all") | (Task::Avg, _)) && !(c.task == Task::Avg && target == "all");
        if !tgt_ok || !measured(o, target) {
            continue;
        }
        // one run per seed: the latest, if a suite was appended to a ledger that already had it
        let seeds = groups.entry((c.graph.clone(), format!("{:?}", c.task), c.agent.clone())).or_default()
            .entry(c.mech.as_ref().unwrap().name.clone()).or_default();
        seeds.retain(|p| p.config.seed != c.seed);
        seeds.push(o);
    }
    let mut s = budget.map_or_else(String::new, |b| format!("Common budget: {b} tokens; runs that never reach the target are misses.\n\n"));
    s += &format!("| graph | task | agent | mech | seeds | reach {target} | tokens to {target} (95% CI) | $ to {target} (95% CI) | pareto |\n|---|---|---|---|---|---|---|---|---|\n");
    for ((g, task, agent), mechs) in groups {
        let rows: Vec<(String, usize, f64, (f64, f64), (f64, f64))> = mechs.iter().map(|(m, os)| {
            let hit: Vec<(f64, f64)> = os.iter().filter_map(|o| to_error(o, target))
                .filter(|(t, _)| budget.is_none_or(|b| *t <= b as f64)).collect();
            let (t, c): (Vec<f64>, Vec<f64>) = hit.iter().copied().unzip();
            let reach = hit.len() as f64 / os.len() as f64;
            let none = (f64::NAN, f64::NAN);
            (m.clone(), os.len(), reach, if t.is_empty() { none } else { ci(&t) }, if c.is_empty() { none } else { ci(&c) })
        }).collect();
        for (m, n, reach, (tm, th), (cm, ch)) in &rows {
            let dominated = rows.iter().any(|(m2, _, r2, _, (c2, _))| m2 != m && c2.is_finite()
                && (!cm.is_finite() || (*r2 >= *reach && *c2 <= *cm && (*r2 > *reach || *c2 < *cm))));
            let front = cm.is_finite() && !dominated;
            let pm = |m: f64, h: f64, p: usize| if !m.is_finite() { "-".to_string() } else if h.is_finite() { format!("{m:.p$} ± {h:.p$}") } else { format!("{m:.p$}") };
            s += &format!("| {g} | {task} | {} | {m} | {n} | {reach:.2} | {} | {} | {} |\n", agent.trim_start_matches("llm:"),
                pm(*tm, *th, 0), pm(*cm, *ch, 5), if front { "yes" } else { "" });
        }
    }
    s
}

/// Mechanics vs. their baseline: the run with the same graph, task, first agent and seed whose
/// mechanics are named "base" (all switches off, so it records the same counters).
pub fn mech_table(runs: &[Outcome]) -> String {
    let mut s = String::from("| graph | task | agent | seed | mech | m | calls | skips | by tier | inputs | tokens | $ | reach | drift | inputs/base | calls/base | $/base |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let reach = |o: &Outcome| {
        let r = &o.result;
        if r.get("r10").is_some() { r["r10"].clone() } else { r["r_all"].clone() }
    };
    for o in runs.iter().filter(|o| o.config.mech.is_some()) {
        let c = &o.config;
        let m = c.mech.as_ref().unwrap();
        let base = runs.iter().find(|b| {
            b.config.mech.as_ref().is_some_and(|m| m.name == "base") && b.config.graph == c.graph && b.config.task == c.task && b.config.agent == c.agent && b.config.seed == c.seed
        });
        let rel = |key: &str| base.and_then(|b| Some(f(&o.result[key])? / f(&b.result[key])?)).filter(|x| x.is_finite()).map_or("-".into(), |x| format!("{x:.2}"));
        s += &format!("| {} | {:?} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.4} | {} | {} | {} | {} | {} |\n",
            c.graph, c.task, c.agent.trim_start_matches("llm:"), c.seed, m.name, o.result["m_used"], o.result["calls"], o.result["skips"], o.result["calls_by_tier"], o.result["k_sum"],
            o.result["tokens"], f(&o.result["cost"]).unwrap_or(0.0), reach(o), f(&o.result["drift"]).map_or("-".into(), |x| format!("{x:.2}")), rel("k_sum"), rel("calls"), rel("cost"));
    }
    s
}

/// Synchronous vs. event-gated / OCC rounds (issue #8): each gated run against the "base" run
/// with the same graph, task, agent and seed. Calls and inputs to 10% count local agents too
/// (they spend no tokens); lambda is ln(mean calls per round) / ln N.
pub fn async_table(runs: &[Outcome]) -> String {
    let mut s = String::from("| graph | agent | seed | mech | calls to 0.1 | inputs to 0.1 | tokens to 0.1 | vs base (inputs) | vs base (tokens) | N^lambda | N^(1-lambda) | stale | final error | base final error |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let ki = |o: &Outcome| o.result["calls_inputs_to_error"]["0.1"].as_array().map(|a| (f(&a[0]).unwrap_or(f64::NAN), f(&a[1]).unwrap_or(f64::NAN)));
    let num = |v: Option<f64>, p: usize| v.filter(|x| x.is_finite()).map_or("-".to_string(), |x| format!("{x:.p$}"));
    for o in runs.iter().filter(|o| o.config.mech.as_ref().is_some_and(|m| m.event.is_some() || m.occ)) {
        let c = &o.config;
        let base = runs.iter().rev().find(|b| b.config.mech.as_ref().is_some_and(|m| m.name == "base")
            && b.config.graph == c.graph && b.config.task == c.task && b.config.agent == c.agent && b.config.seed == c.seed);
        let (k, kb) = (ki(o), base.and_then(ki));
        let token_ratio = f(&o.result["tokens_to_error"]["0.1"]).zip(base.and_then(|b| f(&b.result["tokens_to_error"]["0.1"])))
            .and_then(|(a, b)| (b > 0.0).then_some(a / b));
        s += &format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n", c.graph, c.agent.trim_start_matches("llm:"), c.seed,
            c.mech.as_ref().unwrap().name, num(k.map(|x| x.0), 0), num(k.map(|x| x.1), 0), num(f(&o.result["tokens_to_error"]["0.1"]), 0),
            num(k.zip(kb).map(|(a, b)| a.1 / b.1), 2), num(token_ratio, 2), num(f(&o.result["effective_width"]), 2),
            num(f(&o.result["normalized_token_overhead"]), 2), o.result["stale"],
            num(f(&o.result["final_err_true"]), 2), num(base.and_then(|b| f(&b.result["final_err_true"])), 2));
    }
    s
}
