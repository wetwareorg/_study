"""Check ramon-casares/*.md: DOI table, cross-links, pins; optionally quotations and DOIs.

python3 ramon-casares/check.py                  offline checks
python3 ramon-casares/check.py --sources DIR    also check quotations against DIR/<ID>.txt (Casares: Figshare PDF text plus the paper page; arXiv IDs: the paper text)
python3 ramon-casares/check.py --online         also resolve every DOI with the doi.org handle API
"""
import json
import os
import re
import sys
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
DOI = "10.6084/m9.figshare."

# ID: (group, title, first public, Figshare article, latest version, latest date), from papers/papers.html and Figshare
PAPERS = {
    "SP": ("Cognition", "Subjectivist Propaganda", "2020-10-11", 13076906, 5, "2023-12-30"),
    "TC": ("Cognition", "On Turing Completeness, or Why We Are So Many", "2017-11-24", 5631922, 7, "2023-07-27"),
    "II": ("Cognition", "The Intention of Intention", "2019-04-11", 7928240, 3, "2021-12-31"),
    "PR": ("Cognition", "Putnam's Rocks Are Clocks", "2017-09-28", 5450278, 3, "2020-05-13"),
    "BL": ("Cognition", "Biolinguistics XXI: Semantics and Pragmatics", "2019-11-30", 11300558, 3, "2021-12-21"),
    "PT": ("Mathematics", "Problem Theory", "2014-12-01", 4956353, 1, "2017-05-01"),
    "CT": ("Mathematics", "Proof of Church's Thesis", "2012-09-23", 4955501, 4, "2023-03-21"),
    "EI": ("Mathematics", "Errors in Infinite Computations", "2021-02-04", 13686439, 4, "2023-03-01"),
    "GT": ("Mathematics", "Gödel Incompleteness and Turing Completeness", "2024-03-21", 25434994, 5, "2024-11-11"),
    "AP": ("Mathematics", "Avoiding the Paradoxes", "2025-02-22", 28457378, 3, "2025-09-30"),
    "UN": ("Mathematics", "On Unprecise Numbers", "2025-06-06", 29066705, 3, "2025-10-20"),
    "UT": ("Mathematics", "A Universal Turing Machine", "2026-06-26", 32261133, 4, "2026-10-08"),
    "SE": ("Linguistics", "Syntax Evolution: Problems and Recursion", "2013-12-26", 4956359, 2, "2019-06-30"),
    "UG": ("Linguistics", "Universal Grammar Is a universal grammar", "2014-04-11", 4956764, 2, "2022-08-31"),
    "MR": ("Linguistics", "Merge Is Not Recursion", "2017-05-01", 4958822, 5, "2023-11-22"),
    "OR": ("Linguistics", 'On "On Recursion"', "2017-06-09", 5097691, 3, "2019-05-31"),
    "CH": ("Linguistics", "A Complete Hierarchy of Languages", "2018-04-11", 6126917, 6, "2022-12-12"),
}
GROUPS = {"Cognition": 5, "Mathematics": 7, "Linguistics": 5}

PINS = {
    "ramoncasares/www.ramoncasares.com": "15b04fedf31208cd5452f41fb5f9dfdd5803e04c",
    "ramoncasares/UTM": "2c68e946a561c1b6657d865dc021e7a3deb0d4b4",
}

# Every quotation in the notes, with the source whose text must contain it: a paper ID or an arXiv ID.
QUOTES = [
    ("PT", "a resolution is a transition from uncertainty to certainty"),
    ("PT", "is an exhaustive search"),
    ("PT", "Using only analogies we cannot resolve any problem"),
    ("PT", "There is only one level of problem meta-ness"),
    ("PT", "The series of improving resolvers has five elements: mechanism, adapter, perceiver, learner, and subject."),
    ("PT", "that a bigger range means more survival opportunities, that software is cheaper than hardware"),
    ("PT", "the evolution of resolvers is directed"),
    ("PT", "We are the result of an evolution of resolvers of the survival problem"),
    ("PT", "If the current behavior were not satisfying the adapter condition P, which is interpreted as an error, then the adapter would change its behavior trying another one in S."),
    ("PT", "a perceiver executes the trial and error inside itself"),
    ("PT", "errors are only simulated errors"),
    ("PT", "Perceiver success depends crucially on the analogy"),
    ("PT", "the subject can test internally a resolution before executing it"),
    ("PT", "is a full resolution machine"),
    ("PT", "governing the trial"),
    ("PT", "the so called 'P = NP?' question"),
    ("PT", "liar() = return( not liar() )"),
    ("SE", "syntax and problem solving co-evolved in humans towards Turing completeness"),
    ("SE", "a functional semantics on an infinite tree-structured syntax"),
    ("TC", "a functional semantics on an infinite tree-structured syntax"),
    ("TC", "Turing completeness is evolutionarily disruptive"),
    ("TC", "near and uphill Turing completeness"),
    ("GT", "every Turing complete language is Gödel incomplete"),
    ("MR", "Merge by itself does not iterate"),
    ("CH", "in every complete language, there is an inexpressible program"),
    ("PT", "program halting is a condition that cannot be expressed as a predicate"),
    ("PT", "in some environments"),
    ("PT", "when the current one fails"),
    ("TC", "why we are so many"),
    ("2505.22954", "is impossible in practice"),
    ("2610.10611", "A self-improving agent can find accepted solutions more often without expanding the tasks its verification interface can accept"),
    ("2610.23977", "the evolutionary advantage largely vanishes"),
]

