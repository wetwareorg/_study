import unittest

import check


class TailscalePrimitivesTest(unittest.TestCase):
    def test_distributive_grant_lattice(self):
        self.assertEqual(check.check_distributive_grant_lattice(), 16**3)

    def test_netmap_and_tka_pin_split(self):
        self.assertEqual(len(check.check_netmap_and_tka_pin_split()), 64)


if __name__ == "__main__":
    unittest.main()
