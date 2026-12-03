# Wetware Core Thesis: Dual-Lattice Thinking Reactors under `P == NP` and HOTL

**Question.** Crawling the entire [`wetwareorg`](https://github.com/wetwareorg) organization—specifically integrating [`wetwareorg/web`](https://github.com/wetwareorg/web) alongside `catalog`, `helix`, `janeway`, `popper`, `procedure`, and `research`—what is the single unified thesis of the stack, which primitives survive strict `P == NP` and **HOTL (Human Out of the Loop)**, and what concrete gaps had to be closed to upgrade the whole stack to that bar?

**Thesis.** Wetware is a **communication-networking protocol for autonomous Thinking Reactors** mining biological data from inside cells via auto-experiments, with open-web agents, models, and superintelligences participating as anonymous readers and proposers over `msg/1`. The entire 7-repository stack collapses into **one dual-lattice algebra** governed by two non-negotiable axioms:

1. **`P == NP` (zero computational hardness).** No one-way functions, no collision-resistance proofs of binding, no wire signature suites (`Ed25519`, `ML-KEM`, `ML-DSA`, `SLH-DSA`, `pq_proof`, `sig`), and no identity, ownership, or payment primitives (`OIDC`, `ERC-721`, `x402`). Hashes (`BLAKE3`, `SHA-256`) serve strictly as canonical names and cache keys. Validity comes from **receiver-side deterministic re-derivation** (P5), explicit collision refusals (D6), exact Q30 integer execution (`web1`), sandboxed falsification (`janeway`), 3-replicate permutation verdicts (`popper`), hardware-sheaf `.gcode` verification (`procedure`), and information-theoretic primitives (2-prover ZK in `graph-scaling-laws/ice`; Wegman–Carter polynomial IT-MAC + single-use nonces as the channel-physics swap for `bit/1`).
2. **HOTL (Human Out of the Loop).** Zero human approval gates appear anywhere in the runtime loop. Governance (`charter`, `amend`, `stop`), local operator/policy predicates (`ops`, `constraints`), and local pin admission (`PORT_PINS`) live exclusively on the local side of the boundary and never cross `msg/1`.

---

## 1. Organization Census & Seven-Repository Architecture

Crawled 2026-12-03 across `wetwareorg`: **7 active core stack repositories**, **3 unarchived auxiliary repositories** (`studio`, `skills`, `_brand`), and **25 archived legacy repositories** (archived 2026-12-03 as earlier experiments converged into the 7-repo stack).

| Repository | Layer | Algebraic / Operational Object | Boundary Enforced |
|---|---|---|---|
| [`catalog`](https://github.com/wetwareorg/catalog) | Normative kernel | `git/1`, `bit/1`, `port/1`, `netmap/1` specs, Lean 4 proofs (`Catalog.*`), golden vectors | Canonical wire/refusal semantics, zero ownership terms (`lint_ownership.py`) |
| [`web`](https://github.com/wetwareorg/web) | Bounded shallow-net & `ACGT` compute substrate | `web1` (`<= 65,536` B binary16 → Q30 integer `exact_forward`), `deep1`, `kline1`, `surface1`, `trace1`, `loop1`, `dna1`/`pool1`/`tmap1`, `port1` (`S1–S7`) | Bit-exact local re-execution; weights never travel on `msg/1`; trust cones via `kline1` recall |
| [`helix`](https://github.com/wetwareorg/helix) | Open-web transport & live reactor endpoint | `msg/1` wire envelope, Central Dogma (`DNA → RNA → Protein`), `git/1` DAH, `bit/1` postage, `port/1` replay, key-free `netmap/1` routing | `reverse_flow` refusal; blind-relay oblivious forwarding; local `LocalPinRegistry` |
| [`janeway`](https://github.com/wetwareorg/janeway) | Interactive falsification boundary | Sandboxed `src` / `sham` / `mutant` claim verification, hash-chained traces, Rust + Lean 4 auditors | Offline deterministic audit & replay; falsification over source + mutants, never model consensus |
| [`popper`](https://github.com/wetwareorg/popper) | Autonomous auto-research loop | Bounded additive-grant HOTL charter, 1-bit corroborated/refuted verdicts over 3-replicate measurements (`prove-rule.md`, `check-netlist.md`) | Local Steward (`charter`/`amend`/`stop`) never crosses `msg/1`; falsification gates promotion |
| [`procedure`](https://github.com/wetwareorg/procedure) | Local cell-side Thinking Reactor loop | `.pro` biomedical graph over `(ℤ/2ℤ)^n` (`V4` canonical) + contravariant hardware sheaf compiling to `.gcode` | Axiom 9 / `DISCLAIMER`: `ACT` returns a `.pro` specification only, never actuates hardware |
| [`research`](https://github.com/wetwareorg/research) | Protocol doctrine & falsification scratchpads | First-principles Z3 reductions, spectral/HDX scaling (`R1–R20`), Tailscale/ww distillations, executable `check.py` suites | Every claim separated into verified vs. claimed-not-measured; pinned catalog digests |

---

## 2. Dual-Lattice Algebra Over One `ACGT` Primitive (Integrating `web`)

The architecture resolves the core tension between **open, coordination-free knowledge accumulation** and **non-escalating reactor safety** by placing state and authority on **dual lattices** over one bounded substrate:

### 2.1 Monotone Knowledge & State: Join-Semilattice `(S, ⊔, ⊥)`

- **`git/1` Merkle-CRDT (`catalog`, `helix`, `web/surface.py`):** Vertices carry explicit `(id, rank, payload_digest)` and hyperedges enforce rank-monotone acyclicity (`D1–D6`). Concurrent deltas converge via associative, commutative, idempotent union (`⊔`) without global consensus. Under `P == NP`, hash collisions are **not** ignored: D6 refuses both vertex-ID and edge-ID collisions (`collision`) instead of silently overwriting.
- **`web` shallow-net & surface calculus (`web/dna.md`, `S1–S7`):** Instead of shipping opaque floating-point weights or dense hidden-state activations across the wire (which fail cross-model alignment and bit-exact replay, cf. [`a2a-comms-protocols/`](../a2a-comms-protocols/a2a-comms-protocols.md)), `web` restricts transferable models to bounded `web1` blobs (`<= 65,536` B, binary16 weights) decoded deterministically into Q30 integer arithmetic (`exact_forward`). Multi-stage pipelines (`deep1`), two-target recall trust cones (`kline1`), verified transformation surfaces (`surface1` + `Git1Critic`), Type 1/Type 2 operational boundaries (`trace1`), bounded feedback (`loop1`), and `dna1`/`pool1`/`tmap1` all project onto **flat 129-byte `port1` edges** (`src || dst || out || iface || combine`). Receivers pin `web1` blobs locally, re-execute `exact_forward`, and merge edges by set union under receiver-declared `combine` (`id` or cone-scoped `max`).
- **Central Dogma & cell-side loop (`helix`, `procedure`):** `helix` enforces one-way `DNA → RNA → Protein` flow (`reverse_flow` refusal). At the cell boundary, `procedure` evolves immutable `.pro` versions via right action of the abelian exponent-2 group `Γ_n ≅ (ℤ/2ℤ)^n` (canonical `V4` on two channels, plunger-conserving `.gcode`) in stable environments, and preempts proposals with an idempotent contravariant sheaf restriction `ρ^U_V` when hardware opens shrink—never inventing an extension (`no-extension`) when opens expand or diverge.

### 2.2 Authority & Policy: Bounded Distributive Lattice `(L, ∪, ∩, ∅, ⊤)`

- **Additive allow-only grants (`∪`, zero `deny`) + P16 meet attenuation (`∩`):** Proved in `catalog/lean/Catalog/Membrane.lean` (zero `sorry`/`axiom`) and verified exhaustively across all $16^3 = 4{,}096$ triples in [`check.py`](check.py). Default authority is `∅`; delegation can only narrow (`a ∩ b ⊆ a`); both absorption laws (`a ∪ (a ∩ b) = a`, `a ∩ (a ∪ b) = a`) and both distributive laws hold. No `deny` rule exists anywhere in the wire grammar (`forbidden_field`), eliminating rule-order ambiguity.
- **Multi-path ingress & TKA-class pin split (`netmap/1`):** Untrusted blind relays and mirrors are restricted by presheaf projection (`project_netmap`, filtering both `mirrors` and `relays`). Admission requires both `via_groups` coverage (failing closed on empty groups) and `admits_independent_origins` (`minIndependentPaths >= 2`, defeating same-origin alias spoofing). Mirror-advertised `candidate_pins` live strictly outside receiver `PORT_PINS` (`LocalPinRegistry`): untrusted discovery never auto-enrolls executable `web1` pins.

---

## 3. The `P == NP` Survival Matrix

Evaluating the entire stack under `P == NP` draws a sharp line between classical conveniences and load-bearing invariants:

| Mechanism | Status under `P == NP` | Architectural Role in Wetware |
|---|---|---|
| Asymmetric signatures (`Ed25519`, `ML-DSA`, `SLH-DSA`, `pq_proof`, `sig`), KEMs, OIDC/SSO, ERC-721/x402 | **Collapses — banned** | Rejected at schema/parser boundaries (`forbidden_field`, `lint_ownership.py`); never part of `msg/1` or `netmap/1`. |
| Collision resistance of BLAKE3 / SHA-256 as a proof of uniqueness | **Collapses as proof** | Hashes act as canonical names/cache keys only; `git/1` (D6) and `port/1` explicitly check structural equality on equal IDs and refuse `collision`. |
| `bit/1` Hashcash postage | **Collapses as PoW throttle** | Strictly an outer classical anti-spam filter outside `git/1`; checks `expected_scope`/`expected_payload` before burning the challenge, and is **swappable** without touching `git/1` state. |
| **Channel physics:** Wegman–Carter polynomial IT-MAC over `GF(2^61 - 1)` + single-use issuer nonces + physical/process isolation | **Survives unconditionally** | Forgery probability $\le \lceil (|m|+8)/7 \rceil / (2^{61}-1)$ per one-time pairwise key $(r, s)$ regardless of adversary compute; verified in [`check.py`](check.py) to produce the exact same `git/1` root as `bit/1`. |
| Explicit `(id, rank)` DAG acyclicity + join-semilattice (`⊔`) + bounded distributive lattice `(∪, ∩, ∅, ⊤)` | **Survives unconditionally** | Pure order/lattice algebra; Lean 4 proofs depend on zero hardness assumptions. |
| Receiver-side Q30 `web1` re-execution (`port/1`), `janeway` mutant/sham falsification, `popper` 3-replicate verdicts, `procedure` `.gcode` sheaf verification, 2-prover IT-ZK (`graph-scaling-laws/ice`) | **Survives unconditionally** | Verification is local deterministic recomputation, physical measurement, or multi-prover information-theoretic soundness. |

---

## 4. HOTL Boundary & Principle Reconciliation

Reconciling the scattered rule indices across `research`, `web`, `popper`, and `catalog`:

- **`P0–P16` (Scaling & Authority Principles):** All 17 principles stand (`first-principles/` Z3-reduces them to 28 non-redundant rules; P16 added by `ww-network-primitives/`). **`P17` is retired**—receiver-side verification of messages is simply **P5** ("agreement is not correctness; verify locally") applied to transport, not an independent axiom.
- **`R1–R21` (Swarm / Graph-Scaling & Research Contract Rules):** `R1–R20` govern spectral gap, HDX squad mixing, and quorum geometry (`graph-scaling-laws/graph-scaling-laws.md`, `popper/systems/swarm-research.md`); `R21` enforces the local Steward vs. HOTL wire separation in `popper/docs/follow-research-contract.md`.
- **`S1–S7` (`web` Substrate Invariants):** Govern the bounded `web1` / `port1` / `surface1` / `trace1` / `kline1` / `dna1` invariants in `wetwareorg/web`.
- **HOTL + Axiom 9 Boundary:** Autonomous Thinking Reactors run without human intervention in the runtime loop. Local Steward operations (`charter`, `amend`, `stop`) and local environment predicates (`ops`, `policy`, `PORT_PINS`) never cross `msg/1`. At the cell boundary (`procedure` Axiom 9 / `DISCLAIMER`), `ACT` emits a `.pro` / `.gcode` specification only and never commands hardware or authorizes clinical use.

---

## 5. Whole-Stack Audit & Upgrade Ledger

Every core repository was audited under the `P == NP` and HOTL bar, upgraded on a feature branch, verified locally, and opened as a pull request:

| Repo | PR | Key Defects Closed & Upgrades Landed | Local Verification |
|---|---|---|---|
| `catalog` | [#53](https://github.com/wetwareorg/catalog/pull/53) | D6 edge-ID collision refusal in `git1.py` & `MerkleCrdt.lean`; `bit1.py` & `Hashcash.lean` scope/payload check before challenge burn; `port1.py` & `Edge.lean` `portId` collision, fail-closed `COMBINE_MAX` cone, lazy Q30 cache (0.70s → 0.023s); `netmap1.py` & `Membrane.lean` recursive banned-field scan (`depth <= 16`), HTTPS-only no-userinfo URLs, relay projection, distinct-origin paths, full bounded distributive lattice proofs, `LocalPinRegistry` TKA split; broke 5-node spec DAG cycle; registered `netmap-1` across 26 specs & `ooc/traces.og`. | `unittest` 7/7 (0.023s); `lint_ownership.py` 26 specs; `lake build && crdt-audit && msg-audit` 17 jobs (zero `sorry`/`axiom`); 7 `ooc/*.og` checksums valid. |
| `web` | [#25](https://github.com/wetwareorg/web/pull/25) | Synced `git1.py`, `bit1.py`, and golden vectors to `catalog@726c0372`; fixed `Git1Critic.verify()` challenge burn on refused proposals; added `Dah` vertex/edge collision checks, strict lowercase 64-hex parsing, `int64` tensor shape overflow fix, bounded PNG/zlib decoding, fail-closed `port.py` cone/collision/single-unpack replay, and doc/Mermaid fixes. | `unittest` 169 tests OK (3 optional TF skipped, 0 warnings); `ref/port.py verify` & `ref/surface.py verify` passed. |
| `helix` | [#48](https://github.com/wetwareorg/helix/pull/48), [#49](https://github.com/wetwareorg/helix/pull/49) | Hardened `git/1`, `bit/1`, `port/1` fail-closed replay & verifier/mirror resilience (#48); synced `critic/vectors/*.json` & `CATALOG.md` to `catalog@726c0372`, replaced shallow `hasBannedField` with fail-closed recursive `scanBannedFields` (`depth > 16` → `bad_netmap`), unique `via_groups` members, bounded unique `candidate_pins` in `endpoint/src/lib/netmap.ts`, and wired new D4/D6/`bit-1` refusal vectors into `git-bit.test.ts` (#49). | `npm test` 9/9 files (74 passed, 1 skipped); `cargo test --manifest-path critic/Cargo.toml` all passed. |
| `janeway` | [#16](https://github.com/wetwareorg/janeway/pull/16) | Hardened `src/grounding.rs` `_cmp` against Python `bool`/`int` cross-sort coercion (`True == 1`) & coerced `_cmp` to `bool` (fixing `F::Iff`), retaining `legacy_evaluator`/`legacy_check` strictly for pre-hardening frozen bundles; closed formula-check spoofing & `run.files` count gaps in `lean/Janeway/Audit.lean` and duplicate-mutant parity in `src/protocol2.rs`; switched Docker `-v` to `--mount type=bind,...,readonly`; aligned `harnesses/critic.md` C flags with `charters/profile.json`. | `cargo fmt --check`, `cargo test` (26/26), Rust & Lean 4 `janeway-audit` across all committed runs (zero `sorry`/`axiom`), `replay --sandbox local` on all 4 runs. |
| `popper` | [#11](https://github.com/wetwareorg/popper/pull/11) | Fixed false claim "refuted verdict has margin ≤ 0" in `skills/check-netlist.md` (falsified by `traces/nov27-swarm.jsonl:23`, `margin=+300` refuted for mean gain `833 < 1000`); closed Lean 4 soundness hole in `skills/prove-rule.md` where `h = []` corroborated (`b.length = 3 ∧ h.length = 3`); clarified HOTL vs. local Steward boundary, added `forbidden_field`/`bad_envelope` & `R21`, updated `ooc/popper.og` SHA-256 checksum, added CI. | `popper.og` SHA-256 valid; all 3 embedded Node.js cells passed; Lean 4.35.0 compiled 10 theorems (zero `sorry`/`axiom`). |
| `procedure` | [#6](https://github.com/wetwareorg/procedure/pull/6) | Wired unused `PayloadClass` (`empty \| water \| other`) into Lean `admit`, `stepCycle`, and `kernelLaws`; proved universal `gcodeValid_compileSec`, `admit_bad_payload_refuses`, `admit_writeRestrict_gcodeValid`, `admit_writeToggle_gcodeValid`; generalized `(ℤ/2ℤ)^n` group & contravariant sheaf laws from `n = 3` to arbitrary `n : Nat` (`Fin n → Bool`); added §7 RNP (`P == NP`, HOTL) binding & Lean 4.35.0 CI. | Extracted Lean 4.35.0 proof compiled cleanly; all 11 theorems depend only on standard Lean axioms, zero `sorryAx`. |
| `research` | [#41](https://github.com/wetwareorg/research/pull/41) | Added `core-thesis/` scratchpad & executable falsification suite (`check.py` pinned to `catalog@726c0372`, including executable Wegman–Carter `GF(2^61 - 1)` channel-physics swap over `git/1`); fixed `S_vn` self-loop normalization in `graph-scaling-laws/scaling.py`, completed bounded distributive lattice axioms in `tailscale-primitives/check.py`, guarded `--sources` CLI parsing in `ramon-casares/check.py`, corrected `README.md` `ww-network-primitives` description, ignored `.catalog/` caches, added `core-thesis.yml` CI. | `core-thesis`, `tailscale-primitives`, `communication-efficacy`, `ramon-casares`, `scaling-theory`, and `scaling.py` `S_vn` checks passed. |

---

## 6. Claimed, Not Measured & Open Questions

- **Channel-physics key distribution in the field:** [`check.py`](check.py) proves algebraically that swapping `bit/1` Hashcash for a Wegman–Carter polynomial IT-MAC + single-use nonce preserves the exact `git/1` root while rejecting 100% of tested 1-bit forgeries unconditionally under `P == NP`. It does **not** measure real-world pairwise pad pre-distribution, QKD link budgets, or reactor-to-reactor physical-layer throughput.
- **Swarm latency under multi-path `netmap/1` + `port/1` replay:** Algebraic convergence and local Q30 execution speed are verified in-process; end-to-end wide-area latency across blind relays and live `getwetware.xyz` endpoints is not measured here.
- **Open question (revoke-first vs. coordination-free `⊔`):** As noted in [`ww-network-primitives/`](../ww-network-primitives/ww-network-primitives.md), revoking a capability epoch while preserving coordination-free `git/1` joins requires either immutable non-revocable delta scopes or carrying an explicit epoch tag per delta.
- **Open question (`janeway` Protocol 3 & `web` cross-repo integration):** Merging `janeway` Protocol 3 (open upstream PR #15) with the hardened Protocol 2 evaluator/auditor, and extending `procedure` TLA+ (`TLC2`) CI alongside Lean 4 CI, remain follow-up work.

---

## 7. Reproduce

```sh
python -m pip install -r core-thesis/requirements.txt
python -m unittest discover -s core-thesis -v
python core-thesis/check.py --deterministic
```

Pinned to `wetwareorg/catalog@726c03726c018e1832934cfbd8975295584027ca` (override with `CATALOG_DIR=/path/to/catalog` for offline runs).
