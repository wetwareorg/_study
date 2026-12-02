"""
Checks for ww-network-primitives.md. Standard library only; part 1 needs network.
Part 2 sanity-checks the algebra of small models of each primitive; it does not execute ww code
(the janeway run in janeway-run/ does, for one crate).

1. Every citation `path:line` of wetware/ww in the note is pinned to commit PIN, and the
   quoted fragment is found on that line (or within two lines after it) of the file at PIN.
2. Each primitive's mathematical form (§2) is executed as a small model and its laws are tested
   on random instances (seeded, so the run is reproducible). --offline skips part 1.
"""
import itertools
import random
import re
import sys
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
NOTE = (HERE / "ww-network-primitives.md").read_text(encoding="utf-8")
PIN = "ac1267cadf0150d725e745d62cee0db0f5b9de29"
RAW = "https://raw.githubusercontent.com/wetware/ww/{}/{}"
R = random.Random(163)
fails = []


def ok(cond, msg):
    print(("ok   " if cond else "FAIL ") + msg)
    if not cond:
        fails.append(msg)


# (path, line, fragment): the anchors the note cites as `path:line`.
CITES = [
    ("capnp/system.capnp", 49, "interface Membrane"),
    ("capnp/system.capnp", 69, "load @0 (wasm :Data) -> (executor :Executor)"),
    ("capnp/system.capnp", 109, "spawn @0 ("),
    ("capnp/system.capnp", 128, "withLimits @2 ("),
    ("capnp/auth.capnp", 26, "uninitialized     @0;"),
    ("capnp/auth.capnp", 37, "interface Terminal"),
    ("capnp/auth.capnp", 86, "Service names and libp2p peer IDs do not participate in authorization."),
    ("capnp/routing.capnp", 29, "host maximum of 16 provider results"),
    ("capnp/routing.capnp", 32, "interface Announcer"),
    ("crates/membrane/src/lib.rs", 159, "collapse-on-wrap"),
    ("crates/membrane/src/lib.rs", 172, "Guarded policies are deliberately not collapsed"),
    ("crates/membrane/src/lib.rs", 644, "outer_keys.intersection(&inner_keys)"),
    ("crates/membrane/src/lib.rs", 755, "Self::wrap_recursive(h, self.state.policy.clone()"),
    ("crates/membrane/src/lib.rs", 969, "fn get_pipelined_cap"),
    ("crates/authority/src/epoch.rs", 64, "if current.seq != self.issued_seq {"),
    ("crates/authority/src/terminal.rs", 397, "let nonce: u64 = rand::random();"),
    ("crates/authority/src/terminal.rs", 448, "expected_payload.extend_from_slice(&nonce.to_be_bytes());"),
    ("crates/authority/src/terminal.rs", 508, "if self.epoch_rx.borrow().seq != epoch_seq {"),
    ("crates/authority/src/issuer.rs", 93, "pub fn revoke(&self, key: &[u8; 32]) -> bool {"),
    ("crates/guest/auth/src/lib.rs", 76, "pub fn signing_buffer(&self, payload: &[u8]) -> Vec<u8> {"),
    ("crates/rpc/src/routing.rs", 23, "FIND_PROVIDERS_TIMEOUT: Duration = Duration::from_secs(30)"),
    ("crates/rpc/src/routing.rs", 102, ".filter(|peer| seen.insert(peer.peer_id.clone()))"),
    ("crates/cell/src/proc.rs", 4437, "FuelDecision::Grant(expected_total_remaining.min(expected_epoch_remaining))"),
    ("contracts/stem/src/Atom.sol", 56, "if (msg.sender != owner) revert NotOwner();"),
    ("contracts/stem/src/Atom.sol", 57, "if (keccak256(newCid) == keccak256(_cid)) revert NoChange();"),
    ("contracts/stem/src/Atom.sol", 60, "seq += 1;"),
    ("doc/architecture.md", 137, "Final backend"),
    ("doc/architecture.md", 179, "min(count, 16)"),
    ("doc/architecture.md", 215, "publishes the incremented epoch with `root: None`"),
    ("doc/architecture.md", 226, "so two kernel generations"),
    ("doc/architecture.md", 247, "equivocation"),
    ("doc/rpc-transport.md", 319, "Application protocols must avoid call cycles"),
    ("doc/routing.md", 139, "Any node can claim to provide a key."),
    ("doc/designs/fuel-scheduling.md", 10, "smallest of the desired quantum"),
    ("doc/designs/fuel-scheduling.md", 21, "intersects each requested `restrictTo`"),
    ("doc/capabilities.md", 69, "Re-attenuation with static allowlists intersects"),
    ("doc/capabilities.md", 11, "## Content as capability"),
    ("doc/capabilities.md", 73, "The schema resolver cannot build an allowlist"),
    ("doc/capabilities.md", 141, "`membrane_with_guarded_handoff` to preserve the same checks"),
    ("doc/designs/single-authority-capability-model.md", 109, "Membrane overhead is sub-microsecond"),
    ("doc/ai-context.md", 89, "capability protocol over bearer tokens in args/env"),
    ("doc/architecture.md", 225, "No await occurs between those operations."),
]


