# Music theory on the cyclotomic rung

**Twelve tones from `RootOfUnity<N, K>` and `Elem<Root<N>>`.**

This is a re-derivation, from the arithmetic maph already carries, of the part of
music theory that is exact: which intervals exist, how they add, which chords are
symmetric, what the circle of fifths closes to, and what the tuning compromises
are. The music is not ours and the cyclotomic arithmetic is not ours either; the
point is to put the two descriptions on the same objects and let the crate check
the joins.

The central identification is small:

```text
pitch classes of N-tone equal temperament  ≅  μ_N  ⊂  Z[ζ_N]
```

with `RootOfUnity<N, K>` naming the interval K/N of a turn and `Elem<Root<N>>`
carrying its value. For N = 12 this is also the field `Q(ζ₁₂)` that the quat
carrier court of the Bell-polytope research names ([`bell-polytope.md`](bell-polytope.md),
explicitly "the court, not yet a landed law"), which is why the same arithmetic
keeps showing up in two unrelated corners of the repository.

**Honest boundary, stated first.** The root of unity is the *phase* of an
interval, not its *size*. Under N-tone equal temperament the interval K steps
wide has frequency ratio `2^(K/N)`, a positive real number; for N = 12 and
`0 < K < 12` it is not in `Q(ζ₁₂)`. (At other N it can land in the field: at
N = 8 the four-step interval is `√2`, and `Q(ζ₈) = Q(i, √2)`.) The cyclotomic
ring knows the group law of intervals (mod the octave) and their symmetries; the
exact comma identities live in the rational arithmetic of §5, not in `Z[ζ₁₂]`. It
does not know that a fifth is larger than a third, or
that one interval is more consonant than another. Those are questions about real
numbers and ears; this note keeps to the arithmetic and says so where the two
meet.

---

## 1. Two layers, one object

The crate already states the split in [`rungs.rs`](../crates/maph/src/rungs.rs):
`RootOfUnity` is a **marker** — an angle in type parameters and no payload —
while `gauss::Elem` is the same object as a value, and the `Ring` trait is what
can add it.

| layer | type | what it is | what it can do |
|---|---|---|---|
| the point on the circle | `RootOfUnity<N, K>` (in [`symbol.rs`](../crates/maph/src/number/circle/symbol.rs)) | K/N of a turn, K-th N-th root | `same_as`, `conjugate`, `order`, `index`, `multiply`, `power`, `is_real` |
| the algebraic value | `Elem<Root<N>>` (in [`gauss.rs`](../crates/maph/src/structure/gauss.rs)) | an element of `Z[ζ_N]`; `root(K)` is ζ_N^K | add, multiply, `power`, `galois`, `conjugate`, `coefficient`, `as_rational`, `squared_modulus`, `norm`, `inverse` |
| the vanishing law | `RootsSumToZero<N>` (in [`roots.rs`](../crates/maph/src/structure/roots.rs)) | 1 + ζ + ... + ζ^(N−1) = 0 | a claim, checked in `Elem<Root<N>>` |
| the rational field | `Cyclo<N>` (in [`search/cyclo.rs`](../crates/maph/src/search/cyclo.rs)) | `Q(ζ_N)` over exact `Frac` | `root`, `conj`, `transform4d`, `exact_energy` |

`RootOfUnity` is deliberately a marker: `RootOfUnity::<12, 7>::new()` has no
value inside it, and its arithmetic returns reduced fraction pairs like `(0, 1)`
for a whole turn. The marker is what makes an interval a *type*; the value is
what lets a claim fail.

The roots-of-unity family `μ_N` is exactly the set of `RootOfUnity<N, K>`
markers for `K = 0, ..., N−1`; `RootsSumToZero<N>` is the one family-wide
vanishing claim about them.

Two examples of the split, both at N = 12:

- the fifth is `RootOfUnity::<12, 7>`; adding a fourth,
  `RootOfUnity::<12, 7>::new().multiply::<12, 5>()`, gives `(1, 1)` — a whole
  turn, the same point as `(0, 1)`. (The result is a reduced fraction pair, and
  `1/1` is reduced; `RootOfUnity::<1, 1>::new().same_as::<1, 0>()` compares the
  two spellings true.) In the value layer, `ζ^7 · ζ^5 = ζ^12 = 1`.
- the minor third is `RootOfUnity::<12, 3>`; squared it is `(1, 2)`, the half
  turn, and `ζ^3 = i`. The major third is `RootOfUnity::<12, 4>`; cubed it is
  `(0, 1)`, and `ζ^4 = ω` is a primitive cube root.

The rest of the note uses the value layer for algebra and the marker layer for
the interval bookkeeping, and does not confuse the two.

---

## 2. The field of twelve tones

At N = 12 the defining polynomial is

```text
Φ₁₂(x) = x⁴ − x² + 1
```

(`cyclotomic_poly(12) = [1, 0, −1, 0, 1]` in [`cyclo.rs`](../crates/maph/src/search/cyclo.rs),
and [`tests/cyclo.rs`](../crates/maph/tests/cyclo.rs) checks it). So every element
of `Q(ζ₁₂)` is a vector of four rationals in the basis `1, ζ, ζ², ζ³`, with
`ζ⁴ = ζ² − 1`; `Elem<Root<12>>` restricts the coordinates to integers, which is
all the pitch-class sums need.

The same field is the biquadratic field

```text
Q(ζ₁₂) = Q(i, √3)       ζ = (√3 + i)/2,   i = ζ³ = ζ₄,   √3 = ζ + ζ⁻¹ = ζ + ζ¹¹
```

so `Q(ζ₁₂) = Q(ζ₄, ζ₃) = Q(i, ω)`: it is the smallest cyclotomic field containing
both a fourth root and a cube root of unity. Its degree is 4, and its Galois group
is the Klein four-group

```text
Gal(Q(ζ₁₂)/Q) = (Z/12Z)× = {1, 5, 7, 11} ≅ V₄,   σ_a(ζ) = ζ^a.
```

