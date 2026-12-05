---
name: const-limits
description: Use before declaring that something "cannot be const", before moving a check from compile time to run time, or when sizing a type-level buffer. What a const fn actually does on this toolchain, probed rather than remembered, plus the ceiling pattern that replaces a computed array length.
---

# const limits

**Probe, do not remember.** A `const fn` limit written in a document is a fact about one rustc. Two rules in
`docs/style.md` had been stated as permanent for months and had expired — `&mut` in a const fn (stable 1.83) and
float arithmetic (1.82).

Put the construct in a scratch crate and let `rustc` answer. Ten lines, one command, and it is a fact rather than a
recollection.

## try the call, then read what the refusal is *about*

**Write the function you want and let the compiler object.** Do not survey the API for what looks const-admissible
and design around the gap — that is how a fact about one method gets recorded as a fact about the arithmetic.

`E0015: cannot call non-const method 'f64::sqrt'` is not "a const fn cannot take a square root". It is "that
*method* has not been made const". The operations it is built from — `+`, `*`, `-`, `<`, a `while` loop — are all
allowed, so the root is writable and the refusal only says which spelling of it exists. The same reading applies to
every row of the refused table below: each one names a *call* that is unavailable, not an operation that is
impossible. `Ord::min` is not const, so write `if a < b { a } else { b }`; `PartialEq` on arrays is not const, so
compare the elements.

The habit this replaces is worse than an unnecessary ceiling: a rule invented from one error message reads exactly
like a measurement, and gets quoted back as one.

## measured on rustc 1.100.1

**Allowed, and look like they should not be:**

| construct | note |
| --- | --- |
| `&mut self` / `&mut` to a local in a `const fn` | `const_mut_refs`, stable 1.83 |
| floating-point arithmetic in a `const fn` | stable 1.82 |
| `match` and `if let` in a `const fn` | — |
| indexing a slice in a `while` loop | — |
| `while` loops with an index | the crate's house style; `for` is not allowed |
| **const generic defaults** | `struct Root<const Q: usize, const CEIL: usize = 512>` — `Root<8>` fills in, `Root<8,16>` overrides |

**Refused:**

| construct | error |
| --- | --- |
| a **trait method** call through a bound | `E0015`, const trait impls are unstable |
| `==` on arrays | `PartialEq` is not a const trait |
| `?` on `Option` | `Try` is not a const trait |
| calling through an `fn` pointer | "function pointer calls are not allowed in constant functions" |
| a closure call | "cannot call non-const closure" |
| `for` loops | `E0015`, plus the iterator's destructor |
| `Vec`, `Box` | non-const, and the destructor `E0493` |

The refused list is the reason the crate's shape is what it is. **A fact holding for every field has to be an
associated const (`Algebra::DIMENSION`) or a const generic (`Modulo<N>`), never a method on a bound** — a method
cannot be called from a `const fn`.

## sizing a buffer: the ceiling, not the computation

`[i64; D]` where `D` is a const parameter is legal. `[i64; D + 1]` is not — "generic parameters may not be used in
const operations". So an array whose length is *computed* from a parameter cannot exist on stable.

The answer is a **ceiling the type carries**:

```rust
pub trait Ceiling<const N: usize> { const CEIL: usize; }
impl Ceiling<96> for () { const CEIL: usize = 128; }   // phi(360) = 96

pub const fn cyclotomic<const N: usize>(q: usize) -> [i64; N] { … }
pub struct Root<const Q: usize, const CEIL: usize = DEFAULT_CEIL>;
```

Each impl names the number its buffer needs; the number is never computed in a type position. Bracket the degree by a
power of two and the `+ 1` never appears. This is the beano (`docs/beano-lineage.md`), and it is why `[i64; N]` works
where `[i64; phi(Q) + 1]` does not.

**A default makes it free.** With `const CEIL: usize = DEFAULT_CEIL` on the struct, every existing `Root<8>` keeps
working and a caller who knows better writes `Root<8, 16>` to narrow. Measured: 4096 bytes at the default ceiling,
128 at 16. This turned a refactor estimated at 208 call sites into one file.

## the const IS the check

`const _: () = name();` is evaluated by the compiler. If that item is in the tree and the tree compiles, the body ran
on exactly those inputs. It cannot be skipped, filtered by a test name, or `#[ignore]`d, because none of those exist
at compile time.

A `#[test]` over the same body is the weaker copy. Line coverage is weaker still — `assert!(true)` satisfies it. So:

- **if the code compiles, it works** — that is the whole claim;
- never move a check from compile time to run time;
- a generic claim is no exception: `const LADDER: WobbleLadder<20> = WobbleLadder::<20>::witness();` is still a
  compile-time evaluation, which is why the old `const_check` flag existed for generic claims and is a no-op on a
  statement;
- a `#[test]` is for what a const cannot show — a refusal, a second input, a bounded window.

## sharp edges

- **A `#[test]` may not have non-lifetime generic parameters.** So a sentence about *every* `T` cannot be the test;
  it is a `pub const fn name<T: Premise>()` and the test is one instance.
- **A const panic is a build failure.** `E0080` with the author's own message is the same class of event as a type
  error — do not treat it as a runtime concern just because the body looks like code.
- **Const-eval takes time.** `cyclotomic(360)` divides `x^360 - 1` by 24 cyclotomic polynomials and costs ~25s of the
  gate. When a const loop is slow, that is why.
- **Const generics instantiate eagerly.** An `if N <= MAX` inside a generic body does not prevent `Root<360>` from
  being built; both arms are type-checked and instantiated. Guard with a bound or a ceiling, not a runtime branch.
