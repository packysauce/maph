# 📉 the error terms, ranked

Three different "error terms" get called the error term of the zeta function. They are different
objects with different sizes, and one of them is the hypothesis.

## 🌀 the wobble, `S(T) = (1/pi) arg zeta(1/2 + iT)`

The continuous argument along the critical line. The zero count up to height `T` is an average plus
this wobble, so its size is what decides whether a computed list of zeros is a proof.

| status | size | who |
|---|---|---|
| known for every `T` | `O(log T)` | Backlund, 1918 |
| **equivalent to the hypothesis** | `O(log T / log log T)` | Littlewood, 1924 |
| typical (mean square) | `sqrt(log log T)` | Selberg, 1946: `∫₀^T S(t)^2 dt = (T / 2 pi^2) log log T + O(T)` |
| conjectured maximal order | about `sqrt(log T log log T)` | Farmer-Gonek-Hughes, large values |

`O(log T)` is *not* the hypothesis -- it is what is known without one. The equivalence needs the
`log log T` in the denominator, and that is the whole sharpness of it.

## 🔢 the prime count, `psi(x) - x`

The error in counting primes, from the explicit formula.

| status | size | who |
|---|---|---|
| classical | `x exp(-c sqrt(log x))` | de la Vallée Poussin, 1899 |
| best known | `x exp(-c (log x)^{3/5} / (log log x)^{1/5})` | Vinogradov and Korobov, 1958 |
| **equivalent to the hypothesis** | `O(sqrt(x) log^2 x)` | von Koch, 1901; explicitly `|psi(x) - x| < (1/8 pi) sqrt(x) log^2 x` for `x >= 73.2`, Schoenfeld, 1976 |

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

## 🩰 the skirt: why no chart closes the gap

The wobble is a *size*. The skirt is the same question asked geometrically, and it gets a rate rather
than a bound.

A chart that gives a point at height `t` a room of `log t` is the best a constant-curvature picture
can do -- that is what the stereographic radius is. The zeros up to `t` number `N(t) ~ t log t`, so
the room they need is `log(t log t) = log t + log log t`. Subtract:

```text
  given     log t                       levels
  needed    log t + log log t           levels + levels_of(levels)
  short by  log log t                   levels_of(levels)
```

`log log t` is not a constant a bigger skirt would absorb: it is the bit length of the bit length, and
it grows. So the refusal is not "this chart is slightly too small" but "the shortfall has no ceiling".

[`sphere::the_skirt_is_short_by_the_levels_of_the_levels`](../crates/maph/src/geometry/sphere.rs) is
the arithmetic, as a verdict: both sides come from `bit_length` rather than being asserted, and the
damaged sibling `the_shortfall_never_grows` survives at two bits and dies as the height doubles. What
stays cited is `N(t) ~ t log t`; what is checked is that `log t` cannot cover `log(t log t)`.

## 📐 does a slope along the line say anything?

A statement about **positions** on the line is a tautology: a point on the line is on the line.
A statement about **rates** is not, because a rate integrates into a position. Three places where
the slopes do real work.

### 1. the phase's slope *is* the zero density

With `zeta(1/2 + it) = R(t) e^{i theta(t)}`,

```text
  (log R)'  =  Im( zeta'/zeta )        the modulus' slope
  theta'    =  Re( zeta'/zeta )        the phase's slope
  N(T)      =  theta(T)/pi + 1 + S(T)  so   N'(T) = theta'(T)/pi + S'(T)
```

`theta'(t)` is explicit -- about `(1/2) log(t / 2 pi)` -- so the slope of the phase is an average
anyone can write down plus `S'`, the fluctuation. A statement about the slope is a statement about
the *local density of zeros*. Not a tautology: the subject.

### 2. the modulus' slope is how zeros get kept out

`Re(zeta'/zeta) = (log |zeta|)'`. Along a line, integrating that slope gives `log |zeta|` back, so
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

