//! complex <spec>... [--json] [--samples N]   2-complex (squad) metrics for §7 of the note.
use swarm::complex::{audit, parse_complex, report};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    if args.iter().any(|a| a == "--audit") {
        let fr = [0.001, 0.01, 0.05, 0.1, 0.25, 0.5];
        println!(
            "| coalition (share of squads) | {} |\n|---|{}",
            fr.map(|f| format!("{}%", f * 100.0)).join(" | "),
            "---|".repeat(fr.len())
        );
        for spec in args
            .iter()
            .filter(|a| !a.starts_with("--") && a.contains(':'))
        {
            let c = parse_complex(spec).unwrap_or_else(|e| panic!("{e}"));
            let r = audit(&c, &fr, 4);
            println!(
                "| {spec} | {} |",
                r.iter()
                    .map(|x| format!("{x:.3}"))
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
        }
        return;
    }
    let samples = args
        .iter()
        .position(|a| a == "--samples")
        .map_or(256, |i| args[i + 1].parse().unwrap());
    let cols = [
        "spec",
        "n",
        "edges",
        "squads",
        "deg",
        "squads/agent",
        "squads/edge",
        "pure",
        "link λ₂",
        "trickle",
        "skel λ₂",
        "skel λmin",
        "dim H¹",
        "split",
        "seam rej / dist",
    ];
    if !json {
        println!("| {} |\n|{}", cols.join(" | "), "---|".repeat(cols.len()));
    }
    for spec in args
        .iter()
        .filter(|a| !a.starts_with("--") && a.contains(':'))
    {
        let t = std::time::Instant::now();
        let c = parse_complex(spec).unwrap_or_else(|e| panic!("{e}"));
        let r = report(&c, samples, 1);
        if json {
            println!("{}", serde_json::to_string(&r).unwrap());
            continue;
        }
        let row = [
            r.spec.clone(),
            r.n.to_string(),
            r.edges.to_string(),
            r.squads.to_string(),
            r.deg_max.to_string(),
            r.squads_per_agent.to_string(),
            format!("{}–{}", r.squads_per_edge.0, r.squads_per_edge.1),
            r.pure.to_string(),
            format!("{:.4}", r.link_l2),
            r.trickle.map_or("-".into(), |x| format!("{x:.3}")),
            format!("{:.4}", r.skel_l2),
            format!("{:.4}", r.skel_lmin),
            r.h1.map_or("> 128".into(), |x| x.to_string()),
            if r.split.is_finite() {
                format!("{:.3}", r.split)
            } else {
                "-".into()
            },
            r.seam.map_or("-".into(), |(a, b)| format!("{a:.3} / {b}")),
        ];
        println!("| {} |", row.join(" | "));
        eprintln!("{spec}: {:.1}s", t.elapsed().as_secs_f64());
    }
}
