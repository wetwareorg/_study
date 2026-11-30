# Scaling theory for agents: distilled principles (WET-157)

**Question.** What do the two scaling studies under this ticket, [graph-scaling-laws](../graph-scaling-laws/graph-scaling-laws.md) (WET-153) and [a2a-comms-protocols](../a2a-comms-protocols/a2a-comms-protocols.md) (WET-156), reduce to? Which rules should any swarm or fleet of agents follow as it grows? And which ideas from [github.com/1337isnot1337](https://github.com/1337isnot1337) (the WET-157 comment `[curate]1337isnot1337-space`) survive a critical read? Related: MCHU-91 (engineering principles).

**Answer.** Thirteen principles in five layers. P0–P10 are measured or proved in the sibling notes; P11–P12 are imported mechanisms, not yet measured here. Layers: design (P0), topology (P1–P3), agents (P4), checking (P5, P6, P8), comms (P7, P9, P10), coordination (P11, P12).

| # | Principle | Layer |
|---|---|---|
| P0 | Flatten: fixed constructions plus checkers, no search over configurations | design |
| P1 | Optimise the spectrum, not the entropy: **+** gap, **−** max degree, **−** noise; rank by theory, measure levels | topology |
| P2 | Route on a sparse random (near-Ramanujan) graph, d ≈ 6–10 | topology |
| P3 | Size sets the regime: n ≲ 20 complete; n ≳ 10² sparse expander plus squads | topology |
| P4 | Load is per model and task: measure its k-error curve, and again after any topology change | agents |
| P5 | Agreement is not correctness: answers carry provenance and an exact anchor | checking |
| P6 | Spend on checking, not search: check locally first, escalate only on failure, at a rising threshold | checking |
| P7 | Send only what can change the answer | comms |
| P8 | Audit locally to certify globally: squads on a high-dimensional expander | checking |
| P9 | Text is the record; vectors are optional and go through a shared pool | comms |
| P10 | Never forward derived state; re-derive it from its source | comms |
| P11 | Bind every action to the revision of the evidence it used | coordination |
| P12 | Coordinate before working: check overlap, claim, set a stop test, keep review separate | coordination |

google/gemini-4-neon refereed a draft against the sibling notes ($0.28); its corrections are folded in (squad count, ladder attribution, M5, P10 scope, per-objective LLM ranks, PCP attribution, P7 caveats, five missing rules). The key figures quoted below are found verbatim in the sibling notes by [`check.py`](check.py) (standard library, < 1 s), which also recomputes §3's derived numbers. Sources are pinned at research `e94885b`.

## 1. Principles

Each principle gives the rule, the evidence, and where it fails.

### P0. Flatten: constructions and checkers, not search

- **Rule.** Do not search for a topology or protocol with a heuristic loop. Use fixed algebraic constructions (P2, P8) and exact checkers (P5, P6), then upgrade the architecture.
- **Evidence.** GSL §7.0–7.1 ("Flatten"): the §6 proposer loop is a heuristic search, and the rules R1–R6 it found are constructions. Wang et al. (GSL §5): random sparse routing matches or beats learned topology control.
- **Fails.** The argument that "any search with a fast checker has a direct solver" uses Assumption A (P = NP), a design stance (see P6 and §2). Without A it is advice, not a theorem.

### P1. Optimise the spectrum, not the entropy

- **Rule.** Three objectives separate every topology tested: **+** reach (spectral gap of the lazy walk), **−** load (max degree), **−** noise (tr(L⁺)/n). Use entropy as a check, never as an objective or a pruning condition: prune while gap ≥ g (R10). Use theory to *order* candidate topologies, by the noise prediction (strong) with the spectral prediction as tie-breaker (weak), and measure the level per model (R3).
- **Evidence.** Von Neumann entropy is log2 n − O(1) on every regular graph, ring included; the ring scores 9.56 of 10 bits at n = 1024 and needs 10⁵ rounds to mix (GSL §1). The entropy that does scale is the non-backtracking topological entropy h_top = log2(d − 1); information reaches all agents in about log2 n / h_top rounds (GSL §1–§3). Pruning under an entropy floor left a gemma-3-4b swarm unable to reach 10% agreement (spread 1,102 vs 0.3), and on K64 it stopped too early (423 edges vs 140 under a gap floor) (GSL §8.2). For LLMs, the full Xiao–Boyd–Kim prediction with measured per-call error ranks noise well (T3c ρ = 0.97), but its level is 2.6× too low (T3b).
- **Fails.** On LLMs each objective alone ranks poorly: tr(L⁺)/n alone ρ = 0.46 (T3d), the raw gap alone ρ = −0.21, the spectral prediction ρ = 0.59 (T2b). T2c: S_vn − log2 n ranked LLM averaging rounds *better* than the spectral prediction (ρ = −0.68 vs 0.59). On those families both are functions of the same spectrum, so entropy adds no independent signal; it is still a poor objective because it barely moves when edges go (GSL §6, §8.2).

### P2. Sparse, random, near-Ramanujan; d ≈ 6–10

- **Rule.** For pairwise routing use a random d-regular graph with d = 6–10 (an LPS graph when n fits a prime pair).
- **Evidence.** Ramanujan graphs meet the mixing bound at constant degree; about 69% of random regular graphs are exactly Ramanujan (Huang–McKenzie–Yau). Messages to mix ∝ f(d) = d²/((d−2) ln(d−1)), minimised at d = 7; d = 8 is 0.2% above and d = 6 2.2% above (`check.py`; GSL §3 says "within 2%", which d = 6 just misses). Measured token optimum: d = 10 for both gemma models, 6–8 for llama (GSL §6, T5).
- **Fails.** ministral-8b's optimum is d = 16–20 (T5). The default is a starting point that P4 corrects per model.

### P3. Size sets the regime

- **Rule.** n ≲ 20: topology is irrelevant (log_{d−1} n < 2); use a small complete graph. From about 10² agents: sparse expander (P2). n ≳ 10²: add the squad layer (P8).
- **Evidence.** GSL R5, R6, open question 3.
- **Fails.** The thresholds are scaling arguments, not measured break points. No run compared a 20-agent complete graph with a 20-agent expander at equal tokens.

### P4. Load is per model

- **Rule.** Measure each model's error against inputs per call (k) for each task, set the degree below its knee, and re-measure after pruning or any change that moves k (R11).
- **Evidence.** Rank correlation of error with k: ministral 0.89, gemma-4b 0.51, llama 0.25, gemma-12b 0.16; gemma-12b's error *falls* up to k ≈ 15 (GSL §6, T4, R2). Routing by k (M5) is only as good as its curve: with gemini-4-neon on top it sent every rand:16 call to gemini (1,800× $), and once pruning dropped k to ≈ 3 it sent every call to gemini (GSL §8.2).
- **Fails.** The gemma curves are not monotone in k, so "max degree is a negative objective" holds only per model.

### P5. Agreement is not correctness

- **Rule.** Every answer travels with its provenance and is checked exactly: by a tool, a checker or a re-sum. Never rely on gossip where the best answer wins.
- **Evidence.** LLM max-flooding reached every agent in 18 of 93 runs (T1b). LLM consensus drift from the π-weighted mean was a median 5.7× what independent noise predicts; only 79 of 315 runs were within 3× (T6a). The squad audit certifies consistency, not correctness: a fleet-wide biased error passes every agreement test (GSL §7.4).
- **Fails.** It needs a task with a cheap exact check. Without one, P8 certifies consistency only.

### P6. Spend on checking, not search

- **Rule.** Check each reply on its own simplex (its own inputs) before it spreads. Escalate to a dearer model only when the check fails, with a threshold that rises at each climb (γ > 1), and price the top rung into the budget.
- **Evidence.** The local check costs one sum, far less than a model call, where a cheap exact check exists (GSL §8.0). LLM max-flooding finished only with the ladder: rand:16 in 4 rounds and complete:16 in 1 (base never), at 36× $. The top rung (gemini-4-neon, which cannot run without reasoning) costs about 1,600× a gemma call, so ladders cost 30–1,800× a gemma run. Checking and escalation buy correctness, not tokens (GSL §8.2, R8, R9). The stance behind this, "under P = NP, finding costs about what checking costs, so the growing cost is checking", is Assumption A in GSL §7.0.
- **Fails.** A is a design stance that most complexity theorists expect to be false. Every measured number above holds without it.

### P7. Send only what can change the answer

- **Rule.** On monotone tasks (max, union, reachability), an agent sends only the inputs that can change the result, and skips calls whose inputs equal those of its last accepted call.
- **Evidence.** Max with free agents: same flooding round on 7 of 8 runs at 0.24–0.34× calls. LLM max: $ 0.31–0.53×, but no LLM max run finished in 20 rounds, base or not (GSL §8.2, R7).
- **Fails.** For averaging it saves little: star 0.57× $ (leaves agree with the hub), rand:64:6 0.90× (163 unchanged-input skips), complete and LPS none. All LLM ratios are single-seed; on star:64 max every variant ended at 1.6% of agents vs 48% for base (GSL §8.2).

### P8. Audit locally to certify globally

- **Rule.** Above about 10² agents, group agents into squads of three that form the triangles of a bounded-degree high-dimensional expander (HDX). Audit by sampling two squads that share an edge and comparing them.
- **Evidence.** The basis is unconditional: proofs are locally checkable (NP = PCP(O(log n), O(1)), GSL §7.0). On Kaufman–Oppenheim coset complexes, rejection of planted BFS-ball coalitions stays above 0.5 up to half the fleet and does not fall from 2,016 (ko:100, outside the theorem) to 258,048 agents (ko:1000: 0.964 → 0.514). On a torus it decays with n; with random squads it is 0 at every share, because their links are disjoint matchings and no overlap exists to audit (GSL §7.3).
- **Fails.** Small local expansion in dimension 2 does not imply global agreement: a nontrivial cover (H¹(X; F₂) ≠ 0, e.g. the torus seams) passes every squad check with ε = 0. Coboundary or cosystolic expansion is needed, and H¹ of the coset complexes is not computed. Membership degree is 64 (128 squads per agent) at q = 2. Only planted coalitions were tested; no LLM squads were run (GSL §7.0, §7.2–7.4).

### P9. Text is the record; vectors go through a pool

- **Rule.** Every message carries its full text. Hidden-state vectors are optional, bound to the text by hash at word-final byte spans (so tokenizers need not match), and read through published affine maps into a shared pool (one encoder and one decoder per agent). A receiver without a map falls back to the text (A2A §5).
- **Evidence.** A token carries at most 15.6–17.2 bits (log2 |V|); an fp16 hidden state carries an estimated 6,600–10,400 under a Gaussian-channel model, an estimate and not a bound (A2A §1). A frozen model's raw hidden state, fed back as input, is worse than its argmax token in all four models; the probability-weighted token embedding (soft thinking) is better than argmax in all four, most when the model is uncertain (A2A §2). A pool needs 2n maps instead of n(n − 1) (40 vs 380 for 20 agents) at a 7–8% loss of R² and 5% of next-token agreement at k = 256 (A2A §4).
- **Fails.** Measured on four models of 0.12–0.5 B parameters and one corpus. No task-level gain from vectors plus text over text alone has been shown (A2A §6).

### P10. Never forward derived state

- **Rule.** Re-derive a message from its source each hop. Do not relay a mapped vector or a summary of a summary.
- **Evidence.** After one lap of four mapped hops back into the sender's own space, R² falls from 1 to 0.43–0.57, and keeps falling (A2A §3). The pool slows the decay but does not stop it; not forwarding does.
- **Fails.** Measured for latent vectors only. Read the extension to text summaries as a hypothesis. It does not cover consensus: averaging neighbours' current values is the protocol P1–P3 study and converges for exact agents. T6 LLM drift comes from biased, state-dependent errors, not from relaying.

### P11. Bind every action to the revision of the evidence it used (imported)

- **Rule.** Shared evidence carries a revision counter. A plan records the revision it started from. At the action boundary, a plan from an older revision is stale: it is rejected and replanned. This is optimistic concurrency control for agent plans.
- **Source.** [incidentmesh](https://github.com/1337isnot1337/incidentmesh) `974a77b`: three investigators update shared state while an action controller plans. Its ablation holds everything fixed except scheduling: the concurrent plan returns stale and is blocked, the serialized plan returns fresh.
- **Fails.** Not measured here. It decides whether a plan is fresh, not whether it is right (P5 still applies).

### P12. Coordinate before working (imported)

- **Rule.** Before drawing a task, search live work for overlap. Claim it with an advisory claim that expires. Write the objective, a falsification test and a stop condition before a long search. Keep producer and reviewer in separate slots. A check that was skipped or deferred is never a pass. Run the expensive check only when a claim beats the current record.
- **Source.** [erdos-99](https://github.com/1337isnot1337/erdos-99) `e5ca7c8` (`autoresearch.md`, `docs/COORDINATION.md`: overlap search, 7-day advisory claims, batch producer/reviewer slots, "a deferred suite is never a pass"). [3-SAT](https://github.com/1337isnot1337/3-SAT) `b078ad8` (fixed starting assumption, full cost accounting before expanding an idea). [verifier](https://github.com/1337isnot1337/verifier) `1e009d7`, a fork of bigospeedrun/verifier (a Lean run starts only if the bound matches or beats the record).
- **Fails.** Not measured here. The record gate is the P6 escalation threshold applied to verification: a costly check only for claims that clear a bar.

## 2. Tensions

| Tension | Resolution |
|---|---|
| "No hubs" (P1, star fails) vs. a shared pool (P9) is a star with a virtual centre | The objection to hubs is per-agent load and a single point of failure. A pool is a hub that belongs to no agent: it makes no calls and its maps are published and pinned. Its remaining risk is the shared map, so version it like any pinned object. |
| P1 bounds max degree vs. P8 puts each agent in 128 squads (membership degree 64) | Membership is not fan-in. A squad call sees three agents and an audit touches two squads. P1 bounds per-call inputs, which is what P4 measures. |
| Theory predicts topologies vs. LLM levels miss | Spectral prediction ranks LLM averaging only weakly (T2b ρ = 0.59). Noise ranks strongly (T3c ρ = 0.97) but its absolute level is 2.6× off. Use theory to *order* topologies and measurements to set levels (GSL R3). |
| P6 checks more vs. tokens | The check costs one sum and the rungs above it cost 30–1,800×. γ trades top-rung calls for error. Price the ladder against the cost of a wrong answer, not against the base run. |
| Assumption A (P = NP) | It is used as a design stance (P0), never as a premise for a measured number. The local-testability fact behind P8 is unconditional (PCP theorem). |

## 3. Curation: github.com/1337isnot1337

The account belongs to Cinna Davis (44 public repositories). The test for each repository: does it carry a *mechanism* for agents, graphs or comms that the evidence above does not already have? Mathematical results are not adopted as fact: most are labelled unrefereed or conditional by the repositories themselves.

| Repository (HEAD) | Idea | Verdict | Why |
|---|---|---|---|
| incidentmesh `974a77b` | revisioned shared state; stale plans blocked at the action boundary | **adopt** → P11 | a concurrency rule the WET-153 swarm lacks: its rounds are synchronous, so staleness never arises there |
| erdos-99 `e5ca7c8` | overlap search, advisory expiring claims, producer/reviewer slots, falsify-and-stop before searching | **adopt** → P12 | coordination for agent researchers, matching how our fleets already use referee passes |
| 3-SAT `b078ad8` | accept a fixed starting theorem; account for all costs before expanding | **adopt the method** → P12 | the same move as GSL Assumption A: a fixed stance, then exact bookkeeping. The upstream theorem itself is taken on trust there and is not checked here |
| verifier `1e009d7` (fork of bigospeedrun/verifier) | record gate: run the costly Lean check only if the claim beats the record | **adopt** → P12, P6 | an escalation threshold for verification |
| conway-99 | srg(99, 14, 1, 2): does it exist? (open) | **lesson, not tool** | see below |
| solved-conjectures, riemann-hypothesis-*, alpoge-rh-replay, integer-factoring, matrix-mult-bounds | proofs and claimed results, several Lean-checked, several conditional on announced or upstream theorems | **reject as evidence** | out of scope for agent scaling. A Lean pass certifies the statement as formalised, not the informal claim (P5 again) |
| DOPPLERGEIST, Discord / Vencord / Canvas tools, Rust toys | applications | **skip** | no agent, graph or comms mechanism |

**Conway's 99-graph: a good router, a useless squad complex.** If srg(99, 14, 1, 2) exists, its eigenvalues are 14, 3 and −4. Against the Ramanujan bound 2√13 ≈ 7.21 it would be far better than Ramanujan for pairwise routing (P2). But λ = 1 means every edge lies in exactly one triangle: 693 edges, 231 triangles. So the link of each agent is a perfect matching (14 squad-mates in 7 squads that share no one). That is the "random squads" failure of P8: links disconnected, nothing to audit (`check.py`). The best graph for P2 can be the worst complex for P8, so the two layers must be chosen separately.

## 4. In MCHU-91 terms

MCHU-91 runs a **swarm** in development (RED team) and a **fleet** in production (BLUE team). GSL §4 maps the goal and objective rows; the comms, checking and coordination rows are this note's proposal.

| | Swarm (RED, development) | Fleet (BLUE, production) |
|---|---|---|
| goal | spread conjectures fast | cap per-agent cost and error |
| objective | **+** gap (P1, P2) | **−** max degree, **−** noise (P1, P4) |
| comms | text record plus optional pool vectors (P9) | text record only, re-derived each hop (P9, P10) |
| checking | local check; ladder only where a wrong answer is expensive (P6) | exact anchor, squad audit, revision gate (P5, P8, P11) |
| coordination | overlap search, claims (P12) | producer/reviewer split, record gate (P12) |

## 5. Open questions

1. **Equal-budget test.** No mechanic was measured as tokens to a fixed error at an equal budget over several seeds (GSL open question 4). Until it is, the cost ratios in P6–P7 are single measurements.
2. **Open-ended tasks.** P1–P8 were measured on numeric averaging and max. Do they carry over to MacNet-style tasks (GSL open question 1)?
3. **P11 and P12 in the swarm.** Asynchronous rounds would make staleness real. Add a revision counter to `swarm` and rerun T6 with and without the gate.
4. **Text relay.** Does P10's decay hold for chained text summaries? That needs the latent relay experiment with summaries in place of vectors.
5. **WET-94** (distil the mathematical and algorithmic principles of an object) stays a separate ticket.

## Reproduce

```sh
python3 scaling-theory/check.py   # 93 checks; exits 1 if a quoted figure is missing from the note or its source
```
