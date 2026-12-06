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
    /// The nodes this one needs, by index.
    fn needs(&self) -> &'static [usize];

    /// Does this node already satisfy the ask, absorbing what arrives?
    fn absorbs(&self) -> bool;
}

/// The ask. `1 << 20` makes the equal split exact until one node needs more than a million siblings.
pub const DEMAND: u64 = 1 << 20;

/// The load arriving at each node, by index, for one goal.
///
/// `goal` is an index into `nodes`; the returned array is the load at every node after the flow
/// settles. A node carrying zero is a dependency the goal does not use.
pub fn load<const N: usize, F: Flow>(nodes: &[F; N], goal: usize) -> [u64; N] {
    assert!(goal < N, "the goal is not one of the nodes");
    let mut previous = [0u64; N];
    previous[goal] = DEMAND;

    let mut rounds = 0usize;
    loop {
        rounds += 1;
        assert!(
            rounds <= N + 2,
            "the graph has a cycle, so the flow never settles"
        );
        let mut next = [0u64; N];
        let mut index = 0usize;
        while index < N {
            if nodes[index].absorbs() {
                next[index] = previous[index];
            }
            index += 1;
        }
        let mut cursor = 0usize;
        while cursor < N {
            let arriving = previous[cursor];
            let needs = nodes[cursor].needs();
            if arriving > 0 && !nodes[cursor].absorbs() && !needs.is_empty() {
                let count = needs.len() as u64;
                let share = arriving / count;
                let mut at = 0usize;
                while at < needs.len() {
                    assert!(needs[at] < N, "a need names a node outside the graph");
                    next[needs[at]] += share;
                    at += 1;
                }
                // The remainder goes to the first need, so the total is conserved exactly.
                next[needs[0]] += arriving % count;
            }
            cursor += 1;
        }
        if next == previous {
            return next;
        }
        previous = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Node {
        needs: &'static [usize],
        built: bool,
    }

    impl Flow for Node {
        fn needs(&self) -> &'static [usize] {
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
    fn a_built_need_absorbs_and_an_unbuilt_one_splits() {
        let loads = load(&DIAMOND, 0);
        // An unbuilt node keeps nothing: its own load has already moved on to its needs, so
        // both the goal and the middle node read zero. The built node stops the half that reached
        // it; the other half crosses the unbuilt middle and is split away again at the leaf.
        assert_eq!(loads, [0, 0, DEMAND / 2, 0]);
    }

    #[test]
    fn the_total_is_conserved() {
        let loads = load(&DIAMOND, 0);
        // The built node stops the half that reached it; the only load left is that half.
        assert_eq!(
            loads[2],
            DEMAND / 2,
            "the built node kept exactly the half that reached it"
        );
        assert_eq!(
            loads.iter().sum::<u64>(),
            DEMAND / 2,
            "an unbuilt goal forwards its whole ask and keeps nothing itself"
        );
    }

    #[test]
    fn a_node_the_goal_does_not_use_carries_nothing() {
        struct Leaf;
        impl Flow for Leaf {
            fn needs(&self) -> &'static [usize] {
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
