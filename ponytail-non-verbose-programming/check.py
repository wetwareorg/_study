"""Checks for ponytail-non-verbose-programming.md. Standard library only; needs network.

1. Every figure the note quotes from Ponytail (fetched at PIN) or a sibling note is found verbatim there.
2. The headline and derived numbers are recomputed from Ponytail's per-task table and must appear in the note.
3. The wire bytes in the note match wire.txt.
"""
import math
import re
import sys
import urllib.request
from pathlib import Path

PIN = "ebd8654c2c627f721eb8f9c0d1bd4090a29f9e10"
RAW = f"https://raw.githubusercontent.com/DietrichGebert/ponytail/{PIN}/"
BENCH, CAVE, SKILL, README = ("benchmarks/results/2026-10-07-agentic.md",
                              "benchmarks/results/2026-06-12-caveman-vs-ponytail.md",
                              "skills/ponytail/SKILL.md", "README.md")
ROOT = Path(__file__).resolve().parent.parent
A2A, HERE = "a2a-comms-protocols/a2a-comms-protocols.md", Path(__file__).resolve().parent
NOTE = (HERE / "ponytail-non-verbose-programming.md").read_text()
SRC = {k: urllib.request.urlopen(RAW + k).read().decode() for k in (BENCH, CAVE, SKILL, README)}
SRC[A2A] = (ROOT / A2A).read_text()

# (as written in the note, source, as written in the source)
FIGURES = [
    ("List every place your change must reach: callers, tests, fixtures, config, exports.", SKILL, None),
    ("one small test or an assert-based self-check", SKILL, None),
    ("what you skipped or did not check, and any risk the user must know", SKILL, None),
    ("`shortcut: <the limit>, <when to upgrade>`", SKILL, None),
    ("validation at trust boundaries, error handling that prevents data loss, security, accessibility, the calibration real hardware needs, anything the user asked for.", SKILL, None),
    ("The rule was never 'fewest tokens.'", README, "The rule was never \"fewest tokens.\""),
    ("measures what the agent writes, not what it can debug", BENCH, None),
    ("on the 18 surgical tasks", BENCH, "Only the 18 surgical tasks have hidden checks"),
    ("where a test exists, it catches 69% against 77%", BENCH, "| Injected bugs caught, where a test exists | 77% | 69% | 69% |"),
    ("where none was needed more often (45% against 36%)", BENCH, "| A test where none was needed | 36% | 45% | 45% |"),
    ("87/90 hidden checks passed, against 86/90", BENCH, "| Hidden checks passed | 86/90 (95.6%) | 86/90 (95.6%) | 87/90 (96.7%) |"),
    ("Ponytail's replies are 30% shorter", BENCH, "Ponytail 5 replies are 30% shorter than no skill"),
    ("(82 : 106, p = 0.09)", BENCH, "82 : 106 (7 ties, p=0.09)"),
    ("(110 : 67)", BENCH, "**110 : 67**"),
    ("ends with what it skipped or did not check", BENCH, None),
    ("98% of the runs whose logic needs a test left one, against 68%", BENCH, "| A test where the logic needs one | 68% | 95% | **98%** |"),
    ("66% of injected bugs, against 46%", BENCH, "| Injected bugs caught, over all cells | 46% | 64% | **66%** |"),
    ("lazy about the solution, never about reading", README, "Lazy about the solution, never about reading"),
    ("47 lines of code against caveman's 117, at 135.7k vs 138.4k tokens", CAVE, "| Code size | **Ponytail** — 47 vs 117 lines (2.5×) |"),
    ("135.7k vs 138.4k", CAVE, "135.7k vs 138.4k"),
    ("floor effect", CAVE, "Floor effect"),
    ("None of these kinds saves prefill", A2A, None),
    ("0.207", A2A, "text only 0.207"),
    ("0.265", A2A, "text + latent 0.265"),
    ("0.336", A2A, "full-text oracle 0.336"),
    ("1,152–1,792 B", A2A, "1.2–1.8 KB"),
]

fails = []


def check(name, ok):
    print(f"  ({'✓' if ok else '✗'}) {name}")
    if not ok:
        fails.append(name)


print("quoted figures")
for note, src, quote in FIGURES:
    flat = " ".join(SRC[src].split())  # the sources wrap lines mid-sentence
    check(f"{note[:60]!r} in note and {src}", note in NOTE and (quote or note) in flat)

