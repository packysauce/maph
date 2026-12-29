# The tower probe (Theorem O)

Reads the decoded answer key at /tmp/a3kino/blanket256.txt; regenerates
from `blanket_dump` if absent. stdlib only, exact integers.

The window tower: 2x2-block windows at each dyadic altitude
```
alt   matrix   symbol bits  positions  distinct   ratio
  0   256x256           1     65536       16   0.0%
  1   128x128           4     16384    16384 100.0%
  2     64x64          16      4096     4096 100.0%
  3     32x32          64      1024     1024 100.0%
  4     16x16         256       256      256 100.0%
  5       8x8        1024        64       64 100.0%
  6       4x4        4096        16       16 100.0%
```
The mirror ladder: block-row pairs at half-height, per altitude
```
alt 0 (256x256): identical 96, complement 32, mixed  0 of 128 row pairs
alt 1 (128x128): identical 32, complement  0, mixed 32 of  64 block-row pairs
alt 2 ( 64x64): identical  0, complement  0, mixed 32 of  32
alt 3 ( 32x32): identical  0, complement  0, mixed 16 of  16
alt 4 ( 16x16): identical  0, complement  0, mixed  8 of   8
alt 5 (  8x8): identical  0, complement  0, mixed  4 of   4
alt 6 (  4x4): identical  0, complement  0, mixed  2 of   2
```
Reading: injectivity above altitude 1 is vacuous (the address space
outgrows the position count); the perfect-map property bites at
exactly one altitude. The complement relation is a single-row
property and does not survive blocking: a 2x2 block pairs an
identical row with a complementary one, so its symbol is neither
equal to nor the complement of its half-height partner. One matrix;
one perfect altitude; each altitude owns a different relation.

(The first run of this probe carried a dead `elif` that swallowed the
non-identical pairs and reported 0/0/0 — impossible, and the
impossibility was the catch. The fixed run is the table above.)
