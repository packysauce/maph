//! What a claim *is*, independently of what it is about.
//!
//! The vocabulary of the system rather than of the mathematics: a statement and its refusal, a premise as a judgement,
//! a derivation you can look at, the registry that finds every one of them at link time, and the provenance that says
//! where a claim came from. A module in this domain should still make sense if every theorem were deleted.

#[cfg(feature = "std")]
pub mod answer;
pub mod check;
pub mod citation;
#[cfg(feature = "registry")]
pub mod claimgraph;
pub mod claims;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod declaration;
pub mod defined;
#[cfg(feature = "std")]
pub mod demo;
#[cfg(feature = "std")]
pub mod depgraph;
#[cfg(feature = "std")]
pub mod derive;
pub mod domain;
#[cfg(feature = "std")]
pub mod expr;
pub mod formula;
pub mod foundation;
#[cfg(feature = "std")]
pub mod fuzz;
#[cfg(feature = "std")]
pub mod mathfn;
pub mod oeis;
#[cfg(feature = "std")]
pub mod proof;
#[cfg(feature = "std")]
pub mod proof_graph;
pub mod provenance;
#[cfg(feature = "registry")]
pub mod registry;
#[cfg(feature = "std")]
pub mod render;
#[cfg(feature = "std")]
pub mod sheet;
pub mod specs;
#[cfg(feature = "std")]
pub mod spelling;
pub mod statement;
#[cfg(feature = "registry")]
pub mod subject;
#[cfg(feature = "std")]
pub mod tree;
#[cfg(feature = "std")]
pub mod typed;