All three nonidentity automorphisms are involutions: 5² ≡ 7² ≡ 11² ≡ 1 mod 12.
That is why the group is V₄ rather than cyclic; there is no element of order 4
among the units of 12.

The powers of ζ, as [`cyclotomic_probe.rs`](../crates/maph/examples/cyclotomic_probe.rs)
prints them, are:

| k | ζ^k in `(1, ζ, ζ², ζ³)` | closed form |
|---|---|---|
| 0 | (1, 0, 0, 0) | 1 |
| 1 | (0, 1, 0, 0) | (√3 + i)/2 |
| 2 | (0, 0, 1, 0) | (1 + i√3)/2 |
| 3 | (0, 0, 0, 1) | i |
| 4 | (−1, 0, 1, 0) | (−1 + i√3)/2 = ω |
| 5 | (0, −1, 0, 1) | (−√3 + i)/2 |
| 6 | (−1, 0, 0, 0) | −1 |
| 7 | (0, −1, 0, 0) | (−√3 − i)/2 = −ζ |
| 8 | (0, 0, −1, 0) | (−1 − i√3)/2 = ω² |
| 9 | (0, 0, 0, −1) | −i |
| 10 | (1, 0, −1, 0) | (1 − i√3)/2 |
| 11 | (0, 1, 0, −1) | (√3 − i)/2 = ζ⁻¹ |
| 12 | (1, 0, 0, 0) | 1 |

Three entries carry the music:

```text
ζ³ = i    (order 4)     minor third / major sixth
ζ⁴ = ω    (order 3)     major third / minor sixth
ζ⁶ = −1   (order 2)     tritone
```

### Why 12

The major third is 4 semitones = 1/3 of an octave; its phase `ζ^4` has order 3.
The minor third is 3 semitones = 1/4 of an octave; its phase `ζ^3` has order 4.
For an N-tone octave to contain both phases, N must be divisible by 3 and by 4;
the least such N is `lcm(3, 4) = 12`. At N = 12 the fifth is 7 steps, and
`gcd(7, 12) = 1`, so it generates all twelve pitch classes; that is the circle of
fifths of §4. This is the arithmetic content of "why twelve": 12 is the least
common multiple of the two third orders, with a generator for the fifth sitting
on top. The acoustic favouring of the 5-limit ratios is a separate, real-world
input; §5 measures what 12 costs against it.

### The quat carrier court shares the rung

The carrier mechanism in [`bell-polytope.md`](bell-polytope.md) is
marked "the court, not yet a landed law": it proposes the carrier
`Q(ζ_{x(x−1)})` for outcome width x — binary's `Q`, trit's Eisenstein `Z[ω]`,
and the quat's `Q(ζ₁₂)`; the outline in
[`paper/PAPER-campaign.md`](../paper/PAPER-campaign.md) repeats the bullet. No
code theorem here asserts that the Bell carrier is `Q(ζ₁₂)`; that is a conjecture
of that lane. What is landed is the arithmetic at N = 12:
[`search/cyclo.rs`](../crates/maph/src/search/cyclo.rs) supports `Cyclo<12>`,
and [`tests/cyclo.rs`](../crates/maph/tests/cyclo.rs) exercises
`check_root(12, Cyclo::<12>::root())`. (The same test file also gives ζ₈ the label
"the quat ring", so read the N, not the phrase.) The shared object is then the
arithmetic of ζ₁₂, not an identification of Bell nonlocality with music; both
lanes stand on the same rung.

---

## 3. Intervals are Galois orbits

The Galois group `(Z/12Z)× = {1, 5, 7, 11}` acts on the roots by
`σ_a(ζ^k) = ζ^(ak)`. On the twelve intervals its orbits are the following six
species:

| orbit of k | interval names (K semitones; inverse is 12−K) | order of ζ^k | orbit size = φ(order) | field generated | trace `Σ_a ζ^(ak)` |
|---|---|---|---|---|---|
| {0} | unison / octave | 1 | 1 | Q | 4 |
| {6} | tritone | 2 | 1 | Q | −4 |
| {3, 9} | minor third / major sixth | 4 | 2 | Q(i) | 0 |
| {2, 10} | major second / minor seventh | 6 | 2 | Q(ω) | 2 |
| {4, 8} | major third / minor sixth | 3 | 2 | Q(ω) | −2 |
| {1, 5, 7, 11} | semitone/M7 {1,11}, fourth/fifth {5,7} | 12 | 4 | Q(ζ₁₂) | 0 |

Read the table in two directions.

**The orbit is the arithmetic species.** The orbit size is `φ(order)`; intervals
of the same order are Galois-conjugate, and they generate the same subfield. The
six orbits are in bijection with the six divisors of 12 (the six possible orders
1, 2, 3, 4, 6, 12). Four fields occur: Q (unison/octave and tritone), Q(i), Q(ω), and
the full field. The field `Q(√3)` is conspicuously absent: it is the real
subfield, it contains no roots of unity above ±1, and it will appear as the home
of chord *energies*, not of intervals.

**The trace is an arithmetic fingerprint, not a consonance score.** The trace of
`ζ^k` from `Q(ζ₁₂)` to Q is the sum over its four Galois images, with multiplicity
(when ζ^k lies in a proper subfield the images repeat). It is the Ramanujan sum
`c₁₂(k) = Σ_{a ∈ (Z/12)×} ζ^(ak)`, an integer, and by the standard formula
`c_n(k) = μ(n/d)·φ(n)/φ(n/d)` with `d = gcd(n, k)` it takes the values

```text
k:      0   1   2   3   4   5   6   7   8   9  10  11
c₁₂(k): 4   0   2   0  −2   0  −4   0  −2   0   2   0
```

