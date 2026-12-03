# First principles: one home per rule

**Question.** WET-170: consolidate the first-order logic of the whole stack and remove tautologies and redundancies. Which rules does the stack state more than once, and which say nothing beyond their definitions?

**Answer.**

- **53 rules** across research (P0–P17), web (contract §13 S1–S7 and the axioms of `web.md`, `dna.md`, `tensor.md`), helix (contract §3, `docs/organize-stack.md`) and catalog (§6, `systems/dah-2.md`, `systems/record-traces.md`), each written once as a closed formula in [`rules.fol`](rules.fol).
- **5 tautologies.** helix's *Monoid* and *Join-semilattice*, and catalog's *commutative, associative, idempotent* merge (§6, DAH-2 §0, record-traces) are true of list concatenation and set union by definition. They are deleted; the definitions stay.
- **20 redundancies.** Each follows from a rule that stays (table below). 14 are copies of web's stack laws S1–S7 in format pages and stack maps; 6 are principle clauses that are another principle applied to one case.
- **28 rules stand**, consistent with each other and with the 14 definitions (Z3 finds a model).
- [`check.py`](check.py) reproduces every verdict; its last run is [`check.txt`](check.txt).

## 1. Method

1. **State.** One line per rule: `ID @home : formula`, in janeway's FOL grammar (`janeway fol` accepts all 67 lines). `D.*` lines are definitions: the vocabulary, such as "`dna1`, an oligo and a tesseract target are called DNA" or "an exact check is a re-derivation run by the receiver".
2. **Duplicate.** Same canonical form (bound variables renamed in order) as an earlier line.
3. **Tautology.** The definitions alone prove it: `D ∧ ¬φ` is unsat.
4. **Redundant.** From the last line to the first, `D ∧ (rules still standing) ∧ ¬φ` is unsat; then φ is dropped. Homes are listed first, so the copy goes and the home stays. The set that stands proves every dropped rule, and no standing rule follows from the others.
5. **Unknown.** A solver call that times out (2 s) keeps the rule. A kept rule is "not shown redundant", not "shown independent". Which calls time out varies with machine load, so the `?` lines in `check.txt` vary between runs; the verdicts did not across three runs.

## 2. What goes

| Rule | Where | Follows from | Edit |
|---|---|---|---|
| Monoid | helix contract §3 | definition of a list | delete |
| Join-semilattice | helix contract §3 | definition of a set | delete |
| Commutative, associative, idempotent | catalog contract §6, `systems/dah-2.md` §0, `systems/record-traces.md` | definition of a set | delete the sentence |
| Refusals are codes | web `web.md` A4, `dna.md` A6 | S6 | delete |
| One alphabet's "no layer repairs" | `dna.md` A1 | S6 | delete the clause |
| A sequence root never stands in for a web root | `dna.md` A2, `tensor.md` A4 | S3 | point to S3 |
| Bases live in sequence files only | `dna.md` A3, `tensor.md` A6 | S4 | delete, keep one-hot |
| Every constraint is a subset | `dna.md` A4 | S1 | delete |
| Two-way or a view | `dna.md` A5, `tensor.md` A5 | S5 | delete, keep what is exact in a map |
| One map per object | `tensor.md` A1 | S7 | delete |
| Rules S1–S7 in prose | web `docs/organize-stack.md` | S1–S7 | point to §13 |
| No bases, One name per value | helix `docs/organize-stack.md` | web S4, S3 | point to web §13 |
| P1 "measure levels" | scaling-theory | P4 | delete |
| P3 above 20 agents | scaling-theory | P2, P8 | point to P2, P8 |
| P12 record gate | scaling-theory | P6 | point to P6 |
| P15 recall is not a plan | society-of-mind | P11 | none: its tension table already defers to P11 |
| P17 check the message | helix wiki-comms-protocol | P5 | P5 applied to messages |

## 3. What stands

| Layer | Rules | Home |
|---|---|---|
| stack | S1, S3, S4, S5 (cipher, pool, view), S6, S7 | web `docs/follow-agent-contract.md` §13 |
| helix | no duplicates, edit on the current root | helix `docs/follow-agent-contract.md` §3 |
| design, topology, agents | P0, P1, P2, P3 (n ≲ 20 only), P4 | `scaling-theory` |
| checking, comms, coordination | P5, P6, P7, P8, P9, P10, P11, P12 (without the gate), P13 | `scaling-theory` |
| society, authority | P14, P15 (store only), P16 | `society-of-mind`, `ww-network-primitives` |

**P17 is retired as a principle.** Its formula follows from P5 once "an exact check" is read as a check the receiver runs on content re-derived from source, which is how P5's anchors (a tool, a checker, a re-sum) work. The P = NP argument that motivated it stays in helix's note as the reason P5 cannot be met by a signature.

## 4. Limits

- **The encoding is a choice.** P0–P16 are empirical or design rules. Their formulas name only the clause that matters (who may escalate, what a message must carry), so a verdict holds for that vocabulary, not for every reading of the prose. The definitions are explicit in `rules.fol` so a reader can reject one and rerun.
- **Not every law is encoded.** helix H1–H9, M1–M5 and catalog §8 predicates are checker conditions, one per failure; none is written twice in a way the review found. S2 (one root rule) and "fixed once committed" are not encoded; they are restated in `dna.md` and helix and stay.
- **Proof, not falsification.** Z3 proves entailment; it does not test the rules against data. The sibling notes' `check.py` files remain the evidence for each principle.

## Reproduce

```sh
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
JANEWAY=path/to/janeway .venv/bin/python check.py > check.txt   # about 4 minutes; JANEWAY optional
```