def part1():
    cited = set(re.findall(r"`((?:capnp|crates|contracts|doc)/[\w./-]+):(\d+)`", NOTE))
    table = {(p, str(n)) for p, n, _ in CITES}
    ok(cited <= table, f"every `path:line` in the note is pinned here ({len(cited)} cited, {len(cited - table)} unpinned: {sorted(cited - table)})")
    ok(PIN in NOTE, "the note names the pinned commit")
    bare = set(re.findall(r"\((?:`)?(doc/[\w./-]+\.md)(?:`)?[,)]", NOTE))
    ok(not bare, f"no ww doc is cited without a line ({sorted(bare)})")
    cache = {}
    for path, line, frag in CITES:
        if path not in cache:
            cache[path] = urllib.request.urlopen(RAW.format(PIN, path), timeout=30).read().decode().splitlines()
        window = "\n".join(cache[path][line - 1:line + 2])
        ok(frag in window, f"{path}:{line} contains {frag!r}")


# --- §2 models -----------------------------------------------------------------------------
def p1_attenuation():
    """A policy is a set of method keys; attenuation is intersection (a meet)."""
    U = [(i, m) for i in range(4) for m in range(4)]
    sets = [frozenset(k for k in U if R.random() < 0.5) for _ in range(60)]
    meet = lambda a, b: a & b
    ok(all(meet(a, meet(b, c)) == meet(meet(a, b), c) for a, b, c in itertools.islice(itertools.product(sets, repeat=3), 5000)), "P1 meet is associative")
    ok(all(meet(a, b) == meet(b, a) and meet(a, a) == a for a, b in itertools.product(sets, repeat=2)), "P1 meet is commutative and idempotent")
    ok(all(meet(a, b) <= a for a, b in itertools.product(sets, repeat=2)), "P1 attenuation never amplifies: meet(a, b) <= a")
    # Collapse: a chain of k static layers equals one layer with the intersection (O(1) depth).
    for k in (1, 5, 50):
        chain = R.sample(sets, k)
        call = lambda key: all(key in s for s in chain)  # k stacked membranes
        one = frozenset.intersection(*chain)
        ok(all(call(key) == (key in one) for key in U), f"P1 {k} stacked layers == 1 collapsed layer")


