//! The trace agent: an append-only, hash-chained JSONL log.
//! Line k is {"i","kind","prev","h","body"} with h = sha256("{i}\n{prev}\n{kind}\n{body}") and
//! body serialised with sorted keys, so any edit to any line breaks every later hash.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

pub fn link(i: u64, prev: &str, kind: &str, body: &Value) -> String {
    let mut h = Sha256::new();
    h.update(format!("{i}\n{prev}\n{kind}\n{}", serde_json::to_string(body).unwrap()));
    hex::encode(h.finalize())
}

#[derive(Clone, Debug)]
pub struct Event {
    pub i: u64,
    pub kind: String,
    pub prev: String,
    pub h: String,
    pub body: Value,
}

/// Writes events to an optional file and always keeps the chain head in memory.
pub struct Trace {
    out: Option<BufWriter<File>>,
    pub head: String,
    pub len: u64,
}

impl Trace {
    pub fn new(path: Option<&Path>) -> std::io::Result<Self> {
        let out = match path {
            Some(p) => {
                if let Some(d) = p.parent() {
                    std::fs::create_dir_all(d)?;
                }
                Some(BufWriter::new(File::create(p)?))
            }
            None => None,
        };
        Ok(Trace { out, head: GENESIS.to_string(), len: 0 })
    }

    pub fn push(&mut self, kind: &str, body: Value) -> String {
        let h = link(self.len, &self.head, kind, &body);
        if let Some(o) = self.out.as_mut() {
            let line = json!({"i": self.len, "kind": kind, "prev": self.head, "h": h, "body": body});
            writeln!(o, "{}", serde_json::to_string(&line).unwrap()).unwrap();
        }
        self.head = h.clone();
        self.len += 1;
        h
    }

    pub fn flush(&mut self) {
        if let Some(o) = self.out.as_mut() {
            o.flush().unwrap();
        }
    }
}

pub fn read(path: &Path) -> Result<Vec<Event>, String> {
    // committed traces are gzipped: <name>.jsonl.gz is read in place of a missing <name>.jsonl
    let gz = PathBuf::from(format!("{}.gz", path.display()));
    let (path, zipped) = if !path.exists() && gz.exists() { (gz.as_path(), true) } else { (path, path.extension().map_or(false, |e| e == "gz")) };
    let f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let src: Box<dyn Read> = if zipped { Box::new(flate2::read::GzDecoder::new(f)) } else { Box::new(f) };
    let mut ev = vec![];
    for (k, line) in BufReader::new(src).lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_str(&line).map_err(|e| format!("line {k}: {e}"))?;
        let s = |f: &str| v[f].as_str().map(str::to_string).ok_or(format!("line {k}: no {f}"));
        ev.push(Event {
            i: v["i"].as_u64().ok_or(format!("line {k}: no i"))?,
            kind: s("kind")?,
            prev: s("prev")?,
            h: s("h")?,
            body: v["body"].clone(),
        });
    }
    Ok(ev)
}

/// Checks indices, back-links and every hash. Returns the head hash.
pub fn verify_chain(ev: &[Event]) -> Result<String, String> {
    let mut prev = GENESIS.to_string();
    for (k, e) in ev.iter().enumerate() {
        if e.i != k as u64 || e.prev != prev {
            return Err(format!("event {k}: broken link"));
        }
        if link(e.i, &e.prev, &e.kind, &e.body) != e.h {
            return Err(format!("event {k}: hash mismatch ({})", e.kind));
        }
        prev = e.h.clone();
    }
    Ok(prev)
}
