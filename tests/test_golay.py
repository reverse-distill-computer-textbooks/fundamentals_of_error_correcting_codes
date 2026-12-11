import sys
from pathlib import Path
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from golay import G, LEADERS, decode, encode


def product(q):
    ans = 0
    for i in range(12):
        if q >> i & 1:
            ans ^= G << i
    return ans


class Golay(unittest.TestCase):
    def test_oracle(self):
        words = [product(q) for q in range(4096)]
        self.assertEqual(len(set(words)), 4096)
        self.assertEqual(min(x.bit_count() for x in words[1:]), 7)
        self.assertEqual({encode(q) for q in range(4096)}, set(words))
        for m in (0, 1, 0x123, 0x555, 0xAAA, 4095):
            for e in LEADERS.values():
                self.assertEqual(decode(encode(m) ^ e), m)
        for y in (0, 0x63, 0xAE3, 0x51125, 0x3FFFFF, 0x7FFFFF):
            best = min(words, key=lambda v: (v ^ y).bit_count())
            self.assertEqual(decode(y), best >> 11)
        self.assertEqual((0x63).bit_count(), 4)
        self.assertEqual(decode(0x63), 1)
        for n in (-1, 1 << 23):
            with self.assertRaises(ValueError):
                decode(n)
