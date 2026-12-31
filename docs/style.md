# 🏗️ the house style

One page, because the point is that a person can hold it.

## 🧱 a claim

A claim is a **type or a zero-argument function**: the proposition, and the check that would refute it. `maph claims`
counts them, and `is_claim` is true for both.

```rust
#[maph]
fn the_odd_squares_are_one_mod_eight() {
    assert!(squared_mod_eight(3) == 1);
}
```

That is the form new work uses: the body **is** the statement, and `#[maph]` writes `const _: () = name();` under it,
so a build that succeeds has run the proof. The author writes no struct, no `witness`, no test.

### a verdict is a check, not a claim

The fourth shape is a function that **takes arguments and returns `bool`**. It registers with `is_claim: false`, and
the registry's word for it is a **verdict** — a callable twin of a proposition, fuzzed against its damaged siblings
rather than counted as a proposition:

```rust
#[maph(fault("only for positives", only_for_positives))]
pub fn divisibility_is_reflexive(value: usize) -> bool {
    value % value.max(1) == 0
}
```

- the body is the algorithm — the arithmetic, and nothing else;
- the label on a `fault` is a **noun**: "only for positives" is `Positive`, a type, and the sibling is the same
  rule narrowed to that domain;
- `#[maph]` writes everything else: `MATH_NAME`, `MATH_SAYS`, `VARIANTS`, the fuzz entry, the tactic mirror, and
  the test that sweeps the statement and kills every sibling.

The difference matters at the boundary, and the macro decides it on the **signature**, not on intent:

| you write | you get | `is_claim` |
| --- | --- | --- |
| `#[maph] fn name()` | a statement: `const _: () = name();`, a `#[test]`, a Lean mirror | `true` |
| `#[maph(fault(…))] fn name(x) -> bool` | a verdict: a registry row, damaged siblings, a fuzz target | `false` |
| `#[maph(model = true)] fn name(x) -> bool` | vocabulary: a row that is not a claim | `false` |
| `#[maph(plain = true)] fn name(x) -> bool` | nothing: a helper the graph sees, not the registry | — |
| `#[maph] fn name(a: f32, b: f32) -> f32` | a node kind: `ToNodeKind`, a checked row, the marker Blender builds | — |

The last row is the only one read from the **signature alone**: every parameter and the return are connectors, which
no claim, verdict, statement or function node is. Its name is the kind's name and its parameters are the sockets, so
the attribute carries no arguments; a unit struct with `inputs`/`outputs` writes the row instead, for a kind with no
body to derive from.

`plain = true` is the escape hatch, and it is load-bearing: a `bool`-returning helper without it registers as a
verdict **with an empty fault list**, which is a check with no way to be wrong. `maph shapes --skeleton verdict`
prints the shape with its `fault`, so copying the skeleton cannot land in that gap.

The language calls these three things a **noun** (the claim), a **verb** (how it is checked) and a **reason** (what
the receipt stands on); [`the-language.md`](the-language.md) is the page for that, and this section is only about
how a claim is spelled.

### A claim that varies by a shape, not a value

When the statement is about a *family* rather than a number, the shape is the signature and `#[maph]` reads it:

```rust
#[maph(tex = r"\sin", …)]
pub const fn sine<const N: usize, const D: usize>(turn: Ratio<N, D>) -> SineAt<N, D>
where
    ExponentialAt<N, D>: Defined,
{ … }
```

The node type, the argument list, the return type and the edges are all derived from the signature — a call in the
body is a dependency, and a `where` bound is a premise the compiler will not let a proof skip.

### The retired form

`pub struct TheProductIsTheThirdPlane;` + `impl { const fn witness() -> Self }` is what claims used to be. It is
still in the tree and still compiles, but it is not what new work uses: the struct is a **noun that means
nothing**, it has no body to be the statement, and its furniture (`Copy`, `Clone`, `Sealed`, `Claim`, a doctest)
is four lines of ceremony per claim that `#[maph]` can write instead.

Two of the attribute flags exist **only** because that form has no body, and both retire with it:

- `const_check = true` emits `const _: () = { let _ = TheX::witness(); };`, which is what makes a false claim fail
  the **build** rather than a test run. Without it an old-form claim is checked only where something calls
  `witness()` — and a *generic* claim cannot be called by the registry walker at all, because it has no parameter to
  instantiate. A statement gets this unconditionally: the macro writes `const _: () = name();` under every
  **zero-argument** `#[maph] fn`, so the flag is a no-op on the new form and is deleted as each claim moves. A
  verdict and a node cannot carry it — they take arguments, so there is nothing for a const to call — which is why
  "every `#[maph] fn`" would be the wrong way to say it.
