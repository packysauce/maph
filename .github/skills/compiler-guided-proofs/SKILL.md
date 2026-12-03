---
name: compiler-guided-proofs
description: Use when adding a claim, an arithmetic operation, or any vocabulary to ProofCarry. Write the proof as a user first, let the compiler list what is missing, implement only that, then audit value and shape.
---

# Compiler-guided proofs

The claim is the specification. Write it as a user would — imports, trait, assertions,
doctests — before the API exists. The compile errors are the work list, in dependency
order. Implement what they name, recompile, repeat.

This is faster than designing the vocabulary first, and it catches things a design never
would: the first run of `examples/odd_square_mod_eight` asked for exactly one missing
trait, and once that existed it exposed a latent bug in `Times`.

## The loop

1. ✍️ Write the claim as the user would write it. Do not stub the vocabulary.
2. 🧨 Compile. Read the errors as an ordered work list.
3. 🧱 Implement only what the errors name.
4. 🔁 Recompile until the claim passes unchanged.
5. 🔬 Audit **value and shape** for every operation the claim used.
6. 🔒 Freeze each refusal as a `compile_fail` doctest.
7. 📝 Name claims by property, methods by action, attribution in docstrings.

## The audit

A value check is half a check. `Times` once computed `1 × 1` correctly and returned a
type with a hidden leading zero; every `count` assertion passed. The `bits` assertion is
what caught it.

```rust
pub const fn audit<A, B>()
where
    A: Shape + Gcd<B>,
    B: Shape,
    <A as Gcd<B>>::Output: Shape,
{
    let got = <<A as Gcd<B>>::Output as Shape>::COUNT;
    assert!(got == gcd::<A, B>(), "wrong value");
    assert!(
        <<A as Gcd<B>>::Output as Shape>::BITS == bit_length(got),
        "not canonical"
    );
}
```

- 📏 `BITS` counts constructors, so a leading zero always inflates it. That makes
  canonical form machine-checkable.
- 🧪 Spikes sweep wide by generating one `const _: () = audit::<…>();` per pair
  (528 and 1024 pairs in spikes 004 and 005).
- 🎯 Core keeps a targeted battery through the nasty cases: zero, `1 × 1`, borrow
  chains (`8 − 1`, `256 − 255`), and width boundaries.

## Sharp edges

These each cost real time; they are not hypothetical.

- **Symmetric impls overlap.** `(Twice<A>, B)` plus `(A, Twice<B>)` is
  `E0119` at `(Twice<_>, Twice<_>)`. Key every rule on the **first** operand's shape.
- **A textbook rule can loop.** `gcd(|a − b| / 2, b)` type-checks and then asks for
  itself when `b` is the larger number. Keep the **smaller** operand and put the
  half-difference in the larger one's place.
- **Overflow is not a diagnosis.** `E0275` from trait recursion means the rule does not
  terminate, not that the limit is too low. Raising `recursion_limit` hides the bug;
  1024 pairs then compiled at the *default* limit once the rule was fixed.
- **`where N < 16` is not Rust.** `where` takes trait bounds. Const parameters take no
  predicates. A range bound is a witness type with one impl per value, or a structural
  `Below` on the tower (eleven impls for any power-of-two ceiling).
- **Values can be generic; type positions cannot.** `const COUNT = 2 * N::COUNT`
  compiles in a const initializer and a const fn body. `[u8; N::COUNT]`, a const generic
  argument, and an inline `const {}` capturing a generic do not.
- **`for` loops are not const.** Use `while` and array writes; `Vec` is unavailable.
- **Refusal is silent by absence.** A missing impl is a refusal, but the diagnostic is
  `E0277` naming the trait — write a `compile_fail` doctest so the refusal is a claim
  rather than an accident.

## Faith

A checker proves a *statement*, not that the statement is the one you meant. No system
certifies its own consistency, Lean included. So the model is trusted on purpose.

What that trust owes in return:

- 🔬 Audits that compare against an independent oracle (a `const fn` over `usize`).
- 🔒 `compile_fail` doctests for every refusal.
- 📝 Prose that says "hand-written model of arithmetic" rather than implying verified
  arithmetic.

A green build is evidence, not proof of intent. Ask what the test would have caught.

## Naming

- 🏷️ Claim by property: `SharesOnlyOne`, `DivisibleByEight`, `EightDividesOddSquareMinusOne`.
- ⚙️ Method by action: binary gcd, halving, peel-and-subtract.
- 📖 History in prose: "Stein's algorithm", "Euclid's remainder loop".
- 🚫 No eponyms in identifiers.

## When not to use

If no user code would ask for the feature, do not build it. Write the claim first; an
API with no claimant is a guess.