which the receipt checks by adding the four `Elem` values directly. It does not
separate the fourth-roots species from the primitive twelfth roots (both have
trace 0), so it does not separate all six species, and it is not a measure of how
an interval sounds. Its use is structural: it is the coefficient-level shadow of
the orbit. For a non-primitive `ζ^k` this full-field trace is
`[Q(ζ₁₂):Q(ζ^k)]` times the trace in the subfield `Q(ζ^k)`, not the subfield
trace itself.

### The three involutions and their fixed sets

Each nonidentity `σ_a` fixes a set of pitch classes:

| automorphism | fixed pitch classes | field generated by the fixed roots | fixed field |
|---|---|---|---|
| σ₅ | {0, 3, 6, 9} = μ₄ | Q(i); i = ζ³ (minor third) is fixed | Q(i) |
| σ₇ | {0, 2, 4, 6, 8, 10} = μ₆ | Q(ω); μ₆ is generated by ζ² = −ω² | Q(ω) = Q(√−3) |
| σ₁₁ | {0, 6} = μ₂ | Q; the fixed roots are only ±1 | Q(√3) |

The three sets are the diminished-seventh collection, the whole-tone scale, and
the tritone. The first two generate their fixed fields; the third does not —
the fixed field of inversion is `Q(√3)`, but the only fixed roots of unity are
±1, which generate Q. The real subfield is not generated by an interval; it is
generated by `√3 = ζ + ζ⁻¹`, a sum of two conjugate intervals. This is the same
"no roots above ±1" fact seen in the trace table, and it is why the real subfield
shows up in §6 and not in the interval list.

The table is pointwise: each quadratic subfield is fixed pointwise by its own
order-2 subgroup and is moved by the other two involutions. For example
`σ₅(√3) = −√3` and `σ₇(i) = −i`: Q(√3) is moved by both σ₅ and σ₇, while Q(i) is
moved by σ₇ and σ₁₁. σ₅ fixes Q(i) pointwise, σ₇ fixes Q(ω) pointwise, and σ₁₁
fixes Q(√3) pointwise.

A warning about reading the Galois action musically: only `σ₁₁` is inversion in
the semitone sense (`k ↦ −k`). `σ₅` sends the semitone (1) to the fourth (5), the
major third (4) to the minor sixth (8), and the fifth (7) to the major seventh
(11); it does not preserve interval size. `σ₇` sends the semitone to the fifth and
fixes the major third; it is not a transposition either. These are symmetries of
the arithmetic, not isometries of the circle of semitones.

---

## 4. The fifth, the circle, and the tempered closure

The perfect fifth is 7 semitones = 7/12 of a turn. Its value is `ζ^7`; since
`gcd(7, 12) = 1`, 7 is a unit mod 12 and `ζ^7` is a primitive 12th root. Its
powers therefore enumerate all of `μ₁₂`:

```text
k:       0   1   2   3   4   5   6   7   8   9  10  11
7k mod 12: 0   7   2   9   4  11   6   1   8   3  10   5
```

That sequence is the circle of fifths: C, G, D, A, E, B, F♯, C♯, G♯, D♯, A♯, F
(up to the choice of starting pitch). In the marker layer,
`RootOfUnity::<12, 7>::new().power(j)` visits all twelve residues and
`power(12) = (0, 1)`; in the value layer, `(ζ^7)^12 = 1`.

### Two different sevens

There are two operations on the pitch-class group, and both look like "seven":

- **T₇**, translation `k ↦ k + 7`: stepping up a fifth. It has order 12, and its
  orbit is the circle of fifths above.
- **σ₇**, multiplication `k ↦ 7k`: the field automorphism `ζ ↦ ζ^7`. It has
  order 2 (`7² ≡ 1 mod 12`), fixes the even pitch classes (the whole-tone scale),
  and is not a musical transposition.

`T₇` is the interval; `σ₇` is an automorphism of the field. The cyclic group of
pitch classes is generated by the translation `T₇` because 7 is a unit mod 12,
not because `σ₇` has anything to do with fifths. Keeping the two sevens apart
avoids the common mistake of treating the circle of fifths as a Galois orbit: it
is the orbit of 0 under translations, not under units.

The fourth is 5 semitones. It is both the additive inverse of the fifth
(`7 + 5 ≡ 0 mod 12`) and the conjugate interval (`ζ^5 = ζ^(−7) = conj(ζ^7)`).
The fifth and fourth are a conjugate pair in `Q(ζ₁₂)`.

### Closure is tempered; the defect is a comma

In 12-tone equal temperament, going up twelve fifths is exactly seven octaves:
`12 · 7 = 84 = 7 · 12` semitones. In the group, `(ζ^7)^12 = 1`; in frequencies,
`(2^(7/12))^12 = 2^7`. The closure is exact root-of-unity arithmetic.

The just fifth is `3/2`, not `2^(7/12)`. Going up twelve just fifths gives
`(3/2)^12 = 3^12 / 2^12`, which is **not** `2^7`: the ratio is

```text
(3/2)^12 / 2^7 = 3^12 / 2^19 = 531441 / 524288 = 1.013643... = the Pythagorean comma.
```

The tempered circle closes because it has identified the fifth with `ζ^7`; the
just circle does not close, and its failure is a rational number. The next
section makes the whole family of such failures exact.

---

## 5. Just intonation and the comma lattice

The 5-limit just-intonation lattice is the multiplicative group generated by the
primes 2, 3, 5: each ratio is `2^a 3^b 5^c`, exact in `Frac`. 12-tone equal
temperament assigns the generators whole numbers of semitones by rounding
`12 log₂ p` to the nearest integer:

```text
2 ↦ 0 (mod 12)        (the octave; 12 semitones ≡ 0)
3 ↦ 7                 (12 log₂ 3 ≈ 19.02 → 19 ≡ 7)
5 ↦ 4                 (12 log₂ 5 ≈ 27.86 → 28 ≡ 4)
```

so the pitch-class map is the homomorphism

```text
E: Z³ → Z/12Z,   E(a, b, c) = 7b + 4c  (mod 12).
```

