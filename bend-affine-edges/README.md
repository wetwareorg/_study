# Affine channel edges: Bend 2 vs. Lean 4

**No-go. Retain Lean 4 as the sole formalization engine.** Bend 2.0.40
rejects a second consumption of the same nonce, pad or capability binding, and
BendTT rechecks the capability attenuation proof. That is a useful type-level
guarantee, but it does not meet the adoption gates in
[research #32](https://github.com/wetwareorg/research/issues/32).

## Scope

- [`Edge.bend`](Edge.bend) models an offer nonce and a Wegman–Carter IT-MAC
  pad as distinct affine handles. Spending consumes the handle; it returns
  only an acknowledgement. This is not a MAC construction, nonce generator
  or wire replay defense.
- A capability carries two permission bits. Attenuation consumes the original
  handle and returns a new one whose rights are the bitwise intersection
  (`∩`) of old and requested rights. [`LAWS.bend`](LAWS.bend) and
  [`PROOF.bend`](PROOF.bend) prove that neither permission can be added, for
  all old and requested masks.
- Affine means *at most* once, not *exactly* once. The unchecked issuance
  boundary is deliberate: constructors are public in this toy model, and the
  type system does not stop allocating two handles for the same external ID,
  reissuing the same key material, or restoring old state after a crash.

## Lean 4 comparison

[`Edge.lean`](Edge.lean) is a core-only counterpart to the design requested
by [catalog #42](https://github.com/wetwareorg/catalog/issues/42), not a
benchmark of its implementation: its default branch had no `.lean` files
when checked. No cross-stack integration, cryptographic security, or runtime
throughput is measured.

| Property | Bend 2 | Lean 4 |
|---|---|---|
| Use the same nonce or pad twice | The second use of the binding is rejected before execution, without a consumption ledger or explicit no-reuse theorem. | Reusing a value is well-typed. A pure state transition spends an available slot; `no_reuse` proves that applying the same spend to the **successor state** returns `none`. Three `#guard` cases exercise the accepted and rejected sequences. |
| Narrow a capability | The old binding cannot be forked. A separate law proves the rights in the replacement handle are a subset of the original rights. | The same meet/subset property is proved with no affine claim. An application must thread current state or otherwise enforce handle retirement; replaying a saved value is well-typed. |
| Proof work | Four explicit bit cases and two explicit equality rewrites. A source checker and a translated-kernel check must both pass. | Four bit cases are discharged with one tactic expression; the two bit lemmas are rewritten using tactics. The separate no-reuse proof reasons about transition state. |

The Bend tests target local aliasing, not global nonce uniqueness. The Lean
invariant targets transitions on a single current state, not arbitrary
snapshot forks. Neither is a proof about a distributed issuance boundary.

### Warm checker wall time

From this directory after the reproduction commands (including the first
BendTT build), time seven interleaved process invocations per checker:

```sh
python3 - <<'PY'
from statistics import median
from subprocess import DEVNULL, run
from time import perf_counter

commands = [
    ["bend", "PROOF.bend", "--verdict"],
    ["lean", "+leanprover/lean4:v4.35.0", "-DwarningAsError=true", "Edge.lean"],
]
samples = [[], []]
for _ in range(7):
    for command, sample in zip(commands, samples):
        start = perf_counter()
        run(command, check=True, stdout=DEVNULL)
        sample.append((perf_counter() - start) * 1000)
for command, sample in zip(commands, samples):
    print(f"{' '.join(command)}: median {median(sample):.1f} ms (range {min(sample):.1f}–{max(sample):.1f} ms, n={len(sample)})")
PY
```

```text
bend PROOF.bend --verdict: median 166.8 ms (range 135.4–219.7 ms, n=7)
lean +leanprover/lean4:v4.35.0 -DwarningAsError=true Edge.lean: median 267.5 ms (range 233.0–313.8 ms, n=7)
```

These are end-to-end checker latencies for these two small files, including
process startup. The files prove different forms of no-reuse, so this is not
a like-for-like kernel speed test.

## Reproduce

From the repository root (Bend pins a different Lean version for its kernel
than the counterpart uses):

```sh
curl -fsSL https://bend-lang.com/install.sh | sh
export PATH="$HOME/.bend/bin:$PATH"
export BEND_NO_TELEMETRY=1
elan toolchain install leanprover/lean4:v4.34.0
elan toolchain install leanprover/lean4:v4.35.0
bash bend-affine-edges/check.sh
```

On Linux x86-64, the installer downloaded
`https://github.com/bendlang/bend/releases/download/v2.0.40/bend-2.0.40-linux-x64.tar.gz`.
The script runs `bend PROOF.bend --verdict`, `bend PROOF.bend`,
`bend reuse_*.bend --verdict` individually, and
`lean +leanprover/lean4:v4.35.0 -DwarningAsError=true Edge.lean`.
Output (Bend file/line context elided; check script exited 0):

```text
bend 2.0.40
ALL PROOFS CHECK
(True{}, True{})
SOME PROOFS FAIL
Error:
- expected : n
- observed : n (consumed more than once)
Rejected reuse_nonce.bend (exit 1)
SOME PROOFS FAIL
Error:
- expected : p
- observed : p (consumed more than once)
Rejected reuse_pad.bend (exit 1)
SOME PROOFS FAIL
Error:
- expected : c
- observed : c (consumed more than once)
Rejected reuse_cap.bend (exit 1)
'AffineEdges.meet_attenuation' does not depend on any axioms
'AffineEdges.no_reuse' depends on axioms: [propext]
```

The three rejection diagnostics are from Bend's source checker: it rejected
those files before running BendTT. The positive verdict passes both checks.
With only Lean 4.35.0 installed, the positive check instead failed with
`--verdict needs Lean v4.34.0 (elan toolchain leanprover/lean4:v4.34.0), or $BENDTT set to a built kernel`.
Installing that toolchain alongside 4.35.0 resolved the failure.

## Adoption gates

- **`U64`: not met.** `bend base --types | rg '^type (U|I)[0-9]+'`
  prints `type U32 is Data:` only. The release still
  [lists `U64` as planned](https://github.com/bendlang/bend/blob/v2.0.40/WONTFIX.txt#L135-L141).
- **Tactics and inference: not met.** `bend guide` says there are no tactics
  and almost no inference. This test uses case splits, typed rewrite motives
  and explicit kinds.
- **Separate compilation: not demonstrated.** Local modules and named proofs
  can be split across files. The CLI checks a file *and its imports* and the
  verdict implementation [checks the assembled book](https://github.com/bendlang/bend/blob/v2.0.40/bend2/main.ts#L923-L960);
  these imports are not evidence of independent compilation/linking.
- **Verified parser-to-kernel translation: not met.** The
  [kernel](https://github.com/bendlang/bend/blob/v2.0.40/bend2/bendtt.lean)
  is written and proved in Lean, but the release guide explicitly says the
  translation passed to it has no proof.
- **Competitive multi-model authoring: not demonstrated.** On one paired
  law-writing exercise across GPT, Claude and open-weight Qwen, Bend passed
  **0/3** first attempts and Lean passed **2/3**. The six calls cost **$0.075651**;
  see [AUTHORING.md](AUTHORING.md) for prompts, checker output and limitations.
