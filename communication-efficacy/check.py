#!/usr/bin/env python3
"""In-process falsification checks, not a wire protocol or latency benchmark."""

import argparse
import hashlib
import itertools
import os
import random
import sys
from dataclasses import dataclass
from pathlib import Path
from time import perf_counter
from types import ModuleType
from urllib.request import urlopen

CATALOG_SHA = "27e7d42950d60a135dde820508d4e392378e904b"
CATALOG_FILES = {
    "git1": "14381d8654385cfc695e20c99546f1ab5099acde3472b92e110fefe1b322cb23",
    "bit1": "ecdcaaa009ca626a9630d2f838ab59c9cf3aeb7085957bed46b127920bfa0769",
    "web1": "d62a67da3ddb7c81a2b96aa91368ae3d90a4b6d53910a0a520f668a599329c60",
    "port1": "724520110ba24e52a4fe7232201311154fdc2177e27cb4e71838fdc5ceab019c",
}
SEED = 171
SCOPE = "research/communication-efficacy"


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


git1, bit1, web1, port1 = load_catalog()
HASH_BYTES = len(git1.trie(()))


def domains():
    # Ask the catalog digest hooks for the node/root domains instead of defining wire bytes.
    inputs = []

    def capture(data):
        inputs.append(data)
        return git1.b3(data)

    git1.trie((bytes(HASH_BYTES), bytes([128]) + bytes(HASH_BYTES - 1)), capture)
    node = inputs[-1][:-2 * HASH_BYTES]
    git1.root(git1.Graph(), capture)
    return node, inputs[-1][:-2 * HASH_BYTES]


NODE_DOMAIN, ROOT_DOMAIN = domains()


def trie_paths(ids):
    inputs = {}

    def capture(data):
        result = git1.b3(data)
        inputs[result] = data.partition(b"\0")[2]
        return result

    head = git1.trie(ids, capture)
    paths = {}

    def walk(node, path):
        contents = inputs[node]
        if len(contents) == HASH_BYTES:
            paths[contents] = path[::-1]
        else:
            left, right = contents[:HASH_BYTES], contents[HASH_BYTES:]
            walk(left, path + ((False, right),))
            walk(right, path + ((True, left),))

    if ids:
        walk(head, ())
    return head, paths


def verify_path(record_id, path, head):
    node = git1.trie((record_id,))
    for sibling_on_left, sibling in path:
        if type(sibling_on_left) is not bool or len(sibling) != HASH_BYTES:
            return False
        children = sibling + node if sibling_on_left else node + sibling
        node = git1.b3(NODE_DOMAIN + children)
    return node == head


def identify(record, digest=git1.b3):
    return (record.vid if isinstance(record, git1.Vertex) else record.eid)(digest)


def record_bytes(record):
    # The reference requires a digest-sized return value; count its preimage separately.
    lengths = []

    def capture(data):
        lengths.append(len(data.partition(b"\0")[2]))
        return bytes(HASH_BYTES)

    identify(record, capture)
    return lengths[0]


@dataclass(frozen=True)
class Entry:
    record_id: bytes
    record: object
    path: tuple

    def size(self):
        return HASH_BYTES + record_bytes(self.record) + (1 + HASH_BYTES) * len(self.path)


@dataclass(frozen=True)
class Have:
    roots: tuple
    groups: tuple

    def size(self):
        return sum(map(len, self.roots)) + sum(entry.size() for group in self.groups for entry in group)


def record_maps(graph):
    return tuple({identify(item): item for item in records} for records in (graph.vertices, graph.edges))


def answer_have(sender_records, requested):
    roots, groups = [], []
    for records, wanted in zip(sender_records, requested, strict=True):
        head, paths = trie_paths(records)
        roots.append(head)
        groups.append(tuple(Entry(record_id, records[record_id], paths[record_id]) for record_id in wanted))
    return Have(tuple(roots), tuple(groups))


