use std::collections::BTreeMap;
use swarm::agent::{Agent, Kind, Task};
use swarm::graph::parse;
use swarm::measure::svn_gap;
use swarm::mech::{boundary, check, interp, prune, Mech, Prune};
use swarm::run::{run, verify, Config};

fn cfg(graph: &str, task: Task, agent: &str, mech: Option<Mech>) -> Config {
    Config {
        graph: graph.into(),
        task,
        agent: agent.into(),
        rounds: 40,
        seed: 2,
        why: String::new(),
        mech,
    }
}

fn agents(c: &Config) -> Vec<Agent> {
    swarm::run::tiers(c)
        .iter()
        .map(|a| Agent::new(&Kind::parse(a).unwrap(), c.seed).unwrap())
        .collect()
}

#[test]
fn boundary_sends_only_what_can_change_the_answer() {
    assert_eq!(boundary(Task::Max, &[5, 3, 9, 5, 7]), Some(vec![5, 9, 7]));
    assert_eq!(boundary(Task::Max, &[9, 3, 9]), None);
    assert_eq!(boundary(Task::Avg, &[4, 4, 4]), None);
    assert_eq!(boundary(Task::Avg, &[4, 5]), Some(vec![4, 5]));
}

#[test]
fn local_check_reads_its_own_simplex() {
    assert_eq!(check(Task::Avg, &[0, 10], "6", 1.0), (Some(6), 1.0, true));
    assert!(!check(Task::Avg, &[0, 10], "9", 1.0).2);
    assert!(!check(Task::Max, &[0, 10], "9", 100.0).2);
    assert!(!check(Task::Avg, &[0, 10], "ERR timeout", 1.0).2);
}

#[test]
fn boundary_max_floods_in_eccentricity_with_fewer_calls() {
    let base = cfg("rand:64:6:1", Task::Max, "exact", None);
    let m = Mech {
        name: "boundary".into(),
        boundary: true,
        gamma: 1.0,
        ..Default::default()
    };
    let mc = cfg("rand:64:6:1", Task::Max, "exact", Some(m));
    let (b, o) = (
        run(&base, &agents(&base), None, 4).unwrap(),
        run(&mc, &agents(&mc), None, 4).unwrap(),
    );
    assert_eq!(o.result["r_all"], b.result["r_all"]);
    assert!(o.result["calls"].as_u64() < b.result["calls"].as_u64());
    assert!(o.result["skips"].as_u64().unwrap() > 0);
}

#[test]
fn escalation_climbs_only_above_threshold() {
    let m = Mech {
        verify: Some(2.0),
        gamma: 1.0,
        ladder: vec!["exact".into()],
        ..Default::default()
    };
    let c = cfg("rand:32:4:1", Task::Avg, "noisy:20", Some(m.clone()));
    let o = run(&c, &agents(&c), None, 4).unwrap();
    let t = o.result["calls_by_tier"].as_array().unwrap();
    assert!(t[1].as_u64().unwrap() > 0, "noisy:20 errors exceed tau = 2");
    // exact top rung: every accepted value passes the local check, so drift stays near zero
    assert!(o.result["drift"].as_f64().unwrap().abs() < 3.0);
    let lazy = Mech {
        gamma: 1.0,
        verify: Some(1e9),
        ..m
    };
    let c = cfg("rand:32:4:1", Task::Avg, "noisy:20", Some(lazy));
    assert_eq!(
        run(&c, &agents(&c), None, 4).unwrap().result["calls_by_tier"][1],
        0
    );
}

#[test]
fn k_choice_starts_at_cheapest_good_tier() {
    let mut curve = BTreeMap::new();
    curve.insert("noisy:1".to_string(), vec![(2, 0.5), (8, 4.0)]);
    curve.insert("exact".to_string(), vec![(2, 0.0), (16, 0.0)]);
    let m = Mech {
        eps: Some(1.0),
        curve,
        ..Default::default()
    };
    let tiers = vec!["noisy:1".to_string(), "exact".to_string()];
    assert!((interp(&m.curve["noisy:1"], 4) - (0.5 + 3.5 * 2.0 / 6.0)).abs() < 1e-12);
    assert_eq!(interp(&m.curve["noisy:1"], 20), 4.0);
    assert_eq!(m.start_tier(&tiers, 2), 0);
    assert_eq!(m.start_tier(&tiers, 4), 1);
}

