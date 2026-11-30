# Problem Theory: subindex, query, frame and definition (WET-158)

**Question.** What does Casares's Problem Theory say, paper by paper; does it support a "hill-climbing" reading of evolution as recursion over problem spaces; and what thinking frame does it give for scaling intelligence (MCHU-95)?

**Answer.** Problem Theory builds a whole ladder from one definition. A problem is a set given by a condition; a resolution turns the condition into the set of its solutions. There are three primary ways to resolve (routine, trial, analogy). Applying them to the metaproblem ("which resolution works?") adds two more (meta-trial, meta-analogy), and there is only one meta level. Each way is carried by a resolver type: mechanism → adapter → perceiver → learner → subject. The last one is a universal Turing machine. Casares reads the ladder as the path evolution took. Read as search, it is a hill climb over resolver types, not over solutions: each step needs one condition and buys a strictly larger set of resolvable problems. The ladder ends because a Turing complete subject can run every resolution, so no further level is needed.

For scaling agents the frame gives four rules (§3.3): name the resolution type each component runs; move work down the ladder (from trial to analogy) when a model is good enough; pay for meta-search only when the analogy fails; and treat the verifier as part of the problem statement, because what a checker can express is a smaller class than what a search can resolve (E ⊂ R).

Sources are the Figshare PDFs pinned in §1. *Problem Theory* is cited by section (§x.y.z) from the 2017-05-01 version. Where the 2024–2026 papers revise it, the revision wins (§1.2). Every quotation is checked by [check.py](check.py) `--sources`. Claims marked **[interp]** are this note's reading, not Casares's.

## 0. Vocabulary

| Term | Casares's definition | Ref |
|---|---|---|
| problem π | a condition on a set of candidates: π = x? P(x), with P : S → B | PT §3.1.4 |
| solution set Σπ | the candidates that satisfy P; the problem read by extension | PT §3.1 |
| resolution | a procedure from π to Σπ: "a resolution is a transition from uncertainty to certainty" | PT §2.3 |
| routine Rπ | the known solutions: Rπ = Σπ | PT §3.3.1 |
| trial Tπ(S) | test every s ∈ S: Tπ(S) = { s ∈ S \| P(s) } = S ∩ Σπ; on the whole of S it "is an exhaustive search" | PT §3.3.2, §3.3.5–6 |
| analogy A | map π to an easier problem, resolve that one, translate back: A ∘ ℜ ∘ T_A; general form A ∘ T_Aπ(S) ∘ T_A | PT §3.4.12 |
| metaproblem Mπ | "which resolutions of π are valid?" Its solutions are resolutions; Mπ is solvable iff π is resolvable | PT §3.5.8, §3.5.12 |
| resolution types | routine, trial, analogy, meta-trial, meta-analogy | PT §3.6.8 |
| problem classes | unsolvable ⊂ finite ⊂ expressible ⊂ resolvable ⊂ all problems; expressible ≅ recursive, resolvable ≅ recursively enumerable | PT §4.4.4–6, §4.5.11 |
| resolver types | mechanism ℜ0 ∈ S, adapter ℜ1 ∈ S → B, perceiver ℜ2 ∈ S → S, learner ℜ3 ∈ (S → S) → B, subject ℜ4 ∈ (S → S) → (S → S) | PT §5.2–5.6 |
| range / power of a resolver | the problems it solves / the problems it resolves | PT §5.1.11–12 |

## 1. [subindex]problem-theory

### 1.1 The 17 papers

DOI prefix `10.6084/m9.figshare.`; "Latest" is the Figshare version on 2026-12-01. Order is the papers page's.

