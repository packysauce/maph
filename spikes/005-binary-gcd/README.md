# 005: binary gcd

**Question:** can the greatest shared divisor be a type-level function over the
tower, matching the value engine for every pair?

**Method, in words:** Stein's algorithm, usually called the binary gcd. Halve
the even ones; when both are odd, keep the smaller and replace the larger by half
the difference. Stop when one side is zero.

## Claims

| check | claim | expected |
| --- | --- | --- |
| `tests/sweep.rs` | every ordered pair below 32 | 1024 compiled assertions: right value, canonical shape |
| depth probes | `65535` against `65534`, `65535`, `1`, `32768`, `65533`, `43690` | accepted at the default recursion limit |

## Observed

- All 1024 assertions pass; `count` matches the const-fn `gcd` oracle and `bits`
  matches the minimal bit length for every pair.
- The six 16-bit probes compile at the **default** recursion limit. Earlier
  overflows were the loop below, not depth.

## The bug worth remembering

The textbook odd/odd step, written as `gcd(|a − b| / 2, b)`, **loops** when the
second number is the larger one: `gcd(1, 3)` computes `|1 − 3| / 2 = 1` and asks
for `gcd(1, 3)` again. The fix is to keep the *smaller* number and put the
half-difference in the larger one's place:

- `a > b`: `gcd((a − b) / 2, b)`
- `a < b`: `gcd(a, (b − a) / 2)`
- `a = b`: `a`

For odd `2A+1` and `2B+1`, the half-difference is just `A − B`, so the tails do
the arithmetic and no halving trait is needed.

## Verdict: VALIDATED

### What worked
- `Compare`, `OddStep`, and `Gcd`: about 25 impls, no new normalization.
- Canonical results for free, because doubling goes through `PackTwice`.
- Consecutive numbers land on `One`, which is the coprimality statement.

### What didn't
- The symmetric odd/odd formulation. It type-checks and then overflows the
  solver, which is a slow way to learn a proof is wrong.

### Recommendation
- Port `Gcd` into `binary` beside `Minus`.
- Keep the audit pattern: every arithmetic operation gets a value-and-shape
  check against the const-fn oracle.
