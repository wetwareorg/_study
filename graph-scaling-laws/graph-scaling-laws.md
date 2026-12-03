# Graph scaling laws: entropy, algebra and agent swarms (WET-153)

**Question.** How does the information entropy of a communication graph scale with its size n and degree d? What does modern algebra (Cayley graphs of PSL(2, q), Ramanujan graphs) say about the best topology? Which minimal set of positive and negative objectives should a scaling agent swarm or fleet optimise (MCHU-91)?

**Answer.**
- Von Neumann entropy is not the quantity to optimise: on every regular graph it is log2 n − O(1), ring included.
- The entropy that scales is the topological entropy of the non-backtracking walk, h_top = log2(d − 1) bits per round. Information reaches all n agents in about log2 n / h_top rounds.
- Ramanujan graphs (template: LPS) meet this bound at constant degree. So a swarm should run on a sparse Ramanujan or random regular graph with d ≈ 6–8.
- Minimal objective set: **+** spectral gap; **−** maximum degree; **−** noise amplification tr(L⁺)/n.
- Token mechanics (§8): send only the boundary that can change an answer (max: 0.24–0.34× calls), prune dense graphs under a spectral-gap floor (not an S_vn floor), and check each reply on its own simplex before escalating to a dearer model.
- As an RSI environment (§9), the graph is safe to self-rewrite under a fixed critic that recomputes the utility (0 harmful rewrites accepted; a trusting critic accepted 66% harmful). It is too saturated to rank generators: all land within 7% of each other, and replay-gated policy self-rewriting spent 1.1–4× its rewrite evals on proofs without beating the best fixed policy.
- ICE (§10): a two-prover zero-knowledge gate on the graph admits a Gödel machine only with proof of a lock's 3-colouring, assuming no hardness. Completeness was 1, isolated cheaters passed at or below 2⁻ˢ, and the gate learned 0 bits (no permutation: log₂ 3 bits per opening). Colluding provers passed 100%. Embedded Lean 4 proves hiding, binding, simulation and the soundness of self-construction, and it re-checked every transcript. The self-constructing engine cut its own cost by 33% without leaving the bound.

Numbers come from [`scaling.py`](scaling.py) (numpy only, ~20 s); its output is in [`scaling.txt`](scaling.txt). Every claim marked (✓) is asserted there.

## 1. Entropies of a graph

| Measure | Definition | Scaling on d-regular graphs |
|---|---|---|
| Structural information H_deg | Shannon entropy of d_i / 2m | exactly log2 n |
| von Neumann S_vn | Shannon entropy of the spectrum of ρ = L / tr L (Braunstein–Ghosh–Severini) | log2 n − O(1); 0 ≤ H_deg − S_vn ≤ log2 e on every graph (Liu–Fu–Wang–Zhou, IEEE TIT 2022) (✓); S_vn ≤ log2(n − 1) (Passerini–Severini) (✓) |
| Random-walk entropy rate h_rw | Σ (d_i/2m) log2 d_i | log2 d, independent of n |
| Topological entropy h_top | log2 ρ(B), B = non-backtracking (Hashimoto) matrix | log2(d − 1) (Ihara–Bass), independent of n |
| Structural entropy H^K (Li–Pan, IEEE TIT 2016) | bits to locate a random-walk node in an optimal K-level encoding tree | H¹ = H_deg; higher K detects communities |

The measured gap H_deg − S_vn is 0.04–0.17 bits on expanders, 0.39 bits on the tree and 0.44 bits on the ring. That is far below log2 n in every case: **graph entropy measures how spread out the degree mass is, not how well information mixes.** The ring scores 9.56 of 10 bits at n = 1024 and still needs 10⁵ rounds to mix.

## 2. Algebra: Ramanujan graphs

- **Alon–Boppana** (Nilli 1991): every infinite family of d-regular graphs has λ₂ ≥ 2√(d−1) − o(1).
- **Ramanujan** (LPS 1988): connected d-regular graph where every adjacency eigenvalue λ ≠ ±d satisfies |λ| ≤ 2√(d−1). These graphs have the best possible spectral gap.
- **LPS X^{p,q}**: for distinct primes p, q ≡ 1 mod 4, take the p+1 quaternions a₀²+a₁²+a₂²+a₃² = p (a₀ > 0 odd, the rest even). Map each into PGL(2, q) via i² ≡ −1 mod q. If (p/q) = 1, the result is a (p+1)-regular Cayley graph on PSL(2, q) with n = q(q²−1)/2. If (p/q) = −1, it is bipartite on PGL(2, q). Girth and diameter are Θ(log_p n). Margulis (1988) gave an independent construction.
- **Every degree**: Marcus–Spielman–Srivastava (Ann. Math. 2015) proved that infinite families of bipartite Ramanujan graphs exist for every d ≥ 3 (interlacing polynomials on 2-lifts).
- **Random is almost Ramanujan**: Friedman (Mem. AMS 2008) showed λ ≤ 2√(d−1) + ε with high probability. Huang–McKenzie–Yau (arXiv 2412.20263) showed about 69% of random d-regular graphs are exactly Ramanujan (Tracy–Widom edge universality).
- **Optimal mixing**: Lubetzky–Peres (GAFA 2016) proved that simple random walk on any non-bipartite Ramanujan graph has cutoff at (d/(d−2)) log_{d−1} n, and that Ramanujan graphs minimise Lᵖ-mixing among all d-regular graphs.

