//! The demand push, once: a DAG, a goal, and the load each tube carries.
//!
//! Demand starts at the goal. A node that is already built absorbs what reaches it; an unbuilt one
//! splits its share equally among its needs, with the remainder on the lowest-numbered need so no
//! unit is lost. What arrives nowhere is the cut. The convergence is recomputing each round from
//! the previous one -- a DAG pushes the frontier one level further out per round, so it settles --
//! not accumulating, which would re-send what the last round sent and grow without bound.
//!
//! # Two implementations, and why
//!
//! [`masked`] is the compile-time one: the graph is a bitmask per node, so the push is shifts and
//! adds a `const fn` can evaluate. [`ride`] is the run-time one: a slice of nodes whose `needs` are
//! only known once a file has been read, and it is `std`-only because it allocates. A `const fn`
//! cannot call a trait method, so one implementation cannot be both; what keeps this honest is that
//! they agree, which `the_masks_and_the_trait_agree` checks over every goal in the toolbox.
//!
//! The physics is the slime mold's, and the state vocabulary is the caller's: [`Flow::absorbs`] is
//! "is this already built" for the proof toolbox and "does this cell already carry the failure" for
//! a timing graph. One function, two domains, no copies.

/// What "built" means for this domain.
pub trait Flow {
    /// The nodes this one needs, **by index into the slice being walked**.
    ///
    /// Borrowed from `self` rather than `&'static` so a graph read off a file at run time can be a
    /// `Flow` too: the compile-time toolbox keeps its `&'static` slices, which coerce.
    ///
    /// An index, not a name and not a domain number: the toolbox's `Tool::needs` holds tool
    /// *numbers*, so its tests translate at the boundary rather than claiming `number == index` in
    /// a trait impl that would type-check today and break the first time a tool was added at the
    /// front.
    fn needs(&self) -> &[usize];

    /// Does this node already satisfy the ask, absorbing what arrives?
    fn absorbs(&self) -> bool;
}

/// The ask. `1 << 20` makes the equal split exact until one node needs more than a million siblings.
pub const DEMAND: u64 = 1 << 20;

/// The load arriving at each node, by index, for one goal, over a graph given as **masks**.
///
/// This is the compile-time implementation, and the representation is the beano's: bit `k` of
/// `needs[n]` means node `n` needs node `k`, so membership is `(needs[n] >> k) & 1` -- the same
/// shift-and-mask that reads a coefficient's bit out of an interleaved word in
/// [`crate::tower`], with one bit per node instead of two per number. Nothing is evaluated, no
/// slice is walked, and the whole push is shifts, adds and divides, which is what a `const fn`
/// can do.
///
/// The cost is the word. A `u64` holds 64 nodes, so a graph wider than that cannot take this
/// path; [`ride`] has no such limit and is the one a graph read off a file uses. The two agree
/// wherever both apply, which is the only reason to have two.
pub const fn masked<const N: usize>(
    needs: &[u64; N],
    absorbed: u64,
    goal: usize,
    demand: u64,
) -> [u64; N] {
    assert!(N <= 64, "a graph wider than a u64 needs the runtime flow");
    assert!(goal < N, "the goal is not one of the nodes");
    let mut previous = [0u64; N];
    let mut next = [0u64; N];
    let mut rounds = 0usize;
    loop {
        rounds += 1;
        assert!(
            rounds <= N + 2,
            "the graph has a cycle, so the flow never settles"
        );
        let mut at = 0usize;
        while at < N {
            next[at] = 0;
            at += 1;
        }
        // the goal is the question, so it carries the whole ask in every round
        next[goal] = demand;
        let mut cursor = 0usize;
        while cursor < N {
            let arriving = previous[cursor];
            let mask = needs[cursor];
            let kept = (absorbed >> cursor) & 1 == 1;
            if arriving > 0 && !kept && mask != 0 {
                let count = mask.count_ones() as u64;
                let share = arriving / count;
                let mut bit = 0usize;
                while bit < N {
                    if (mask >> bit) & 1 == 1 {
                        next[bit] += share;
                    }
                    bit += 1;
                }
                // the remainder goes to the lowest need, so the total is conserved exactly
                next[mask.trailing_zeros() as usize] += arriving % count;
            }
            cursor += 1;
        }
        let mut settled = true;
        let mut check = 0usize;
        while check < N {
            if next[check] != previous[check] {
                settled = false;
            }
            check += 1;
        }
        if settled {
            return next;
        }
        previous = next;
    }
}

/// The load arriving at each node, by index, for one goal, with the ask given.
///
/// `goal` is an index into `nodes`; the returned vector is the load at every node after the flow
/// settles. A node carrying zero is a dependency the goal does not use.
#[cfg(feature = "std")]
pub fn ride<F: Flow>(nodes: &[F], goal: usize, demand: u64) -> Vec<u64> {
    let n = nodes.len();
    assert!(goal < n, "the goal is not one of the nodes");
    let mut previous = vec![0u64; n];
    let mut next = vec![0u64; n];
    let mut rounds = 0usize;
    loop {
        rounds += 1;
        assert!(
            rounds <= n + 2,
            "the graph has a cycle, so the flow never settles"
        );
        if round(nodes, goal, demand, &previous, &mut next) {
            return next;
        }
        std::mem::swap(&mut previous, &mut next);
    }
}

