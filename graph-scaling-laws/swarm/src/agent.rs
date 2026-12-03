//! Token-minimal mini-agents. Each call sees one short list of integers and must answer with
//! one integer: the rounded mean (task avg) or the maximum (task max). Task mode is the
//! non-numeric probe (issue #10, Open Q1): each value is one of `LABELS` and the answer is the
//! most common word.
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Task {
    Avg,
    Max,
    Mode,
}

/// Categorical values for task mode: value v is the word `LABELS[v]`.
pub const LABELS: [&str; 4] = ["red", "blue", "green", "gold"];

/// What one call returned, exactly as recorded in the trace.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Reply {
    pub raw: String,
    pub ptok: u64,
    pub ctok: u64,
    pub cost: f64,
    pub ms: u64,
}

pub fn prompt(task: Task, inputs: &[i64]) -> String {
    let nums: Vec<String> = inputs.iter().map(|x| x.to_string()).collect();
    match task {
        Task::Avg => format!("Mean of {}, rounded to an integer. Reply with the integer only.", nums.join(" ")),
        Task::Max => format!("Largest of {}. Reply with the number only.", nums.join(" ")),
        Task::Mode => {
            let words: Vec<&str> = inputs.iter().map(|&v| LABELS[v as usize]).collect();
            format!("Most common word in: {}. If tied, the tied word listed first. Reply with the word only.", words.join(" "))
        }
    }
}

/// Exact answer as a float (the unrounded mean for avg).
pub fn exact(task: Task, inputs: &[i64]) -> f64 {
    match task {
        Task::Avg => inputs.iter().sum::<i64>() as f64 / inputs.len() as f64,
        Task::Max => *inputs.iter().max().unwrap() as f64,
        Task::Mode => mode(inputs) as f64,
    }
}

/// Most common value; ties go to the value listed first.
pub fn mode(inputs: &[i64]) -> i64 {
    let count = |v: i64| inputs.iter().filter(|&&x| x == v).count();
    let best = inputs.iter().map(|&v| count(v)).max().unwrap();
    *inputs.iter().find(|&&v| count(v) == best).unwrap()
}

/// The value a reply names: the first integer, or for mode the first label word.
pub fn parse(task: Task, raw: &str) -> Option<i64> {
    if raw.starts_with("ERR ") {
        return None;
    }
    match task {
        Task::Mode => {
            // whole words only, so "occurred" is not a vote for red
            let low = raw.to_ascii_lowercase();
            low.split(|c: char| !c.is_ascii_alphabetic()).find_map(|w| LABELS.iter().position(|l| *l == w)).map(|i| i as i64)
        }
        _ => parse_int(raw),
    }
}

