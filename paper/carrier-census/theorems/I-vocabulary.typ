#import "../lib.typ": *
// Theorem I — the vocabulary census. The masks are combinatorial
// objects: small row-vocabularies permuted by the digit symmetries,
// and the vocabulary takes exactly five values across the whole
// certified family.

== Theorem I (the five-tier row vocabulary)

*Statement.* Write each class's $256$-bit mask as the $16 times 16$
grid of vertices, $V = f_a dot 16 + f_b$, and read each row $f_a$ as a
$16$-bit word over the $f_b$ columns. Across all $34$ certified classes
of $(2,4,2,4)$, the number of *distinct* row-words takes exactly the
values ${2, 4, 9, 12, 16}$ — in the distribution $1 + 10 + 7 + 4 + 12 =
34$, and no class sits between the tiers.

*Form.* The tiers are the repetition arithmetic of the digit
decomposition: $16 - "vocabulary"$ is the total number of repeated
rows, and the repetitions the masks admit come only from the digit
symmetries (the $a_1$-pairs merged, the $a_0$-blocks identified). c15
carries vocabulary $2$ (`fff0` and `ffff` — the whole continent is two
row-words); c16 carries vocabulary $4$ (`1111`, `000f`, `fff0`, `eeee`
— its $46$ maximal runs are four row-words permuted, $P_2$ recurring
at rows 4, 8, 12); c0's rows 4--7 are literally its rows 8--11 (the
period-4 twin, vocabulary $12$); the vocabulary-$16$ classes have
every row distinct.

*Engine.* The census (`maph-view/examples/permutation_probe.rs`) off
the banked checkpoint — no re-walk. The lens: the color render's
reading (each run a hue; a row's hue sequence is its word; the
permutations are the vocabulary recurring), Patrick's observation
that made the census exist.

*Receipt.* $1 + 10 + 7 + 4 + 12 = 34$, every class accounted, zero
between-tier values. The reading: the masks are not arbitrary
$256$-bit sets — they are small vocabularies permuted by the digit
group, and the vocabulary is the *combinatorial entropy*.

*Honest boundary.* The vocabulary is a separate axis from the
boundary entropy (the maximal-run count): c16 is boundary-high (46
runs) but vocabulary-4; c27 is run-count-mid but vocabulary-16 (every
row its own — maximally aperiodic). The classes where the two
entropies disagree are the individually interesting ones. The open
face: why these five tiers — 2, 4, 16 look like the symmetry group's
orbit arithmetic, but 9 and 12 are unexplained by the group alone.
