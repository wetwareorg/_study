# swarm: Rust measure / trace agents for graph-scaling-laws

Tests the claims in [`../graph-scaling-laws.md`](../graph-scaling-laws.md) with real token-minimal LLM agents. Each agent sits on a graph node, sees its own integer and its neighbours' (k = degree + 1 values), and replies with one number. Each call is about 60 prompt tokens and at most 8 completion tokens.

| binary | does |
|---|---|
| `measure <spec>...` | builds the graph and prints spectrum, Ramanujan bound, gap, diameter, tr(L⁺)/n and the four entropies (`--json` for machine output) |
| `swarm run` | one experiment: records a prediction, runs the agents round by round and writes a hash-chained trace |
| `swarm suite <file.json>` | runs every config in a JSON array that is not yet in the ledger |
| `swarm loop` | auto-research: a proposer model reads [`claims.md`](claims.md), the test table and the ledger, then picks configs that could falsify the note; stops at the OpenRouter key's usage budget or time limit |
| `swarm score` | objective tests T1–T6 over a ledger (`--runs` adds the per-run table) |
| `trace verify <file>...` | checks every SHA-256 link, then replays the run offline from the recorded replies and compares every event |

Graph specs: `ring:n`, `star:n`, `tree:n`, `complete:n`, `exp:n`, `rand:n:d:seed` (even d), `lps:p:q` (distinct primes ≡ 1 mod 4).
Agents: `exact`, `noisy:<sigma>`, `llm:<openrouter-model>`.

```sh
cargo build --release && cargo test --release
./target/release/measure lps:13:5 rand:128:6:1 star:128
./target/release/swarm suite suites/exact.json --ledger ledger/exact.jsonl --traces traces/exact   # free, deterministic
OPENROUTER_KEY=... ./target/release/swarm suite suites/llm.json --ledger ledger/llm.jsonl --traces traces/llm
OPENROUTER_KEY=... ./target/release/swarm loop --ledger ledger/all.jsonl --traces traces/loop --claims claims.md --budget 45 --hours 7
./target/release/swarm score --ledger ledger/all.jsonl --runs
./target/release/trace verify traces/llm/*.jsonl      # reads the committed .jsonl.gz files
```

Use a dedicated OpenRouter key with a hard credit limit: `loop` stops when the key's usage reaches `--budget`.

**Trace format.** One JSON object per line: `{"i", "kind", "prev", "h", "body"}` with `h = sha256(i | prev | kind | body)` and `prev` the previous `h` (the first `prev` is 64 zeros). Kinds: `config` (graph, metrics, initial values), `prediction`, `call` (round, node, inputs k, exact answer, parsed answer, raw reply, tokens, cost, latency), `round` (disagreement, consensus drift, tokens) and `result`. LLM traces are committed gzipped; exact traces are deterministic and can be regenerated, so they are not committed.
