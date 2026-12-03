# 001: binary peano tower

**Question:** is there a base-2 tower of type-level naturals on stable Rust — and does "odd" come for free?

**Encoding (least-significant bit outermost):**

- `Zero` = 0
- `Twice<N>` = 2n (append a 0 bit)
- `TwicePlusOne<N>` = 2n + 1 (append a 1 bit)

So `1 = TwicePlusOne<Zero>`, `3 = TwicePlusOne<TwicePlusOne<Zero>>`,
`6 = Twice<TwicePlusOne<TwicePlusOne<Zero>>>`.

**Claims:**

| bin | claim | expected |
| --- | --- | --- |
| `parity_ok` | 1, 3 are odd; 6 is even | compiles + runs, prints |
| `bad_odd` | 2 is odd | refused, `E0277` on `Twice<…>: Odd` |
| `bad_even` | 1 is even | refused, `E0277` on `TwicePlusOne<Zero>: Even` |

The refusal probes are gated so `cargo test` stays green:

    cargo check --bin bad_odd --features probes-that-must-fail

## Verdict

### What worked
- Binary naturals compile on stable Rust: no features, no const trait calls,
  no const-parameter arithmetic.
- Parity is decided by the outermost constructor. Zero arithmetic.

### Surprise
- Reading parity is **O(1)** in this tower — you match the shape, you're done.
  A unary tower has to walk `Succ` chain, **O(n)**.

### What's still open
- Computing the *square* of an arbitrary binary natural still needs an inductive
  multiplication trait over the bits. That's the real work behind
  "every odd square is odd", and it's the next spike.

## Recommendation

If we want "every number", the binary tower is the right shape: parity becomes
trivial and the numbers stay O(digits) long. The remaining unknown is how much
boilerplate multiplication costs — see `../002-binary-multiplication/`.
