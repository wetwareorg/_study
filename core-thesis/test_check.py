import unittest

import check


class CoreThesisTest(unittest.TestCase):
    def test_git1_collision_and_proofs(self):
        self.assertEqual(len(check.check_git1_collision_and_proofs()), 64)

    def test_bit1_scope_binding_no_burn(self):
        self.assertEqual(len(check.check_bit1_scope_binding_no_burn()), 64)

    def test_port1_and_web1_hardening(self):
        self.assertEqual(len(check.check_port1_and_web1_hardening()), 64)

    def test_netmap1_membrane_and_tka_split(self):
        self.assertEqual(len(check.check_netmap1_membrane_and_tka_split()), 64)

    def test_bounded_distributive_lattice(self):
        self.assertEqual(check.check_bounded_distributive_lattice(), 16**3)

    def test_channel_physics_swap_over_git1(self):
        root, rejected = check.check_channel_physics_swap_over_git1(seed=2026)
        self.assertEqual(len(root), 64)
        self.assertEqual(rejected, 96)

    def test_main_deterministic(self):
        self.assertEqual(check.main(["--deterministic"]), 0)


if __name__ == "__main__":
    unittest.main()
