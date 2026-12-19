#!/usr/bin/env python3
"""Generate oracle values for the emitted `adjacent_pair` predicate: random masks, pairs, and the verdict
computed in Python (the definition: shared >= min and no third ray contains the common zero set)."""
import random
random.seed(20261217)
W = 4
lines = []
def popcount(x): return bin(x).count("1")
for _ in range(200):
    live = random.randint(3, 24)
    # build masks from a small pool of rows so intersections are common
    pool = [random.getrandbits(30) for _ in range(10)]
    masks = []
    for t in range(live):
        ws = [0] * W
        for _ in range(random.randint(1, 6)):
            b = random.choice(range(30))
            ws[b // 64] |= 1 << (b % 64)
        masks.append(ws)
    # a shared pool so pairs share bits often
    base = [0] * W
    for _ in range(random.randint(0, 6)):
        b = random.choice(range(30))
        base[b // 64] |= 1 << (b % 64)
    for t in range(live):
        if random.random() < 0.8:
            for w in range(W): masks[t][w] |= base[w]
    p, q = random.sample(range(live), 2)
    min_shared = random.choice([0, 2, 4, 6])
    inter = [masks[p][w] & masks[q][w] for w in range(W)]
    shared = sum(popcount(x) for x in inter)
    verdict = 1 if shared >= min_shared else 0
    if verdict:
        for t in range(live):
            if t == p or t == q: continue
            if all((masks[t][w] & inter[w]) == inter[w] for w in range(W)):
                verdict = 0
                break
    flat = [x for ws in masks for x in ws]
    lines.append("adj %d %d %d %d %s %d" % (min_shared, live, p, q, " ".join(str(x) for x in flat), verdict))
open("tools/metal/adj_oracle.txt", "w").write("\n".join(lines) + "\n")
print("wrote", len(lines), "adjacency oracle lines")
