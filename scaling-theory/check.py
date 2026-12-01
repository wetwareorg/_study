"""Checks for scaling-theory.md (WET-157). Standard library only.

1. Every figure the note quotes from a sibling note is found verbatim there.
2. Each key figure, as written in the note, is still in the note (FIGURES).
3. The derived numbers (Conway's 99-graph, the d-optimum) are recomputed and must appear in the note.
"""
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GSL = "graph-scaling-laws/graph-scaling-laws.md"
SCORE = "graph-scaling-laws/swarm/score.md"
A2A = "a2a-comms-protocols/a2a-comms-protocols.md"
LATENT = "a2a-comms-protocols/latent-a2a.md"
PONY = "ponytail-non-verbose-programming/ponytail-non-verbose-programming.md"
PT = "ramon-casares/problem-theory.md"
NOTE = "scaling-theory/scaling-theory.md"

# (as written in the note, source, as written in the source)
FIGURES = [
    ("the ring scores 9.56 of 10 bits at n = 1024", GSL, "The ring scores 9.56 of 10 bits at n = 1024"),
    ("spread 1,102 vs 0.3", GSL, "spread 1,102 vs 0.3"),
    ("423 edges vs 140", GSL, "423 edges left on K64 vs 140"),
    ("ρ = −0.68 vs 0.59", GSL, "(ρ = −0.68 vs 0.59)"),
    ("T3c ρ = 0.97", GSL, "T3c ρ = 0.97"),
    ("2.6× too low", GSL, "×2.6 too low"),
    ("ρ = 0.46 (T3d)", GSL, "tr(L⁺)/n alone gives ρ = 0.46 (T3d)"),
    ("ρ = −0.21", GSL, "the raw gap alone gives ρ = −0.21"),
    ("about 69% of random regular graphs", GSL, "about 69% of random d-regular graphs"),
    ("6–8 for llama", GSL, "llama 6–8"),
    ("d = 16–20", GSL, "ministral 16–20"),
    ("ministral 0.89, gemma-4b 0.51, llama 0.25, gemma-12b 0.16", GSL, "ministral 0.89, gemma-4b 0.51, llama 0.25, gemma-12b 0.16"),
    ("(1,800× $)", GSL, "1,800× $"),
    ("18 of 93 runs", GSL, "18/93 runs reach every agent"),
    ("only 79 of 315 runs were within 3×", GSL, "T6a 79/315 within 3× (median ×5.7)"),
    ("rand:16 in 4 rounds and complete:16 in 1 (base never), at 36× $", GSL, "rand:16 floods in 4 rounds and complete:16 in 1 (base never), at 36× $"),
    ("about 1,600× a gemma call", GSL, "costs about 1,600× a gemma call"),
    ("30–1,800× a gemma run", GSL, "any ladder costs 30–1,800× a gemma run"),
    ("at 0.24–0.34× calls", GSL, "calls 0.24–0.34×"),
    ("$ 0.31–0.53×", GSL, "$ 0.31–0.53×"),
    ("rand:64:6 0.90× (163 unchanged-input skips)", GSL, "rand:64:6 $ 0.90× (163 unchanged-input skips)"),
    ("1.6% of agents vs 48%", GSL, "48% of agents at the max"),
    ("1.6% of agents vs 48%", GSL, "ended at 1.6%"),
    ("ko:1000: 0.964 → 0.514", GSL, "| ko:1000 | 0.964 | 0.909 | 0.865 | 0.828 | 0.713 | 0.514 |"),
    ("Membership degree is 64 (128 squads per agent) at q = 2", GSL, "membership degree is 64 (128 squads per agent) at q = 2"),
    ("at most 15.6–17.2 bits", A2A, "15.6–17.2 bits per token"),
    ("6,600–10,400", A2A, "6,600–10,400 bits per fp16 vector"),
    ("(40 vs 380 for 20 agents)", A2A, "for a fleet of 20 it is 380 vs 38 vs 40"),
    ("7–8% loss of R²", A2A, "at 7–8% loss of R²"),
    ("R² falls from 1 to 0.43–0.57", A2A, "falls from 1 to 0.43–0.57 after one lap"),
    ("T2b ρ = 0.59", GSL, "T2b ρ = 0.59"),
    # v2: §0 and the metaheuristic
    ("evolution beats independent sampling by 5% or less on 12 of 15 task–method pairs", PT, "evolution beats independent sampling by 5% or less on 12 of 15 task–method pairs"),
    ("There is only one level of problem meta-ness", PT, "There is only one level of problem meta-ness"),
    ("A self-improving agent can find accepted solutions more often without expanding the tasks its verification interface can accept", PT, "A self-improving agent can find accepted solutions more often without expanding the tasks its verification interface can accept"),
    ("On the P0 tension", PT, "On the P0 tension: WET-157 P0 forbids"),
    ("Casares never uses the phrase \"hill climbing\"", PT, "Casares never uses the phrase \"hill climbing\""),
    ("25–66% of agents correct", GSL, "25–66% of agents correct"),
    # v2: P1, P5, P6 (vote probe)
    ("0/9 exact", GSL, "| rand:64:6, ring:64, star:64 | 0/9 | 0/9 | 0/18 | 0/18 |"),
    ("a wrong answer on complete:16 becomes the consensus in one round", GSL, "a wrong answer on complete:16 becomes the consensus in one round"),
    ("LLM wrong consensus on 2 of 6 runs", GSL, "| complete:16 | 3/3 (1 round) | 3/3 | 4/6 | 2/6 |"),
    ("on rand:64:6 cost 1.10× the calls and 1.7× the $ of the base run, and reached the answer 0/3 times", GSL, "on rand:64:6 cost 1.10× the calls and 1.7× the $ of the base run, and reached the answer 0/3 times"),
    ("Send counts (one-hot shares) and average them", GSL, "send the counts (one-hot shares) and average them"),
    ("Open-ended synthesis (free text merged by an LLM) is still untested", GSL, "Open-ended synthesis (free text merged by an LLM) is still untested."),
    # v2: P8 (H¹)
    ("(§7.4: 212, 22 and 860 dimensions)", GSL, "(§7.4: 212, 22 and 860 dimensions)"),
    ("ko:1000 has 2⁸⁶⁰ − 1 nontrivial covers", GSL, "ko:1000 has 2⁸⁶⁰ − 1 nontrivial covers"),
    ("within 2.6% of the edges", GSL, "(2.6%)"),
    ("the exact anchor (R4, P5) is what rules them out", GSL, "the exact anchor (R4) is what rules them out"),
    # v2: P9, P10, P11 (A2A)
    ("k = 1024 keeps 98% of direct R², against 93% at k = 256", A2A, "k = 1024 keeps 98% of direct R², against 93% at k = 256"),
    ("text only 0.207, text + latent 0.265, full-text oracle 0.336", A2A, "text only 0.207, text + latent 0.265, full-text oracle 0.336"),
    ("closes 45% of the gap to reading the whole chunk", A2A, "closes 45% of the gap to reading the whole chunk"),
    ("false accept 4.2%, AUC 0.989", A2A, "false accept 4.2%, AUC 0.989"),
    ("full steering 23%, AUC 0.91", A2A, "full steering 23%, AUC 0.91"),
    ("a consistency check, not a defence against maps", A2A, "The gate is a consistency check, not a defence against maps"),
    ("averages 342 B (at most 628 B), against 1,152–1,792 B for one float16 vector", PONY, "averages 342 B (at most 628 B). One float16 vector is 1,152–1,792 B"),
    ("roughly 200 words of context", PONY, "worth roughly 200 words of this corpus"),
    ("`relay_forbidden` when `hop_count > 0` or `origin_space` is not the sender's space", LATENT, "`relay_forbidden` (`hop_count > 0`, or `origin_space` is not the sender's space)"),
    ("refusal `stale_revision`", LATENT, "`stale_revision` (`state_rev` below the last accepted"),
    # v2: P13 (Ponytail)
    ("−53% code, −26% cost, and cheaper on 30 of 38 tasks", PONY, "−53% code, −26% cost, and cheaper on 30 of 38 tasks"),
    ("87/90 hidden checks passed, against 86/90 without the skill, on the 18 surgical tasks", PONY, "87/90 hidden checks passed, against 86/90 without the skill, on the 18 surgical tasks"),
    ("98% of the runs whose logic needs a test left one, against 68% without the skill", PONY, "98% of the runs whose logic needs a test left one, against 68% without the skill"),
    ("on the surgical hidden-check tasks Ponytail keeps 70% of the code and 99% of the cost", PONY, "On the surgical hidden-check tasks Ponytail keeps 70% of the code and 99% of the cost"),
]

