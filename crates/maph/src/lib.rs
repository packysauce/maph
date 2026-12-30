//! Proofs written in Lean, re-checked by the Rust compiler.
//!
//! A claim is a statement wanting a proof. A receipt is a Rust value that proves
//! one: the claim becomes a type, the proof becomes a value of that type, and the
//! claim is true exactly when the type is fillable.
//!
//! # Where things live
//!
//! - [`claims`] — the one-sitting core. The only part you have to trust, and it
//!   uses nothing outside the standard library.
//! - [`binary`] — whole numbers as types, for claims about every number.
//! - [`order`] — the type-level trichotomy, spoken to `core::cmp::Ordering`.
//!
//! The first three are the meat, and they compile with `--no-default-features`:
//! no `std`, no allocator, nothing to trust but `core`. Everything else is a
//! party mode.
//! - [`ledger`] — an argument as a DAG, with shared premises and named leaves.
//! - [`derive`] — a proof as a tree, printable as a tree or as a Lean term.
//! - [`proof`] — a symbolic proof checked at compile time or runtime.
//! - [`render`] — draw tree lines at compile time or at runtime.
//!
//! # Four ways to say "claim", and what each one is for
//!
//! | mechanism | input | what it produces |
//! |---|---|---|
//! | **`#[maph]`** | a `struct` or `enum` claim | the four impls a claim needs, and a registry entry |
//! | `impl Claim` by hand | a type | the claim itself — the compiler checks it |
//! | **`#[maph]` on a `fn`** | a predicate `fn` plus `fault(..)`s | `VARIANTS`, `Mirror`, `Mutation`: the callable twin a claim is *fuzzed* through |
//! | `maph_tactic::claim!` | a body returning `Answer` | a tactic-style claim: proved, refuted, or pending |
//! | `leaf_recorded!` / `leaf!` | a recorded formula, or a statement literal | a [`lean::Lean`] leaf: the kernel's view of a step |
//!
//! They are separate jobs, not separate spellings — but two of them used to be called "claim",
//! which cost a reader real time. The attribute is now `fuzzable`, because that is all it
//! is: the fuzz shape, with no view on whether anything is true.
//!
//! `#[maph]` came last and absorbed the first row. A claim is a type, and the type system needs
//! `Copy`, `Clone`, the private `Sealed` marker and `Claim` before it counts as one — four impls that were
//! identical for all 155 hand-written claims. Writing them by hand is not a judgement call, so it is not a
//! thing a reader should be asked to do. The attribute also submits the claim to the link-time registry,
//! which is what let `maph style` -- a textual scan for `impl Claim` -- be deleted: expanded code is
//! invisible to a grep, so the registration had to become a fact the compiler can see.
//! - [`sheet`] — the written form a proof is read into, and named refusals for
//!   anything it cannot carry.
//! - [`transcribe`] — written form in, example crates out.
//! - [`breakit`] — builds the deliberately false versions and reports what died.
//!
//! The `maph` binary drives them: `maph write`, `maph check`.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
//
// The lints that are wrong about this crate, each for a stated reason. Everything not listed here is
// kept, and the two that catch a check which *cannot fail* are denied in the `lint` gate.
//
// A constant assertion is how a claim is made here: `assert!(X::BITS == 0)` is a real gate that fails
// when the impl changes, so the lint that calls it vacuous is about ordinary code and not this one.
#![allow(clippy::assertions_on_constants)]
// The explicit spellings are the point. `n % d == 0` says what it checks; `is_multiple_of` is shorter
// and hides the arithmetic the module is about.
#![allow(
    clippy::manual_is_multiple_of,
    clippy::manual_checked_ops,
    clippy::manual_rem_euclid,
    clippy::manual_div_ceil
)]
// A marker type has one value, so a `Default` would be a second name for the same thing.
#![allow(clippy::new_without_default)]
// `fn ... -> ()` on a witness is deliberate: a claim hands over nothing to use, and the empty return
// keeps it from being mistaken for a computation.
#![allow(clippy::unused_unit)]
// `a >= b + 1` is how a strict comparison over unsigned numbers is written, and the simplification
// hides the strictness rather than clarifying it.
#![allow(clippy::int_plus_one)]
// the alloc's Vec/vec! for the no_std builds — the collections live in
// alloc, not core, and the no_std feature set still has the allocator.
#[cfg(not(feature = "std"))]
extern crate alloc;

// The domains, and the one place their names are listed.
//
// `number` closes, `structure` holds the carriers, `analysis` brackets, `geometry` refuses to evaluate, `logic` is what a claim
// is made of, and `pipeline` is what leaves the crate.
//
// Each domain re-exports its modules, so `crate::zeta` still resolves to `crate::analysis::zeta`. The files moved;
// no call site changed, because the path a caller writes is the one this block keeps.
pub mod analysis;
pub mod geometry;
#[cfg(feature = "std")]
pub mod gl;
pub mod ir;
pub mod logic;
pub mod number;
#[cfg(feature = "std")]
pub mod operators;
pub mod pipeline;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod rewrite;
pub mod rungs;
/// A decision search: a target, a certificate, and a census of why nodes died. Off unless the `search` feature is on,
/// because it is the one module that needs threads.
#[cfg(feature = "search")]
pub mod search;
pub mod statistics;
pub mod structure;

/// The registries as JSON, for every reader that is not a person reading a table.
#[cfg(all(feature = "std", feature = "registry"))]
pub mod query;

pub use analysis::*;
pub use geometry::*;
pub use logic::*;
pub use number::*;
pub use pipeline::*;
pub use statistics::*;
pub use structure::*;

// Two modules are named `link`: geometry's linking numbers and pipeline's U(1)
// link layer. Two glob exports make `maph::link` ambiguous, so the root name is
// pinned to geometry's (explicit beats glob); the field layer is `maph::pipeline::link`.
pub use geometry::link;

// The exact rational is arithmetic, so it lives in `number` and `analysis::lemniscate` re-exports it: the old
// path keeps working, and the layers gate no longer sees every fraction user reaching into analysis for it.
pub use number::frac::Frac;

extern crate self as maph;

/// Where `maph report` writes the generated page, relative to the repository root.
pub const REPORT_PATH_IN_DOCS: &str = "docs/report.html";

/// Where `maph codegen` writes the toolbox picture, relative to the repository root.
pub const TOOLBOX_MAP_IN_DOCS: &str = "docs/toolbox-graph.mmd";

/// Where `maph flow --html` writes its page, relative to the repository root.
///
/// Written rather than printed so the page can be opened by a browser tool: the bytes stay on disk and only the path
/// travels through the conversation.
pub const FLOW_PATH_IN_DOCS: &str = "docs/flow.html";
