# swarm: Rust measure / trace agents for graph-scaling-laws

Tests the claims in [`../graph-scaling-laws.md`](../graph-scaling-laws.md) with real token-minimal LLM agents. Each agent sits on a graph node, sees its own integer and its neighbours' (k = degree + 1 values), and replies with one number. Each call is about 60 prompt tokens and at most 8 completion tokens.

| binary | does |
|---|---|
| `measure <spec>...` | builds the graph and prints spectrum, Ramanujan bound, gap, diameter, tr(L⁺)/n and the four entropies (`--json` for machine output) |
| `swarm run` | one experiment: records a prediction, runs the agents round by round and writes a hash-chained trace |
| `swarm suite <file.json>` | runs every config in a JSON array that is not yet in the ledger |
| `swarm loop` | auto-research: a proposer model reads [`claims.md`](claims.md), the test table and the ledger, then picks configs that could falsify the note; stops at the OpenRouter key's usage budget or time limit |
| `swarm score` | objective tests T1–T6 over a ledger (`--runs` adds the per-run table; `--mech` prints mechanics vs. their "base" run, note §8) |
| `swarm curve` | calibrated mean \|error\| by inputs k per agent from round-1 averaging calls, as `Mech::curve` JSON |
| `complex <spec>... [--audit]` | builds a 2-complex of squads and prints degree, link and skeleton spectra, H¹(F₂) and seam rejection; `--audit` prints the planted-coalition table of note §7.3 |
| `trace verify <file>...` | checks every SHA-256 link, then replays the run offline from the recorded replies and compares every event (proposer logs are chain-checked only) |

Graph specs: `ring:n`, `star:n`, `tree:n`, `complete:n`, `exp:n`, `rand:n:d:seed` (even d), `lps:p:q` (distinct primes ≡ 1 mod 4).
Complex specs: `ko:<f in binary>` (Kaufman–Oppenheim coset complex of EL₃(F₂[t]/f), e.g. `ko:1000` = t³), `torus:m`, `rand3:n:k:seed` (k random partitions into squads), `clique:<graph spec>`.
Agents: `exact`, `noisy:<sigma>`, `llm:<openrouter-model>`.

```sh
cargo build --release && cargo test --release
./target/release/measure lps:13:5 rand:128:6:1 star:128
./target/release/complex torus:256 rand3:65536:6:1 ko:111 ko:1000 && ./target/release/complex --audit torus:256 ko:111 ko:1000
./target/release/swarm suite suites/exact.json --ledger ledger/exact.jsonl --traces traces/exact   # free, deterministic
OPENROUTER_KEY=... ./target/release/swarm suite suites/llm.json --ledger ledger/llm.jsonl --traces traces/llm
OPENROUTER_KEY=... ./target/release/swarm loop --ledger ledger/all.jsonl --traces traces/loop --claims claims.md --budget 45 --hours 7
./target/release/swarm score --ledger ledger/all.jsonl --runs
./target/release/swarm suite suites/mech-free.json --ledger ledger/mech-free.jsonl            # §8, free
./target/release/swarm score --ledger ledger/mech-free.jsonl --mech
OPENROUTER_KEY=... ./target/release/swarm suite suites/mech-mode.json --ledger ledger/mode.jsonl --traces traces/mode   # §8.2 non-numeric probe, ~$0.07
./target/release/trace verify traces/llm/*.jsonl traces/loop/*.jsonl   # also reads .jsonl.gz
```

Use a dedicated OpenRouter key with a hard credit limit: `loop` stops when the key's usage reaches `--budget`.

**Mechanics (§8).** A config may carry `"mech": {"name", "boundary", "verify": τ, "ladder": [agents], "gamma": γ, "prune": {"svn_loss" | "gap_min"}, "eps": ε, "curve": {...}}` (`src/mech.rs`). `ladder` lists the agents above `agent`, cheapest first; `google/gemini-4-neon` is allowed only on a ladder or in one-round calibration runs. Mechanic runs add `t` (tier) and `final` to `call` events and `skips`, `calls_by_tier`, `k_sum`, `m_used` to the result; configs without `mech` serialise and replay as before.

**Trace format.** One JSON object per line: `{"i", "kind", "prev", "h", "body"}` with `h = sha256(i | prev | kind | body)` and `prev` the previous `h` (the first `prev` is 64 zeros). Kinds: `config` (graph, metrics, initial values), `prediction`, `call` (round, node, inputs k, exact answer, parsed answer, raw reply, tokens, cost, latency), `round` (disagreement, consensus drift, tokens) and `result`. Traces are not committed: the overnight run's are about 250 MB gzipped. Each ledger line keeps the trace's head hash, so a published trace can be checked against it. [`score.md`](score.md) is the scored table for the committed ledgers. T4 reads round-1 calls from the traces, so it needs them on disk.
