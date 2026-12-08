# 🧭 the 2026 formal proof of RH: what it does, and how the error rate comes down

Read off the sources, not from a summary of a summary. Everything here is quoted or paraphrased from
[Rubinstein's outline](https://www.math.uwaterloo.ca/~mrubinst/alpoge_claude_grh/) of the shortened
Lean proof, and from [Anthropic's own note](https://www.anthropic.com/research/riemann-zeta).

## 📌 two results, often conflated

| when | what | status |
|---|---|---|
| Aug 2026 | an unreleased Claude raised the proven **proportion of zeros on the line** from 41.6% to 67.2%, via a rank inequality on the Weil quadratic form | refereed informally by Conrey and Goldston; Anthropic states it does **not** point toward RH |
| Nov 2026 | **Alpöge with Claude**: RH, and GRH for Dirichlet `L`-functions, as a formal Lean proof -- 175,187 files, about 17 million lines | kernel replay + `nanoda` + five independent checkers, reported by Rubinstein, Sutherland and Arledge; shortened to ~76k lines by Sernau on 25 November |

The second is the proof. The first is a better lower bound and is not the hypothesis.

## 🔗 how the error rate actually comes down

Six moves, in the order the outline gives them.

**1. ask for one side only.** Landau, 1905: a zero off the line forces the prime-count error to be
large **in both directions**, so bounding the error from **above** alone already rules zeros out.
That is why the whole proof is a one-sided inequality -- the asymmetry is free, and it is the reason
this is not a two-sided estimate.

**2. count primes through a quadratic field.** Take `d` prime in a fixed class modulo
`Q = 18480`, `K = Q(sqrt(-d))`, and the sum over `n ≡ 1 (mod Q)` weighted by the von Mangoldt
function and by `1 - chi_d(n)`. That factor keeps only the **odd powers of primes inert in `K`**.

**3. pick `d` so the twists do not cancel you.** Zeros of the twisted `L(s, psi chi_d)` enter with
the opposite sign, so a zero of zeta could be hidden. A zero-density estimate for quadratic twists
says: for fixed `beta > 1/2` and height, **almost every prime `d`** has no twist zero in the box.
So one `d` in the class suffices.

**4. force divisibility, then use Chebyshev.** At an inert prime `p`, Frobenius acts on `K` as
complex conjugation, so an elliptic curve with complex multiplication by `O_K` is supersingular mod
`p`. That forces **divisibility by `p`** in high-order derivatives of the associated CM theta
functions. Chebyshev's principle: a positive integer divisible by many primes, but not too large,
bounds a sum over those primes from above. (The classical model: derivatives of the lemniscate sine
at zero, of order at least `p`, are divisible by `p` for `p ≡ 3 mod 4`.)

**5. compare size with divisibility.** Derivatives of `theta` are algebraic, so divisibility makes
sense; a Gaussian norm in which the monomial `z^j` has squared length `j!` charges size by factorials;
and the Chowla-Selberg period supplies exactly the constant `L'/L(1, chi_d) - gamma` that appears on
the prime-sum side. One integer becomes a **Gram determinant**: Hadamard's inequality bounds it from
above, the product formula bounds it from below. That is "a nonzero integer is at least one", in
higher dimension.

**6. buy the exponent with a chain of theta lifts.** This is the part the question remembered, and
the outline says it in one sentence:

> "Each of `m` theta lifts adds the inert-prime divisibility once more, a gain linear in `m`, while
> the bounds for the accumulated costs are quadratic in `m`; taking `m ≍ sqrt(x)` keeps these within
> the error budget, and dividing by `m` gives the exponent `1/2` and with it the Riemann
> hypothesis."

**Linear gain, quadratic cost, fixed budget.** The chain cannot be longer than `sqrt(x)`, and what
is left per step is a square root. The exponent `1/2` is the *optimum of a trade*, not an analytic
accident -- which is also why the same `1/2` keeps turning up everywhere else in this repository
([`error`](../crates/maph/src/analysis/error.rs), [`gradient`](../crates/maph/src/analysis/gradient.rs)).
The arithmetic is now a claim:

```rust
use maph::rate::QuadraticCostMeetsBudget;
// a budget of 100 allows 10 lifts of quadratic cost, and 10 units of allowance per lift
assert_eq!(QuadraticCostMeetsBudget::<100>::steps(), 10);
assert_eq!(QuadraticCostMeetsBudget::<100>::allowance_per_step(), 10);
assert!(!QuadraticCostMeetsBudget::<100>::fits(11));
```

**Then the three theorems.** A (short forms: enough integral source forms whose `m`-step lifts are
shorter than the main term by `m * rem`), B (enough forms: a second-moment argument shows a
controlled number of translates fill almost all of the target space), C (integral forms are long:
the product formula, twisted by a character chosen per prime, gives ratios of Hecke `L`-values, with
denominators bounded by Euler systems). A and B give an upper bound relative to a main term `h`, C a
lower bound relative to the same `h`, and `h` **cancels without ever being evaluated**.

**And the lifts are computable because of a seesaw identity:** lifts along a chain starting at an
*indefinite* unitary group (defined by automorphic integrals, not finite sums) equal a fixed constant
times lifts along a chain of *definite* lattices (finite matrices of CM theta derivatives). Size and
divisibility live on the definite side; the indefinite side is what the Poincaré series gives you.

**GRH** is the same argument with `Q` replaced by `Q` times the modulus.

## 🚩 what is not settled by this page

- the two expository papers are **working drafts** written with Claude, Codex and Gemini as study
  aids; the outline says the three theorems' proofs are "outlined, not proved there: they rest on the
  formal proof";
- the 265-page zeta paper reduces (M) to **thirteen numbered hypotheses**, none proved outright;
- the formal development is the artefact that carries the claim, and its verification is reported by
  third parties (Rubinstein at Waterloo, Sutherland at MIT, Arledge) rather than by a journal.

So: the *mechanism* is legible now -- one-sided, inert primes, forced divisibility, Gram determinant,
square-root trade -- and the *verification* is machine-checked by multiple independent kernels. It is
not yet a refereed paper, and the honest position is "a formal proof whose checking has been reported
in detail, with human-readable outlines still in progress".

## 📉 the compression, with the numbers that exist

The figures that are actually published, from Rubinstein's page, Sutherland's verification files and
the [explorer](https://riemannhypothesissolved.com/shorter-riemann-hypothesis-proof/):

| edition | files | physical lines | code lines |
|---|---|---|---|
| Alpoge-Claude original | 175,187 | 17,374,215 | 15,531,759 nonblank |
| Sernau **readable** (25 Nov) | 803 | ~477,000 | ~300,000 |
| Sernau **compact** (25 Nov) | 794 | ~113,000 | **~76,000** |

So the compact edition is **0.65%** of the original by physical lines -- roughly 150 times fewer.

**76,000 is the number people mean.** Drop a digit and it is 7,600, which is where "about 8k" comes
from -- and one digit is the whole difference between "the proof was compressed 150 times" and "the
proof was compressed 1,500 times". There is no 8,000-line edition that I can find, and the explorer is
blunt about the claims that
have appeared since: on the Lean Zulip, Kim Morrison wrote that claims "not backed up by public code
are usually a sign that the claims are nonsense"; a repository called `grh-ultra-compact-lean` was
found to "just remove comments and empty lines", and its poster agreed. A DeepSeek-driven project
reports **52,347 lines** with its own kernel check, which the explorer has not examined.

### 🧨 and here is the thing worth knowing: the *term* did not shrink

```text
  source, compact edition   ~113,000 physical lines        (0.65% of the original)
  fully elaborated export    5.17 GB compact               (4.49 GB readable)
```

Shorter source is **not** a smaller kernel proof. An export records fully elaborated proof terms, not
source text -- and the compact edition's export is *larger* than the readable one's, because a
different proof script elaborates to a different term.

Which makes the Curry-Howard point quantitative: the argument is in the term, and the term is
measured in **gigabytes**, not in lines. Compressing the source removes notation and the verbosity of
tactic scripts; it does not compress the proof. The finite, checkable artefacts stay what they were:
five statements of a few lines each, and three axioms.

### 📉 and why the compression rate is not a rate you may extrapolate

A 150-fold cut in a week invites the joke that we will have read it a century ago by next month. The
joke is exact arithmetic: **a compression has a floor**, and extrapolating a rate through its floor is
nonsense.

```text
  start      17,374,215 lines
  floor          76,000        where the compact edition stopped
  rate           halving       and it took about eight halvings to get there
```

[`rate::CompressionFloor`](../crates/maph/src/analysis/rate.rs) holds the arithmetic: repeated halving
stops at the floor and stays, so "one more halving" past the floor is not a smaller proof, it is a
contradiction. What actually got smaller was the **source**; what stayed put was the thing you read to
understand the argument -- five statements of a few lines each, and the 45-page outline written by a
person.

