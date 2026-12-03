use swarm::complex::{audit, dist_to_coboundary, h1, h1_sketch, link, parity_reject, parse_complex, report};

#[test]
fn depleted_squad_budget_does_not_launch_an_extra_batch() {
    use swarm::agent::{Agent, Reply};
    let c = parse_complex("torus:3").unwrap();
    let replies = (1..=2).flat_map(|r| (0..c.tri.len()).map(move |t| ((r, t), Reply {
        raw: "500".into(), ptok: 20, ctok: 1, cost: 0.001, ms: 0,
    }))).collect();
    let model = Agent::Replay(replies);
    for (budget, calls) in [(0, 0), (42, 2)] {
        let o = swarm::squad::run(&c, &model, 1, 2, 1, 0, Some(budget)).unwrap();
        assert_eq!(o.calls, calls);
        assert_eq!(o.billed_tokens, budget);
        assert_eq!(o.tokens, budget);
    }
    let local = swarm::squad::run(&c, &Agent::Exact, 1, 2, 1, 0, Some(0)).unwrap();
    assert_eq!(local.calls, 4);
}

#[test]
fn unparseable_squad_replies_do_not_cast_votes() {
    use swarm::agent::{Agent, Reply};
    let c = parse_complex("torus:3").unwrap();
    let model = Agent::Replay((0..c.tri.len()).map(|t| ((1, t), Reply {
        raw: "not an integer".into(), ptok: 20, ctok: 1, cost: 0.001, ms: 0,
    })).collect());
    let unanchored = swarm::squad::run(&c, &model, 1, 1, 1, 0, None).unwrap();
    assert_eq!(unanchored.failures, 2);
    assert_eq!(unanchored.committed_calls, 2);
    assert_eq!(unanchored.checks, 0);
    assert_eq!(unanchored.drift, 0.0);
    assert_eq!(unanchored.drift_pred, 0.0);
    assert_eq!(unanchored.rms_rel, 1.0);
    let anchored = swarm::squad::run(&c, &model, 1, 1, 1, c.tri.len(), None).unwrap();
    assert_eq!(anchored.failures, 2);
    assert_eq!(anchored.corrections, 2);
    assert_eq!(anchored.checks, 1);
    assert!(anchored.rms_rel < 1.0);
}

#[test]
fn anchors_correct_squad_replies_at_the_same_token_budget() {
    use swarm::agent::{Agent, Reply};
    let c = parse_complex("torus:8").unwrap();
    let replies = (1..=4).flat_map(|r| (0..c.tri.len()).map(move |t| ((r, t), Reply {
        raw: "1024".into(), ptok: 20, ctok: 1, cost: 0.001, ms: 0,
    }))).collect();
    let model = Agent::Replay(replies);
    let unanchored = swarm::squad::run(&c, &model, 4, 4, 4, 0, Some(210)).unwrap();
    let anchored = swarm::squad::run(&c, &model, 4, 4, 4, c.tri.len(), Some(210)).unwrap();
    assert_eq!(unanchored.tokens, 210);
    assert_eq!(unanchored.tokens, anchored.tokens);
    assert_eq!(unanchored.billed_tokens, anchored.billed_tokens);
    assert_eq!(unanchored.calls, anchored.calls);
    assert_eq!(anchored.committed_calls, 10);
    assert!(anchored.billed_tokens > anchored.tokens);
    assert_eq!(unanchored.checks, anchored.checks);
    assert!((1..=2).contains(&anchored.checks));
    assert!(anchored.corrections > 0);
    assert!(anchored.drift.abs() < unanchored.drift.abs());
}

#[test]
fn torus_has_hexagon_links_and_two_dim_h1() {
    let c = parse_complex("torus:8").unwrap();
    assert_eq!((c.n, c.edges(), c.tri.len()), (64, 192, 128));
    let (vals, comps) = link(&c, 0);
    assert_eq!(comps, 1);
    assert!((vals[1] - 0.5).abs() < 1e-9);
    let (dim, z) = h1(&c).unwrap();
    assert_eq!(dim, 2);
    let z = z.unwrap();
    // a nontrivial cocycle passes every squad parity check yet is far from any coboundary
    assert_eq!(parity_reject(&c, &z), 0.0);
    assert!(dist_to_coboundary(&c, &z) >= 8);
}

