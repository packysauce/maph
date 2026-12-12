# 📉 the error terms, ranked

Three different "error terms" get called the error term of the zeta function. They are different
objects with different sizes, and one of them is the hypothesis.

<!-- BEGIN GENERATED errors -->

### 📜 the bounds somebody else proved

| object | size | who |
|---|---|---|
| the wobble, known for every height | `O(log T)` | Backlund, 1918 |
| the wobble, equivalent to the hypothesis | `O(log T / log log T)` | Littlewood, 1924 |
| the wobble's mean square | `sqrt(log log T)` | Selberg, 1946 |
| the wobble's conjectured maximum | `about sqrt(log T log log T)` | Farmer-Gonek-Hughes, 2007 |
| the prime count, classical | `x exp(-c sqrt(log x))` | de la Vallée Poussin, 1899 |
| the prime count, best known | `x exp(-c (log x)^(3/5) / (log log x)^(1/5))` | Vinogradov and Korobov, 1958 |
| the prime count, equivalent to the hypothesis | `O(sqrt(x) log^2 x)` | von Koch, 1901; explicit in Schoenfeld, 1976 |

None of these is checked here. They are the analytic inputs, and the crate's habit is to name
them where they are used rather than to restate them.

### 🪜 the ladder, read out of the crate

| height | typical | if the hypothesis holds | known | order holds |
|---:|---:|---:|---:|:---:|
| 8 levels | 1 | 5 | 8 | yes |
| 12 levels | 1 | 9 | 12 | yes |
| 16 levels | 2 | 12 | 16 | yes |
| 20 levels | 2 | 16 | 20 | yes |
| 24 levels | 2 | 20 | 24 | yes |
| 28 levels | 2 | 24 | 28 | yes |
| 32 levels | 2 | 27 | 32 | yes |

One level is a doubling. The numbers are `error::wobble_typical`, `wobble_if_hypothesis`
and `wobble_known`, and `error::WobbleLadder` is the claim that the order holds.

### 🩰 the skirt, which is ours

A chart gives a point at height `t` a room of `log t`. The zeros up to `t` number `N(t) ~ t log t`,
so they need `log(t log t) = log t + log log t`. The difference is the shortfall, in levels:

| height, bits | room, levels | needed, levels | short by | the picture is short by |
|---:|---:|---:|---:|---:|
| 8 | 9 | 12 | 3 | ×8 |
| 12 | 13 | 16 | 3 | ×8 |
| 16 | 17 | 21 | 4 | ×16 |
| 20 | 21 | 25 | 4 | ×16 |
| 24 | 25 | 29 | 4 | ×16 |
| 28 | 29 | 33 | 4 | ×16 |
| 32 | 33 | 38 | 5 | ×32 |

All 7 heights were accepted by the claim.

The shortfall is `levels_of(levels_of(height))` -- the bit length of the bit length -- so it grows
with the height and no bigger skirt closes it. In the page's currency that same number is a *factor*:
a column of `r` levels tells `2^r` heights apart, so being short by `s` levels means the picture must
be `2^s` times taller (the last column). That is
[`sphere::the_skirt_is_short_by_the_levels_of_the_levels`](../crates/maph/src/geometry/sphere.rs),
a verdict with the damaged sibling `the_shortfall_never_grows`. `N(t) ~ t log t` stays cited;
what is checked is that `log t` cannot cover `log(t log t)`.
<!-- END GENERATED errors -->

## 🌀 the wobble, `S(T) = (1/pi) arg zeta(1/2 + iT)`

The continuous argument along the critical line. The zero count up to height `T` is an average plus
this wobble, so its size is what decides whether a computed list of zeros is a proof.

The bounds themselves are in the generated table above; the mean square is
`∫₀^T S(t)^2 dt = (T / 2 pi^2) log log T + O(T)`.

`O(log T)` is *not* the hypothesis -- it is what is known without one. The equivalence needs the
`log log T` in the denominator, and that is the whole sharpness of it.

### 🌀 the cone, and which radius

The picture that found this: a cone through the phase, with the error circle as its radius.

It is exact, and the unit is the reason. `S` is `arg zeta / pi`, so one unit of `S` is a **half turn** — and a
half turn is exactly what one zero contributes, because `arg zeta` turns by `pi` across a zero. The cone's unit and
the zero's unit are the same unit, which is what
[`cone::half_turns`](../crates/maph/src/geometry/cone.rs) counts.

One correction to the picture: the **angle** is the error, not the radius. Draw the phase on a circle of radius
`R` and a deviation of `S` is an arc of length `pi R S`, so the cone's radius is that arc — and `R` is a choice of
drawing, not a fact about zeta. An angle is intrinsic; a radius is not.

