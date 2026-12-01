# ice: embedded Lean 4 for the ICE gate (note §10)

Lean 4 definitions and theorems for the two-prover zero-knowledge gate of [`../graph-scaling-laws.md`](../graph-scaling-laws.md) §10, plus `ice-verify`, which re-checks the transcripts written by `../swarm`'s `ice` binary with the same definitions. Only Lean core is used (no Mathlib).

| module | contents |
|---|---|
| `Ice/Commit.lean` | BGKW commitment c = w ⊕ (b · r): `opens_commit`, `perfect_hiding`, `binding`, `binding_unique`, `collusion` |
| `Ice/Color.lean` | 3-colouring round with a random permutation of Fin 3: `complete`, `sound`, `zero_knowledge`, the 2-bit colour code `dec_enc` |
| `Ice/Critic.lean` | proof-carrying critic successors: `Lineage.sound`, `Accepted.better` |
| `Ice/Engine.lean` | gate descriptions (m, q, k, R, s), the exact bound `boundOk`, self-construction `adopt`: `adopt_ok`, `boundOk_succ` |
| `Ice/Transcript.lean` | transcript format and checker |
| `Main.lean` | `ice-verify <transcript>...` and `ice-verify bound m q k R s` (prints 1 iff `boundOk`) |

```sh
lake build                                     # toolchain from lean-toolchain (elan)
.lake/build/bin/ice-verify bound 96 1000 64 1330 20   # 1
.lake/build/bin/ice-verify bound 96 1000 64 1300 20   # 0
cd ../swarm && cargo build --release && ./target/release/ice suite --out /tmp/ice-out --lean ../ice/.lake/build/bin/ice-verify
```

[`suite.txt`](suite.txt) is the output of the last command. Transcripts (≈ 21 MB) are not committed; the suite is deterministic and regenerates them.

**Transcript format.** One record per line, all fields natural numbers:

- `gate <id> <m> <q> <k> <R> <s>`, then m lines `edge <u> <v>`
- `round <e> <u> <v> <c₀..c₃> <r₀..r₃> <w₀..w₃> <b₀..b₃> <acc>`: the challenged edge, the four commitments (lo and hi bit of u, then of v), the verifier's challenges, the opened pads and bits, and Rust's round verdict
- `verdict <acc> <rounds>`
- `lineage <m> <q> <k> <R> <s> <ok>`: one self-construction proposal and its judge verdict

The checker recomputes m and q from the edges, checks `boundOk` for every gate, re-opens every commitment, decodes and compares the colours, and fails at the first line where Lean and Rust disagree.
