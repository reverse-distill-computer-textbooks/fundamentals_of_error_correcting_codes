"""Cyclic binary Golay(23,12,7) hard-decision teaching decoder."""
from itertools import combinations

G = 0xAE3


def remainder(x):
    while x.bit_length() > 11:
        x ^= G << (x.bit_length() - 12)
    return x


LEADERS = {}
for w in range(4):
    for support in combinations(range(23), w):
        e = sum(1 << i for i in support)
        s = remainder(e)
        assert s not in LEADERS
        LEADERS[s] = e
assert len(LEADERS) == 2048


def encode(m):
    if not 0 <= m < 4096:
        raise ValueError("expected 12-bit message")
    x = m << 11
    return x ^ remainder(x)


def decode(received):
    if not 0 <= received < 1 << 23:
        raise ValueError("expected 23-bit word")
    word = received ^ LEADERS[remainder(received)]
    return word >> 11


if __name__ == "__main__":
    e = sum(1 << i for i in range(23) if G >> i & 1 and (G & ((1 << (i+1))-1)).bit_count() <= 4)
    print(f"four flips from zero: {e:#05x}; decoded message: {decode(e)}")
