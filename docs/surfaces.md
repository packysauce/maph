# Surfaces

The vocabulary, and where each piece lives.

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
| `crates/proofcarry/src/binary.rs` | whole numbers as types: parity by shape, addition, subtraction, multiplication, division, gcd, powers, bit counts, primality |
| `crates/proofcarry/src/sheet.rs` | the written form, and named refusals for anything it cannot carry |
| `crates/proofcarry/src/transcribe.rs` | written form in, example crates out; also makes the broken variants |
| `crates/proofcarry/src/breakit.rs` | builds the broken variants and reports what was killed |
| `crates/proofcarry/src/main.rs` | the `carry` command |
| `examples/<claim>/` | one proof per crate, depending on `proofcarry` and nothing else |

Lean is the proposer, Rust is the checker. Lean fills in the proof and writes
`lean/proofsheet.json`; everything downstream is Rust, including the thing under test.
For generated Rust receipts, `claims` is the trusted core, with no dependencies
and a crate-wide `#![forbid(unsafe_code)]`. The hand-written symbolic proof also
relies on the rule checker in `proof`. The typed proof relies on the semantics of
its `Evaluate` implementations, and its Lean rendering is separately checked by Lean.
