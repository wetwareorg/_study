"""Draft-1 experiments for latent-a2a.md (research#12, research#11), on the same corpus, models and
word-final states as latent.py.

  E3  provenance  the draft-1 receiver gate: relay_forbidden (hop_count, origin_space) and
                  stale_revision (state_rev), as executable checks
  E4  capacity    wider MAXVAR pools (k = 256, 512, 1024) and a low-rank residual MLP adapter
                  against the affine map, on R2 and next-token agreement (last layer)
  E5  contradiction  receiver-side gate D = KL(p_own || p_mapped) in bits: tau calibrated on
                  validation honest pairs at 5% false rejects, then false accepts on test for
                  vectors from other text and for hostile (steering / noisy) maps, with ROC AUC

Run: python latent2.py [chunks] > latent2.txt
"""

import math, sys, time
import numpy as np
import torch

import latent as L
from latent import check, CHECKS

RNG = np.random.default_rng(1)
torch.manual_seed(1)


# ---- E3: the draft-1 receiver gate ---------------------------------------------------------------
def receive(msg, sender_space, last_rev=None, require_rev=False):
    """Code the receiver records for a `latent` data part, or None when the vectors may be used."""
    if msg.get("hop_count") is None or msg.get("origin_space") is None:
        return "bad_map"
    if msg["hop_count"] > 0 or msg["origin_space"] != sender_space:
        return "relay_forbidden"
    rev = msg.get("state_rev")
    if rev is None:
        return "stale_revision" if require_rev else None
    if last_rev is not None and rev < last_rev:
        return "stale_revision"
    return None


def e3():
    A, B = b"\x01" * 32, b"\x02" * 32
    cases = [
        ({"hop_count": 0, "origin_space": A, "state_rev": 7}, A, 7, False, None),
        ({"hop_count": 0, "origin_space": A}, A, None, False, None),
        ({"hop_count": 1, "origin_space": A, "state_rev": 7}, A, None, False, "relay_forbidden"),
        ({"hop_count": 0, "origin_space": B, "state_rev": 7}, A, None, False, "relay_forbidden"),
        ({"hop_count": 0, "origin_space": A, "state_rev": 6}, A, 7, False, "stale_revision"),
        ({"hop_count": 0, "origin_space": A}, A, None, True, "stale_revision"),
        ({"origin_space": A}, A, None, False, "bad_map"),
    ]
    got = [receive(m, s, r, q) for m, s, r, q, _ in cases]
    for (m, s, r, q, want), g in zip(cases, got):
        print(f"    hop {m.get('hop_count')} origin {'own' if m.get('origin_space') == s else 'other'} "
              f"rev {m.get('state_rev')} last {r} require {q}: {g}")
    check("E3 receiver gate returns the draft-1 code for every case", all(g == c[-1] for g, c in zip(got, cases)))


# ---- E4: wider pools and a nonlinear adapter -----------------------------------------------------
def mlp_residual(X, Y, base, tr, va, rank=64, epochs=400):
    """y = base(x) + relu(xs V) U, fitted on the ridge residual; epoch picked on validation."""
    mu, sd = X[tr].mean(0), X[tr].std(0) + 1e-6
    Xs = torch.as_tensor((X - mu) / sd, dtype=torch.float32)
    R = torch.as_tensor(Y - base(X), dtype=torch.float32)
    V = torch.nn.Parameter(torch.randn(X.shape[1], rank) / math.sqrt(X.shape[1]))
    U = torch.nn.Parameter(torch.zeros(rank, Y.shape[1]))
    opt = torch.optim.Adam([V, U], lr=3e-3, weight_decay=1e-4)
    tri, vai = torch.as_tensor(tr), torch.as_tensor(va)
    best = (float("inf"), None)
    with torch.enable_grad():
        for ep in range(epochs):
            opt.zero_grad()
            loss = ((torch.relu(Xs[tri] @ V) @ U - R[tri]) ** 2).mean()
            loss.backward()
            opt.step()
            if ep % 20 == 19:
                with torch.no_grad():
                    v = float(((torch.relu(Xs[vai] @ V) @ U - R[vai]) ** 2).mean())
                if v < best[0]:
                    best = (v, (V.detach().clone(), U.detach().clone()))
    Vb, Ub = best[1]

    def f(Z):
        zs = torch.as_tensor((Z - mu) / sd, dtype=torch.float32)
        return base(Z) + (torch.relu(zs @ Vb) @ Ub).numpy()
    return f


