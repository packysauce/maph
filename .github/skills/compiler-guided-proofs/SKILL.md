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

1. ✍️ Write the claim as the user would write it. Do not stub the vocabulary —
   expect it **not** to compile.
2. 🧨 Compile. Read the errors as an ordered work list; they are the spec's
   shopping list.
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
  (528, 1024, and 997 pairs in the subtraction, gcd, and divmod sweeps).
- 🎯 Core keeps a targeted battery through the nasty cases: zero, `1 × 1`, borrow
  chains (`8 − 1`, `256 − 255`), and width boundaries.

## Blanks are types

When the vocabulary cannot reach the claim yet, do not delete the claim and do not
fake it. Represent the missing step as a named node with a status and a note saying
exactly what has to exist:

```rust
#[derive(ProofView)]
pub struct SquareRootErrorTerm {
    #[step] pub region: WiderZeroFreeRegion,
    #[detail] pub status: &'static str, // "blank"
    #[detail] pub note: &'static str,   // what has to exist next
}
```

- 🧷 The compiler still checks the *wiring*: every step consumes the previous type.
- 🕳️ The blank is a typed TODO with a position in the argument, not an absence.
- 🍃 Every leaf is one of three: **checked** (the tower proves it), **cited**
  (someone else did, with the source named), or **blank** (named, not yet known).
- ⚠️ Wiring is not entailment. `Node<Premise>` records that a premise was handed
  over; it does not check the conclusion follows. Say so in the docs.
- 🎯 Fill one and the compiler tells you what it unlocked.
- 🎨 `examples/generalized_riemann_hypothesis` is the worked example: a cited root,
  two wired steps, two blanks.

## When a premise feeds several steps

A typed chain cannot share a node: each nesting is a new type. When the argument
is a DAG, add a ledger — a mutable context with `node(kind, label)` and
`depends_on(node, premise)` — and build it in a `const fn` so capacity overruns
fail to compile.

- 🕸️ Ids let one premise feed several steps and one step take several premises.
- ⚠️ The ledger is untyped: it records that a premise was handed over, not that
  the conclusion follows. Keep the typed chain for the wiring guarantee and the
  ledger for sharing and rendering.
- 🎨 `ledger()` for a terminal, `mermaid()` for a viewer.
- 📏 Capacities are const generics; an argument that outgrows its ledger is a
  compile error, not a dropped edge.

## Sharp edges

These each cost real time; they are not hypothetical.

- **Symmetric impls overlap.** `(Twice<A>, B)` plus `(A, Twice<B>)` is
  `E0119` at `(Twice<_>, Twice<_>)`. Key every rule on the **first** operand's shape.
- **A textbook rule can loop.** `gcd(|a − b| / 2, b)` type-checks and then asks for
  itself when `b` is the larger number. Keep the **smaller** operand and put the
  half-difference in the larger one's place.
- **Overflow is not a diagnosis — in either direction.** `E0275` can mean the rule
  does not terminate *or* that a genuine search is deeper than the limit. Check
  termination first (a looping gcd rule overflowed 1024 pairs even at 4096), then
  measure depth (the primality search needs about √n and 65521 needs 4096). Raising
  the limit hides a loop; refusing to raise it blocks a search.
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

### Deliberate non-compilation

Faith also means knowingly writing code that will not compile and reading the error
as guidance. There are two forms, and they must not be confused:

- 🔍 **The probe draft** — the claim written before its vocabulary exists. It is
  *expected* to fail, it is deleted or fixed once the work lands, and its value is
  entirely in the error list. `examples/odd_square_mod_eight` first failed on one
  missing trait and one wrong `Times` shape, in that order.
- 🔒 **The `compile_fail` doctest** — a refusal that is *supposed* to stay failing
  forever. It is a claim about what the system will not accept.

The rules that keep the two honest:

- ✅ A probe only counts if the final claim compiles **unchanged**. If the claim moved
  while the API was built, the probe proved less than it looked like it did.
- ✅ A `compile_fail` doctest only counts if the diagnostic names the intended
  symbol. A failure for a missing import or a typo is not a refusal.
- 🚫 Never leave a probe in the tree. A draft that fails on purpose is a tool; a draft
  that fails on accident is a broken build.

## Naming

- 🏷️ Claim by property: `SharesOnlyOne`, `DivisibleByEight`, `EightDividesOddSquareMinusOne`.
- ⚙️ Method by action: binary gcd, halving, peel-and-subtract.
- 📖 History in prose: "Stein's algorithm", "Euclid's remainder loop".
- 🚫 No eponyms in identifiers.

## When not to use

If no user code would ask for the feature, do not build it. Write the claim first; an
API with no claimant is a guess.
