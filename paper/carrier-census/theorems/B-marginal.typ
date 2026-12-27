#import "../lib.typ": *
// Theorem B — the marginal orbit signature. The flail: an orbit named by its
// resonance, classified by pure arithmetic, no group machinery at match time.

== Theorem B (marginal orbit signature)

*Statement.* For a facet $F$ with vertex-value function $f$, the sorted
multiset of the per-party marginals of $f$ —
$M_A = "sort"_a sum_b f(a,b), quad M_B = "sort"_b sum_a f(a,b)$ —
is an invariant of the $G$-orbit of $F$, up to common sign. At $q = 8$ it
separates all eleven classes.

*Engine.* Invariant theory: the scenario group permutes the strategies within
each party, the marginals permute with them, the sorted multisets survive.
The ray's arbitrary sign is the one freedom; the signature is taken up to
common negation.

*Receipt.* 129,085 of 129,085 facets classified by signature alone, in exact
agreement with the orbit-BFS ground truth, zero mismatches. Two independent
instruments — group-theoretic traversal and arithmetic matching — agree on
the full census.

*Honest cost.* The signature needs the facet's ray, whose reconstruction is
the nullspace solve; the BFS (which needs neither ray nor signature) keeps
the discovery crown at 0.6 s against 24.7 s. The signature's office is
certification and labeling of facets already in hand, not discovery.
