# 🧰 the analytic toolbox: what we have, and what is missing

An inventory, not a verdict. Twenty-one tools that a proof of this shape uses. **Eight are present in
some form. Thirteen are missing.** Each missing one is written in this crate's terms -- what object it
would be, and what it would unlock.

## 🅰️ the series itself

| # | tool | status |
|---|---|---|
| 1 | **Euler product** `zeta(s) = prod over p of (1 - p^-s)^-1` | **missing as an object.** Cited four times in prose (`region`, `progression`, `argument`, `foundation`) and never built. `region::ZeroFree` rests on a premise it cannot even state. |
| 2 | **partial (Abel) summation** -- the bridge from a sum over `n` to a sum over primes | **the identity is there**: [`calculus::SummationByParts`](../crates/proofcarry/src/calculus.rs) telescopes a sum weighted by one factor's growth into a boundary term minus a sum weighted by the other's, exactly, over every range swept. What is missing is only the analytic input -- that the weights are the von Mangoldt function and the partner is `x^s`. |
| 3 | **analytic continuation / the functional equation** | **partly**: `symbol::Gamma` exists as a symbol with three rules -- the recurrence, the factorial rule *checked against the tower's own factorial* by `GammaAtWhole`, and `Gamma(1/2) = sqrt(pi)` where Gamma and `Pi` meet -- and `complex::Reflected` reflects a point. What is missing is the *function*: no `chi(s)`, no completed zeta, no continuation |
| 4 | **meromorphic extension, poles, divisors** | **partly**: `zero::At` has the three outcomes; there is no function-with-a-divisor type |

- **what 1 would be**: `Euler<'a>` -- the local factor as a rule-carrier, the product-to-series equality
  as a cited `Rule`, and a `PartialProduct` bracket so a finite truncation can be compared numerically.
- **what 2 would be**: `SummationByParts<terms>` with the bound as a type parameter, the discrete
  analogue of `interval::WidthsAdd`.

## 🅱️ complex machinery

| # | tool | status |
|---|---|---|
| 5 | **the derivative as an operator** (product, chain, quotient rules) | **inequality only** -- `gradient` bounds slopes, nothing differentiates |
| 6 | **`Re log` of a value at a point** (real part plus argument) | **partly** -- `log2` brackets a real logarithm; nothing carries a complex one |
| 7 | **a contour integral on a rectangle** | **missing** |
| 8 | **the argument principle as an integral** | **count only** -- `circulation` counts windings, does not integrate |
| 9 | **Littlewood's lemma** (zeros from a boundary integral of `log |f|`) | **missing** |
| 10 | **limits, continuity, uniform convergence** | **rule only** -- `foundation` names "the reals are complete" as a principle; the machinery is absent |

- **what 5 would be:** `Derivative<f>` with `says()` replaced by actual rules, so `zeta'/zeta` is a
  value this crate can hold.
- **what 7 would be:** `Rectangle` in `complex`, and `LineIntegral` over it -- four segments, each
  carried as a bracket, which is exactly what `interval` already does in one dimension.

## 🅲 characters and `L`-functions

Corrected after being taken to task for it: this layer is much further along than the first pass said.

**what is already here**

| object | what it does |
|---|---|
| `character::Principal<Q>` | the principal character at **any** modulus, `1` on coprimes and `0` elsewhere, refusing `Q = 0` |
| `character::Multiplicative<Q, A, B>` | multiplicativity at **any** modulus |
| `character::SumsToTotient<Q, PHI>` | the sum of a character over the residues |
| `character::turn(a)` | the character valued in roots of unity, as a `ChiValue` |
| `character::ChiValue` | the **arithmetic of character values**: `multiply`, `sum_directed`, `as_point`, `same_as` |
| `character::Orthogonal<A, TOTAL>` | orthogonality, counted |
| `character::ValuesAreSigns<A>`, `period_sum`, `ModFour` and its friends | the `-4` character in full, and the period sum |
| `progression::EulerProductLog` | *the logarithm of the Euler product is the sum over prime powers* -- Euler 1737, Dirichlet 1837 |
| `progression::ZetaPole`, `BoundedAtOne`, `SeriesValue` | `log zeta` unbounded at one; `log L` bounded at one when `L(1, chi)` is not zero; the alternating odd series |

Those four `progression` items are [`Citation`] objects: each names what it says, names its source, and
names the **arithmetic core** the crate can actually check (`RegroupProduct`, `HarmonicBlocks`,
`BracketExcludesZero`, `SqueezeStaysPositive`). So the facts about `L` are present as objects even
though the function is not.

**what is still missing**

| # | tool | status |
|---|---|---|
| 11 | **the Kronecker symbol `chi_d` for a real quadratic field**, and Gauss sums | **mostly there**: [`quadratic`](../crates/proofcarry/src/quadratic.rs) has four characters (mod 3, 4, 5, 8) with their laws written once for the family, each table derived from a rule; and [`gauss`](../crates/proofcarry/src/gauss.rs) proves `|tau|^2 = q` and `tau^2 = chi(-1) q` exactly for all four, in the cyclotomic integers. Still missing: the twisted sum, multiplicativity across coprime moduli, vanishing for imprimitive characters, and any period above eight |
| 12 | **`L(s, chi)` as a function** (Euler product, continuation, the exceptional real zero) | **facts present, function absent** -- the four citations above say what is true of it; nothing holds the function |
| 13 | **uniformity in the conductor** | **missing** -- the word appears nowhere in the crate |
| 14 | **Landau's dichotomy** | **missing** |

