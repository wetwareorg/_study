//! swarm run | suite | loop | score  (see ../README.md)
use clap::{Parser, Subcommand};
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use swarm::agent::{openrouter_key, Agent, Kind, Task};
use swarm::complex::parse_complex;
use swarm::graph::parse;
use swarm::run::{run, tiers, Config, Outcome};
use swarm::score;
use swarm::trace::Trace;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// one experiment
    Run {
        #[arg(long, required_unless_present = "complex", conflicts_with = "complex")]
        graph: Option<String>,
        #[arg(long, conflicts_with_all = ["graph", "ledger"])]
        complex: Option<String>,
        #[arg(long, requires = "complex", default_value_t = 0)]
        anchors: usize,
        #[arg(long, requires = "complex")]
        token_budget: Option<u64>,
        #[arg(long, default_value = "avg")]
        task: String,
        #[arg(long, default_value = "exact")]
        agent: String,
        #[arg(long, default_value_t = 30)]
        rounds: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long)]
        ledger: Option<PathBuf>,
        #[arg(long, default_value = "traces")]
        traces: PathBuf,
        #[arg(long, default_value_t = 32)]
        threads: usize,
    },
    /// run every config in a JSON array that is not yet in the ledger
    Suite {
        file: PathBuf,
        #[arg(long)]
        ledger: PathBuf,
        #[arg(long, default_value = "traces")]
        traces: PathBuf,
        #[arg(long, default_value_t = 32)]
        threads: usize,
    },
    /// auto-research: a proposer model picks configs that could falsify the note, until budget/time
    Loop {
        #[arg(long)]
        ledger: PathBuf,
        #[arg(long, default_value = "traces")]
        traces: PathBuf,
        #[arg(long, default_value = "google/gemini-4-neon")]
        proposer: String,
        #[arg(long)]
        claims: PathBuf,
        /// stop when the key's total usage (USD) reaches this
        #[arg(long, default_value_t = 45.0)]
        budget: f64,
        #[arg(long, default_value_t = 8.0)]
        hours: f64,
        #[arg(long, default_value_t = 32)]
        threads: usize,
    },
    /// objective tests over the ledger
    Score {
        #[arg(long)]
        ledger: PathBuf,
        #[arg(long)]
        runs: bool,
        /// mechanics vs. baseline table (note §8), then the equal-budget Pareto table (issue #10)
        #[arg(long)]
        mech: bool,
        /// Pareto target: rms fraction for avg (0.3, 0.1, 0.03) or "all" for max
        #[arg(long, default_value = "0.1")]
        target: String,
        #[arg(long, requires = "mech")]
        budget_tokens: Option<u64>,
    },
    /// calibrated |error| by inputs k per agent from round-1 averaging calls, as Mech::curve JSON
    Curve {
        #[arg(long)]
        ledger: PathBuf,
        /// avg | max
        #[arg(long, default_value = "avg")]
        task: String,
        #[arg(long, value_enum, default_value_t = score::Stat::Trimmed)]
        stat: score::Stat,
        /// only read runs whose mechanics prune the graph (curve at the pruned degrees)
        #[arg(long)]
        post_prune: bool,
    },
}

pub const AGENTS: [&str; 4] = ["google/gemma-3-4b-it", "meta-llama/llama-3.1-8b-instruct", "mistralai/ministral-8b-2512", "google/gemma-3-12b-it"];
/// allowed only above the first rung of an escalation ladder, or for one-round calibration
/// (≈$0.006 per call with reasoning)
pub const LADDER_ONLY: [&str; 1] = ["google/gemini-4-neon"];
/// mid-priced rung between the small agents and LADDER_ONLY (issue #10); also ladder-only
pub const MID: [&str; 1] = ["google/gemini-3.5-flash-lite"];

fn agents(c: &Config) -> Result<Vec<Agent>, String> {
    tiers(c).iter().map(|a| Agent::new(&Kind::parse(a)?, c.seed)).collect()
}

fn load(ledger: &Path) -> Vec<Outcome> {
    let Ok(f) = std::fs::File::open(ledger) else { return vec![] };
    BufReader::new(f).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}

