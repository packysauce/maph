//! Out of the crate: the graph, the renderings, and the trip to Lean.
//!
//! Everything here reads the registries and produces something a reader or another tool consumes. Two of the files are
//! generated (`toolbox_generated`), and the rest exist because a fact that is only in the compiler is not yet a fact a
//! person can check.

#[cfg(all(feature = "std", feature = "registry"))]
pub mod body;
#[cfg(feature = "std")]
pub mod breakit;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod cells;
#[cfg(feature = "std")]
pub mod chamber;
#[cfg(feature = "std")]
pub mod donut;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod em;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod em3;
#[cfg(feature = "std")]
pub mod export;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod glyph;
pub mod graph;
pub mod handoff;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod heat;
#[cfg(feature = "std")]
pub mod lean;
#[cfg(feature = "std")]
pub mod lean_expr;
#[cfg(feature = "std")]
pub mod ledger;
#[cfg(feature = "std")]
pub mod link;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod lower;
#[cfg(feature = "std")]
pub mod nca;
#[cfg(feature = "std")]
pub mod nodegraph;
pub mod preview;
#[cfg(feature = "std")]
pub mod renorm;
pub mod stability;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod step;
pub mod toolbox;
pub mod tools;
#[cfg(feature = "std")]
pub mod transcribe;
#[cfg(feature = "std")]
pub mod universe;
#[cfg(all(feature = "std", feature = "registry"))]
pub mod work;