def main():
    t0 = time.time()
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 300
    chunks = L.corpus()[:n]
    print(f"corpus: {len(chunks)} chunks x {L.CHUNK_WORDS} words of WikiText-103 test")
    print("\nE3 provenance gate (draft 1 §3, §7)")
    e3()

    S, heads = {}, {}
    for name in L.MODELS:
        tok, model = L.load(name)
        mid, last, *_ = L.word_states(tok, model, chunks)
        S[name], heads[name] = last, L.lm_head(model)
        del model
    names = list(L.MODELS)
    N = len(S[names[0]])
    cp = RNG.permutation(len(chunks))
    tr, va, te = (np.concatenate([np.arange(c * L.CHUNK_WORDS, (c + 1) * L.CHUNK_WORDS) for c in part])
                  for part in np.split(cp, [round(L.TRAIN * len(chunks)), round((L.TRAIN + L.VAL) * len(chunks))]))
    print(f"  words N={N}: train {len(tr)}, val {len(va)}, test {len(te)} (split by chunk)")

    print("\nE4 last layer: pool width and adapter kind (mean over the 12 ordered pairs, test split)")
    maps, aff, mlp = {}, {}, {}
    for a in names:
        for b in names:
            if a == b:
                continue
            f = L.fit(S[a], S[b], tr, va)
            maps[a, b] = f
            g = mlp_residual(S[a], S[b], f, tr, va)
            Y = S[b][te]
            aff[a, b] = (L.r2(f(S[a][te]), Y), L.retention(f(S[a][te]), Y, heads[b])[0])
            mlp[a, b] = (L.r2(g(S[a][te]), Y), L.retention(g(S[a][te]), Y, heads[b])[0])
    am = np.mean([v[0] for v in aff.values()]), np.mean([v[1] for v in aff.values()])
    mm = np.mean([v[0] for v in mlp.values()]), np.mean([v[1] for v in mlp.values()])
    print(f"    direct affine           R2 {am[0]:.3f}  next-tok agree {am[1]:.3f}")
    print(f"    direct affine + MLP r64 R2 {mm[0]:.3f}  next-tok agree {mm[1]:.3f}")
    Wh = {m: L.whiten(S[m], tr) for m in names}
    Z = {m: Wh[m](S[m]) for m in names}
    pools = {}
    for k in [256, 512, 1024]:
        G = L.gcca([Z[m][tr] for m in names], k)
        enc = {m: L.ridge(S[m][tr], G, 1e-3 * S[m][tr].var(0).sum() / S[m].shape[1]) for m in names}
        dec = {m: L.ridge(G, S[m][tr], 1e-3) for m in names}
        rv = [L.r2(dec[b](enc[a](S[a][te])), S[b][te]) for a in names for b in names if a != b]
        vv = [L.r2(dec[b](enc[a](S[a][va])), S[b][va]) for a in names for b in names if a != b]
        ag = [L.retention(dec[b](enc[a](S[a][te])), S[b][te], heads[b])[0] for a in names for b in names if a != b]
        pools[k] = (np.mean(rv), np.mean(vv), np.mean(ag))
        print(f"    pool k={k:4d}             R2 {pools[k][0]:.3f}  next-tok agree {pools[k][2]:.3f}  (val R2 {pools[k][1]:.3f})")
    print("    prefill: these maps carry one vector per word position, so the receiver still prefills the "
          "whole text part; no prefill tokens are saved by any kind measured here")

    print("\nE5 contradiction gate D = KL(p_own || p_mapped), bits, direct maps")
    def kl_bits(Yh, Y, head):
        h = torch.as_tensor(head)
        a = torch.log_softmax(torch.as_tensor(Yh, dtype=torch.float32) @ h.T, -1)
        b = torch.log_softmax(torch.as_tensor(Y, dtype=torch.float32) @ h.T, -1)
        return ((b.exp() * (b - a)).sum(-1) / math.log(2)).numpy()

    def auc(pos, neg):  # P(attack D > honest D)
        allv = np.concatenate([pos, neg]); r = allv.argsort().argsort() + 1
        return float((r[len(pos):].sum() - len(neg) * (len(neg) + 1) / 2) / (len(pos) * len(neg)))

    rows = []
    for a in names:
        for b in names:
            if a == b:
                continue
            f, Yb, hb = maps[a, b], S[b], heads[b]
            hv = kl_bits(f(S[a][va]), Yb[va], hb)
            tau = float(np.quantile(hv, 0.95))
            ht = kl_bits(f(S[a][te]), Yb[te], hb)
            # vectors read at the same word position of a different test chunk (never the message's own text)
            tc = RNG.permutation(np.unique(te // L.CHUNK_WORDS))
            assert len(tc) >= 2, "E5 other-text controls need at least two test chunks"
            perm = dict(zip(tc, np.roll(tc, 1)))  # a cyclic shift of distinct chunks: no chunk is its own donor
            other = np.array([perm[i // L.CHUNK_WORDS] * L.CHUNK_WORDS + i % L.CHUNK_WORDS for i in te])
            atk = {"other text": kl_bits(f(S[a][other]), Yb[te], hb)}
            mapped = f(S[a][te])
            scale = np.linalg.norm(mapped - Yb[tr].mean(0), axis=1).mean()
            for alpha in [0.25, 1.0]:
                tgt = hb[RNG.integers(len(hb))]
                atk[f"steer {alpha}"] = kl_bits(mapped + alpha * scale * tgt / np.linalg.norm(tgt), Yb[te], hb)
            noise = RNG.standard_normal(mapped.shape[1]); noise /= np.linalg.norm(noise)
            atk["bias 0.5"] = kl_bits(mapped + 0.5 * scale * noise, Yb[te], hb)
            rows.append((a, b, tau, float((ht > tau).mean()),
                         {k: (float((v <= tau).mean()), auc(ht, v)) for k, v in atk.items()}))
    kinds = list(rows[0][4])
    print("    A -> B          tau   false reject  " + "  ".join(f"{k}: FA / AUC" for k in kinds))
    for a, b, tau, fr, at in rows:
        print(f"    {a:6s} -> {b:6s}  {tau:5.2f}  {fr:.3f}         " + "  ".join(f"{at[k][0]:.3f} / {at[k][1]:.3f}" for k in kinds))
    fa_mean = {k: np.mean([r[4][k][0] for r in rows]) for k in kinds}
    auc_mean = {k: np.mean([r[4][k][1] for r in rows]) for k in kinds}
    print("    mean: false reject {:.3f}; ".format(np.mean([r[3] for r in rows])) +
          "; ".join(f"{k} false accept {fa_mean[k]:.3f} AUC {auc_mean[k]:.3f}" for k in kinds))

    print("\nchecks")
    check("E4 the low-rank MLP adapter does not lose R2 against the affine map it extends", mm[0] >= am[0] - 1e-3)
    check("E4 a wider pool (k=512) does not lose validation R2 against k=256", pools[512][1] >= pools[256][1] - 1e-3)
    check("E5 test false rejects stay within 2 points of the 5% calibration target",
          abs(np.mean([r[3] for r in rows]) - 0.05) <= 0.02)
    check("E5 the gate separates vectors from other text (mean AUC >= 0.9)", auc_mean["other text"] >= 0.9)
    check("E5 the gate catches a full-strength steering map (mean false accept <= 10%)", fa_mean["steer 1.0"] <= 0.10)
    print(f"\n{sum(ok for _, ok in CHECKS)}/{len(CHECKS)} checks hold; {time.time() - t0:.0f} s")


if __name__ == "__main__":
    main()
