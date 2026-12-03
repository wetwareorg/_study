"""Entropy and spectral scaling of agent communication graphs (WET-153).

numpy only. Run: python3 scaling.py
Builds LPS Ramanujan graphs (Cayley graphs of PSL/PGL(2, q)), random regular
graphs (Friedman's permutation model), the static exponential graph and
ring / star / binary tree / complete baselines, then prints and checks:
  dbar    mean degree 2m/n (messages per agent per round)
  lam     largest non-trivial |adjacency eigenvalue| (regular graphs; bipartite: excluding -d)
  ram     the Ramanujan bound 2 sqrt(d-1)
  t_rel   relaxation time 2 / (1 - nu_2) of the lazy walk (I + D^-1 A) / 2
  cutoff  d/(d-2) log_{d-1} n, the SRW cutoff on non-bipartite Ramanujan graphs
  diam    diameter (BFS)
  kirch   tr(L^+) / n, the noise amplification of noisy consensus
  H_deg   Shannon entropy of d_i / 2m (structural information, bits)
  S_vn    von Neumann entropy of L / tr L (bits)
  h_rw    entropy rate of the simple random walk, sum (d_i/2m) log2 d_i
  h_top   topological entropy of the non-backtracking shift, log2 (d-1)
"""
import itertools
import math
from collections import deque

import numpy as np

LOG2E = math.log2(math.e)


# ---------- graphs as adjacency lists ----------

def ring(n):
    return [[(i - 1) % n, (i + 1) % n] for i in range(n)]


def star(n):
    adj = [[] for _ in range(n)]
    for i in range(1, n):
        adj[0].append(i)
        adj[i].append(0)
    return adj


def binary_tree(n):
    adj = [[] for _ in range(n)]
    for i in range(1, n):
        p = (i - 1) // 2
        adj[i].append(p)
        adj[p].append(i)
    return adj


def complete(n):
    return [[j for j in range(n) if j != i] for i in range(n)]


def exponential(n):
    """Undirected static exponential graph: i ~ i +- 2^k (Ying et al. 2021)."""
    adj = [set() for _ in range(n)]
    k = 1
    while k < n:
        for i in range(n):
            j = (i + k) % n
            if j != i:
                adj[i].add(j)
                adj[j].add(i)
        k *= 2
    return [sorted(s) for s in adj]


