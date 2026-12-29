#import "../lib.typ": *
// Theorem R — nature's census. The negative result that sharpens
// the blanket: real genomes track the coin-toss baseline, and the
// perfect map is as far from a genome as the blanket is from noise.

== Theorem R (nature's census)

*Statement.* Run the census measures on published genomes (PhiX174,
lambda, SARS-CoV-2). (i) k-mer occupancy tracks the coin-toss
baseline $1 - 1\/e$ at every scale — PhiX at $k = 8$ sits at $7.5%$
against $7.9%$ random — no genome is a perfect map, and the
$1 - 1\/e$ deficit the blanket's construction defeats is the regime
life *keeps*. (ii) The identical-or-complement structure is absent:
$100%$ mixed at every block lag. (iii) The one measured periodicity
is the codon period, a lag-3 bump in all three genomes ($0.540,
0.541, 0.520$) — life counts in threes where the blanket counts in
powers of two. (iv) Reverse-complement palindromes sit at or below
random (lambda: $460$ against $758$ expected — restriction-site
avoidance). The overlap with DNA is in the vocabulary (complement
involutions, windows as addresses), not the statistics: evolution
builds redundant, mutation-tolerant dictionaries, never the de
Bruijn torus.

*Form.* Receipt: the genome probe and its numbers,
`notes/genome-probe.py` in this paper's directory; genomes fetched
from NCBI E-utilities (NC_001422.1, NC_001416.1, NC_045512.2).
