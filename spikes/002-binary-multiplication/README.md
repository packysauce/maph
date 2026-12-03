# 002: binary multiplication

**Question:** can the binary tower from 001 multiply — carry propagation and all — and how far does the trait solver go?

**Approach:** strip the low bit of each factor, recursively multiply the tails,
and accumulate with binary addition (`Increment` carries through trailing ones).

## Claims

| bin | claim | expected |
| --- | --- | --- |
| `products_ok` | 3×5, 6×7, 13×11, 255×255, 2×2, 1×1, 127×1 | compiles + runs, all values match |
| `ceiling_ok` | 65535 × 65535 | compiles + prints `4294836225` |
| `odd_squares_ok` | 3², 5², 255² are odd | compiles + prints |
| `wrong_product_bad` | 3 × 5 = 14 | refused, `E0308` |
| `even_square_bad` | 6² is odd | refused, `E0277` |

The refusal probes are gated so `cargo test` stays green:

    cargo check --bin wrong_product_bad --features probes-that-must-fail

## Observed

- `products_ok` prints every product and asserts each one at runtime; `3 × 5`
  is also asserted at the type level — the product *is* the type `Fifteen`.
- `wrong_product_bad` is refused with:

      expected struct `Twice<TwicePlusOne<TwicePlusOne<TwicePlusOne<Zero>>>>`   // 14
         found struct `TwicePlusOne<TwicePlusOne<TwicePlusOne<TwicePlusOne<Zero>>>>` // 15

- `even_square_bad` is refused with
  `E0277: Twice<TwicePlusOne<TwicePlusOne<Zero>>>: OddHasOddSquare is not satisfied`.
- A clean build of the crate takes ~0.15 s. 16-bit factors are nowhere near the
  solver's recursion limit.

## Verdict: VALIDATED

### What worked
- Addition with carry, then multiplication, entirely on stable Rust.
- Products up to 65535 × 65535 resolve in the type system.
- The theorem "every odd number's square is odd" is a blanket impl over
  `TwicePlusOne<K>` with a where-clause the compiler discharges per number.

### Surprises
- The ∀ statement lives in the impl *signature*; the evidence is the
  per-instantiation check. That is the normal reading of type-level proofs,
  but it is worth saying out loud.
- Because parity is the outermost constructor, the theorem's obligation is
  cheap: the product only needs to *resolve* for the check to fire.

### Caveats
- `Value` reads products as `usize`, so probes must fit. The types themselves
  have no width.
- A single inductive proof term (instead of the schema-plus-checks shape) would
  be a different encoding — possible, but more machinery than needed here.

## Recommendation for the real build
- Port the tower into the typed proof language only if a claim actually needs
  multiplication. Parity alone never does — the low bit is structural.
- Keep the concrete `number_patterns` examples as they are until this lands;
  they are honest about being instance checks.
