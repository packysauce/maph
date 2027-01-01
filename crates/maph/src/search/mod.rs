//! A search that **says what it exhausted**, and why each node died.
//!
//! The crate can check a claim and sweep a bounded family of them, but until now it had no way to *find* something
//! at run time and hand back a receipt. `bounded N` is a compile-time sweep with no target; `fuzz` is a run-time
//! sweep with no target either. This module is the missing verb: a **decision**, a **certificate**, and a
//! **census of prunes**.
//!
//! # The three reports, and what each one owes
//!
//! | the search reports | what it owes the reader |
//! |---|---|
//! | [`Verdict::None`] | a [`Coverage`] sentence: which space was exhausted, in what order, and whether the count is labelled or up to isomorphism. A "none" without a coverage statement is a guess wearing a table |
//! | [`Verdict::Found`] | the object, plus a property the *next build* re-checks. The search that found it is evidence for nothing, which is the same rule the receipt ledger already follows |
//! | both | a [`Census`]: a count per named [`Prune`]. A prune with no name is a check that cannot fail |
//!
//! # Symmetry is not speed
//!
//! Pruning by isomorphism changes what "none" means -- *no graph*, or *no graph up to isomorphism* -- so it is part of
//! the statement, not an optimisation. This module's families are **labelled**: the enumeration visits every graph
//! on `Fin n`, in lex order over the edge decisions, and the coverage prints that. A canonical-form search would
//! print a different sentence, and the two counts differ by `|S_n| / |Aut|`.
//!
//! # The worked family
//!
//! [`four_cycles`] decides, for `n` vertices and a target `t`: *is there a four-cycle-free graph with at least `t`
//! edges?* It is the place the shape was worked out, and its certificate -- the 16-edge graph on 10 vertices with a
//! nonedge whose closure makes exactly one copy -- is re-checked at compile time by the claims next to it.
//!
//! The driver is split: the vocabulary below is general, and [`four_cycles`] owns the enumeration. A second family
//! moves the driver out of it; a first generalisation with one user would be a guess about what varies.

pub mod adm;
pub mod arrangement;
pub mod bell;
pub mod block;
pub mod census;
pub mod certificate;
pub mod chart;
pub mod clifford_action;
pub mod cyclo;
pub mod face_orbit;
pub mod facets;
pub mod four_cycles;
pub mod fourier_ring;
pub mod gale_dd;
pub mod gale_metal;
pub mod group;
pub mod integer_rows;
pub mod kernel;
pub mod mace;
pub mod mode_law;
pub mod norms;
pub mod orbit_dd;
pub mod orbit_masks;
pub mod orbits;
pub mod periodic;
pub mod pivot;
pub mod pivot_isa;
pub mod qft;
pub mod quotient;
pub mod spitter;
pub mod tapeworm;
pub mod ternary;
pub mod theorems;
pub mod wide;

use std::fmt;
use std::time::Duration;

/// Why a node of the search tree died.
///
/// Every prune is one of these, and the census counts them. A branch that stops for a reason not on this list is a
/// bug in the enumeration, not a new case: the exhaustive `match` in the driver is what makes that true.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prune {
    /// The partial graph already contains a forbidden copy; no completion can remove it.
    ContainsForbiddenCopy,
    /// Even taking every undecided edge cannot reach the target.
    CannotReachTarget,
}

impl fmt::Display for Prune {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Prune::ContainsForbiddenCopy => write!(f, "contains_four_cycle"),
            Prune::CannotReachTarget => write!(f, "cannot_reach_target"),
        }
    }
}

/// How many nodes died for each reason, and how many were leaves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Census {
    /// Nodes refused because a forbidden copy appeared.
    pub contains_forbidden_copy: u64,
    /// Nodes refused because the target became unreachable.
    pub cannot_reach_target: u64,
    /// Complete assignments reached (every edge decided), whatever they concluded.
    pub leaves: u64,
}