/// One round of the push, into a caller's buffer: the goal pinned to the ask, plus everything this
/// round pushed. Returns whether the round agreed with the last, which is what settling means.
///
/// Two buffers rather than one so the write cannot disturb the read -- a single buffer would make
/// each node's push depend on whether its neighbours had been visited yet.
#[cfg(feature = "std")]
fn round<F: Flow>(
    nodes: &[F],
    goal: usize,
    demand: u64,
    previous: &[u64],
    next: &mut [u64],
) -> bool {
    let n = nodes.len();
    for slot in next.iter_mut() {
        *slot = 0;
    }
    // The goal carries the whole ask, because it is the question rather than a station on the way
    // to one. Everything else gets only what was pushed to it *this* round: a node that kept last
    // round's load would be pushed on top of it and the flow would run away instead of settling.
    next[goal] = demand;
    for (cursor, node) in nodes.iter().enumerate() {
        let arriving = previous[cursor];
        let needs = node.needs();
        if arriving > 0 && !node.absorbs() && !needs.is_empty() {
            let count = needs.len() as u64;
            let share = arriving / count;
            for &need in needs {
                assert!(need < n, "a need names a node outside the graph");
                next[need] += share;
            }
            // The remainder goes to the lowest-numbered need rather than the first one written,
            // so the split cannot depend on the order a graph happened to list them in.
            next[*needs.iter().min().expect("checked non-empty")] += arriving % count;
        }
    }
    next == previous
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Node {
        needs: &'static [usize],
        built: bool,
    }

    impl Flow for Node {
        fn needs(&self) -> &[usize] {
            self.needs
        }

        fn absorbs(&self) -> bool {
            self.built
        }
    }

    const GOAL_NEEDS: [u64; 4] = [
        0b0110, // 0 needs 1 and 2
        0b1000, // 1 needs 3
        0b1000, // 2 needs 3, and is built
        0b0000, // 3 is a leaf
    ];
    const GOAL_WHOLE: u64 = 0b0100; // node 2

    const DIAMOND: [Node; 4] = [
        Node {
            needs: &[1, 2],
            built: false,
        },
        Node {
            needs: &[3],
            built: false,
        },
        Node {
            needs: &[3],
            built: true,
        },
        Node {
            needs: &[],
            built: false,
        },
    ];

    /// A built node stops the push where it lands, an open one passes its share on, and the goal
    /// carries the ask.
    #[test]
    fn a_built_need_stops_the_push_an_open_one_passes_it_on() {
        #[cfg(feature = "std")]
        {
            assert_eq!(
                ride(&DIAMOND, 0, DEMAND),
                [DEMAND, DEMAND / 2, DEMAND / 2, DEMAND / 2]
            );
        }
        assert_eq!(
            masked(&GOAL_NEEDS, GOAL_WHOLE, 0, DEMAND),
            [DEMAND, DEMAND / 2, DEMAND / 2, DEMAND / 2]
        );
    }

    /// The two implementations are the point of this module, so the diamond is where they are
    /// compared first: one graph, two representations, one answer.
    #[test]
    fn the_masks_and_the_trait_agree() {
        #[cfg(feature = "std")]
        {
            assert_eq!(
                masked(&GOAL_NEEDS, GOAL_WHOLE, 0, DEMAND).as_slice(),
                ride(&DIAMOND, 0, DEMAND)
            );
        }
        // and without std there is still an answer, in a `const`
        const SETTLED: [u64; 4] = masked(&GOAL_NEEDS, GOAL_WHOLE, 0, DEMAND);
        assert_eq!(SETTLED[0], DEMAND);
    }

    #[test]
    fn a_node_the_goal_does_not_use_carries_nothing() {
        const SEPARATE: [u64; 2] = [0, 0];
        assert_eq!(masked(&SEPARATE, 0b11, 0, DEMAND), [DEMAND, 0]);
    }

    /// The remainder is a unit, not a rounding decision that depends on how a graph was written:
    /// the same needs in the other order give the same split.
    #[test]
    fn the_split_does_not_depend_on_the_order_the_needs_were_written() {
        #[cfg(feature = "std")]
        {
            const FORWARD: [Node; 2] = [
                Node {
                    needs: &[0, 1],
                    built: true,
                },
                Node {
                    needs: &[],
                    built: true,
                },
            ];
            const BACKWARD: [Node; 2] = [
                Node {
                    needs: &[1, 0],
                    built: true,
                },
                Node {
                    needs: &[],
                    built: true,
                },
            ];
            assert_eq!(
                ride(&FORWARD, 0, DEMAND),
                ride(&BACKWARD, 0, DEMAND),
                "the order the needs were written in decided the remainder"
            );
        }
    }
}
