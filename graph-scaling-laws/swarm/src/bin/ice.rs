//! ice suite [--out DIR] [--lean ICE_VERIFY]   ICE for Gödel machines on the 🦋 graph (note §10)
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::path::PathBuf;
use swarm::graph::parse;
use swarm::ice::{gate, gate_logged, leakage, walk, Desc, Lock, Prover, RoundLog};

const PROVERS: [Prover; 5] = [Prover::Honest, Prover::Keyless, Prover::Near, Prover::Equivocate, Prover::Collude];

fn name(p: Prover) -> String {
    serde_json::to_string(&p).unwrap().trim_matches('"').to_string()
}

fn desc(lock: &Lock, k: u32, s: u32) -> Desc {
    let (m, q) = (lock.edges.len() as u64, lock.q());
    Desc { m, q, k, r: Desc::rounds_for(m, q, k, s).expect("bound unreachable"), s }
}

fn rngs(seed: u64) -> (ChaCha8Rng, ChaCha8Rng) {
    (ChaCha8Rng::seed_from_u64(seed), ChaCha8Rng::seed_from_u64(seed ^ 0x7e57))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    if a.first().map(String::as_str) != Some("suite") {
        eprintln!("usage: ice suite [--out DIR] [--lean ICE_VERIFY]");
        std::process::exit(2);
    }
    let out = PathBuf::from(opt("--out").unwrap_or("ice-out".into()));
    std::fs::create_dir_all(&out).unwrap();
    let lean = opt("--lean");
    let lock = Lock::planted(48, 96, 1);
    println!("lock: n = 48, m = {}, q = {}, near-key conflicts = {}\n", lock.edges.len(), lock.q(), lock.conflicts(&lock.near_key()));

    // E1: one round, challenge on a conflict edge: does the re-opening survive?
    println!("## E1 binding: P(conflict round passes) vs commitment width k\n\n| k | equivocate (isolated) | 2^-k | collude | conflict rounds |\n|---|---|---|---|---|");
    for k in [1u32, 2, 4, 8, 16, 32, 64] {
        let d = Desc { m: 96, q: lock.q(), k, r: 1, s: 0 };
        let mut row = vec![];
        let mut seen = 0u64;
        for p in [Prover::Equivocate, Prover::Collude] {
            let (mut pv, mut vv) = rngs(k as u64);
            let (mut hit, mut pass) = (0u64, 0u64);
            for _ in 0..200_000 {
                let mut f = |x: &RoundLog, col: &[u8]| {
                    let (u, v) = lock.edges[x.e];
                    if col[u] == col[v] {
                        hit += 1;
                        pass += x.ok as u64;
                    }
                };
                gate(&lock, &d, p, true, &mut pv, &mut vv, Some(&mut f));
            }
            seen = hit;
            row.push(pass as f64 / hit as f64);
        }
        println!("| {k} | {:.4} | {:.4} | {:.4} | {seen} |", row[0], 2f64.powi(-(k as i32)), row[1]);
    }

    // E2: soundness of whole gates, with Lean-checkable transcripts
    println!("\n## E2 gate acceptance (k = 64 unless noted)\n\n| gate | R | bound | honest | keyless | near | equivocate | collude | mean rounds to reject (near) |\n|---|---|---|---|---|---|---|---|---|");
    let mut files = vec![];
    for (label, k, s, trials) in [("s = 20", 64u32, 20u32, 200u64), ("s = 4", 64, 4, 2000), ("s = 4, k = 20", 20, 4, 2000)] {
        let d = desc(&lock, k, s);
        let mut cells = vec![];
        let mut near_rounds = 0u64;
        for (pi, &p) in PROVERS.iter().enumerate() {
            let path = out.join(format!("e2-k{k}-s{s}-{}.ice", name(p)));
            let mut t = vec![];
            let mut acc = 0;
            for i in 0..trials {
                let (mut pv, mut vv) = rngs(1000 * pi as u64 + i);
                let (ok, r) = if i < 20 { gate_logged(&format!("{}-{i}", name(p)), &lock, &d, p, &mut pv, &mut vv, &mut t) } else { gate(&lock, &d, p, true, &mut pv, &mut vv, None) };
                acc += ok as u64;
                if p == Prover::Near {
                    near_rounds += r;
                }
            }
            std::fs::write(&path, t).unwrap();
            files.push(path);
            cells.push(format!("{acc}/{trials}"));
        }
        println!("| {label} | {} | {:.2e} | {} | {:.1} |", d.r, d.bound(), cells.join(" | "), near_rounds as f64 / trials as f64);
    }

    // E3: leakage, ZK vs the unpermuted baseline
    println!("\n## E3 what an honest pass leaks (200 000 rounds)\n\n| protocol | I(opened; key) bits/opening | I(same opened; same key) bits | TV from simulator |\n|---|---|---|---|");
    for zk in [true, false] {
        let (i1, i2, tv) = leakage(&lock, zk, 200_000, 7);
        println!("| {} | {i1:.5} | {i2:.5} | {tv:.5} |", if zk { "ZK (random π per round)" } else { "no π (baseline)" });
    }

    // E4: self-construction. The engine proposes successors of its own description; each is adopted
    // iff it still meets 2^-s and is cheaper. Every verdict is logged for Lean.
    println!("\n## E4 self-construction (target s = 20)\n");
    let mut cur = Desc { m: 96, q: lock.q(), k: 4, r: 64, s: 20 };
    let mut lines = String::new();
    let (mut proposals, mut adopted, mut disagree) = (0, 0, 0);
    println!("| gen | k | R | adopted | bits/pass | bound |\n|---|---|---|---|---|---|");
    for g in 0..200 {
        let at = |k: u32| Desc { k, r: Desc::rounds_for(cur.m, cur.q, k, cur.s).unwrap_or(cur.r), ..cur };
        let cands = [at((cur.k * 2).min(64)), at((cur.k * 4).min(64)), at((cur.k * 8).min(64)), at(cur.k - 1), Desc { r: cur.r * 15 / 16, ..cur }, Desc { r: cur.r - 1, ..cur }];
        let mut moved = false;
        for c in cands {
            proposals += 1;
            let ok = c.judge(lean.as_deref());
            disagree += (ok != c.bound_ok()) as u32;
            lines += &format!("lineage {} {} {} {} {} {}\n", c.m, c.q, c.k, c.r, c.s, ok as u8);
            let better = !cur.bound_ok() || c.bits(48) < cur.bits(48);
            if ok && better && c != cur {
                cur = c;
                adopted += 1;
                moved = true;
                println!("| {g} | {} | {} | yes | {} | {:.3e} |", cur.k, cur.r, cur.bits(48), cur.bound());
                break;
            }
        }
        if !moved {
            break;
        }
    }
    let lp = out.join("e4-lineage.ice");
    std::fs::write(&lp, lines).unwrap();
    files.push(lp);
    println!("\n{proposals} proposals, {adopted} adopted, {disagree} f64/Lean disagreements; fixed point k = {}, R = {}", cur.k, cur.r);

    // E5: walkers on the 🦋 graph, a quarter of the nodes guarded
    let g = parse("lps:13:5").unwrap();
    let guards: Vec<Option<(Lock, Desc)>> = (0..g.adj.len()).map(|v| if v % 4 == 1 { let l = Lock::planted(48, 96, 100 + v as u64); let d = desc(&l, 64, 20); Some((l, d)) } else { None }).collect();
    println!("\n## E5 walkers on lps:13:5 ({} nodes, {} guarded, s = 20)\n\n| walker | gate attempts | passed | refused | rounds spent |\n|---|---|---|---|---|", g.adj.len(), guards.iter().filter(|x| x.is_some()).count());
    for p in PROVERS {
        let w = walk(&g.adj, &guards, p, 3000, 9);
        println!("| {} | {} | {} | {} | {} |", name(p), w.attempts, w.passed, w.refused, w.rounds);
    }

    if let Some(exe) = &lean {
        println!("\n## Lean re-check\n");
        let o = std::process::Command::new(exe).args(&files).output().expect("ice-verify");
        print!("{}", String::from_utf8_lossy(&o.stdout));
        eprint!("{}", String::from_utf8_lossy(&o.stderr));
        if !o.status.success() {
            std::process::exit(1);
        }
    }
}