It is surjective (7 and 4 generate mod 12), so its kernel has rank 3 and index
12. A basis is

| generator | prime vector (2, 3, 5) | ratio | 12-TET exponent | size (cents) |
|---|---|---|---|---|
| octave | (1, 0, 0) | 2 | 0 | 1200 |
| Pythagorean comma PC | (−19, 12, 0) | 3^12 / 2^19 = 531441 / 524288 | 0 | 23.460 |
| schisma Sch | (−15, 8, 1) | 3^8 · 5 / 2^15 = 32805 / 32768 | 0 | 1.954 |

The determinant of these three vectors is 12, which is the index. Every ratio
that 12-TET treats as a unison is `2^a · PC^b · Sch^c` for integers a, b, c.

The classical commas are monomials in these:

| comma | ratio | vector in (2, 3, 5) | in the basis (2, PC, Sch) | cents |
|---|---|---|---|---|
| syntonic comma S | 81/80 = 3^4 / (5 · 2^4) | (−4, 4, −1) | PC · Sch⁻¹ | 21.506 |
| diesis D | 128/125 = 2^7 / 5^3 | (7, 0, −3) | PC² · Sch⁻³ | 41.059 |

with the exact identities

```text
PC = S · Sch,      S = PC / Sch,      D = S² / Sch = PC² / Sch³.
```

The receipt checks these by integer cross-multiplication (or `Frac` equality);
no decimal is involved, and the cent values are only the gloss. The same table
shows what 12-TET does to the basic intervals:

| just ratio | name | E (semitones) |
|---|---|---|
| 3/2 | perfect fifth | 7 |
| 4/3 | perfect fourth | 5 |
| 5/4 | major third | 4 |
| 6/5 | minor third | 3 |
| 5/3 | major sixth | 9 |
| 8/5 | minor sixth | 8 |
| 9/8, 10/9 | the two whole tones | 2 (both) |
| 16/15, 25/24 | the two semitones | 1 (both) |
| 15/8 | major seventh | 11 |

The two whole tones differ by `81/80`; the two semitones differ by `128/125`;
both pairs collapse to one pitch class in 12-TET. Those collapses are the comma
kernel, not an error of the arithmetic.

The size of the compromise: the tempered fifth `2^(7/12)` is flat of `3/2` by
`PC^(1/12)`, about 1.955 cents; the tempered major third `2^(1/3)` is sharp of
`5/4` by `D^(1/3)`, about 13.686 cents. Those roots are real algebraic numbers
outside `Q(ζ₁₂)`; their twelfth and third powers are the rational commas above.
This is the precise place where "cyclotomic" stops being the whole story: the
group law is in `Z[ζ₁₂]`, the size comparison is in the real comma lattice.

### The Tonnetz quotient

The Tonnetz lattice has coordinates `(a, b)` = fifths and major thirds, mapping to
pitch class `7a + 4b mod 12`. Its kernel is generated by

```text
(12, 0):  12 fifths       = 7 octaves + PC        (the Pythagorean comma direction)
(8, 1):   8 fifths + M3   = 5 octaves + Sch       (the schisma direction)
```

with determinant `12 · 1 − 0 · 8 = 12`. So the quotient of the Tonnetz lattice by
its comma kernel is cyclic of order 12 — the same `μ₁₂` as the pitch classes. The
syntonic comma is the difference `(12, 0) − (8, 1) = (4, −1)`: four fifths up and
a major third down is `(3/2)^4 / (5/4) = 81/20`; two octaves down gives `81/80`.

---

## 6. Chords and their spectra

A chord or scale is a subset `S ⊆ Z/12`; write `1_S` for its indicator. Its
discrete Fourier transform is

```text
X(k) = Σ_{j ∈ S} ζ^(jk)  ∈ Z[ζ₁₂],       k = 0, 1, ..., 11.
```

This is the DFT of the indicator over the cyclic group of pitch classes, not an
acoustic spectrum over time. `k` counts cycles per octave in the pitch-class
domain. `X(0) = |S|` counts the notes; `X(1) = Σ_{j∈S} ζ^j` is the sum of the
chord's roots, which vanishes for the symmetric chords of §7 and for the other
vanishing subsets counted there.

Maph already has the transform: [`unitary.rs`](../crates/maph/src/structure/unitary.rs)
has `dft::<Root<12>, 12>([i64; 12])` and `inverse_dft_scaled`, and
`orthogonality::<Root<12>>(m)` is the `Σ_k ζ^(km)` sum that makes it invertible.
The same file's `TheTraceOfTheDFTIsAGaussSum` sweeps orders three through
sixteen, `Root<12>` included, and at N = 12 checks the quadratic Gauss-sum
squared modulus `|Σ_j ζ^(j²)|² = 2N = 24`.
[`spectrum.rs`](../crates/maph/src/analysis/spectrum.rs) is the bit-sequence
version for sizes at most 8; for N = 12 the ring-generic core in
[`fourier_ring.rs`](../crates/maph/src/search/fourier_ring.rs) or `unitary::dft`
is the right tool. The DFT is invertible because the roots sum to zero
(`RootsSumToZero<12>`): `F F* = 12 I`, and `1/12` is the diagonal divided back
out. Parseval follows:

```text
Σ_{k=0}^{11} |X(k)|² = 12 · |S|.
```

### Energies live in the real subfield

`|X(k)|² = X(k)·conj(X(k))` is fixed by conjugation, hence lies in the real
subfield `Q(ζ₁₂)^+ = Q(√3)`. For chord indicators it is in fact in `Z[√3]`:
every energy is `a + b√3` with integers a, b. The major triad's spectrum, for
example, contains `2 − √3` and `2 + √3`. The receipt extracts `(a, b)` from the
coordinates of `X(k)·conj(X(k))` by checking `c₂ = 0`, `c₁ = −2c₃`, and reading
`a = c₀`, `b = c₁/2`. (The harness's `search::cyclo::exact_energy` has a branch
for Q = 8 returning `a + b√2` and treats every other Q as rational; at Q = 12
the real subfield is `Q(√3)`, so an energy such as `2 + √3` would trip its
assertion. The music receipt does the extraction itself; it is a small gap, not
a gap in the mathematics.)