fn append(ledger: &Path, o: &Outcome) {
    let mut f = OpenOptions::new().create(true).append(true).open(ledger).unwrap();
    writeln!(f, "{}", serde_json::to_string(o).unwrap()).unwrap();
}

fn slug(c: &Config) -> String {
    let m = c.mech.as_ref().map_or(String::new(), |m| format!("-{}", m.name));
    format!("{}-{:?}-{}{m}-s{}", c.graph, c.task, c.agent.trim_start_matches("llm:"), c.seed)
        .to_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '-' || ch == '.' { ch } else { '_' })
        .collect()
}

/// Rough upper bound on a run's cost, used to reject runaway proposals.
fn est_cost(c: &Config) -> Result<f64, String> {
    let g = parse(&c.graph)?;
    let toks: usize = g.adj.iter().map(|v| 30 + 2 * (v.len() + 1)).sum();
    let calls = (g.adj.len() as u64 * c.rounds) as f64;
    // ladder rungs are charged as if 10% of calls reach each of them
    Ok(tiers(c)
        .iter()
        .enumerate()
        .map(|(t, a)| {
            // k-aware routing (eps) may start every call on any rung
            let share = if t == 0 || c.mech.as_ref().is_some_and(|m| m.eps.is_some()) { 1.0 } else { 0.1 };
            match a.strip_prefix("llm:") {
                None => 0.0,
                Some(m) if LADDER_ONLY.contains(&m) => share * calls * 0.006,
                Some(m) if MID.contains(&m) => share * toks as f64 * c.rounds as f64 * 3e-6,
                Some(_) => share * toks as f64 * c.rounds as f64 * 0.2e-6,
            }
        })
        .sum())
}

fn validate(c: &Config) -> Result<(), String> {
    let g = parse(&c.graph)?;
    let n = g.adj.len();
    let edges: usize = g.adj.iter().map(Vec::len).sum();
    if n > 512 || edges > 70_000 {
        return Err(format!("{}: too large (n {n}, 2m {edges})", c.graph));
    }
    let cap = if tiers(c).iter().any(|a| a.starts_with("llm:")) { 60 } else { 5000 };
    if c.rounds == 0 || c.rounds > cap {
        return Err(format!("rounds must be 1..={cap}"));
    }
    for (t, a) in tiers(c).iter().enumerate() {
        match Kind::parse(a)? {
            Kind::Llm(m) if !(AGENTS.contains(&m.as_str()) || (t > 0 || c.rounds == 1) && (LADDER_ONLY.contains(&m.as_str()) || MID.contains(&m.as_str()))) => return Err(format!("model {m} not allowed at tier {t}")),
            Kind::Noisy(s) if !(0.0..=200.0).contains(&s) => return Err("sigma must be in 0..=200".into()),
            _ => {}
        }
    }
    if est_cost(c)? > 1.5 {
        return Err(format!("{}: estimated cost too high", c.graph));
    }
    Ok(())
}

fn execute(c: &Config, ledger: &Path, traces: &Path, threads: usize) -> Result<Outcome, String> {
    let k = load(ledger).len();
    let path = traces.join(format!("{k:04}-{}.jsonl", slug(c)));
    let agents = agents(c)?;
    let t0 = Instant::now();
    let o = run(c, &agents, Some(&path), threads)?;
    append(ledger, &o);
    eprintln!("[{k}] {} {:?} {} -> {} ({:.0}s, ${:.4})", c.graph, c.task, c.agent, o.result, t0.elapsed().as_secs_f64(), o.result["cost"].as_f64().unwrap_or(0.0));
    Ok(o)
}

fn key_usage() -> Option<f64> {
    let key = openrouter_key().ok()?;
    let v: Value = ureq::get("https://openrouter.ai/api/v1/key").set("Authorization", &format!("Bearer {key}")).call().ok()?.into_json().ok()?;
    v["data"]["usage"].as_f64()
}

