# Society of Mind, distilled: primitives for scaling agents (WET-159, WET-133)

**Question.** Marvin Minsky's *The Society of Mind* (1986) models a mind as a society of small agents, none of them intelligent. Subject "SCALING AGENTS": which of its primitives are general enough to hold for a swarm or fleet of LLM agents (WET-133: assimilate a source's primitives with the least loss of generality)? Which survive the MCHU-91 filter, the principles P0–P12 in [scaling-theory](../scaling-theory/scaling-theory.md) (P13 is proposed in [ponytail](../ponytail-non-verbose-programming/ponytail-non-verbose-programming.md))? And what is new?

**Answer.**
- Seventeen primitives (§1). Eleven merge into existing principles, two are new and are proposed as **P14** and **P15** (§3), and four fall outside P0–P12 without being worth a principle yet. The book's chapters on the self, consciousness, emotion and humour are omitted: they explain human experience rather than give a rule a swarm can follow. Frames, trans-frames and micronemes are not covered here either.
- **P14, noncompromise (proposed).** When an agency's subordinates disagree past a deadline, do not average them. Hand control to a different, independent agency. Minsky's rule is preemption: a competing goal takes over and the conflicted agents are dismissed. P14 adapts that into escalation to an arbiter. Today's principles average (P1–P3) or escalate on a failed check (P6); neither has a rule for a conflict that persists *without* a failed check.
- **P15, K-line recall (proposed).** Record the roster and configuration of agents that solved a problem, keyed by the problem. Recall it for a similar problem before searching. It is a warm start learned from the swarm's own verified history. It complements P0's fixed constructions rather than being one.
- **Convergences.** B-brains are P12's separate reviewer slot. Papert's principle is P0's "then upgrade the architecture". Minsky's polyneme (one signal, a learned effect in each receiver) is P9's pool vector with a decoder per agent; his isonome (one signal, the same built-in effect everywhere) is a fixed protocol field, such as a revision tag or a stop signal, which P9 leaves implicit.
- **One open tension.** Minsky calls random wiring "a bad idea" (20.9); P2 routes on random graphs. The two refer to different layers, which matches scaling-theory §3: routing is random, while administrative groups (P8 squads, Papert's managers) are chosen by structure (§2).
- Nothing here is measured. Every primitive is a design idea from 1986, and both proposals are hypotheses until the experiments in §5 run.

**Source.** The full text as formatted for the web by Dylan Holmes at [aurellem.org/society-of-mind](http://aurellem.org/society-of-mind/) (one page per essay; formatting under CC BY-NC-SA 3.0; text © Marvin Minsky). It was cross-checked against the OCR of the 1988 Touchstone edition on the [Internet Archive](https://archive.org/details/marvin-minsky-the-society-of-mind): `check.py --ia` finds 14 of the 31 quotations there verbatim, which is informational only, since the OCR is noisy. Pages were converted with [markitdown](https://github.com/microsoft/markitdown) for reading. No book text is committed. Every quotation below is cited by essay number and checked verbatim against the live page by [`check.py`](check.py) (standard library). The site serves HTTP only, so the checker pins each page by its SHA-256. The ticket's original link is a 50-slide student summary (MIT MAS.S63, Fall 2015). It is not quoted here, because 26 of its slides are image-only.

## 1. Primitives

Each row gives Minsky's form (essay number), the general form for agent societies, and the result of the MCHU-91 filter: **merge** into an existing principle, **new** (proposed in §3), or **outside** P0–P12 (true, but not a scaling rule).

| | Minsky's form | General form | Filter |
|---|---|---|---|
| **agent** | "If each does its own little job, the really big job will get done by all of them together" (1.3) | Intelligence is a property of the society, not of any member. Keep each member's load within what it can handle. | **merge into P4**, for the load bound only; how to decompose the job is not in P4 |
| **heterarchy** | "when two agents need to use each other's skills, then neither one can be on top." (3.4) | Agents call each other in cycles, so the control graph is not a tree, and re-entrant calls need saved state. | **outside**: P1–P2 cover non-tree *communication* graphs, not cyclic *control* |
| **noncompromise** | "The longer an internal conflict persists among an agent's subordinates, the weaker becomes that agent's status among its own competitors." (3.2) | A conflict that persists costs its supervisor control, and another agency's goal preempts it. The conflict is not split. | **new → P14** (adapted from preemption to escalation) |
| **cross-exclusion** | A central marketplace of urgencies "is prone to fall into a funny, fatal indecisiveness"; with mutual inhibition "the most active agent will quickly lock out all the others" (16.4) | Arbitrate between competing goals by lock-in with hysteresis, not by re-bidding every step. | **merge into P14** (its mechanism) |
| **B-brain** | B sees only A. "A appears to be repeating itself. Make A stop. Do something else." (6.4) | A reviewer watches the worker's trace, not the world, and owns the stop test. | **merge into P12** (separate producer and reviewer) and P6 |
| **internal communication** | "we overestimate how much we actually communicate"; "we can often indicate which sorts of thoughts to think, even though we can't express how they operate" (6.12) | A message points at structure the receiver already has. It does not transfer the sender's internals. | **merge into P7** and P13's reference rung |
| **credit** | Minsky weighs local reward (credit for doing what the supervisor asked) against global reward, which needs "machinery to find out which agents are connected all the way to the original goal by unbroken chains of accomplished subgoals" and is so parsimonious that "agents will often learn nothing at all from their experiences." (7.7) | Credit for the top-level goal needs a provenance chain from goal to action. Local credit is cheap but can reward work that served no one. | **merge into P5** (agreement or local success is not correctness; keep provenance) |
| **difference-engine** | "Each subagent must act in a way that tends to diminish the difference that aroused it." (7.8) | A goal is a desired state plus a measured difference. Work stops when the difference is zero. | **merge into P12** (objective and stop test) |
| **K-line** | "we memorize what we're thinking about by making a list of the agents involved in that activity" (8.1) | Memory is the roster and configuration that solved a problem. Recall re-activates it. | **new → P15** |
| **level-band, default** | "we make strong connections at a certain level of detail, but we make weaker connections at higher and lower levels"; "Default assumptions, once aroused, stay active only when there are no conflicts." (8.5); frames inherit this, since "default assumptions make weak images" (24.4) | A recalled memory has a firm core and weak defaults at its fringe. Fresh evidence overrides a default without counting as a conflict. | **merge into P15** (how a recalled configuration is held) |
| **Papert's principle** | "Some of the most crucial steps in mental growth are based not simply on acquiring new skills, but on acquiring new administrative ways to use what one already knows." "The choice of agents for those groups is absolutely critical." (10.4) | Scale by adding a management layer over existing agents, and choose its groups by structure. | **merge into P0** ("then upgrade the architecture") and P8 |
| **recursion principle** | "When a problem splits into smaller parts, then unless one can apply the mind's full power to each subjob, one's intellect will get dispersed and leave less cleverness for each new task." (15.11) | Do not split one agent's budget across subtasks. Reuse the full agent serially and checkpoint its state. | **outside**: an engineering rule for one agent, not a fleet law |
| **robustness** | Duplication: with every function in ten agents and half destroyed, loss is "less than one chance in a thousand" (2⁻¹⁰ = 1/1,024, `check.py`). Accumulation is separate: several different ways to do one job. "So accumulation — the very simplest kind of learning — provides both robustness and versatility." (18.9) | Duplicate for fault tolerance (copies fail independently); accumulate diverse methods for coverage. | **outside**: P6's ladder escalates to a dearer model on a failed check, which is neither |
| **isonome / polyneme** | "An isonome has a similar, built-in effect on each of its recipients." "A polyneme has different, learned effects on each of its recipients." (22.2) | Fixed protocol fields with one meaning everywhere, versus content that each receiver decodes in its own way. | **merge into P9**: the pool vector with per-agent decoders is a polyneme; isonomes are fixed protocol fields |
| **censor / suppressor** | "Censors avoid this waste of time by interceding earlier." The cost is that "an early-acting censor must learn to recognize all the states of mind that might precede it" (27.3) | A check at the action boundary (suppressor) is cheap to state and costs a replan. An early filter (censor) saves the replan but must remember every route to the bad state. | **merge into P6, P11** (the P11 gate is a suppressor) |
| **paranome** | "certain pronomes can operate in several different realms at once" (29.3) | One control pointer binds the same role across several specialists' frames at once. | **outside**: closest to a shared handle (P9, P11), but Minsky's paranome is control, not data |
| **diversity** | "The power of intelligence stems from our vast diversity, not from any single, perfect principle." (30.8) | Heterogeneous fleets: several models and several methods per job. | **merge into P4, P6** (load and price are per model) |

**Not carried over.**
- Defaulting to fallbacks that always apply. Minsky warns against it himself: "You must also be particularly wary of methods you can always use" (14.4), and "It isn't any accident that the things that we can always do are just the ones we should rarely do." (14.4) P12's stop test already covers this.
- Minsky's caution about tiny agents: "Those tiny mental agents simply cannot know enough to be able to negotiate with one another" (3.2). LLM agents can negotiate. That makes noncompromise a choice for them, not a necessity, so P14 is stated as a policy with a deadline (§3).

## 2. Tensions

| Tension | Resolution |
|---|---|
| Minsky on random wiring: "most researchers have proposed wiring the connections at random"; "However, this seems to me a bad idea" (20.9). P2 routes on random d-regular graphs. | Different layers. Minsky's objection is that a sender cannot learn to exploit a specific receiver. That applies to administration (who manages whom, P8 squads, Papert grouping), not to mixing (P2). Scaling-theory §3 reaches the same split from the other side: "The best graph for P2 can be the worst complex for P8". |
| Noncompromise (P14) vs consensus by averaging (P1–P3) | Averaging is compromise. It is right for numeric estimates with independent noise. For categorical or plan-level disagreement the mean may not be a valid answer at all. P14 applies only where the answer space has no meaningful mean. |
| Paranomes share live state vs P10 (never forward derived state) | A paranome is a shared handle read in place, not a relayed copy. P10 holds if the handle is a pinned object with a revision (P11), and each specialist re-derives its own view from it. |
| Censors save time but grow memory (27.3) vs P6 (cheap local check) | Default to suppressors: P11's gate at the action boundary. Promote a pattern to a censor only after it has been blocked often enough to pay for remembering its precursors. |
| P15 recall vs P11 freshness | A recalled roster is evidence from an old revision. It is a starting configuration, not a plan, and the action-boundary gate still applies. |

## 3. Proposed principles

**P14 (proposed). Noncompromise: a persistent conflict transfers control.**
- **Rule.** When an agency's members disagree on a categorical answer or a plan, give the conflict a deadline in rounds or tokens. If it is not settled by then, do not average or vote it away. Hand the decision to a different, independent agency: another model, a checker or a human. (Minsky's version is cruder: a competing goal preempts, and the conflicted agents are dismissed.) Record the conflict as the hand-off's input. Use lock-in with hysteresis (16.4) so control does not flip back and forth each round.
- **Why new.** P6 escalates when a *check fails*. P14 escalates when agreement fails *and no check exists*: this is the case P5 warns about, without a rule for what to do.
- **Evidence so far (indirect).** The `mode` probe in graph-scaling-laws §8.2 shows what a categorical conflict does without P14. Local plurality "freezes on sparse graphs even with exact agents" (R12), and a check ladder "fixed individual replies but not the dynamics". R12's remedy (average one-hot counts) turns the conflict back into a mean. P14 is the alternative for answers that have no mean, such as plans.
- **Fails.** It is untested. On numeric tasks with independent noise, averaging is optimal and P14 would only add cost. With a weak deadline it degenerates into letting whoever speaks last win.
- **MCHU-91.** Fleet (BLUE): resolve fast with a short deadline. Swarm (RED): keep the conflict longer, since a persistent disagreement is a signal worth spreading.

**P15 (proposed). K-line recall: remember who solved it.**
- **Rule.** When a configuration (roster, topology, prompts, models) solves a problem and passes its exact check (P5), store it keyed by the problem's features, pinned like any other artifact. For a new problem, recall the nearest stored configuration and start from it before any search. Level-bands apply: the core of the configuration is a strong link; peripheral settings are defaults that the new problem may override.
- **Why new.** P0 prefers fixed constructions over search, but those come from theory. P15 adds a learned warm start from the swarm's own verified history, alongside P0's constructions, not as one of them.
- **Fails.** It is untested. Recall can lock in a configuration that was right for an old revision (P11) or an old model (P4). Store only configurations that passed an exact check, and re-measure P4's curve on recall.

Neither principle is added to scaling-theory.

## 4. Bridge to LLM societies

[NLSOM](https://arxiv.org/abs/2305.17066) (Zhuge, Schmidhuber et al.) builds Minsky-style societies of neural networks that talk in natural language, "having up to 129 members". It asks the question P14 turns on: "What would be the (dis)advantages of having a monarchical rather than a democratic structure?" A hypothesis, not checked against the paper's body: a democracy averages or votes (P1–P3), and a monarchy may behave like noncompromise with one standing arbiter, or simply like a fixed coordinator. NLSOM uses natural language as the shared interface, which is P9's text record (the isonome). This note quotes only the abstract.

## 5. Open questions

1. **P14 on categorical tasks.** Rerun the `mode` probe (graph-scaling-laws §8.2, `swarm/suites/mech-mode.json`) with a deadline-and-hand-off arm against plurality and against R12's counts, at equal tokens.
2. **P15 hit rate.** Over the existing ledgers (`graph-scaling-laws/swarm/ledger`), how often would the nearest past configuration have matched the proposer's best pick, and at what cost saved?
3. **Monarchy vs democracy.** NLSOM's question at n ≈ 10², with P8 squads as the "parliament".
4. **Censor promotion.** At what block rate does an early filter pay for its memory (§2)?

## Referee

A Fusion pass (`google/gemini-4-neon` through OpenRouter) read this note, `check.py`, the P0–P12 text and the twenty cited essays. Its findings changed the note:
- 7.7 is now stated as Minsky's local-versus-global trade-off. P11 was dropped from the credit row.
- P14 is marked as an adaptation: Minsky's noncompromise is preemption by a competing goal, not escalation to an arbiter.
- Text is no longer called an isonome. Only fixed protocol fields are.
- In 18.9, duplication and accumulation are separated, and robustness no longer merges into P6's ladder.
- Four rows moved to **outside** (heterarchy, recursion, robustness, paranome), because P1–P2, P4 and P9/P11 do not cover them. Level-bands now merge into P15.
- P15 is a warm start beside P0, not an instance of it. The NLSOM mapping is marked as a hypothesis, and the omitted chapters are named instead of dismissed.
- `check.py` now checks each quotation against the essay cited right after it, and fails on any quoted string in the note that it does not verify.

## Reproduce

```sh
python3 society-of-mind/check.py          # fetches each cited essay from aurellem.org and the NLSOM abstract; exits 1 on any failed check
python3 society-of-mind/check.py --ia     # also report which quotations appear in the Internet Archive OCR (informational)
pip install 'markitdown[pdf]' && markitdown http://aurellem.org/society-of-mind/som-3.2.html   # how the pages were read
```
