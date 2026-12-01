"""Wire bytes of the E6 arms (latent3.py): the text each arm sends vs one float16 vector.

Same corpus and positions as latent3.py (300 chunks, p in range(24, 95, 4), W = 4), over all chunks.
Needs pyarrow only: run with ../.venv-a2a/bin/python wire.py > wire.txt
"""
import io, statistics as st, urllib.request
import pyarrow.parquet as pq

WIKI = "https://huggingface.co/datasets/Salesforce/wikitext/resolve/b08601e04326c79dfdd32d625aee71d232d685c3/wikitext-103-raw-v1/test-00000-of-00001.parquet"
D = {"gpt2": 768, "pythia": 768, "smol": 576, "qwen": 896}  # hidden widths, latent.py MODELS


def corpus(n=300, k=96):  # copy of latent.corpus(); importing latent pulls in torch
    lines = pq.read_table(io.BytesIO(urllib.request.urlopen(WIKI).read())).column("text").to_pylist()
    text = " ".join(l.strip() for l in lines if l.strip() and not l.strip().startswith("="))
    for a, b in [(" @-@ ", "-"), (" @,@ ", ","), (" @.@ ", "."), (" ,", ","), (" .", "."), (" ;", ";"),
                 (" :", ":"), (" 's", "'s"), ("( ", "("), (" )", ")"), (" n't", "n't")]:
        text = text.replace(a, b)
    w = text.split()
    return [w[i * k:(i + 1) * k] for i in range(n)]


chunks = corpus()
full = [len(" ".join(c[: p + 1]).encode()) for c in chunks for p in range(24, 95, 4)]
win = [len(" ".join(c[p - 3: p + 1]).encode()) for c in chunks for p in range(24, 95, 4)]
vec = {m: 2 * d for m, d in D.items()}
print(f"positions {len(full)} (300 chunks x 18)")
print(f"text-only arm, last 4 words: mean {st.mean(win):.0f} B")
print(f"oracle arm, words 0..p: mean {st.mean(full):.0f} B, median {st.median(full):.0f} B, max {max(full)} B")
print("one float16 vector: " + ", ".join(f"{m} {b} B" for m, b in vec.items()))
assert max(full) < min(vec.values()), "the full-context text no longer fits under one vector"
