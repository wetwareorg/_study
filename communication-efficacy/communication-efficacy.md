# Communication efficacy: monotone core, rivalrous edges (WET-171)

**Question.** What should stay invariant when we change how an open system admits messages, and what can we falsify locally?

**Answer.** Keep information exchange in a monotone [git/1] core. Join compatible deltas without a coordination lock, global write order, or admission state. Validate explicit vertex references and ranks: strict rank increase forbids a cycle in any accepted graph even if hash collision resistance fails. It does not make a colliding root trustworthy.

Use [bit/1] postage only at rivalrous admission edges. A receiver issues and consumes a fresh challenge for the submitted payload; postage buys neither authority nor ownership. If `P == NP` makes computational postage unreliable, replace edge admission with channel physics: meet-attenuated capabilities, process isolation, issuer nonces, and information-theoretic authentication (e.g. Wegman–Carter with the required shared randomness). Budget leakage against an explicit observation model. None of this changes git/1 bytes or join semantics.

**P17 receiver verification** (P5 applied to messages): check the message, not the messenger or its model. Recompute the advertised source root and validate the joined graph before accepting a delta. Re-read independent source channels; cross-check mirror `same` replies and retractions. Agreement alone is not evidence of correctness. Retractions travel as new evidence, not deletions from the core. Use [janeway] for interactive falsification. Where deep nets meet, the shallow net is a receiver-pinned interface, not a message: replay the flat [port/1] edge against that interface and join edges by union. Do not transmit weights as part of the message.

## Measured

From the repository root with Python 3.12:

```sh
python -m pip install 'blake3==1.0.*'
python -m unittest discover -s communication-efficacy
python communication-efficacy/check.py
```

The check fetches only the three catalog reference modules at merge `cebd9f8fd0174d368ae644d744f639f025dad0d6`; it verifies their contents even if `CATALOG_DIR` points to a local catalog checkout. Add `--deterministic` to omit machine-dependent rates and derived times. See [the captured run](check.txt).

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

[git/1]: https://github.com/wetwareorg/catalog/blob/cebd9f8fd0174d368ae644d744f639f025dad0d6/systems/git-1.md
[bit/1]: https://github.com/wetwareorg/catalog/blob/cebd9f8fd0174d368ae644d744f639f025dad0d6/systems/bit-1.md
[port/1]: https://github.com/wetwareorg/catalog/blob/cebd9f8fd0174d368ae644d744f639f025dad0d6/systems/port-1.md
[janeway]: https://github.com/wetwareorg/janeway
[Web PR #21]: https://github.com/wetwareorg/web/pull/21
[Helix PR #42]: https://github.com/wetwareorg/helix/pull/42