impl Census {
    /// Add another branch's census to this one.
    pub fn merge(&mut self, other: Census) {
        self.contains_forbidden_copy += other.contains_forbidden_copy;
        self.cannot_reach_target += other.cannot_reach_target;
        self.leaves += other.leaves;
    }

    /// One row per reason, in a fixed order, for a table.
    pub fn rows(&self) -> [(Prune, u64); 2] {
        [
            (Prune::ContainsForbiddenCopy, self.contains_forbidden_copy),
            (Prune::CannotReachTarget, self.cannot_reach_target),
        ]
    }
}

/// What space a verdict is about.
///
/// The sentence is the point. `None` means nothing without it, and the two sentences a labelled and an unlabelled
/// search print are different statements -- see the module doc.
#[derive(Debug, Clone, Copy)]
pub struct Coverage {
    /// The number of vertices.
    pub n: usize,
    /// The edge count the search was deciding.
    pub target: usize,
    /// True when every labelling was visited (the enumeration is over `Fin n`, not over isomorphism classes).
    pub labelled: bool,
}

impl Coverage {
    /// The sentence a `none` verdict carries.
    pub fn sentence(&self) -> String {
        if self.labelled {
            format!(
                "every labelled graph on {} vertices, edge decisions (i, j) in lex order, one branch per subset; \
                 a target of {} edge(s)",
                self.n, self.target
            )
        } else {
            format!(
                "every graph on {} vertices up to isomorphism, a target of {} edge(s)",
                self.n, self.target
            )
        }
    }
}

/// What the search concluded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// A witness meeting the target. The edges, in the order the enumeration used.
    Found(Vec<(usize, usize)>),
    /// Nothing in the covered space meets the target.
    None,
}

/// One search's whole answer: the verdict, what it covers, and how the tree died.
#[derive(Debug, Clone)]
pub struct Report {
    /// The answer.
    pub verdict: Verdict,
    /// The space it is about.
    pub coverage: Coverage,
    /// Nodes visited, counting the terminal entry of every recursion.
    pub nodes: u64,
    /// Why nodes died.
    pub census: Census,
    /// Wall time.
    pub elapsed: Duration,
    /// Threads that split the root.
    pub threads: usize,
}

impl Report {
    /// The degrees of a found witness, for a table that does not want to re-read the edges.
    pub fn degrees(&self) -> Option<Vec<usize>> {
        match &self.verdict {
            Verdict::Found(edges) => {
                let mut degrees = vec![0usize; self.coverage.n];
                for &(a, b) in edges {
                    degrees[a] += 1;
                    degrees[b] += 1;
                }
                Some(degrees)
            }
            Verdict::None => None,
        }
    }
}

/// A count over a space, with no target to meet.
///
/// The decision asks *is there one*; a survey asks *how many, and what do they look like*. It has no [`Verdict`],
/// because there is nothing to be right about -- only a space, a count, and a property the count is split by.
/// The coverage obligation is the same: the sentence says exactly which space was counted.
#[derive(Debug, Clone)]
pub struct Survey {
    /// The space that was counted.
    pub coverage: Coverage,
    /// How many graphs in it.
    pub graphs: u64,
    /// How many of them carry the property the survey was split by (for `four_cycles::survey_h1`: violate it).
    pub violating: u64,
    /// Wall time.
    pub elapsed: Duration,
    /// Threads that split the root.
    pub threads: usize,
}

impl Survey {
    /// The count on the other side of the split.
    pub fn satisfying(&self) -> u64 {
        self.graphs - self.violating
    }
}

impl Survey {
    /// The sentence a survey carries: which space was counted, and that it is the *four-cycle-free* part of it.
    ///
    /// A decision covers every graph and refuses the ones with a copy as it goes; a survey never visits those, so a
    /// sentence that said "every labelled graph" would overclaim the space.
    pub fn sentence(&self) -> String {
        format!(
            "every labelled four-cycle-free graph on {} vertices with exactly {} edge(s), counted by \
             enumeration over edge decisions in lex order",
            self.coverage.n, self.coverage.target
        )
    }
}
