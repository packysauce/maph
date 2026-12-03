# 004: binary subtraction

**Question:** can the tower subtract, keep every result canonical, and refuse to
underflow — without a separate normalization pass?

**Approach:** a borrow-aware subtractor plus one normalization primitive.
Everywhere a zero bit would be appended, `PackTwice` drops the bit when the tail
is zero. So `2 − 2` is `Zero`, never `Twice<Zero>`.

## Claims

| check | claim | expected |
| --- | --- | --- |
| `tests/sweep.rs` | every pair below 32 with a ≥ b | 528 compiled assertions: right value, canonical shape |
| `underflow` probe | `0 − 1` | refused, `E0277` |
| `audit` | `3 − 2`, `4 − 1`, `8 − 7`, `16 − 15`, … | value and bit width both correct |

## Observed

- All 528 const assertions pass. `count` matches `a − b`, and `bits` matches the
  minimal bit length — the shape is canonical for every pair checked.
- `0 − 1` is refused with
  `E0277: Zero: Minus<TwicePlusOne<Zero>> is not satisfied`.
- The whole subtractor is 13 borrow cases plus a 3-impl `PackTwice`.

## Verdict: VALIDATED

### What worked
- Normalization inside the recursion: no trim pass, and no denormal form escapes.
- Underflow is a type error, not a wrap.

### What didn't
- `Zero − Twice<_>` and `Zero − TwicePlusOne<_>` have no impl, which is the point
  but also means a reader must know that absence is the refusal.

### Recommendation
- Port as `Minus`, keep `PackTwice` visible and documented — it is the invariant.
- The audit pattern (value + bit width) is cheap and should follow every future
  arithmetic operation.
