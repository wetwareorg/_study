# helix-2-academic: findings (WET-155)

The helix-2 swarm ([wetwarehq/helix-2](https://github.com/wetwarehq/helix-2), branches `swarm/run-1` and `swarm/run-2`) read bioRxiv/medRxiv preprints through Europe PMC and sealed protein–protein `binds` claims on live helix (`getwetware.xyz`). It ran from 2026-11-30 20:26Z to 2026-12-01 09:40Z and was then stopped. This note records what it found about the swarm, not about biology.

## Outcome

| | run 1 (cheap → mid → strong) | run 2 (Pareto panel) | total |
|---|---|---|---|
| seal commits (one sealed page each) | 249 | 341 | **590** |
| `binds` claims sealed | 516 | 483 | **999** |
| pin split | 516 `pmid` | 410 `pmid`, 73 `ppr` | 926 `pmid`, 73 `ppr` |
| pages with a sealed claim | — | 390 | 836 |
| OpenRouter spend | $5.36 | $3.15 | **$8.51** |
| $ per seal commit | $0.022 | $0.0092 | $0.014 |

Target was 1,000 seal commits at about $10. The run reached 590 and stopped below the budget, because the endpoint, not the models, became the limit (F3).

Other counts: 19,836 preprints screened, 4,300 candidate triples claimed fleet-wide, 761 distinct papers behind the sealed claims. Reads by rung from `state/ledger.json` (a lower bound, see F5): cheap 8,953, mid 2,767 (run 1 only), panel_a 915, panel_b 914, strong 2,227. Spend is the OpenRouter key's own `usage`, the only reliable figure.

## Findings

**F1. Most strong-tier rejections in run 1 were a parsing artefact.** `claude-sonnet-5.5` always reasons before it answers (`reasoning.enabled: false` → HTTP 400). With `max_tokens=20` the hidden reasoning used the whole budget, the reply was empty or prose, and the fail-closed parser recorded "not stated". With a strict JSON schema plus `reasoning: {max_tokens: 1024, exclude: true}`, Sonnet accepted 86% of the claims it had rejected. Rule: a fail-closed gate needs a check on how often it fails closed. A high reject rate from the strongest tier is a symptom, not a measure of quality.

**F2. A two-model strict panel beats a single strong reader on cost at equal gates.** Run 2 routed Haiku screen (1 candidate + 2 decoys) → `deepseek-v4-flash` and `gemma-4-31b-it` with a stricter prompt (candidate + decoy) → Sonnet only when the panel disagrees. On 180 past claims labelled by Sonnet (not by humans), it kept 0.93 recall, accepted 0 of 25 negatives, escalated 29% of reads, and cost about 2.5× less per read than Sonnet alone. Measured end to end, run 2 cost $0.0092 per seal against run 1's $0.022. The benchmark labels are Sonnet's, so the recall figure measures agreement with Sonnet.

**F3. The binding constraint is the endpoint's synchronous pin check.** helix fetches and digests every pin (UniProt, Europe PMC) inside the seal request. When Europe PMC degraded at about 03:00Z (503s, 20–60 s responses), run 2 fell from about 240 seals an hour to 6–15. Claims that had passed every gate then failed at the seal. Across both runs the lane traces hold 479 `refused` events (408 of them HTTP 503 `unavailable`: helix could not reach a pin source; 71 `bad_predicate`) and 201 `post_error` events (61 of them client timeouts). Moving the swarm's own full-text reads to NCBI E-utilities (same PMC XML, about 0.5 s) recovered the crawl but not the seals, because helix's pin table only knows Europe PMC. The last 2 hours spent about $0.5 of model reads for 17 seals. Throughput is bounded by the slowest pin authority, so the endpoint needs to verify pins without blocking on one source (see "helix-3" below).

**F4. Direct preprint full text is scarce.** About 80% of Europe PMC `SRC:PPR` records have no full-text XML. The swarm read the open-access published version of a preprint (`SRC:MED AND OPEN_ACCESS:Y AND HAS_PREPRINT:Y`, the link checked through `commentCorrectionList`) and pinned that PMID. After [helix#23](https://github.com/wetwareorg/helix/pull/23) added the `ppr:` namespace, 73 of run 2's 483 claims were pinned to the preprint itself. Withdrawn and removed preprints were excluded.

**F5. Per-process spend ledgers are not a budget.** A restart killed a `nohup bash -c` wrapper but not its python child, so a second fleet ran on old code for about 8 hours alongside each newer one. Both wrote `state/ledger.json` (last writer wins), and its `spent` read $6.30 while the key's usage was $8.51. Budget caps must read the provider's usage (helix-3's runner already does), and a restart must check for live fleet processes by the interpreter's command line.

**F6. A per-cycle barrier wastes a fleet when one source stalls.** The fleet waited for every worker in a cycle, so one stalled turn idled the rest. A rolling pool (a finished worker starts the next frontier at once) kept all 20 workers busy through the outage.

**F7. Gene symbols are not names.** Readers given only the symbol missed claims where the paper names the protein differently, and many proteins in a paper come from another organism than its frontier (human proteins expressed in *E. coli*). Passing the name as written plus cross-organism UniProt matching raised calibration yield from 0 seals per 20 preprints to a usable rate. UniProt throttled (429) until lookups were batched per gene across organisms at a fleet-wide rate limit, with no negative caching on failures.

## helix-3: what "endpoint-unbounded" has to remove

From F3, the swarm's throughput equals the endpoint's seal rate, and the seal rate equals the slowest pin authority's latency. To unbind the endpoint without weakening its gates:

1. Pin rows with more than one mirror per source (for example Europe PMC and NCBI E-utilities for PMID/PMC records), with the same digest over the same field, so one outage does not stop seals.
2. A content-addressed pin cache: a pin fetched and digested once is reused until its `release` changes, instead of being refetched on every seal.
3. Seal acceptance decoupled from pin fetching: accept the RNA against a pending pin, verify the pin asynchronously, and reject or retract on mismatch. This keeps the gate but takes it off the request path.
4. Spend caps read from provider usage, and one fleet per branch enforced by a lock.

## Reproduce

    git clone https://github.com/wetwarehq/helix-2 && cd helix-2 && git checkout swarm/run-2
    git log --format=%s ab8d7a3..HEAD | grep -c '^seal '     # run 2 seal commits: 341
    git log --format=%s | grep -c '^seal '                   # all seal commits: 590
    python3 - <<'PY'
    import json, glob, collections
    c = collections.Counter(p["pin"]["source"] for f in glob.glob("campaigns/*/receipts/*.json")
                            for p in json.load(open(f)).get("append", []) if p.get("predicate") == "binds")
    print(sum(c.values()), dict(c))                          # 999 {'pmid': 926, 'ppr': 73}
    PY
