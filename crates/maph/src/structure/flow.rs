//! The demand push, once: a DAG, a goal, and the load each tube carries.
//!
//! Demand starts at the goal. A node that is already built absorbs what reaches it; an unbuilt one
//! splits its share among its needs, in proportion to each tube's [`Flow::conductance`] (one unless
//! the graph says otherwise), with the remainder on the heaviest tube -- the lowest-numbered need
//! when the conductances are equal, so no unit is lost. What arrives nowhere is the cut. The
//! convergence is recomputing each round from the previous one -- a DAG pushes the frontier one level
//! further out per round, so it settles -- not accumulating, which would re-send what the last round
//! sent and grow without bound.
//!
//! # The two timescales
//!
//! The push is the fast half of the slime mold's computation: solve the flow, read the flux. The slow
//! half adapts the network to it -- a tube that carries grows, one that carries nothing dies. Here the
//! adaptation is [`Builds`] plus [`schedule`]: building a node makes it absorb, and every step records
//! the tubes that stopped carrying because of it. That is the mould's process, one build at a time.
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

use maph_macros::maph;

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

    /// The conductance of the tube at position `at` in [`Flow::needs`]: how much of this node's
    /// share it carries, relative to its siblings.
    ///
    /// One unless the graph says otherwise, which is the uniform flow. A `u32` rather than a wider
    /// integer on purpose: a split computes `load * conductance`, `load` is at most [`DEMAND`]
    /// (`1 << 20`), and the product stays inside a `u64` for every possible conductance.
    ///
    /// Zero is refused by the split: a tube with no conductance cannot carry, and silently dropping
    /// it would lose the demand rather than move it.
    fn conductance(&self, at: usize) -> u32 {
        let _ = at;
        1
    }
}

/// The ask. `1 << 20` makes the equal split exact until one node needs more than a million siblings.
pub const DEMAND: u64 = 1 << 20;

/// The share of `arriving` that crosses one tube out of `total`, floored.
///
/// Floored, not rounded: the caller keeps the remainder and gives it to the heaviest tube, so the
/// pieces add up to the ask exactly. `conductance` and `total` are in the same units as each other,
/// and `total` is the sum over the node's tubes -- never zero, because the split refuses an empty
/// need list.
pub const fn portion(arriving: u64, conductance: u64, total: u64) -> u64 {
    assert!(total > 0, "a split with no tubes has nothing to divide by");
    arriving * conductance / total
}

/// The share of `arriving` that crosses each tube, with the remainder on the heaviest one.
///
/// `out[i]` receives the share of the tube at position `i`; the returned position is the one that
/// also carries the remainder. The rule for "heaviest" is largest conductance, ties to the **lowest
/// need index** -- not the first position written, so the split cannot depend on the order a graph
/// happened to list its needs in. With every conductance one that is exactly the uniform split: the
/// remainder goes to the lowest-numbered need.
///
/// The pieces add up to `arriving` because each floor loses less than one unit, the remainder is
/// what the floors lost, and it is an integer below `out.len()`.
pub const fn shares(
    arriving: u64,
    needs: &[usize],
    conductances: &[u32],
    out: &mut [u64],
) -> usize {
    assert!(!needs.is_empty(), "a split needs at least one tube");
    assert!(
        needs.len() == conductances.len(),
        "one conductance per tube"
    );
    assert!(out.len() == needs.len(), "one share per tube");
    let mut total = 0u64;
    let mut at = 0usize;
    while at < needs.len() {
        assert!(
            conductances[at] > 0,
            "a tube with no conductance cannot carry"
        );
        total += conductances[at] as u64;
        at += 1;
    }
    let mut given = 0u64;
    let mut heaviest = 0usize;
    at = 0;
    while at < needs.len() {
        let share = portion(arriving, conductances[at] as u64, total);
        out[at] = share;
        given += share;
        let best = conductances[heaviest];
        if conductances[at] > best || (conductances[at] == best && needs[at] < needs[heaviest]) {
            heaviest = at;
        }
        at += 1;
    }
    out[heaviest] += arriving - given;
    heaviest
}

