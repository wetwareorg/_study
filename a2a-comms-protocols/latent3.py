"""E6 (research#11): does a receiver predict better from text plus mapped vectors than from text alone,
at the same text budget?

Task. A sender has read a whole 96-word chunk. It sends the receiver only the last W words before a
position p (the text budget). Text-only: the receiver predicts the next token from those W words.
Text + latent: it also gets the sender's word-final state at p (one vector, read with full context),
mapped into its own space by the E2 direct ridge map, and mixes the two next-token distributions:
log p = (1 - lam) log p_own + lam log p_mapped, lam chosen on validation positions. With gate: the
E5 contradiction gate (tau at 5% false rejects on validation) drops the vector when it fires.
Oracle: the receiver reads the whole chunk itself (the cost the vector replaces).

Metric: top-1 accuracy on the true next token (first receiver token of word p + 1), test chunks.
Both arms prefill the same W words; the latent arm adds one float16 vector (2d bytes) on the wire.

Run: python latent3.py [chunks] [W] > latent3.txt
"""

import math, sys, time
import numpy as np
import torch

import latent as L
from latent import check, CHECKS

RNG = np.random.default_rng(3)
POS = range(24, L.CHUNK_WORDS - 1, 4)  # positions p with at least 24 words of context before them


@torch.no_grad()
def window_logits(tok, model, chunks, idx, W):
    """Receiver's own next-token log-probs after the W words ending at word p, and the target token id."""
    own, tgt = [], []
    for c, p in idx:
        words = chunks[c].split()
        ctx = " ".join(words[max(0, p - W + 1): p + 1])
        a = tok(ctx, return_tensors="pt")["input_ids"]
        b = tok(ctx + " " + words[p + 1], return_tensors="pt")["input_ids"][0]
        out = model(input_ids=a).logits[0, -1]
        own.append(torch.log_softmax(out, -1).numpy())
        tgt.append(int(b[a.shape[1]]) if len(b) > a.shape[1] else -1)
    return np.array(own), np.array(tgt)


@torch.no_grad()
def full_logits(tok, model, chunks, idx):
    """Oracle: the receiver reads the whole chunk up to word p; returns its top-1 token ids."""
    out = []
    for c, p in idx:
        words = chunks[c].split()
        a = tok(" ".join(words[: p + 1]), return_tensors="pt")["input_ids"]
        out.append(int(model(input_ids=a).logits[0, -1].argmax()))
    return np.array(out)


def main():
    t0 = time.time()
    W = int(sys.argv[2]) if len(sys.argv) > 2 else 4
    chunks = L.corpus()  # latent.py reads the chunk count from argv[1]
    print(f"corpus: {len(chunks)} chunks x {L.CHUNK_WORDS} words; text budget W = {W} words")
    models, S, heads = {}, {}, {}
    for name in L.MODELS:
        tok, model = L.load(name)
        S[name] = L.word_states(tok, model, chunks)[1]
        heads[name] = L.lm_head(model)
        models[name] = (tok, model)
    names = list(L.MODELS)
    cp = RNG.permutation(len(chunks))
    split = np.split(cp, [round(L.TRAIN * len(chunks)), round((L.TRAIN + L.VAL) * len(chunks))])
    tr, va, te = (np.concatenate([np.arange(c * L.CHUNK_WORDS, (c + 1) * L.CHUNK_WORDS) for c in part]) for part in split)
    idx = {"va": [(int(c), p) for c in split[1] for p in POS], "te": [(int(c), p) for c in split[2] for p in POS]}
    print(f"  positions: val {len(idx['va'])}, test {len(idx['te'])} (chunks split as in E2)")

    rows = []
    for b in names:
        tok, model = models[b]
        hb = torch.as_tensor(heads[b])
        own = {k: window_logits(tok, model, chunks, v, W) for k, v in idx.items()}
        full = full_logits(tok, model, chunks, idx["te"])
        for a in names:
            if a == b:
                continue
            f = L.fit(S[a], S[b], tr, va)
            res = {}
            for k, v in idx.items():
                X = S[a][[c * L.CHUNK_WORDS + p for c, p in v]].astype(np.float16).astype(np.float32)  # wire precision
                res[k] = torch.log_softmax(torch.as_tensor(f(X), dtype=torch.float32) @ hb.T, -1).numpy()
            # E5 gate on the receiver's own window prediction: D = KL(p_own || p_mapped) in bits
            def D(k, n=128):
                po, pm = own[k][0], res[k]
                return np.concatenate([(np.exp(po[i:i + n]) * (po[i:i + n] - pm[i:i + n])).sum(-1)
                                       for i in range(0, len(po), n)]) / math.log(2)
            Dv = {k: D(k) for k in idx}
            tau = float(np.quantile(Dv["va"], 0.95))
            ok_va, ok_te = own["va"][1] >= 0, own["te"][1] >= 0

            def acc(lp, k, ok):
                return float((lp.argmax(-1) == own[k][1])[ok].mean())
            lam = max(np.linspace(0, 1, 11), key=lambda l: acc((1 - l) * own["va"][0] + l * res["va"], "va", ok_va))
            mix = (1 - lam) * own["te"][0] + lam * res["te"]
            gated = np.where((Dv["te"] > tau)[:, None], own["te"][0], mix)
            rows.append((a, b, lam, acc(own["te"][0], "te", ok_te), acc(res["te"], "te", ok_te), acc(mix, "te", ok_te),
                         acc(gated, "te", ok_te), float((full == own["te"][1])[ok_te].mean()),
                         float((Dv["te"] > tau).mean())))
        del model
    print("\nE6 next-token accuracy at the same text budget (test positions)")
    print("    A -> B          lam   text only  vector only  text+latent  +gate  (dropped)  oracle (full text)")
    for a, b, lam, t, v, m, g, o, dr in rows:
        print(f"    {a:6s} -> {b:6s}  {lam:.1f}   {t:.3f}      {v:.3f}        {m:.3f}        {g:.3f}  ({dr:.2f})     {o:.3f}")
    T, V, M, G, O = (np.mean([r[i] for r in rows]) for i in (3, 4, 5, 6, 7))
    print(f"    mean            text only {T:.3f}  vector only {V:.3f}  text+latent {M:.3f}  +gate {G:.3f}  oracle {O:.3f}")
    gain = [r[5] - r[3] for r in rows]
    print(f"    text+latent - text only: mean {np.mean(gain):+.3f}, min {min(gain):+.3f}, max {max(gain):+.3f}; "
          f"share of the oracle gap closed {(M - T) / max(O - T, 1e-9):.2f}")
    d = {b: S[b].shape[1] for b in names}
    print("    wire: text-only sends W words; text+latent adds one float16 vector per message, "
          + ", ".join(f"{b} {2 * d[b]} B" for b in names) + "; receiver prefill is the same W words in both arms")

    print("\nchecks")
    check("E6 text+latent beats text only on mean accuracy at the same text budget", M > T)
    check("E6 text+latent beats text only for every ordered pair", min(gain) > 0)
    check("E6 the gate costs at most 1 point of text+latent accuracy", G >= M - 0.01)
    print(f"\n{sum(ok for _, ok in CHECKS)}/{len(CHECKS)} checks hold; {time.time() - t0:.0f} s")


if __name__ == "__main__":
    main()
