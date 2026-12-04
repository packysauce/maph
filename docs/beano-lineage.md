# 🫘 the beano has a literature

The trick: **do not compute the logarithm — bracket it by an integer and check the bracket in
integers.** `2^(b-1) <= n < 2^b`, so `b - 1 <= log2 n < b`, for every `n`, in `O(1)` arithmetic, with no
approximation anywhere. `log2.rs` calls it the beano; the name came from a joke about "binary peano".

Four families of real work share it. In each case the shared idea is the same: a *bound you can check*
beats a *value you cannot*.

## 🧮 interval propagation, with a checker

The closest relatives: they never evaluate either, they push a bracket through an expression and prove
the result.

| source | what it does | what we share |
|---|---|---|
| **de Dinechin, Lauter, Melquiond**, *Certifying the floating-point implementation of an elementary function using Gappa*, IEEE Trans. Comput. 60 (2011) `10.1109/tc.2010.128` | propagates rounding-error intervals through a program and emits a Coq proof of the resulting bound | bracket, propagate, refuse when too wide |
| **Boldo, Melquiond**, *Flocq: a unified library for proving floating-point algorithms in Coq* (2011) `10.1109/arith.2011.40`, and the book *Floating-Point Algorithms and Formal Proofs* (2017) | the formalised arithmetic underneath | a bracket is a type, not a float |
| **Appel, Kellison**, *VCFloat2: floating-point error analysis in Coq*, CPP 2024 `10.1145/3636501.3636953` | automatic error bounds with transparent certificates | `WidthsAdd`: the width law that makes composition sound |
| **Ramananandro et al.**, CPP 2016 `10.1145/2854065.2854066` | rounding error terms through real code | the same composition, at scale |

**What was missing from these -- and turned out to be already half-present in geometric clothes.**
`SignChange` *is* an interval, produced by a sign change; `BracketClearsHorn` is the case where the
intersection with the horn is **empty**; and `stern::Mediant` is the refinement step, a rational inserted
between two bounds. So the two operators were the join and the scaling, not new inventions:

- `Bracket::intersect` -- `[max of lows, min of highs]`, `None` when the two do not meet, and
  `Overlap<...>` as the type that refuses disjointness.
- `Bracket::divide_by_positive` -- `[low/high, high/low]`, `None` when the divisor's bottom is zero,
  which is the same refusal `times_positive` makes and for the same reason: a bracket that touches zero
  has no reciprocal, and a wrong sign case is worse than a refusal.

Both return their ends as tuples rather than `Bracket<...>` types, because the new ends are **products**
of the parameters and a computed const generic is refused -- the valve, in its smallest form.

## 🔢 the bit as the unit of cost

| source | what it does |
|---|---|
| **Johansson**, *Rapid computation of special values of Dirichlet L-functions* (2021) `10.48550/arxiv.2110.10583` | `zeta` and `L(s, chi)` to `p`-bit accuracy with explicit bit-complexity exponents |
| **Johansson**, *Arbitrary-precision computation of the gamma function*, Maple Trans. (2023) `10.5206/mt.v3i1.14591` | every case of `Gamma`, with rigorous error bounds |
| **Brent, Zimmermann**, *Modern Computer Arithmetic* | the canon of doing it in bits |

**What we are missing**: a notion of **what a claim costs in bits**. "This receipt is checked in 6 bits
of arithmetic" is a sentence our types could say and do not.

## 🎯 turning `O(...)` into an inequality

| source | what it does | what we share |
|---|---|---|
| **Dong, Melczer, Mezzarobba**, *Computing error bounds for asymptotic expansions of regular P-recursive sequences*, Math. Comp. (2023) `10.1090/mcom/3888` | an algorithm that replaces every big-O in a singularity analysis with an explicit error term | `FreeTermMust`: a bounded term cannot carry a divergent sum |

**What we are missing**: the *general* form. We assert that a bounded term cannot diverge; they
compute the bound from the recurrence.

## 🔬 certified computation of zeros

The refereed line is already in [literature](literature.md): Platt, Trudgian, Brent. Two recent
unrefereed entries use interval arithmetic exactly as the beano does:

- **Mittermeier**, *Understanding the Riemann Hypothesis* (Zenodo 2026) -- interval arithmetic with
  directed rounding proves `Psi(log X) > 0` for `1 < X <= 10^10` from the primes and to `2 * 10^29`
  from verified zeros. Status labels on every statement, and it says the hypothesis is open.
- **liu** (Zenodo 2026) -- a finite certificate for the first `N` zeros, with argument-principle
  counting in interval arithmetic.

Both are the same move at industrial scale: **a proof is a finite computation plus a bracket**.

## ⏳ what is actually waiting for us

Three things, all small, all in this crate's idiom:

1. ~~**`Bracket::div` and `Bracket::intersect`**~~ -- done, and they were geometric operators wearing
   interval clothing all along: `SignChange`, `BracketClearsHorn` and Stern-Brocot's mediant.
2. **`Costs<bits>`** -- the bit cost of a claim, so "checked in six bits" is a type.
3. **an explicit error term from a `const fn` recurrence** -- the Dong-Melczer-MeZZarobba move
   applied to something in `coins` or `lemniscate`, where the recurrence is already there.