# Figures from PR descriptions whose ledgers are not committed: checked to be in the note only.
PR_TEXT = [
    "1,767 tokens", "24,851 tokens", "reached the target on 5 of 5 seeds", "it on 3 of 5",
    "both ladders stay off the Pareto front (research#13)",
    "3.4–7.2× more inputs", "840–3,800 stale drops", "(ratio 1.00)",
]

CITED = [
    # P1
    (GSL, "on every regular graph it is log2 n − O(1), ring included"),
    (GSL, "The ring scores 9.56 of 10 bits at n = 1024 and still needs 10⁵ rounds to mix"),
    (GSL, "(ρ = −0.68 vs 0.59)"),
    (GSL, "On these families both are functions of the same spectrum"),
    (GSL, "the gemma-3-4b run on the vN-pruned graph never did (spread 1,102 vs 0.3)"),
    # P2
    (GSL, "**f has its minimum at d = 7**"),
    (GSL, "T5 best d: gemma-4b and gemma-12b 10 (n = 64, 256, 512), llama 6–8; ministral 16–20"),
    (GSL, "about 69% of random d-regular graphs are exactly Ramanujan"),
    # P3
    (GSL, "n ≲ 20: topology is irrelevant (log_{d−1} n < 2)"),
    (GSL, "n ≳ 10²: add the squad layer of §7.2 for auditing"),
    # P4
    (GSL, "T4 ρ: ministral 0.89, gemma-4b 0.51, llama 0.25, gemma-12b 0.16"),
    (GSL, "Calibrate after pruning"),
    # P5
    (GSL, "T1b: 18/93 runs reach every agent"),
    (GSL, "T6a 79/315 within 3× (median ×5.7)"),
    (GSL, "agreement certifies consistency, not correctness"),
    # P6
    (GSL, "M2 + M3 buy correctness, not tokens."),
    (GSL, "costs about 1,600× a gemma call"),
    (GSL, "any ladder costs 30–1,800× a gemma run"),
    (GSL, "NP = PCP(O(log n), O(1))"),
    # P7
    (GSL, "calls 0.24–0.34×"),
    (GSL, "For averaging it saves only where neighbours agree exactly (stars)"),
    # P8
    (GSL, "On the coset complexes it stays above 0.5 up to half the fleet"),
    (GSL, "| ko:1000 | 0.964 | 0.909 | 0.865 | 0.828 | 0.713 | 0.514 |"),
    (GSL, "| rand3:65536:6:1 | 0 | 0 | 0 | 0 | 0 | 0 |"),
    (GSL, "membership degree is 64 (128 squads per agent) at q = 2"),
    (GSL, "so links are disjoint matchings and no overlap exists to audit"),
    # P9
    (A2A, "15.6–17.2 bits per token against a Gaussian-channel estimate of 6,600–10,400 bits per fp16 vector"),
    (A2A, "feeding back the raw hidden state is worse than feeding back the argmax token, in all four models"),
    (A2A, "a shared pool with 2n maps (one encoder, one decoder per agent) at 7–8% loss of R²"),
    (A2A, "For n = 4 that is 12 vs 6 vs 8 maps; for a fleet of 20 it is 380 vs 38 vs 40"),
    (A2A, "the pool turns the complete graph of maps into a star with a virtual centre"),
    # P10
    (A2A, "falls from 1 to 0.43–0.57 after one lap"),
    (A2A, "Neither stops the decay; not forwarding vectors does."),
    # tensions
    (GSL, "T2b ρ = 0.59 over 315 LLM runs"),
    (GSL, "T3c ρ = 0.97"),
    (GSL, "most complexity theorists expect it to be false"),
    (A2A, "A pool is a hub that belongs to no agent"),
    (SCORE, "| T3c | pass | 220 |"),
    (GSL, "rand:16 floods in 4 rounds"),
    (GSL, "128 squads per agent"),
    (GSL, "max flooding finished only with the ladder"),
    (GSL, "tr(L⁺)/n alone gives ρ = 0.46 (T3d)"),
    (GSL, "the raw gap alone gives ρ = −0.21"),
    (GSL, "423 edges left on K64 vs 140"),
    (GSL, "No max run finished in 20 rounds, base or not"),
    (A2A, "Feeding back the probability-weighted token embedding (soft thinking) is better than the argmax token in all four"),
    (A2A, "−5% next-token agreement"),
    (GSL, "T3b absolute level ×2.6 too low"),
    (GSL, "$ 0.31–0.53×"),
    (GSL, "gemma-12b they help up to k ≈ 15"),
    (GSL, "Single LLM seeds vary a lot run to run"),
]


