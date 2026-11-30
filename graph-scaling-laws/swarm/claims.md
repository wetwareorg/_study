# Claims under test (graph-scaling-laws.md)

Agents sit on graph nodes. Each round every agent sees its own integer and its neighbours' (k = degree + 1 values in 0..999) and returns their rounded mean (avg) or max (max). W = (D+I)^-1 (I+A) is the averaging operator, pi_i = (d_i+1)/sum(d+1) its stationary weight.

- C1 reach (max): flooding finishes in ecc(argmax) rounds; LLM flooding rounds should still rank with eccentricity. Tests T1a, T1b.
- C2 reach (avg): rounds to shrink disagreement 10x follow the spectrum of W (eigenmode prediction rounds_10pct); the spectral gap predicts them and von Neumann entropy does not. Tests T2a, T2a', T2b, T2c.
- C3 noise: with additive independent per-call noise sigma_i^2 the steady-state pi-weighted disagreement is sum_i c_i sigma_i^2 (Xiao-Boyd-Kim), which on regular graphs tracks tr(L+)/n. Tests T3a (Gaussian), T3b-T3d (LLM).
- C4 load: per-call LLM error grows with the number of inputs k, so max degree is a negative objective. Test T4.
- C5 token optimum: on random d-regular graphs the tokens needed to shrink disagreement 10x are lowest near d = 7 (allowed 4..10). Test T5.
- C6 drift: LLM consensus value drifts from the true pi-mean by about sqrt(sum_t sum_i pi_i^2 e_it^2); hubs (large sum pi_i^2) concentrate it. Tests T6a, T6b.

Candidate failure modes worth probing: hubs (star, tree root), high degree (complete, lps:29:5) where k is large, rings where reach is slow, different models, larger n, replication with new seeds.
