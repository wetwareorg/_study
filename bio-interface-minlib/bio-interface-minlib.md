# Bio-interface minlib: the minimal set of UX elements for a personal model of human biology (WET-161)

**Question.** The WET-161 comment `[research]bio-interface-minlib` asks: using a consumer-health startup as the seed, map MCHU-95 (frontier frameworks for a subject, here consumer-driven Medicine 3.0) over a theory (the Hallmarks of Aging) and a system (systems / P4 medicine), reduce with the MCHU-91 filter (P0–P13 in [scaling-theory](../scaling-theory/scaling-theory.md), P14–P15 proposed in [society-of-mind](../society-of-mind/society-of-mind.md)), and return the minimal set of UX elements, one natural-language block each. The set defines a minimal library of `<iframe>` elements for personal models ("clones") of human biology, the goal of the [Virtual Biology Initiative](https://virtualbiologyinitiative.org/). The same ticket upgrades the Hermes Discord interface to the team's UX preference, text with embedded languages (§4).

**Answer.**
- **Eight elements (§2):** record, timeline, panel, range, forecast, scale, disclose, consent. Each source contributes at least one, and no element can be dropped without losing a source's core demand or a floor property.
- **Five candidates are cut (§3).** A summary card and a single health score are derived state that hides its records (P10). Chat is not an iframe element: the Discord thread already is the text record (P9). A 3-D scene is a rendering of `scale`, and an upload widget is an action, not a view.
- P14 and P15 (society-of-mind) were applied and change nothing here: no element arbitrates between agents, and none recalls a past roster.
- **The text side (§4)** is not a set of widgets but a rule: prose first, then one fenced block per idea in the language the team assigned to that layer (WET-76). Discord renders fenced code but not tables, LaTeX or diagrams, so tables become `csv` blocks.
- **Artefacts.** [wetwareorg/studio](https://github.com/wetwareorg/studio) `minlib/` implements the eight elements as dependency-free custom elements, and `hermes-discord/` holds the SOUL, skill and config for §4.
- Nothing here is measured on users. The set is derived by the filter, not tested for usability.

Sources and figures are checked by [`check.py`](check.py) (standard library, needs network): the two DOIs resolve to the cited titles and authors at Crossref, and each quotation below is found at its page.

## 1. Map: what each source demands of an interface

| Source | Demand | Quotation |
|---|---|---|
| **Seed:** Torch ([@TorchHealth](https://x.com/torchhealth), [torchapp.com](https://torchapp.com)); its site now reads "Torch is joining OpenAI" (the account reposted the announcement on 2026-01-14, X post 2011327564355428509) | one record that merges sources (hospitals, labs, wearables) and keeps each datum's origin | "build a medical memory for AI, unifying scattered records into a context engine" (torchapp.com) |
| **Theory:** López-Otín, Blasco, Partridge, Serrano and Kroemer, "The Hallmarks of Aging", *Cell* 2013, [doi:10.1016/j.cell.2013.05.039](https://doi.org/10.1016/j.cell.2013.05.039) | a fixed set of nine hallmarks: genomic instability, telomere attrition, epigenetic alterations, loss of proteostasis, deregulated nutrient sensing, mitochondrial dysfunction, cellular senescence, stem cell exhaustion, altered intercellular communication | (the list is the paper's; titles checked at Crossref) |
| **System:** Auffray, Chen and Hood, "Systems medicine: the future of medical genomics and healthcare", *Genome Medicine* 2009, [doi:10.1186/gm2](https://doi.org/10.1186/gm2) | P4 medicine: predictive, preventive, personalized, participatory | (the four Ps are the paper's framing; title checked at Crossref) |
| **Target:** [Virtual Biology Initiative](https://virtualbiologyinitiative.org/) | a predictive model of the cell, viewed across scales | "a comprehensive, high-resolution view of the cell across its molecular, spatial, and dynamic dimensions" |
| **Frame:** MCHU-95 | frontier frameworks for the subject: here, consumer-driven Medicine 3.0 = the person holds the record and the model | `RESEARCH frontier ( principles, frameworks ) FOR subject.` |

## 2. Reduce: the MinSet

Each element below is one natural-language block, as the ticket asks. The principle in brackets is the filter rule that keeps it.

**record.** One measured value with its unit, time, source and revision. A value without a source is shown, but marked as unsourced. This is the atom every other element is built from: Torch's merged record is a list of these, and a model's input is a set of them (P5 provenance, P11 revision).

**timeline.** Records from several sources on one time axis, in time order, each still carrying its source. It never replaces records with a computed trend line. This is Torch's merge with the provenance kept (P9 the text is the record, P10 never forward derived state).

**panel.** A fixed grid of named slots with a state each, such as the nine hallmarks of aging. Slots with no data stay visible as "no data", so absence is information rather than a gap. A fixed construction instead of a layout chosen per person (P0), and the theory's own structure.

**range.** One value placed against two bands: the population reference and the person's own baseline. "Outside own baseline but inside reference" is the personalized reading that P4 medicine asks for, and it needs both bands on one bar (P5 exact anchor).

**forecast.** A model's predicted value with an interval, a horizon, the model's name and revision, and optionally the intervention it assumes ("if sleep ≥ 7 h"). It is always labelled as model output, so a prediction cannot be read as a measurement. This covers predictive and preventive medicine and the Virtual Biology Initiative's digital experiments (P5 agreement is not correctness, P11).

**scale.** Where the current view sits on the ladder molecule → cell → tissue → organ → body, with one level current. It is the Virtual Biology Initiative's multi-scale view reduced to navigation; a 3-D scene can sit under it, but is not part of the minimum (P13: the shortest form that works).

**disclose.** A line that is always visible: research and education only, and what was not checked. It is on P13's floor and is Ponytail's disclose primitive, which merges into P5 and P12 (P12: "A check that was skipped or deferred is never a pass").

**consent.** Who may see which part of the record, and until when, as granted by the person; the default is no one. Participatory medicine makes the person the owner of the record, and security is on the floor (P13).

## 3. Cut

| Candidate | Source | Why it is cut |
|---|---|---|
| summary card ("your health this month") | Torch | a summary of records is derived state; show the timeline and let the reader or model re-derive it (P10) |
| single health score / biological age | Hallmarks, consumer apps | collapses nine hallmarks into one derived number, so the reader cannot see which one moved or re-derive it (P10); a score with no exact anchor cannot be checked (P5) |
| chat / ask box | Torch's context engine | the Discord thread with Hermes already is the text interface (P9); an iframe chat would duplicate the record |
| 3-D organ or cell scene | Virtual Biology Initiative | a rendering of `scale`, not a separate element; an optional layer (P13) |
| upload / ingest widget | Torch | an action on the record, not a view; it belongs to the agent's tools, behind the consent element |

## 4. The text side: text with embedded languages

The team's UX preference for the agent's own messages is the WET-76 `[embedded-languages]` assignment: maths in `.wl`, diagrams in `.mermaid`, flows and traces in `.json`, statistics in `.R`, tables in `.csv`, config in `.toml`. WET-75 adds the reading rule: "USE $'embedded_languages' throughout (.diagrams, .codeblocks)". Through the filter this becomes one rule, not a widget set: prose first, then at most one fenced block per idea, tagged with its language. That is P13's standard-form rung (an existing language instead of a new widget) and P7 (send only what can change the answer).

Discord renders fenced code and `-#` subtext, but not Markdown tables, LaTeX or diagrams, and it colours code only for languages its highlighter knows (`wl`, `mermaid` and `csv` show as plain monospace; the tag still names the language). So a table goes in a `csv` block, and anything that must be seen rendered is an attachment or a `minlib` view. The incoming direction is the team's command grammar (`VERB { body } ( args )`, `A :: B`, `RETURN X`, `--flag`, `@agent`, `%Tag`), which the studio skill tabulates from the team's own messages and tokenises with a tested `grammar.py`.

## 5. Limits

- No usability measurement. The set is the output of a filter applied by one author and one referee, not a study.
- Torch's product is described from its own site and posts; the app itself was not used.
- The Hallmarks of Aging were updated to twelve hallmarks in 2023 (López-Otín et al., *Cell* 2023); the panel element takes any fixed list, and the ticket names the 2013 paper, so the demo uses its nine.
- Discord Activity hosting (WET-149) is not covered: the elements are built to run inside one (no outside loads), but no Activity is deployed here.

## Reproduce

```sh
python3 bio-interface-minlib/check.py   # needs network; exits 1 on any failed check
```
