//! What it means for a node to **exist at a shape**.
//!
//! A transcendental cannot be defined by calling another transcendental: the call is a loop, and the loop does not
//! evaluate (E0080, stack frames). The relation it wanted to express is a *bound* — "sine at this turn is the
//! imaginary part of the exponential at this turn" is a statement about the shape, not a computation.
//!
//! So the definitions move into `where` clauses:
//!
//! ```text
//! pub const fn sine<...>(turn: Ratio<N, D>) -> SineAt<N, D>
//! where
//!     ExponentialAt<N, D>: Defined,
//! ```
//!
//! The bound says sine *cannot exist* at a shape where the exponential does not, and the compiler enforces it. Nothing
//! recurses at run time, and a missing definition is a type error rather than a stack overflow.
//!
//! # What the bound does not say
//!
//! `Defined` is a marker: it says the node is declared at these parameters, not that it holds a number. `ZetaAt` is
//! defined at every point of the plane and carries no value at any of them — which is why the *rules* are the content
//! and this trait is only the wiring.

/// A node exists at these parameters.
///
/// Implemented for a node's application type when the node is declared; used as a `where` bound wherever another node
/// is defined in terms of it.
pub trait Defined {}