def p2_recursive_closure():
    """Results of allowed calls are wrapped in the same policy, so reachable authority stays inside it."""
    # Capability graph: node -> {method: returned node}. Each node has an interface id; a method key
    # is (interface, method). The attacker holds node 0 and tries every method on every reference it
    # can reach. A wrapped reference denies keys outside the allowlist; a raw one denies nothing.
    n = 40
    iface = {v: v % 3 for v in range(n)}
    g = {v: {m: R.randrange(n) for m in range(4)} for v in range(n)}
    allow = {(i, m) for i in range(3) for m in (0, 2)}

    def explore(rewrap):
        wrapped, reach, frontier, invoked = {0}, {0}, [0], set()
        while frontier:
            v = frontier.pop()
            for m in range(4):
                key = (iface[v], m)
                if v in wrapped and key not in allow:
                    continue  # membrane denies
                invoked.add(key)
                w = g[v][m]
                if rewrap and v in wrapped:
                    wrapped.add(w)
                if w not in reach:
                    reach.add(w)
                    frontier.append(w)
        return invoked

    ok(explore(True) <= allow, "P2 with recursive wrapping an attacker trying every method invokes only allowed keys")
    leak = explore(False) - allow
    ok(len(leak) > 0, f"P2 wrapping only the root leaks {len(leak)} disallowed keys through returned references")
    narrow = {(0, 0), (0, 2)}  # allowlist naming only interface 0: other interfaces fail closed
    allow, saved = narrow, allow
    ok(explore(True) <= narrow, "P2 a returned reference of an unlisted interface is denied (allowlists name interfaces)")
    allow = saved


def p3_epoch():
    """A cap is valid iff issued_seq == live_seq; a transition publishes (seq+1, None) before (seq+1, root')."""
    def exposure(order):
        # Count observed states in which a cap issued under the old epoch still passes the guard
        # while the new root is already visible.
        state, cap, bad = (0, "r0"), 0, 0
        for state in order:
            bad += state[0] == cap and state[1] == "r1"
        return bad
    revoke_first = [(1, None), (1, "r1")]
    root_first = [(0, "r1"), (1, "r1")]
    ok(exposure(revoke_first) == 0, "P3 revoke-first: no state where an old cap meets the new root")
    ok(exposure(root_first) == 1, "P3 root-first (counterfactual): one state where an old cap meets the new root")
    live, caps = 0, []
    for _ in range(500):
        if R.random() < 0.3:
            caps.append(live)
        if R.random() < 0.1:
            live += 1
    passing = [c for c in caps if c == live]
    ok(len(passing) < len(caps) and all(c < live for c in caps if c not in passing), f"P3 after {live} advances {len(caps) - len(passing)} of {len(caps)} issued caps are stale; none can be refreshed")


def p4_challenge():
    """Login signs nonce||epoch under a domain-separated, length-prefixed buffer."""
    def varint(x):
        out = bytearray()
        while True:
            b = x & 0x7F
            x >>= 7
            out.append(b | (0x80 if x else 0))
            if not x:
                return bytes(out)
    def enc(*fields):
        return b"".join(varint(len(f)) + f for f in fields)
    small = [bytes(p) for k in range(0, 3) for p in itertools.product([0, 1, 0x80], repeat=k)]
    long = [bytes([R.randrange(256)]) * k for k in (126, 127, 128, 129, 255, 256)]
    vals = small + long
    seen, coll = {}, 0
    for d in vals:
        for t in small + long[:2]:
            for p in vals:
                b = enc(d, t, p)
                coll += b in seen and seen[b] != (d, t, p)
                seen[b] = (d, t, p)
    ok(coll == 0, f"P4 enc(domain, type, payload) is injective on {len(seen)} arbitrary triples, incl. lengths 0 and 126-256")
    ww_buf = lambda d, p: enc(d.encode(), f"/{d}/challenge".encode(), p)
    ok(ww_buf("ab", b"") != ww_buf("a", b"b") and ww_buf("ww-terminal-membrane", b"x") != ww_buf("ww-terminal-wallet", b"x"), "P4 ww's derived payload type keeps domains apart")
    ok(len(varint(300)) == 2 and varint(300) == bytes([0xAC, 0x02]), "P4 varint is LEB128")
    # Nonce collision (replay of a fresh challenge) within one epoch: birthday bound N^2 / 2^65.
    N = 10**9
    ok(N * N / 2**65 < 0.03, f"P4 1e9 logins by one key in one epoch collide on a 64-bit nonce with p <= {N*N/2**65:.4f}")


