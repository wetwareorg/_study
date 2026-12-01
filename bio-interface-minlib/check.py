"""Checks for bio-interface-minlib.md. Standard library only; needs network.

1. Both DOIs resolve at Crossref to the cited title, first author and year.
2. Each web quotation is found at its page (tags stripped, whitespace ignored).
3. The note names exactly the eight MinSet elements in §2, and the nine hallmarks.
"""
from html.parser import HTMLParser
import json
import re
import sys
import urllib.request
from pathlib import Path

NOTE = (Path(__file__).resolve().parent / "bio-interface-minlib.md").read_text(encoding="utf-8")
UA = {"User-Agent": "Mozilla/5.0 (wetwareorg/research check.py)"}
fails = []


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=30) as r:
        return r.read().decode("utf-8", "replace")


class Text(HTMLParser):
    """Visible text of a page: everything outside <script> and <style>."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.parts, self.skip = [], 0

    def handle_starttag(self, tag, attrs):
        self.skip += tag in ("script", "style")

    def handle_endtag(self, tag):
        self.skip -= tag in ("script", "style") and self.skip > 0

    def handle_data(self, data):
        if not self.skip:
            self.parts.append(data)


def flat(s):
    t = Text()
    t.feed(s)
    return re.sub(r"\s+", "", "".join(t.parts)).replace("’", "'")


DOIS = {
    "10.1016/j.cell.2013.05.039": ("The Hallmarks of Aging", "López-Otín", 2013),
    "10.1186/gm2": ("Systems medicine: the future of medical genomics and healthcare", "Auffray", 2009),
}
for doi, (title, first, year) in DOIS.items():
    m = json.loads(get(f"https://api.crossref.org/works/{doi}"))["message"]
    got = (m["title"][0], m["author"][0]["family"], m["issued"]["date-parts"][0][0])
    if got != (title, first, year):
        fails.append(f"{doi}: Crossref says {got}")
    if title not in NOTE or first not in NOTE or str(year) not in NOTE:
        fails.append(f"{doi}: note does not cite {title!r} / {first} / {year}")

QUOTES = {
    "https://torchapp.com": "build a medical memory for AI, unifying scattered records into a context engine",
    "https://virtualbiologyinitiative.org/": "a comprehensive, high-resolution view of the cell across its molecular, spatial, and dynamic dimensions",
}
QUOTES_SHORT = {"https://torchapp.com": "Torch is joining OpenAI"}
for url, q in list(QUOTES.items()) + list(QUOTES_SHORT.items()):
    if f'"{q}"' not in NOTE:
        fails.append(f"quotation not in note: {q[:40]}")
    if re.sub(r"\s+", "", q) not in flat(get(url)):
        fails.append(f"quotation not at {url}: {q[:40]}")

minset = re.findall(r"^\*\*(\w+)\.\*\*", NOTE.split("## 2.")[1].split("## 3.")[0], re.M)
if minset != ["record", "timeline", "panel", "range", "forecast", "scale", "disclose", "consent"]:
    fails.append(f"MinSet is {minset}")
if not re.search(r"\*\*Eight elements", NOTE):
    fails.append("Answer does not say eight elements")
HALLMARKS = ["genomic instability", "telomere attrition", "epigenetic alterations", "loss of proteostasis", "deregulated nutrient sensing",
             "mitochondrial dysfunction", "cellular senescence", "stem cell exhaustion", "altered intercellular communication"]
if any(h not in NOTE for h in HALLMARKS) or "nine hallmarks" not in NOTE:
    fails.append("hallmark list incomplete")

print("\n".join(fails) or f"ok: {len(DOIS)} DOIs, {len(QUOTES) + len(QUOTES_SHORT)} quotations, {len(minset)} elements, {len(HALLMARKS)} hallmarks")
sys.exit(1 if fails else 0)