The interval vector is the autocorrelation: `A(d) = |S ∩ (S − d)|` counts ordered
pairs at distance d; for interval classes 1..5, `N_d = A(d)`, and `N_6 = A(6)/2`.
Its Fourier transform is exactly the energy spectrum:

```text
A(d) = (1/12) Σ_{k=0}^{11} |X(k)|² ζ^(−kd).
```

So the DFT's squared magnitudes and the interval vector carry the same
information. What the DFT adds is the *phase*: two chords with the same interval
vector can have different `X(k)`, and the phase is what separates them.
For a 0/1 chord, `X(12 − k) = conj(X(k))`; the energies are therefore symmetric,
and the energies of the major triad, minor triad and major scale are rational at
`k ∈ {0, 2, 3, 4, 6, 8, 9, 10}` and genuinely in `Q(√3) \ Q` only at the
primitive twelfth-root frequencies `{1, 5, 7, 11}`. The symmetric chords of §7
have rational energies at every frequency.

### The major triad

`S = {0, 4, 7}` (C, E, G). Its DFT values and energies are:

| k | X(k) = Σ_{j∈S} ζ^(jk) (coords in 1, ζ, ζ², ζ³) | X(k) in closed form | E(k) = X(k)·conj(X(k)) |
|---|---|---|---|
| 0 | (3, 0, 0, 0) | 3 | 9 |
| 1 | (0, −1, 1, 0) | ζ² − ζ | 2 − √3 |
| 2 | (1, 0, 0, 0) | 1 | 1 |
| 3 | (2, 0, 0, −1) | 2 − i | 5 |
| 4 | (−1, 0, 2, 0) | −1 + 2ζ² | 3 |
| 5 | (1, 1, −1, −1) | 1 + ζ − ζ² − ζ³ | 2 + √3 |
| 6 | (1, 0, 0, 0) | 1 | 1 |
| 7 | (0, 1, 1, 0) | ζ + ζ² | 2 + √3 |
| 8 | (1, 0, −2, 0) | 1 − 2ζ² | 3 |
| 9 | (2, 0, 0, 1) | 2 + i | 5 |
| 10 | (1, 0, 0, 0) | 1 | 1 |
| 11 | (1, −1, −1, 1) | 1 − ζ − ζ² + ζ³ | 2 − √3 |

The interval vector is `[0, 0, 1, 1, 1, 0]` (one minor third, one major third,
one perfect fourth/fifth; three pairs in all). The energies sum to
`9 + (2−√3) + 1 + 5 + 3 + (2+√3) + 1 + (2+√3) + 3 + 5 + 1 + (2−√3) = 36 = 12·3`.

The **minor triad** `{0, 3, 7}` has the same interval vector and the same energy
spectrum (it is the inversion/transposition mirror of the major triad); its
`X(k)` differ in phase. The energy spectrum is invariant under translation
(`S → S + t` multiplies `X(k)` by `ζ^(kt)`) and under inversion (`S → −S`
conjugates `X(k)`), so it is an invariant of the T/I orbit, not of the chord's
position.

The six frequency species reappear in the energy spectrum: the primitive twelfth
roots `k ∈ {1, 5, 7, 11}` carry `2 ± √3`, the major-second frequencies `{2, 10}`
carry 1, the fourth-root frequencies `{3, 9}` carry 5, the third-root frequencies
`{4, 8}` carry 3, the tritone frequency 6 carries 1, and frequency 0 carries 9.
That is not a coincidence: `X(ak) = σ_a(X(k))` because the chord indicator is
rational, so `E(ak) = σ_a(E(k))`. The Galois action permutes the frequencies by
multiplying by units, and on the real energies it acts as `√3 ↦ −√3` (for σ₅ and
σ₇; σ₁₁ is complex conjugation, which fixes real energies).

### The full table

Energies are listed as `k = 0, 1, ..., 11`; `S` is the chord; IV is the interval
vector `(ic1, ..., ic6)`; `X(1)` is the root sum.

| chord / scale | S | IV | energies E(k), k = 0..11 | X(1) |
|---|---|---|---|---|
| major triad | {0,4,7} | [0,0,1,1,1,0] | 9, 2−√3, 1, 5, 3, 2+√3, 1, 2+√3, 3, 5, 1, 2−√3 | ≠ 0 |
| minor triad | {0,3,7} | [0,0,1,1,1,0] | 9, 2−√3, 1, 5, 3, 2+√3, 1, 2+√3, 3, 5, 1, 2−√3 | ≠ 0 |
| augmented triad | {0,4,8} | [0,0,0,3,0,0] | 9, 0, 0, 9, 0, 0, 9, 0, 0, 9, 0, 0 | 0 |
| diminished seventh | {0,3,6,9} | [0,0,4,0,0,2] | 16, 0, 0, 0, 16, 0, 0, 0, 16, 0, 0, 0 | 0 |
| whole-tone | {0,2,4,6,8,10} | [0,6,0,6,0,3] | 36, 0, 0, 0, 0, 0, 36, 0, 0, 0, 0, 0 | 0 |
| tritone | {0,6} | [0,0,0,0,0,1] | 4, 0, 4, 0, 4, 0, 4, 0, 4, 0, 4, 0 | 0 |
| major scale | {0,2,4,5,7,9,11} | [2,5,4,3,6,1] | 49, 7−4√3, 1, 1, 1, 7+4√3, 1, 7+4√3, 1, 1, 1, 7−4√3 | ≠ 0 |
| chromatic | all twelve | [12,12,12,12,12,6] | 144, 0, ..., 0 | 0 |

The Parseval sums, all verified in the receipt: 36, 36, 36, 48, 72, 24, 84, 144
= `12 |S|`.

