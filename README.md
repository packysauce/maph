# proofcarry

Proofs written in Lean, re-checked by the Rust compiler.

A claim is a statement wanting a proof. A **receipt** is a Rust value that proves
one: the claim becomes a type, the proof becomes a value of that type, and the
claim is true exactly when the type is **fillable** — when some value can be built
that has it. `False` is the claim with no makers, so no receipt for it can exist,
so the compiler refuses the build.

Two routes, because rustc already contains more than one checker:

| route | what it hands the claim to |
| --- | --- |
| `typing` | the typechecker, as a value of a type |
| `numbers` | the compiler's own arithmetic, at compile time |

**Numbers are Rust's numbers.** There is no tower of successors here and no
attempt to re-derive arithmetic: `usize` is the ground, just as Lean stands on its
own arithmetic. What gets checked is whether Rust's compile-time evaluator agrees
with the claim, and a sum that would overflow is an error rather than a quiet wrap.

Every receipt is a `const fn`, so it can be used while compiling:

```rust
pub const fn two_plus_two() -> SameNumber<{ 2 + 2 }, 4> {
    SameNumber::refl()
}

pub const RECEIPT: SameNumber<{ 2 + 2 }, 4> = two_plus_two();
```

The claim is provable exactly when `SameNumber`'s two numbers turn out to be one
number. A wrong claim says so plainly: `expected 5, found 4`.

Receipts cannot use operators in their bodies, and that is a Rust boundary rather
than a choice: calling a trait method from a `const fn` is `E0015`, "cannot call
non-const operator in constant functions". `num_traits` has the same shape — good
vocabulary for generic numeric code, and no `const fn` anywhere. So the arithmetic
lives in the type, where the compiler evaluates it.

## The rule that makes it worth anything

A receipt that builds proves nothing on its own — the translation could be wrong
and still compile. So every receipt arrives with **broken variants** of itself,
and the build must *fail* on each one. A claim whose broken variants also build is
reported **toothless**, and that is a failure, not a pass.

Every receipt also arrives with a **control**: the receipt itself, which must
build. If the control fails, the whole run is declared worthless rather than
reported green.

## Surfaces

| name | what it is |
| --- | --- |
| claim | a statement wanting a proof |
| maker | one way to build a value of a claim |
| fillable / unfillable | whether any value can have that type |
| receipt | a value that proves a claim |
| proof sheet | the written form a proof is read into |
| assumption | something taken as true without proof |
| ledger | what each receipt stands on |
| toothless | a check that could not have failed |
| const fn | a receipt you can use while compiling |
| one-sitting core | the part you must trust, small enough to read in one go |

| where | job |
| --- | --- |
| `crates/proofcarry/src/claims.rs` | the one-sitting core: `False`, `True`, `And`, `Or`, `SameNumber`, `Implies`, `Refutes`, and the sealed `Claim` marker |
| `crates/proofcarry/src/sheet.rs` | the written form, and named refusals for anything it cannot carry |
| `crates/proofcarry/src/transcribe.rs` | written form in, example crates out; also makes the broken variants |
| `crates/proofcarry/src/breakit.rs` | builds the broken variants and reports what was killed |
| `crates/proofcarry/src/main.rs` | the `carry` command |
| `examples/<claim>/` | one proof per crate, depending on `proofcarry` and nothing else |

Lean is the proposer, Rust is the checker. Lean fills in the proof and writes
`proofsheet.json`; everything downstream is Rust, including the thing under test.
`claims` is the only part you have to trust, which is why it is a module with no
dependencies wearing a crate-wide `#![forbid(unsafe_code)]`.

## Running it

```sh
cargo run -p proofcarry -- all        # Lean writes the sheet, then build and break
cargo run -p proofcarry -- check      # transcribe, build the examples, break them
cargo run -p proofcarry -- breakit    # just the broken variants
cargo run -p proofcarry -- ledger     # what receipts stand on vs. what you accept
cargo test                            # the harness's own tests

cargo run -p two_plus_two             # look at a proof
cargo run -p and_symm
```

A proof is a crate in `examples/`. Each depends on `proofcarry` and nothing else,
and each route gets its own module inside it — so one proof, several checkers, side
by side. `carry` generates those crates and the workspace members list; add a claim
to `sources/claims.txt` and one appears.

`sources/claims.txt` says which claims get a receipt and by which route. A claim
with no line there is refused, not skipped.

Anything the transcriber cannot carry is refused **by name** and written to
[`docs/not-yet.md`](docs/not-yet.md) — a work list, not a wall.