LINKS = {
    "MCHU-95": "https://linear.app/mchu001/issue/MCHU-95/research-frontier-frameworks",
    "problems": "https://github.com/wetwarehq/problems",
}


def norm(text):
    """Undo PDF extraction artefacts: ligatures, split diacritics, curly quotes, hyphenation, whitespace."""
    for a, b in (("ﬁ", "fi"), ("ﬂ", "fl"), ("ﬀ", "ff"), ("ﬃ", "ffi"), ("¨o", "ö"), ("´o", "ó"),
                 ("‘", "'"), ("’", "'"), ("“", '"'), ("”", '"')):
        text = text.replace(a, b)
    text = re.sub(r"-\s*\n\s*", "-", text)
    text = re.sub(r"(\w)-\s+(\w)", r"\1\2", text)
    return re.sub(r"\s+", " ", text)


def loose(text):
    """Letters only, lower case, ligature letters dropped: survives lost ligatures and stray math glyphs."""
    text = norm(text).lower()
    for lig in ("ffi", "fi", "fl", "ff"):
        text = text.replace(lig, "")
    return re.sub(r"[^a-z]", "", text)


def main():
    args = sys.argv[1:]
    if "--sources" in args:
        idx = args.index("--sources")
        if idx + 1 >= len(args):
            raise SystemExit("error: --sources requires a directory path")
        sources = args[idx + 1]
    else:
        sources = None
    online = "--online" in args
    notes = {n: open(os.path.join(HERE, n), encoding="utf-8").read() for n in ("ramon-casares.md", "problem-theory.md")}
    pt, index = notes["problem-theory.md"], notes["ramon-casares.md"]
    fails = []

    def check(ok, what):
        print(("ok   " if ok else "FAIL ") + what)
        if not ok:
            fails.append(what)

    counts = {g: sum(1 for p in PAPERS.values() if p[0] == g) for g in GROUPS}
    check(counts == GROUPS and len(PAPERS) == 17, f"17 papers, groups {counts}")
    for pid, (group, title, first, art, ver, date) in PAPERS.items():
        row = next((l for l in pt.splitlines() if l.startswith(f"| {pid} |")), "")
        cells = [c.strip() for c in row.strip("|").split("|")]
        ok = len(cells) >= 6 and cells[1:6] == [title, group, first, str(art), f"v{ver} {date}"]
        check(ok, f"{pid} row: {title}, {group}, {first}, {DOI}{art}, v{ver} {date}")
        check(title.replace('"', "") in index.replace('"', ""), f"{pid} listed in ramon-casares.md")
    check(DOI in pt, f"DOI prefix {DOI} stated")
    for repo, sha in PINS.items():
        check(sha in index, f"pin {repo} @ {sha[:7]} in ramon-casares.md")
    check(PINS["ramoncasares/UTM"] in pt, "UTM pin in problem-theory.md")
    for name, url in LINKS.items():
        check(url in pt, f"link {name}")
    for n, text in notes.items():
        for target in re.findall(r"\]\((?!https?:)([^)#]+)", text):
            check(os.path.exists(os.path.join(HERE, target)), f"{n} -> {target}")
    for tag in ("[subindex]problem-theory", "[query]evolution:recursion(problems)",
                "[formalize]metaheuristic-frameworks", "[define]problem-class"):
        check(tag in pt, f"section {tag}")
    for pid, q in QUOTES:
        check(norm(q) in norm(pt + index), f"quote used: {q[:50]}")

    if sources:
        for pid, q in QUOTES:
            path = os.path.join(sources, pid + ".txt")
            src = norm(open(path, encoding="utf-8").read()) if os.path.exists(path) else ""
            check(norm(q) in src or loose(q) in loose(src), f"quote in {pid}: {q[:50]}")
    if online:
        for pid, p in PAPERS.items():
            doi = f"{DOI}{p[3]}"
            try:
                with urllib.request.urlopen(f"https://doi.org/api/handles/{doi}", timeout=30) as r:
                    rec = json.load(r)
                url = next((v["data"]["value"] for v in rec.get("values", []) if v["type"] == "URL"), "")
            except Exception as e:
                rec, url = {"responseCode": str(e)}, ""
            check(rec.get("responseCode") == 1 and str(p[3]) in url, f"doi {pid} {doi} -> {url or rec.get('responseCode')}")

    print(f"{len(fails)} failed")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