Two census facts from the same exact arithmetic (all 4096 subsets): 200 distinct
energy spectra among the nonempty subsets (201 including the empty chord), and
99 nonempty subsets have vanishing root sum. The vanishing subsets are counted in
§7.

### Symmetric chords are cosets, and their spectra are flat

The zero rows in the table are not accidents. Let `H ≤ Z/12` be a subgroup of
order h, and let `S = a + H` be a coset of h pitch classes spaced `12/h`
semitones apart. Then

```text
X(k) = ζ^(ak) Σ_{h' ∈ H} ζ^(h'k) = |H| · ζ^(ak)  if k ∈ H^⊥,  else 0,
```

where `H^⊥ = {k : ζ^(h'k) = 1 for every h' ∈ H}` is the annihilator subgroup, of
order 12/h. So the spectrum is flat — constant energy `|H|²` — on the dual
subgroup, and zero elsewhere. Concretely:

| chord | H | size h | support of X(k) | energy on support |
|---|---|---|---|---|
| tritone | {0,6} = μ₂ | 2 | even k = {0,2,4,6,8,10} | 4 |
| augmented triad | {0,4,8} = μ₃ | 3 | k ≡ 0 mod 3 = {0,3,6,9} | 9 |
| diminished seventh | {0,3,6,9} = μ₄ | 4 | k ≡ 0 mod 4 = {0,4,8} | 16 |
| whole-tone | {0,2,4,6,8,10} = μ₆ | 6 | {0,6} | 36 |
| chromatic | all of Z/12 | 12 | {0} | 144 |

The root sum `X(1)` is zero whenever `1 ∉ H^⊥`, i.e. whenever H is nontrivial. So
all of these symmetric chords vanish as sums of roots of unity, while the major
and minor triads do not. Notice the direction of the duality: a larger symmetric
chord has a smaller spectral support. This is the exact finite-group form of the
uncertainty principle for the cyclic group of order 12.

---

## 7. Symmetry, vanishing sums, and the limits of the analogy

[`roots.rs`](../crates/maph/src/structure/roots.rs) proves the basic vanishing:
`RootsSumToZero<N>` is the claim that `1 + ζ + ... + ζ^(N−1) = 0` in
`Elem<Root<N>>`, by the geometric series, with a control that one root short does
not vanish. At N = 12 it is the full chromatic scale's root sum.

For N = 12 the minimal nonempty vanishing subsets (no proper nonempty subset
vanishes) are exactly:

- the 6 tritones `{j, j+6}` (2-cycles), and
- the 4 augmented triads `{j, j+4, j+8}` (3-cycles).

Ten minimal sets in all. Lam–Leung's theorem says every vanishing sum of N-th
roots of unity has length in the semigroup generated by the primes dividing N;
here `12 = 2² · 3`, so the semigroup is

```text
⟨2, 3⟩ = {2, 3, 4, 5, 6, ...}   (every integer at least 2),
```

which permits every length from 2 to 12 as a multiset length, but does not make
every subset of those lengths vanish. With distinct roots here, no 11-element
subset can vanish at all: its complement is one root, so the sum would be minus
that root. The 99 subsets have sizes 2 through 10 and 12, never 11. The classical
lane — Conway–Jones, Lam–Leung, Krausz–Parry — is
the subject of [`vanishing.rs`](../crates/maph/src/structure/vanishing.rs); its
verified minimal blocks are stated at q = 8, and q = 12 is the template law's
first new-rung exam. The direct subset checks used here are `Elem<Root<12>>` sums
in the receipt, not a claim that the q = 12 classification is finished in the
crate.

The 99 nonempty vanishing subsets are all the subsets whose root sum is zero;
they include the ten minimal ones and many of their unions. The count is a
census, and the receipt asserts it directly.

**The limit of the identification.** Vanishing is symmetry, not consonance. The
tritone has a vanishing root sum and is conventionally treated as the most
dissonant interval; the perfect fifth is not a vanishing chord. The augmented
triad and diminished seventh are highly symmetric and are not the most consonant
chords. What the cyclotomic
model explains is why the symmetric sets are the ones that vanish and why their
spectra are sparse; it does not rank sonorities. That ranking involves beating,
roughness, cultural expectation and voice leading, and no arithmetic of roots of
unity alone will produce it.

---

## 8. Groups that act: T/I, PLR, AGL, and the 48 row forms

The pitch-class group has several symmetry groups around it. They have similar
orders, and none of them is the Galois group itself: Gal(Q(ζ₁₂)/Q) = (Z/12)× ≅ V₄
has order 4 and sits inside AGL(1, Z/12) as the maps x ↦ ax; T/I contains only
σ₁₁ of it. The receipt checks the orders and the involution counts (23 vs 27
separates AGL from the row forms); the finer intersection, join and
triad-preservation checks below are direct permutation arithmetic.

### T/I

Transposition `T_t: x ↦ x + t` and inversion `I: x ↦ −x` generate the 24 maps
`x ↦ ±x + t`. As a group this is dihedral of order 24 (the symmetry group of a
12-gon; often written D₁₂). Its element orders: one identity, 13 involutions,
two elements of order 3, two of order 4, two of order 6, four of order 12. It
contains the inversion σ₁₁ = I of the Galois group, and the translations are
the T_t.

### PLR

On the 24 major and minor triads (root `r ∈ Z/12`, quality M/m), the
neo-Riemannian moves are

```text
P: M(r) ↔ m(r)             (parallel)
L: M(r) ↔ m(r+4)           (leading-tone exchange)
R: M(r) ↔ m(r+9)           (relative)
```