def p5_register():
    """Atom: single-writer register; seq advances by exactly one per changed value."""
    seq, cid, hist = 0, "c0", []
    for _ in range(300):
        new = R.choice(["c0", "c1", "c2", "c3"])
        writer = R.choice(["owner", "owner", "mallory"])
        if writer != "owner" or new == cid:
            continue  # NotOwner / NoChange revert
        seq += 1
        cid = new
        hist.append((seq, cid))
    ok(all(b[0] == a[0] + 1 for a, b in zip(hist, hist[1:])), "P5 seq is strictly increasing by one")
    ok(all(a[1] != b[1] for a, b in zip(hist, hist[1:])), "P5 consecutive heads differ (NoChange)")
    # IPNS floor: accept only higher seq; same seq with a different value is equivocation.
    floor, val, events = 5, "x", []
    for s, v in [(4, "y"), (5, "x"), (5, "z"), (6, "x"), (7, "w")]:
        if s < floor:
            events.append("reject-old")
        elif s == floor and v != val:
            events.append("equivocation")
        elif s > floor:
            events.append("advance" if v != val else "refresh")
            floor, val = s, v
        else:
            events.append("duplicate")
    ok(events == ["reject-old", "duplicate", "equivocation", "refresh", "advance"], f"P5 IPNS ordering floor: {events}")


def p6_finder():
    """Finder: dedup, cap at min(count, 16), stop on sink close."""
    for count in (0, 3, 16, 40):
        stream = [R.randrange(30) for _ in range(200)]
        out, seen = [], set()
        for peer in stream if count else []:
            if peer in seen:
                continue
            seen.add(peer)
            out.append(peer)
            if len(out) == min(count, 16):
                break
        ok(len(out) == min(count, 16, len(set(stream))) and len(set(out)) == len(out), f"P6 count={count}: {len(out)} unique results, <= 16")


def p7_fuel():
    """grant = min(quantum, lifetime, epoch); withLimits is a meet on ceilings."""
    INF = float("inf")
    for _ in range(2000):
        q, life, ep = R.randint(1, 10**6), R.choice([INF, R.randint(1, 10**6)]), R.choice([INF, R.randint(1, 10**6)])
        g = min(q, life, ep)
        assert g <= q and g <= life and g <= ep and g >= 1
        r1, r2 = R.choice([None, R.randint(1, 10**6)]), R.choice([None, R.randint(1, 10**6)])
        with_limits = lambda ceil, r: ceil if r is None else min(ceil, r)
        assert with_limits(with_limits(life, r1), r2) == with_limits(with_limits(life, r2), r1) <= life
    ok(True, "P7 grant <= every balance; derived ceilings commute and never exceed the parent")


def p8_leases():
    """Announcer: a provider record lives while its owner-lease count is positive."""
    leases, live = {}, set()
    for _ in range(1000):
        cid, op = R.randrange(5), R.choice(["acquire", "release"])
        if op == "acquire":
            leases[cid] = leases.get(cid, 0) + 1
            live.add(cid)
        elif leases.get(cid, 0) > 0:
            leases[cid] -= 1
            if leases[cid] == 0:
                live.discard(cid)
        assert live == {c for c, k in leases.items() if k > 0}
    ok(True, "P8 record live <=> lease count > 0 (final release withdraws it)")


if __name__ == "__main__":
    if "--offline" not in sys.argv:
        part1()
    for f in (p1_attenuation, p2_recursive_closure, p3_epoch, p4_challenge, p5_register, p6_finder, p7_fuel, p8_leases):
        f()
    print(f"\n{len(fails)} failure(s)")
    sys.exit(1 if fails else 0)
