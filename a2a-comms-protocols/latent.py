"""Measure the two latent A2A channels of a2a-comms-protocols.md on small open models (CPU).

  E0  capacity   bits in a token vs a hidden vector; branch entropy a committed token discards
  E1  internal   Coconut-style feedback: next-step distribution after feeding back the argmax token,
                 the soft (expected) embedding, or the raw last hidden state, against the
                 breadth-first mixture over the top-K branches
  E2  external   SwaT-style maps between vector spaces of four model families: direct ridge maps
                 (n(n-1) of them), a shared GCCA pool (2n maps), a model hub, joining a new agent
                 to the pool, and multi-hop relay decay

Corpus: WikiText-103 test split (detokenized). Run: python latent.py > latent.txt
"""

import io, math, os, re, sys, time, urllib.request
import warnings

os.environ.setdefault("HF_HUB_DISABLE_PROGRESS_BARS", "1")
os.environ.setdefault("TRANSFORMERS_VERBOSITY", "error")
warnings.filterwarnings("ignore")
import numpy as np
import pyarrow.parquet as pq
import torch
from transformers import AutoModelForCausalLM, AutoTokenizer

torch.manual_seed(0)
torch.set_grad_enabled(False)
RNG = np.random.default_rng(0)
MODELS = {  # four families, four tokenizers
    "gpt2": "openai-community/gpt2",
    "pythia": "EleutherAI/pythia-160m",
    "smol": "HuggingFaceTB/SmolLM2-135M",
    "qwen": "Qwen/Qwen2.5-0.5B",
}
WIKI = "https://huggingface.co/datasets/Salesforce/wikitext/resolve/main/wikitext-103-raw-v1/test-00000-of-00001.parquet"
CHUNK_WORDS, N_CHUNKS = 96, int(sys.argv[1]) if len(sys.argv) > 1 else 520
TRAIN, VAL = 0.7, 0.1
CHECKS = []


def check(name, ok):
    CHECKS.append((name, bool(ok)))
    print(f"  ({'✓' if ok else '✗'}) {name}")


def corpus():
    raw = urllib.request.urlopen(WIKI).read()
    lines = pq.read_table(io.BytesIO(raw)).column("text").to_pylist()
    text = " ".join(l.strip() for l in lines if l.strip() and not l.strip().startswith("="))
    for a, b in [(" @-@ ", "-"), (" @,@ ", ","), (" @.@ ", "."), (" ,", ","), (" .", "."), (" ;", ";"),
                 (" :", ":"), (" 's", "'s"), ("( ", "("), (" )", ")"), (" n't", "n't")]:
        text = text.replace(a, b)
    words = text.split()
    return [" ".join(words[i * CHUNK_WORDS:(i + 1) * CHUNK_WORDS]) for i in range(N_CHUNKS)]


def load(name):
    tok = AutoTokenizer.from_pretrained(MODELS[name])
    model = AutoModelForCausalLM.from_pretrained(MODELS[name], dtype=torch.float32).eval()
    return tok, model


