//! rsi run | suite | verify   the graph as an RSI environment (note §9)
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use swarm::rsi::{run, verify, Config};
use swarm::trace::{read, verify_chain, Trace};

fn key(c: &Config) -> String {
    serde_json::to_string(c).unwrap()
}

fn trace_path(dir: &Path, c: &Config) -> PathBuf {
    let h = &swarm::trace::link(0, "", "rsi", &serde_json::to_value(c).unwrap())[..16];
    dir.join(format!("{h}.jsonl"))
}

fn row(c: &Config, o: &Value) -> String {
    format!(
        "| {} | {} | {} | {}/{} | {} | {:.4} → {:.4} | {:.3} → {:.3} (bound {:.3}) | {:.4} → {:.4} | {} + {} + {} |",
        c.start,
        serde_json::to_string(&c.gen).unwrap(),
        serde_json::to_string(&c.critic).unwrap(),
        o["accepted"], o["proposals"], o["harmful"],
        o["start"]["gap"].as_f64().unwrap(), o["end"]["gap"].as_f64().unwrap(),
        o["start"]["lam"].as_f64().unwrap(), o["end"]["lam"].as_f64().unwrap(), o["ram"].as_f64().unwrap(),
        o["start"]["kirch"].as_f64().unwrap(), o["end"]["kirch"].as_f64().unwrap(),
        o["gen_evals"], o["critic_evals"], o["meta_evals"],
    )
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    match a.first().map(String::as_str) {
        Some("run") => {
            let c: Config = serde_json::from_str(&a[1]).expect("config JSON");
            let mut t = Trace::new(opt("--trace").as_deref().map(Path::new)).unwrap();
            let o = run(&c, &mut t).unwrap();
            t.flush();
            println!("{}", serde_json::to_string(&o).unwrap());
        }
        Some("suite") => {
            let cfgs: Vec<Config> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
            let ledger = PathBuf::from(opt("--ledger").expect("--ledger"));
            let traces = PathBuf::from(opt("--traces").unwrap_or("traces/rsi".into()));
            let mut done = std::collections::HashMap::new();
            if let Ok(f) = std::fs::File::open(&ledger) {
                for l in BufReader::new(f).lines() {
                    let v: Value = serde_json::from_str(&l.unwrap()).unwrap();
                    let c: Config = serde_json::from_value(v["config"].clone()).unwrap();
                    done.insert(key(&c), v["result"].clone());
                }
            }
            let todo: Vec<Config> = cfgs.iter().filter(|c| !done.contains_key(&key(c))).cloned().collect();
            let threads = opt("--threads").map_or(16, |s| s.parse().unwrap());
            let out = std::sync::Mutex::new(OpenOptions::new().create(true).append(true).open(&ledger).unwrap());
            let next = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|s| {
                for _ in 0..threads.min(todo.len().max(1)) {
                    s.spawn(|| loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        let Some(c) = todo.get(k) else { break };
                        let t0 = std::time::Instant::now();
                        let mut t = Trace::new(Some(&trace_path(&traces, c))).unwrap();
                        let o = run(c, &mut t).unwrap();
                        t.flush();
                        let line = json!({"config": c, "result": o, "secs": t0.elapsed().as_secs_f64()});
                        writeln!(out.lock().unwrap(), "{}", serde_json::to_string(&line).unwrap()).unwrap();
                        eprintln!("done {k}/{} {:.1}s {}", todo.len(), t0.elapsed().as_secs_f64(), c.why);
                    });
                }
            });
            if let Ok(f) = std::fs::File::open(&ledger) {
                for l in BufReader::new(f).lines() {
                    let v: Value = serde_json::from_str(&l.unwrap()).unwrap();
                    done.insert(key(&serde_json::from_value(v["config"].clone()).unwrap()), v["result"].clone());
                }
            }
            println!("| start | generator | critic | accepted/proposed | harmful | gap | λ | tr(L⁺)/n | evals gen + critic + meta |\n|---|---|---|---|---|---|---|---|---|");
            for c in &cfgs {
                println!("{}", row(c, &done[&key(c)]));
            }
        }
        Some("verify") => {
            // with --ledger, each trace's head must equal the published ledger's head for its config:
            // the trace alone only shows that it is self-consistent, not which critic governed the run
            let heads: Option<std::collections::HashMap<String, String>> = opt("--ledger").map(|l| {
                let f = std::fs::File::open(&l).unwrap_or_else(|e| panic!("{l}: {e}"));
                BufReader::new(f)
                    .lines()
                    .map(|l| {
                        let v: Value = serde_json::from_str(&l.unwrap()).unwrap();
                        (key(&serde_json::from_value(v["config"].clone()).unwrap()), v["result"]["head"].as_str().unwrap().to_string())
                    })
                    .collect()
            });
            let skip = opt("--ledger");
            let paths: Vec<&String> = a[1..].iter().filter(|p| *p != "--ledger" && Some(*p) != skip.as_ref()).collect();
            if paths.is_empty() {
                panic!("verify: no traces given");
            }
            for p in paths {
                let ev = read(Path::new(p)).unwrap();
                let head = verify_chain(&ev).unwrap_or_else(|e| panic!("{p}: {e}"));
                let r = verify(&ev).unwrap_or_else(|e| panic!("{p}: {e}"));
                if let Some(h) = &heads {
                    let c: Config = serde_json::from_value(ev[0].body["config"].clone()).unwrap();
                    match h.get(&key(&c)) {
                        Some(want) if *want == head => {}
                        Some(_) => panic!("{p}: head differs from the ledger's"),
                        None => panic!("{p}: config not in the ledger"),
                    }
                }
                println!("{p}: ok head {} critic {} {}", &head[..12], &ev[0].body["critic_id"].as_str().unwrap()[..12], r);
            }
        }
        _ => eprintln!("usage: rsi run '<config json>' [--trace f] | rsi suite <file.json> --ledger <f> [--traces dir] | rsi verify <trace>..."),
    }
}