| ID | Paper | Group | First | DOI suffix | Latest | Thesis, in one line | Role |
|---|---|---|---|---|---|---|---|
| SP | Subjectivist Propaganda | Cognition | 2020-10-11 | 13076906 | v5 2023-12-30 | the case for subjectivism, written for physicalists | overview |
| TC | On Turing Completeness, or Why We Are So Many | Cognition | 2017-11-24 | 5631922 | v7 2023-07-27 | "Turing completeness is evolutionarily disruptive": software is cheaper than hardware, so one universal solver outgrows specialists | scaling |
| II | The Intention of Intention | Cognition | 2019-04-11 | 7928240 | v3 2021-12-31 | intention is primitive; subjects are resolvers of the survival problem | foundations |
| PR | Putnam's Rocks Are Clocks | Cognition | 2017-09-28 | 5450278 | v3 2020-05-13 | against Putnam: giving a computation a meaning itself requires computing | foundations |
| BL | Biolinguistics XXI: Semantics and Pragmatics | Cognition | 2019-11-30 | 11300558 | v3 2021-12-21 | after syntax, semantics and pragmatics: meaning, intention, cooperation | language |
| PT | Problem Theory | Mathematics | 2014-12-01 | 4956353 | v1 2017-05-01 | the core: problem, resolution, the five resolution and resolver types | **core** |
| CT | Proof of Church's Thesis | Mathematics | 2012-09-23 | 4955501 | v4 2023-03-21 | if our calculating capability is limited to a universal Turing machine with a finite tape, Church's thesis is true (Post's 1936 program) | computability |
| EI | Errors in Infinite Computations | Mathematics | 2021-02-04 | 13686439 | v4 2023-03-01 | objects to a claimed physical hypercomputer (Shagrir & Pitowsky's HM) that decides self-halting | computability |
| GT | Gödel Incompleteness and Turing Completeness | Mathematics | 2024-03-21 | 25434994 | v5 2024-11-11 | "every Turing complete language is Gödel incomplete" | **revision** |
| AP | Avoiding the Paradoxes | Mathematics | 2025-02-22 | 28457378 | v3 2025-09-30 | applies GT's linguistic, computing view to the set-theoretic paradoxes and their axiomatizations | revision |
| UN | On Unprecise Numbers | Mathematics | 2025-06-06 | 29066705 | v3 2025-10-20 | in a complete language syntax is decidable and semantics is not; unprecise numbers are the semidecidable ones | revision |
| UT | A Universal Turing Machine | Mathematics | 2026-06-26 | 32261133 | v4 2026-10-08 | three small universal machines (MMo, MMr, MMc), run in Lua in `ramoncasares/UTM` | **executable** |
| SE | Syntax Evolution: Problems and Recursion | Linguistics | 2013-12-26 | 4956359 | v2 2019-06-30 | syntax and problem solving co-evolved in humans towards Turing completeness | **evolution** |
| UG | Universal Grammar Is a universal grammar | Linguistics | 2014-04-11 | 4956764 | v2 2022-08-31 | the human language faculty is a universal grammar in the computing sense | language |
| MR | Merge Is Not Recursion | Linguistics | 2017-05-01 | 4958822 | v5 2023-11-22 | Merge alone is not recursion: "Merge by itself does not iterate" | recursion |
| OR | On "On Recursion" | Linguistics | 2017-06-09 | 5097691 | v3 2019-05-31 | linguistics should keep the mathematical (Turing) meaning of recursion | recursion |
| CH | A Complete Hierarchy of Languages | Linguistics | 2018-04-11 | 6126917 | v6 2022-12-12 | a hierarchy of languages up to the complete ones; "in every complete language, there is an inexpressible program" | language |

Reading order for the frame below: PT, SE, TC, GT, UN, UT. The rest supports it.

### 1.2 Where later papers revise *Problem Theory*

The PT page on the site lists four revisions made after GT. They narrow §4 of PT and leave the definitions and the resolver ladder of §2, §3 and §5 untouched.

| PT 2014/2017 | Revised (listed on the PT page, after GT) | Effect here |
|---|---|---|
| infinite computations treated loosely | paradoxes are non-halting computations, e.g. `liar() = return( not liar() )` | Russell-style objections to §3 go away |
| Turing completeness without data | the notation includes the data encoding (GT) | "subject = universal machine" (§5.6.8) must name its encoding, as UT does |
| predicate and condition used as synonyms | "program halting is a condition that cannot be expressed as a predicate" | a checker is a predicate; some problems have a condition but no predicate |
| express and define used as synonyms | distinguished | expressible (decidable) ⊂ definable |

The third row is what the frame in §3 uses: a resolution can stop on a condition that no checker can state.

### 1.3 The executable anchor

*A Universal Turing Machine* gives three machines: MMo (8 symbols, 24 states, after Minsky 1967), MMr (9 symbols, 31 states) and MMc (9 symbols, 44 states, which emulates any Turing machine). The code is `ramoncasares/UTM` at `2c68e946a561c1b6657d865dc021e7a3deb0d4b4`. It is the one place where the endpoint of the ladder, the subject ℜ4[u] = U, exists as code you can run.

## 2. [query]evolution:recursion(problems)

The ticket asks: EVOLUTION, mechanism(recursion), objects(problem_spaces), read as hill climbing.

### 2.1 What Casares says

1. **Recursion is built into resolution.** Governing a trial is itself a problem, and so is applying an analogy, "da capo" (PT §2). Analogies chain, and "Using only analogies we cannot resolve any problem" (PT §3.4): the recursion must end in a routine or a trial.
2. **The recursion has one meta level.** "There is only one level of problem meta-ness" (PT §3.6.7): the metaproblem of a metaproblem is again a metaproblem, so the five resolution types are complete.
3. **Evolution climbs a ladder of resolvers.** "The series of improving resolvers has five elements: mechanism, adapter, perceiver, learner, and subject." Each type contains the one before it, {ℜ0} ⊂ {ℜ1} ⊂ {ℜ2} ⊂ {ℜ3} ⊂ {ℜ4} (PT §5.7.1). Each step pays off only under one condition (table below). Given "that a bigger range means more survival opportunities, that software is cheaper than hardware" and that fitness pays for the added complexity, "the evolution of resolvers is directed" and ends at the Turing complete subject (PT §5.7.4). Thesis: "We are the result of an evolution of resolvers of the survival problem" (PT §5.7.5).
4. **Language is the medium of the top rung.** "Syntax and problem solving co-evolved in humans towards Turing completeness" (SE). Full problem solving needs "a functional semantics on an infinite tree-structured syntax" (SE, TC). Merge alone is not enough (MR). Intermediate languages sit "near and uphill Turing completeness" (TC §4.7).
5. **The top rung is disruptive.** "Turing completeness is evolutionarily disruptive" (TC): one universal resolver reprograms itself instead of growing new hardware.

| Step | Resolver gains | Step condition (PT) | What it does |
|---|---|---|---|
| ℜ0 → ℜ1 | a condition on behaviours, S → B | adapter condition s ∈ S (§5.3.6) | trial and error in the world: "If the current behavior were not satisfying the adapter condition P, which is interpreted as an error, then the adapter would change its behavior trying another one in S." |
| ℜ1 → ℜ2 | a model, S → S | perceiver condition: the model is close to the identity i (§5.4.6) | "a perceiver executes the trial and error inside itself"; "errors are only simulated errors" |
| ℜ2 → ℜ3 | a condition on models, (S → S) → B | learner condition f ∈ F (§5.5.8) | meta-trial: "Perceiver success depends crucially on the analogy"; the learner picks another analogy when the current one fails |
| ℜ3 → ℜ4 | a transformation of models, (S → S) → (S → S) | subject condition: implements the functional identity u (§5.6.6) | meta-analogy: "the subject can test internally a resolution before executing it"; "Subject ℜ4[u] is a full resolution machine" |

### 2.2 The hill-climbing reading [interp]

Casares never uses the phrase "hill climbing". The nearest he comes is "uphill Turing completeness" (TC). The reading below is this note's.

- **Hill climbing is one resolution type.** On problem π with score f : S → ℝ, hill climbing is a trial over a neighbourhood: from s, test N(s) = a(s) for a local analogy a : S → 2^S and accept s′ if f(s′) > f(s). In Casares's terms it is an adapter whose candidate set is generated by a perceiver: ℜ1[N(s) ∩ Σπ′] with π′ = "improves f". It is not a new type. It is a governed trial (PT §3.3.2 "governing the trial") whose order comes from an analogy.
- **Local optima are analogy failures.** The climb stalls when no neighbour improves f, so the local analogy a is wrong for this region. The cure Casares gives is the next rung: the learner keeps a set R of analogies and selects another "when the current one fails" (PT §5.5.12). That is a **metaheuristic**: a trial over neighbourhood operators. The cure after that is the subject: build a new analogy rather than select one (meta-analogy). That is a **hyper-heuristic or program search**.
- **Evolution climbs resolver space, not solution space.** The climb in PT §5.7.4 is over resolver types, ordered by range. Each step must be paid for by fitness on the survival problem, and each is guarded by a condition that holds only "in some environments". This is hill climbing with a strict partial order (inclusion of ranges) and a fitness gate per step. It has exactly four moves and a known global top, ℜ4[u].
- **Recursion is the mechanism; problem spaces are the objects.** Each rung turns the previous rung's *resolution* into an *object* to search over: behaviours S, then conditions on them, then models S → S, then conditions on models, then transformations of models. The ticket's `mechanism(recursion) objects(problem_spaces)` is Casares's §5 ladder: the objects are problem spaces of increasing type, and the mechanism is applying "resolve" to the output of "resolve".
- **The tower is finite.** Because there is only one meta level (PT §3.6.7) and the subject is universal (PT §5.6.8), an endless tower of meta-optimisers buys nothing past the subject. What keeps growing after that is software, the programs ℜ4[u] runs. This is TC's "why we are so many".

## 3. [formalize]metaheuristic-frameworks (MCHU-95)

Application: **Problem Theory for Scaling Intelligence.** Linked to [MCHU-95](https://linear.app/mchu001/issue/MCHU-95/research-frontier-frameworks) (frontier frameworks) and to the WET-157 principles in [scaling-theory.md](../scaling-theory/scaling-theory.md).

### 3.1 The frame

Every component of an agent system is a resolver of some type ℜk, applied to a problem π = (S, P). Scale moves along three separate axes:

| Axis | What grows | Casares's limit |
|---|---|---|
| **width** | more candidates per trial (samples, seeds, agents) | a trial is S ∩ Σπ: it never returns more than the routine (PT §3.3.5) |
| **depth** | better analogies, so fewer trials (models, constructions) | a perceiver is only as good as its model is close to the identity (§5.4.6) |
| **rung** | moving a component up the ladder (fixed → selected → synthesised procedures) | stops at ℜ4[u]; past it, only the program grows (§5.7.4) |

Checks are a fourth object, not an axis. A trial needs P to be computable, and only expressible problems have a decidable P (PT §4.4.6). The class of problems a system can *verify* is E, and the class it can *resolve* is R, with E ⊂ R strict in the unbounded case (PT §4.5.15). Casares notes that the bounded form of this gap is P vs NP: "the so called 'P = NP?' question" asks if E^p = R^p, the expressible and resolvable problems within polynomial time (PT §4.5.15).

### 3.2 Map to the frontier

alphaXiv searches on 2026-12-01 (keywords: metaheuristics, LLM evolutionary search, recursive self-improvement, Gödel machine, test-time compute, verifiers).

| Frontier system or finding | Resolver type [interp] | What it says for the frame |
|---|---|---|
| Best-of-n with a verifier; *Sample, Mix, or Verify?* ([2610.23255](https://www.alphaxiv.org/abs/2610.23255)) | adapter ℜ1: width | success needs a correct candidate **and** a verifier that picks it; real verifiers accept wrong answers and make correlated mistakes |
| Inference as tree search ([2608.30395](https://www.alphaxiv.org/abs/2608.30395)) | perceiver ℜ2: trial inside a model | errors are simulated, so they are cheap, and only as good as the model |
| LLMs as variation operators in metaheuristics ([2609.31649](https://www.alphaxiv.org/abs/2609.31649)) | perceiver ℜ2 as neighbourhood generator | the hill-climbing case of §2.2: the model is the analogy a |
| LLM evolutionary program search: AlgoEvo ([2609.15820](https://www.alphaxiv.org/abs/2609.15820)), AgenticEvolve ([2610.31326](https://www.alphaxiv.org/abs/2610.31326)), SeaEvo ([2604.24372](https://www.alphaxiv.org/abs/2604.24372)) | learner ℜ3: trial over programs or strategies | meta-trial; SeaEvo's "strategy space" is the learner's set R |
| *LLM Evolutionary Search Strategies Should be Compared by Tokens* ([2610.23977](https://www.alphaxiv.org/abs/2610.23977)) | ℜ3 vs ℜ1 at equal cost | at matched token budgets "the evolutionary advantage largely vanishes": evolution beats independent sampling by 5% or less on 12 of 15 task–method pairs. A rung is worth climbing only if it beats width at equal cost |
| *Evolution or Illusion?* ([2609.19799](https://www.alphaxiv.org/abs/2609.19799)) | width vs depth | the best seeds-to-iterations split, and even the ranking of strategies, changes with the budget |
| Centre bias in LLM algorithm design ([2611.35819](https://www.alphaxiv.org/abs/2611.35819)) | learner fitted to its checker | searched optimisers exploit optima placed at the centre of benchmarks: the learner learns P, not π |
| Darwin Gödel Machine ([2505.22954](https://www.alphaxiv.org/abs/2505.22954)) | subject ℜ4: rewrites its own resolver | replaces the Gödel machine's proofs with empirical validation on benchmarks, because proving a change beneficial "is impossible in practice": a meta-analogy checked by a trial |
| Red Queen Gödel Machine ([2606.26294](https://www.alphaxiv.org/abs/2606.26294)) | subject whose condition co-evolves | fixed evaluators assume a stationary criterion; co-evolving the evaluator moves the problem statement itself |
| *Verification and Self-Improvement in Agentic AI* ([2610.10611](https://www.alphaxiv.org/abs/2610.10611)) | E vs R | "A self-improving agent can find accepted solutions more often without expanding the tasks its verification interface can accept": search gains are not coverage gains |

### 3.3 Rules

R1–R4 restate WET-157 principles in Problem Theory terms; they add no new evidence.

| Rule | Statement | Problem Theory reason | WET-157 |
|---|---|---|---|
| **R1. Type every component** | label each module routine, trial, analogy, meta-trial or meta-analogy, and log which one produced each answer | resolutions differ in cost and failure mode, not in output (§3.6.8) | P5 (provenance), P11 |
| **R2. Prefer analogy to trial** | where a construction exists, use it, not a search: flatten | a good analogy turns a trial into a routine (§3.4); "the so called 'P = NP?' question" is exactly whether that is always possible within polynomial bounds | P0, Assumption A |
| **R3. Climb a rung only on failure, at equal cost** | add meta-trial (metaheuristics, evolutionary search) only after the current analogy fails a check, and compare against width at matched tokens | the learner exists to replace a failing analogy (§5.5.12); 2610.23977 | P6, P4 |
| **R4. The checker is part of the problem** | state π by its condition P, version P, and never let the searcher edit P unaudited | a trial returns S ∩ Σπ, so a wrong P gives a wrong Σπ; centre bias and co-evolved evaluators are both edits to P | P5, P8, P12 |
| **R5. Budget for E ⊂ R** | expect problems with a condition but no predicate; for them, report "resolved under budget b" and do not certify | halting "cannot be expressed as a predicate" (PT page, after GT) | P6, P10 |
| **R6. Grow software, not rungs** | once a component is a universal subject (an LLM agent with code execution), more rungs add nothing; scale the programs it runs and the checks on them | §3.6.7, §5.6.8; TC | P0, P9 |

On the P0 tension: WET-157 P0 forbids "search over configurations", while metaheuristics are searches. In this frame they do not conflict. P0 is R2: the default is analogy. Metaheuristics are R3: the fallback, at a measured price. Both sit under Assumption A, which in Casares's notation is the stance E^p = R^p. It is a design stance, as WET-157 already says, not a theorem.

## 4. [define]problem-class

Draft for [wetwarehq/problems](https://github.com/wetwarehq/problems). It lives here because this session has no write access to that repository. It follows PT §3 and the GT revisions.

```text
Problem      π = ⟨S, P⟩         S a set of candidates (the freedom), P : S → B the condition
             Σπ = { s ∈ S | P(s) }           its solutions
             written  π = x? P(x)
Resolution   ℜ : π ↦ Σπ, effectively calculable           (valid iff ℜ(π) = Σπ)
             type ∈ { routine, trial, analogy, meta-trial, meta-analogy }
Metaproblem  Mπ = ℜ? [ ℜ(π) = Σπ ]           solvable iff π is resolvable
Problem class  a set of problems closed under a stated property; the reference classes are
             Ŝ unsolvable ⊂ F finite ⊂ E expressible (P decidable) ⊂ R resolvable (Σπ r.e.) ⊂ P all
```

A problem is a single condition over a single candidate set. A **problem class** is a set of problems picked out by a property of ⟨S, P⟩. A record in `wetwarehq/problems` should carry:

| Field | Meaning |
|---|---|
| `freedom` | S, the candidate set and its encoding (GT: Turing completeness includes the data encoding) |
| `condition` | P, as a predicate if it is decidable; otherwise as a condition plus a budgeted stop test (§1.2, R5) |
| `class` | the smallest of F, E, R known to contain it |
| `resolutions` | known resolutions, each typed (§0) and bound to the revision of the code and checker it used (P11) |
| `analogies` | links to problems it reduces to, with both translation maps (A, T_A) |

## 5. Limits

- One author, little external uptake ([ramon-casares.md](ramon-casares.md) §6). The formal claims rest on PT's own proofs. They are not refereed, and this note does not re-prove them.
- PT §5.7.4 is a sufficiency argument with four stated conditions, not a model of evolution fitted to data.
- §2.2 and §3 are interpretation. The frontier mapping in §3.2 is by resolver type, decided by this note; none of the cited papers uses Casares's vocabulary.
- The frontier papers are recent preprints read for their abstracts and main claims only.
