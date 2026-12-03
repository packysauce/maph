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
//! - [`ledger`] — an argument as a DAG, with shared premises and named leaves.
//! - [`derive`] — a proof as a tree, printable as a tree or as a Lean term.
//! - [`proof`] — a symbolic proof checked at compile time or runtime.
//! - [`render`] — draw tree lines at compile time or at runtime.
//! - [`sheet`] — the written form a proof is read into, and named refusals for
//!   anything it cannot carry.
//! - [`transcribe`] — written form in, example crates out.
//! - [`breakit`] — builds the deliberately false versions and reports what died.
//!
//! The `carry` binary drives them: `carry write`, `carry check`.

#![forbid(unsafe_code)]

pub mod binary;
pub mod breakit;
pub mod claims;
pub mod derive;
pub mod ledger;
pub mod order;
pub mod proof;
pub mod render;
pub mod sheet;
pub mod transcribe;
pub mod typed;

extern crate self as proofcarry;