Three cones, then, because the ladder has three rungs. Radius `log t` is what is known; `log t / log log t` is the
enclosure whose truth *is* the hypothesis; `sqrt(log log t)` is where the path actually lives. The known cone is
mostly empty — it overstates the ordinary excursion by about `log t / sqrt(log log t)` — which is why the typical
rung is a column of its own and not a footnote.

For a Dirichlet `L` the same cone works unchanged: a different smooth term, the same half-turn unit. That is why the
picture moved from `zeta` to `L` without redrawing anything.

## 🔢 the prime count, `psi(x) - x`

The error in counting primes, from the explicit formula.

The bounds are in the generated table above; the explicit form is
`|psi(x) - x| < (1/8 pi) sqrt(x) log^2 x` for `x >= 73.2` (Schoenfeld, 1976).

In bit lengths that is one sentence: **the error has half the range's bits**, to within one
([`error::HalfTheBitsWithin`](../crates/maph/src/analysis/error.rs)), and the `log^2` factor is two
times the bit length of a bit length -- about ten, for a machine word.

That reading is packy's. It came out of asking whether the hypothesis could be stated for a fixed
number of bits instead of for all `x`, and it is the better statement: the asymptotic version says
what happens in a limit nobody reaches, and the bit version says what happens to a count you can
hold in a register.

## ✂️ truncating the series itself

```text
  zeta(s) = sum over n <= N of n^(-s)  +  O(N^(1 - sigma))       for sigma > 0
```

Flat in the count, no logs anywhere. And at `sigma = 1/2` the truncated sums do not converge at
all -- the remainder is not small, it is the whole thing. Which is why the continuation is not an
optional refinement: at the place the hypothesis lives, the series has no opinion.

## 🪜 the ladder, as a type

[`error::WobbleLadder`](../crates/maph/src/analysis/error.rs) checks the ordering of the three wobble
rungs, in levels (one level is a doubling), from one level up to any height you name:

```text
  typical  <=  if the hypothesis holds  <=  what is known
    2      <=           16              <=       20         (twenty levels)
```

The bounds themselves are analytic and cited. What is checked is that the ladder is a ladder.

## 📐 does a slope along the line say anything?

A statement about **positions** on the line is a tautology: a point on the line is on the line.
A statement about **rates** is not, because a rate integrates into a position. Three places where
the slopes do real work.

### 1. the phase's slope *is* the zero density

With `zeta(1/2 + it) = R(t) e^{i theta(t)}`,

```text
  (log R)'  =  -Im( zeta'/zeta )       the modulus' slope
  theta'    =  Re( zeta'/zeta )        the phase's slope
  N(T)      =  theta(T)/pi + 1 + S(T)  so   N'(T) = theta'(T)/pi + S'(T)
```

`theta'(t)` is explicit -- about `(1/2) log(t / 2 pi)` -- so the slope of the phase is an average
anyone can write down plus `S'`, the fluctuation. A statement about the slope is a statement about
the *local density of zeros*. Not a tautology: the subject.

### 2. the modulus' slope is how zeros get kept out

`Re(zeta'/zeta) = partial_sigma log |zeta|`, the slope across the strip. Along a line, integrating that slope gives `log |zeta|` back, so
a bound on the slope is a bound on how much the logarithm can move -- and a zero makes it dive to
`-infinity`. That is exactly the shape of the classical zero-free region: the `3-4-1` inequality
bounds real parts of `log L`, i.e. **slopes**, at `sigma` slightly above one. The whole method is
a gradient method. What is missing is doing it at `sigma = 1/2`, where no zero-free region is
known to exist.

### 3. the slope *at* a zero is the cone's steepness

`|zeta'(rho)|` is the slope of the cone at the point (see
[what a zero looks like](what-a-zero-looks-like.md)). A uniform lower bound on it along the line
would give, at once, that zeros are **simple** and that they do not crowd: two zeros at distance
`delta` force the slope between them to be at least `something / delta`. So "control the gradient"
is not a reformulation of the count, it is a stronger statement with consequences the count does
not have.

### 4. and why a slope bound is worth more than a value bound

```text
  a speed bound A over a span T      value <= A * T
  a value bound V                    speed <= 2 V, and no better
```

A quantity held inside `[-V, V]` can still jump from edge to edge, so the best a value bound buys
is `2V` -- while a speed bound buys `A * T`, which for a long span is far tighter. The sharp form
is Cauchy-Schwarz:

```text
  S(T)^2  <=  T * integral of S'^2
```