def receive(receiver, wanted, index, have):
    if git1.b3(ROOT_DOMAIN + b"".join(have.roots)) != wanted:
        raise ValueError("wanted root mismatch")
    source_records, delta_records = [], []
    for ids, records, entries, head in zip(
        index, record_maps(receiver), have.groups, have.roots, strict=True
    ):
        if tuple(sorted(set(ids))) != ids or git1.trie(ids) != head:
            raise ValueError("index mismatch")
        missing = tuple(record_id for record_id in ids if record_id not in records)
        if tuple(entry.record_id for entry in entries) != missing:
            raise ValueError("incomplete or unordered have")
        for entry in entries:
            if identify(entry.record) != entry.record_id or not verify_path(entry.record_id, entry.path, head):
                raise ValueError("invalid inclusion proof or record")
            records[entry.record_id] = entry.record
        source_records.append(tuple(records[record_id] for record_id in ids))
        delta_records.append(tuple(entry.record for entry in entries))
    source = git1.join_validated(git1.Graph(), git1.Graph(*source_records))
    if git1.root(source) != wanted:
        raise ValueError("receiver root mismatch")
    joined = git1.join_validated(receiver, git1.Graph(*delta_records))
    return joined, len(delta_records[1])


def pull(receiver, sender):
    wanted = git1.root(sender)
    size = len(wanted) * 2 + 1  # Advertised root, want, and reply tag.
    if git1.root(receiver) == wanted:
        return receiver, 0, size, True
    local, remote = record_maps(receiver), record_maps(sender)
    index = tuple(tuple(sorted(records)) for records in remote)
    requested = tuple(tuple(item for item in ids if item not in own) for ids, own in zip(index, local))
    size += HASH_BYTES * sum(map(len, index + requested))
    have = answer_have(remote, requested)
    joined, verified = receive(receiver, wanted, index, have)
    return joined, verified, size + have.size(), False


def graph_parts(count, rng, start=0, anchors=()):
    vertices, edges = [], []
    parents = list(anchors)
    for rank in range(start, start + count):
        vertex = git1.Vertex(f"v{rank}", rank, rng.randbytes(HASH_BYTES))
        ref = git1.Ref(vertex.vid(), rank)
        if parents:
            edges.append(git1.Edge("link", (rng.choice(parents),), (ref,), rng.randbytes(HASH_BYTES)))
        vertices.append(vertex)
        parents.append(ref)
    return git1.Graph(tuple(vertices), tuple(edges))


