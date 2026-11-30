# Ramón Casares: index of the digital corpus (WET-158)

**Question.** What has Ramón Casares put online, where is the canonical copy of each piece, and which parts matter for wetware?

**Answer.** One author site, mirrored on GitHub, with four books, 17 papers, and a long tail of TeX, games, computer notes and music. The papers are the research core: a single program that starts from *Problem Theory* (2014) and ends, so far, with *A Universal Turing Machine* (2026). They are indexed paper by paper in [problem-theory.md](problem-theory.md), which also carries the ticket's query, framework and definition sub-tasks.

Pinned on 2026-12-01. The site footer still says "Última actualización: 2018-07-06"; the papers page and the git mirror are newer, so dates below come from the mirror commit and the Figshare versions, not from the footer.

## 1. Canonical sources

| What | Where | Pin |
|---|---|---|
| Author site (Spanish, CC BY-SA 3.0 ES) | https://www.ramoncasares.com/ | mirror commit below |
| Site mirror | https://github.com/ramoncasares/www.ramoncasares.com | `15b04fedf31208cd5452f41fb5f9dfdd5803e04c` (2026-11-17) |
| Papers index | https://www.ramoncasares.com/papers/papers.html | updated 2026-06-26 |
| ORCID | https://orcid.org/0000-0003-4973-3128 | |
| Figshare (main repository, always the latest version) | https://figshare.com/authors/Ram_n_Casares/568325 | DOIs in [problem-theory.md](problem-theory.md) §1 |
| Zenodo (every new version since 2023-12-30) | https://zenodo.org/search?q=creators.orcid%3A0000-0003-4973-3128 | |
| arXiv | [1209.5036](https://arxiv.org/abs/1209.5036) (Proof of Church's Thesis), [1412.1044](https://arxiv.org/abs/1412.1044) (Problem Theory), [1508.03040](https://arxiv.org/abs/1508.03040) (Syntax Evolution) | |
| Mirrors | Academia, Internet Archive (@ramoncasares), PhilPapers/PhilArchive, SSRN (not updated), Cogprints (old versions) | |

Rule for readers: cite the Figshare DOI. The site's papers page says Figshare holds the latest version; arXiv, SSRN and Cogprints lag behind it.

## 2. Books

All four are free PDFs under CC BY-SA; TeX sources are on GitHub (§4).

| Book | Subject | PDF on the site | Source repo |
|---|---|---|---|
| *On Freedom: The Theory of Subjectivity* | English version of *Sobre la libertad* | `libros/of-20120501.pdf` | `of` |
| *Sobre la libertad: La teoría de la subjetividad* | subjectivity, freedom | `libros/sll-20120430.pdf` | `sll` |
| *El doble compresor: La teoría de la información* | information theory | `libros/edc-20101019.pdf` | `edc` |
| *El problema aparente: Una teoría del conocimiento* | theory of knowledge; the seed of *Problem Theory* | `libros/epa-20101011.pdf` | `epa` |

## 3. Papers

17 papers in three groups (site order). Full table with DOIs, versions and per-paper notes: [problem-theory.md](problem-theory.md) §1.

| Group | Papers |
|---|---|
| Cognition (5) | Subjectivist Propaganda; On Turing Completeness, or Why We Are So Many; The Intention of Intention; Putnam's Rocks Are Clocks; Biolinguistics XXI: Semantics and Pragmatics |
| Mathematics (7) | Problem Theory; Proof of Church's Thesis; Errors in Infinite Computations; Gödel Incompleteness and Turing Completeness; Avoiding the Paradoxes; On Unprecise Numbers; A Universal Turing Machine |
| Linguistics (5) | Syntax Evolution: Problems and Recursion; Universal Grammar Is a universal grammar; Merge Is Not Recursion; On "On Recursion"; A Complete Hierarchy of Languages |

The Internet Archive account also holds annotated editions of Descartes, Hume, Kant and Darwin; they are reading copies, not research.

## 4. Code: github.com/ramoncasares (11 repositories)

| Repo | Language | Last push | What it is |
|---|---|---|---|
| [www.ramoncasares.com](https://github.com/ramoncasares/www.ramoncasares.com) | HTML | 2026-11-17 | the site itself |
| [texmf](https://github.com/ramoncasares/texmf) | TeX/METAFONT | 2026-11-06 | his personal TeX tree (MetaTeX, fonts, macros used by every paper) |
| [UTM](https://github.com/ramoncasares/UTM) | Lua 5.4 | 2026-10-08 | code for *A Universal Turing Machine*; pin `2c68e946a561c1b6657d865dc021e7a3deb0d4b4` |
| [ro-imap-server.go](https://github.com/ramoncasares/ro-imap-server.go) | Go | 2018 | read-only IMAP server |
| [of](https://github.com/ramoncasares/of), [sll](https://github.com/ramoncasares/sll), [edc](https://github.com/ramoncasares/edc), [epa](https://github.com/ramoncasares/epa) | TeX | 2015 | sources of the four books |
| [gitfs](https://github.com/ramoncasares/gitfs) | C | 2013 | FUSE file system over git |
| [dwhy](https://github.com/ramoncasares/dwhy) | dash | 2011 | Debian helper scripts |
| [dref_es](https://github.com/ramoncasares/dref_es) | — | — | Spanish Debian reference, empty |

`UTM` is the only repository that executes the theory. Layout: `lua/strings.lua` (bijection between strings and naturals), `lua/machine.lua` (Turing machine interpreter), `lua/code.lua` (machine to binary code), `lua/MM.lua` (machine to a program for the MM universal machines), `csv/` (tables of the MMo, MMr and MMc universal machines), `test/` (suites, including busy beavers), `doc/` (paper sources). Run: `cd UTM/test && LUA_PATH="../lua/?.lua" lua -i < MMo.lua`.

## 5. The rest of the site

| Section | Contents | Relevance |
|---|---|---|
| TeX | MetaTeX and TeX notes | tooling behind the papers |
| Juegos | small games with PDF rules (asesino, kiko, kratos, recon, tension, xmus) | none |
| Computadoras | eBox-3800 notes; Java (RLisp.jar, a Lisp in Java; TexFiles.jar); Linux (dwhy, FreeDOS, imaging, kernel, SciTeX) | Lisp interest matches the λ-calculus in the papers |
| Música | CD lists: Bach, classical, non-classical | none |
| Otros | miscellany | none |

## 6. Zeitgeist: who reads him

External uptake is thin. Searches (Parallel, alphaXiv) return his own arXiv and PhilArchive entries and SSRN abstract 3093516, but no citing work in the agent or scaling literature. The program is self-contained and written by one author; read it as a source of formal vocabulary, not as a field with its own peer review. The links to the current agent literature in [problem-theory.md](problem-theory.md) §3 are drawn by this note, not by Casares.

## 7. Check

`python3 ramon-casares/check.py` checks the DOI table, cross-links and pins offline. `--sources DIR` also checks every quotation against the paper text (one `<ID>.txt` per paper: the Figshare PDF text plus the paper's page on the site). `--online` resolves every DOI.