Measured (✓): four LPS graphs (n = 120…2448, d = 6…18) all satisfy λ ≤ 2√(d−1). Random 6-regular graphs (Friedman's permutation model) give λ between 4.37 and 4.50 against a bound of 4.47.

## 3. Scaling laws

For a d-regular Ramanujan graph on n agents, one message per edge per round:

| Quantity | Law | rand6, n 128 → 2048 (✓) |
|---|---|---|
| messages per round | n d / 2 | 384 → 6144 |
| diameter | ≈ log_{d−1} n | 5 → 7 |
| rounds to mix (cutoff) | (d/(d−2)) · log2 n / h_top | 4.5 → 7.1 |
| relaxation time, lazy walk | 2 / (1 − ν₂) = O(1) | 7.4 → 7.8 |
| noise amplification tr(L⁺)/n | ≈ 1/d | 0.205 → 0.208 |
| S_vn | log2 n − 0.14 | 6.84 → 10.86 |

Messages until mixing ≈ (n ln n / 2) · f(d), with f(d) = d² / ((d−2) ln(d−1)). **f has its minimum at d = 7** (5.47; d = 6 and d = 8 are within 2%) (✓). Going from degree 3 to degree 7 cuts the total messages by 2.4×.

Baselines at n = 1024:

| Topology | mean degree | max degree | t_rel | diam | tr(L⁺)/n | failure mode |
|---|---|---|---|---|---|---|
| LPS / rand6 | 6–18 | 6–18 | 3–8 | 4–7 | 0.06–0.21 | none |
| exponential i ~ i ± 2^k | 19 | 19 | 9.5 | 5 | 0.057 | λ = 15 ≫ 8.5: degree log2 n without a Ramanujan gap |
| ring | 2 | 2 | 1.1·10⁵ | 512 | 85 | gap Θ(1/n²) |
| binary tree | 2 | 3 | 4.0·10³ | 19 | 7.0 | Cheeger constant → 0 at the root |
| star | 2 | 1023 | 2 | 2 | 1.0 | hub carries n − 1 messages; single point of failure |
| complete | 1023 | 1023 | 2 | 1 | 0.001 | n²/2 messages per round |

## 4. Return: minimal positive and negative objectives

A gemini-4-neon referee pass (OpenRouter, this session) found the draft objective set redundant: gap per message, λ/d and log n / log(d/λ) are all functions of the same λ/d. It also found the set incomplete without noise variance. The star row adds one more objective that mean degree misses. The minimal set that separates every row above:

| | Objective | Measure | Rejects |
|---|---|---|---|
| **+** | reach | spectral gap 1 − ν₂ of the lazy walk (≡ Cheeger, mixing lemma, rounds) | ring, tree |
| **−** | load | max degree d_max (messages per agent per round; bounds hub failure) | star, complete |
| **−** | noise | tr(L⁺)/n (Xiao–Boyd–Kim 2007: steady-state deviation of noisy consensus) | ring, tree |

Diameter is optional (only for flooding protocols; on expanders it is implied by the gap). Entropy is a check, not an objective. Only constant-degree expanders satisfy all three, and Ramanujan graphs are optimal among them. In MCHU-91 terms, the **+** objective drives the swarm (RED, development: spread conjectures fast). The **−** objectives bound the fleet (BLUE, production: cap per-agent cost and error).

## 5. What this means for wetware topologies

- **popper `swarm-research`:** lanes talk only through the Planner (a star), and Subplanners make a tree once there are more than 24 lanes. Proposed follow-up: route `transfer` events along a fixed random 6–8-regular lane graph seeded from the charter root, with the Planner kept as assigner and Auditor. This removes the hub load and keeps rounds at O(log lanes).
- **bell corridor:** `controllers.py` pairs members from different groups by chance each turn. This matches the "Random-NoDup" routing that Wang–Li–Huang–Dong (arXiv 2609.27150) found beats learned topology control on cost-efficiency in sparse multi-agent debate. Friedman and Huang–McKenzie–Yau explain why: random sparse routing is near-Ramanujan.
- **LLM multi-agent evidence:** MacNet (Qian et al., ICLR 2025) reports logistic "collaborative scaling" with irregular topologies beating regular ones. AgentPrune (ICLR 2025) shows that dense meshes carry redundant messages. Both are consistent with the load and noise objectives above, but neither measured spectral quantities. That is the open experiment.

## 6. Measured evidence (swarm/, overnight run)

[`swarm/`](swarm/) puts token-minimal agents on graph nodes: each sees its own integer and its neighbours' and returns one number (≈ 60 prompt + ≤ 8 completion tokens). Four OpenRouter models were used (gemma-3-4b, gemma-3-12b, llama-3.1-8b, ministral-8b), plus exact and Gaussian-noise agents as controls. There were 504 runs: 88 exact, 108 in the seed LLM suite and 308 chosen by a gemini-4-neon proposer over 7 h, 41 iterations, ≈ $13.6. Every call is in a hash-chained trace that replays offline (`trace verify`). The full table is [`swarm/score.md`](swarm/score.md).

| Claim | Verdict | Evidence |
|---|---|---|
| Reach (max) = eccentricity | **holds** for exact agents and for LLM runs that finish | T1a 32/32 exact; T1c ρ = 0.96 over completed LLM runs |
| LLM flooding finishes | **fails** | T1b: 18/93 runs reach every agent; mean final share holding the max 0.58 |
| Spectral prediction ranks averaging rounds | **weak (fails ρ ≥ 0.7)** | T2b ρ = 0.59 over 315 LLM runs (unfinished runs censored at the largest round limit); the raw gap alone gives ρ = −0.21. Exact agents match the real-valued operator on the same x₀ in 27/31 runs |
| Entropy is not a predictor | **fails** | T2c: S_vn − log₂ n (normalised by tr L, so graphs with self-loops are correct) ranks rounds better than the spectral prediction (ρ = −0.68 vs 0.59). On these families both are functions of the same spectrum |
| Noise ∝ Xiao–Boyd–Kim | **holds** for Gaussian agents; **ranking only** for LLMs | T3a 25/25 within 1.5×; T3c ρ = 0.97, but T3b absolute level ×2.6 too low (103/154 within 3×). tr(L⁺)/n alone gives ρ = 0.46 (T3d) |
| Load: error grows with k | **model-dependent** | T4 ρ: ministral 0.89, gemma-4b 0.51, llama 0.25, gemma-12b 0.16 (its error *falls* from k = 2 to k ≈ 15) |
| Token optimum at d ≈ 7 | **holds for 3 of 4 models** | T5 best d: gemma-4b and gemma-12b 10 (n = 64, 256, 512), llama 6–8; ministral 16–20 |
| Drift = independent errors | **fails** | T6a 79/315 within 3× (median ×5.7); T6b ρ = −0.17 with Σπᵢ² |

What this changes in §4–5:

- **Noise is confirmed as a ranking objective** (T3c ρ = 0.97), not as an absolute law, for LLM agents. Reach is only a weak ranking (T2b ρ = 0.59). Use the noise operator, and the spectral prediction as a tie-breaker, to *order* topologies, then measure the level per model.
- **LLM errors are biased and state-dependent**, not zero-mean. The consensus drifts ≈ 6× more than independent noise predicts, and hub weight does not explain it. A fleet needs an exact anchor (a tool call, a checker or a re-sum) rather than more averaging rounds.
- **Max degree is a per-model objective.** For weak models, more inputs per call hurt; for gemma-12b they help up to k ≈ 15. Measure the k-error curve once per model, then choose d.
- **Degree 6–10 random regular graphs are the token-optimal default** across n = 64–512 for three of four models.
- **LLM max-propagation is unreliable.** 82% of runs never spread the max, even on expanders. Do not rely on gossip for "best answer wins". Carry the answer with its provenance and check it exactly.
- Slow graphs (ring, tree) are censored at the round limit, so they test reach and not steady-state noise.

## 7. Flatten, then upgrade: squads on a high-dimensional expander

WET-153 comment, revised: *"[assume] P==NP. FLATTEN metaheuristics (SCALING agents); THEN UPGRADE architecture"*, followed by a definition of a high-dimensional expander (HDX). §7.0 states both as definitions; google/gemini-4-neon refereed it and its six corrections are folded in (witness length bound, PCP constants, one-sided expansion, lazy walk, Cheeger by volume, agreement needs more than small γ in dimension 2). §7.1–7.4 are unchanged results.

### 7.0 Definitions (assumption)

**Assumption A (P = NP).** If a task has a polynomial-time checker V(x, y) and answers of length |y| ≤ p(|x|) for a fixed polynomial p, then a polynomial-time algorithm finds a y with V(x, y) = 1 whenever one exists. This is the search form of P = NP. It follows from the decision form by self-reduction on prefixes: fix y one bit at a time.

What the note uses A for:

- **Flatten.** The §6 proposer loop is a heuristic search over configurations. Under A, any search with a fast checker has a direct polynomial-time solver. So the design keeps only two fixed parts: constructions (R1–R6) and checkers. Metaheuristics drop out.
- **Upgrade.** If finding an answer costs about as much as checking it, the cost that grows with the fleet is checking. The topology should then be picked for *local testability*: a constant number of local checks bounds how far the fleet is from global consistency. Definition H gives the expansion; the testability also needs coboundary expansion (last rows of the table below), and §7.3 measures it directly.

What A does not do:

- **Status.** A is open (a Clay Millennium problem), and most complexity theorists expect it to be false. It is a design stance here, not a premise. Every number in §6–§7 is a measurement or an exact computation that holds without A.
- **Not constructive.** A says a polynomial algorithm exists. It doesn't name the algorithm or bound its exponent, so the agents still run fixed rules, not a solver.
- **Not correctness.** A makes no LLM agent correct. R4's exact anchor stays.
- **Testability is unconditional.** Proofs are locally checkable with no assumption at all: the PCP theorem gives NP = PCP(O(log n), O(1)). The HDX layer uses that unconditional fact, not A.

The previous reading of the comment (*"P=NP mod P"*, read as "construct, don't search") is the Flatten bullet above.

**Definition H (HDX squad system).** Let X be a pure 2-dimensional simplicial complex. Its vertices are agents, its triangles are squads, and its edges are pairs of agents that share a squad. The *link* X_v of agent v is the graph on v's squad-mates, with edge {u, w} whenever {v, u, w} is a squad. X is a **bounded-degree one-sided γ-local spectral expander** if:

1. **Bounded degree.** Each agent is in at most D squads, with D fixed as n → ∞.
2. **Local expansion.** Every link X_v, and the 1-skeleton (edges weighted by their number of squads), is connected and has second-largest random-walk eigenvalue λ₂ ≤ γ. One-sided means only λ₂ is bounded, not |λ_min|.

Consequences, with the conditions each needs:

| claim in the comment | precise form | condition | here |
|---|---|---|---|
| "local-to-global" | trickling down (Garland, Oppenheim): vertex links with λ₂ ≤ γ and a connected 1-skeleton give skeleton λ₂ ≤ γ/(1−γ) | γ < ½ | ko:1000 has γ = 1/√2, so the bound is vacuous; skeleton λ₂ = 0.540 is measured directly (§7.2) |
| "mixes in O(log N) hops" | 1-skeleton diameter and lazy-walk mixing time are O(log n / log(2/(1+λ₂))) | skeleton λ₂ < 1, fixed (the lazy walk avoids the bipartite case λ_min = −1) | holds for ko (0.540); fails for the torus (λ₂ → 1) |
| "zero bottlenecks" | Cheeger: every agent set S with vol(S) ≤ vol(X)/2 has edge boundary ≥ ((1 − λ₂)/2)·vol(S) | skeleton λ₂ < 1 | a bottleneck still exists, but no cut is cheaper than this |
| "each link is itself an expander, so squads are tight and no echo chambers" | every vertex link is connected with λ₂ ≤ γ | definition, item 2 | ko:1000 link λ₂ = 0.707; random squads fail (links disconnected) |
| "auditing O(1) squads certifies global coherence" | if two random squads sharing an edge agree with probability 1 − ε, one global assignment agrees with all but O(ε) of the squads | **not** implied by small γ in dimension 2: a nontrivial cover (H¹(X; F₂) ≠ 0) passes every check with ε = 0 and has no global assignment. Needs coboundary or cosystolic expansion; the Dinur–Kaufman agreement theorem needs a d-dimensional HDX with d large | the torus seams of §7.2 are such a cover. H¹ is nonzero on all three coset complexes (§7.4: 212, 22 and 860 dimensions), so seams exist there too; only §7.3's planted-coalition rejection is measured. Even when it holds, it certifies *consistency*, not correctness |
| "Ramanujan simplicial complex" | Lubotzky–Samuels–Vishne complexes are one HDX family | — | not built; LPS Ramanujan *graphs* have no triangles (§7.2), so Kaufman–Oppenheim coset complexes are used |
| "underpin optimal LTCs and quantum LDPC codes" | c³-LTCs (Dinur–Evra–Livne–Lubotzky–Mozes, arXiv 2111.04808) and good qLDPC/LTC codes (Panteleev–Kalachev, arXiv 2111.03654) | they use 2-dimensional *square* (left-right Cayley) complexes, not simplicial HDX | context only; not used by the swarm |

"Without central orchestration" holds in one limited sense: an audit samples two squads that share an edge and compares them, with no aggregator. Some sampler still draws the random pairs.

### 7.1 Flattened rules (what §6 leaves once the loop is removed)

| # | Rule | From |
|---|---|---|
| R1 | Pairwise routing: a random d-regular graph, d = 6–10 (LPS when n fits a prime pair) | T5, §2 |
| R2 | Measure the k-error curve once per model, then set d below that model's knee | T4 |
| R3 | Rank candidate topologies by noise (strong) and the spectral prediction (weak); never trust their absolute level for LLMs | T3c, T2b |
| R4 | Every answer travels with provenance and is checked exactly (tool, checker or re-sum); never gossip "best answer wins" | T1b, T6 |
| R5 | n ≲ 20: topology is irrelevant (log_{d−1} n < 2); use a small complete graph | §3 |
| R6 | n ≳ 10²: add the squad layer of §7.2 for auditing | §7.3 |

### 7.2 Upgrade: squads as triangles of a 2-dimensional HDX

A *squad* is three agents that answer the same sub-task together. A squad system is a pure 2-complex X (vertices = agents, triangles = squads). The HDX properties that matter, each measured by `swarm/target/release/complex`:

- **Bounded degree.** Each agent sits in a constant number of squads as n → ∞.
- **Local expansion.** The *link* of agent v (the graph on its squad-mates, with an edge for each squad) is connected and has a second walk eigenvalue λ₂ bounded away from 1.
- **Global expansion (trickling down).** By Garland and Oppenheim, connected links with λ₂ ≤ λ < ½ force the 1-skeleton to have λ₂ ≤ λ/(1−λ).
- **Overlap.** Each pair of squad-mates shares a constant number of squads, so two squads can be compared on a shared edge.

LPS graphs cannot be used for this. Their girth is about log n, so they have no triangles and their clique complex is empty (`clique:lps:13:5` → 0 squads). The construction used is the **Kaufman–Oppenheim coset complex** (arXiv:1710.05304). Take G = EL₃(F_q[t]/⟨f⟩) and K_i = ⟨e_{j,j+1}(a + bt) : j ≠ i⟩ (indices mod 3, so j = 2 is the corner entry e_{2,0}). Vertices are the cosets gK_i and squads are the triples {gK₀, gK₁, gK₂}. For f = tˢ with s > 2 the theorem gives bounded degree, connected links with λ₂ ≤ 1/√q, and one-sided local spectral expansion. The construction is explicit: `ko:1000` (q = 2, f = t³) has 258 048 agents and 11 010 048 squads and builds in about 25 s.

| complex | agents | squads | agent degree | squads/agent | squads/edge | links connected | link λ₂ | 1-skeleton λ₂ |
|---|---|---|---|---|---|---|---|---|
| torus:256 (triangulated grid) | 65 536 | 131 072 | 6 | 6 | 2 | yes | 0.500 | 0.9998 → 1 |
| rand3:65536:6:1 (6 random squad partitions) | 65 535 | 131 070 | 12 | 6 | 1–2 | **no** | 1 | 0.610 |
| clique:complete:24 | 24 | 2 024 | 23 | 253 | 22 | yes | 0 | −0.04 |
| ko:100 (s = 2, outside the theorem) | 2 016 | 43 008 | 32 | 64 | 4 | yes | 0.707 | 0.540 |
| ko:111 (f = t² + t + 1, so F₄; outside the theorem) | 2 835 | 60 480 | 32 | 64 | 4 | yes | 0.500 | 0.422 |
| **ko:1000 (s = 3)** | **258 048** | **11 010 048** | **64** | **128** | **4** | **yes** | **0.707 = 1/√2** | **0.540** |

Link λ₂ = 1/√2 matches the theorem's 1/√q bound exactly. With q = 2 that is above ½, so the Garland bound is vacuous and the skeleton gap is measured directly. Larger q (q = 4 gives link λ₂ ≤ ½) needs F_q arithmetic that `complex.rs` does not implement yet.

Each baseline fails one HDX property:

- **Torus:** expanding links, but the skeleton gap closes as n grows, and H¹(X; F₂) = F₂² gives two global "seams". A seam is an edge labelling that passes every squad parity check (rejection 0) yet is 682 edge-flips from any consistent labelling.
- **Random squads:** no two squads share an edge, so links are disjoint matchings and no overlap exists to audit.
- **Complete complex:** a perfect HDX, but its degree is n − 1.

### 7.3 Audit: can a coalition of squads hide?

Plant a coalition, a connected ball of squads (BFS over shared edges) that all report the same wrong but self-consistent view. The auditor samples one uniform pair of squads sharing an edge and rejects if their views disagree, i.e. exactly one squad is in the coalition. The table gives the exact rejection probability divided by the coalition's share of squads, minimised over 4 ball centres (`complex --audit`). The coalition's share upper-bounds its distance to a consistent assignment, so each entry is a lower bound on rejection/distance for that coalition.

| coalition share | 0.1% | 1% | 5% | 10% | 25% | 50% |
|---|---|---|---|---|---|---|
| torus:64 | 0.815 | 0.244 | 0.124 | 0.078 | 0.050 | 0.040 |
| torus:256 | 0.192 | 0.068 | 0.032 | 0.021 | 0.014 | 0.009 |
| rand3:65536:6:1 | 0 | 0 | 0 | 0 | 0 | 0 |
| ko:100 | 1.061 | 0.834 | 0.784 | 0.769 | 0.673 | 0.512 |
| ko:111 | 1.126 | 0.905 | 0.853 | 0.833 | 0.772 | 0.582 |
| ko:1000 | 0.964 | 0.909 | 0.865 | 0.828 | 0.713 | 0.514 |

On the torus, a coalition of radius r has boundary ~r against area ~r², so detection per corrupted squad falls like 1/r and gets worse with n. On the coset complexes it stays above 0.5 up to half the fleet and does not drop from 2 016 to 258 048 agents. A constant number of sampled squad pairs therefore detects any planted coalition of constant share. Random squads give the auditor nothing to compare.

### 7.4 What the upgrade does and does not buy

- **Does:** the audit's cost per check is fixed (two squads, three agents each, one shared edge), however large the fleet. Its detection rate per corrupted squad is a constant set by the algebra, not by a proposer.
- **Does not:** agreement certifies consistency, not correctness. A fleet-wide consistent error (the §6 T6 drift is biased, not random) passes every agreement test. R4's exact anchor is still required.
- **Cost:** membership degree is 64 (128 squads per agent) at q = 2. That is above the d = 6–10 of R1, but it is a membership count, not per-call fan-in: each squad call sees three agents, and an audit touches two squads.
- **H¹ (issue #9):** `h1` peels over growable `u64` bitsets, so the 128-free-variable cap is gone. dim H¹(X; F₂) = **212** for ko:100 (0.09 s) and **22** for ko:111 (0.28 s); torus:24 still gives 2. ko:1000 leaves 88 321 free variables, which would need about 31 GB of dense rows, so `h1` stops at its 4 GB budget and `h1_sketch` takes over. It stores only how each edge was derived and evaluates the 3 098 880 leftover squad constraints 64 free variables at a time. It compresses them with a sparse random sketch (F + 64 rows), runs a four-Russians elimination, and then checks every kernel vector against every squad. Every vector passes, so the dimension is exact: dim H¹(ko:1000; F₂) = **860** (287 s, 2.5 GB resident). Local spectral expansion therefore does not rule out seams. ko:1000 has 2⁸⁶⁰ − 1 nontrivial covers, and each passes every squad parity check (rejection 0). Greedy vertex flips bring one such seam within 213 340 of 8 257 536 edges (2.6%) of a consistent labelling (ko:100: 9 006 of 32 256; ko:111: 14 534 of 45 360). This is an upper bound on the distance, not the systole. So an O(1) seam audit certifies consistency only up to these covers, and the exact anchor (R4) is what rules them out. The H¹ measurements used no OpenRouter credit; the live anchor ablation is below.

**Sampled squad runs and anchors (issue #9).** A selected pair shares an edge. Its two three-agent squads independently propose a rounded local mean, publish the proposed endpoint values and merge their half-strength updates. One randomly selected pair per batch is audited before the merge. This measures disagreement between proposals; the two squads can disagree legitimately because they have different third inputs. Anchoring checks a seeded subset of squads against the exact rounded *local* mean, not the global answer. Anchored squads still make their original calls.

Re-running `complex ko:100 ko:111 ko:1000` (seed 1) confirmed dimensions **212, 22, 860** in 0.1, 0.2 and 257.5 seconds, respectively (257.77 s total, peak RSS 2,475,568 KiB).

Local comparison: `noisy:20`, seed 1, 60 batches of 16 pairs, 1,920 calls per arm, 0 billed tokens and $0. `torus:64` is a 64 × 64 triangulated torus, with 4,096 vertices.

| Complex | Anchored squads | Corrected replies | Signed mean drift | Independent-error prediction* | Final RMS / initial RMS | Disagreeing audits |
|---|---:|---:|---:|---:|---:|---:|
| ko:111 | 0 / 60480 | 0 | −0.480776 | 0.461639 | 0.652096 | 60 / 60 |
| ko:111 | 30240 / 60480 | 906 | 0.118519 | 0.338008 | 0.650546 | 58 / 60 |
| torus:64 | 0 / 8192 | 0 | 0.377197 | 0.316060 | 0.754045 | 60 / 60 |
| torus:64 | 4096 / 8192 | 953 | −0.000977 | 0.224000 | 0.753808 | 60 / 60 |

\* The prediction weights the observed proposal errors by 1.5/n before adding their variances; it excludes rounding of the merged vertex states. This single-seed experiment is not a consensus or audit soundness result.

**Live T6 anchor ablation.** OpenRouter `google/gemma-3-4b-it`, seeds 1–2, four pairs per batch, at most 14 batches, with half the squads preselected as anchors (30,240 on `ko:111`, 4,096 on `torus:64`). Each arm had the same cap of 2,400 committed tokens; batches in flight can bill beyond that cap. Both arms committed 29 pairs per seed/complex, leaving a difference of 1–3 committed tokens within each pair of runs.

| Complex | Seed | Committed tokens, none / half | Billed tokens, none / half | Signed drift, none / half | Independent-error prediction, none / half |
|---|---:|---:|---:|---:|---:|
| ko:111 | 1 | 2365 / 2362 | 2608 / 2604 | −0.850441 / −0.367901 | 0.488839 / 0.391044 |
| ko:111 | 2 | 2383 / 2385 | 2630 / 2632 | −0.728748 / −0.758377 | 0.471616 / 0.329753 |
| torus:64 | 1 | 2362 / 2361 | 2607 / 2605 | −0.235596 / −0.406982 | 0.457279 / 0.231769 |
| torus:64 | 2 | 2375 / 2378 | 2622 / 2625 | −0.551270 / −0.472656 | 0.473611 / 0.359200 |

Anchoring reduced absolute drift in two of four pairs, one on each topology. All final RMS ratios were 0.9885–0.9929: these are **early drift** measurements at the matching token cap, not drift at consensus. The live runs used 20,933 billed tokens and $0.000783665 in completion-reported costs. They were recorded before the runner enforced the worker limit on individual calls: up to eight calls could run concurrently with four pairs per batch. The corrected runner allows at most four concurrent calls with that setting; the paid runs were not repeated. A comparison after consensus, and at more seeds, remains open.

## 8. Token-efficient scaling mechanics

WET-153 comment: *"[recurse] token-efficient-scaling-mechanics"* with five items: { AGENT, minimal_boundary }, { SIMPLEX, local-first_verification }, { ESCALATION, increasing-breakthrough_threshold }, { PRUNING, condition: von-Neumann_entropy }, { COMPLEXITY, k-simplex_scaling_model-choice }. Each is a switch on the round loop (`swarm/src/mech.rs`, `Config::mech`). google/gemini-4-neon is the top rung of the ladder and refereed this section; its ten corrections are folded in (cost total, seed-2 LPS outcome, M2 on max, the complete:64 pruning cost, M5 escalation count, the M4 and M1 causal claims, M5 on max untested, the star:64 variant count, the fixed-error claim).

### 8.0 Definitions

Agent i's *simplex* in round r is its call σ_i = {i} ∪ N(i), with k = |σ_i| inputs.

| item | rule | parameter |
|---|---|---|
| **M1 minimal boundary** | send only the inputs that can change the answer. Max: own value plus the strictly larger neighbours, and no call if there are none. Avg: no call if the neighbourhood agrees. Any task: no call if the inputs equal those of the agent's last *accepted* call | — |
| **M2 local-first verification** | before a reply spreads, check it against its own simplex: avg \|v − mean(σ)\| ≤ τ, max v = max(σ). A failed reply is not sent; the agent keeps its value | τ |
| **M3 escalation** | a failed check climbs a model ladder (gemma-3-4b → gemma-3-12b → gemini-4-neon). The j-th climb of one call needs \|error\| > τ·γʲ, so a rung must miss by more each time | γ ≥ 1 |
| **M4 pruning** | before the run, remove edges between the highest-degree agents while the graph stays connected and a condition holds: (vN) S_vn(G′) ≥ S_vn(G) − δ, or (gap) lazy-walk gap(G′) ≥ g | δ, g |
| **M5 k-aware model choice** | each call starts at the cheapest rung whose calibrated mean \|error\| at its k is ≤ ε (`swarm curve`, round-1 calls) | ε |

M2 is a checker, not a solver: here the check costs one sum, far less than a model call. This is the §7.0 stance (cheap checking, so the budget goes to checking) in its plainest form. On tasks without a cheap exact check, M2 needs the §7 squad audit instead and certifies consistency only.

### 8.1 Calibration (round 1, iid inputs)

Mean |error| of the unclamped reply (what M2 checks) by k (`suites/mech-curve.json`). A few replies far outside the input range dominate some gemma cells (4b at k = 9, 12b at k = 2):

| model | k=2 | 5 | 9 | 16 | 32 | 64 | $/call |
|---|---|---|---|---|---|---|---|
| gemma-3-4b-it | 168 | 427 | 8,653 | 68 | 113 | 192 | 2.5·10⁻⁶ |
| gemma-3-12b-it | 2,666 | 91 | 56 | 48 | 22 | 36 | 3·10⁻⁶ |
| gemini-4-neon | 0.27 | 0.25 | 0.22 | 0.13 | — | — | 4–8·10⁻³ |

Gemini 4 Neon is close to exact, but its reasoning is mandatory (it cannot be switched off) and costs about 1,600× a gemma call. With ε = 60, M5 starts k ≥ 9 calls on gemma-12b and all smaller calls on gemini. The gemma curves are not monotone in k, so T4's rising-error law fails for gemma-12b here.

### 8.2 Results

Ratios are against a "base" run with the same graph, task, first agent and seed (`swarm score --mech`). Free agents (noisy:8 avg, noisy:1 max, 60 rounds, 2 seeds, `ledger/mech-free.jsonl`), and gemma-3-4b (20 rounds at n ≥ 64, 8 rounds with ladders at n = 16, 1 seed, `ledger/mech-llm.jsonl`, $3.33 with calibration).

| item | free agents | LLM (gemma-3-4b first) |
|---|---|---|
| M1 boundary, max | same flooding round on 7 of 8 runs, calls 0.24–0.34×, inputs 0.16–0.24×. LPS seed 2: base never finished in 60 rounds, boundary flooded in 16 (calls 0.06×) | $ 0.31–0.53×. No max run finished in 20 rounds, base or not |
| M1 boundary, avg | no saving except star (leaves agree with the hub): calls 0.38–0.40× | star $ 0.57×, rand:64:6 $ 0.90× (163 unchanged-input skips), complete/LPS 1.0× |
| M2 verify (γ = 1) | avg: calls 1.60–1.66×; drift near 0 on rand/LPS but not better than base on complete and star. max: no escalations; on LPS seed 2 the check blocked valid-but-wrong replies and the run flooded in 16 rounds (base never) | avg rand:16: final error −27 → −2 at 830× $. max: rand:16 floods in 4 rounds and complete:16 in 1 (base never), at 36× $ ($0.01–0.03) |
| M3 escalate (γ = 4) | fewer top-rung calls (0 vs 155), drift grows | avg rand:16: top-rung calls 59 → 38, $ 0.61× of M2, final error −13 |
| M4 vN, δ = 0.05 bits | K64: 2016 → 423 edges; rand:64:6: 192 → 149 | rand:64:6 avg never reached 10% (spread 1,102 vs 0.3) |
| M4 gap, g = 0.15 | K64: 2016 → 140; rand:64:6 and star untouched | complete:64 max $ 0.18×; LPS avg $ 0.71× with rounds to 10% 3 → 6 and final error 59 → 9; complete:64 avg $ 1.96× (rounds to 10% 1 → 6, final error 191 → −6) |
| M1 + M4 gap | — | LPS max $ 0.15× and 86% vs 33% of agents at the max; complete:64 max $ 0.05× |
| M5 k-choice (ε = 60) | — | rand:16 avg: all calls on gemini, final error 0.2, 1,800× $. complete:16: k = 16 starts on gemma-12b, but all 16 of its calls escalate to gemini (32 calls) |
| all five | — | complete:16 avg: pruning drops k to ≈ 3, so M5 sends every call to gemini (128 calls, $0.48) |

What holds:

1. **M4 needs the gap condition, not S_vn.** On a sparse graph S_vn stays near log₂ n as edges go (§1): the vN rule pruned 43 of 192 edges of rand:64:6, the gap rule none. Free averaging still reached 10% in 5 rounds (base 4–5), but the gemma-3-4b run on the vN-pruned graph never did (spread 1,102 vs 0.3). On a dense graph the vN rule stops too early (423 edges left on K64 vs 140). PRUNING keeps its form, with the condition replaced: *prune while gap ≥ g*.
2. **M1 is the cheap win for monotone tasks.** For max it cuts calls 3–4× at no loss in rounds with free agents and halves LLM cost. For averaging it saves only where neighbours agree exactly (stars) or a deterministic model repeats itself (13% of calls on rand:64:6).
3. **M2 + M3 buy correctness, not tokens.** The local check is free; the rungs above it are not. With gemini on top, any ladder costs 30–1,800× a gemma run. It is worth it only where a wrong answer is expensive (max flooding finished only with the ladder). γ trades top-rung calls for error.
4. **M5 is only as good as its curve.** It routes by k, and pruning changes k. Calibrate after pruning. M5 was tested only on averaging, with the averaging curve.

What does not hold:

- Single LLM seeds vary a lot run to run: star:64 max base ended with 48% of agents at the max, and all four variants (two with M1, two with pruning that removed no edge, so the same graph, though those two runs listed neighbours in a different order) ended at 1.6%. That failure is not specific to M1. LLM ratios above are single-seed measurements, not effect sizes.
- The original runs above did not measure tokens to a fixed error at equal budget. They used fixed round caps (or stopped at agreement) and ended at different errors, so $ ratios and errors must be read together. M5 was tested only on n = 16 LLM averaging.

**Non-numeric probe (issue #10, Open Q1; `swarm/suites/mech-mode.json`, ≈ $0.07).** Task `mode`: each agent holds one of four words (red, blue, green, gold). It sees its own word and its neighbours' and answers the most common one, with ties going to the word listed first (its own). It is correct when every agent holds the global plurality word of x0. There were 66 runs (exact, noisy:0.2, gemma-3-4b and llama-3.1-8b; 3 seeds; 12 rounds) on complete:16, lps:13:5, rand:64:6, ring:64 and star:64.

| graph | exact reach | noisy reach | LLM reach | LLM wrong consensus |
|---|---|---|---|---|
| complete:16 | 3/3 (1 round) | 3/3 | 4/6 | 2/6 |
| lps:13:5 | 3/3 (4–9 rounds) | 3/3 | 3/6 | 1/6 |
| rand:64:6, ring:64, star:64 | 0/9 | 0/9 | 0/18 | 0/18 |

The averaging laws do not carry over. Local plurality is not a linear operator: there is no conserved mean, so the spectral gap does not set a convergence time. On the sparse graphs even exact agents freeze after a few rounds with 25–66% of agents correct, because a word that is not a local majority never moves. Model quality cannot fix that. Errors are also absorbing: a wrong answer on complete:16 becomes the consensus in one round, and nothing later undoes it. The ladder (M2+M3 with gemma-3-12b and gemini-3.5-flash-lite, verify = exact match) on rand:64:6 cost 1.10× the calls and 1.7× the $ of the base run, and reached the answer 0/3 times, the same as the base. The check fixed individual replies but not the dynamics.

**Event-gated scheduling and scoped OCC (issue #8).** 36 local averaging runs from the non-LLM subset of `swarm/suites/async.json` passed `trace verify`; agents were `exact` and `noisy:2`, seeds 1–3, up to 60 sweeps, $0 and 0 billed tokens. The event threshold was 2. With OCC, up to 16 calls share a snapshot and commit in seeded order before the next batch reads; stale replies are charged as work and retried on the next sweep. This is a deterministic batched scheduler, not a measurement of wall-clock speedup or network-arrival ordering.

| Graph / agent | Inputs to 10%, sync / gate only | Inputs to 10%, gate + OCC | Signed final error, sync / gate only / gate + OCC |
|---|---|---|---|
| rand:64:6:1 / exact | 1792, 2240, 1792 | 3122, 3563, 4004 | (0.03, −0.14, −0.42) / (0.14, 0.73, −0.38) / (−21.02, 52.84, 16.84) |
| rand:64:6:1 / noisy:2 | 1792, 2240, 2240 | 3136, 3136, 3990 | (−0.64, −0.34, 0.22) / (−0.97, −0.28, −0.17) / (−21.97, 57.56, 19.05) |
| lps:13:5 / exact | 3600, 3600, 3600 | 17940, 8985, 12570 | (−0.03, 0.02, −0.03) / (−0.25, 0.02, −0.03) / (28.08, 1.50, 15.47) |
| lps:13:5 / noisy:2 | 3600, 3600, 3600 | 17970, 8985, 12555 | (0.72, −0.22, −0.62) / (0.68, −0.19, −0.64) / (30.60, 2.91, 16.15) |

Inputs are a work proxy (not tokenizer counts); results are ordered by seed. Threshold gating alone saved no inputs before 10%. Scoped OCC used **1.40–4.99×** as many inputs to target and dropped 344–2498 stale replies over each run; the asynchronous update no longer preserves the synchronous weighted mean. The activity proxy \(N^\lambda\) (mean called nodes per sweep) was 38.35–47.59 of 64 on random regular and 89.14–111.75 of 120 on LPS for gate + OCC. Its reciprocal normalized to a full sweep, \(N^{1-\lambda}\), was 1.34–1.67 and 1.07–1.35, respectively. Neither proxy is a measured wall-clock speedup; the paid-token ratio is undefined for local agents.

**Live scheduler ablation.** OpenRouter `google/gemma-3-12b-it`, seeds 1–3, nine sweeps, 32 workers, same threshold and OCC batch width as above. Runs were executed serially, alternating arm order on even seeds. Wall time includes process startup, calls, and trace writing for the entire run, not time to the target itself. All 12 traces passed offline replay.

| Graph | Seed | Paid tokens to 10%, sync / gated OCC | Total wall seconds, sync / gated OCC | Signed final error, sync / gated OCC |
|---|---:|---:|---:|---:|
| rand:64:6:1 | 1 | 17564 / 24299 | 10.596 / 23.079 | −53.6719 / −73.3125 |
| rand:64:6:1 | 2 | 24561 / not reached | 14.807 / 21.472 | −48.6094 / −9.2656 |
| rand:64:6:1 | 3 | 21071 / 24490 | 11.143 / 22.173 | −58.7344 / −97.0781 |
| lps:13:5 | 1 | 31148 / 82252 | 21.076 / 43.683 | −26.0333 / −48.7000 |
| lps:13:5 | 2 | 20566 / 51852 | 15.855 / 45.797 | −36.9833 / −28.2583 |
| lps:13:5 | 3 | 31023 / 72518 | 16.658 / 44.883 | −26.5833 / −13.5250 |

Gated OCC used **1.16–2.64×** as many tokens in the five pairs that reached the target in both arms and **1.45–2.89×** as much total wall time in all six pairs. The other gated run ended at 10.77% RMS disagreement. This is evidence against this scheduler configuration as an efficiency improvement, not a limit on all asynchronous designs. Total: 737,158 tokens and $0.042746400 in completion-reported costs. Live gating without OCC and wall time to the threshold were not measured.

**Post-prune, common-budget scoring (issue #10).** On `complete:16`, `gap_min=0.15` produced 22 edges and input sizes \(k=2,3,4,5\). The 30 one-round calibration runs used `noisy:2`, `noisy:1`, `exact`, tasks avg and max, and seeds 1–5. For `noisy:2` at \(k=3\), trimmed mean / median / p90 absolute error was 2.016 / 2 / 3.333 for avg, and 2 / 2 / 3 for max. On held-out seeds 6–10 (30 runs, 12 rounds), M5 used the task-specific median at \(\epsilon=3\) (avg) or 0 (max), with `noisy:1` and `exact` above `noisy:2`. Without a curve the same pruned config started at the top. Avg used **0/960** top-rung calls with calibration vs **960/960** without. Max used **288/288** top-rung calls in both cases. At a common 0 billed-token budget, avg reached 10% disagreement in 5/5 runs for all three arms (unpruned base, pruned without curve, pruned with curve); max reached the target in 0/5, 5/5, 5/5 respectively. Both pruned avg arms used 240, 360, 360, 300, 360 input values to target vs 256 per seed for the unpruned base. The score table reported 0 ± 0 tokens and $0.00000 ± $0.00000 for reached targets; these local runs cannot distinguish paid efficiency.

**Live post-prune calibration and Pareto comparison.** The 18 one-round calibration runs used the same pruned `complete:16`, both tasks, seeds 1–3, and OpenRouter `google/gemma-3-4b-it`, `google/gemma-3-12b-it`, and `google/gemini-3.5-flash-lite`. Median / p90 absolute raw reply error at \(k=3\):

| Model | Avg median / p90 | Max median / p90 |
|---|---:|---:|
| Gemma 3 4B | 97 / 254.667 | 100 / 8818774 |
| Gemma 3 12B | 86 / 301.667 | 0 / 486 |
| Gemini 3.5 Flash Lite | 0 / 403000.333 | 0 / 0 |

The wide tails show why the routing calibration uses the median, but the median does not bound tail risk. On held-out seeds 6–10 (averaging, at most five rounds), we compared the unpruned Gemma 3 4B baseline to two pruned ladders with \(\epsilon=60\), one without a curve and one with the post-prune median. The short live ladder ended at Flash Lite; Gemini 4 Neon was not run. Neither Gemma model had median error ≤60 at any measured \(k\), so **both pruned arms routed all 400 calls to Flash Lite**. The routing acceptance criterion is not met at this tolerance with these models.

| Avg arm | Reach within 2,400 tokens | Reach within 3,100 tokens | Tokens to target at 3,100 cap | USD to target at 3,100 cap |
|---|---:|---:|---:|---:|
| Unpruned base | 1/5 | 5/5 | 2673.6 ± 574.3 | 0.000105643 ± 0.000020442 |
| Pruned without curve | 0/5 | 1/5 | 2597 | 0.001401700 |
| Pruned with curve | 0/5 | 1/5 | 2598 | 0.001404200 |

Target: 10% of initial RMS disagreement. The 3,100-token cap was a post-hoc sensitivity check on the same traces. Intervals are 95% normal approximations conditional on reaching the target, with no interval for a single hit. Misses may have exhausted the round cap before spending the full token cap. The baseline was the only Pareto-front arm under the scorer's reach/cost criterion at either cap. Completion-reported costs: $0.002053850 for calibration and $0.015514385 for evaluation. Paid max ladder outcomes remain unmeasured.

**Live experiment accounting (#8–#10).** The separate $5-capped runtime key's final `GET /api/v1/key` reported **$0.059668200** used. Completion responses totaled **$0.061099900** and 817,251 tokens including the smoke probe. The two cost reports differ by $0.001431700; the difference was not reconciled. Both are below the budget. The management API confirmed deletion of the runtime key.

### 8.3 Rules (extend §7.1)

| # | Rule | From |
|---|---|---|
| R7 | Monotone tasks (max, union, reachability): send only the boundary that can change the answer; skip calls whose inputs are unchanged | M1 |
| R8 | Check each reply on its own simplex before it spreads, when a cheap check exists | M2 |
| R9 | Escalate on failed checks, with γ > 1 and a top rung priced into the budget | M2, M3 |
| R10 | Sparsify dense graphs under a spectral-gap floor, never an S_vn floor | M4 |
| R11 | Recalibrate the k-error curve after pruning and per task, then route by k | M5 |
| R12 | For votes and other non-linear tasks, send the counts (one-hot shares) and average them, so the task inherits R1–R11, or use a dense expander; local plurality freezes on sparse graphs even with exact agents | mode probe |

## 9. The graph as an RSI environment: Gödel generators, a von Neumann critic

The WET-153 upgrade `[upgrade]helix-graph:rsi-environment` asks to promote the graph to an environment for recursive self-improvement (ASSUME RSI; ASSUME P == NP), with von Neumann machines as CRITIC and Gödel machines as GENERATOR. This section builds that environment in `swarm/` (`src/rsi.rs`, binary `rsi`, suite [`swarm/suites/rsi.json`](swarm/suites/rsi.json), ledger `swarm/ledger/rsi.jsonl`, 96 runs, CPU only, ≈ 2 min) and measures it. A gemini-4-neon referee pass (OpenRouter) found three code issues before the final run, and all three were fixed. The trusting critics compared claims with the meter's true state instead of their own belief. The spot critic shared its RNG with the generator. The `mix` baseline used a biased switch chain. The referee also caught an overclaim about P = NP, now corrected in E2.

### 9.0 Definitions (assumption)

- **State.** A simple d-regular graph on n agents (the swarm topology). Start: the circulant `circ:n:6` (i ~ i ± 1, 2, 3), a ring-like graph with gap Θ(1/n²).
- **Rewrite.** A double edge swap: remove (a, b), (c, d) and add (a, c), (b, d) (or (a, d), (b, c)), refused if it creates a loop or a repeated edge. Every degree stays d, so the load objective of §4 is fixed by construction.
- **Utility.** The other two §4 objectives: + lazy-walk gap, − tr(L⁺)/n. A rewrite counts as a gain iff it Pareto-dominates the state (neither worse, one strictly better). On a d-regular graph one eigensolve of the adjacency matrix gives both. A strict-gap rule alone stalls at step 1: the circulant's λ₂ has multiplicity 2, and one swap moves only one copy. Generators rank candidates by the summed relative gain of the two objectives.
- **GENERATOR (Gödel machine).** Proposes a rewrite plus a claim: the utility after the rewrite. Variants:
  - `search:m`: evaluate m random swaps and propose the best (m = 1 is generate-and-test).
  - `fiedler:m`: evaluate m swaps that each turn two edges inside one side of the Fiedler cut into two crossing edges.
  - `oracle`: evaluate every swap, an exhaustive one-step search.
  - `liar`: propose a random swap and claim the critic's believed gap plus 0.01.
  - `rsi`: rewrites its own policy (p_fiedler, m) every k steps. It replays each neighbouring policy for 100 evals on a seed pinned to the trace head, and switches only if the critic re-executes both replays and gets the claimed gain.

  `rsi` is a Gödel-machine `switchprog` whose "proof" is a finite, re-executable computation, not a theorem: it shows that the new policy wins on that seed and horizon, not in expectation.
- **CRITIC (von Neumann machine).** A fixed stored program that the generator cannot rewrite, pinned by `critic_id` = sha256 of its name, version and parameters (the role `CRITIC_VKEY` plays in helix `critic/`, WET-162). `top` recomputes the spectrum and refuses a false claim or a non-gain. The comparison critics:
  - `trust` compares the claim with its own belief (the last claim it accepted).
  - `local` sees only the four touched vertices and accepts iff the summed per-vertex count of 3- and 4-cycles through them falls (a girth proxy).
  - `spot:p` acts as `top` with probability p (its own RNG) and as `trust` otherwise. With `ban`, one caught lie bars the generator.
- **Meter.** After each accepted rewrite the true spectrum is recomputed outside the budget and never shown to the critic. `harmful` counts accepted rewrites that were not true gains.
- **Cost.** Eigensolves: generator + critic + meta (policy proofs and their checks). A `fiedler` eigenvector solve counts as one eval, like an eigenvalue-only solve. A run stops at its budget (checked before each step, so it can overshoot by one step) or after 400 consecutive steps without an accepted rewrite, a local optimum of its move class. Most runs stop on the second condition.
- **Trace.** Every config, verdict, policy switch and result goes into the §6 hash chain. `rsi verify` checks the chain and the critic pin. It replays every accepted swap from the start graph and re-derives every `top` verdict. It re-executes every policy-switch proof and compares the end spectrum. All 96 traces verify, including 265 policy proofs, and their heads match the committed ledger.

### 9.1 Results (d = 6, Ramanujan bound 2√5 = 4.47; means over seeds 1–3 except E2)

**E1. Critic-gated rewriting from the circulant** (budget 20,000 evals, `top` critic). Gap at the end, with evals used:

| n | circulant | random 6-regular (`mix`) | `search:1` | `search:8` | `fiedler:8` | `rsi` (k = 50) |
|---|---|---|---|---|---|---|
| 32 | 0.044 | 0.196 | 0.275 (1.5k) | 0.289 (11k) | **0.290** (7.6k) | 0.282 (18k) |
| 64 | 0.011 | 0.146 | 0.223 (3.1k) | 0.236 (18k) | **0.239** (14k) | 0.231 (19k) |
| 128 | 0.0028 | 0.142 | 0.192 (3.5k) | 0.199 (19k) | **0.204** (19k) | 0.199 (20k) |
| tr(L⁺)/n, n = 128 | 0.8492 | 0.2018 | 0.1990 | 0.1986 | **0.1984** | 0.1987 |

Every gated run beats the random regular graph on both objectives. At n = 128 the gap is 44% higher (λ₂ 3.55 vs 4.30) and tr(L⁺)/n is 1.7% lower. No gated run accepted a harmful rewrite. The objectives saturate: all generators end within 7% of each other on the gap and 0.3% on noise. Two-sided λ = max(|λ₂|, |λ_min|) ends at 4.0–4.4, under the Ramanujan bound. So do the random baselines (4.37 at n = 128): at n ≤ 128 the bound is loose (Alon–Boppana is asymptotic), and "reach Ramanujan" is not a test. The gap objective leaves λ_min alone, at ≈ −4.3 as in random graphs.

**E2. Exhaustive one-step search vs sampling** (n = 32, seed 1, budget 2·10⁶). `oracle` used 187,626 generator evals for 30 accepted rewrites and ended at gap 0.287. `search:8` used 7,096 evals and 62 rewrites to reach 0.288, and `fiedler:8` used 4,631 evals and 58 rewrites to reach 0.283. The best single swap is still greedy, and it ends in the same local-optimum band.

This is not P = NP. "A d-regular graph with gap ≥ g" has a polynomial certificate (the graph, one eigensolve), so under P = NP a generator could output a near-optimal graph in one proposal, and the critic would check it once. What the assumption does not remove is that check. Accepting the claim unchecked is the `trust` row of E3. With search free, the critic's remaining job is the one check and the choice of utility (E3, `local`).

**E3. What each critic lets through** (n = 64, budget 4,000):

| generator | critic | accepted / proposed | harmful | critic evals | end gap |
|---|---|---|---|---|---|
| liar | `top` | 0 / 400 | 0 | 400 | 0.011 (start) |
| liar | `trust` | 4,000 / 4,000 | 2,640 (66%) | 0 | 0.154 |
| liar | `spot:0.1` | 3,616 / 4,000 | 2,385 | 384 | 0.158 |
| liar | `spot:0.1` + ban | 14 / 15 | 4 | 1 | 0.037 |
| liar | `local` | 120 / 2,675 | 44 (37%) | 0 | 0.215 |
| `search:8` | `top` | 118 / 118 | 0 | 118 | 0.228 |
| `search:8` | `trust` | 119 / 119 | 0 | 0 | 0.228 |
| `search:8` | `local` | 90 / 160 | 0 | 0 | 0.221 |

- `top` refuses every forged claim.
- `trust` turns a liar into a random walk over graphs. It ends near a random regular graph (gap 0.154 vs 0.146), not at the gated optimum.
- Spot checks without a ban catch lies at rate p but still accept 90% of them. With a ban, harm stops after about 1/p proposals.
- The local girth critic needs no eigensolve and recovers 94% of the gated gap from a liar's random swaps. But 37% of what it accepts is harmful, and it refuses 44% of an honest generator's true gains.
- With an honest generator, `trust` costs nothing and matches `top`. The critic's whole value is against a generator that may lie.

**E4. Self-rewriting policy** (n = 128, budget 60,000; `rsi` with k = 25, 50, 200). End gaps were 0.203, 0.198 and 0.199. The fixed policies reached 0.192 (`search:1`), 0.199 (`search:8`) and **0.205** (`fiedler:8`). The rewrites always moved into the Fiedler move class: final p_fiedler is 0.25–1.0 in all 12 n = 128 `rsi` runs (9 E4 + 3 E1). The proofs cost 1.1–1.6× the evals the generator spent on rewrites (k = 25: 36k meta vs 24k), or 2–4× at the 20k budget of E1. No `rsi` run beat the best fixed policy. All 265 proposed policy switches passed the critic's re-execution. That is expected for a deterministic honest generator: the re-execution guards against forged or non-reproducible proofs, as `top` does against lies (a forged proof is caught in `tests/rsi.rs`).

### 9.2 What holds, and what does not

- The graph is a suitable environment **for testing critics**. It has a state with checkable invariants, an exact utility at one O(n³) eigensolve, claims a fixed program can check, and replayable traces. Under the fixed critic, self-rewriting is safe here: 0 harmful accepts in every gated run, and every verdict and policy proof replays.
- It is a weak environment **for measuring generator intelligence**: the utility saturates near the random-graph level, all generators land within 7%, and the Ramanujan bound is loose at these n. A harder test needs a utility with more headroom (two-sided λ, or the §7 HDX link spectra) or n ≫ 10³.
- Finite-horizon, replay-gated policy search paid for its replays and did not repay them on this landscape. It found the right direction (Fiedler moves) but not more utility at equal budget. This is a two-parameter policy on one seed per proof, not a test of Gödel machines in general.
- ASSUME P == NP is a modelling device here, not a claim. The oracle is an exhaustive *one-step* search, not a global optimiser. Single seeds and three seeds are measurements, not effect sizes.

### 9.3 Rules (extend §8.3)

| # | Rule | From |
|---|---|---|
| R13 | Gate every self-rewrite on a fixed, pinned critic that recomputes the utility; never accept a claimed gain | E3 `trust`: 66% harmful |
| R14 | Spot checks need a ban (stake that is lost on a caught lie); without one they cost p and stop almost nothing | E3 `spot` |
| R15 | Local proxy critics are pre-filters only (like R8): cheap, but they accept harm and reject true gains | E3 `local` |
| R16 | Price a generator's self-modification proofs into the budget, and compare with the best fixed policy at the same budget | E4 |

## 10. ICE for Gödel machines: an autoconstructing two-prover zero-knowledge gate

The WET-153 verify step `[verify]use-autoconstructing-proof` asks to use embedded Lean 4 to architect ICE (Gibson's intrusion countermeasures electronics) for Gödel machines traversing the 🦋 graph, secured by L built on information-theoretic zero-knowledge primitives, with L = "self-constructing von Neumann interactive proof engines" in the multi-prover regime. This section builds that gate: Rust in `swarm/` (`src/ice.rs`, binary `ice`, tests `tests/ice.rs`) and a Lean 4 package in [`ice/`](ice/) (theorems plus the `ice-verify` checker). The whole suite takes about 13 s on CPU, and its output is in [`ice/suite.txt`](ice/suite.txt).

Why information-theoretic: §9 runs under ASSUME P == NP. Under that assumption one-way functions do not exist, so hash commitments and computational zero knowledge fail. Two-prover interactive proofs (BGKW 1988) give perfect zero knowledge for NP with no hardness assumption. They need only one physical condition: the two provers cannot communicate during the proof.

### 10.0 Definitions (assumption)

- **Guarded node.** A node of the 🦋 graph (`lps:13:5`, 120 nodes; a quarter are guarded) that holds a lock: a 3-colourable graph with n = 48 vertices and m = 96 edges, planted with a balanced secret colouring (the key). A Gödel machine enters only by convincing the gate that it knows a proper 3-colouring, and the gate must learn nothing about the key.
- **Two provers.** The walker splits into P₁ and P₂, which share randomness before the proof and are isolated during it.
- **Commitment (BGKW).** For each bit b, V sends a k-bit challenge r to P₁. P₁ returns c = w ⊕ (b · r), where the pad w is shared with P₂. P₂ opens by sending (b, w). Opening to ¬b needs the pad w ⊕ r, and P₂ has never seen r, so it guesses with probability 2⁻ᵏ.
- **Round (GMW 3-colouring).** P₁ draws a fresh colour permutation π and commits the two bits of π(col(v)) for every vertex. V picks a uniform edge, and P₂ opens its four bits. V accepts iff all four bits open, both pairs decode to colours, and the colours differ. One rejection closes the gate to that walker (R14).
- **Bound.** A description d = (m, q, k, R, s) is sound iff ((m − 1)/m + q·2⁻ᵏ)ᴿ ≤ 2⁻ˢ, where q = Σ_v deg(v)(deg(v) − 1) counts pairs of openings of one bit through two different edges (a union bound over re-openings). `Ice.boundOk` checks this in exact integer arithmetic.
- **Walkers (Gödel machines).**
  - `honest` holds the key.
  - `keyless` uses a uniform colouring.
  - `near` uses the key with one vertex recoloured to the fewest conflicts (1 conflict edge here), the hardest bound cheater.
  - `equivocate` is `near`, but on a conflict edge P₂ re-opens one endpoint by guessing pads.
  - `collude` is `equivocate`, but P₁ passes r to P₂, so isolation is broken.
- **L, the self-constructing engine.** The verifier reads its own description d and builds successors: k × 2, 4 or 8 and k − 1 (each with the least R that meets the bound), and R × 15/16 and R − 1. It adopts the first successor that the judge passes (`ice-verify bound`, i.e. Lean's `boundOk`) and that is cheaper in bits per pass. It stops when no successor is adopted. This is a von Neumann constructor in the narrow sense: it rebuilds the machine from its own description, and a fixed judge checks each copy.
- **Embedded Lean 4.** [`ice/Ice/`](ice/Ice/) states the primitives with the same definitions that `ice-verify` executes:

| file | proves |
|---|---|
| `Commit.lean` | `opens_commit` (completeness); `perfect_hiding`: for every r, a pad bijection maps commitments to b onto commitments to b′, so c is independent of b; `binding`: opening one c both ways forces r = w ⊕ w′; `collusion`: with r, the pad w ⊕ r opens ¬b |
| `Color.lean` | `complete` (a proper colouring passes every edge under every π); `sound` (an improper one has an edge that fails under every π); `zero_knowledge`: for a proper colouring, every edge and every ordered pair of distinct colours, exactly one of the 6 permutations reveals that pair, so the opened view is uniform and simulable without the key |
| `Critic.lean` | `Lineage.sound`: a chain of proof-carrying successors, each accepting a subset of what its parent accepts, inherits the root's soundness; `Accepted.better`: an accepted rewrite run is a true improvement |
| `Engine.lean` | `adopt_ok`: from a sound description, any sequence of proposals folded through `adopt` stays sound; `boundOk_succ`: one more round never breaks the bound |
| `Transcript.lean` | the checker: every opening via `opens`, every round via `dec` and `roundOk`, recomputes m and q from the edge list, checks `boundOk` for every gate and lineage verdict, and fails on any disagreement with Rust |

  Lean checks the Rust run (translation validation). It does not verify the Rust code. Probability is modelled as counting over finite sets of pads and permutations. The composition over R rounds against an adaptive cheating pair (multiplying the per-round bound) is a paper argument and is not mechanised.

### 10.1 Results (lock seed 1: n = 48, m = 96, q = 726)

**E1. Binding vs commitment width.** One round per trial, 200,000 trials. The table gives the pass rate of rounds whose challenge hits the conflict edge (about 2,000 per cell):

| k | 1 | 2 | 4 | 8 | 16 | 32 | 64 |
|---|---|---|---|---|---|---|---|
| `equivocate` (isolated) | 0.507 | 0.243 | 0.062 | 0.0035 | 0 | 0 | 0 |
| 2⁻ᵏ | 0.500 | 0.250 | 0.0625 | 0.0039 | 1.5e-5 | 2e-10 | 5e-20 |
| `collude` | 1 | 1 | 1 | 1 | 1 | 1 | 1 |

Isolated re-opening succeeds at 2⁻ᵏ, which is `binding`. Collusion breaks binding at every width, which is `collusion`.

**E2. Gate acceptance** (R = the least that meets the bound, plus one round of margin):

| gate | R | bound | honest | keyless | near | equivocate | collude |
|---|---|---|---|---|---|---|---|
| s = 20, k = 64 | 1,325 | 9.4e-7 | 200/200 | 0/200 | 0/200 | 0/200 | **200/200** |
| s = 4, k = 64 | 266 | 0.062 | 2000/2000 | 0/2000 | 134/2000 (0.067 ± 0.006) | 128/2000 | **2000/2000** |
| s = 4, k = 20 | 285 | 0.062 | 2000/2000 | 0/2000 | 105/2000 (0.053) | 101/2000 | **2000/2000** |

Completeness is 1. Isolated cheaters pass at the bound's rate and no faster: `near` at s = 4 is within one standard error of (95/96)²⁶⁶ = 0.062. A `near` walker is rejected after 90–102 rounds on average (≈ m), and a `keyless` one after 2.6. At k = 20 the q·2⁻ᵏ term costs 19 extra rounds, but the measured cheat rate does not rise, so the union bound is conservative. Colluders pass every gate: soundness rests entirely on isolation.

**E3. What an honest pass teaches the gate** (200,000 rounds of a curious verifier):

| protocol | I(opened colour; key colour), bits per opening | I(same opened; same key), bits per pair | TV from the simulator |
|---|---|---|---|
| ZK (fresh π per round) | 0.00000 | 0.00001 | 0.0021 (sampling floor) |
| no π (baseline) | **1.584** (= log₂ 3, the whole colour) | 0.910 | 0.124 |

Without the permutation, every opening reveals one key colour. With it, the view matches the simulator up to sampling noise, as `zero_knowledge` states.

**E4. L, self-construction** (target s = 20, start (k, R) = (4, 64), which is unsound because q·2⁻⁴ > 1):

- L made 63 proposals and adopted 14. The judge accepted 58 of them, and the other 44 were refused as not cheaper.
- The first sound proposal, (k = 32, R = 1,325), cost 8.40 Mbit per pass. L descended in k to a fixed point at **(k = 20, R = 1,419): 5.66 Mbit, −33%**, with bound 9.5e-7.
- Below k = 20, q·2⁻ᵏ is close to 1/m and R grows faster than the bits saved. At k = 16 the bound cannot be met for this lock.
- The f64 judge and the exact Lean judge agreed on all 63 proposals, and Lean re-checked every verdict.

**E5. Walkers on the 🦋 graph** (3,000 steps, 30 guarded nodes, s = 20, k = 64, one lock per node):

| walker | attempts | passed | refused | rounds spent by gates |
|---|---|---|---|---|
| honest | 30 | 30 | 0 | 39,750 |
| keyless | 30 | 0 | 30 | 78 |
| near | 30 | 0 | 30 | 2,185 |
| equivocate | 30 | 0 | 30 | 2,185 |
| collude | 30 | **30** | 0 | 39,750 |

**Lean re-check.** `ice-verify` re-checked all 16 transcript files: 300 gates, 87,579 rounds, 350,316 openings and 63 lineage verdicts, with 0 disagreements, in 1.5 s. Three tampered copies were rejected at the first altered line: a flipped round verdict, a changed commitment and a flipped lineage verdict.

### 10.2 What holds, and what does not

- The gate is **perfectly hiding and statistically sound without any hardness assumption**, so it survives ASSUME P == NP. An entry at 2⁻²⁰ on a 96-edge lock costs 1,325–1,419 rounds (5.66 Mbit at L's fixed point). Cost grows as m·s rounds, which is the price of edge-sampling soundness. A PCP- or HDX-based lock (§7, Dinur–Kaufman agreement tests) could cut m to a constant.
- **Isolation is the whole security assumption.** Colluding provers pass 100% (E1, E2, E5). On a network, isolation must be enforced physically, for example by timing: P₂ answers faster than light could carry r from P₁. Nothing in software checks it.
- **Classical provers only.** Entangled provers change the regime (MIP* = RE), and two-prover commitments need a separate analysis against them (Crépeau–Salvail–Simard–Tapp 2011). This gate does not claim that.
- **L is safe, not smart.** `adopt_ok` makes self-construction monotone in soundness. The engine's search is a fixed neighbourhood, and it found the k ≈ 20 trade-off only because the judge is exact. `Lineage.sound` covers critics that narrow; a successor that widens acceptance needs its own proof, and none is generated here.
- "ICE for Gödel machines" here means that a self-rewriting agent's access is gated by a proof that leaks nothing. The gate cannot tell a Gödel machine from any other prover. It also does not judge whether the machine's self-rewrite is good; that remains the §9 critic's job.

### 10.3 Rules (extend §9.3)

| # | Rule | From |
|---|---|---|
| R17 | Gate access with a two-prover ZK proof when hardness cannot be assumed: completeness 1, cheating ≤ 2⁻ˢ, and 0 bits leaked | E2, E3 |
| R18 | Enforce prover isolation outside the protocol; collusion is 100% penetration | E1, E5 |
| R19 | Size commitments so that q·2⁻ᵏ ≪ 1/m (k ≥ 20 for m = 96); below that, rounds grow faster than bits shrink | E1, E4 |
| R20 | Self-construct only through an exact, pinned judge, with a proof that adoption preserves the bound (`adopt_ok`); re-check every verdict in the transcript | E4, Lean re-check |

## Open questions

1. §6 answers this for numeric averaging: yes for ranking, no for absolute levels. Does it carry over to open-ended tasks? Test: MacNet-style tasks on LPS, random regular, star and complete graphs at equal token budgets. The categorical probe in §8.2 (task `mode`) says no for local plurality: sparse graphs freeze regardless of the agent. Open-ended synthesis (free text merged by an LLM) is still untested.
2. Directed or asynchronous routing (Random-NoDup re-samples each round) uses the spectral gap of a product of random matrices, not that of a fixed graph.
3. For n ≈ 20 (a fleet), log_{d−1} n < 2, so topology barely matters. The laws above apply from about 10² agents.
4. §8 compares an averaging ladder at common token caps. Equal-budget comparisons for max and the remaining mechanics, and a closer-priced ladder that meets the calibration tolerance, are still open.
5. §9 on a utility with headroom: two-sided λ or HDX link spectra as the critic's utility, n ≥ 10³, and the `top` critic run inside SP1 (helix `critic/`, WET-162) so that a chain verifies each accepted rewrite.
6. §10 with constant rounds: a lock with a locally testable (HDX) proof so that soundness per round does not decay as 1/m; mechanising the R-round composition in Lean; soundness against entangled provers.

## Sources

Lubotzky–Phillips–Sarnak, *Combinatorica* 8 (1988) · Margulis, *Probl. Inf. Transm.* 24 (1988) · Nilli, *Discrete Math.* 91 (1991) · Friedman, arXiv cs/0405020 · Marcus–Spielman–Srivastava, arXiv 1304.4132 · Huang–McKenzie–Yau, arXiv 2412.20263 · Lubetzky–Peres, arXiv 1507.04725 · Liu–Fu–Wang–Zhou, arXiv 2102.09766 · Dairyko et al., arXiv 1609.00420 · Li–Pan, doi 10.1109/TIT.2016.2555904 · Xiao–Boyd–Kim, doi 10.1016/j.jpdc.2006.08.010 · Ying et al., NeurIPS 2021 (exponential graph) · Qian et al., ICLR 2025 (MacNet) · Zhang et al., arXiv 2410.02506 (AgentPrune) · Wang–Li–Huang–Dong, arXiv 2609.27150 · Kaufman–Oppenheim, arXiv 1710.05304 (coset complexes) · Garland, *Ann. Math.* 97 (1973) · Oppenheim, *Discrete Comput. Geom.* 59 (2018) (trickling down) · Lubotzky–Samuels–Vishne, *Eur. J. Comb.* 26 (2005) (Ramanujan complexes) · Dinur–Kaufman, FOCS 2017 (HDX agreement tests) · Dinur–Evra–Livne–Lubotzky–Mozes, arXiv 2111.04808 (c³-LTCs) · Panteleev–Kalachev, arXiv 2111.03654 (good qLDPC and LTCs) · Arora–Safra / Arora–Lund–Motwani–Sudan–Szegedy, *J. ACM* 45 (1998) (PCP theorem) · Schmidhuber, arXiv cs/0309048 (Gödel machines) · von Neumann, *Theory of Self-Reproducing Automata* (1966) · Taylor, *Ars Combin.* 12 (1981) / Milo et al., arXiv cond-mat/0312028 (degree-preserving edge swaps) · Ben-Or–Goldwasser–Kilian–Wigderson, STOC 1988 (multi-prover interactive proofs, perfect ZK without assumptions) · Goldreich–Micali–Wigderson, *J. ACM* 38 (1991) (ZK 3-colouring) · Babai–Fortnow–Lund, *Comput. Complexity* 1 (1991) (MIP = NEXP) · Ji–Natarajan–Vidick–Wright–Yuen, arXiv 2001.04383 (MIP* = RE) · Crépeau–Salvail–Simard–Tapp, ASIACRYPT 2011 (two provers in isolation) · de Moura–Ullrich, CADE 2021 (Lean 4) · Gibson, *Neuromancer* (1984) (ICE).
