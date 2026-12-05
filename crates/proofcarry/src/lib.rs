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
//! | **`#[math]`** | a `struct` or `enum` claim | the four impls a claim needs, and a registry entry |
//! | `impl Claim` by hand | a type | the claim itself — the compiler checks it |
//! | **`#[math]` on a `fn`** | a predicate `fn` plus `fault(..)`s | `VARIANTS`, `Mirror`, `Mutation`: the callable twin a claim is *fuzzed* through |
//! | `proofcarry_tactic::claim!` | a body returning `Answer` | a tactic-style claim: proved, refuted, or pending |
//! | `leaf_recorded!` / `leaf!` | a recorded formula, or a statement literal | a [`lean::Lean`] leaf: the kernel's view of a step |
//!
//! They are separate jobs, not separate spellings — but two of them used to be called "claim",
//! which cost a reader real time. The attribute is now `fuzzable`, because that is all it
//! is: the fuzz shape, with no view on whether anything is true.
//!
//! `#[math]` came last and absorbed the first row. A claim is a type, and the type system needs
//! `Copy`, `Clone`, the private `Sealed` marker and `Claim` before it counts as one — four impls that were
//! identical for all 155 hand-written claims. Writing them by hand is not a judgement call, so it is not a
//! thing a reader should be asked to do. The attribute also submits the claim to the link-time registry,
//! which is what let `carry style` -- a textual scan for `impl Claim` -- be deleted: expanded code is
//! invisible to a grep, so the registration had to become a fact the compiler can see.
//! - [`sheet`] — the written form a proof is read into, and named refusals for
//!   anything it cannot carry.
//! - [`transcribe`] — written form in, example crates out.
//! - [`breakit`] — builds the deliberately false versions and reports what died.
//!
//! The `carry` binary drives them: `carry write`, `carry check`.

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

pub mod algebra;
pub mod binary;
pub mod bound;
pub mod calculus;
pub mod camera;
pub mod character;
pub mod circulation;
pub mod citation;
// The claim graph is a view of the link-time registry, so it exists only when the registry does.
#[cfg(feature = "registry")]
pub mod claimgraph;
pub mod claims;
pub mod coins;
pub mod complex;
pub mod cone;
pub mod contour;
pub mod converge;
pub mod count;
pub mod cover;
pub mod defined;
pub mod divisors;
pub mod domain;
pub mod eighth;
pub mod error;
pub mod euler;
pub mod exp;
pub mod explicit;
pub mod family;
pub mod foundation;
pub mod fourier;
pub mod gamma;
pub mod gauss;
pub mod gaussian;
pub mod gon;
pub mod gradient;
pub mod gram;
pub mod graph;
pub mod handoff;
pub mod interval;
pub mod leibniz;
pub mod lemniscate;
pub mod limit;
pub mod linear;
pub mod log2;
pub mod logarithm;
pub mod lseries;
#[cfg(all(feature = "std", feature = "fuzz"))]
pub mod mathfn;
pub mod matrix;
pub mod moment;
pub mod monomial;
pub mod octonion;
pub mod order;
pub mod period;
pub mod phase;
pub mod physics;
pub mod planes;
pub mod poisson;
pub mod preview;
pub mod progression;
pub mod provenance;
pub mod quadratic;
pub mod quaternion;
pub mod radix;
pub mod rate;
pub mod ratio;
pub mod real;
pub mod region;
pub mod relog;
pub mod sentence;
mod specs;
pub mod spectrum;
pub mod sphere;
pub mod su3;
#[cfg(feature = "registry")]
pub mod subject;
pub mod toolbox;
pub mod tools;
pub mod tower;
pub mod turn;
pub mod wavelet;
pub mod wobble;
pub mod zero;
pub mod zeta;

// The party modes: files, strings, and the binary. Nothing here is trusted to
// decide whether a claim holds, so nothing here has to be small.
#[cfg(feature = "std")]
pub mod answer;
#[cfg(feature = "std")]
pub mod argument;
#[cfg(feature = "std")]
pub mod breakit;
#[cfg(feature = "std")]
pub mod demo;
#[cfg(feature = "std")]
pub mod derive;
#[cfg(feature = "std")]
pub mod export;
#[cfg(feature = "std")]
pub mod expr;
#[cfg(feature = "std")]
pub mod fuzz;
#[cfg(feature = "std")]
pub mod inert;
pub mod kronecker;
#[cfg(feature = "std")]
pub mod lean;
#[cfg(feature = "std")]
pub mod ledger;
#[cfg(feature = "std")]
pub mod nodegraph;
#[cfg(feature = "std")]
pub mod proof;
#[cfg(feature = "registry")]
pub mod registry;
#[cfg(feature = "std")]
pub mod render;
pub mod ring;
pub mod rotor;
pub mod seesaw;
pub mod sheaf;
#[cfg(feature = "std")]
pub mod sheet;
pub mod signed;
#[cfg(feature = "std")]
pub mod spelling;
pub mod statement;
pub mod stern;
pub mod sylvester;
pub mod symbol;
#[cfg(feature = "std")]
pub mod transcribe;
pub mod tube;
#[cfg(feature = "std")]
pub mod typed;
pub mod unitary;
pub mod units;

extern crate self as proofcarry;

/// Where `carry report` writes the generated page, relative to the repository root.
pub const REPORT_PATH_IN_DOCS: &str = "docs/report.html";

/// Where `carry codegen` writes the toolbox picture, relative to the repository root.
pub const TOOLBOX_MAP_IN_DOCS: &str = "docs/toolbox-graph.mmd";

/// Where `carry flow --html` writes its page, relative to the repository root.
///
/// Written rather than printed so the page can be opened by a browser tool: the bytes stay on disk and only the path
/// travels through the conversation.
pub const FLOW_PATH_IN_DOCS: &str = "docs/flow.html";