def efficacy(size):
    rng = random.Random(SEED)
    base = graph_parts(size // 2, rng)
    delta = graph_parts(size - size // 2, rng, size // 2, git1.vertex_refs(base.vertices))
    sender = git1.join_validated(base, delta)
    result, verified, size_bytes, _ = pull(base, sender)
    if result != sender or verified != len(delta.edges) or not verified:
        raise AssertionError("expected the entire delta to verify")
    return verified, size_bytes, size_bytes * 8 / verified


def shards(count):
    rng = random.Random(SEED)
    base = graph_parts(8, rng)
    anchors = git1.vertex_refs(base.vertices)
    deltas = [graph_parts(8, rng, 8 * (i + 1), anchors) for i in range(count)]
    return base, deltas


def fold(base, deltas):
    for delta in deltas:
        base = git1.join_validated(base, delta)
    return base


def lock_check():
    rng = random.Random(SEED)
    base, deltas = shards(8)
    for size in range(2, 6):
        expected = git1.root(fold(base, deltas[:size]))
        for order in itertools.permutations(deltas[:size]):
            if git1.root(fold(base, order)) != expected:
                raise AssertionError("join order changed the root")
    expected = git1.root(fold(base, deltas))
    for _ in range(200):
        if git1.root(fold(base, rng.sample(deltas, len(deltas)))) != expected:
            raise AssertionError("join order changed the root")
        replicas = [git1.join_validated(base, delta) for delta in deltas]
        while len(replicas) > 1:
            a = replicas.pop(rng.randrange(len(replicas)))
            b = replicas.pop(rng.randrange(len(replicas)))
            replicas.append(git1.join_validated(a, b))
        if git1.root(replicas[0]) != expected:
            raise AssertionError("join tree changed the root")
    return expected.hex()


def mirror_check(count):
    if count < 1 or count & (count - 1):
        raise ValueError("mirror count must be a positive power of two")
    base, deltas = shards(count)
    expected = git1.root(fold(base, deltas))
    mirrors = [git1.join_validated(base, delta) for delta in deltas]
    size = 0
    converged = 0 if count == 1 else None
    for round_index in range(count.bit_length()):
        distance = (1 << round_index) if round_index + 1 < count.bit_length() else 1
        exchanges = [pull(mirror, mirrors[(i + distance) % count]) for i, mirror in enumerate(mirrors)]
        size += sum(exchange[2] for exchange in exchanges)
        mirrors = [exchange[0] for exchange in exchanges]
        if converged is None and all(git1.root(graph) == expected for graph in mirrors):
            converged = round_index + 1
        if all(exchange[3] for exchange in exchanges):
            if converged is None or not all(git1.root(graph) == expected for graph in mirrors):
                raise AssertionError("local same replies did not establish global convergence")
            return converged, round_index + 1, size
    raise AssertionError("mirrors did not confirm convergence")


def hash_rate(samples=100_000):
    rng = random.Random(SEED)
    payload, challenge = rng.randbytes(HASH_BYTES), rng.randbytes(HASH_BYTES)
    start = perf_counter()
    for counter in range(samples):
        bit1.work(SCOPE, payload, challenge, counter)
    return samples / (perf_counter() - start)


def postage(bits, trials=12):
    rng = random.Random(SEED)
    counts = []
    for _ in range(trials):
        payload, challenge = rng.randbytes(HASH_BYTES), rng.randbytes(HASH_BYTES)
        stamp = bit1.mint(SCOPE, payload, challenge, bits)
        used = set()
        inputs = []

        def count_hash(data):
            inputs.append(data)
            return bit1.b3(data)

        if bit1.verify(stamp, bits, {challenge}, used, count_hash) is not None or len(inputs) != 1:
            raise AssertionError("fresh stamp did not verify with one hash")
        if bit1.verify(stamp, bits, {challenge}, used) != "stale_challenge":
            raise AssertionError("stamp was accepted twice")
        counts.append(stamp["counter"] + 1)
    return counts


def field_widths():
    challenge, payload = bytes(HASH_BYTES), bytes(HASH_BYTES)
    stamp = bit1.mint(SCOPE, payload, challenge, 1)
    counter = stamp["counter"]
    for candidate in range(counter + 1, counter + 100):
        alternate = dict(stamp, counter=candidate)
        if bit1.verify(alternate, 1, {challenge}, set()) is None:
            edge = port1.make_edge(challenge, payload, port1.COMBINE_ID, b"levels")
            port1.verify_edge(edge, b"levels")
            return len(bytes.fromhex(stamp["payload"])) * 8, len(edge.encode()) * 8
    raise AssertionError("did not find an accepted non-minimal counter")


def reactor_port_check():
    """Verify local web1 Q30 replay, bad_weight, receiver combine, and cone-scoped max."""
    pin_blob = web1.LUMA_WEB1
    iface = port1.sha256(pin_blob)
    pins = {iface: pin_blob}
    src_a = bytes([10, 20, 30, 240, 220, 200])
    src_b = bytes([240, 220, 200, 10, 20, 30])
    out_a = web1.apply_stage(pin_blob, src_a)
    out_b = web1.apply_stage(pin_blob, src_b)
    e1 = port1.make_edge(bytes.fromhex("21" * 32), iface, port1.COMBINE_MAX, out_a)
    e2 = port1.make_edge(bytes.fromhex("22" * 32), iface, port1.COMBINE_MAX, out_b)
    cone = {e1.src, e2.src}
    head_ab, levels_ab = port1.replay_cut(
        [e1, e2], {e1.id: src_a, e2.id: src_b}, pins, expected_combine=port1.COMBINE_MAX, trust_cone=cone
    )
    head_ba, levels_ba = port1.replay_cut(
        [e2, e1], {e1.id: src_a, e2.id: src_b}, pins, expected_combine=port1.COMBINE_MAX, trust_cone=cone
    )
    if head_ab != head_ba or levels_ab != levels_ba:
        raise AssertionError("port1 replay_cut depended on insertion order")
    # Opaque non-web1 pin must refuse bad_weight.
    opaque = b"opaque non-web1 bytes"
    opaque_iface = port1.sha256(opaque)
    opaque_edge = port1.make_edge(bytes.fromhex("55" * 32), opaque_iface, port1.COMBINE_ID, b"\x01")
    for expected_code, action in (
        ("bad_weight", lambda: port1.join_cut([opaque_edge], {opaque_edge.id: b"\x01"}, {opaque_iface: opaque}, expected_combine=port1.COMBINE_ID)),
        ("combine_conflict", lambda: port1.replay_cut([e1], {e1.id: src_a}, pins, expected_combine=port1.COMBINE_CAT)),
        ("unpinned", lambda: port1.replay_cut([e1, port1.make_edge(bytes.fromhex("ff" * 32), iface, port1.COMBINE_MAX, out_a)], {e1.id: src_a, port1.make_edge(bytes.fromhex("ff" * 32), iface, port1.COMBINE_MAX, out_a).id: src_a}, pins, expected_combine=port1.COMBINE_MAX, trust_cone=cone)),
        ("root_mismatch", lambda: port1.replay_cut([e1], {e1.id: src_a}, pins, expected_combine=port1.COMBINE_MAX, attached_weights={e1.id: b"wrong"}, trust_cone=cone)),
    ):
        try:
            action()
        except port1.Refusal as err:
            if err.code != expected_code:
                raise AssertionError(f"expected {expected_code}, got {err.code}") from err
        else:
            raise AssertionError(f"expected refusal {expected_code}")
    return head_ab.hex()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--deterministic", action="store_true", help="omit machine-dependent timing")
    args = parser.parse_args()
    print(f"Catalog {CATALOG_SHA}; seed {SEED}")
    print("git/1 modeled exchange: vertices  verified_edges  bytes  bits/verified_edge")
    for size in (16, 64, 256, 1024):
        verified, size_bytes, ratio = efficacy(size)
        print(f"{size:4}  {verified:4}  {size_bytes:7}  {ratio:8.2f}")
    print(f"Core joins: 152 exhaustive orders, 200 shuffled orders, 200 random trees; root {lock_check()}")
    print(f"port/1 local web1 Q30 replay: order-independent cone-scoped max head {reactor_port_check()}")
    print("bit/1: difficulty  expected_hashes  mean_mint_hashes (12 trials); verify=1 hash")
    costs = {}
    for bits in (0, 4, 8, 12, 16):
        counts = postage(bits)
        costs[bits] = sum(counts) / len(counts)
        print(f"{bits:2}  {2 ** bits:6}  {costs[bits]:10.2f}")
    print("Mirrors: count  convergence_rounds  same_confirmation_round  bytes_through_same")
    for count in (2, 4, 8, 16):
        converge, same, size_bytes = mirror_check(count)
        print(f"{count:2}  {converge:2}  {same:2}  {size_bytes:7}")
    payload_bits, port_bits = field_widths()
    print("Covert-channel leakage epsilon: UNMEASURED (no protected-source distribution or channel observation model)")
    print(f"Field widths only: bit/1 payload {payload_bits} bits, counter 64 bits "
          f"(non-minimal valid counter accepted); port/1 entire edge {port_bits} bits")
    if not args.deterministic:
        rate = hash_rate()
        print(f"Machine-dependent: {rate:,.0f} bit/1 work hashes/s")
        print("Machine-dependent: difficulty  expected_s/accepted_edge  sampled_mint_work_s/accepted_edge")
        for bits, mean in costs.items():
            print(f"{bits:2}  {2 ** bits / rate:.6g}  {mean / rate:.6g}")


if __name__ == "__main__":
    main()
