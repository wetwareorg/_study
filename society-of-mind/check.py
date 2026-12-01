"""
Checks for society-of-mind.md. Standard library only; needs network.

1. Every quotation of Minsky is found verbatim in its essay at aurellem.org (page bytes pinned by SHA-256), and at every occurrence in the note the first essay number cited after it, within the same paragraph, list item or table row, is that essay.
   Every double-quoted string of 15+ characters in the note is one of the verified quotations.
2. The NLSOM and sibling-note quotations are found verbatim at their sources.
3. Derived numbers in the note are recomputed.
With --ia, also reports which Minsky quotations appear in the Internet Archive OCR (informational; OCR noise is not a failure).
"""
import hashlib
import html
import re
import sys
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
NOTE = (HERE / "society-of-mind.md").read_text()
BASE = "http://aurellem.org/society-of-mind/som-{}.html"
IA = "https://archive.org/download/marvin-minsky-the-society-of-mind/Marvin%20Minsky%2C%20The%20society%20of%20mind_djvu.txt"
NLSOM = "https://export.arxiv.org/abs/2305.17066"
# aurellem.org serves HTTP only, so each essay page is pinned by the SHA-256 of its bytes.
PINS = {
    "1.3": "dd833eb714a207dc75371732e98856c357db0733ccc02584bf5bfcdcf78d7c78",
    "3.2": "7baa8eaed8a2494b28abb0f568fd1a96a0ea971570bd826e17bdd721220e8f24",
    "3.4": "beacdc6bde63d95dac087829224f57d207562d5d9b63cba2ce04a32b9fb5890f",
    "6.4": "a2d2742f894b3fbfaa6a3a62c7bd1566361e13996f25113faff21429bd1ffb68",
    "6.12": "fb826376363b285fb7345d58cb38e1106c55b7104f19fa21a0a8a99562eceb12",
    "7.7": "33de04030d32a78130afecec0292d52094b15447c229194c41b53f8e6c25c7c1",
    "7.8": "a9ad07a26a3d5e9d3e4b0c61184b1190861e65e3ee09c90c6c97d38a42e66d55",
    "8.1": "d2d0180b3921a944889c08485ea449b88e803f151eea2d530b9bbb16f3d1cc9b",
    "8.5": "974d51f592cba8481bbee123056c061efbbb9172d6b10b4109ab54abb53da940",
    "24.4": "0bd647510ca86d8d8994cdd600801b24b1b92ecdbce7cb8f23c0f42e8a5131df",
    "10.4": "d8fd7dc94f5de34a75cdeb263e6ed93f292e65d9a38cefacb2356a8e1bbd2016",
    "14.4": "42f15fe25b11a0b784ba6964df8b3e6718abfd064d60979be9942eb9b8d357cd",
    "15.11": "5d06433ac266a3e10d877c21223a12183e04bfa0e566d05d5ef8a8676e7ce4db",
    "16.4": "670d53a2e6d117a20626400a167269e30961d9ff7aa65826fe04748833b1ef23",
    "18.9": "aa1843d22f7620d3658bef503c8cdfb7828745bdb2b30f99b1265d43ff3f023b",
    "20.9": "541c1e04f788aa4f26f1958d02a9c43ab85263f76b493462e182840ade921a1d",
    "22.2": "4ac36e62499e2e1dca1d10b025492a3ae1c5056cb80bf5cb742cd0b8a562f65c",
    "27.3": "c1647d3c6314560283bb7f5228c4bd2f82f00d893d1153768cb4b558812eef20",
    "29.3": "ed5ebcd78830a9cdea73a4a04639b0aeac22efdcfcf9ef0650f125050449e197",
    "30.8": "cc8c895458ab6f6e47ab6f711f8e456aea3a485029fd8de63953425b689c2330",
}

MINSKY = {
    "1.3": ["If each does its own little job, the really big job will get done by all of them together"],
    "3.2": ["The longer an internal conflict persists among an agent's subordinates, the weaker becomes that agent's status among its own competitors.",
            "Those tiny mental agents simply cannot know enough to be able to negotiate with one another"],
    "3.4": ["when two agents need to use each other's skills, then neither one can be on top."],
    "6.4": ["A appears to be repeating itself. Make A stop. Do something else."],
    "6.12": ["we overestimate how much we actually communicate",
             "we can often indicate which sorts of thoughts to think, even though we can't express how they operate"],
    "7.7": ["machinery to find out which agents are connected all the way to the original goal by unbroken chains of accomplished subgoals",
            "agents will often learn nothing at all from their experiences."],
    "7.8": ["Each subagent must act in a way that tends to diminish the difference that aroused it."],
    "8.1": ["we memorize what we're thinking about by making a list of the agents involved in that activity"],
    "8.5": ["we make strong connections at a certain level of detail, but we make weaker connections at higher and lower levels",
            "Default assumptions, once aroused, stay active only when there are no conflicts."],
    "24.4": ["default assumptions make weak images"],
    "10.4": ["Some of the most crucial steps in mental growth are based not simply on acquiring new skills, but on acquiring new administrative ways to use what one already knows.",
             "The choice of agents for those groups is absolutely critical."],
    "14.4": ["You must also be particularly wary of methods you can always use",
             "It isn't any accident that the things that we can always do are just the ones we should rarely do."],
    "15.11": ["When a problem splits into smaller parts, then unless one can apply the mind's full power to each subjob, one's intellect will get dispersed and leave less cleverness for each new task."],
    "16.4": ["is prone to fall into a funny, fatal indecisiveness",
             "the most active agent will quickly lock out all the others"],
    "18.9": ["less than one chance in a thousand",
             "So accumulation — the very simplest kind of learning — provides both robustness and versatility."],
    "20.9": ["most researchers have proposed wiring the connections at random",
             "However, this seems to me a bad idea"],
    "22.2": ["An isonome has a similar, built-in effect on each of its recipients.",
             "A polyneme has different, learned effects on each of its recipients."],
    "27.3": ["Censors avoid this waste of time by interceding earlier.",
             "an early-acting censor must learn to recognize all the states of mind that might precede it"],
    "29.3": ["certain pronomes can operate in several different realms at once"],
    "30.8": ["The power of intelligence stems from our vast diversity, not from any single, perfect principle."],
}
OTHER = {
    NLSOM: ["having up to 129 members",
            "What would be the (dis)advantages of having a monarchical rather than a democratic structure?"],
    HERE.parent / "graph-scaling-laws" / "graph-scaling-laws.md": [
        "freezes on sparse graphs even with exact agents",
        "fixed individual replies but not the dynamics"],
    HERE.parent / "scaling-theory" / "scaling-theory.md": [
        "The best graph for P2 can be the worst complex for P8",
        "then upgrade the architecture"],
}

