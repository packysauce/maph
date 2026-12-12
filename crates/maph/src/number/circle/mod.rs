//! The circle as arithmetic, and the exponential that walks it: `turn`, `exp`, and the constant `pi`.
//!
//! These three were spread across two domains and each of them was the other's import: `analysis::symbol` needed
//! `geometry::turn`, `geometry::turn` needed `analysis::exp`, and `geometry` needed both. The layers gate counted
//! seventeen references on the `turn` edge alone — the largest single crossing in the crate — and the three modules
//! were one subject wearing three addresses:
//!
//! ```text
//!   turn   sin, cos, tan as relations; exact at the quarter turns
//!   exp    the exponential's marker, defined exactly where the circle is
//!   symbol pi, roots of unity, and the Rule a bound rests on
//! ```
//!
//! A quarter turn is `Ratio`, and every exact value here is a rational multiple of one, which is why the cluster
//! sits inside `number` rather than above it: what it needs is arithmetic, and what it gives is the *transcendental
//! names* that arithmetic can still answer exactly.
//!
//! `crate::turn::…` and `crate::exp::…` still resolve, through `pub use number::*` and the re-exports below.

pub mod exp;
pub mod symbol;
pub mod turn;

pub use exp::*;
pub use symbol::*;
pub use turn::*;
