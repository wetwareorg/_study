# Graph scaling laws: entropy, algebra and agent swarms (WET-153)

**Question.** How does the information entropy of a communication graph scale with its size n and degree d? What does modern algebra (Cayley graphs of PSL(2, q), Ramanujan graphs) say about the best topology? Which minimal set of positive and negative objectives should a scaling agent swarm or fleet optimise (MCHU-91)?

**Answer.**
- Von Neumann entropy is not the quantity to optimise: on every regular graph it is log2 n − O(1), ring included.
- The entropy that scales is the topological entropy of the non-backtracking walk, h_top = log2(d − 1) bits per round. Information reaches all n agents in about log2 n / h_top rounds.
- Ramanujan graphs (template: LPS) meet this bound at constant degree. So a swarm should run on a sparse Ramanujan or random regular graph with d ≈ 6–8.
- Minimal objective set: **+** spectral gap; **−** maximum degree; **−** noise amplification tr(L⁺)/n.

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
| Gap predicts averaging rounds | **holds as a ranking** | T2b ρ = 0.71 over 315 LLM runs; exact agents match the real-valued operator on the same x₀ in 27/31 runs |
| Entropy is not a predictor | **fails** | T2c: S_vn − log₂ n ranks rounds about as well as the gap (ρ = −0.75 vs 0.71). On these families both are functions of the same spectrum |
| Noise ∝ Xiao–Boyd–Kim | **holds** for Gaussian agents; **ranking only** for LLMs | T3a 25/25 within 1.5×; T3c ρ = 0.97, but T3b absolute level ×2.6 too low (103/154 within 3×). tr(L⁺)/n alone gives ρ = 0.46 (T3d) |
| Load: error grows with k | **model-dependent** | T4 ρ: ministral 0.89, gemma-4b 0.51, llama 0.25, gemma-12b 0.16 (its error *falls* from k = 2 to k ≈ 15) |
| Token optimum at d ≈ 7 | **holds for 3 of 4 models** | T5 best d: gemma-4b and gemma-12b 10 (n = 64, 256, 512), llama 6–8; ministral 16–20 |
| Drift = independent errors | **fails** | T6a 79/315 within 3× (median ×5.7); T6b ρ = −0.17 with Σπᵢ² |

What this changes in §4–5:

- **Reach and noise are confirmed as ranking objectives**, not as absolute laws, for LLM agents. Use the gap and the noise operator to *order* topologies, then measure the level per model.
- **LLM errors are biased and state-dependent**, not zero-mean. The consensus drifts ≈ 6× more than independent noise predicts, and hub weight does not explain it. A fleet needs an exact anchor (a tool call, a checker or a re-sum) rather than more averaging rounds.
- **Max degree is a per-model objective.** For weak models, more inputs per call hurt; for gemma-12b they help up to k ≈ 15. Measure the k-error curve once per model, then choose d.
- **Degree 6–10 random regular graphs are the token-optimal default** across n = 64–512 for three of four models.
- **LLM max-propagation is unreliable.** 82% of runs never spread the max, even on expanders. Do not rely on gossip for "best answer wins". Carry the answer with its provenance and check it exactly.
- Slow graphs (ring, tree) are censored at the round limit, so they test reach and not steady-state noise.

## Open questions

1. §6 answers this for numeric averaging: yes for ranking, no for absolute levels. Does it carry over to open-ended tasks? Test: MacNet-style tasks on LPS, random regular, star and complete graphs at equal token budgets.
2. Directed or asynchronous routing (Random-NoDup re-samples each round) uses the spectral gap of a product of random matrices, not that of a fixed graph.
3. For n ≈ 20 (a fleet), log_{d−1} n < 2, so topology barely matters. The laws above apply from about 10² agents.

## Sources

Lubotzky–Phillips–Sarnak, *Combinatorica* 8 (1988) · Margulis, *Probl. Inf. Transm.* 24 (1988) · Nilli, *Discrete Math.* 91 (1991) · Friedman, arXiv cs/0405020 · Marcus–Spielman–Srivastava, arXiv 1304.4132 · Huang–McKenzie–Yau, arXiv 2412.20263 · Lubetzky–Peres, arXiv 1507.04725 · Liu–Fu–Wang–Zhou, arXiv 2102.09766 · Dairyko et al., arXiv 1609.00420 · Li–Pan, doi 10.1109/TIT.2016.2555904 · Xiao–Boyd–Kim, doi 10.1016/j.jpdc.2006.08.010 · Ying et al., NeurIPS 2021 (exponential graph) · Qian et al., ICLR 2025 (MacNet) · Zhang et al., arXiv 2410.02506 (AgentPrune) · Wang–Li–Huang–Dong, arXiv 2609.27150.