fails = 0


def ok(cond, msg):
    global fails
    print(("ok   " if cond else "FAIL ") + msg)
    fails += not cond


def norm(s, markup=False):
    if markup:
        s = html.unescape(re.sub(r"<[^>]+>", " ", s))
    s = s.replace("*", "")
    for a, b in (("\u2019", "'"), ("\u2018", "'"), ("\u201c", '"'), ("\u201d", '"'), ("\u2013", "-"), ("\u2014", "-")):
        s = s.replace(a, b)
    return re.sub(r"\s+", " ", s).strip()


def fetch(url, pin=None):
    if isinstance(url, Path):
        return url.read_text()
    req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    raw = urllib.request.urlopen(req, timeout=60).read()
    if pin:
        ok(hashlib.sha256(raw).hexdigest() == pin, f"pinned sha256 {url.rsplit('/', 1)[1]}")
    return raw.decode("utf-8", "replace")


note = norm(NOTE)
# Citation scope: one table row, list item or paragraph (items and paragraphs may wrap across lines).
UNITS = [u for b in re.split(r"\n\s*\n", NOTE)
         for u in (b.splitlines() if b.lstrip().startswith("|") else re.split(r"\n(?=\s*(?:[-*]|\d+\.) )", b))]
for essay, quotes in MINSKY.items():
    page = norm(fetch(BASE.format(essay), PINS[essay]), markup=True)
    for q in quotes:
        ok(norm(q) in page, f"{essay}: {q[:60]}")
        cites = []
        for line in map(norm, UNITS):
            for m in re.finditer(re.escape(norm(q)), line):
                c = re.search(r"\((?:[^()]*?)(\d+\.\d+)", line[m.end():])
                cites.append(c.group(1) if c else None)
        ok(cites and all(c == essay for c in cites), f"  cited in note as {cites}")

for src, quotes in OTHER.items():
    text = norm(fetch(src), markup=not isinstance(src, Path))
    for q in quotes:
        ok(norm(q) in text, f"{getattr(src, 'name', src)}: {q[:60]}")
        ok(norm(q) in note, f"  quoted in note: {q[:40]}")

verified = {norm(q) for qs in list(MINSKY.values()) + list(OTHER.values()) for q in qs}
body = NOTE.split("## Reproduce")[0]
for s in (s for s in re.findall(r'"([^"]*)"', body) if len(s) >= 15):
    ok(norm(s) in verified, f'quoted string verified: "{s[:50]}"')

ok(2 ** -10 < 1 / 1000 and 2 ** 10 == 1024 and "2⁻¹⁰ = 1/1,024" in NOTE, "18.9: ten copies, half destroyed: 2^-10 = 1/1,024 < 1/1,000")
table = [r for r in NOTE.split("## 1.")[1].split("## 2.")[0].splitlines() if r.startswith("| **")]
filt = [r.rstrip(" |").rsplit("|", 1)[1] for r in table]
counts = {k: sum(f"**{k}" in f for f in filt) for k in ("merge", "new", "outside")}
ok(len(table) == 17 and "Seventeen primitives" in NOTE, f"primitive rows = {len(table)}")
ok(counts == {"merge": 11, "new": 2, "outside": 4} and "Eleven merge" in NOTE and "two are new" in NOTE and "four fall outside" in NOTE, f"filter counts = {counts}")

if "--ia" in sys.argv:
    ocr = norm(re.sub(r"-\s*\n\s*", "", fetch(IA)), markup=True)
    hits = [q for qs in MINSKY.values() for q in qs if norm(q) in ocr]
    print(f"info {len(hits)}/{sum(map(len, MINSKY.values()))} quotations found verbatim in the IA OCR")

print("all checks passed" if not fails else f"{fails} check(s) failed")
sys.exit(1 if fails else 0)
