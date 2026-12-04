# 🧰 the analytic toolbox: what we have, and what is missing

An inventory, not a verdict. Twenty-one tools that a proof of this shape uses. **Eight are present in
some form. Thirteen are missing.** Each missing one is written in this crate's terms -- what object it
would be, and what it would unlock.

## 🅰️ the series itself

| # | tool | status |
|---|---|---|
| 1 | **Euler product** `zeta(s) = prod over p of (1 - p^-s)^-1` | **missing as an object.** Cited four times in prose (`region`, `progression`, `argument`, `foundation`) and never built. `region::ZeroFree` rests on a premise it cannot even state. |
| 2 | **partial (Abel) summation** -- the bridge from a sum over `n` to a sum over primes | **missing** |
| 3 | **analytic continuation / the functional equation** | **shape only**: `complex::Reflected` reflects a *point*; nothing reflects a *function*, and there is no `chi(s)` |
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

| # | tool | status |
|---|---|---|
| 11 | **Dirichlet characters modulo `q`** (Kronecker symbol, orthogonality, Gauss sums) | **`q = 4` only**: `character::ModFour`, `Principal<q>`, `Multiplicative`. No general `chi_d`. |
| 12 | **`L(s, chi)` as an object** (Euler product, continuation, the exceptional real zero) | **missing**; only the fact `L(1, chi) != 0` exists, as one step of the Dirichlet argument |
| 13 | **uniformity in the conductor** | **missing** -- the word does not appear in the crate |
| 14 | **Landau's dichotomy** (at most one exceptional real zero) | **missing** |

- **what 11 would be:** `Kronecker<d>` with the cases `d mod 4` and the multiplicativity rule; then
  `Orthogonality<q>` as `character::Orthogonal` already does for `q = 4`.
- **what 13 would be:** a bound carrying `q` as a parameter, so `for every modulus` is a quantifier the
  compiler reads rather than a phrase in a doc.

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
| characters and `L` | 1 / 4 | 3 |
| counting | 2 / 3 | 1 |
| automorphic | 1 / 4 | 3 |
| **total** | **8 / 21** | **13** |
