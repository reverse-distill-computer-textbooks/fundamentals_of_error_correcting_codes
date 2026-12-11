# Start here

Four questions recur through the book: *How many distinct messages can this code carry? Which corruptions are distinguishable? What algorithm recovers a message from those observations? Which assumptions make that algorithm work?* Keep those questions separate as you move from algebraic constructions to iterative decoding.

![Where a hard syndrome decoder and a soft decoder differ](diagrams/decode.svg)

- For a first pass, use [linear codes](chapters/01.md), [size bounds](chapters/02.md), [finite fields](chapters/03.md), and [cyclic codes](chapters/04.md).
- For algebraic decoding, continue with [the BCH family](chapters/05.md). A generator or check matrix alone is not a decoder.
- For evidence that is not hard-sliced, read [convolutional codes](chapters/14.md) then [soft and iterative decoding](chapters/15.md). Take care not to confuse the most likely whole path with the most likely bit at each position.

## Golay syndrome lab

[Python](examples/python/golay.py) · [Rust](examples/rust/golay.rs) · [Python test](tests/test_golay.py) · [Walkthrough](examples/GOLAY.md)

In the binary [23,12,7] code, all 2,048 binary masks of weight at most three have distinct 11-bit syndromes, filling the entire syndrome space. The decoder looks up one mask and removes it. We verify minimum distance and codebook membership with a separate polynomial multiplication oracle and test 12,288 correctable words. A weight-four corruption can land closer to another codeword: a clean syndrome after decoding does not prove faithful repair.

## Soft parity lab

[Python](examples/python/soft_parity.py) · [Rust](examples/rust/soft_parity.rs) · [Python test](tests/test_soft_parity.py)

Take independent channel LLRs (positive means bit 0), conditioned on an even constraint. Compute the extrinsic message by multiplying the hyperbolic-tangent terms for the other variables and then applying the inverse transform. With LLRs 2, −1, 0.3 the weak third decision changes from 0 to 1; the posterior LLR for it is about −0.435326. A reference implementation sums separately over even binary assignments, and both ports check every one of 3,900 vectors of sizes 2–5 from five reliability levels. Inputs are bounded to avoid rounding an inverse-transform argument to ±1. This is exact for one factor with independent inputs, not evidence that iterative belief propagation converges on a general loopy graph.

## Compare the contracts

Syndrome decoding in the lab acts on hard bit positions and has a deterministic worst-case radius. The soft parity lab conditions real-valued evidence and computes marginals, not a block correction radius. In real designs, verify both the compatibility of the measurement model and the expected miscorrection or nonconvergence modes.
