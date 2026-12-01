# Ponytail, distilled: non-verbose programming for agents (WET-156, WET-133)

**Question.** [Ponytail](https://github.com/DietrichGebert/ponytail) (pinned at `ebd8654`) is a 52-line prompt that makes a coding agent write the smallest complete change. Which of its primitives are general, meaning they hold for any artifact an agent emits and not only code (WET-133: assimilate a source's primitives with the least loss of generality)? Which survive the MCHU-91 filter, the principles P0–P12 in [scaling-theory](../scaling-theory/scaling-theory.md)? And what do they say about A2A messages (WET-156)?

**Answer.**
- Ponytail reduces to six primitives: **scope**, **ladder**, **floor**, **check**, **disclose** and **debt** (§1). Five map onto existing principles (P0, P5, P6, P7, P9, P11, P12). The ladder is new. It is a rule for *what* to emit: the first option that fully works, in a fixed order that prefers what already exists.
- Ponytail's headline numbers hold. They recompute from its own per-task table to the stated rounding: −53% code, −26% cost, and cheaper on 30 of 38 tasks (§2). Correctness stays level where it was run: 87/90 hidden checks passed, against 86/90 without the skill, on the 18 surgical tasks.
- The saving depends on the task. On the surgical hidden-check tasks Ponytail keeps 70% of the code and 99% of the cost. On small apps it keeps 24% of the code and 48% of the cost. Every task on which Ponytail costs more is a hidden-check task with a baseline of 21 lines or fewer. Across tasks, the log cost ratio moves 0.45 times as far as the log line ratio: the agent still reads the repository.
- Terse words are not the mechanism. Caveman (terse prose) and Ponytail used about the same tokens, but Ponytail wrote 47 lines of code where caveman wrote 117. Ponytail's replies are 30% shorter, but a blind judge did not prefer them to the no-skill replies (82 : 106, p = 0.09). It did prefer them over the previous Ponytail (110 : 67), mainly because Ponytail 5 ends with what it skipped. What pays is less *new* artifact plus a statement of what was not checked, not fewer words.
- **Filtered principle (P13, proposed).** Emit the first artifact that fully works, preferring one that already exists. Never cut the floor. Expect savings only where the default over-builds. Its evidence is from code; for messages and plans it is a hypothesis.
- **A2A.** The same ladder applied to a message puts plain text ahead of a new tensor kind. In E6 the full-context text the oracle reads averages 342 B (at most 628 B). One float16 vector is 1,152–1,792 B. The full-text arm scores 0.336 and text plus vector 0.265. So the full text uses fewer bytes and scores higher. What the vector saves is receiver prefill (4 words instead of about 60), not bytes (§4). Draft 1 sends the full text and the vectors, so it saves neither.

Every figure quoted from Ponytail, and every derived number, is checked by [`check.py`](check.py) (standard library; it fetches the Ponytail files at the pinned commit). The wire bytes come from [`wire.py`](wire.py), and its output is [`wire.txt`](wire.txt).

## 1. Primitives

Ponytail's rules (`skills/ponytail/SKILL.md`) group into six primitives. The general form replaces "code" with "artifact": a diff, a message, a plan or a proof.

| | Ponytail form | General form | MCHU-91 filter |
|---|---|---|---|
| **scope** | "List every place your change must reach: callers, tests, fixtures, config, exports." | Before emitting, list every consumer the artifact must reach and what it could break for them. | **keep**, as P12's overlap search applied to the artifact's consumers |
| **ladder** | Take the first option that fully works: does it need to exist, already in this codebase, standard library or platform, installed dependency, one line, the minimum. | Emit the first sufficient artifact in a fixed order: none, a reference to one that exists, a standard form, an installed one, the shortest readable one, the minimum new one. | **keep, new**: P0 (constructions, not search) and P7 (send only what can change the answer) are special cases, see below |
| **floor** | "Never cut: validation at trust boundaries, error handling that prevents data loss, security, accessibility, the calibration real hardware needs, anything the user asked for." | Some properties are constraints, not costs. The minimisation runs only over artifacts that keep all of them. | **keep**: P9 (the text record) and P5 (provenance) are on the floor for messages |
| **check** | New non-trivial logic leaves "one small test or an assert-based self-check". | Logic that can be wrong leaves a cheap exact check behind. | **merge into P6** |
| **disclose** | End every reply with "what you skipped or did not check, and any risk the user must know". | Every artifact states what was not checked. | **merge into P5 and P12** ("a deferred suite is never a pass") |
| **debt** | `shortcut: <the limit>, <when to upgrade>`; `/ponytail-debt` flags any marker that names no trigger. | A known limit is recorded with the condition that should lift it. | **merge into P11 and P12**: a limit carries its own stop test, the way a plan carries the revision it used |

**Why the ladder is new.** P0 says to use fixed constructions instead of searching, and P7 says to send only what can change the answer. Both are rungs of one order: does it need to exist (P7), and does a construction already exist (P0). The ladder adds the rungs between them (a standard form, then an installed one) and the order itself. The order makes the choice a lookup instead of a search: stop at the first rung that holds. That is P0 applied to the agent's own output.

**Rejected or not carried over.**
- "Fewest tokens" as the goal. Ponytail says so itself: "The rule was never 'fewest tokens.'" The caveman comparison and the reply judge (below) agree.
- The levels (`lite`, `full`, `ultra`) are a dial on one rule, not a primitive. `ultra` ("question the request") is P12's stop test asked before work starts.
- The band, the board, the hooks and the installers are delivery. They carry no rule.

## 2. What the numbers say

All of this comes from Ponytail's agentic benchmark (`benchmarks/results/2026-10-07-agentic.md`): Opus 5.5 in Claude Code, 39 tasks, 5 runs each. Bash is disabled for every arm, so it "measures what the agent writes, not what it can debug". `check.py` parses its per-task table of medians and recomputes the headline figures from it.

| vs no skill, geometric mean of per-task ratios | stated | recomputed |
|---|---|---|
| Ponytail 5, lines of code | −53% | −52.6% |
| Ponytail 5, cost | −26% | −25.9% |
| Ponytail (v4.13), lines of code | −48% | −47.7% |
| Ponytail (v4.13), cost | −16% | −16.4% |
| Ponytail 5 cheaper on | 30 of 38 tasks | 30 of 38 |

One task (`vibe-md2html`) timed out without the skill. It has no cost ratio, so it is left out of both, as in the source.

**The saving depends on the task.** Each cell is Ponytail 5 as a share of no skill, geometric mean over the source's task types:

| task type | tasks | no-skill lines | lines kept | cost kept |
|---|---|---|---|---|
| hidden check | 18 | 3–203 | 0.70 | 0.99 |
| repo feature | 12 | 20–335 | 0.38 | 0.58 |
| learning example | 3 | 79–129 | 0.34 | 0.72 |
| small app | 5 | 124–285 | 0.24 | 0.48 |

- Bigger baselines are cut more, but baseline size and task type move together here, and a share of lines kept is coupled to its own denominator. So the table is by type, and no correlation with baseline size is claimed.
- 8 of 38 tasks cost more with Ponytail 5 than without it. All 8 are hidden-check tasks with a no-skill baseline of 21 lines or fewer. The prompt costs tokens to read, and on a task already at its minimum it buys nothing. The source saw the same "floor effect" in its first benchmark.
- An OLS fit of the per-task log cost ratio on the log line ratio has slope 0.45 (95% CI 0.33–0.58, R² 0.59), so halving the code cuts cost by about a quarter. The agent still reads the code: the rule is "lazy about the solution, never about reading".

**Terse words are not the mechanism.** Caveman tells the agent to drop articles and filler. In the source's caveman benchmark (`2026-06-12-caveman-vs-ponytail.md`, n = 1 per cell), Ponytail v3 wrote 47 lines of code against caveman's 117, at 135.7k vs 138.4k tokens. The two skills spent about the same tokens, but on different things. In the October run Ponytail 5's replies are 30% shorter than no skill's. A blind judge preferred the no-skill replies slightly, 82 : 106 (p = 0.09). Against the previous Ponytail it preferred Ponytail 5's replies 110 : 67, and the judge's main reason was that Ponytail 5 "ends with what it skipped or did not check". So the reply gains from the disclosure line, not from being short.

**Checks do not get cut.** With Ponytail 5, 98% of the runs whose logic needs a test left one, against 68% without the skill. The agent's own tests caught 66% of injected bugs, against 46%. That gain comes from writing tests more often: where a test exists, it catches 69% against 77%, and Ponytail 5 also writes a test where none was needed more often (45% against 36%). Hidden checks passed 87/90 against 86/90 on the 18 surgical tasks; the other 21 tasks were scored by an LLM completeness judge only. The floor held while the code halved, but the tests are not stronger.

## 3. The filtered principle

**P13 (proposed). Emit the first artifact that fully works.**
- **Rule.** Before emitting code, a message or a plan, list its consumers (scope). Then take the first rung that holds: none, a reference to an existing one, a standard form, an installed one, the shortest readable one, the minimum new one. Keep the floor: validation at trust boundaries, data-loss handling, security, accessibility, the record and its provenance. End with what was not checked.
- **Evidence.** §2: −53% code and −26% cost at level correctness, with more risky logic tested (98% vs 68%).
- **Fails.** The saving depends on the task (cost kept 0.99 on hidden-check tasks). One model, one harness, measured by the skill's own author. Code size and cost were measured, not maintenance. Its evidence is single-agent code; applying it to messages and plans is untested. In MCHU-91 terms (scaling-theory §4) it serves the fleet (BLUE), whose goal is to cap per-agent cost and error. The swarm (RED) optimises for spreading conjectures fast, and the prompt's reading cost buys nothing on a task already at its minimum.

It sits with P7 and P0: P7 is its first rung for messages and P0 its second rung for designs.

## 4. In A2A terms (WET-156)

The ladder applied to one message:

| Rung | For a message | Already in the A2A notes |
|---|---|---|
| does it need to exist | send only what can change the receiver's answer | P7; the swarm's unchanged-input skip |
| already exists | send a reference (`tmap1:<root>`, a Helix pin) instead of the content | `latent-a2a.md` §1: maps are fetched by root, not inlined |
| standard form | an A2A `text` or `data` part, an existing refusal code | `latent-a2a.md`: "no new methods or states" |
| installed | an existing extension before a new one | — |
| one line | — | — |
| minimum new | a new part kind, only if the rungs above fail | the `latent` kind |

The floor for messages is the text record (P9), provenance (`origin_space`, `hop_count`, `state_rev`) and the trust-boundary refusals (`root_mismatch`, `relay_forbidden`). Disclosure needs no new field: the text part ends with what was not checked, because the text is the record.

**The wire test.** In E6 ([`a2a-comms-protocols.md`](../a2a-comms-protocols/a2a-comms-protocols.md) §3) a receiver gets the last 4 words, or the last 4 words plus one mapped float16 vector, or the whole chunk up to the position (the oracle). The ladder asks whether the standard form, plain text, already does the job, so it compares the wire bytes ([`wire.txt`](wire.txt), all 300 chunks at E6's positions):

| arm | on the wire | E6 accuracy (mean of 12 pairs) | receiver prefill |
|---|---|---|---|
| text only | 22 B (4 words) | 0.207 | 4 words |
| text + latent | 22 B + one vector of 1,152–1,792 B | 0.265 | 4 words |
| full text (oracle) | mean 342 B, max 628 B | 0.336 | about 60 words |

At every position the full-context text is smaller than one vector (`wire.py` asserts it), and it scores higher. So on bytes, rung 3 (send the text) beats rung 6 (a new tensor kind). What the vector buys in E6 is prefill: the receiver reads 4 words instead of all of them. Draft 1 does not get that saving. Its message carries the full text and one vector per word, and the A2A note says so: "None of these kinds saves prefill". So, as drafted, the extension adds bytes and saves no compute. It earns its place only in a form that sends less text than it replaces, as E6 does, and that form should be judged as a compute trade: receiver prefill saved, against sender encoding and wire bytes. A multi-span or KV-summary kind would have to beat sending the text on this table first.

## 5. Limits

- Every Ponytail number is the author's own benchmark (one model, Claude Code, 5 runs). `check.py` checks that the summary matches the table, not that the table is right.
- The caveman comparison is n = 1 per cell.
- `wire.py` averages over all 300 chunks; E6 accuracy is on the held-out chunks only. The byte figures are raw UTF-8 and float16, with no A2A framing: base64 in a JSON part adds a third to the vector (1,536–2,390 B), which widens the gap.
- The wire bytes use UTF-8 text and float16 vectors. int8 vectors (576–896 B) would still be larger than the mean oracle text. A longer context would make the text arm grow while the vector stays fixed: at 342 B for a mean of about 60 words, one vector of the smallest model is worth roughly 200 words of this corpus. Above that, the vector wins on bytes too, so the §4 byte verdict holds for short contexts like E6's, not in general.
- P13 is proposed, not added to scaling-theory. It has no measurement on agents talking to each other, only on agents writing code.

## Referee

A Fusion pass (`google/gemini-4-neon` through OpenRouter) read this note, `check.py`, `wire.py` and the sources. Its findings changed the note: the baseline-size bins and their correlation became a task-type table (size and type are confounded, and a ratio is coupled to its denominator), the cost fit is now stated as a ratio-on-ratio fit with its interval, the test gain is split into how often tests are written and how often they catch bugs, the hidden checks are scoped to 18 tasks, the disabled shell is stated, the byte verdict is scoped to short contexts with framing noted, and P13's evidence is restricted to code. The corpus download is pinned to a dataset revision.

## Reproduce

```sh
python3 ponytail-non-verbose-programming/check.py      # needs network (fetches ponytail @ ebd8654); exits 1 on any failed check
cd ponytail-non-verbose-programming && ../.venv-a2a/bin/python wire.py > wire.txt   # pyarrow only; venv as in a2a-comms-protocols
```
