# A2A communication protocols: latent channels inside and between agents (WET-156)

**Question.** Agents talk in tokens. Two papers replace tokens with vectors: inside one model, Coconut ([arXiv 2412.06769](https://arxiv.org/html/2412.06769v4)) feeds the last hidden state back as the next input ("internal latent", input-output vectors). Between models, SwaT ([arXiv 2610.15095](https://arxiv.org/abs/2610.15095)) maps one model's KV cache into another family's ("external latent", mapped vector spaces). How much does each channel carry, what survives the trip, how do the maps scale with n agents, and what would an A2A extension for it look like? Related: WET-94 (distil-math-alg-principles).

**Answer.**
- A hidden vector can carry far more than a token: 15.6–17.2 bits per token against a Gaussian-channel estimate of 6,600–10,400 bits per fp16 vector. The estimate is rough, but the gap is two to three orders of magnitude, and a committed token throws away 5.1–6.2 bits of next-token entropy on average.
- **Internal.** On frozen models, feeding back the raw hidden state is worse than feeding back the argmax token, in all four models. Feeding back the probability-weighted token embedding (soft thinking) is better than the argmax token in all four. Coconut's gain needs its training curriculum; it does not come for free.
- **External.** Even a linear (ridge) map between frozen models from four families keeps 0.51–0.67 of the receiver's variance (R², last layer) and finds the right word among 1,000 by nearest neighbour 94–99% of the time. The receiver's next-token guess from the mapped state matches its guess from its own state 51–61% of the time, against 4–16% for a constant vector.
- **Scaling.** n(n − 1) pairwise maps can be replaced by a shared pool with 2n maps (one encoder, one decoder per agent) at 7–8% loss of R², and a new agent joins with 2 maps and almost no loss. A hub (route through one agent's space) costs 6% at the last layer and 22% at the mid layer.
- **Relay.** Mapped vectors decay: after one lap of four hops back into the sender's own space, about half the variance is gone (less through the pool, but it still decays). Vectors should be re-read from each agent's own state, never forwarded.
- **Protocol.** [`latent-a2a.md`](latent-a2a.md) drafts an A2A v1.0.1 `latent` extension: text stays the message of record; a `tmap1` data part of a new kind `latent` carries vectors bound to the text by hash and byte spans; affine maps are published as `tmap1` maps of kind `latent-map`; a receiver with no map reads the text.

Numbers come from [`latent.py`](latent.py) (CPU, four models of 0.12–0.5 B parameters, 860 s on 8 cores); its output is [`latent.txt`](latent.txt). Every claim marked (✓) is asserted there; all 16 checks hold. A google/gemini-4-neon referee pass (OpenRouter, this session) found a train/test leak (words of one chunk on both sides of a word-level split), a global fp16 noise model and an unequal fit between direct and pool maps; all three are fixed and every number here is from the corrected run, along with its protocol and wording corrections.

## 1. What a channel carries

A token from a vocabulary V carries at most log2 |V| bits. A d-dimensional hidden state h with covariance Σ, sent as floats, is estimated as a Gaussian channel whose noise N is the quantisation error, diagonal and measured per dimension (fp16: the actual rounding error of the states; int8: a uniform grid over ±4σ_i):

C = ½ log2 det(I + N^(−1/2) Σ N^(−1/2)) bits per vector.

| Model (family) | d | log2 \|V\| | participation ratio | C at fp16 | C at int8 | H(next token) |
|---|---|---|---|---|---|---|
| GPT-2 small | 768 | 15.62 | 1.5 | 8,941 | 4,846 | 6.23 |
| Pythia-160M | 768 | 15.62 | 110.5 | 6,794 | 4,870 | 6.21 |
| SmolLM2-135M | 576 | 15.58 | 13.6 | 6,632 | 3,535 | 5.26 |
| Qwen2.5-0.5B | 896 | 17.21 | 25.0 | 10,409 | 5,584 | 5.11 |

Last layer, the word-final token of 49,920 words of WikiText-103 test (✓ estimate ≥ 100× a token at fp16; ✓ ≥ 2 bits of entropy lost per commit).

- C is an estimate, not a bound: rounding error depends on the value rounded, so it is not the independent Gaussian noise the formula assumes. It says how much a receiver could at most decode under that model, not what it can use. The participation ratio (Σλ)²/Σλ² shows how few directions hold most of the variance: GPT-2's last layer is dominated by one "massive activation" dimension. R² below is therefore averaged over the receiver's dimensions with equal weight, so that one dimension cannot dominate it.
- The measure that matters for agents is what a receiver does with the vector. §2 and §3 measure that directly: the next-token distribution inside one model, and R², retrieval and next-token agreement across models.

## 2. Internal latent: input-output vectors (Coconut)

Coconut puts the model in latent mode between `<bot>` and `<eot>`: instead of sampling a token, the last hidden state h_t becomes the input embedding at t + 1. The paper argues a continuous thought can hold several next steps at once, like a breadth-first search, and shows that it only works after a multi-stage curriculum that replaces language steps with thoughts.

E1 tests the frozen, untrained case. At 240 random positions with 40 tokens of context per model, it feeds one vector back and compares the next-token distribution with a reference: the BFS mixture Σ_k w_k · q(· | token k) over the top 16 tokens, which hold 66–78% of the mass, with w_k = p_k / Σ_{j≤16} p_j. KL(BFS ‖ mode) in bits, lower is better:

| Model | argmax token | soft embedding Σ w_k e_k (top 16) | raw h | raw h rescaled to ‖e‖ |
|---|---|---|---|---|
| GPT-2 | 2.67 | **2.11** | 6.88 | 3.34 |
| Pythia | 2.36 | **1.60** | 7.73 | 4.44 |
| SmolLM2 | 2.61 | **1.77** | 7.62 | 5.64 |
| Qwen2.5 | 3.00 | **2.17** | 8.23 | 5.94 |

- (✓) The soft embedding is closer to the BFS mixture than the argmax token in every model, and the gain is largest when the model is uncertain: in the top half by entropy, argmax costs 3.05–4.38 bits and soft 1.99–3.12.
- (✓) Committing costs more when the model is uncertain (argmax KL is 1.6–2.7× as high above the median entropy as below it).
- (✓) The raw hidden state fed back without training is worse than the argmax token in every model, even rescaled to the embedding norm. Its top-1 matches the reference 0–13% of the time. The output space is not the input space until the model is trained to make it so, which is what Coconut's curriculum does.

For a protocol this means an agent may think in latent mode internally if it was trained for it, but the internal thought is not a portable object: it is only meaningful to the weights that made it.

## 3. External latent: mapped vector spaces (SwaT)

SwaT keeps sender and receiver frozen and trains a transformer mapper from the sender's KV cache to the receiver's, aligning tokens across tokenizers by character span; the receiver then skips prefill. Its limitation is the one this issue's "pool" asks about: one mapper per ordered pair.

E2 is the linear, cheapest version of that idea, so its numbers are a floor. For each word it takes the hidden state at the word's last token in each model (the character-span alignment of SwaT §3.2), fits a ridge map A → B on 70% of the 520 chunks (λ chosen on another 10%), and tests on the other 20% (104 chunks, 9,984 words). The split is by chunk, so no test word shares context with a training word.

| | mid layer | last layer |
|---|---|---|
| direct maps, mean R² (12 ordered pairs) | 0.539 (0.42–0.61) | 0.570 (0.51–0.67) |
| retrieval among 1,000 (nearest neighbour) | 0.91–0.99 | 0.94–0.99 |
| receiver next-token agreement, direct | — | 0.51–0.61 (mean 0.550) |
| receiver next-token agreement, constant mean vector | — | 0.04–0.16 |
| receiver KL(own ‖ mapped), bits | — | 0.72–1.36 |
| pool, 8 maps, k = 64 / 128 / 256 | 0.368 / 0.443 / 0.502 | 0.411 / 0.479 / 0.527 |
| pool next-token agreement, k = 256 | — | 0.525 |
| hub (A → Qwen → B), 6 pairs, vs direct | 0.447 vs 0.576 | 0.541 vs 0.576 |
| join: SmolLM2 added to a 3-agent pool, vs pool trained with it | 0.503 vs 0.511 | 0.549 vs 0.552 |

(✓) every direct map has R² > 0; (✓) the pool keeps ≥ 80% of direct R²; (✓) joining keeps ≥ 90% of a jointly trained pool; (✓) every mapped state beats the constant baseline on next-token agreement.

**The pool.** Each agent's states are whitened to 256 dimensions. Shared coordinates G are the top k left singular vectors of the concatenated whitened views (the MAXVAR form of generalised CCA), and each agent fits one ridge encoder into G and one decoder out of it, on the training chunks with a fixed λ = 10⁻³ (scaled like the direct maps'), not tuned on validation. The width k used in the hub, join, relay and next-token rows is the one with the best validation R². A message from A to B goes encode_A then decode_B. R² still rises at k = 256, the whitening width, so a wider pool would probably close more of the gap.

**Relay.** Vectors sent around the ring GPT-2 → Pythia → SmolLM2 → Qwen → GPT-2 → …, R² against the true state of each receiver:

| hop | 1 | 2 | 3 | 4 (back in GPT-2) | 5 | 6 | 7 | 8 (back in GPT-2) |
|---|---|---|---|---|---|---|---|---|
| one map from GPT-2, last | 0.566 | 0.631 | 0.543 | 1 | 0.566 | 0.631 | 0.543 | 1 |
| direct relay, last | 0.566 | 0.590 | 0.472 | 0.526 | 0.418 | 0.467 | 0.376 | 0.389 |
| pool relay, last | 0.513 | 0.589 | 0.485 | 0.566 | 0.443 | 0.510 | 0.414 | 0.446 |
| one map from GPT-2, mid | 0.613 | 0.592 | 0.421 | 1 | 0.613 | 0.592 | 0.421 | 1 |
| direct relay, mid | 0.613 | 0.557 | 0.425 | 0.434 | 0.402 | 0.403 | 0.344 | 0.302 |
| pool relay, mid | 0.542 | 0.543 | 0.435 | 0.479 | 0.421 | 0.435 | 0.366 | 0.346 |

(✓) R² back in GPT-2's own space falls from 1 to 0.43–0.57 after one lap and keeps falling after two. (✓) The pool relay keeps more than the direct relay after 8 hops at both layers (0.446 vs 0.389 last, 0.346 vs 0.302 mid): each pool hop loses more than a direct map, but its errors compound more slowly. Neither stops the decay; not forwarding vectors does.

**Draft 1 (`latent2.txt`, 300 chunks, last layer, 12 ordered pairs).** E3 runs the draft-1 receiver gate on every provenance case; it returns the codes §3/§7 of [`latent-a2a.md`](latent-a2a.md) give (✓). E4 widens the pool and tries one nonlinear adapter:

| map | R² | next-token agreement |
|---|---|---|
| direct affine | 0.566 | 0.558 |
| direct affine + low-rank residual MLP (r = 64) | 0.547 | 0.560 |
| pool k = 256 / 512 / 1024 | 0.528 / 0.548 / 0.555 | 0.536 / 0.553 / 0.554 |

(✓) widening the pool helps: k = 1024 keeps 98% of direct R², against 93% at k = 256. (✗) the residual MLP loses R² against the affine map it extends, so draft 1 defines no `latent-map-mlp` kind. None of these kinds saves prefill: they carry one vector per word, so the receiver still prefills the whole text. Saving prefill needs a multi-span or KV-summary kind, which is not built.

E5 calibrates the per-vector contradiction gate D = KL(p_own ‖ p_mapped) at 5% false rejects on validation word positions, then tests it per vector (mean over pairs): false rejects 4.7% (✓), vectors from the same word position of a different test chunk false accept 4.2%, AUC 0.989 (✓). Hostile maps: steering a quarter of the way to a target state, false accept 32%, AUC 0.86; full steering 23%, AUC 0.91 (✗, the target was ≤ 10%); a bias shift of 0.5 passes 66% of the time, AUC 0.77. With Pythia as receiver every hostile map passes about 94% of the time. The gate is a consistency check, not a defence against maps: trusting a map stays a pinning decision (`latent-a2a.md` §6).

**Task benchmark (`latent3.txt`, research#11).** E6 asks whether one mapped vector helps a receiver at a fixed text budget. The sender has read a whole 96-word chunk; the receiver gets only the last W = 4 words before position p, plus (latent arm) the sender's word-final state at p mapped by the E2 ridge map, and mixes the two next-token distributions with a weight chosen on validation positions. Top-1 next-token accuracy on test positions (mean over 12 ordered pairs): text only 0.207, text + latent 0.265, full-text oracle 0.336. The vector adds +0.059 (range +0.047 to +0.077) and closes 45% of the gap to reading the whole chunk, for 1.2–1.8 KB of float16 on the wire and the same 4-word prefill (✓ mean, ✓ every pair). The E5 gate drops about 4% of vectors and costs 1.2 points (0.253; ✗, the target was ≤ 1 point), so at a 5% false-reject target it trades some accuracy for the consistency check.

## 4. Scaling with n agents

| Topology | maps to train | hops per message | joining agent needs | measured cost |
|---|---|---|---|---|
| pairwise (SwaT as published) | n(n − 1) | 1 | 2(n − 1) maps | best R² |
| hub (one agent's space) | 2(n − 1) | 2 | 2 maps | −6% (last) to −22% (mid) R² |
| pool (shared space G) | 2n | 1 encode + 1 decode | 2 maps, pool frozen | −7% (mid) to −8% (last) R² at k = 256, −5% next-token agreement |

For n = 4 that is 12 vs 6 vs 8 maps; for a fleet of 20 it is 380 vs 38 vs 40. A pool is a hub that belongs to no agent: no agent's capacity limits it, and no agent is a single point of failure. In graph terms (WET-153), the pool turns the complete graph of maps into a star with a virtual centre, so the number of maps grows as n while every pair stays one encode-decode apart.

## 5. Protocol

[`latent-a2a.md`](latent-a2a.md) is the draft extension. The choices that follow from §1–§4:

- **Text is the record.** Vectors cannot be audited the way words can, and §2 shows that internal thoughts mean nothing to other weights. Every latent message carries its full text; vectors are optional and bound to the text by hash and byte spans.
- **Vectors at word positions.** Word-final states are what §3 measured and what a receiver with another tokenizer can align to.
- **Maps are published objects.** A map is affine (`w`, `b`) in a `tmap1` map of kind `latent-map`, pinned by its tensor root; an agent card lists its spaces and pools.
- **No forwarding.** §3 relay: re-encode, don't relay.
- **Opt-in.** Activated per request with the `A2A-Extensions` header; a receiver with no map reads the text.

## 6. Limits and open questions

- Four models of 0.12–0.5 B parameters, one corpus, CPU, one seed. A frontier-size pair, another domain or another seed may move every number here.
- Linear maps on single word-final vectors, not SwaT's transformer mapper on full KV caches; no prefill is saved here. E2 is a floor for what a mapper can keep, not a reproduction of SwaT.
- E1 tests untrained models only. Whether a Coconut-trained agent's thoughts map across models better or worse than its token states is open.
- The E5 gate misses hostile maps (above), most of all with Pythia as receiver.
- R² and next-token agreement are proxies. Whether a receiver answers a task better with vectors plus text than with text alone is the test that would decide whether the extension is worth shipping.
- The `latent` and `latent-map` kinds are not in the web contract §14. Adding them needs an owner repository and a row there.

## Reproduce

```sh
python3 -m venv .venv-a2a && .venv-a2a/bin/pip install torch==2.15.0 transformers==5.24.1 numpy==2.5.5 pyarrow==26.0.1
cd a2a-comms-protocols && ../.venv-a2a/bin/python latent.py > latent.txt   # 520 chunks, ~15 min on 8 CPU cores
../.venv-a2a/bin/python latent.py 30                                      # quick run, ~2 min, weaker numbers
../.venv-a2a/bin/python latent2.py 300 > latent2.txt  # draft-1 E3-E5, ~32 min on 8 CPU cores
../.venv-a2a/bin/python latent3.py 300 4 > latent3.txt  # E6 task benchmark, ~26 min on 8 CPU cores
```