def has(text, needle):
    """needle occurs in text as a whole figure: 1024 does not match inside 10240 or 1,024."""
    pre = r"(?<![\w.,])" if needle[0].isalnum() else ""
    post = r"(?![\w]|[.,]\d)" if needle[-1].isalnum() else ""
    return re.search(pre + re.escape(needle) + post, text) is not None


def srg_eigenvalues(k, lam, mu):
    disc = math.isqrt((lam - mu) ** 2 + 4 * (k - mu))
    assert disc * disc == (lam - mu) ** 2 + 4 * (k - mu)
    r = ((lam - mu) + disc) // 2
    s = ((lam - mu) - disc) // 2
    return r, s


def main():
    failures = 0
    texts = {}

    def text(rel):
        return texts.setdefault(rel, (ROOT / rel).read_text(encoding="utf-8"))

    for rel, needle in CITED:
        ok = has(text(rel), needle)
        failures += not ok
        print(f"{'ok ' if ok else 'MISSING'} {rel}: {needle[:70]}")
    for needle in PR_TEXT:
        ok = has(text(NOTE), needle)
        failures += not ok
        print(f"{'ok ' if ok else 'MISSING'} note (PR text): {needle[:60]}")
    for in_note, rel, needle in FIGURES:
        ok = has(text(NOTE), in_note) and has(text(rel), needle)
        failures += not ok
        print(f"{'ok ' if ok else 'MISSING'} note + {rel}: {in_note[:60]}")

    # Conway's 99-graph: srg(99, 14, 1, 2), existence open.
    v, k, lam, mu = 99, 14, 1, 2
    assert k * (k - lam - 1) == (v - k - 1) * mu  # feasibility identity
    r, s = srg_eigenvalues(k, lam, mu)
    bound = 2 * math.sqrt(k - 1)
    checks = [
        ("99-graph eigenvalues are 3 and -4", (r, s) == (3, -4)),
        ("99-graph would be Ramanujan: max(|3|,|-4|) <= 2 sqrt(13) = 7.21", max(abs(r), abs(s)) <= bound),
        ("99-graph squad link is a perfect matching: 14 squad-mates, 7 squads", (k, k // 2) == (14, 7) and lam == 1),
        ("each edge of the 99-graph lies in exactly one triangle: 693 edges, 231 triangles",
         v * k // 2 == 693 and v * k // 2 // 3 == 231),
    ]
    # Messages-to-mix factor f(d) = d^2 / ((d-2) ln(d-1)), minimum at d = 7 (graph-scaling-laws §3).
    f = {d: d * d / ((d - 2) * math.log(d - 1)) for d in range(3, 40)}
    best = min(f, key=f.get)
    # graph-scaling-laws §3 says "d = 6 and d = 8 are within 2%"; d = 6 is 2.2% above.
    checks.append((f"f(d) minimum at d = 7 (f = {f[7]:.2f}; d = 8 +{f[8] / f[7] - 1:.1%}, d = 6 +{f[6] / f[7] - 1:.1%})",
                   best == 7 and f[8] / f[7] < 1.005 and f[6] / f[7] < 1.025))
    checks.append(("degree 3 -> 7 cuts messages 2.4x", round(f[3] / f[7], 1) == 2.4))
    for fig in ["14, 3 and −4", "2√13 ≈ 7.21", "693 edges, 231 triangles", "14 squad-mates in 7 squads",
                f"d = 8 is {f[8] / f[7] - 1:.1%} above and d = 6 {f[6] / f[7] - 1:.1%} above"]:
        checks.append((f"note states the derived figure: {fig}", has(text(NOTE), fig)))
    for name, ok in checks:
        failures += not ok
        print(f"{'ok ' if ok else 'FAIL'} {name}")

    total = len(CITED) + len(FIGURES) + len(PR_TEXT) + len(checks)
    print(f"{total - failures}/{total} checks hold")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