#[test]
fn ko_link_gap_matches_kaufman_oppenheim() {
    // EL_3(F2[t]/t^2): |SL_3(F2)| * 2^8 squads, every link connected, link λ₂ = 1/√2 = 1/√q
    let c = parse_complex("ko:100").unwrap();
    assert_eq!(c.tri.len(), 168 * 256);
    let r = report(&c, 64, 1);
    assert!(r.pure);
    assert_eq!(r.squads_per_edge, (4, 4));
    assert!((r.link_l2 - 0.5f64.sqrt()).abs() < 1e-6);
    assert!(r.skel_l2 < 0.6);
}

#[test]
fn random_squads_have_no_overlap_to_audit() {
    let c = parse_complex("rand3:3000:4:1").unwrap();
    assert!(!report(&c, 64, 1).pure);
    assert!(audit(&c, &[0.1], 2)[0] < 1e-9);
}

#[test]
fn ko_coalitions_cannot_hide_but_torus_ones_can() {
    let fr = [0.01, 0.1];
    let t = audit(&parse_complex("torus:128").unwrap(), &fr, 2);
    let k = audit(&parse_complex("ko:100").unwrap(), &fr, 2);
    assert!(t[1] < 0.1 && k[1] > 0.5, "torus {t:?} ko {k:?}");
}

#[test]
fn h1_past_128_free_variables() {
    // torus:24 has 1 728 edges and 1 152 squads: rank leaves well over 128 free variables
    let c = parse_complex("torus:24").unwrap();
    let (dim, z) = h1(&c).unwrap();
    assert_eq!(dim, 2);
    assert_eq!(parity_reject(&c, &z.unwrap()), 0.0);
}

#[test]
fn h1_on_coset_complexes() {
    // KO coset complexes outside the theorem's range (s = 2 and F_4); ko:1000 goes through h1_sketch
    for (name, want) in [("ko:100", 212), ("ko:111", 22)] {
        let (dim, z) = h1(&parse_complex(name).unwrap()).unwrap();
        assert_eq!(dim, want, "{name}");
        if let Some(z) = z {
            assert_eq!(parity_reject(&parse_complex(name).unwrap(), &z), 0.0);
        }
    }
}

#[test]
fn h1_sketch_matches_dense() {
    for (name, want) in [("torus:24", 2), ("ko:100", 212), ("ko:111", 22), ("clique:complete:8", 0)] {
        let c = parse_complex(name).unwrap();
        let (dim, z) = h1_sketch(&c, 7).expect(name);
        assert_eq!(dim, want, "{name}");
        assert_eq!(z.is_some(), want > 0, "{name}");
        if let Some(z) = z {
            assert_eq!(parity_reject(&c, &z), 0.0, "{name}");
            assert!(dist_to_coboundary(&c, &z) > 0, "{name}: cocycle is a coboundary");
        }
    }
}

#[test]
#[ignore]
fn h1_sketch_on_ko1000() {
    // ~25 s to build, then the sketched elimination
    let t = std::time::Instant::now();
    let c = parse_complex("ko:1000").unwrap();
    let (dim, z) = h1_sketch(&c, 1).expect("certificate failed");
    assert_eq!(dim, 860);
    let z = z.unwrap();
    assert_eq!(parity_reject(&c, &z), 0.0);
    eprintln!("ko:1000 dim H1 = {dim}, seam dist {}, {:.0} s", dist_to_coboundary(&c, &z), t.elapsed().as_secs_f64());
}

#[test]
#[ignore]
fn h1_gives_up_on_ko1000() {
    // ~25 s to build; must return None within the memory budget instead of being killed
    assert!(h1(&parse_complex("ko:1000").unwrap()).is_none());
}
