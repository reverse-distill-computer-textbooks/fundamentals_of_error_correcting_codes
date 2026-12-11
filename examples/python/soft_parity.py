"""Exact inference on a single even-parity factor with finite |LLR| <= 12."""
import math


def check_extrinsic(llrs: list[float]) -> list[float]:
    if not 2 <= len(llrs) <= 8 or any(not math.isfinite(x) or abs(x) > 12 for x in llrs):
        raise ValueError("expected 2..8 finite LLRs in [-12, 12]")
    v = [math.tanh(x / 2) for x in llrs]
    return [2 * math.atanh(math.prod(v[:i] + v[i+1:])) for i in range(len(v))]


if __name__ == "__main__":
    channel = [2.0, -1.0, 0.3]
    post = [x+y for x,y in zip(channel, check_extrinsic(channel))]
    print("Hard decisions:", [int(x < 0) for x in channel])
    print("Posterior decisions:", [int(x < 0) for x in post])
    print("Posterior LLR:", ", ".join(f"{x:.6f}" for x in post))
