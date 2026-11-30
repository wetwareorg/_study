use swarm::agent::{parse_int, Agent, Task};
use swarm::graph::{diameter, parse};
use swarm::measure::measure;
use swarm::run::{run, verify, Config};
use std::io::Write;

#[test]
fn parse_int_takes_first_integer() {
    assert_eq!(parse_int("457"), Some(457));
    assert_eq!(parse_int("278,747,747"), Some(278));
    assert_eq!(parse_int("The mean is 12."), Some(12));
    assert_eq!(parse_int("none"), None);
}

#[test]
fn lps_13_5_is_ramanujan() {
    let g = parse("lps:13:5").unwrap();
    let m = measure(&g);
    assert_eq!((m.n, m.dmax as usize, diameter(&g.adj)), (120, 14, 3));
    assert!(m.lam.unwrap() <= m.ram.unwrap() + 1e-9);
}

#[test]
fn exact_max_finishes_in_eccentricity() {
    let c = Config { graph: "rand:64:6:1".into(), task: Task::Max, agent: "exact".into(), rounds: 20, seed: 3, why: String::new(), mech: None };
    let o = run(&c, &[Agent::Exact], None, 4).unwrap();
    assert_eq!(o.result["r_all"], o.prediction["rounds_all"]);
}

#[test]
fn trace_replays_and_detects_tampering() {
    let dir = std::env::temp_dir().join(format!("swarm-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("t.jsonl");
    let c = Config { graph: "star:16".into(), task: Task::Avg, agent: "noisy:2".into(), rounds: 10, seed: 1, why: String::new(), mech: None };
    run(&c, &[Agent::new(&swarm::agent::Kind::Noisy(2.0), 1).unwrap()], Some(&p), 2).unwrap();
    verify(&p).unwrap();
    let text = std::fs::read_to_string(&p).unwrap().replacen("\"got\":", "\"got\":1", 1);
    std::fs::File::create(&p).unwrap().write_all(text.as_bytes()).unwrap();
    assert!(verify(&p).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
