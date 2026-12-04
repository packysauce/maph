# 🏗️ the house style

One page, because the point is that a person can hold it.

## 🧱 a claim

A claim is a **unit struct named as a sentence**, and a `const fn witness()` that hands one over or panics.

```rust
pub struct TheProductIsTheThirdPlane;

impl TheProductIsTheThirdPlane {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self { /* assert the thing; return Self */ }
}
```

- the name is the sentence, so a reader can grep for what they believe.
- `witness` returns `Self`, so *having* one is the proof.
- it is `const`, so a bad claim fails the **build**, not a test run.
- it panics with a sentence, never a bare `assert!`.

## 📎 four impls and a doctest

Every claim carries exactly this furniture, in this order, at the bottom of the file:

```rust
impl Copy for <Claim> {}
impl Clone for <Claim> { fn clone(&self) -> Self { *self } }
impl crate::claims::sealed::Sealed for <Claim> {}
impl crate::claims::Claim for <Claim> {}
```

and a doctest that constructs it, so the claim is compiled and evaluated every time the docs are:

```rust
/// ```
/// use proofcarry::module::<Claim>;
///
/// let _ = <Claim>::witness();
/// ```
```

`carry all` runs `style`, which scans the source for a `witness` with no `impl Claim` and refuses. It reads
the same text a reader reads, so it cannot disagree with the page.

## 🔍 an assertion must be able to fail

This is the rule the rest hangs on: **a check that cannot fail is not a check.**

- `assert!(210 == 210)` is not a demonstration. Compare a computation against a *different* algorithm
  (`6 * 35` against 35 added six times), or against a value derived from the thing being checked.
- `assert!(a * b == b * a)` is not a demonstration either: commutative addition is the language, not
  the claim. Bind the two sides and check them, or check them against a second method.
- `clippy::eq_op` and `clippy::identity_op` are **denied** in the `lint` gate for exactly this, so the
  rule is a build failure and not a matter of taste.

## 📐 derive, do not type

If a table can be read off the thing it describes, read it off:

- a character table is produced by searching the residue classes, not written out;
- a node's refs are compared against the schema the derive produced, not trusted;
- an `impl` is an edge, and its existence is proved by the compiler rather than asserted in prose.

## 🗣️ prose belongs in prose

- `//!` at the top of a module: what the object is, why it matters, what it refuses.
- `docs/`: the argument, the citations, the ledger.
- **never** a `const` table of sentences. A sentence in a data structure cannot be checked and will drift.

## ✂️ arithmetic is written out

`n % d == 0`, not `is_multiple_of`; checked division written as written; `a >= b + 1` left alone.
The module is *about* the arithmetic, so the long spelling is the clear one. Those clippy lints are
allowed in `lib.rs`, each with its reason next to it.

## 🧊 what a module owes the crate

- registered in `lib.rs`, with `#[cfg(feature = "std")]` if it needs a runtime;
- a `tests/<module>.rs` with the witnesses in `const` position, so the claims are checked at compile
  time and the test file only exercises the helpers;
- a row in [`the-language.md`](the-language.md) for each claim worth stating in a sentence;
- a habit in [`insights.md`](insights.md) **only if the module taught something**, and the lesson
  written as "what was wrong first", not as a summary.

## 🚫 what is out of the style

- a claim whose `witness` returns `()`, or a `bool` a caller may ignore;
- a helper that takes `&mut self` in a `const fn` — the crate avoids them on purpose;
- a `compile_fail` doctest that does not say *which* refusal it expects;
- a dependency in the proof path. Rendering may have one, with the reasoning stated where it lives.

## 🧮 the numbers, measured

Run `cargo run --bin carry -- all` and read three lines from it:

```text
style: N claim(s) with a witness, every one registered
M node(s), K ref(s): L loop(s)
```

If `N` drops without a commit explaining why, a claim was deleted. If `L` rises, a proof grew a loop and
now owes a check.