#[test]
fn pruning_holds_its_svn_or_gap_condition() {
    let g = parse("complete:32").unwrap();
    let (s0, g0) = svn_gap(&g.adj);
    let by_svn = prune(
        &g.adj,
        &Prune {
            svn_loss: Some(0.05),
            gap_min: None,
        },
    );
    let by_gap = prune(
        &g.adj,
        &Prune {
            svn_loss: None,
            gap_min: Some(0.25),
        },
    );
    let m = |a: &Vec<Vec<usize>>| a.iter().map(Vec::len).sum::<usize>() / 2;
    let ((s1, g1), (_, g2)) = (svn_gap(&by_svn), svn_gap(&by_gap));
    assert!(s1 >= s0 - 0.05 - 1e-9 && g2 >= 0.25 - 1e-9);
    assert!(m(&by_svn) < m(&g.adj) && m(&by_gap) < m(&g.adj));
    eprintln!(
        "K32: m {} gap {g0:.3}; svn-pruned m {} gap {g1:.3}; gap-pruned m {} gap {g2:.3}",
        m(&g.adj),
        m(&by_svn),
        m(&by_gap)
    );
}

#[test]
fn mech_traces_replay_across_tiers() {
    let m = Mech {
        name: "all".into(),
        boundary: true,
        verify: Some(3.0),
        gamma: 2.0,
        ladder: vec!["noisy:2".into(), "exact".into()],
        ..Default::default()
    };
    let c = cfg("rand:24:4:2", Task::Avg, "noisy:12", Some(m));
    let p = std::env::temp_dir().join(format!("mech-{}.jsonl", std::process::id()));
    run(&c, &agents(&c), Some(&p), 3).unwrap();
    assert!(verify(&p).is_ok(), "{:?}", verify(&p));
    let _ = std::fs::remove_file(p);
}

#[test]
fn old_configs_without_mech_still_parse() {
    let c: Config = serde_json::from_str(
        r#"{"graph":"ring:8","task":"avg","agent":"exact","rounds":3,"seed":1}"#,
    )
    .unwrap();
    assert!(c.mech.is_none());
    assert!(!serde_json::to_string(&c).unwrap().contains("mech"));
}

#[test]
fn pruning_keeps_neighbour_order() {
    let g = parse("star:16").unwrap();
    assert_eq!(prune(&g.adj, &Prune { svn_loss: Some(0.05), gap_min: None }), g.adj);
    let g = parse("complete:16").unwrap();
    let p = prune(&g.adj, &Prune { svn_loss: None, gap_min: Some(0.25) });
    for (a, b) in g.adj.iter().zip(&p) {
        let kept: Vec<usize> = a.iter().copied().filter(|v| b.contains(v)).collect();
        assert_eq!(&kept, b);
    }
}

#[test]
fn robust_curve_statistics_resist_outliers() {
    use swarm::score::{robust, Stat};
    let mut v: Vec<f64> = (1..=9).map(f64::from).chain([2666.0]).collect();
    assert!(robust(&mut v.clone(), Stat::Mean) > 250.0);
    assert_eq!(robust(&mut v.clone(), Stat::Median), 6.0);
    assert!(robust(&mut v.clone(), Stat::Trimmed) < 10.0);
    assert_eq!(robust(&mut v, Stat::P90), 9.0);
}

#[test]
fn equal_budget_metrics_are_recorded_per_target() {
    let c = cfg("complete:16", Task::Avg, "noisy:2", Some(Mech { name: "base".into(), ..Default::default() }));
    let o = run(&c, &agents(&c), None, 4).unwrap();
    for t in ["0.3", "0.1", "0.03"] {
        assert!(o.result["tokens_to_error"].get(t).is_some(), "missing tokens_to_error[{t}]");
        assert!(o.result["cost_to_error"].get(t).is_some(), "missing cost_to_error[{t}]");
    }
    // the local agent spends nothing, so a reached target costs 0 tokens
    assert_eq!(o.result["tokens_to_error"]["0.3"], serde_json::json!(0.0));
    let table = swarm::score::pareto_table(&[o], "0.1");
    assert!(table.contains("| complete:16 | Avg | noisy:2 | base | 1 |"), "{table}");
}

