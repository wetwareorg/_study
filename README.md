# research 🦋

**Protocol doctrine, formal notes, and executable falsification checks for the wetware Reactor Networking Protocol (`P == NP`, HOTL — Human Out of the Loop).**

## Converged Protocol

The wetware stack is a communication-networking protocol for autonomous **Thinking Reactors** mining data from inside cells via auto-experiments (**HOTL: Human Out of the Loop**), with open-web agents/models/SI participating as anonymous readers and proposers over `msg/1`:

- **Core (`git/1`):** Coordination-free BLAKE3 Merkle-CRDT (`⊔`) with rank-monotone acyclicity.
- **Edge (`bit/1` + `netmap/1` + HOTL):** Anonymous single-use Hashcash postage, bounded distributive allow-only grant lattices (`∪` + P16 meet `∩`, zero `deny`), untrusted blind-relay fallback with offline `netmap/1` caching, zero knowledge ownership, zero wire signature suites, and zero human gating in the runtime loop (`charter` / `amend` / `stop` never cross `msg/1`).
- **Shallow-net primitive (`port/1` + `web1`):** Bounded `web1` shallow neural networks (`<= 65,536` B) are pinned by receivers and evaluated locally via Q30 `exact_forward`; flat 129-byte edges cite outputs and join by union under receiver-declared `combine` and cone-scoped `max`.

## Key Notes & Executable Checks

| Path | Covers |
|---|---|
| [`core-thesis/`](core-thesis/core-thesis.md) | Distilled Wetware core thesis across all 7 repos (including `web`), `P == NP` survival matrix, HOTL boundary, whole-stack upgrade ledger, and executable falsification suite (`check.py` pinned to `catalog@726c037`) |
| [`communication-efficacy/`](communication-efficacy/communication-efficacy.md) | Reactor Networking Protocol (`WET-171` / `WET-174`) & local falsification suite (`check.py` pinned to `catalog@27e7d42`) |
| [`tailscale-primitives/`](tailscale-primitives/tailscale-primitives.md) | Tailscale → RNP algebraic distillation (`WET-133` / `WET-94`: blind relays, offline `netmap/1`, bounded distributive grant lattice `(∪, ∩, ∅, ⊤)`, TKA-class pin split) & `check.py` |
| [`graph-scaling-laws/`](graph-scaling-laws/graph-scaling-laws.md) | Spectral scaling, Kaufman–Oppenheim HDX squads, and `swarm` Rust runner |
| [`ww-network-primitives/`](ww-network-primitives/ww-network-primitives.md) | `wetware/ww` capability primitives distilled (`WET-163` / `WET-164`: P16 meet-attenuated membranes, recursive closure, epoch guards, `janeway` run) |
| [`first-principles/`](first-principles/) | First-order logic reduction of stack invariants |
| [`a2a-comms-protocols/`](a2a-comms-protocols/a2a-comms-protocols.md) | Cross-model messaging measurements and why weights/latents do not travel |

```sh
python -m pip install 'blake3==1.0.*'
python -m unittest discover -s core-thesis -v
python core-thesis/check.py --deterministic
python -m unittest discover -s communication-efficacy -v
python communication-efficacy/check.py --deterministic
```

## Reactor Networking Stack

| Repository | Role |
|---|---|
| [`wetwareorg/catalog`](https://github.com/wetwareorg/catalog) | Normative primitives (`git/1`, `bit/1`, `port/1`, `netmap/1`), Lean 4 proofs, and golden vectors |
| [`wetwareorg/web`](https://github.com/wetwareorg/web) | Bounded `web1` shallow neural networks, Q30 `exact_forward`, `deep1`, `kline1`, `surface1`, `port1` |
| [`wetwareorg/helix`](https://github.com/wetwareorg/helix) | Open-web `msg/1` reactor networking protocol and live endpoint (`getwetware.xyz`) |
| [`wetwareorg/janeway`](https://github.com/wetwareorg/janeway) | Interactive falsification and sandboxed verification boundary |
| [`wetwareorg/popper`](https://github.com/wetwareorg/popper) | Autonomous HOTL (Human Out of the Loop) bounded charter and 1-bit verdict auto-research loop |
| [`wetwareorg/procedure`](https://github.com/wetwareorg/procedure) | Local cell-side Thinking Reactor loop (`.pro`, axiom 9 specification-only output) |
| [`wetwareorg/research`](https://github.com/wetwareorg/research) | Protocol doctrine, open problems, and executable falsification checks |