print("recomputed from the per-task table")
rows = []
for line in SRC[BENCH].splitlines():
    c = [x.strip() for x in line.strip("|").split("|")]
    if line.startswith("| `") and len(c) == 5:
        L = [float(x) for x in c[2].split(" / ")]
        C = c[3].split(" / ")
        if C[0] != "timeout":  # no baseline cost to divide by; the source drops it too
            rows.append((c[0], c[1], L, [float(x) for x in C]))
check("38 tasks with a baseline cost", len(rows) == 38)


def gm(v):
    return math.exp(sum(v) / len(v))


lr = [math.log(r[2][2] / r[2][0]) for r in rows]
cr = [math.log(r[3][2] / r[3][0]) for r in rows]
derived = {
    "Ponytail 5, lines of code | −53% | −52.6%": gm(lr) - 1,
    "Ponytail 5, cost | −26% | −25.9%": gm(cr) - 1,
    "Ponytail (v4.13), lines of code | −48% | −47.7%": gm([math.log(r[2][1] / r[2][0]) for r in rows]) - 1,
    "Ponytail (v4.13), cost | −16% | −16.4%": gm([math.log(r[3][1] / r[3][0]) for r in rows]) - 1,
}
for text, v in derived.items():
    check(f"{text} (computed {v:+.1%})", text in NOTE and f"{v * 100:.1f}".replace("-", "−") in text)
cheaper = sum(r[3][2] < r[3][0] for r in rows)
check(f"cheaper on {cheaper} of 38", f"| {cheaper} of 38 tasks | {cheaper} of 38 |" in NOTE)
for ty in ("hidden check", "repo feature", "learning example", "small app"):
    s = [r for r in rows if r[1] == ty]
    cell = (f"| {ty} | {len(s)} | {min(r[2][0] for r in s):.0f}–{max(r[2][0] for r in s):.0f} | "
            f"{gm([math.log(r[2][2] / r[2][0]) for r in s]):.2f} | {gm([math.log(r[3][2] / r[3][0]) for r in s]):.2f} |")
    check(f"type {cell}", cell in NOTE)
mx, my = sum(lr) / len(lr), sum(cr) / len(cr)
slope = sum((x - mx) * (y - my) for x, y in zip(lr, cr)) / sum((x - mx) ** 2 for x in lr)
sxx = sum((x - mx) ** 2 for x in lr)
sxy = slope * sxx
syy = sum((y - my) ** 2 for y in cr)
se = math.sqrt((syy - slope * sxy) / (len(lr) - 2) / sxx)
t = 2.03  # t(0.975, 36 df)
fit = f"slope {slope:.2f} (95% CI {slope - t * se:.2f}–{slope + t * se:.2f}, R² {sxy ** 2 / (sxx * syy):.2f})"
check(fit, fit in NOTE and 0.2 < 1 - 2 ** -slope < 0.3)
dear = [r for r in rows if r[3][2] > r[3][0]]
big = max(r[2][0] for r in dear)
check(f"{len(dear)} dearer tasks, all hidden-check, baselines ≤ {big:.0f} lines",
      f"{len(dear)} of 38 tasks cost more" in NOTE and f"{big:.0f} lines or fewer" in NOTE
      and all(r[1] == "hidden check" for r in dear))

print("wire bytes (wire.txt)")
wire = (HERE / "wire.txt").read_text()
mean, mx_ = (int(x) for x in re.search(r"oracle arm, words 0..p: mean (\d+) B, median \d+ B, max (\d+) B", wire).groups())
win = int(re.search(r"last 4 words: mean (\d+) B", wire).group(1))
vec = sorted(int(x) for x in re.findall(r"(\d+) B", wire.splitlines()[-1]))
check("oracle text", f"mean {mean} B, max {mx_} B" in NOTE and f"averages {mean} B (at most {mx_} B)" in NOTE)
check("text-only arm", f"| {win} B (4 words) |" in NOTE)
check("vectors", f"{vec[0]:,}–{vec[-1]:,} B" in NOTE and mx_ < vec[0])
words = sum(p + 1 for p in range(24, 95, 4)) / len(range(24, 95, 4))
check(f"about {words:.0f} words of oracle prefill", f"instead of about {round(words, -1):.0f}" in NOTE)
check(f"one vector ≈ {vec[0] / (mean / words):.0f} words of text", f"roughly {round(vec[0] / (mean / words), -2):.0f} words" in NOTE)

print(f"{len(fails)} failed" if fails else "all checks hold")
sys.exit(1 if fails else 0)
