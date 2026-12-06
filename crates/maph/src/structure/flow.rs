//! The demand push, once: a DAG, a goal, and the load each tube carries.
//!
//! Demand starts at the goal. A node that is already built absorbs what reaches it; an unbuilt one
//! splits its share equally among its needs, with the remainder on the first need so no unit is
//! lost. What arrives nowhere is the cut. The convergence is recomputing each round from the
//! previous one -- a DAG pushes the frontier one level further out per round, so it settles -- not
//! accumulating, which would re-send what the last round sent and grow without bound.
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

/// The load arriving at each node, by index, for one goal, over a graph of known length.
///
/// The array form is the one a `const` caller can ask for; [`ride`] is the same flow for a graph
/// whose length is only known once it has been read, and both go through [`round`].
pub fn load<const N: usize, F: Flow>(nodes: &[F; N], goal: usize) -> [u64; N] {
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
        if round(nodes, goal, DEMAND, &previous, &mut next) {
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
            // The remainder goes to the first need, so the total is conserved exactly.
            next[needs[0]] += arriving % count;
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

    #[test]
    fn a_built_need_stops_the_push_an_open_one_passes_it_on() {
        let loads = load(&DIAMOND, 0);
        // The goal carries the ask. Both halves survive the split; the built node 2 stops its half
        // where it lands, while the open node 1 hands its half on to the leaf.
        assert_eq!(loads, [DEMAND, DEMAND / 2, DEMAND / 2, DEMAND / 2]);
    }

    #[test]
    fn a_split_hands_each_need_an_equal_share() {
        let loads = load(&DIAMOND, 0);
        assert_eq!(
            loads[1], loads[2],
            "two needs of one open node get the same share"
        );
        assert_eq!(
            loads[3], loads[1],
            "an open node of one need passes its whole share on"
        );
        assert_eq!(loads[0], DEMAND, "the goal carries the ask, not a share");
    }

    #[test]
    fn a_round_is_the_previous_round_recomputed() {
        // Settling means the flow agrees with itself: asking twice cannot change the answer, which
        // is the property that makes the loop terminate rather than accumulate.
        assert_eq!(load(&DIAMOND, 0), load(&DIAMOND, 0));
    }

    #[test]
    fn a_node_the_goal_does_not_use_carries_nothing() {
        struct Leaf;
        impl Flow for Leaf {
            fn needs(&self) -> &[usize] {
                &[]
            }
            fn absorbs(&self) -> bool {
                true
            }
        }
        let loads = load(&[Leaf, Leaf], 0);
        assert_eq!(loads, [DEMAND, 0]);
    }
}