- `needs = "..."` hand-writes edges a `const fn`'s `where` bounds already state.

Neither is a decision the author still makes. They are the struct form asking for what the function form cannot not
do, which is the test of a structural flag: if deleting it changes nothing on the new form, it was describing the
old one.

## 🔍 an assertion must be able to fail

This is the rule the rest hangs on: **a check that cannot fail is not a check.**

- `assert!(210 == 210)` is not a demonstration. Compare a computation against a *different* algorithm
  (`6 * 35` against 35 added six times), or against a value derived from the thing being checked.
- `assert!(a * b == b * a)` is not a demonstration either: commutative addition is the language, not
  the claim. Bind the two sides and check them, or check them against a second method.
- `clippy::eq_op` and `clippy::identity_op` are **denied** in the `lint` gate for exactly this, so the
  rule is a build failure and not a matter of taste.

### and the const is the check, not a cache of it

`const _: () = name();` is evaluated by the compiler. If that item is in the tree and the tree compiles, the body ran
on exactly the inputs written in it. It cannot be skipped, filtered by a test name, marked `#[ignore]`, or quietly not
collected — none of those are things the compiler offers.

A `#[test]` running the same body is the **weaker** copy: it works only if the harness reaches it.

So:

- **if the code compiles, it works.** That is the whole claim, and it is why the migration to `#[maph] fn` matters:
  the const is emitted by the macro under every body, so no claim can be registered without having been evaluated.
- **never move a check from compile time to run time**, and never prove one with a runtime measurement. Line coverage
  reports what a test run touched; the compiler reports what it *evaluated*. When a claim is a `const fn`, the second
  is total and the first is a percentage that `assert!(true)` satisfies.
- **a generic claim is no exception.** `WobbleLadder<20>` cannot be evaluated until something names the parameter, so
  the `const LADDER: WobbleLadder<20> = WobbleLadder::<20>::witness();` in the test file is doing the work — still a
  compile-time evaluation, not a test. That is why `const_check` was needed on the generic ones and is a no-op on a
  statement.
- **what is left for a test is the residue a const cannot express**: a different input, a bounded window, a failure
  that has to be observed rather than derived. Write those, and do not write a second copy of what the const already
  proves.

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
- a `compile_fail` doctest that does not say *which* refusal it expects;
- a dependency in the proof path. Rendering may have one, with the reasoning stated where it lives.

### what is *not* out of the style any more

This list is dated, and the date is rustc's, not mine. Two rules used to be here and the compiler outgrew them. Probed
on 1.100.1 rather than remembered:

| construct | verdict |
| --- | --- |
| `&mut self` (or `&mut` to a local) in a `const fn` | **allowed** — `const_mut_refs`, stable since 1.83 |
| floating-point arithmetic in a `const fn` | **allowed** — stable since 1.82 |
| `match` / `if let` in a `const fn` | allowed |
| indexing a slice in a `while` loop | allowed |
| a trait **method** call through a bound | refused — `E0015`, const trait impls are still unstable |
| `==` on arrays | refused — `PartialEq` is not a const trait |
| `?` on `Option` | refused — `Try` is not a const trait |
| calling through an `fn` pointer | refused |
| a closure call | refused |
| `for` loops, `Vec`, `Box` | refused |

So the rule to follow is the first four rows: those are available and worth using. What is still forbidden is *calling
a trait method*, which is why a fact that holds for every field is an **associated const** (`Algebra::DIMENSION`) or a
const generic (`Modulo<N>`) rather than a method on a bound.

**Check with a probe, not with memory.** A `const fn` limit written in a document is a fact about one rustc; put the
construct in a scratch file and let `rustc` answer. The two rows that moved had been stated as permanent in this file
for months.

## 🧮 the numbers, measured

Run `cargo run -p maph --bin maph -- all` and read three lines from it:

```text
style: N claim(s) with a witness, every one registered
M node(s), K ref(s): L loop(s)
```

If `N` drops without a commit explaining why, a claim was deleted. If `L` rises, a proof grew a loop and
now owes a check.
