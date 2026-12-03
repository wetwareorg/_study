# Tailscale network primitives, distilled onto Wetware RNP (WET-133 / WET-94)

**Question.** Which architectural primitives from [Tailscale](https://tailscale.com/docs) survive translation into modern algebra and graph theory under `P == NP` and **HOTL (Human Out of the Loop)**, and upgrade the 7-repo wetware Reactor Networking Protocol (`git/1` + `bit/1` + `port/1` + `netmap/1`)?

**Answer.** Five primitives assimilate cleanly without introducing key possession, ownership, or human gating in the runtime loop; five identity/key-bound primitives are explicitly rejected.

## 1. Assimilated Primitives (Algebra & Graph Theory)

| Tailscale primitive | Mathematical / graph-theoretic form | Wetware RNP upgrade (`P == NP`, HOTL) |
|---|---|---|
| Control/data plane split + DERP / Peer relays | Fibered transport over a 2-tier quotient graph; graded reachability lattice (`direct < peer < blind`); oblivious forwarding morphism | Decouple `msg/1` index/discovery from direct peer delta/`port/1` transfer; allow untrusted blind relays for NAT-ed Thinking Reactors, checked by P17 BLAKE3 proofs & local Q30 `web1` replay (`wetwareorg/helix` `netmap.ts`). |
| NetMap subgraph projection + offline caching | Presheaf restriction functor `pi_v : G -> G[N(v)]` + stale-tolerant local cache converging via `git/1` join (`⊔`) | Key-free `netmap/1` (`wetwareorg/catalog` `systems/netmap-1.md`) cached offline (`NetMapCache`) so lab reactors keep syncing when `getwetware.xyz` is unreachable—zero key-expiry coupling. |
| Deny-by-default additive allow-only grants (`∪`) + `via` | Bounded distributive lattice `(L, ⊔, ⊓, ⊥, ⊤)` pairing allow-only grants (`∪`, zero `deny`) with P16 delegation meet (`∩`), plus `via` path predicates | Proved with zero `sorry`/`axiom` in `wetwareorg/catalog` `lean/Catalog/Membrane.lean`; applied to autonomous HOTL charters in `wetwareorg/popper` (`§1.1`). |
| Tailnet Lock / TKA threat model (untrusted control plane) | Split availability (untrusted distribution channel `C`) from validity (local causal root-of-trust `V`) | Decouple mirror-advertised `PORT_CANDIDATES` from local reactor-pinned `PORT_PINS` (`LocalPinRegistry` in `helix`); candidates never auto-enroll, replacing Ed25519 TLKs with local admission/`kline1` recall. |
| Stateless multi-path probing (`disco` / `netcheck`) | Dynamic weighted multigraph probing `w : E -> R_+ ∪ {∞}` | Stateless multi-mirror `netcheck` diagnosing latency and P17 `same`-suppression across independent mirrors. |

## 2. Rejected Primitives (Fail `P == NP` / HOTL / Zero-Ownership)

- OIDC / SSO / email / SCIM `src` identity grants
- WireGuard Curve25519 / Noise_IK / NaCl Box key-possession integrity
- Tailnet Lock Ed25519 signing nodes and disablement passwords
- Centralized SaaS coordination server as single source of truth
- Mutable node-key expiry and global IP address ownership

## 3. Reproduce

```sh
python -m pip install 'blake3==1.0.*'
python -m unittest discover -s tailscale-primitives -v
python tailscale-primitives/check.py
```

Pinned to `wetwareorg/catalog@f11f1932b6311e8f2beba6d59a825d23a93a2d67`.
