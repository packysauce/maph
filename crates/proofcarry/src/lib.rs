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
//! - [`sheet`] — the written form a proof is read into, and named refusals for
//!   anything it cannot carry.
//! - [`transcribe`] — written form in, example crates out.
//! - [`breakit`] — builds the deliberately false versions and reports what died.
//!
//! The `carry` binary drives them: `carry write`, `carry check`.

#![forbid(unsafe_code)]

pub mod breakit;
pub mod claims;
pub mod sheet;
pub mod transcribe;