def word_states(tok, model, chunks):
    """Hidden state at the last token of every whitespace word (character-span alignment, SwaT §3.2)."""
    L = model.config.num_hidden_layers
    mid, last, ent, top1, nxt = [], [], [], [], []
    for c in chunks:
        enc = tok(c, return_offsets_mapping=True, return_tensors="pt")
        offs = enc.pop("offset_mapping")[0].tolist()
        out = model(**enc, output_hidden_states=True)
        hs = out.hidden_states
        starts = np.array([s for s, _ in offs])
        lp = torch.log_softmax(out.logits[0], -1)
        H = -(lp.exp() * lp).sum(-1) / math.log(2)
        for m in re.finditer(r"\S+", c):
            t = int(np.nonzero(starts < m.end())[0].max())
            mid.append(hs[L // 2][0, t].numpy())
            last.append(hs[-1][0, t].numpy())
            ent.append(float(H[t]))
            top1.append(float(lp[t].max().exp()))
            if len(nxt) < 50:
                nxt.append(out.logits[0, t].numpy())
    return np.array(mid), np.array(last), np.array(ent), np.array(top1), np.array(nxt)


def lm_head(model):
    return model.get_output_embeddings().weight.detach().numpy()


# ---------- E0 capacity ----------
def e0(name, tok, model, last, ent, top1):
    d, V = last.shape[1], model.config.vocab_size
    C = np.cov(last.T)
    lam = np.clip(np.linalg.eigvalsh(C), 0, None)
    pr = lam.sum() ** 2 / (lam ** 2).sum()

    def cap(noise):  # C = 1/2 log2 det(I + N^-1/2 Sigma N^-1/2), N diagonal per-dimension noise
        s = 1 / np.sqrt(noise)
        return 0.5 * np.log2(1 + np.clip(np.linalg.eigvalsh(C * s[:, None] * s[None, :]), 0, None)).sum()

    q16 = last.astype(np.float16).astype(np.float64) - last  # measured fp16 rounding error
    cap16 = cap(np.maximum(q16.var(0), 1e-30))
    cap8 = cap((last.std(0) * 8 / 255) ** 2 / 12)  # int8 per dimension over +-4 sigma
    H, p1 = ent.mean(), top1.mean()
    print(f"  {name:7s} d={d:4d} |V|={V:6d} log2|V|={math.log2(V):5.2f}  PR={pr:6.1f}  "
          f"C_fp16={cap16:7.0f} b  C_int8={cap8:6.0f} b  H(next)={H:4.2f} b  p_top1={p1:.2f}")
    return dict(d=d, V=V, pr=pr, cap16=cap16, cap8=cap8, H=H)


# ---------- E1 internal ----------
def e1(name, tok, model, chunks, n_pos=240, K=16, prefix=40):
    E = model.get_input_embeddings().weight
    enorm = E.norm(dim=-1).mean()
    rows = []
    idx = RNG.choice(len(chunks), n_pos, replace=True)
    for ci in idx:
        ids = tok(chunks[ci], return_tensors="pt").input_ids[0]
        if len(ids) < prefix + 2:
            continue
        s = int(RNG.integers(0, len(ids) - prefix - 1))
        pre = ids[s:s + prefix]
        out = model(pre[None], output_hidden_states=True, use_cache=True)
        h = out.hidden_states[-1][0, -1]
        p = torch.softmax(out.logits[0, -1], -1)
        pk, ik = p.topk(K)
        w = pk / pk.sum()
        cands = torch.stack([E[i] for i in ik] + [E[ik[0]], (w[:, None] * E[ik]).sum(0), h, h * enorm / h.norm()])
        cache = out.past_key_values
        cache.batch_repeat_interleave(len(cands))
        q = torch.softmax(model(inputs_embeds=cands[:, None], past_key_values=cache).logits[:, -1], -1)
        ref = (w[:, None] * q[:K]).sum(0)
        kl = lambda r: float((ref * (torch.log2(ref.clamp_min(1e-30)) - torch.log2(r.clamp_min(1e-30)))).sum())
        H = float(-(p * torch.log2(p.clamp_min(1e-30))).sum())
        rows.append((H, kl(q[K]), kl(q[K + 1]), kl(q[K + 2]), kl(q[K + 3]),
                     int(q[K].argmax() == ref.argmax()), int(q[K + 1].argmax() == ref.argmax()),
                     int(q[K + 2].argmax() == ref.argmax()), float(pk.sum())))
    r = np.array(rows)
    med = np.median(r[:, 0])
    print(f"  {name:7s} n={len(r)}  topK mass={r[:, 8].mean():.2f}   KL(BFS||mode) bits   "
          f"[argmax  soft  raw-h  raw-h-rescaled]   top1 agree [argmax soft raw-h]")
    for lab, m in [("all", r[:, 0] >= 0), ("H<med", r[:, 0] < med), ("H>=med", r[:, 0] >= med)]:
        s = r[m]
        print(f"    {lab:6s} H={s[:, 0].mean():4.2f}  KL = {s[:, 1].mean():5.3f} {s[:, 2].mean():5.3f} "
              f"{s[:, 3].mean():6.3f} {s[:, 4].mean():6.3f}   agree = {s[:, 5].mean():.2f} {s[:, 6].mean():.2f} {s[:, 7].mean():.2f}")
    hi = r[r[:, 0] >= med]
    return dict(kl_arg=r[:, 1].mean(), kl_soft=r[:, 2].mean(), kl_raw=r[:, 3].mean(), kl_rawn=r[:, 4].mean(),
                kl_arg_hi=hi[:, 1].mean(), kl_soft_hi=hi[:, 2].mean(),
                kl_arg_lo=r[r[:, 0] < med][:, 1].mean())


# ---------- E2 external ----------
def ridge(X, Y, lam):
    mx, my = X.mean(0), Y.mean(0)
    Xc, Yc = X - mx, Y - my
    W = np.linalg.solve(Xc.T @ Xc + lam * len(X) * np.eye(X.shape[1]), Xc.T @ Yc)
    return lambda Z: (Z - mx) @ W + my


def fit(X, Y, tr, va):
    best = None
    for lam in [1e-4, 1e-3, 1e-2, 1e-1, 1.0]:
        f = ridge(X[tr], Y[tr], lam * (X[tr].var(0).sum()) / X.shape[1])
        e = ((f(X[va]) - Y[va]) ** 2).sum()
        if best is None or e < best[0]:
            best = (e, lam)
    return ridge(X[tr], Y[tr], best[1] * (X[tr].var(0).sum()) / X.shape[1])


def r2(Yh, Y):
    """R2 averaged over the receiver's dimensions with equal weight, so a few massive-activation
    dimensions cannot dominate."""
    return float(np.mean(1 - ((Yh - Y) ** 2).sum(0) / ((Y - Y.mean(0)) ** 2).sum(0)))


def retrieval(Yh, Y, n=1000):
    i = RNG.choice(len(Y), min(n, len(Y)), replace=False)
    mu, sd = Y.mean(0), Y.std(0) + 1e-6
    A, B = (Yh[i] - mu) / sd, (Y[i] - mu) / sd
    A = A / np.linalg.norm(A, axis=1, keepdims=True)
    B = B / np.linalg.norm(B, axis=1, keepdims=True)
    return float(((A @ B.T).argmax(1) == np.arange(len(i))).mean())


def retention(Yh, Y, head):
    """Receiver's next-token prediction from the mapped state vs from its own state."""
    head = torch.as_tensor(head)
    agree, kl = 0.0, 0.0
    for i in range(0, len(Y), 256):
        a = torch.as_tensor(Yh[i:i + 256], dtype=torch.float32) @ head.T
        b = torch.as_tensor(Y[i:i + 256], dtype=torch.float32) @ head.T
        agree += float((a.argmax(-1) == b.argmax(-1)).sum())
        pb = torch.log_softmax(b, -1)
        kl += float((pb.exp() * (pb - torch.log_softmax(a, -1))).sum() / math.log(2))
    return agree / len(Y), kl / len(Y)


def gcca(Zs, k):
    """MAXVAR generalized CCA: shared coordinates G (N x k) from whitened views."""
    G = np.linalg.svd(np.concatenate(Zs, 1), full_matrices=False)[0][:, :k]
    return G * math.sqrt(len(G))


def whiten(X, tr, r=256):
    mu = X[tr].mean(0)
    U, S, Vt = np.linalg.svd(X[tr] - mu, full_matrices=False)
    P = Vt[:r].T / (S[:r] / math.sqrt(len(tr)))
    return lambda Z: (Z - mu) @ P


def main():
    t0 = time.time()
    chunks = corpus()
    print(f"corpus: {len(chunks)} chunks x {CHUNK_WORDS} words of WikiText-103 test")
    S, heads, info = {}, {}, {}
    print("\nE0 capacity (last layer, word-final states)")
    E1 = {}
    for name in MODELS:
        tok, model = load(name)
        mid, last, ent, top1, nxt = word_states(tok, model, chunks)
        head = lm_head(model)
        assert np.allclose(last[:50] @ head.T, nxt, atol=1e-3 * np.abs(nxt).max()), name
        S[name], heads[name] = (mid, last), head
        info[name] = e0(name, tok, model, last, ent, top1)
        E1[name] = (tok, model)
    N = len(S["gpt2"][0])
    assert all(len(S[m][0]) == N for m in S)
    assert N == len(chunks) * CHUNK_WORDS
    # split by chunk, not by word: words of one chunk share context and would leak across splits
    cp = RNG.permutation(len(chunks))
    tr, va, te = (np.concatenate([np.arange(c * CHUNK_WORDS, (c + 1) * CHUNK_WORDS) for c in part])
                  for part in np.split(cp, [round(TRAIN * len(chunks)), round((TRAIN + VAL) * len(chunks))]))
    print(f"  words N={N}: train {len(tr)}, val {len(va)}, test {len(te)} (split by chunk)")
    check("a hidden vector carries >= 100x the bits of one token at fp16 (Gaussian-channel estimate)",
          all(v["cap16"] >= 100 * math.log2(v["V"]) for v in info.values()))
    check("a committed token discards >= 2 bits of branch entropy on average",
          all(v["H"] >= 2 for v in info.values()))

    print("\nE1 internal: next step after feeding back one input vector (prefix 40 tokens, K=16 branches)")
    r1 = {}
    for name, (tok, model) in E1.items():
        r1[name] = e1(name, tok, model, chunks)
    del E1
    check("soft (expected) embedding is closer to the BFS mixture than the argmax token in every model",
          all(v["kl_soft"] < v["kl_arg"] for v in r1.values()))
    check("committing costs more when the model is uncertain (KL argmax, H>=median > H<median)",
          all(v["kl_arg_hi"] > v["kl_arg_lo"] for v in r1.values()))
    check("raw last hidden state fed back untrained is worse than the argmax token in every model "
          "(Coconut needs its curriculum)", all(v["kl_raw"] > v["kl_arg"] for v in r1.values()))

    names = list(MODELS)
    for layer, li in [("mid", 0), ("last", 1)]:
        print(f"\nE2 external, {layer} layer: direct ridge maps A -> B (test split)")
        print("    A -> B          R2    retr@1k" + ("   next-tok agree   KL bits" if li else ""))
        maps, direct = {}, {}
        for a in names:
            for b in names:
                if a == b:
                    continue
                f = fit(S[a][li], S[b][li], tr, va)
                maps[a, b] = f
                Yh, Y = f(S[a][li][te]), S[b][li][te]
                row = [r2(Yh, Y), retrieval(Yh, Y)]
                if li:
                    row += list(retention(Yh, Y, heads[b]))
                direct[a, b] = row
                print(f"    {a:6s} -> {b:6s}  {row[0]:.3f}  {row[1]:.3f}" +
                      (f"   {row[2]:.3f}           {row[3]:.2f}" if li else ""))
        if li:
            base = {b: retention(np.repeat(S[b][1][tr].mean(0, keepdims=True), len(te), 0), S[b][1][te], heads[b])
                    for b in names}
            print("    mean-state baseline agree: " + "  ".join(f"{b} {v[0]:.3f}" for b, v in base.items()))
        dmean = np.mean([v[0] for v in direct.values()])

        Wh = {m: whiten(S[m][li], tr) for m in names}
        Z = {m: Wh[m](S[m][li]) for m in names}
        print(f"  pool: GCCA over whitened views (r=256), 2n = {2 * len(names)} maps vs n(n-1) = {len(names) * (len(names) - 1)}")
        pool = {}
        for k in [64, 128, 256]:
            G = gcca([Z[m][tr] for m in names], k)
            Gall = np.zeros((N, k)); Gall[tr] = G
            enc = {m: ridge(S[m][li][tr], G, 1e-3 * S[m][li][tr].var(0).sum() / S[m][li].shape[1]) for m in names}
            dec = {m: ridge(G, S[m][li][tr], 1e-3) for m in names}
            vals, vv = [], []
            for a in names:
                for b in names:
                    if a != b:
                        vals.append(r2(dec[b](enc[a](S[a][li][te])), S[b][li][te]))
                        vv.append(r2(dec[b](enc[a](S[a][li][va])), S[b][li][va]))
            pool[k] = (np.mean(vals), enc, dec, np.mean(vv))
            print(f"    k={k:3d}  mean R2 via pool {np.mean(vals):.3f}   (direct mean {dmean:.3f}; val {np.mean(vv):.3f})")
        kb = max(pool, key=lambda k: pool[k][3])  # pool width chosen on validation, not test
        _, enc, dec, _ = pool[kb]
        hub = "qwen"
        hv = [r2(maps[hub, b](maps[a, hub](S[a][li][te])), S[b][li][te]) for a in names for b in names
              if a != b and hub not in (a, b)]
        dv = [direct[a, b][0] for a in names for b in names if a != b and hub not in (a, b)]
        print(f"    hub = {hub} space: mean R2 A->{hub}->B {np.mean(hv):.3f} vs direct {np.mean(dv):.3f} (same 6 pairs)")
        if li:
            pr = [retention(dec[b](enc[a](S[a][1][te])), S[b][1][te], heads[b])[0] for a in names for b in names if a != b]
            dr = [direct[a, b][2] for a in names for b in names if a != b]
            print(f"    next-token agree: pool k={kb} {np.mean(pr):.3f} vs direct {np.mean(dr):.3f}")
            last_pool = (np.mean(pr), np.mean(dr))

        # join: build the pool from three agents, then fit only the fourth's encoder/decoder
        new = "smol"
        old = [m for m in names if m != new]
        G3 = gcca([Z[m][tr] for m in old], kb)
        e3 = {m: ridge(S[m][li][tr], G3, 1e-3 * S[m][li][tr].var(0).sum() / S[m][li].shape[1]) for m in names}
        d3 = {m: ridge(G3, S[m][li][tr], 1e-3) for m in names}
        jv = [r2(d3[b](e3[a](S[a][li][te])), S[b][li][te]) for a, b in [(new, o) for o in old] + [(o, new) for o in old]]
        fv = [r2(dec[b](enc[a](S[a][li][te])), S[b][li][te]) for a, b in [(new, o) for o in old] + [(o, new) for o in old]]
        print(f"    join: {new} added to a 3-agent pool with 2 new maps: mean R2 {np.mean(jv):.3f} "
              f"(pool trained with {new}: {np.mean(fv):.3f})")

        # relay: around the ring gpt2 -> pythia -> smol -> qwen -> gpt2 -> ...
        ring = ["gpt2", "pythia", "smol", "qwen"]
        X = S["gpt2"][li][te]
        Xp = X
        dr2, pr2 = [], []
        for hop in range(1, 9):
            a, b = ring[(hop - 1) % 4], ring[hop % 4]
            X = maps[a, b](X)
            Xp = dec[b](enc[a](Xp))
            Y = S[b][li][te]
            dr2.append(r2(X, Y)); pr2.append(r2(Xp, Y))
        one = [1.0 if ring[h % 4] == "gpt2" else direct["gpt2", ring[h % 4]][0] for h in range(1, 9)]
        print("    relay around gpt2 -> pythia -> smol -> qwen -> gpt2 ..., R2 at each hop")
        print("      one map from gpt2: " + " ".join(f"{v:.3f}" for v in one))
        print("      direct relay     : " + " ".join(f"{v:.3f}" for v in dr2))
        print("      pool relay       : " + " ".join(f"{v:.3f}" for v in pr2))
        if li == 0:
            mid_res = dict(dmean=dmean, pool=pool[kb][0], hub=np.mean(hv), hubd=np.mean(dv), join=np.mean(jv),
                           full=np.mean(fv), dr2=dr2, pr2=pr2, direct=direct)
        else:
            last_res = dict(dmean=dmean, pool=pool[kb][0], hub=np.mean(hv), hubd=np.mean(dv), join=np.mean(jv),
                            full=np.mean(fv), dr2=dr2, pr2=pr2, base=base, direct=direct)

    print("\nchecks")
    for res, lab in [(mid_res, "mid"), (last_res, "last")]:
        check(f"[{lab}] every direct map explains > 0 of the receiver's variance (R2 > 0, all 12 pairs)",
              all(v[0] > 0 for v in res["direct"].values()))
        check(f"[{lab}] a pool (2n maps) keeps >= 80% of the direct maps' mean R2",
              res["pool"] >= 0.8 * res["dmean"])
        check(f"[{lab}] joining a new agent to a frozen pool keeps >= 90% of the jointly trained pool's R2",
              res["join"] >= 0.9 * res["full"])
        check(f"[{lab}] relay decays: back in gpt2 space, R2 after 8 hops < after 4 hops < 1",
              res["dr2"][7] < res["dr2"][3] < 1)
        check(f"[{lab}] pool relay keeps more than direct relay after 8 hops", res["pr2"][7] > res["dr2"][7])
    check("[last] mapped states beat the mean-state baseline on next-token agreement for every pair",
          all(v[2] > last_res["base"][b][0] for (a, b), v in last_res["direct"].items()))
    print(f"\n{sum(ok for _, ok in CHECKS)}/{len(CHECKS)} checks hold; {time.time() - t0:.0f} s")


if __name__ == "__main__":
    main()
