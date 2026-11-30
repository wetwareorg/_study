# A2A `latent` extension, draft 1 (WET-156)

A data-and-profile extension to A2A v1.0.1 that lets one agent send hidden-state vectors alongside the text of a message, and lets a receiver read them through a published affine map into its own space. The text stays the message of record. This is a research draft: it is not implemented in Helix and its tensor kinds are not pinned in the web contract §14.

```toml
[extension]
uri      = "https://github.com/wetwareorg/research/blob/main/a2a-comms-protocols/latent-a2a.md"
version  = "1"
a2a      = "1.0.1"
type     = ["data", "profile"]        # adds a part and its rules; no new methods or states
header   = "A2A-Extensions"           # the client activates it per request
evidence = "latent.py, latent.txt"
```

## 1. Agent Card

The agent lists the extension in `capabilities.extensions`. `required` is always `false`: a client that does not activate it gets the text and loses nothing it was promised.

```json
{
  "uri": "https://github.com/wetwareorg/research/blob/main/a2a-comms-protocols/latent-a2a.md",
  "description": "hidden-state vectors beside text; read through published affine maps",
  "required": false,
  "params": {
    "spaces": [
      { "space": "<hex sha256 of the space descriptor>", "model": "Qwen/Qwen2.5-0.5B@<revision>",
        "layer": 24, "d": 896, "position": "word-final" }
    ],
    "pools": [
      { "pool": "<hex sha256 of the pool descriptor>", "space": "<hex sha256 of the space it maps>", "k": 256,
        "encode": "tmap1:<root of the latent-map space -> pool>",
        "decode": "tmap1:<root of the latent-map pool -> space>" }
    ],
    "maxVectors": 512,
    "requireStateRev": false
  }
}
```

- A **space** is one model at one revision, one layer and one position rule. Its descriptor is the canonical JSON of the object above without `space`; `space` is its SHA-256. Two agents share a space only if they run the same weights.
- A **pool** is a shared coordinate space of width `k` (§4); each pool entry names the one space its `encode` and `decode` maps connect to it. An agent that joins a pool publishes one encoder and one decoder; n agents in one pool need 2n maps, not n(n − 1).

## 2. Message

A message that uses the extension carries, in this order:

1. a `text` part: the full message in words. It is what is logged, signed, priced and shown.
2. a `data` part with `mediaType: "application/vnd.tmap"`:

```json
{ "data": { "tmap": "<base64 of a tmap1 map of kind latent>", "root": "tmap1:<sha256 of those bytes>" },
  "mediaType": "application/vnd.tmap" }
```

A message with a `data` part of this type and no `text` part is invalid (`bad_message`).

## 3. Tensor kinds

Both kinds use the §14 byte form unchanged (magic `tmap1`, ascending names, TensorFlow DataType codes, little-endian, finite floats).

| Kind | Tensors (`name dtype [shape]`) | Map |
|---|---|---|
| `latent` | `h float16 [t,d]` one vector per span; `hop_count uint32 []` how many agents re-sent these vectors (0 = the sender read them from its own hidden state); `origin_space uint8 [32]` the space the vectors were first read in; `space uint8 [32]` the space or pool the vectors live in now; `span uint32 [t,2]` UTF-8 byte offsets `[start, end)` into the text part; `state_rev uint64 []` (optional) the sender's revision of the state the vectors describe; `text uint8 [32]` SHA-256 of the text part's UTF-8 bytes | exact; inverts to the vectors |
| `latent-map` | `from uint8 [32]`, `to uint8 [32]` spaces or pools; `w float16 [d_in,d_out]`; `b float16 [d_out]` | exact; `y = x·w + b` |