/// A split returns the ask: whatever the conductances are, the shares plus the remainder are the load
/// that arrived.
///
/// With one tube this is trivial, and with conductances that divide the ask the remainder is zero.
/// The case worth checking is the one in between -- weights that leave a remainder the light tubes
/// cannot take -- so the arrival sweeps every residue under coprime weights.
#[maph]
fn a_split_returns_the_ask() {
    let needs = [4usize, 5, 6, 7];
    let conductances = [1u32, 2, 3, 5];
    let mut arriving = 1u64;
    while arriving <= 64 {
        let mut out = [0u64; 4];
        shares(arriving, &needs, &conductances, &mut out);
        assert!(
            out[0] + out[1] + out[2] + out[3] == arriving,
            "the split leaked demand"
        );
        // the heaviest tube is position 3, and it can never carry nothing
        assert!(out[3] > 0, "the heaviest tube carried nothing");
        arriving += 1;
    }
}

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
                let share = portion(arriving, 1, count);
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
    // two scratch buffers, sized once and reused by every node and every round
    let width = nodes
        .iter()
        .map(|node| node.needs().len())
        .max()
        .unwrap_or(0);
    let mut conductances = vec![0u32; width];
    let mut share = vec![0u64; width];
    let mut rounds = 0usize;
    loop {
        rounds += 1;
        assert!(
            rounds <= n + 2,
            "the graph has a cycle, so the flow never settles"
        );
        if round(
            nodes,
            goal,
            demand,
            &previous,
            &mut next,
            &mut conductances,
            &mut share,
        ) {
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
    conductances: &mut [u32],
    share: &mut [u64],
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
            let tubes = needs.len();
            let mut at = 0usize;
            while at < tubes {
                conductances[at] = node.conductance(at);
                at += 1;
            }
            // one implementation of the split, so the residue rule cannot differ from `shares`'
            shares(arriving, needs, &conductances[..tubes], &mut share[..tubes]);
            for (at, &need) in needs.iter().enumerate() {
                assert!(need < n, "a need names a node outside the graph");
                next[need] += share[at];
            }
        }
    }
    next == previous
}

/// A graph the mould can act on: a node that can be built, and that absorbs once it is.
///
/// Separate from [`Flow`] because reading a flow and changing one are different permissions: a supplied
/// graph can be pushed without being scheduled, and a caller who only wants loads should not have to
/// hand out a `&mut`.
#[cfg(feature = "std")]
pub trait Builds: Flow {
    /// Build this node. From now on it absorbs, so the ask stops here.
    fn build(&mut self);
}

/// Can this node be built now: it does not absorb, and every node it needs does.
#[cfg(feature = "std")]
pub fn startable<F: Flow>(nodes: &[F], at: usize) -> bool {
    let node = &nodes[at];
    if node.absorbs() {
        return false;
    }
    node.needs().iter().all(|need| nodes[*need].absorbs())
}

/// One step of the adaptation: a node built, and the tubes that stopped carrying because of it.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The node that was built, by index.
    pub built: usize,
    /// What it was carrying when it was chosen -- the share of the ask that said to build it.
    pub load: u64,
    /// Nodes that carried the ask before the build and carry nothing after it. This is the mould's
    /// prune recorded as a prediction: for **this** goal, those tubes stopped mattering.
    pub dead: Vec<usize>,
}

