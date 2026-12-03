# 003: complete parity

**Question:** can a claim be proven for *every* whole number with finitely many
impls, instead of being discharged one number at a time?

**Claim:** `n · (n + 1)` is even.

**Approach:** one impl per constructor. `Zero`, `Twice<_>`, and `TwicePlusOne<_>`
exhaust the tower, so the three impls cover everything. Each names the factor
that is even: for `Twice<A>` it is n, for `TwicePlusOne<A>` it is n + 1.

## Claims

| bin/test | claim | expected |
| --- | --- | --- |
| `every_shape_qualifies` | 0, 1, 2, 255 | all accepted |
| `a_generic_caller_needs_only_the_bound` | 2048, 65535 | accepted with only `N: NeighborsMultiplyEven` |

## Observed

- Three impls cover the whole tower; no number fails the bound for a structural
  reason.
- Generic callers still spell the bound. The gain is that the bound is *always*
  satisfiable, not that it can be omitted.
- The obvious symmetric form — `(Twice<A>, B)` plus `(A, Twice<B>)` — does not
  compile: `E0119: conflicting implementations for (Twice<_>, Twice<_>)`. Keying
  every rule on the first factor's shape keeps them disjoint.

## Verdict: VALIDATED

### What worked
- A total claim with no arithmetic and no per-number check.
- `number!(…)` from the landed crate builds the tower types the tests use.

### What didn't
- The symmetric formulation, and anything that would let a generic function
  omit the bound.

### Recommendation
- Prefer this shape for any claim that depends only on which constructor is
  outermost. Claims that depend on the full value keep the per-number shape.