fn propose(model: &str, prompt: &str) -> Result<(Value, f64, String), String> {
    let key = openrouter_key()?;
    let body = json!({
        "model": model, "max_tokens": 20000, "reasoning": {"effort": "medium"},
        "usage": {"include": true}, "response_format": {"type": "json_object"},
        "messages": [{"role": "user", "content": prompt}],
    });
    let http = ureq::AgentBuilder::new().timeout(Duration::from_secs(600)).build();
    let v: Value = http.post("https://openrouter.ai/api/v1/chat/completions")
        .set("Authorization", &format!("Bearer {key}")).send_json(body)
        .map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    let text = v["choices"][0]["message"]["content"].as_str().ok_or(format!("no content: {v}"))?.to_string();
    let cost = v["usage"]["cost"].as_f64().unwrap_or(0.0);
    let start = text.find('{').ok_or("no json")?;
    let end = text.rfind('}').ok_or("no json")?;
    let parsed: Value = serde_json::from_str(&text[start..=end]).map_err(|e| format!("{e}: {text}"))?;
    Ok((parsed, cost, text))
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Run { graph, complex, anchors, token_budget, task, agent, rounds, seed, ledger, traces, threads } => {
            let task: Task = serde_json::from_value(json!(task)).expect("task avg|max|mode");
            if let Some(spec) = complex {
                let kind = Kind::parse(&agent).unwrap();
                if task != Task::Avg || !(1..=32).contains(&threads) || !(1..=60).contains(&rounds)
                    || matches!(&kind, Kind::Llm(m) if !AGENTS.contains(&m.as_str()))
                {
                    eprintln!("complex runs require avg, 1..=32 threads, 1..=60 rounds, and an allowed base agent");
                    std::process::exit(1);
                }
                let result = swarm::squad::run(&parse_complex(&spec).unwrap(), &Agent::new(&kind, seed).unwrap(),
                    seed, rounds, threads, anchors, token_budget).unwrap();
                println!("{}", serde_json::to_string_pretty(&json!({"complex": spec, "agent": agent, "seed": seed,
                    "rounds": rounds, "token_budget": token_budget, "result": result})).unwrap());
                return;
            }
            let c = Config { graph: graph.unwrap(), task, agent, rounds, seed, why: String::new(), mech: None };
            match ledger {
                Some(l) => { execute(&c, &l, &traces, threads).unwrap(); }
                None => {
                    let o = run(&c, &agents(&c).unwrap(), None, threads).unwrap();
                    println!("{}", serde_json::to_string_pretty(&json!({"prediction": o.prediction, "result": o.result})).unwrap());
                }
            }
        }
        Cmd::Suite { file, ledger, traces, threads } => {
            let cs: Vec<Config> = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
            for c in cs {
                if load(&ledger).iter().any(|o| o.config == c) {
                    continue;
                }
                if let Err(e) = validate(&c).and_then(|_| execute(&c, &ledger, &traces, threads).map(|_| ())) {
                    eprintln!("skip {}: {e}", c.graph);
                }
            }
        }
        Cmd::Score { ledger, runs, mech, target, budget_tokens } => {
            let rs = load(&ledger);
            if runs {
                println!("{}", score::runs_table(&rs));
            }
            if mech {
                println!("{}", score::mech_table(&rs));
                println!("{}", score::pareto_table_with_budget(&rs, &target, budget_tokens));
                if rs.iter().any(|o| o.config.mech.as_ref().is_some_and(|m| m.event.is_some() || m.occ)) {
                    println!("{}", score::async_table(&rs));
                }
            } else {
                println!("{}", score::table(&rs));
            }
        }
        Cmd::Curve { ledger, task, stat, post_prune } => {
            let task: Task = serde_json::from_value(json!(task)).expect("task avg|max");
            println!("{}", serde_json::to_string_pretty(&score::curve(&load(&ledger), task, stat, post_prune)).unwrap())
        }
        Cmd::Loop { ledger, traces, proposer, claims, budget, hours, threads } => {
            let t0 = Instant::now();
            let mut log = Trace::new(Some(&traces.join(format!("proposer-{}.jsonl", load(&ledger).len())))).unwrap();
            let claims = std::fs::read_to_string(claims).unwrap();
            let mut iter = 0;
            let mut feedback = String::new();
            loop {
                let used = key_usage().unwrap_or(f64::INFINITY);
                if used >= budget || t0.elapsed().as_secs_f64() > hours * 3600.0 {
                    eprintln!("stop: usage ${used:.2}, {:.1} h", t0.elapsed().as_secs_f64() / 3600.0);
                    break;
                }
                let rs = load(&ledger);
                let recent = &rs[rs.len().saturating_sub(80)..];
                let prompt = format!(
"You are the proposer in an overnight auto-research loop testing a research note on graph scaling laws for LLM agent swarms.
Your job: choose the next batch of experiments most likely to FALSIFY or sharpen the note's claims. Prefer experiments that (a) fill gaps where a test has too few runs, (b) push a law to where it might break (larger n, high degree, hubs, noisier models), (c) replicate surprising results with new seeds. Do not repeat a config already in the ledger.

# Claims under test
{claims}

# Objective tests so far
{tests}
# Ledger (last {nr} of {tot} runs)
{table}
# Last iteration feedback
{feedback}

# Experiment schema
Each config: {{\"graph\": spec, \"task\": \"avg\"|\"max\", \"agent\": a, \"rounds\": 1..60 for llm agents (1..5000 for exact/noisy), \"seed\": int, \"why\": short reason}}.
graph specs: ring:n, star:n, tree:n, complete:n, exp:n, rand:n:d:seed (d even), lps:p:q (p,q distinct primes = 1 mod 4; lps:13:5 n=120 d=14, lps:17:5 n=120 d=18, lps:29:5 n=60 d=30, lps:5:13 n=2184 too big).
Limits: n <= 512, total directed edges <= 70000, estimated cost <= $1.5 per run.
agents: exact (noise-free rounding), noisy:<sigma> (Gaussian calibration), llm:<model> with model in {agents:?}.
Each LLM call sees its own value plus its neighbours' values (k = degree + 1 integers in 0..999) and must return their rounded mean (avg) or max (max).
Steady-state noise is measured only after the predicted 1% round (prediction.rounds_1pct, printed as pred in the ledger) and after rounds/2, so give avg runs rounds >= 2*pred+4 and >= 20. Graphs whose pred exceeds ~25 (ring, tree at n>=64) never reach steady state within 60 rounds: use them for reach, not noise.
LLM errors are state-dependent: once neighbours agree the model echoes the shared value, so disagreement collapses and the error instead moves the consensus value (drift = pi-mean(final) - pi-mean(x0); drift_pred = sqrt(sum pi_i^2 e_it^2) for independent errors).
Budget used so far: ${used:.2} of ${budget:.0}.

Reply with JSON only: {{\"hypothesis\": \"one sentence\", \"configs\": [up to 8 configs]}}",
                    tests = score::table(&rs), nr = recent.len(), tot = rs.len(), table = score::runs_table(recent), agents = AGENTS);
                let (v, cost, text) = match propose(&proposer, &prompt) {
                    Ok(x) => x,
                    Err(e) => {
                        eprintln!("proposer error: {e}");
                        feedback = format!("Your last reply could not be parsed: {}", e.chars().take(300).collect::<String>());
                        std::thread::sleep(Duration::from_secs(30));
                        continue;
                    }
                };
                let mut accepted = vec![];
                let mut rejected = vec![];
                for c in v["configs"].as_array().cloned().unwrap_or_default() {
                    match serde_json::from_value::<Config>(c.clone()).map_err(|e| e.to_string()).and_then(|c| validate(&c).map(|_| c)) {
                        Ok(c) if !rs.iter().any(|o| o.config.graph == c.graph && o.config.task == c.task && o.config.agent == c.agent && o.config.seed == c.seed) => accepted.push(c),
                        Ok(c) => rejected.push(format!("{}: duplicate", c.graph)),
                        Err(e) => rejected.push(format!("{c}: {e}")),
                    }
                }
                log.push("propose", json!({"iter": iter, "model": proposer, "cost": cost, "hypothesis": v["hypothesis"], "reply": text, "accepted": accepted, "rejected": rejected}));
                log.flush();
                eprintln!("iter {iter}: {} | accepted {} rejected {}", v["hypothesis"], accepted.len(), rejected.len());
                let mut errs = vec![];
                for c in &accepted {
                    if let Err(e) = execute(c, &ledger, &traces, threads) {
                        errs.push(format!("{}: {e}", c.graph));
                    }
                }
                feedback = format!("hypothesis: {}\naccepted {} configs; rejected: {:?}; run errors: {:?}", v["hypothesis"], accepted.len(), rejected, errs);
                iter += 1;
            }
        }
    }
}