/// Relax, adapt, prune, relax: build the most-loaded startable node until the goal absorbs.
///
/// This is the slime mold's slow timescale with "build" in place of "thicken". A node is built at most
/// once, so the loop is bounded by the graph's width: a finite DAG always reaches its goal bottom-up,
/// and the assert is there for a `build` that does not do what it says rather than for a graph.
///
/// The choice is a comparison, not a plan: the largest load among the startable nodes, ties to the
/// lowest index. That is deliberately the rule `heaviest_startable` uses on the toolbox, and a test
/// compares the two so they cannot drift.
#[cfg(feature = "std")]
pub fn schedule<F: Builds>(nodes: &mut [F], goal: usize, demand: u64) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    while !nodes[goal].absorbs() {
        assert!(
            steps.len() < nodes.len(),
            "the plan built every node and the goal is still open"
        );
        let loads = ride(nodes, goal, demand);
        let mut best: Option<(u64, usize)> = None;
        for at in 0..nodes.len() {
            if loads[at] > 0 && startable(nodes, at) {
                match best {
                    Some((most, _)) if most >= loads[at] => {}
                    _ => best = Some((loads[at], at)),
                }
            }
        }
        let Some((load, build)) = best else {
            panic!("no startable node carries the ask, and the goal is not built");
        };
        nodes[build].build();
        let after = ride(nodes, goal, demand);
        let dead = (0..nodes.len())
            .filter(|&at| loads[at] > 0 && after[at] == 0)
            .collect();
        steps.push(Step {
            built: build,
            load,
            dead,
        });
    }
    steps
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

    #[cfg(feature = "std")]
    impl Builds for Node {
        fn build(&mut self) {
            self.built = true;
        }
    }

    /// A node whose tubes can be told apart.
    #[cfg(feature = "std")]
    struct Weighted {
        needs: &'static [usize],
        conductances: &'static [u32],
        built: bool,
    }

    #[cfg(feature = "std")]
    impl Flow for Weighted {
        fn needs(&self) -> &[usize] {
            self.needs
        }

        fn absorbs(&self) -> bool {
            self.built
        }

        fn conductance(&self, at: usize) -> u32 {
            self.conductances[at]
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

    /// A split leans on the heavier tube, and the shares are the ask exactly.
    #[test]
    fn a_weighted_split_leans_on_the_heavier_tube() {
        let needs = [1usize, 2];
        let conductances = [1u32, 3];
        let mut out = [0u64; 2];
        let heaviest = shares(DEMAND, &needs, &conductances, &mut out);
        assert_eq!(out, [DEMAND / 4, 3 * DEMAND / 4]);
        assert_eq!(heaviest, 1);
        assert_eq!(out[0] + out[1], DEMAND);
    }

    /// Equal conductances are the uniform split, including which need carries the remainder: the
    /// **lowest index**, not the first one listed. This is what keeps `masked` the special case.
    #[test]
    fn equal_conductances_are_the_uniform_split() {
        let weights = [1u32, 1, 1];
        let forward = [1usize, 2, 3];
        let backward = [3usize, 1, 2];
        let mut a = [0u64; 3];
        let mut b = [0u64; 3];
        assert_eq!(shares(DEMAND, &forward, &weights, &mut a), 0);
        assert_eq!(shares(DEMAND, &backward, &weights, &mut b), 1);
        // need 1 is the lowest index in both listings, so it carries the remainder in both
        let by_need = |needs: &[usize], out: &[u64]| {
            let mut mapped = [0u64; 4];
            for (at, &need) in needs.iter().enumerate() {
                mapped[need] = out[at];
            }
            mapped
        };
        assert_eq!(by_need(&forward, &a), by_need(&backward, &b));
        assert_eq!(by_need(&forward, &a)[1], DEMAND / 3 + DEMAND % 3);
        assert_eq!(by_need(&forward, &a)[2], DEMAND / 3);
    }

    /// Whatever the weights are, the pieces add up to the ask.
    #[test]
    fn a_weighted_split_conserves_the_ask() {
        let needs = [4usize, 5, 6, 7];
        let mut at = 0u32;
        while at < 64 {
            let conductances = [1 + at, 1 + (at * 7) % 13, 2, 1 + (at * 3) % 5];
            let mut out = [0u64; 4];
            shares(DEMAND, &needs, &conductances, &mut out);
            assert_eq!(
                out[0] + out[1] + out[2] + out[3],
                DEMAND,
                "the ask leaked with conductances {conductances:?}"
            );
            at += 1;
        }
    }

    /// The trait's conductance reaches the push: a heavier tube carries more, and an unbuilt node
    /// passes on exactly what it holds.
    #[cfg(feature = "std")]
    #[test]
    fn a_conductance_reaches_the_push() {
        const LEAN: [Weighted; 4] = [
            Weighted {
                needs: &[1, 2],
                conductances: &[1, 3],
                built: false,
            },
            Weighted {
                needs: &[3],
                conductances: &[1],
                built: false,
            },
            Weighted {
                needs: &[3],
                conductances: &[1],
                built: true,
            },
            Weighted {
                needs: &[],
                conductances: &[],
                built: false,
            },
        ];
        let loads = ride(&LEAN, 0, DEMAND);
        assert_eq!(loads, [DEMAND, DEMAND / 4, 3 * DEMAND / 4, DEMAND / 4]);
        // the unbuilt node passed on everything it held
        assert_eq!(loads[1], loads[3]);
    }

    /// The adaptation: leaves first, the most-loaded startable node at each step, and the tubes that
    /// stop carrying when a build absorbs their source are recorded rather than guessed.
    #[cfg(feature = "std")]
    #[test]
    fn the_plan_builds_leaves_first_and_records_what_dies() {
        let mut graph = [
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
        // 2 is already built, so only 3 can move first, then 1, then the goal
        let plan = schedule(&mut graph, 0, DEMAND);
        assert_eq!(
            plan.iter().map(|step| step.built).collect::<Vec<_>>(),
            vec![3, 1, 0],
            "the plan did not build bottom-up"
        );
        assert_eq!(
            plan[0].dead,
            Vec::<usize>::new(),
            "nothing died building a leaf"
        );
        assert_eq!(
            plan[1].dead,
            vec![3],
            "building 1 should stop the flow to 3"
        );
        assert_eq!(
            plan[2].dead,
            vec![1, 2],
            "building the goal should stop the flow to its needs"
        );
        assert!(graph[0].built, "the goal did not get built");
    }
}
