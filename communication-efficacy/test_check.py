import random
import unittest
from dataclasses import replace

import check


class ExchangeTest(unittest.TestCase):
    def setUp(self):
        self.git = check.git1
        self.base, self.deltas = check.shards(2)
        self.sender = self.git.join_validated(self.base, self.deltas[0])
        self.wanted = self.git.root(self.sender)
        local, remote = map(check.record_maps, (self.base, self.sender))
        self.index = tuple(tuple(sorted(group)) for group in remote)
        missing = tuple(tuple(item for item in ids if item not in own) for ids, own in zip(self.index, local))
        self.have = check.answer_have(remote, missing)

    def test_delta_wire_accounting_and_receiver_root(self):
        joined, verified, size, same = check.pull(self.base, self.sender)
        self.assertEqual(joined, self.sender)
        self.assertEqual(verified, 8)
        self.assertFalse(same)
        records = self.deltas[0].vertices + self.deltas[0].edges
        field_bytes = sum(check.record_bytes(record) for record in records)
        hops = sum(len(entry.path) for group in self.have.groups for entry in group)
        id_count = sum(map(len, self.index)) + 2 * len(records)
        self.assertEqual(size, 65 + 64 + 32 * id_count + field_bytes + 33 * hops)

    def test_same_empty_graph_and_no_delta(self):
        empty = self.git.Graph()
        self.assertEqual(check.pull(empty, empty), (empty, 0, 65, True))
        joined, verified, _, same = check.pull(self.sender, empty)
        self.assertEqual((joined, verified, same), (self.sender, 0, False))

    def test_missing_records_and_wrong_wanted_root(self):
        vertices, edges = self.have.groups
        with self.assertRaisesRegex(ValueError, "incomplete"):
            check.receive(self.base, self.wanted, self.index, replace(self.have, groups=(vertices, edges[:-1])))
        with self.assertRaisesRegex(ValueError, "wanted root mismatch"):
            check.receive(self.base, bytes(32), self.index, self.have)
        with self.assertRaisesRegex(ValueError, "index mismatch"):
            vd, ed = self.index
            check.receive(self.base, self.wanted, (vd, ed[:-1]), self.have)

    def test_tampered_path_rejected(self):
        vertices, edges = self.have.groups
        bad = replace(edges[0], path=())
        changed = replace(self.have, groups=(vertices, (bad,) + edges[1:]))
        with self.assertRaisesRegex(ValueError, "invalid inclusion proof"):
            check.receive(self.base, self.wanted, self.index, changed)

    def test_matching_root_is_not_enough_for_bad_rank(self):
        edge = self.sender.edges[0]
        invalid = replace(edge, src=(replace(edge.src[0], rank=edge.tgt[0].rank),))
        bad_graph = replace(self.sender, edges=(invalid,) + self.sender.edges[1:])
        with self.assertRaisesRegex(self.git.Refusal, "rank_mismatch"):
            check.pull(self.base, bad_graph)

    def test_trie_proofs_bind_to_catalog_root(self):
        rng = random.Random(check.SEED)
        for size in (0, 1, 2, 9):
            ids = tuple(rng.randbytes(32) for _ in range(size))
            head, paths = check.trie_paths(ids)
            self.assertEqual(head, self.git.trie(ids))
            self.assertEqual(set(ids), paths.keys())
            for index_id, path in paths.items():
                self.assertTrue(check.verify_path(index_id, path, head))
                self.assertFalse(check.verify_path(bytes(32), path, head))


class MeasurementTest(unittest.TestCase):
    def test_join_order_and_mirror_schedule(self):
        self.assertEqual(len(check.lock_check()), 64)
        self.assertEqual(check.mirror_check(1), (0, 1, 65))
        rounds, same, size = check.mirror_check(4)
        self.assertEqual((rounds, same), (2, 3))
        self.assertGreater(size, 4 * 65 * same)
        for count in (0, 3):
            with self.assertRaisesRegex(ValueError, "positive power of two"):
                check.mirror_check(count)

    def test_postage_and_field_widths(self):
        self.assertEqual(check.postage(0, trials=3), [1, 1, 1])
        work = check.postage(8, trials=4)
        self.assertEqual(len(work), 4)
        self.assertGreater(sum(work), 4)
        self.assertEqual(check.field_widths(), (256, 1032))

    def test_reactor_port_local_web1_replay(self):
        self.assertEqual(len(check.reactor_port_check()), 64)


if __name__ == "__main__":
    unittest.main()