- **what 11 would be:** `Kronecker<d>` with the `d mod 4` cases and the multiplicativity rule; then
  `Orthogonality<q>` generalises what `character::Orthogonal` already counts.
- **what 12 would be:** `DirichletL<q, CHI>` carrying its product and continuation, so the four
  citations above become *lemmas about a value* instead of *statements about a name*.

## 🅳 counting and zeros

| # | tool | status |
|---|---|---|
| 15 | **`N(T)`** with the Riemann-von Mangoldt main term | **split only** -- `CountSplitsIntoMirrorAndWobble` has the shape, not the function |
| 16 | **zero-density estimates** | **missing** -- no `moment`, no `sieve` anywhere |
| 17 | **mean values of `L`-functions on a line** | **inequality only** -- `gradient::MeanSquareBoundsTheValue` is the shape |

- **what 15 would be:** `ZeroCount<T_HEIGHT>` returning `(main term, wobble)`, with
  `error::WobbleLadder` already describing the sizes the wobble may take.
- **what 16 would be:** `Density<sigma, height>` -- a count of zeros to the right of `sigma`, with the
  classical estimates as cited rules and the counting done the way `progression::Progresses` counts.

## 🅴 the automorphic layer the 2026 argument adds

| # | tool | status |
|---|---|---|
| 18 | **Poisson summation** | **missing** |
| 19 | **theta series of a lattice, and modularity** | **smallest case only** -- `lemniscate` carries one CM lattice's sigma function and its series, not modularity |
| 20 | **theta lifts along a unitary chain; the seesaw identity** | **missing** |
| 21 | **Hecke `L`-values and Euler systems** | **missing** |

## 🔢 the order worth building them in

1. **Euler product** -- it makes `region`'s premise statable, and it is the one thing four modules
   already cite without having.
2. **`Re log` and the derivative operator** -- 3-4-1 is an inequality about `Re log L`; today it is an
   identity about cosine coefficients.
3. **`Kronecker<d>`** -- turns `q = 4` into `q`, and unblocks the prime sum.
4. **`L(s, chi)` with its product** -- so that statements about `L` stop being citations.
5. **Contour integral, then the argument principle** -- `circulation` counts; it needs an integral to
   count *with*.
6. **`N(T)`** -- so `WobbleLadder` becomes a claim about a function instead of a ladder of levels.
7. **Partial summation** -- so a sum over `n` can become a sum over primes.
8. **The functional equation as an object** -- so the reflection is about functions.
9. **Divisors** -- so pole and zero bookkeeping survives past one point.
10. **Limits and completeness as machinery** -- everything above eventually needs a supremum.

## 📊 the count

| layer | present | missing |
|---|---|---|
| series | 1 / 4 | 3 |
| complex | 3 / 6 | 3 |
| characters and `L` | 3 / 4 | 1 |
| counting | 2 / 3 | 1 |
| automorphic | 1 / 4 | 3 |
| **total** | **11 / 21** | **10** |

## 🐇 what the rabbit hole actually changed

A long detour through bit tricks, a Morton code, a raycaster and Bresenham, measured against the list
above. The honest accounting: **one item moved, one item half-moved, and sixteen did not notice.**

| # | item | before | after the detour |
|---|---|---|---|
| 5 | **the derivative as an operator** | missing | **the three rules are checked**: [`calculus`](../crates/proofcarry/src/calculus.rs) has the power rule (one exponent peeled, not a bit shift), the product rule and the chain rule, each verified by evaluation rather than argued. [`monomial::TheDerivativeIsTheLinearTerm`](../crates/proofcarry/src/monomial.rs) adds Taylor as an exact divisibility. Polynomials only, not analytic functions -- and integration is a *relation*, since the constant is lost. |
| 7 | **a contour integral on a rectangle** | missing | **the enumerator exists**: `camera::look_supercover` walks a lattice path exactly, corners included. A contour integral is a sum along such a path; the path is now a solved problem and the *integrand* is not. |
| 16 | **zero-density estimates** | missing | unchanged as machinery, but the detour produced a second instance of the counting-versus-sampling rule: the brute scan is sound because it counts every cell, Bresenham is not because it samples one per step -- the same lesson as `gradient::SampledMaxIsNotABound`, in a spatial costume. |

And the sixteen that did not move, in the order they stayed put: the Euler product, partial summation,
the functional equation, divisors, `Re log`, the argument principle as an *integral*, Littlewood's lemma,
limits and completeness, `L(s, chi)` as a function, uniformity in the conductor, Landau's dichotomy,
`N(T)`, mean values on a line, and the whole automorphic layer.

Which is the answer to "does the detour help": a line algorithm cannot supply an Euler product. The
detour was worth taking for the shapes it confirmed -- exactness under a Pythagorean restriction, the
sound/unsound split between counting and sampling -- and it buys exactly one genuine tool, the polynomial
derivative, on the list's fifth item.