(the inverse formulas on minor triads are `L: m(r) ↦ M(r−4)`, `R: m(r) ↦ M(r+3)`).
All three are involutions. The products have orders `|PL| = 3`, `|PR| = 4`,
`|LR| = 12`, and `PLR` has order 2. `L` and `R` already generate a transitive group on the
24 triads: `L∘R` shifts the root of a major triad by +5 semitones, which has
order 12; the group has order 24 and is dihedral; `P` is a word in `L` and `R`
(for example `P = R L R L R L R`). So `⟨P, L, R⟩` is the dihedral group of order
24, with 13 involutions — abstractly the same group as T/I, but acting on
triads, not on pitch classes. `P, L, R` are not field automorphisms, nor even
pointwise maps of pitch classes (they move a whole triad), and the similarity of
orders is not an identification.

T/I also permutes the 24 triads (transposition transposes them; inversion sends
major to minor), so both groups sit inside the symmetric group on the same 24
objects. As permutation groups they are distinct: their intersection is
`{1, T₆}` with `T₆ = (LR)⁶`, and the join they generate has order 288.

### AGL(1, Z/12)

The affine maps `x ↦ ax + b` with `a ∈ (Z/12Z)× = {1, 5, 7, 11}` and
`b ∈ Z/12` form a group of order `12 · 4 = 48`. It is the group generated by the
translations and the three Galois automorphisms σ₅, σ₇, σ₁₁; T/I is the subgroup
with `a ∈ {1, 11} = {±1}`. Unlike T/I, the extra elements do not preserve
interval size: σ₅ sends the semitone to the fourth. Only the 24 maps with
`a = ±1` preserve the 24 major/minor triads; `a = 5` or `7` sends `{0, 4, 7}` out
of the triad set. AGL(1, Z/12) is the symmetry
group of the *arithmetic* of pitch classes, not of the semitone metric. Its
element orders: one identity, 23 involutions, two of order 3, eight of order 4,
ten of order 6, four of order 12.

### The 48 row forms

The 48 row operations are generated by transposition `T_t` (12), pitch inversion
`I`, retrograde `R` (time reversal), and `RI` — 48 distinct forms on a row with no
symmetry. (On the chromatic row only 24 distinct forms appear, since `RI = T₁`
there.) The four operations `P`, `I`, `R`, `RI` themselves form a Klein four-group
(here `P` is "prime", the identity form, not the parallel move of PLR); the
transpositions supply the normal C₁₂ factor, with I acting by inversion
(`I T I = T⁻¹`). As transformations they are

```text
{(s, t, o) : s ∈ {1, 11}, t ∈ Z/12, o ∈ {1, −1}},   |·| = 2 · 12 · 2 = 48,
```

with `x ↦ sx + t` on pitch and time orientation `o`. The group is
`(Z/12 ⋊ {±1}) × C₂`, i.e. the dihedral group of order 24 times a commuting
`C₂` for time reversal. It has 27 involutions.

### Same order, different groups

AGL(1, Z/12) and the row-form group both have order 48, and the number of row
forms equals the number of affine maps. But the groups are not isomorphic:
AGL(1, Z/12) has 23 involutions and the row-form group has 27. The order is the
same because `12 · 4 = 2 · 12 · 2`; the structures differ because in AGL the
extra unit `5` (or `7`) acts on the translations nontrivially, while retrograde
commutes with everything on pitch. Counting the involutions is the cheap check
that keeps the coincidence from becoming a false identification. T/I and PLR
have the same order *and* the same element-order profile, and are isomorphic as
abstract groups — but they act on different objects (pitch classes vs. triads),
so the isomorphism is not a musical equivalence either.

---

## 9. What this explains, and what it does not

**Explained, exactly, by the cyclotomic rung:**

- the group law of pitch classes and intervals: `Z/12 ≅ μ₁₂`, with transposition
  as multiplication by roots of unity and interval addition as multiplication in
  `Q(ζ₁₂)`;
- the role of 12 = lcm(3, 4): the field contains both a cube root (major third)
  and a fourth root (minor third), and the fifth's phase is a primitive 12th
  root; `Q(ζ₁₂) = Q(i, √3)` with Galois group V₄;
- the interval species as six Galois orbits, with orders 1, 2, 3, 4, 6, 12, and
  the fixed sets of σ₅, σ₇, σ₁₁ (diminished seventh, whole-tone, tritone);
- the circle of fifths as the translation orbit of 7, and the tempered closure
  `(ζ^7)^12 = 1`; the just closure defect is the Pythagorean comma;
- the exact comma lattice of 5-limit just intonation versus 12-TET: kernel basis
  `{octave, PC, Sch}`, index 12, with `PC = S·Sch`, `S = PC/Sch`,
  `D = S²/Sch = PC²/Sch³`, and the Tonnetz quotient of order 12;
- the DFT in `Z[ζ₁₂]`, `Parseval`, `interval vector = |DFT|²`, the real-subfield
  energies `a + b√3`, and the flat spectra of symmetric cosets;
- the vanishing sums of §7 and their structure as 2- and 3-cycles;
- the group identities and non-identities of §8: T/I ≅ PLR (abstractly, as
  dihedral of order 24), AGL(1, Z/12) of order 48, row forms ≅ D₁₂ × C₂ of order
  48 but not AGL.

**Not explained, and not claimed:**

- **Consonance and dissonance.** The root sum and the interval vector are not a
  ranking. The tritone vanishes; the fifth does not.
- **Interval size and tuning comparison.** `2^(K/12)` is real and outside
  `Q(ζ₁₂)`; the exact comparisons live in the comma lattice and in real
  logarithms. The cent numbers in §5 are glosses on exact rational identities.
  The harness has no `Sqrt` symbol; [`not-yet.md`](not-yet.md) notes
  that the amplitude scale is refused, and the frequency ratios are not
  represented in this derivation.
- **Tonality, syntax, voice leading.** PLR is a static group action on triads,
  not a theory of progressions; the fact that `L` and `R` generate a dihedral
  group is a statement about 24 objects, not about why a cadence works.
- **Timbre, acoustics, history.** The DFT here is over pitch classes, not over
  time or over the frequency spectrum of an instrument. The historical choice of
  twelve is an acoustic and cultural settlement; §2 gives the arithmetic
  consequence, not the cause.

