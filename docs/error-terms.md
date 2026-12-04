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
([`error::HalfTheBitsWithin`](../crates/proofcarry/src/error.rs)), and the `log^2` factor is two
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

[`error::WobbleLadder`](../crates/proofcarry/src/error.rs) checks the ordering of the three wobble
rungs, in levels (one level is a doubling), from one level up to any height you name:

```text
  typical  <=  if the hypothesis holds  <=  what is known
    2      <=           16              <=       20         (twenty levels)
```

The bounds themselves are analytic and cited. What is checked is that the ladder is a ladder.
