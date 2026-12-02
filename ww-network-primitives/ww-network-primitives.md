# ww network primitives, distilled: authority as a network object (WET-163)

**Question.** [wetware/ww](https://github.com/wetware/ww) is a peer-to-peer operating system for agent swarms. Its cells are WASM processes with no ambient authority: a cell can only do what the capability references it was handed let it do. Which of ww's networking primitives are general enough to carry into wetwareorg's agents? What are they as mathematics and algorithms? Which survive the MCHU-91 filter, the principles P0–P13 in [scaling-theory](../scaling-theory/scaling-theory.md) plus P14–P15 proposed in [society-of-mind](../society-of-mind/society-of-mind.md)? The ticket comment adds a critical review by `google/gemini-4-neon`, the WET-164 loop (describe → falsify → verify → redescribe, via [janeway](https://github.com/wetwareorg/janeway)), and an instruction to upgrade wetwareorg. Per the user, the upgrades are proposals only (§6).

**Answer.**
- **Eleven primitives (§1).** Each is stated as an algebraic object (§2). Five merge into existing principles. Two are outside P0–P16: true and useful, but engineering rules, not scaling rules. Four combine into one new principle. [`check.py`](check.py) checks every ww citation at a pinned commit. It also sanity-checks the algebra of a small model of each primitive. Those models are re-implementations, not ww code.
- **P16, authority is a reference, narrowed by meet (proposed, §4).** An agent's authority is exactly the set of references it can reach. Delegation is a meet: set intersection for methods, min for budgets. So delegation can only narrow, and the restriction applies recursively to every reference an allowed call returns. Names, peer IDs, discovery results and agreement never grant anything. P5 says agreement is not correctness. P16 is the authority version: a claim is not a grant.
- **The epoch guard is P11 applied to authority.** P11 binds an action to the revision of the evidence it used. ww binds every issued capability to the epoch it was issued in. ww also adds an ordering rule P11 lacks: revoke first, then publish the new root. `check.py` shows that the reverse order leaves one state in which an old capability meets the new root.
- **One janeway run (§5)** on ww's own code: 9 claims corroborated, 0 refuted and 3 ill-formed. It covers only the signing-domain crate, which is an *outside* primitive, not P16. Injectivity of the signing buffer, which rules out cross-context replay, survived the attacks. The P16 crates need Cap'n Proto and tokio in the sandbox and were not run (§7).
- **The referee (§8).** `google/gemini-4-neon` raised 11 findings. All 11 are addressed in this version.
- **Three proposed upgrades (§6):** helix signs edits without a domain or an epoch; catalog dah-2 already uses joins for knowledge and could use meets for authority; janeway's sandbox is a membrane in all but name.
- Nothing here measures a swarm. The laws are checked on models; the ww claims are checked against its source and docs at a pinned commit.

**Source.** wetware/ww at commit `ac1267cadf0150d725e745d62cee0db0f5b9de29` (2026-12, 1,609 commits), MIT. Every `path:line` below is fetched from that commit by `check.py`, which confirms the cited fragment is on that line. Docs are cited where they state the contract and code where it enforces it. No ww code is copied here, except the one file frozen in the janeway run (§5).

## 1. Primitives

Filter: **merge** into an existing principle, **new** (folded into P16, §4), or **outside** P0–P16.

| | ww form (citation) | General form | Filter |
|---|---|---|---|
| **membrane** | A cell starts with one parent-selected `Membrane`; `graft()` returns only the references that parent chose (`capnp/system.capnp:49`). Spawning is `Runtime.load → Executor.spawn → Process` (`capnp/system.capnp:69`, `capnp/system.capnp:109`) | An agent's authority is the set of references it holds, with no ambient fallback. Loading any code, spawning a fixed image and owning a process are three separate grants | **new → P16** |
| **attenuation as meet** | A method allowlist over `(interfaceId, ordinal)`. Re-attenuation intersects allowlists and collapses into one layer (`crates/membrane/src/lib.rs:644`, `doc/capabilities.md:69`, `crates/membrane/src/lib.rs:159`) | Policies form a meet-semilattice (∩). Delegation can only narrow. k hops of *static* allowlists cost one layer; stateful guards (epoch, revocation) do not collapse and stack per hop | **new → P16** |
| **recursive closure** | Capabilities returned by allowed calls, including pipelined promises, are wrapped in the same membrane (`crates/membrane/src/lib.rs:755`, `crates/membrane/src/lib.rs:969`) | The policy is closed over the reachable capability graph. Without rewrapping, a returned reference leaks (`check.py` finds a counterexample). Capabilities passed *in* as arguments keep their own policy through guarded handoff (`doc/capabilities.md:141`) | **new → P16** |
| **epoch guard** | A capability is valid iff `issued_seq == live seq` (`crates/authority/src/epoch.rs:64`). A transition first publishes `root: None`, then the new root (`doc/architecture.md:215`), so two kernel generations are never live (`doc/architecture.md:226`) | Authority is leased to a generation. Revoke before granting, never grant before revoking. Stale references cannot be refreshed, only re-delegated | **merge into P11** (extends it from evidence to authority and adds the ordering rule) |
| **challenge-response login** | `Terminal.login` signs `nonce ‖ epoch` (`crates/authority/src/terminal.rs:397`, `crates/authority/src/terminal.rs:448`) and rechecks the epoch before granting (`crates/authority/src/terminal.rs:508`). Status `@0` is `uninitialized`, never a grant (`capnp/auth.capnp:26`). Names and peer IDs do not authorize (`capnp/auth.capnp:86`) | Proof of key possession bound to a fresh nonce and the current generation. The wire default fails closed. Holding a Terminal reference grants nothing (`capnp/auth.capnp:37`) | **merge into P11** (generation-bound proof); its rule "names never authorize" is part of P16 |
| **domain separation** | A signature is over `varint(len) domain ‖ varint(len) type ‖ varint(len) payload` (`crates/guest/auth/src/lib.rs:76`) | A length-prefixed tuple encoding is injective, so a signature from one context never verifies in another | **outside**: cryptographic hygiene, not a scaling rule (§6 upgrade for helix) |
| **content address** | A CID is a copyable bearer locator: it gives integrity, not confidentiality or authority (`doc/capabilities.md:11`) | Hashes name; references authorize. Knowing a hash is not a grant | **merge into P10/P11** (a pin is a revision, not a permission) |
| **head register** | The Stem `Atom` is a single-writer register `(seq, cid)`: only the owner may write (`contracts/stem/src/Atom.sol:56`), an unchanged value is rejected (`contracts/stem/src/Atom.sol:57`), and each write increments `seq` (`contracts/stem/src/Atom.sol:60`). The IPNS source treats seq as an ordering floor; a same-seq different value is equivocation (`doc/architecture.md:247`) | A linearizable head: a strictly increasing sequence and one writer. Conflicting writes at one seq are detected, not merged | **merge into P11** (the revision that actions bind to) |
| **observe vs assert** | `Finder` and `Announcer` are separate grants (`capnp/routing.capnp:32`). Finder dedups (`crates/rpc/src/routing.rs:102`), caps results at 16 (`capnp/routing.capnp:29`, `doc/architecture.md:179`) and has a 30 s deadline (`crates/rpc/src/routing.rs:23`). "Any node can claim to provide a key" (`doc/routing.md:139`); trust comes from the Terminal, not from discovery | Reading the directory and writing to it are separate authorities. Discovery is bounded (k ≤ 16, deadline) and untrusted; trust is a second, authenticated step. Provider records live while their lease count is positive | **merge into P5** (a claim is not correctness) and P7 (bounded, deduplicated replies) |
| **budget as meet** | A fuel grant is the smallest of the quantum and the remaining balances (`doc/designs/fuel-scheduling.md:10`, `crates/cell/src/proc.rs:4437`). `withLimits` intersects ceilings (`capnp/system.capnp:128`, `doc/designs/fuel-scheduling.md:21`) | Budgets are authority too. min on (ℕ ∪ {∞}, ≤) is a meet, so a child never exceeds its parent's ceiling | **new → P16** (the numeric case of the meet) |
| **lifetime and liveness** | A process dies when its last owner is gone (`doc/architecture.md:137`). Protocols must avoid mutual-callback cycles (`doc/rpc-transport.md:319`) | Ownership is reference-counted. Progress needs an acyclic wait graph | **outside**: rules for one RPC system, not for a fleet |

**Not carried over.** WASM sandboxing, epoch replacement of PID0, the image filesystem (FHS) layers, release authentication and the Glia shell. They are how ww implements a host, not primitives of agent networking.

## 2. Mathematical forms

Let K be the set of method keys `(interfaceId, ordinal)`, and let a policy be a set A ⊆ K.

1. **Attenuation is a meet.** attenuate(A, B) = A ∩ B is associative, commutative and idempotent, and A ∩ B ⊆ A (never amplifies). Stacking k static layers equals one layer with ⋂ᵢ Aᵢ, so static delegation costs O(1) layers. ww keeps stateful guards (epoch, revocation) out of the collapse (`crates/membrane/src/lib.rs:172`). Their state is not a set, so a chain with a guard per hop costs O(k) checks per call.
2. **Closure.** Let G be the capability graph, with an edge v →ₘ w when method m on v returns w. The authority a holder of v₀ has under A is the set of nodes reachable from v₀ using only edges labelled in A. Recursive wrapping makes this the only reachable set. Wrapping only the root leaks the full out-degree of every returned node. Keys carry the interface id, so A must name every interface the holder may use. A returned reference of an unlisted interface fails closed. That keeps the policy safe but means A is written against the whole reachable schema, not one interface. Arguments flow the other way: a capability passed into a call keeps its own guards (`doc/capabilities.md:141`). This model covers returns only.
3. **Generations.** Let s be the live sequence number and c.s a capability's issue sequence. valid(c) ⇔ c.s = s. A transition writes (s+1, ⊥) then (s+1, r′). Exposure, the set of states where valid(c_old) holds while r′ is visible, is 0 under revoke-first and 1 under root-first. The zero needs two properties of the implementation, not of the model. Every call checks the guard synchronously, at dispatch (`crates/authority/src/epoch.rs:64`). And the root swap and the rooted publication happen with "No await" between them (`doc/architecture.md:225`). A call that passed the guard under s can still be running when r′ appears; ww's readiness gate and process teardown handle that case, and this model does not.
4. **Challenge binding.** σ = Sign_k(enc(d, t, n ‖ s)), where enc is a length-prefixed tuple and so injective. A replay must match (d, n, s). With 64-bit random nonces, N logins by one key in one epoch collide with p ≤ N²/2⁶⁵ (≈ 0.027 at N = 10⁹). Collisions across different keys enable no replay, since the signature also binds the key.
5. **Register.** The Atom history (seqᵢ, cidᵢ) has seqᵢ₊₁ = seqᵢ + 1 and cidᵢ₊₁ ≠ cidᵢ. A follower accepts seq > floor, ignores seq < floor and flags seq = floor with a different value as equivocation.
6. **Bounded discovery.** |result| = min(count, 16, #unique providers), with no duplicates, cancelled on sink close or after 30 s.
7. **Budgets.** grant = min(q, L, E) ≤ every balance. withLimits(C, r) = min(C, r), and two derivations commute.
8. **Leases.** A provider record is live ⇔ its lease count > 0.

## 3. Tensions

| Tension | Resolution |
|---|---|
| P16 narrows by meet; catalog dah-2 grows knowledge by join (⊔) | They are dual lattices on different objects. Knowledge (claims) accumulates by join; authority (what an agent may write) shrinks by meet. An edit must satisfy both: the edit joins only if the writer's reference allows it |
| P2 routes on random graphs; P16 says reachability is authority | Different layers again (cf. society-of-mind §2). Routing graphs carry messages; the capability graph carries permission. A message route grants nothing |
| CIDs are bearer locators (anyone who knows one can read it) vs P16 (references, not names, authorize) | ww accepts this on purpose: content is public, and only control is a capability. Agents must not treat "knows the hash" as "may act on it" |
| Epoch revocation is global; targeted revocation (`crates/authority/src/issuer.rs:93`) is not yet exposed to deployers | Until it is, a ww operator revokes one recipient by advancing the epoch for everyone. Any wetwareorg adoption should want targeted revocation from the start |

## 4. Proposed principle

**P16 (proposed). Authority is a reference, narrowed by meet.**
- **Rule.** (1) Give each agent only the references it needs, with no ambient fallback; a name, a peer ID, a discovery result or a vote never stands in for a reference. (2) Delegate by meet: an agent can pass on a subset of its methods and at most its own budget, never more. (3) Apply the restriction to every reference returned through a restricted one. Binding references to a generation and revoking first belong to P11 (§1).
- **Why new.** P0–P15 govern what agents say and check. None governs what they may do. P11, as extended here, binds permissions to a generation but does not say which permissions exist. P5 forbids reading agreement as correctness but says nothing of reading a claim as a grant.
- **Evidence.** ww enforces it in production code at the RPC hook (§1). `check.py` verifies the lattice laws, the closure counterexample and the revoke-first ordering on models. Nothing here measures its cost in a swarm. ww reports membrane overhead as sub-microsecond and constant per layer (`doc/designs/single-authority-capability-model.md:109`); this note does not re-measure that.
- **Fails.** If the capability graph has no compiled schema, ww cannot build an allowlist and fails closed (`doc/capabilities.md:73`). Generic references then cannot be attenuated. Global epoch revocation also cuts honest holders.
- **MCHU-91.** Swarm (RED): broad grants inside a sandbox, narrow at its boundary. Fleet (BLUE): per-recipient profiles, targeted revocation, revoke-first transitions.

## 5. janeway run (WET-164)

janeway ([wetwareorg/janeway#1](https://github.com/wetwareorg/janeway/pull/1), generator `~x-ai/grok-latest`, critic `google/gemini-4-neon`) was run on `crates/guest/auth/src/lib.rs` and its `Cargo.toml`, the zero-dependency crate that builds ww's signing buffers (`crates/guest/auth/src/lib.rs:76`). Checks ran under `--sandbox docker` with no network, in a Debian bookworm image with rustc 1.63 ([`janeway-run/Dockerfile`](janeway-run/Dockerfile)). The run is committed in [`janeway-run/`](janeway-run/) (frozen `src/`, every check, every model call, hash-chained `trace.txt`, head `6f77a973…3a73b1c`); `janeway audit janeway-run` re-derives all 75 events.

| Outcome | Claims |
|---|---|
| corroborated (9) | the buffer is injective in the payload and in the domain; it always ends with the exact payload; the payload type is `/` + domain + `/challenge`; an empty domain panics; any non-empty domain (whitespace, non-ASCII) is accepted and returned unchanged; equality is domain equality; a domain under 128 bytes puts its length in the first byte |
| refuted (0) | none |
| ill-formed (3) | three claims whose formulas did not parse in janeway's grammar (payload-type length = domain length + 11, the two fixed wire domains, an empty payload ends in varint 0). They are not evidence either way |

So the injectivity that §2.4 assumes (no cross-context replay) survived attacks run against ww's own code, not only `check.py`'s re-implementation. Corroborated means "survived these attacks", not proved. The other primitives live in crates that need Cap'n Proto and tokio, so they were not run through janeway (§7).

## 6. Upgrades for wetwareorg (proposals)

| Repo | Today | Proposal | Primitive |
|---|---|---|---|
| helix (`endpoint/src/lib/model.ts`, `verify.ts`) | RNA edits carry a random `nonce`, `parent` and `expires` and are signed with Ed25519 role seeds (editor, reader, oracle) | Sign `enc(domain, payloadType, payload)` with a domain per role (e.g. `helix-rna-editor`, `helix-attest-oracle`), so an oracle signature cannot verify as an edit. `parent` already binds an edit to a page revision (P11); add the genome root as the epoch so offers die when the root advances | domain separation, challenge binding |
| catalog `systems/dah-2.md` | `join-semilattice::DAH`: concurrent graph updates merge by ⊔ | Add the dual: each writer holds a scope A ⊆ (locus × predicate), and Δ joins only if every hyperedge of Δ lies in A. Delegating a sub-scope is ∩. For scopes that are never revoked, ⊔ stays coordination-free, because the check is local to Δ. Revocable scopes need Δ to carry its scope's epoch, and replicas must agree on the epoch order. That is the coordination cost revocation adds (§7) | attenuation as meet |
| janeway | Checks run with `--network none`, read-only SRC, no Linux capabilities, uid 65534 | Docker still carries ambient syscall and filesystem authority, so this is not an object-capability membrane. Proposal: when a check needs a tool (e.g. a solver or a model), mount one Unix socket per granted tool into the container, served by a host proxy that implements only that tool's methods. Keep the network off. The check then holds exactly the references its claim needs | membrane |
| Hermes / x402 agents | API keys and PATs in env (bearer tokens) | ww's grant-authoring rule: prefer a capability protocol over bearer tokens in args/env (`doc/ai-context.md:89`). Short term: one scoped key per agent role, rotated by generation | P16 |

## 7. Open questions
- Run janeway on `crates/membrane` and `crates/authority`. That needs a Dockerfile with vendored crates and `capnp`, since checks run with no network.
- What does P16 cost per message in an LLM swarm, where the "RPC" is a tool call? Membrane overhead in ww is sub-microsecond. The real cost may be the agent's planning around denied calls.
- Can a capability graph be checked against a written policy before deployment, the way janeway checks a program? ww's typed allowlists make this a reachability query over G.
- Is revoke-first compatible with dah-2's coordination-free joins? A writer whose scope was revoked mid-edit produces a Δ that some replicas accept and others reject unless Δ carries its epoch.

## Reproduce

```
python3 check.py            # citations at the pinned ww commit (network) and §2 models
python3 check.py --offline  # §2 models only
```

## 8. Review

`google/gemini-4-neon` (OpenRouter, `reasoning.effort: low`, ≈ $0.10) refereed the first draft in MODE Critical Review. It raised 11 findings, 7 of them major. All are addressed in this version:

| Finding | Change |
|---|---|
| §2 checks are tautological; the epoch check is a hard-coded list | `check.py` now says that part 2 sanity-checks model algebra, not ww code. The closure check has an attacker try every method on every reachable reference. The Answer no longer presents the models as evidence about ww |
| Counts in the Answer did not match the table | Each row now has one bucket: 4 new, 5 merge, 2 outside |
| Budget-as-meet misfiled as outside; one row held three ideas | Budget moves to P16 as the numeric meet; lifetime and liveness get their own *outside* row |
| O(1) depth contradicts stacking guards | Qualified: static allowlists collapse; stateful guards cost O(k) |
| Closure model ignores arguments and other interfaces | §2.2 states both limits; `check.py` adds the unlisted-interface case |
| Epoch model hides TOCTOU | §2.3 names the two implementation properties the zero needs, cited |
| Injectivity tested only with a fixed type; birthday bound conflates keys | `check.py` tests arbitrary triples, including lengths 126–256; the bound is per key |
| Doc citations without lines were not checked | Every ww doc citation now has a line; `check.py` fails on a bare one |
| P16 bundled P11's rule | Generation binding stays in P11; P16 has three clauses |
| janeway framed as P16 evidence | The Answer says it covers an *outside* crate only |
| dah-2 claim ignored revocation; janeway proposal was a relabel | dah-2 is scoped to non-revocable or epoch-stamped scopes; janeway gets a per-tool socket proposal |

