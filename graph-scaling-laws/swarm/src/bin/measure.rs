//! measure <graph-spec>...   prints the metrics table (and --json lines).
use swarm::graph::parse;
use swarm::measure::measure;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    let cols = ["spec", "n", "m", "dbar", "lam", "ram", "t_rel", "cutoff", "diam", "kirch", "log2n", "H_deg", "S_vn", "h_rw", "h_top", "gap", "w_slem", "w_rounds", "w_gain"];
    if !json {
        println!("| {} |\n|{}", cols.join(" | "), "---|".repeat(cols.len()));
    }
    for spec in args.iter().filter(|a| !a.starts_with("--")) {
        let g = parse(spec).unwrap_or_else(|e| panic!("{e}"));
        let m = measure(&g);
        if json {
            println!("{}", serde_json::to_string(&m).unwrap());
            continue;
        }
        let o = |x: Option<f64>| x.map_or("-".to_string(), |v| format!("{v:.3}"));
        let row = [
            m.spec.clone(), m.n.to_string(), m.m.to_string(), format!("{:.3}", m.dbar), o(m.lam), o(m.ram),
            format!("{:.3}", m.t_rel), o(m.cutoff), m.diam.to_string(), format!("{:.3}", m.kirch),
            format!("{:.3}", (m.n as f64).log2()), format!("{:.3}", m.h_deg), format!("{:.3}", m.s_vn),
            format!("{:.3}", m.h_rw), o(m.h_top), format!("{:.4}", m.gap), format!("{:.4}", m.w_slem),
            format!("{:.2}", m.w_rounds), format!("{:.4}", m.w_gain),
        ];
        println!("| {} |", row.join(" | "));
    }
}
