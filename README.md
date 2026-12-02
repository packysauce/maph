# proofcarry

Proofs written in Lean, re-checked by the Rust compiler.

A claim is a statement wanting a proof. A **receipt** is a Rust value that proves
one: the claim becomes a type, the proof becomes a value of that type, and the
claim is true exactly when the type is **fillable** — when some value can be built
that has it. `False` is the claim with no makers, so no receipt for it can exist,
so the compiler refuses the build.

Two routes, because rustc already contains more than one checker:

| route | what it hands the claim to | cost |
| --- | --- | --- |
| `typing` | the typechecker, as a value of a type | free |
| `makers` | trait search, numbers built out of `Succ` | one solver step per unit |
| `count` | compile-time running, numbers carried in the type | one evaluation |

Same claim, different checkers. They must agree. Both routes read as
arithmetic — the makers route as `Sum<Two, Two>`, the count route as
`Count<{ 2 + 2 }>` — and the semantics behind each is inspectable: `Sum` is sugar
for a projection, and `CanAdd`'s two impls are the whole definition of addition.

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
| one-sitting core | the part you must trust, small enough to read in one go |

| where | job |
| --- | --- |
| `crates/proofcarry/src/claims.rs` | the one-sitting core: `False`, `True`, `And`, `Or`, `Same`, `Implies`, `Refutes`, numerals |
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