The honest summary: the cyclotomic rung is the arithmetic of *which interval is
which*, exact and checkable. *How they sound* is a question about real numbers
and ears, and it stays outside the ring.

---

## 10. Receipts: where to run this

New, in this repository:

```sh
cargo run -q -p maph --example music_theory
```

The example [`crates/maph/examples/music_theory.rs`](../crates/maph/examples/music_theory.rs)
uses `RootOfUnity<12, K>` for the interval layer and `Elem<Root<12>>` for the
value layer, and computes the main numeric tables above. It asserts the
load-bearing values: the power ladder, the trace vector, the fixed sets, the
comma identities, the chord spectra and Parseval sums, the vanishing census, and
the group orders and involution counts. Its output is the receipt for those
tables. A few supporting identities in the note — the Tonnetz kernel and its
determinant, the coset-support table, the closed forms, the cent glosses and the
minimal-block enumeration — are derived in place and were checked in the
independent verification rather than printed by the example.

### The live bench

The Bevy shell carries the same derivation as a self-playing app window on the
classic-Mac desktop: `cargo run -- --app music`, the `4 music` taskbar tab, or
the `MUSIC BENCH` portal card in the Hyperspace grid world (the default app; the
desktop's pink `Hyperspace` menu-bar portal reopens it). It reads the written sheet into
the warm half of a 24-column roll, seeds rule 110 from the last written column
(the Bell machine's own `lane_rule`), grows the cool half, and plays every
column through a small `rodio` synth. The left card shows the exact `Z[ζ₁₂]`
readout — `X(1)`, the interval vector, the twelve `a + b√3` energies — and the
wheel, roll and energy bars are drawn on a software canvas. A playhead sweeps
at frame rate while the images repaint once per column. Click a written cell to
edit; `space` plays/pauses, `C` cycles rule 110/90, `[`/`]` sets the tempo, and
`M` toggles sheet-only/sheet+CA. The app lives in
[`crates/maph-view/src/shell/apps/music/`](../crates/maph-view/src/shell/apps/music/mod.rs);
the windowed desktop, controls and the profiling numbers are in
[`crates/maph-view/README.md`](../crates/maph-view/README.md).

![the cyclotomic music bench at step 15](music-bench.png)

Existing maph receipts this rests on:

- [`crates/maph/tests/cyclo.rs`](../crates/maph/tests/cyclo.rs): `Φ₁₂`, the
  exact root check at N = 12, and an exact DFT round trip at N = 8 over Q(ζ₈)
  (the N = 12 round trip is in the music example);
- [`crates/maph/examples/cyclotomic_probe.rs`](../crates/maph/examples/cyclotomic_probe.rs):
  the ζ₁₂ power ladder;
- [`crates/maph/tests/gauss.rs`](../crates/maph/tests/gauss.rs): the cyclotomic
  integer arithmetic, `|τ|² = q`, and the cyclotomic field machinery;
- [`crates/maph/tests/symbol.rs`](../crates/maph/tests/symbol.rs): roots of
  unity, conjugation, and `RootsSumToZero` (including `N = 360`; `N = 12` is the
  same generic claim);
- [`crates/maph/src/structure/unitary.rs`](../crates/maph/src/structure/unitary.rs):
  `TheDFTMatrixIsUnitary`, `dft`, `inverse_dft_scaled`, and the orthogonality
  sum; `TheDFTMatrixIsUnitary`'s built-in sweep covers orders 3, 4, 5, 8, and the
  same `orthogonality::<Root<12>>` is what the music receipt evaluates. Its
  `TheTraceOfTheDFTIsAGaussSum` sweeps orders 3 through 16, `Root<12>` included;
- [`crates/maph/src/structure/vanishing.rs`](../crates/maph/src/structure/vanishing.rs):
  the classical vanishing-sum lane at q = 8, with q = 12 as the new-rung exam;
- [`crates/maph/src/search/cyclo.rs`](../crates/maph/src/search/cyclo.rs): the
  rational-coordinate `Cyclo<12>` carrier and the `exact_energy` real-subfield
  extractor (Q = 8 branch for `a + b√2`; Q = 12's `Q(√3)` is handled in the
  example, as noted in §6).

A small map of what supports N = 12 today:

| need | object | N = 12 status |
|---|---|---|
| interval K/N of a turn | `RootOfUnity<N, K>` | yes, `RootOfUnity<12, K>` |
| value in `Z[ζ_N]` | `Elem<Root<N>>` | yes, `Elem<Root<12>>` |
| rational field `Q(ζ_N)` | `search::cyclo::Cyclo<N>` | yes, `Cyclo<12>` (`φ = 4 ≤ 8`) |
| tabled cyclotomic rung (`Frac` coordinates) | `cyclotomic_integers::Cyclotomic<N>` | yes, rung 12 is tabled |
| DFT of a length-N sequence | `unitary::dft::<Root<12>, 12>` | yes for `LEN = 12`; the function is generic in `LEN` |
| bit-sequence DFT | `spectrum::dft` | no: buffer is 8 wide |
| roots sum to zero | `RootsSumToZero<12>` | yes |
| real-subfield energy | `exact_energy` | no: only Q = 8 is `a + b√2`; Q = 12 is `a + b√3` |
| vanishing-family templates | `vanishing` | q = 8 verified; q = 12 exam |

The gaps in that table's last rows are the honest edge of the present machinery,
not a defect in the mathematics. If the music lane grows, `exact_energy` gaining the
Q = 12 `(a, b) ↦ a + b√3` branch and `spectrum::dft` gaining a 12-wide buffer are
the first two pieces to move.

---

*Maph's wheel is the exact arithmetic; the music theory is the reader's. The
claim is not that Beethoven is in `Z[ζ₁₂]`, only that the interval bookkeeping,
the commas, and the symmetric sonorities are, and that the crate can say so
without a single decimal.*