def random_regular(n, d, seed):
    """Friedman's model: union of d/2 uniform permutations and their inverses."""
    assert d % 2 == 0
    rng = np.random.default_rng(seed)
    adj = [[] for _ in range(n)]
    for _ in range(d // 2):
        p = rng.permutation(n)
        for i in range(n):
            adj[i].append(int(p[i]))
            adj[int(p[i])].append(i)
    return adj  # multigraph: loops / multi-edges kept, still d-regular


def lps(p, q):
    """Lubotzky-Phillips-Sarnak X^{p,q}: Cayley graph of PSL(2,q) or PGL(2,q).

    p, q distinct primes = 1 mod 4. Generators: the p+1 integer quaternions
    a0^2+a1^2+a2^2+a3^2 = p with a0 > 0 odd and a1, a2, a3 even, mapped to
    [[a0 + i a1, a2 + i a3], [-a2 + i a3, a0 - i a1]] mod q with i^2 = -1.
    """
    assert p % 4 == 1 and q % 4 == 1 and p != q
    i = next(x for x in range(q) if (x * x + 1) % q == 0)
    r = int(math.isqrt(p))
    gens = []
    for a in itertools.product(range(-r, r + 1), repeat=4):
        if sum(x * x for x in a) == p and a[0] > 0 and a[0] % 2 == 1 \
                and all(x % 2 == 0 for x in a[1:]):
            a0, a1, a2, a3 = a
            gens.append(((a0 + i * a1) % q, (a2 + i * a3) % q,
                         (-a2 + i * a3) % q, (a0 - i * a1) % q))
    assert len(gens) == p + 1

    def norm(m):  # projective class: scale so the first non-zero entry is 1
        s = next(x for x in m if x)
        inv = pow(s, q - 2, q)
        return tuple(x * inv % q for x in m)

    def mul(x, y):
        a, b, c, d = x
        e, f, g, h = y
        return norm(((a * e + b * g) % q, (a * f + b * h) % q,
                     (c * e + d * g) % q, (c * f + d * h) % q))

    gens = [norm(g) for g in gens]
    start = (1, 0, 0, 1)
    index = {start: 0}
    order = [start]
    queue = deque([start])
    while queue:
        x = queue.popleft()
        for g in gens:
            y = mul(x, g)
            if y not in index:
                index[y] = len(order)
                order.append(y)
                queue.append(y)
    adj = [[index[mul(x, g)] for g in gens] for x in order]
    legendre = pow(p, (q - 1) // 2, q)
    return adj, legendre == q - 1  # bipartite iff (p/q) = -1


# ---------- measures ----------

def matrix(adj):
    n = len(adj)
    a = np.zeros((n, n))
    for u, vs in enumerate(adj):
        for v in vs:
            a[u, v] += 1
    return a


def diameter(adj):
    best = 0
    for s in range(len(adj)):
        dist = {s: 0}
        q = deque([s])
        while q:
            u = q.popleft()
            for v in adj[u]:
                if v not in dist:
                    dist[v] = dist[u] + 1
                    q.append(v)
        assert len(dist) == len(adj), "disconnected"
        best = max(best, max(dist.values()))
    return best


def shannon(p):
    p = p[p > 1e-15]
    return float(-(p * np.log2(p)).sum())


def measures(name, adj, bipartite=False, diam=True):
    a = matrix(adj)
    n = len(adj)
    deg = a.sum(1)
    two_m = deg.sum()
    dmax = deg.max()
    regular = np.allclose(deg, dmax)
    lam = ram = cutoff = h_top = float("nan")
    if regular:
        ev = np.linalg.eigvalsh(a)  # ascending
        nontriv = ev[1:-1] if bipartite else ev[:-1]
        lam = float(np.abs(nontriv).max())
        ram = 2 * math.sqrt(dmax - 1)
        if dmax > 2:
            # Ihara-Bass: rho(non-backtracking B) = d - 1
            h_top = math.log2(dmax - 1)
            # Lubetzky-Peres: SRW cutoff on non-bipartite Ramanujan graphs
            cutoff = dmax / (dmax - 2) * math.log(n) / math.log(dmax - 1)
    # walk spectrum: N = D^-1/2 A D^-1/2 is similar to P = D^-1 A
    s_ = 1 / np.sqrt(deg)
    nu = np.linalg.eigvalsh(s_[:, None] * a * s_[None, :])
    nu2 = float(nu[-2])
    t_rel = 2 / (1 - nu2)  # relaxation time of the lazy walk (I + P) / 2
    lap = np.diag(deg) - a
    mu = np.linalg.eigvalsh(lap)
    kirch = float((1 / mu[1:]).sum() / n)  # tr(L^+) / n
    mu_pos = np.clip(mu, 0, None)
    mu_sum = float(mu_pos.sum())
    return dict(
        name=name, n=n, m=int(two_m // 2), d=int(dmax),
        dbar=float(two_m / n), lam=lam, ram=ram, nu2=nu2, t_rel=t_rel,
        cutoff=cutoff, kirch=kirch,
        diam=diameter(adj) if diam else 1,
        H_deg=shannon(deg / two_m),
        S_vn=shannon(mu_pos / mu_sum) if mu_sum > 0 else 0.0,
        h_rw=float((deg / two_m * np.log2(deg)).sum()), h_top=h_top,
        log2n=math.log2(n),
    )


def show(rows):
    cols = ["name", "n", "m", "dbar", "lam", "ram", "t_rel", "cutoff",
            "diam", "kirch", "log2n", "H_deg", "S_vn", "h_rw", "h_top"]
    print("| " + " | ".join(cols) + " |")
    print("|" + "---|" * len(cols))
    for r in rows:
        cells = []
        for c in cols:
            v = r[c]
            cells.append("-" if isinstance(v, float) and math.isnan(v)
                         else f"{v:.3f}" if isinstance(v, float) else str(v))
        print("| " + " | ".join(cells) + " |")


def main():
    rows = []
    # LPS Ramanujan graphs (modern algebra template)
    for p, q in [(13, 5), (5, 13), (17, 13), (13, 17)]:
        adj, bip = lps(p, q)
        rows.append(measures(f"LPS({p},{q}){' bip' if bip else ''}", adj, bip))
        r = rows[-1]
        assert r["d"] == p + 1 and r["lam"] <= r["ram"] + 1e-9, r  # Ramanujan
    # Random regular, d = 6, growing n (Friedman: lam <= 2 sqrt(d-1) + eps whp)
    for n in [128, 256, 512, 1024, 2048]:
        rows.append(measures(f"rand6({n})", random_regular(n, 6, seed=n)))
    for n in [128, 1024]:
        rows.append(measures(f"exp({n})", exponential(n)))
    for n in [128, 1024]:
        rows.append(measures(f"ring({n})", ring(n), bipartite=True))
        rows.append(measures(f"tree({n})", binary_tree(n), bipartite=True))
        rows.append(measures(f"star({n})", star(n), bipartite=True))
        rows.append(measures(f"K({n})", complete(n), diam=False))  # diameter 1
    show(rows)

    for r in rows:
        # Liu-Fu-Wang-Zhou: 0 <= H_deg - S_vn <= log2 e for every graph
        gap = r["H_deg"] - r["S_vn"]
        assert -1e-9 <= gap <= LOG2E + 1e-9, (r["name"], gap)
        # S_vn <= log2(n-1) (Passerini-Severini)
        assert r["S_vn"] <= math.log2(r["n"] - 1) + 1e-9, r["name"]
    # Random 6-regular: near-Ramanujan at every n (Friedman / Huang-McKenzie-Yau)
    for r in rows:
        if r["name"].startswith("rand6"):
            assert r["lam"] <= r["ram"] * 1.1, r
    # Diameter of an expander grows like log_{d-1} n; a ring's grows like n / 2
    rr = [r for r in rows if r["name"].startswith("rand6")]
    for r in rr:
        assert r["diam"] <= 3 * math.log(r["n"]) / math.log(r["d"] - 1), r
    # Ramanujan / near-Ramanujan d-regular graphs: tr(L^+)/n ~ 1/d
    for r in rows:
        if r["name"].startswith(("LPS", "rand6")):
            assert 0.8 <= r["kirch"] * r["dbar"] <= 1.3, r
    # Messages to mix on a d-regular Ramanujan graph:
    # (n d / 2) * d/(d-2) log_{d-1} n = n ln n * f(d) / 2, f(d) = d^2 / ((d-2) ln(d-1))
    print("\n| d | f(d) = d^2 / ((d-2) ln(d-1)) |\n|---|---|")
    f = {d: d * d / ((d - 2) * math.log(d - 1)) for d in range(3, 17)}
    for d, v in f.items():
        print(f"| {d} | {v:.3f} |")
    assert min(f, key=f.get) == 7
    print("\nall checks passed")


if __name__ == "__main__":
    main()
