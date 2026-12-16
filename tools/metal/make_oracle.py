#!/usr/bin/env python3
"""Generate oracle values for the emitted limb kernels: inputs plus the expected outputs computed in Python
big integers (not a second implementation of the emitted code, just the values the GPU must produce).
Writes oracle.txt next to this script."""
import math, random
random.seed(20261216)
M = 1 << 64
def limbs(v):
    v &= (1 << 128) - 1
    return v & (M - 1), v >> 64
lines = []
for _ in range(48):
    a = random.getrandbits(110); b = random.getrandbits(110)
    g = math.gcd(a, b)
    lines.append("gcd %d %d %d %d %d" % (*limbs(a), *limbs(b), g))
    d = random.getrandbits(60) + 1
    n = random.getrandbits(120)
    lines.append("div %d %d %d %d %d %d" % (*limbs(n), *limbs(d), *limbs(n // d)))
# normalise: 4 rays of 49 signed entries, divisible by a common g; expected = entries / g
for _ in range(4):
    g = random.getrandbits(24) + 1
    ray = [g * (random.getrandbits(36) - (1 << 35)) for _ in range(49)]
    want = [v // g for v in ray]   # floor division; g > 0, entries divisible so exact
    lines.append("norm " + " ".join(str(v) for v in ray) + " | " + " ".join(str(v) for v in want))
open("tools/metal/oracle.txt", "w").write("\n".join(lines) + "\n")
print("wrote", len(lines), "oracle lines")
