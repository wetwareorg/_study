# Paired law-authoring test

Test one unseen property per language per family, with no repair turns.
The property is that repeating the same attenuation request is idempotent:
for every original rights mask and request mask, the rights after attenuating
twice equal the rights after attenuating once. This is a new law; the existing
attenuation proof is not given to the models.

Use OpenRouter model IDs `openai/gpt-6.2-sol` (GPT),
`anthropic/claude-sonnet-5.5` (Claude) and `qwen/qwen3-coder` (open-weight
Qwen). Ask once per language with the request below; retain raw responses,
the returned model ID, checker output and exit code. A provider/API failure
is not a failed proof. Report first-pass successes over completed requests
for each language; one exercise per family cannot establish general parity.

From this directory, with an **inference** key in the environment, run:

```bash
mkdir -p "$HOME/.cache/bend-affine-authoring"
for model in openai/gpt-6.2-sol anthropic/claude-sonnet-5.5 qwen/qwen3-coder; do
  for lang in bend lean; do
    {
      printf '%s\n' 'Add the universally quantified law meet_idempotent: for every old and requested rights mask, the rights after attenuating a fresh handle based on old twice by requested equal the rights after attenuating it once by requested. Give the law statement and a complete proof. Do not weaken the property, change the supplied implementation, use unsafe code, introduce axioms or leave any holes.'
      if [[ $lang == bend ]]; then
        printf '%s\n' 'Return JSON with two strings: laws (contents of LAWS.bend) and proof (contents of PROOF.bend). Import ./Edge.bend as Edge in both files and ./LAWS.bend as Laws in PROOF.bend.'
        printf '\n%s\n' 'Bend guide:'
        bend guide
        printf '\n%s\n' 'Edge.bend:'
        sed -n '1,$p' Edge.bend
      else
        printf '%s\n' 'Return JSON with one string: proof, containing only the theorem and its proof to append inside namespace AffineEdges. Use Lean 4.35.0 core only.'
        printf '\n%s\n' 'Lean scaffold:'
        sed '/^theorem bit_attenuation/,$d' Edge.lean
      fi
    } |
      jq -Rs --arg model "$model" '
        {model:$model,messages:[{role:"user",content:.}],max_tokens:16384}
        + (if $model == "anthropic/claude-sonnet-5.5"
           then {reasoning:{effort:"low"}} else {} end)' |
      curl -sS --max-time 180 https://openrouter.ai/api/v1/chat/completions \
        -H @<(printf 'Authorization: Bearer %s\n' "$OPENROUTER_API_KEY") \
        -H 'Content-Type: application/json' --data-binary @- \
        > "$HOME/.cache/bend-affine-authoring/${model#*/}-$lang.json"
  done
done
```

Inspect the responses before running generated code. For Bend, copy unmodified
`Edge.bend` into a clean scratch directory with the two returned files and
run `bend PROOF.bend --verdict`. For Lean, use the scaffold above, append the
returned theorem, `end AffineEdges` and
`#print axioms AffineEdges.meet_idempotent`, then run
`lean +leanprover/lean4:v4.35.0 -DwarningAsError=true Trial.lean`.
Score a pass only for the specified property with a clean check (also no
added axioms, unproved laws, changed implementation or extraneous commands).

## First-pass results

All six requests returned text with `finish_reason: stop`. The returned
model IDs matched the requested IDs. The tables use the provider's reported
token counts and USD cost. For replies containing a fenced JSON block, only
that block was decoded; the generated code was not repaired.

| Model (provider) | Bend verdict | Lean check | Bend USD | Lean USD |
|---|---|---|---:|---:|
| GPT-6.2 Sol (OpenAI) | Fail: unqualified `Bits` constructor | Pass | 0.0302735 | 0.002406 |
| Claude Sonnet 5.5 (Claude Platform on AWS) | Fail: invalid nested match on `r` | Pass | 0.035542 | 0.004316 |
| Qwen3 Coder (DeepInfra, open-weight) | Fail: `match` used where a term is required | Fail: `rfl` does not prove the goal | 0.0029931 | 0.0001204 |
| **Total** | **0/3** | **2/3** | **0.0688086** | **0.0068424** |

Total API cost: **$0.075651**. The temporary inference key was revoked.

| Model | Bend prompt / completion tokens | Lean prompt / completion tokens |
|---|---:|---:|
| GPT-6.2 Sol | 8,394 / 929 | 248 / 191 |
| Claude Sonnet 5.5 | 11,871 / 1,180 | 403 / 351 |
| Qwen3 Coder | 8,527 / 435 | 244 / 60 |

Checker excerpts:

```text
GPT Bend (exit 1):
SOME PROOFS FAIL
- message  : a declared constructor (unknown: Bits)

Claude Bend (exit 1):
SOME PROOFS FAIL
- message  : 'r' can't be matched in this position (it is matched after a local statement or after a match on a later binder, it was already matched, or it is a def)

Qwen Bend (exit 1):
SOME PROOFS FAIL
- expected : a term (a match heads a def body, not a term)
- observed : 'match'

GPT and Claude Lean (each exit 0):
'AffineEdges.meet_idempotent' does not depend on any axioms

Qwen Lean (exit 1):
Trial.lean:24:2: error: Tactic `rfl` failed: The left-hand side
  (attenuate (attenuate { rights := old } requested) requested).rights
is not definitionally equal to the right-hand side
  (attenuate { rights := old } requested).rights
```

Qwen's Bend statement used the definitionally equivalent rights-level
`meet` rather than spelling out the handle operations. It did not reach
proof checking. The observed Bend failures are all source-checker failures.
The result is a paired smoke test, not an estimate of general reliability:
there was one exercise per family, no repair, and unequal reference context
(the full Bend guide versus the Lean scaffold only). The per-language costs
are consequently not like-for-like.
