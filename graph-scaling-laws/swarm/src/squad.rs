use crate::agent::{exact, parse, Agent, Task};
use crate::complex::{squad_nbrs, Complex};
use crate::run::initial_values;
use rand::seq::{index, SliceRandom};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub vertices: usize,
    pub squads: usize,
    pub anchors: usize,
    pub corrections: usize,
    pub calls: usize,
    pub committed_calls: usize,
    pub failures: usize,
    pub tokens: u64,
    pub billed_tokens: u64,
    pub cost: f64,
    pub checks: usize,
    pub rejected: usize,
    pub drift: f64,
    pub drift_pred: f64,
    pub rms_rel: f64,
}

fn call_jobs<J: Sync, R: Send>(jobs: &[J], workers: usize, call: impl Fn(&J) -> R + Sync) -> Vec<R> {
    if workers == 1 || jobs.len() <= 1 {
        return jobs.iter().map(call).collect();
    }
    let chunk = jobs.len().div_ceil(workers);
    std::thread::scope(|s| {
        let work: Vec<_> = jobs.chunks(chunk).map(|part| {
            let call = &call;
            s.spawn(move || part.iter().map(call).collect::<Vec<_>>())
        }).collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    })
}

/// Run randomly selected shared-edge pairs of three-agent squads. Different pairs in
/// a batch are vertex-disjoint; the two squads of each pair read the same snapshot.
/// Anchors verify and replace proposals rather than bypassing model calls.
pub fn run(c: &Complex, agent: &Agent, seed: u64, rounds: u64, width: usize, anchors: usize, budget: Option<u64>) -> Result<Outcome, String> {
    if c.tri.is_empty() || c.tri.iter().any(|t| t[0] == t[1] || t[1] == t[2])
        || anchors > c.tri.len() || width == 0 || rounds == 0 {
        return Err("need nonempty squads, valid anchor count, and positive rounds and width".into());
    }
    let eligible: Vec<usize> = c.tri.iter().enumerate()
        .filter_map(|(t, tri)| c.tri_edges(tri).iter().any(|&e| c.w[e] > 1).then_some(t))
        .collect();
    if eligible.is_empty() {
        return Err("complex has no shared squad edges".into());
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut verified = vec![false; c.tri.len()];
    for t in index::sample(&mut ChaCha8Rng::seed_from_u64(seed ^ 0xa11c), c.tri.len(), anchors).iter() {
        verified[t] = true;
    }
    let mut x = initial_values(c.n, seed);
    let mean = |x: &[i64]| x.iter().sum::<i64>() as f64 / c.n as f64;
    let rms = |x: &[i64]| {
        let mu = mean(x);
        (x.iter().map(|&v| (v as f64 - mu).powi(2)).sum::<f64>() / c.n as f64).sqrt()
    };
    let (mu0, rms0) = (mean(&x), rms(&x));
    let mut out = Outcome { vertices: c.n, squads: c.tri.len(), anchors, corrections: 0, calls: 0, committed_calls: 0, failures: 0,
        tokens: 0, billed_tokens: 0, cost: 0.0, checks: 0, rejected: 0, drift: 0.0, drift_pred: 0.0, rms_rel: 0.0 };
    let mut nbrs = Vec::new();
    let spends_tokens = match agent {
        Agent::Llm { .. } => true,
        Agent::Replay(replies) => replies.values().any(|rep| rep.ptok > 0 || rep.ctok > 0),
        Agent::Exact | Agent::Noisy { .. } => false,
    };
    'rounds: for r in 1..=rounds {
        if spends_tokens && budget.is_some_and(|cap| out.tokens >= cap) {
            break;
        }
        let mut busy = vec![false; c.n];
        let mut pairs = Vec::new();
        for _ in 0..width.saturating_mul(8) {
            let a = eligible[rng.gen_range(0..eligible.len())];
            squad_nbrs(c, a, &mut nbrs);
            let b = *nbrs.choose(&mut rng).ok_or("shared edge has no peer")? as usize;
            let vertices = c.tri[a].iter().chain(c.tri[b].iter()).map(|&v| v as usize);
            if vertices.clone().any(|v| busy[v]) {
                continue;
            }
            for v in vertices { busy[v] = true; }
            pairs.push([a, b]);
            if pairs.len() == width { break; }
        }
        let jobs: Vec<usize> = pairs.iter().flatten().copied().collect();
        let replies = call_jobs(&jobs, width, |&t| {
            let inp = c.tri[t].map(|v| x[v as usize]);
            agent.call(Task::Avg, r, t, &inp)
        });
        out.calls += replies.len();
        out.billed_tokens += replies.iter().map(|rep| rep.ptok + rep.ctok).sum::<u64>();
        out.cost += replies.iter().map(|rep| rep.cost).sum::<f64>();
        if replies.iter().any(|rep| rep.raw.starts_with("ERR ")) {
            return Err(replies.into_iter().find(|rep| rep.raw.starts_with("ERR ")).unwrap().raw);
        }
        let audit = rng.gen_range(0..pairs.len());
        for (j, (&pair, reps)) in pairs.iter().zip(replies.chunks_exact(2)).enumerate() {
            let tokens = reps.iter().map(|rep| rep.ptok + rep.ctok).sum::<u64>();
            if budget.is_some_and(|cap| out.tokens + tokens > cap) {
                break 'rounds;
            }
            out.tokens += tokens;
            out.committed_calls += 2;
            let votes = pair.map(|t| c.tri[t].map(|v| x[v as usize]));
            let mut proposed = [None; 2];
            for (i, &t) in pair.iter().enumerate() {
                let ex = exact(Task::Avg, &votes[i]);
                let parsed = parse(Task::Avg, &reps[i].raw);
                out.failures += parsed.is_none() as usize;
                let value = parsed.map(|v| v.clamp(*votes[i].iter().min().unwrap(), *votes[i].iter().max().unwrap()));
                proposed[i] = if verified[t] {
                    let corrected = ex.round() as i64;
                    out.corrections += (value != Some(corrected)) as usize;
                    Some(corrected)
                } else { value };
                if let Some(value) = proposed[i] {
                    out.drift_pred += (1.5 * (value as f64 - ex) / c.n as f64).powi(2);
                }
            }
            // Each squad publishes its candidate shared-edge endpoint values. Check the
            // two independent views, not the reconciled boundary.
            if j == audit && proposed.iter().all(Option::is_some) {
                out.checks += 1;
                out.rejected += (proposed[0] != proposed[1]) as usize;
            }
            for (i, &u) in c.tri[pair[0]].iter().enumerate() {
                let v = votes[0][i];
                let peer = if c.tri[pair[1]].contains(&u) { proposed[1] } else { None };
                let z = proposed[0].unwrap_or(v) + peer.unwrap_or(v);
                x[u as usize] = (z as f64 / 2.0).round() as i64;
            }
            for (i, &u) in c.tri[pair[1]].iter().enumerate() {
                if !c.tri[pair[0]].contains(&u) {
                    let v = votes[1][i];
                    x[u as usize] = ((proposed[1].unwrap_or(v) + v) as f64 / 2.0).round() as i64;
                }
            }
        }
    }
    out.drift = mean(&x) - mu0;
    out.drift_pred = out.drift_pred.sqrt();
    out.rms_rel = if rms0 > 0.0 { rms(&x) / rms0 } else { 0.0 };
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::call_jobs;
    use std::collections::HashSet;

    #[test]
    fn squad_calls_use_at_most_the_requested_workers_and_retain_order() {
        let jobs = [0, 1, 2, 3];
        for workers in [1, 2] {
            let replies = call_jobs(&jobs, workers, |&n| (n, std::thread::current().id()));
            assert_eq!(replies.iter().map(|reply| reply.0).collect::<Vec<_>>(), jobs);
            assert_eq!(replies.iter().map(|reply| reply.1).collect::<HashSet<_>>().len(), workers);
        }
    }
}
