# The genome probe (Theorem R)

Fetches PhiX174 (NC_001422.1), lambda (NC_001416.1) and SARS-CoV-2
(NC_045512.2) from NCBI E-utilities; stdlib only, exact integers.
Genomes land in /tmp/genomes/{phix,lambda,sars2}.fa.

k-mer occupancy (present / possible), against the random baseline
1 - 1/e scaled to each genome's length:
```
           k=2    k=4    k=6    k=8    k=10   k=12
PhiX174    100%   100%   96.9%  7.5%   0.6%   0.0%
random      100%  100%   100%   7.9%   0.6%   0.0%
lambda      100%  100%   99.0%  ...
```
PhiX at k=8: 7.5% against 7.9% random - statistically
indistinguishable from noise. The blanket's point: 65536/65536 where
random would give 63.2%.

lag agreement on the purine/pyrimidine projection (A/G=1):
```
           lag1   lag2   lag3   lag4   lag8   lag16
PhiX174    .500   .500   .540   .500   .500   .500
lambda     .500   .500   .541   .500   .500   .500
SARS-CoV-2 .500   .500   .520   .500   .500   .500
```
The lag-3 bump in all three: the codon period. The blanket's
signature is a dyadic cascade (0.531/0.563/0.625/0.750 at lags
16/32/64/128) - a different periodic language.

identical-or-complement row pairs (16-nt rows, block lags 1..16):
100% mixed at every lag, in all three genomes. The blanket's 0%
mixed is absent in nature.

reverse-complement palindromes (counts vs random expectation):
```
PhiX174    4-nt: 16 (rnd 21)   6-nt: 42 (rnd 84)   8-nt: ...
lambda     4-nt: 279 (rnd 303) 6-nt: 460 (rnd 758) ...
SARS-CoV-2 8-nt: 133 (rnd 117) ...
```
Phages under-sample palindromes (restriction-site avoidance): the
complement involution is used sparsely, defensively - never as
structure.

Verdict: the overlap is in the vocabulary, not the statistics.
Evolution keeps the 1-1/e problem on purpose (redundancy = mutation
tolerance); the de Bruijn torus is as far from a genome as the
blanket is from noise.