so a **mean square** of the slope gives a pointwise bound on the wobble. That is how the typical
size `sqrt(log log T)` arises: the mean square of `zeta'/zeta` on the line is what is actually
estimated, and the gap between that and a pointwise bound at the worst height is where the
hypothesis sits.

[`gradient::SpeedLimitsTheValue`](../crates/maph/src/analysis/gradient.rs),
[`gradient::ValueLimitsTheSpeed`](../crates/maph/src/analysis/gradient.rs) and
[`gradient::MeanSquareBoundsTheValue`](../crates/maph/src/analysis/gradient.rs) hold the three
inequalities, exactly, in integers.

## 🧾 what the gradient route actually bought

Three things, and one thing it did not.

**Bought: the error term is an integral, not an independent object.** `N'(T) = theta'(T)/pi + S'(T)`
says the count is the integral of a *local* density. So "bound the error term" and "bound
`Re(zeta'/zeta)` on the line" are the same problem, not two. Local control at every height implies
global control; nothing has to be known about the wobble as a whole.

**Bought: the shape of the answer.** The average density `theta'(t)/pi` is explicit, so the error
term is the **discrepancy** between a local count and its smooth mean. Discrepancies of a sum cancel
in proportion to the square root of the number of terms, not to their total -- and Cauchy-Schwarz is
exactly tight only when every step points the same way
([`gradient::EqualityOnlyWhenAligned`](../crates/maph/src/analysis/gradient.rs)). That is why the
typical size is `sqrt(log log T)` and the worst case is `log T` / `log log T`: the square root is
cancellation, not an analytic accident. Selberg's mean square confirmed the prediction; the
gradient picture explains it.

**Bought: consequences a total cannot have.** A lower bound on `|zeta'|` along the line gives
**separation** -- two zeros at distance `delta` force the slope between them to be at least
`something / delta` -- and hence simplicity of zeros. A bound on `S(T)` gives no such thing: it says
how many, never how close.

**Not bought: a number.** The arithmetic in [`gradient`](../crates/maph/src/analysis/gradient.rs) is
about generic walks. It holds the *shape* of the implication and its constant, and it contains no
estimate of `Re(zeta'/zeta)` at any height. Anyone reading `SpeedLimitsTheValue<40, 3>` as a bound on
the wobble has read it backwards: the bound is the hypothesis, the value is the conclusion.

## ⚖️ norms and sizes: the two things "bound" can mean here

Every constant in this page is a bound on a **size** — an absolute value of a transcendental function, at a real
height. The cyclotomic tower bounds something else: a **norm** — a whole number attached to an algebraic integer. The
two are not the same kind of object, and knowing which one a claim is about is the difference between a checked
statement and a wish.

| | a size | a norm |
| --- | --- | --- |
| what it is | `\|f(z)\|` for a complex value | `∏_{a} σ_a(x)`, a product of conjugates |
| what it lives in | the reals | the integers |
| how maph gets one | `squared_modulus`, and only when that is rational | [`Elem::norm`](../crates/maph/src/structure/gauss.rs) |
| what the clamped tower does | bounds it by a bracket, or cites a constant | computes it exactly |

**The norm reaches cases the size cannot name.** `squared_modulus(1 − ζ_q)` is `2 − ζ_q − ζ_q⁻¹`, which is not
rational, so it returns `None` — there is no size for the function to report. `norm(1 − ζ_q)` is `Φ_q(1)`, which is
`p` when `q` is a power of `p` and `1` otherwise. That is the ramification of the prime, and it is arithmetic.

**Where the two meet.** A root of unity is the one element whose size and norm agree in kind: `|ζ|² = 1` and
`N(ζ) = 1`, both trivial, which is why `μ_q` is the subgroup the crate can already write. A Gauss sum is where they
part: `|τ|² = q` is cited-and-checked as a squared modulus, and `N(τ)` is a power of `q` — the arithmetic height.
Their ratio is a unit, and that is the whole content of "height bounds".

**So the honest split, in one line each:**

- the **positivity** half of a zero-free region is arithmetic, and the tower now checks it — `3 + 4cos θ + cos 2θ` is
  a square in `Z[ζ]⁺`, so it cannot be negative for a reason that needs no ordering;
- the **size** half is not, and the constants in the table at the top of this page stay cited, because
  `0.1013 log t` is a bound on an absolute value and no norm produces it.

A claim here that reads like a bound should say which of the two it is. `SampledMaxIsNotABound` is about sizes.
`ThreeImpossibilitiesOneLaw` is about which of two sizes is absent. `Unit<Q>` is about a norm being `±1`.

