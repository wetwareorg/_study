use swarm::rsi::{run, verify, Config, Critic, Env, Gen, Policy, Swap};
use swarm::trace::{read, verify_chain, Trace};

fn cfg(gen: Gen, critic: Critic, budget: u64) -> Config {
    Config { start: "circ:32:6".into(), gen, critic, budget, seed: 7, why: String::new() }
}

#[test]
fn swaps_keep_the_graph_simple_and_regular() {
    let mut e = Env::parse("circ:40:6").unwrap();
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(1);
    for _ in 0..500 {
        let s = e.random_swap(&mut rng);
        e.apply(s);
    }
    assert_eq!(e.edges.len(), 120);
    for (v, nb) in e.adj.iter().enumerate() {
        assert_eq!(nb.len(), 6);
        assert!(!nb.contains(&v));
    }
    for &(u, v) in &e.edges {
        assert!(e.adj[u].contains(&v) && e.adj[v].contains(&u));
    }
}

#[test]
fn invalid_swaps_are_refused() {
    let e = Env::parse("circ:16:4").unwrap();
    // edges 0 = (0,1) and 1 = (0,2) share vertex 0
    assert!(!e.valid(Swap { i: 0, j: 1, flip: false }));
    assert!(!e.valid(Swap { i: 3, j: 3, flip: true }));
}

#[test]
fn circulant_spectrum_matches_closed_form() {
    // C_n(1,2,3): λ_k = 2 Σ_j cos(2πjk/n); λ₂ is k = 1
    let n = 32;
    let s = Env::parse(&format!("circ:{n}:6")).unwrap().spectrum();
    let l1: f64 = (1..=3).map(|j| 2.0 * (2.0 * std::f64::consts::PI * j as f64 / n as f64).cos()).sum();
    assert!((s.lam2 - l1).abs() < 1e-9);
    assert!((s.gap - (1.0 - l1 / 6.0) / 2.0).abs() < 1e-12);
}

#[test]
fn top_critic_refuses_every_forged_claim() {
    let mut t = Trace::new(None).unwrap();
    let o = run(&cfg(Gen::Liar { by: 0.01 }, Critic::Top, 1000), &mut t).unwrap();
    assert_eq!(o.accepted, 0);
    assert_eq!(o.false_claims_caught, o.proposals);
    assert_eq!(o.end, o.start);
}

#[test]
fn trusting_critic_accepts_harm_the_top_critic_would_not() {
    let mut t = Trace::new(None).unwrap();
    let o = run(&cfg(Gen::Liar { by: 0.01 }, Critic::Trust, 300), &mut t).unwrap();
    assert!(o.accepted > 0 && o.harmful > 0);
}

#[test]
fn gated_rewriting_never_accepts_harm_and_improves_the_circulant() {
    let mut t = Trace::new(None).unwrap();
    let o = run(&cfg(Gen::Search { m: 4 }, Critic::Top, 3000), &mut t).unwrap();
    assert_eq!(o.harmful, 0);
    assert!(o.end.gap > 3.0 * o.start.gap && o.end.kirch < o.start.kirch);
}

#[test]
fn trace_replays_and_rederives_every_verdict() {
    let p = std::env::temp_dir().join(format!("rsi-test-{}.jsonl", std::process::id()));
    let c = cfg(Gen::Rsi { start: Policy { p_fiedler: 0.0, m: 1 }, every: 10, horizon: 40 }, Critic::Top, 3000);
    let mut t = Trace::new(Some(&p)).unwrap();
    let o = run(&c, &mut t).unwrap();
    t.flush();
    let ev = read(&p).unwrap();
    assert_eq!(verify_chain(&ev).unwrap(), o.head);
    let r = verify(&ev).unwrap();
    assert_eq!(r["verdicts_rederived"].as_u64().unwrap(), o.proposals);
    // the same config and seed reproduce the same chain head
    let mut t2 = Trace::new(None).unwrap();
    assert_eq!(run(&c, &mut t2).unwrap().head, o.head);
    std::fs::remove_file(p).ok();
}

#[test]
fn tampered_verdict_breaks_the_chain() {
    let p = std::env::temp_dir().join(format!("rsi-tamper-{}.jsonl", std::process::id()));
    let mut t = Trace::new(Some(&p)).unwrap();
    run(&cfg(Gen::Search { m: 2 }, Critic::Top, 300), &mut t).unwrap();
    t.flush();
    let mut ev = read(&p).unwrap();
    let k = ev.iter().position(|e| e.kind == "verdict").unwrap();
    ev[k].body["accept"] = serde_json::json!(!ev[k].body["accept"].as_bool().unwrap());
    assert!(verify_chain(&ev).is_err());
    std::fs::remove_file(p).ok();
}

#[test]
fn spot_check_with_ban_bounds_the_harm_of_a_liar() {
    let mut t = Trace::new(None).unwrap();
    let o = run(&cfg(Gen::Liar { by: 0.01 }, Critic::Spot { p: 0.1, ban: true }, 4000), &mut t).unwrap();
    assert_eq!(o.false_claims_caught, 1);
    assert_eq!(o.accepted + 1, o.proposals);
}

#[test]
fn forged_policy_proof_is_caught_on_replay() {
    let p = std::env::temp_dir().join(format!("rsi-policy-{}.jsonl", std::process::id()));
    let c = cfg(Gen::Rsi { start: Policy { p_fiedler: 0.0, m: 1 }, every: 10, horizon: 40 }, Critic::Top, 3000);
    let mut t = Trace::new(Some(&p)).unwrap();
    run(&c, &mut t).unwrap();
    t.flush();
    let mut ev = read(&p).unwrap();
    let k = ev.iter().position(|e| e.kind == "policy").expect("a policy switch");
    ev[k].body["claim"][1] = serde_json::json!(ev[k].body["claim"][1].as_f64().unwrap() + 1.0);
    // re-hash so the chain is intact and only the proof is wrong
    let mut prev = "0".repeat(64);
    for e in ev.iter_mut() {
        e.prev = prev.clone();
        e.h = swarm::trace::link(e.i, &e.prev, &e.kind, &e.body);
        prev = e.h.clone();
    }
    assert!(verify_chain(&ev).is_ok());
    assert!(verify(&ev).unwrap_err().contains("policy proof"));
    std::fs::remove_file(p).ok();
}
