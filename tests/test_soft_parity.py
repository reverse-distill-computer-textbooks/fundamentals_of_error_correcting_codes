import itertools
import math
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from soft_parity import check_extrinsic


class SoftParity(unittest.TestCase):
    def test_exact_marginals(self):
        cases = 0
        for n in range(2, 6):
            words = [b for b in itertools.product((0, 1), repeat=n) if sum(b) % 2 == 0]
            for obs in itertools.product((-4.0, -0.3, 0.0, 0.3, 4.0), repeat=n):
                scores = [math.exp(sum(x for x,b in zip(obs, bits) if b == 0)) for bits in words]
                for i, ext in enumerate(check_extrinsic(obs)):
                    a, b = [sum(p for w,p in zip(words,scores) if w[i] == v) for v in (0,1)]
                    self.assertAlmostEqual(math.log(a/b), obs[i]+ext, places=10)
                cases += 1
        self.assertEqual(cases, 3900)

    def test_edges(self):
        for obs in ([0.0], [0.0, float("nan")], [13., 0.]):
            with self.assertRaises(ValueError):
                check_extrinsic(obs)
        self.assertTrue(all(math.isfinite(x) for x in check_extrinsic([12.] * 8)))
