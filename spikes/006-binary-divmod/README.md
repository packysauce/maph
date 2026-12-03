# 006: division with remainder

**Question:** can the tower divide, one bit per step, without search and without
a leading-zero artefact?

**Method.** The outer constructor is the low bit and the tail is `floor(n/2)`, so
recursing on the tail runs long division from the high end:

```text
n = 2t + b,  t = dq + r  (r < d)
n = d(2q) + (2r + b)
c = 1 iff 2r + b >= d          (c <= 1 because r < d)
q' = 2q + c,  r' = 2r + b - c d
```

The comparison is `Compare`; the conditional is a `Carry` dispatch on
`Smaller`/`Same`/`Larger`; zero-bit doublings go through `PackTwice`; a `NonZero`
marker gives division by zero no impl.

## Claims

| check | claim | expected |
| --- | --- | --- |
| `tests/sweep.rs` | every dividend below 32 against divisors 1 to 31 | 992 compiled audits |
| depth probes | `65535` over 1, 7, 255, 256, 65535 | accepted at the default recursion limit |

Each audit checks quotient and remainder against `/` and `%`, checks `r < d`, and
checks both shapes are canonical.

## Observed

- All 997 audits pass.
- No recursion-limit increase was needed; the recursion is one bit per step and
  `Compare` is structural.
- The first step always sees `r = 0`, so `PackTwice` is what keeps `q = 0` and
  `r = 0` canonical rather than `Twice<Zero>`.

## Verdict: VALIDATED

### What worked
- The recurrence composes with the existing `Compare`, `Minus`, `PackTwice`, and
  `NonZero` vocabulary; no new arithmetic was needed.

### What didn't
- Quotient and remainder projections make the impls verbose. A type alias would
  help readability, but the projections have to stay spelled out for the solver.

### Recommendation
- Port as `DivMod<D>` with `quotient_of` and `remainder_of`.
- Keep the sweep; division is the first operation where a single wrong carry
  would change every later bit.