#[test]
fn event_gate_calls_only_when_an_input_moved() {
    use swarm::mech::moved;
    assert!(moved(Task::Avg, &[5, 3], None, 2.0));
    assert!(!moved(Task::Avg, &[5, 4], Some(&vec![5, 3]), 2.0));
    assert!(moved(Task::Avg, &[5, 6], Some(&vec![5, 3]), 2.0));
    assert!(!moved(Task::Max, &[5, 2], Some(&vec![5, 3]), 0.0));
    assert!(moved(Task::Max, &[5, 4], Some(&vec![5, 3]), 0.0));
}

#[test]
fn event_gated_occ_runs_replay_and_save_calls() {
    let dir = std::env::temp_dir().join(format!("occ-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (g, agent) in [("rand:64:6:1", "exact"), ("lps:13:5", "noisy:2")] {
        let base = cfg(g, Task::Avg, agent, Some(Mech { name: "base".into(), ..Default::default() }));
        let ev = cfg(g, Task::Avg, agent, Some(Mech { name: "event-occ".into(), event: Some(2.0), occ: true, ..Default::default() }));
        let ob = run(&base, &agents(&base), None, 4).unwrap();
        let p = dir.join(format!("{}.jsonl", g.replace(':', "_")));
        let oe = run(&ev, &agents(&ev), Some(&p), 4).unwrap();
        verify(&p).expect("event-gated OCC run replays deterministically");
        let trace = swarm::trace::read(&p).unwrap();
        let graph = parse(g).unwrap();
        for b in trace.iter().filter(|e| e.kind == "call").map(|e| &e.body) {
            let i = b["i"].as_u64().unwrap() as usize;
            let revision = b["basedOnRevision"].as_array().unwrap();
            let scoped: Vec<_> = revision.iter().map(|r| r[0].as_u64().unwrap() as usize).collect();
            assert_eq!(scoped, [vec![i], graph.adj[i].clone()].concat());
        }
        assert!(trace.iter().any(|e| e.body["stale"] == true));
        assert!(oe.result["stale"].is_number());
        assert!(oe.result["calls"].as_f64().unwrap() <= ob.result["calls"].as_f64().unwrap(), "{g}: gated run made more calls");
        assert!(oe.result["lambda"].as_f64().unwrap() <= 1.0 + 1e-9);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn post_prune_curves_are_task_specific_and_route_by_the_pruned_degrees() {
    use swarm::score::{curve, Stat};
    let p = std::env::temp_dir().join(format!("wet171-curve-{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    let outcomes = [Task::Avg, Task::Max].into_iter().map(|task| {
        let full = cfg("complete:16", task, "exact", None);
        let mut pruned = cfg("complete:16", task, "exact", Some(Mech {
            prune: Some(Prune { svn_loss: None, gap_min: Some(0.15) }), ..Default::default()
        }));
        pruned.rounds = 1;
        [
            run(&full, &agents(&full), Some(&p.join(format!("{task:?}-full"))), 2).unwrap(),
            run(&pruned, &agents(&pruned), Some(&p.join(format!("{task:?}-pruned"))), 2).unwrap(),
        ]
    }).flatten().collect::<Vec<_>>();
    for task in [Task::Avg, Task::Max] {
        assert_eq!(curve(&outcomes, task, Stat::Median, false)["exact"][0].0, 16);
        let calibrated = curve(&outcomes, task, Stat::P90, true);
        assert!(calibrated["exact"].iter().all(|&(k, e)| k < 16 && e <= 0.5));
        let routing = Mech { eps: Some(0.5), curve: calibrated, ..Default::default() };
        assert_eq!(routing.start_tier(&["exact".into(), "noisy:1".into()], 3), 0);
    }
    std::fs::remove_dir_all(&p).unwrap();
}
