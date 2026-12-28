#import "../lib.typ": *
// Theorem L — the marginal-profile law. The de Bruijn read chain
// marginalises the newest answer digit once per read; the number of
// distinct values of the first marginal saturates at q + 1 exactly off
// the bipartition-structured classes.

== Theorem L (the marginal-profile law and the bipartition bound)

*Statement.* On the balanced rung $(2, q, 2, q)$ the vertex space is
$q^4 = B(q, 4)$: the answer vector is a four-letter word over $bb(Z)\/q$
and the newest digit is the setting-0 answer $b_0$. Let $d_1, d_2, d_3$
be the number of distinct values of the one-, two- and three-letter
reads $A f, A^2 f, A^3 f$, where $(A f)(w) = sum_(c < q) f("successor"(w, c))$
counts the lit one-letter continuations of $w$ (and $A^4 f$ is the
popcount). Let $"tier"$ be the row-vocabulary count: the distinct row
words of the bunched $q^2 times q^2$ matrix. Then $d_1 <= q + 1$
always, and at $q = 4$ (all $34$ certified classes) three conditions
coincide: $d_1 = 5$, $d_1 = q + 1$, and the class's $b_0$-block
patterns factor through *no* bipartition of $bb(Z)\/4$, if and only if
$"tier" >= 9$. The $11$ unsaturated classes are exactly the masks that
factor through a bipartition: ${0} | {1, 2, 3}$ gives
$c_2, c_7, c_15, c_16, c_18, c_22$, and ${0, 1} | {2, 3}$ gives
$c_5, c_6, c_15, c_17, c_23, c_33$ ($c_15$, the noble gas, factors
through every partition); the other five bipartitions are realized by
no class but $c_15$. At $q = 3$ the $(2, 1)$ split is the recorded
exception: $c_2$ and $c_3$ ($"tier" = 4$) saturate at $d_1 = 4 = q + 1$
while factoring through a bipartition, because ${0, 1, 2, 3}$ is the
whole count range; at $q = 2$, $c_0$ ($"tier" = 4$) saturates at
$d_1 = 3$ and $c_1$ ($"tier" = 2$) does not.

*Form.* The registry claims `TheMarginalProfileSaturatesOffTheBipartitions`
(checkpoint witness over `bell_2222`, `bell_2333`, `bell_2244`) and
`TheBipartitionBlockHasAtMostFourCounts` (const, exhaustive for
$q = 2 dots 16$): a block constant on the two cells of a bipartition
with sizes $(a, q - a)$ has lit count in the subset sums
${0, a, q - a, q}$ — at most four values, strictly fewer than $q + 1$
for every $q >= 4$. So for every $q >= 4$, saturation implies a
non-bipartition class; the $q = 4$ converse (every non-bipartition
class saturates) is measured, not proved.

*Engine.* The de Bruijn read chain (`number::de_bruijn`): $A$ forgets
the oldest digit per read, so $A^m f$ depends only on the last $N - m$
digits and $A^N f = (sum f) dot 1$ — the adjacency satisfies
$A^N = J$ and the window is gone in $N$ reads. The distinct-value count
$d_1$ measures the first lossy marginal of the mask (a $q^3$-bucket
digest with at most $q + 1$ values), and the tier census of Theorem I
is the bunched (row-word) reading of the same mask. The law ties the two:
on the quat rung the unsaturated profile classes are exactly tiers $2$
and $4$, with profiles $(4, 2, 2)$ on $c_2, c_7, c_16, c_18, c_22$,
$(3, 1, 1)$ on $c_5$, $(3, 3, 2)$ on $c_6, c_17, c_23, c_33$, and
$(2, 2, 2)$ on $c_15$.

*Receipt.* `maph-view/examples/marginal_profile.rs` (per-class profile,
tier cross-tab, bipartition census) and `marginal_ladder.rs` (the
balanced ladder $q = 2, 3, 4$ with the prediction check live). The
const claim runs at compile time; the harness calls every witness.

*Prediction (pre-registered).* For every balanced rung $(2, q, 2, q)$
with $q >= 4$ — next, $q = 5$ at $(2, 5, 2, 5)$, $625$ vertices —
$d_1 = q + 1$ if and only if the class's $b_0$-block patterns factor
through no bipartition of $bb(Z)\/q$; no bipartition class saturates.
$q = 3$ is the last rung where a bipartition can saturate.
`marginal_ladder.rs` is the falsifier.

A second pre-registration rides the same rung's masks. The row-vocabulary
tier set depends only on the smaller party's strategy count
$s = min(o_a^(s_a), o_b^(s_b))$: $s = 4 -> {2, 4}$ ($2$ levels),
$s = 9 -> {2, 4, 9}$ ($3$ levels), $s = 16 -> {2, 4, 9, 12, 16}$ ($5$
levels) — measured on every banked checkpoint (`tier_ladder.rs`). At the
quat rung every tier is a $2, 3$-smooth number — ${2, 4, 9, 12, 16} =
{2, 2^2, 3^2, 2^2 dot 3, 2^4}$ — supported on the prime factors of the
dimension $dim cal(L)(2, q, 2, q) = 4 q (q - 1) = 48 = 2^4 dot 3$, and
every tier divides $|G| = 2^15 dot 3^4$. Competing readings at $q = 5$:
the level count is $7$ (the next prime read as a storage operator) and
not $8$ (the Fibonacci sum); the storage primes are those of
$dim = 80 = 2^4 dot 5$ ($3$ drops out) against those of
$|G(2, 5, 2, 5)| = 2^15 dot 3^4 dot 5^4$ (${2, 3, 5}$ stay); the natural
new tier values are $20 = 4 dot 5$ and $25 = 5^2$. The $q = 5$ census
decides. The walk-free advance copy is the const claim
`TheTierHeightFollowsThePrimeOperators` (with `nth_prime`,
`balanced_dimension(q) = 4 q (q - 1)`, `balanced_group_order(q) = 8 (q!)^4`
and `tier_height_prediction(q) = nth_prime(q - 1)` in
`search/periodic.rs`): the compiler evaluates the height $2, 3, 5$ and the
$q = 5$ bet $7$ — and checks every quat tier divides $|G|$ — before any
$q = 5$ walk exists.

*Honest boundary.* The read chain and the $b_0$-block are defined in
the checkpoint's coordinate order: the de Bruijn time order is not
$G$-invariant, and the banked representative masks (whose emission
order the fresh walk can permute — the stale-checkpoint ledger item)
are the objects the witness reads. The $q = 2$ class labels are the
banked checkpoint's; the multiset of profiles is what the law uses.
