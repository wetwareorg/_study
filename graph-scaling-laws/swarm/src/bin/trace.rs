//! trace verify <file>...   check the hash chain and replay each run offline.
//! trace head <file>...     print the head hash and event count.
use std::path::Path;
use swarm::trace::{read, verify_chain};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, files) = args.split_first().expect("usage: trace verify|head <file>...");
    let mut bad = 0;
    for f in files {
        let p = Path::new(f);
        let r = match cmd.as_str() {
            "verify" => swarm::run::verify(p),
            "chain" => read(p).and_then(|ev| verify_chain(&ev)),
            "head" => read(p).and_then(|ev| verify_chain(&ev).map(|h| format!("{h} {}", ev.len()))),
            c => panic!("unknown command {c}"),
        };
        match r {
            Ok(h) => println!("ok   {h}  {f}"),
            Err(e) => {
                bad += 1;
                println!("FAIL {e}  {f}");
            }
        }
    }
    std::process::exit(if bad > 0 { 1 } else { 0 });
}