- `text` binds the vectors to the words: a receiver refuses a `latent` map whose `text` is not the hash of the message's text part (`root_mismatch`). `span` says which words each vector was read at, so an auditor can line them up.
- `origin_space` and `hop_count` are required from draft 1. A sender sets `origin_space` to the space it read the vectors in and `hop_count` to 0; it never sends vectors it received. A receiver refuses a `latent` map with `hop_count > 0` (`relay_forbidden`), and one whose `origin_space` is not the sender's own published space (`relay_forbidden`): either means the vectors were relayed, which §4 forbids because each hop loses variance. `space` may differ from `origin_space` only when the sender has already applied its own published `encode` map into a pool.
- `state_rev` lets a receiver reject vectors that describe an older state than one it has already acted on. A receiver that keeps a per-sender revision (as the swarm's scoped OCC does, research#8) refuses a `latent` map whose `state_rev` is lower than the last one it accepted from that sender (`stale_revision`). Without `state_rev` there is no check; a receiver that requires it says so with `params.requireStateRev: true`.
- A ridge map `y = (x − μ_x)W + μ_y` is stored as `w = W`, `b = μ_y − μ_x·W`. Nothing non-affine is in scope for draft 1 (SwaT's mapper is a learned transformer and would need its own kind).
- float16 keeps 11 bits of significand (10 stored) per value. `latent.txt` E0 estimates what that carries (thousands of bits per vector) against 15–17 bits per token.

## 4. Reading a message

A receiver with space `s_B` reads `h` from space `s_A`:

| Case | Action |
|---|---|
| `s_A = s_B` | use `h` as is |
| a published `latent-map` `s_A → s_B` | apply it |
| `s_A` and `s_B` in one pool | apply `encode(s_A)` then `decode(s_B)` |
| none of these | ignore the data part and read the text |

A missing map is never an error: the text is always enough. A receiver never forwards mapped vectors, and draft 1 makes that checkable (§3 `hop_count`, `origin_space`). `latent.txt` E2 relays vectors around four agents: after one lap (4 hops) back in the sender's own space only about half the variance is left (R² 0.43 mid layer, 0.53 last layer through direct maps, against 1 for the original), and it keeps falling. A relay re-encodes from its own hidden state instead.

## 5. Internal latent mode

Inside one agent, Coconut feeds the last hidden state back as the next input embedding. `latent.txt` E1 shows that, on frozen models, this is worse than feeding back the argmax token and that the probability-weighted (soft) token embedding is better than both; a model must be trained with Coconut's curriculum before raw feedback helps. Draft 0 therefore does not expose internal thoughts on the wire: an agent may think in latent mode, but what it sends is text plus, optionally, vectors read at the text's word positions.

## 6. Security

- Vectors are not auditable the way text is. The text part is the record; a receiver that acts on vectors that contradict the text is outside this profile. A cheap check is to decode the mapped vectors through the receiver's own LM head and compare with what the receiver predicts from the text itself (E2 "next-tok agree": 0.51–0.61 for direct maps against 0.04–0.16 for a mean-state baseline).
- **Contradiction gate (`tauContra`).** Before using mapped vectors, a receiver computes D = KL(p_own ‖ p_mapped) in bits at each vector's word position: p_own is its next-token distribution from the text, p_mapped is that distribution decoded from the mapped vector through its own LM head. It drops every vector with D > `tauContra` (the text still covers those words) and records `contradiction` if any was dropped. `tauContra` is calibrated per ordered pair at 5% false rejects on honest messages (`latent2.txt` E5: 2.2–4.0 bits). This gate catches vectors read from other text (false accept 3%, AUC 0.99). It does **not** catch a hostile map reliably: a map steered toward a target state passes 23% of the time at full strength and 36% at quarter strength, and nearly always when the receiver is Pythia. So it is a consistency check, not a defence against maps; the defence is the next rule.
- A `latent-map` is code-like: a hostile map can steer a receiver. A receiver applies only maps it fetched by root from a source it trusts, and pins them by `tmap1:<root>`.
- Hidden states can leak the sender's context beyond the words sent. Sending them is opt-in per request through `A2A-Extensions`.

## 7. Errors

`bad_message` (vectors without text), `bad_map` and `kind_mismatch` (§14), `root_mismatch` (the `text` hash or a pinned map root disagrees), `too_large` (more than `maxVectors` rows), `relay_forbidden` (`hop_count > 0`, or `origin_space` is not the sender's space), `stale_revision` (`state_rev` below the last accepted, or missing when `requireStateRev` is set), `contradiction` (a vector's D above `tauContra`, §6). `bad_message` is a JSON-RPC error with the code as `data.code`: there is no text to fall back to. For the others the receiver ignores the data part, reads the text and may record the code in the message or task `metadata`; it does not return a JSON-RPC error, because the request still succeeds.
