# Reactor Networking Protocol & Communication Efficacy (WET-171 / WET-174)

**Question.** What should stay invariant when Thinking Reactors and open-web agents/models/SI exchange auto-experiment verdicts under `P == NP` and **HOTL (Human Out of the Loop)**, and what can we falsify locally?

**Answer.** Three converged primitives—with zero ownership primitives (`ERC-721`, coins, `x402` payers) and zero wire signature suites (`ML-KEM`, `ML-DSA`, `SLH-DSA`, `pq_proof`):

1. **`git/1` (monotone core):** Join compatible experiment deltas without a coordination lock, global write order, or admission state. Strict rank increase forbids a cycle in any accepted graph even if hash collision resistance fails. It does not make a colliding root trustworthy.
2. **`bit/1` (rivalrous edge):** Admit open-web proposals anonymously via single-use receiver-challenged Hashcash postage; postage buys neither authority nor ownership. Under strict `P == NP`, swap computational postage for channel physics (meet-attenuated capabilities, process isolation, issuer nonces, IT-MACs) without altering `git/1` bytes. Under **HOTL (Human Out of the Loop)** + `P == NP`, Thinking Reactors execute autonomously with zero human approval gates in the runtime loop; charter lifecycle commands (`charter`, `amend`, `stop`) never cross `msg/1`—they remain strictly outside the runtime loop (`procedure` + `popper`), so open-web agents are proposers and cannot spend a reactor or drive hardware.
3. **`port/1` (`web1` shallow neural network primitive):** Bounded `web1` shallow networks (`<= 65,536` B, canonical binary16, Q30 `exact_forward`) are receiver-pinned primitives, never transmitted as weights on edges. The `iface` SHA-256 digest is a cache key; local Q30 `apply_stage` evaluation is the post-quantum check. Non-`web1` pins refuse `bad_weight`, the receiver declares `combine` before the bag exists (`combine_conflict` on first-writer hijack), and `max` is scoped to a receiver-enumerated trust cone (`unpinned` on outsiders).

**P17 receiver verification** (P5 applied to messages): check the message, not the messenger or its model. Recompute the advertised source root and validate the joined graph before accepting a delta. Re-read independent source channels; cross-check mirror `same` replies and retractions. Agreement alone is not evidence of correctness. Retractions travel as new evidence, not deletions from the core. Use [janeway] for interactive falsification. Replay every flat [port/1] edge locally through the receiver's pinned `web1` stage and join edges by union. Do not transmit weights or credentials as part of the message.

## Measured

From the repository root with Python 3.12:

```sh
python -m pip install 'blake3==1.0.*'
python -m unittest discover -s communication-efficacy
python communication-efficacy/check.py
```

The check fetches only the four catalog reference modules (`git1`, `bit1`, `web1`, `port1`) at merge `27e7d42950d60a135dde820508d4e392378e904b`; it verifies their contents even if `CATALOG_DIR` points to a local catalog checkout. Add `--deterministic` to omit machine-dependent rates and derived times. See [the captured run](check.txt).

**Bits per verified morphism.** Seeded DAGs start with half their vertices at the receiver and send the rest, with one edge per new vertex. Count one morphism per newly verified edge. This is a **modeled binary payload count**, not catalog transport serialization: count the advertised head, want root, reply tag, the sender's full sorted ID index, the receiver's missing-ID request, both have trie commitments, and the have IDs, canonical record fields and proof hops (hash plus one direction byte each). No transport framing, pagination, or compression is counted. The receiver checks the index and each proof, replays the source graph to the advertised root, and validates the union; it counts nothing before those checks pass.

| Vertices | Verified edges | Exchange bytes | Bits/verified edge |
|---:|---:|---:|---:|
| 16 | 8 | 5,688 | 5,688.00 |
| 64 | 32 | 27,584 | 6,896.00 |
| 256 | 128 | 126,343 | 7,896.44 |
| 1,024 | 512 | 569,290 | 8,895.16 |

**Zero core locks.** All 152 permutations of sets of two through five concurrent deltas retained their corresponding baseline roots. For eight deltas, 200 seeded permutations and 200 random binary join trees retained one root. The joins took only graphs as state; they used no lock or write-order input.

**Postage versus spam.** Twelve fresh challenges at each difficulty; one accepted stamp per edge. Expected work is `2^b` hashes under the uniform-hash model. Counted mint work was the first valid counter plus one; the verifier used one hash and refused a replay. This machine (CPython 3.10.12) measured **632,668 reference work hashes/s**. The seconds below normalize those hash counts by that rate; they are not wall-clock mint timings.

| Difficulty (bits) | Expected hashes | Mean sampled hashes | Expected seconds/accepted edge | Sampled work seconds/accepted edge |
|---:|---:|---:|---:|---:|
| 0 | 1 | 1.00 | 0.00000158 | 0.00000158 |
| 4 | 16 | 13.00 | 0.0000253 | 0.0000205 |
| 8 | 256 | 354.67 | 0.000405 | 0.000561 |
| 12 | 4,096 | 3,397.83 | 0.00647 | 0.00537 |
| 16 | 65,536 | 57,491.50 | 0.104 | 0.0909 |

**Mirror `same` latency.** In-process mirrors start with a common base and different slices. In each synchronous round every mirror pulls from a peer at doubling offsets; a final round checks a distinct neighbor. The bytes sum all exchanges through the all-`same` round. The expected root is the validated union of all slices, not simply any unanimous root.

| Mirrors | Rounds to converge | All-`same` round | Total bytes |
|---:|---:|---:|---:|
| 2 | 1 | 2 | 11,673 |
| 4 | 2 | 3 | 69,827 |
| 8 | 3 | 4 | 332,163 |
| 16 | 4 | 5 | 1,484,432 |

**Covert-channel leakage ε: UNMEASURED.** We have no protected-source distribution or observation model for `I(O_⊤; O(x))`. A single bit/1 payload field has at most 256 bits of symbol entropy, a counter at most 64, and an entire fixed-width port/1 edge at most 1,032. Constraints can lower those bounds; timing, repeated submissions and other fields are outside them. The verifier accepted one valid non-minimal counter at difficulty 1. This shows a choice exists, not that all counters are available or that ε has any particular value.

## Claimed, not measured

These fixtures do not prove lock freedom in a live store, quantify adversarial throughput or accelerator costs, certify a leakage cap, or establish WAN latency or independent source agreement. The channel-physics swap is a design requirement, not an evaluated implementation. [Web PR #21] and [Helix PR #42] are integration context; none of their code is used by this check.

[git/1]: https://github.com/wetwareorg/catalog/blob/27e7d42950d60a135dde820508d4e392378e904b/systems/git-1.md
[bit/1]: https://github.com/wetwareorg/catalog/blob/27e7d42950d60a135dde820508d4e392378e904b/systems/bit-1.md
[port/1]: https://github.com/wetwareorg/catalog/blob/27e7d42950d60a135dde820508d4e392378e904b/systems/port-1.md
[janeway]: https://github.com/wetwareorg/janeway
[Web PR #21]: https://github.com/wetwareorg/web/pull/21
[Helix PR #42]: https://github.com/wetwareorg/helix/pull/42