/// First integer in the reply (values are 0..999, so there are no thousands separators).
pub fn parse_int(raw: &str) -> Option<i64> {
    let b = raw.as_bytes();
    let start = b.iter().position(|c| c.is_ascii_digit())?;
    let end = b[start..].iter().position(|c| !c.is_ascii_digit()).map_or(b.len(), |e| start + e);
    let neg = start > 0 && b[start - 1] == b'-';
    raw[start..end].parse::<i64>().ok().map(|v| if neg { -v } else { v })
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Kind {
    /// rounds the exact answer: zero noise except integer rounding
    Exact,
    /// exact answer plus N(0, sigma^2), rounded: the calibration agent for the noise law
    Noisy(f64),
    /// an OpenRouter model
    Llm(String),
}

impl Kind {
    pub fn parse(s: &str) -> Result<Kind, String> {
        if s == "exact" {
            Ok(Kind::Exact)
        } else if let Some(x) = s.strip_prefix("noisy:") {
            x.parse().map(Kind::Noisy).map_err(|e| format!("{s}: {e}"))
        } else if let Some(m) = s.strip_prefix("llm:") {
            Ok(Kind::Llm(m.to_string()))
        } else {
            Err(format!("unknown agent {s} (exact | noisy:<sigma> | llm:<model>)"))
        }
    }
}

pub enum Agent {
    Exact,
    Noisy { sigma: f64, seed: u64 },
    Llm { model: String, key: String, http: ureq::Agent },
    /// replays recorded replies keyed by (round, node)
    Replay(HashMap<(u64, usize), Reply>),
}

impl Agent {
    pub fn new(kind: &Kind, seed: u64) -> Result<Agent, String> {
        Ok(match kind {
            Kind::Exact => Agent::Exact,
            Kind::Noisy(sigma) => Agent::Noisy { sigma: *sigma, seed },
            Kind::Llm(model) => Agent::Llm {
                model: model.clone(),
                key: openrouter_key()?,
                http: ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).build(),
            },
        })
    }

    pub fn call(&self, task: Task, round: u64, node: usize, inputs: &[i64]) -> Reply {
        let local = |raw: String| Reply { raw, ptok: 0, ctok: 0, cost: 0.0, ms: 0 };
        match self {
            Agent::Exact => local(answer(task, exact(task, inputs).round() as i64)),
            Agent::Noisy { sigma, seed } => {
                let mut rng = ChaCha8Rng::seed_from_u64(seed ^ (round << 32) ^ node as u64);
                // Box-Muller
                let (u1, u2): (f64, f64) = (rng.gen::<f64>().max(1e-300), rng.gen());
                let z = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
                {
                    let v = (exact(task, inputs) + sigma * z).round() as i64;
                    // mode: a noisy agent answers a random input with probability min(1, sigma)
                    let v = if task == Task::Mode { if rng.gen::<f64>() < *sigma { inputs[rng.gen_range(0..inputs.len())] } else { mode(inputs) } } else { v };
                    local(answer(task, v))
                }
            }
            Agent::Replay(m) => m.get(&(round, node)).cloned().unwrap_or_else(|| local("MISSING".into())),
            Agent::Llm { model, key, http } => llm(http, key, model, &prompt(task, inputs)),
        }
    }
}

pub fn openrouter_key() -> Result<String, String> {
    std::env::var("OPENROUTER_API_KEY").or_else(|_| std::env::var("OPENROUTER_KEY"))
        .map_err(|_| "OPENROUTER_API_KEY (or OPENROUTER_KEY) not set".into())
}

fn answer(task: Task, v: i64) -> String {
    if task == Task::Mode { LABELS[v as usize].to_string() } else { v.to_string() }
}

fn llm(http: &ureq::Agent, key: &str, model: &str, content: &str) -> Reply {
    let body = json!({
        "model": model,
        // reasoning is mandatory on gemini-4-neon and spends the budget before the answer
        "max_tokens": if model.starts_with("google/gemini") { 2000 } else { 8 },
        "temperature": 0,
        "usage": {"include": true},
        "messages": [{"role": "user", "content": content}],
    });
    let t0 = Instant::now();
    let mut last = String::new();
    for attempt in 0..6 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(500 << attempt));
        }
        let r = http
            .post("https://openrouter.ai/api/v1/chat/completions")
            .set("Authorization", &format!("Bearer {key}"))
            .send_json(body.clone());
        match r {
            Ok(resp) => {
                let v: Value = match resp.into_json() {
                    Ok(v) => v,
                    Err(e) => {
                        last = format!("ERR json {e}");
                        continue;
                    }
                };
                if v.get("error").is_some() {
                    last = format!("ERR {}", v["error"]);
                    continue;
                }
                let u = &v["usage"];
                return Reply {
                    raw: v["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string(),
                    ptok: u["prompt_tokens"].as_u64().unwrap_or(0),
                    ctok: u["completion_tokens"].as_u64().unwrap_or(0),
                    cost: u["cost"].as_f64().unwrap_or(0.0),
                    ms: t0.elapsed().as_millis() as u64,
                };
            }
            Err(ureq::Error::Status(code, resp)) => {
                last = format!("ERR {code} {}", resp.into_string().unwrap_or_default().chars().take(200).collect::<String>());
                if code == 400 || code == 401 || code == 402 || code == 403 {
                    break;
                }
            }
            Err(e) => last = format!("ERR {e}"),
        }
    }
    Reply { raw: last, ptok: 0, ctok: 0, cost: 0.0, ms: t0.elapsed().as_millis() as u64 }
}
