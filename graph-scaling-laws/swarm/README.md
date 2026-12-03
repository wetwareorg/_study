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
| `rsi run '<config>'` / `rsi suite <file.json> --ledger <f>` | the graph as an RSI environment (note §9): generators propose degree-preserving edge swaps with a claimed utility, a pinned critic accepts or refuses, every verdict is traced; `suite` prints the per-run table |
| `rsi verify <file>...` | checks the chain and critic pin, replays every accepted swap from the start graph, re-derives every `top` verdict and compares the end spectrum |
| `ice suite [--out DIR] [--lean ICE_VERIFY]` | ICE (note §10): two-prover BGKW commitments and a zero-knowledge 3-colouring gate on guarded nodes; prints E1–E5, writes Lean-checkable transcripts to DIR and, with `--lean`, re-checks them with [`../ice`](../ice)'s `ice-verify` |
| `trace verify <file>...` | checks every SHA-256 link, then replays the run offline from the recorded replies and compares every event (proposer logs are chain-checked only) |

Graph specs: `ring:n`, `star:n`, `tree:n`, `complete:n`, `exp:n`, `rand:n:d:seed` (even d), `lps:p:q` (distinct primes ≡ 1 mod 4).
Complex specs: `ko:<f in binary>` (Kaufman–Oppenheim coset complex of EL₃(F₂[t]/f), e.g. `ko:1000` = t³), `torus:m`, `rand3:n:k:seed` (k random partitions into squads), `clique:<graph spec>`.

`swarm run --complex torus:64 --agent noisy:20 --rounds 60 --threads 16 --anchors 4096` samples overlapping three-agent squads for averaging and audits one shared-edge pair per batch. Here `torus:64` has 4,096 vertices; `--anchors` chooses a fixed number of verified squads by seed. Anchors still call the original agent but substitute its exact rounded local answer. `--token-budget` caps the committed prefix, not billed usage; the output reports both because a batch can already be in flight. Live agents accept `OPENROUTER_API_KEY` (or the legacy `OPENROUTER_KEY`).

`swarm score --mech --budget-tokens 2000 --ledger ...` reports reach at a common token cap and cost/token intervals conditional on reaching the target. Use separate calibration ledgers for each pruning policy: `swarm curve --post-prune --task avg --stat median --ledger ...` reads only pruned runs, and `--task max` or `--stat p90` switches the task or statistic.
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
./target/release/rsi suite suites/rsi.json --ledger /tmp/rsi.jsonl --traces traces/rsi --threads 8   # §9, free, ~2 min; a fresh ledger so every trace is regenerated
./target/release/rsi verify traces/rsi/*.jsonl --ledger ledger/rsi.jsonl   # each head must match the committed ledger
(cd ../ice && lake build) && ./target/release/ice suite --out /tmp/ice-out --lean ../ice/.lake/build/bin/ice-verify   # §10, free, ~15 s; output = ../ice/suite.txt
```

Use a dedicated OpenRouter **runtime** key with a hard credit limit: `loop` stops when the key's usage reaches `--budget`. A [management key](https://openrouter.ai/docs/features/provisioning-api-keys) can create and delete a capped runtime key, but cannot call models. Pass only the runtime key to swarm, check its spend at `GET /api/v1/key`, and revoke it after the run.

The [WET-171 live experiments](../graph-scaling-laws.md) record model IDs, seeds, token caps, and costs. Gated OCC used 1.16–2.64× as many tokens in the five jointly successful scheduler pairs; anchors reduced absolute early drift in two of four squad pairs; live calibration did not reduce the top-rung calls at the tested tolerance. The key reported $0.059668200 used; completion costs summed to $0.061099900. The runtime key was deleted.

To reproduce the scheduler ablation, run paired averaging configs with and without `"event": 2, "occ": true`, using a fresh ledger and `trace verify`. For the anchor ablation, add `--token-budget 2400 --agent llm:google/gemma-3-4b-it --threads 4 --rounds 14` to `run --complex`, using the same seed with zero or half of the squads anchored. For the ladder ablation, build each task curve from one-round gap-pruned calibration runs, then score the held-out ledger at the same caps.

**Mechanics (§8).** A config may carry `"mech": {"name", "boundary", "verify": τ, "ladder": [agents], "gamma": γ, "prune": {"svn_loss" | "gap_min"}, "eps": ε, "curve": {...}}` (`src/mech.rs`). `ladder` lists the agents above `agent`, cheapest first; `google/gemini-4-neon` is allowed only on a ladder or in one-round calibration runs. Mechanic runs add `t` (tier) and `final` to `call` events and `skips`, `calls_by_tier`, `k_sum`, `m_used` to the result; configs without `mech` serialise and replay as before.

**RSI environment (§9).** A config is `{"start": "circ:n:d" | "mix:n:d:seed", "gen": {"search": {"m"}} | {"fiedler": {"m"}} | "oracle" | {"liar": {"by"}} | {"rsi": {"start": {"p_fiedler", "m"}, "every", "horizon"}}, "critic": "top" | "trust" | "local" | {"spot": {"p", "ban"}}, "budget", "seed"}` (`src/rsi.rs`). `budget` counts eigensolves; it is checked before each step, so a run can overshoot by one step (a search batch plus its check, or one policy proof). `suite` skips configs already in the ledger, and traces are not committed: regenerate them into a fresh ledger and verify against the committed one. Trace kinds: `config` (with `critic_id`), `verdict` (swap, claim, accept, reason), `policy` (a policy rewrite and the critic's re-execution), `ban`, `result`.

**Trace format.** One JSON object per line: `{"i", "kind", "prev", "h", "body"}` with `h = sha256(i | prev | kind | body)` and `prev` the previous `h` (the first `prev` is 64 zeros). Kinds: `config` (graph, metrics, initial values), `prediction`, `call` (round, node, inputs k, exact answer, parsed answer, raw reply, tokens, cost, latency), `round` (disagreement, consensus drift, tokens) and `result`. Traces are not committed: the overnight run's are about 250 MB gzipped. Each ledger line keeps the trace's head hash, so a published trace can be checked against it. [`score.md`](score.md) is the scored table for the committed ledgers. T4 reads round-1 calls from the traces, so it needs them on disk.
