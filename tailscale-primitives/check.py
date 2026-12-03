#!/usr/bin/env python3
"""Local algebraic falsification checks for Tailscale-distilled RNP primitives (WET-133)."""

from __future__ import annotations

import hashlib
import itertools
import os
import sys
from pathlib import Path
from types import ModuleType
from urllib.request import urlopen

CATALOG_SHA = "f11f1932b6311e8f2beba6d59a825d23a93a2d67"
CATALOG_FILES = {
    "web1": "d62a67da3ddb7c81a2b96aa91368ae3d90a4b6d53910a0a520f668a599329c60",
    "port1": "724520110ba24e52a4fe7232201311154fdc2177e27cb4e71838fdc5ceab019c",
    "netmap1": "504aef536cfaa26a61bde7a846d2f32d3b8fc3c51a720b09429a50c7e6bfb30c",
}


def load_catalog():
    checkout = os.environ.get("CATALOG_DIR")
    cache = Path(__file__).resolve().parent / ".catalog" / CATALOG_SHA
    folder = Path(checkout) / "vectors" / "ref" if checkout else cache
    modules = []
    for name, expected in CATALOG_FILES.items():
        path = folder / f"{name}.py"
        download = not checkout and not path.exists()
        if download:
            url = f"https://raw.githubusercontent.com/wetwareorg/catalog/{CATALOG_SHA}/vectors/ref/{path.name}"
            with urlopen(url, timeout=30) as response:
                source = response.read()
        else:
            source = path.read_bytes()
        if hashlib.sha256(source).hexdigest() != expected:
            raise ValueError(f"{path} does not match catalog {CATALOG_SHA}")
        if download:
            cache.mkdir(parents=True, exist_ok=True)
            path.write_bytes(source)
        module = ModuleType(f"catalog_{name}")
        module.__file__ = str(path)
        sys.modules[module.__name__] = module
        if name == "web1":
            sys.modules["web1"] = module
        exec(compile(source, str(path), "exec"), module.__dict__)
        modules.append(module)
    return modules


web1, port1, netmap1 = load_catalog()


def check_distributive_grant_lattice() -> int:
    """Exhaustively verify bounded distributive lattice (∪, ∩, ∅, ⊤) over a 4-capability universe."""
    universe = ("want", "append", "port", "reconcile")
    top = frozenset(universe)
    bot = frozenset()
    subsets = [
        frozenset(combo)
        for r in range(len(universe) + 1)
        for combo in itertools.combinations(universe, r)
    ]
    checked = 0
    for a in subsets:
        assert netmap1.grant_join(a, a) == a
        assert netmap1.grant_join(bot, a) == a
        assert netmap1.grant_join(a, bot) == a
        assert netmap1.grant_join(top, a) == top
        assert netmap1.grant_meet(a, a) == a
        assert netmap1.grant_meet(top, a) == a
        assert netmap1.grant_meet(a, top) == a
        assert netmap1.grant_meet(bot, a) == bot
        assert netmap1.grant_meet(a, bot) == bot
        for b in subsets:
            assert netmap1.grant_join(a, b) == netmap1.grant_join(b, a)
            assert netmap1.grant_meet(a, b) == netmap1.grant_meet(b, a)
            assert netmap1.grant_meet(a, b) <= a  # P16 non-escalation
            assert netmap1.grant_join(a, netmap1.grant_meet(a, b)) == a  # absorption
            assert netmap1.grant_meet(a, netmap1.grant_join(a, b)) == a  # absorption
            for c in subsets:
                assert netmap1.grant_join(netmap1.grant_join(a, b), c) == netmap1.grant_join(
                    a, netmap1.grant_join(b, c)
                )
                assert netmap1.grant_meet(netmap1.grant_meet(a, b), c) == netmap1.grant_meet(
                    a, netmap1.grant_meet(b, c)
                )
                assert netmap1.grant_meet(netmap1.grant_join(a, b), c) == netmap1.grant_join(
                    netmap1.grant_meet(a, c), netmap1.grant_meet(b, c)
                )
                assert netmap1.grant_join(netmap1.grant_meet(a, b), c) == netmap1.grant_meet(
                    netmap1.grant_join(a, c), netmap1.grant_join(b, c)
                )
                checked += 1
    return checked


def check_netmap_and_tka_pin_split() -> str:
    """Verify presheaf projection, forbidden fields, via groups, and candidate-vs-pin isolation."""
    pin_blob = web1.LUMA_WEB1
    iface = port1.sha256(pin_blob).hex()
    doc = {
        "format": "netmap/1",
        "mirrors": [
            {"id": "origin-primary", "url": "https://getwetware.xyz/msg", "tier": "direct"},
            {"id": "peer-lab-a", "url": "https://lab-a.example/msg", "tier": "peer"},
            {"id": "blind-relay-1", "url": "https://relay-1.example/msg", "tier": "blind"},
        ],
        "relays": [
            {"id": "peer-lab-a", "url": "https://lab-a.example/msg", "tier": "peer"},
            {"id": "blind-relay-1", "url": "https://relay-1.example/msg", "tier": "blind"},
        ],
        "via_groups": {"primary": ["origin-primary"], "independent": ["peer-lab-a", "blind-relay-1"]},
        "candidate_pins": [iface],
    }
    nid = netmap1.netmap_id(doc).hex()
    projected = netmap1.project_netmap(doc, {"peer-lab-a", "blind-relay-1"})
    assert {m["id"] for m in projected["mirrors"]} == {"peer-lab-a", "blind-relay-1"}
    assert netmap1.admits_via(doc["via_groups"], ["origin-primary", "blind-relay-1"]) is True
    assert netmap1.admits_via(doc["via_groups"], ["origin-primary"]) is False

    for bad_key in ("oidc", "node_key", "key_expiry", "pq_proof", "deny"):
        try:
            netmap1.validate_netmap({**doc, bad_key: "forbidden"})
        except netmap1.Refusal as err:
            assert err.code == "forbidden_field"
        else:
            raise AssertionError(f"expected forbidden_field for {bad_key}")

    # TKA-class split without keys: candidate_pins in netmap does NOT populate local pins.
    src = bytes([10, 20, 30, 240, 220, 200])
    out = web1.apply_stage(pin_blob, src)
    edge = port1.make_edge(bytes.fromhex("21" * 32), bytes.fromhex(iface), port1.COMBINE_ID, out)
    try:
        port1.replay_cut([edge], {edge.id: src}, pins={}, expected_combine=port1.COMBINE_ID)
    except port1.Refusal as err:
        assert err.code == "unpinned"
    else:
        raise AssertionError("candidate pin must not auto-enroll")

    head, _ = port1.replay_cut(
        [edge], {edge.id: src}, pins={bytes.fromhex(iface): pin_blob}, expected_combine=port1.COMBINE_ID
    )
    assert len(head) == 32
    return nid


def main() -> int:
    triples = check_distributive_grant_lattice()
    nid = check_netmap_and_tka_pin_split()
    print(f"Catalog {CATALOG_SHA}")
    print(f"Bounded distributive grant lattice (∪, ∩, ∅): {triples} triples verified (0 failures)")
    print(f"netmap/1 projection, via groups, forbidden fields & TKA pin split OK: netmap_id={nid}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
