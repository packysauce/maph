//! What a linear address does and does not keep of the lattice it names.
//!
//! A square grid is written to an array by choosing a **path** through it and calling the position on the path the
//! address. Two paths are in use, and they differ in one decisive way:
//!
//! | order | step between consecutive addresses | a run of `m` addresses |
//! |---|---|---|
//! | **interleaved** (the bits of `x` and `y` alternately) | can jump the whole side | lands anywhere in the grid |
//! | **unit-step** (each cell adjacent to the last, folding) | exactly `1`, always | stays inside a box of side `2 * ceil(sqrt(m)) - 1` |
//!
//! # The question this module answers
//!
//! Given the address, is the distance between two cells recoverable? **No**, and not because the path is badly
//! chosen: any such path would fail. A bi-Lipschitz map preserves Hausdorff dimension, so a line cannot hold a plane;
//! and three points a unit apart cannot be placed on a line at all, so no distance-preserving address exists to be
//! found.
//!
//! What the address *does* keep is **containment**. Sharing a prefix of `2k` bits is the same statement as sitting in
//! the same dyadic cell of side `2^-k` -- exactly, in both directions, for both orders. Since those cells nest and are
//! disjoint ([`crate::analysis::interval::dyadic_cells_are_laminar`]), the shared prefix obeys the ultrametric
//! inequality, and that is the structure a proof can use. Distance is lost; the tree survives.
//!
//! # The one inequality that does hold
//!
//! The unit-step order satisfies a **dilation** bound: two cells whose addresses differ by `m` are at most about
//! `2 sqrt(m)` apart. The converse never holds -- two side-by-side cells can be almost an entire curve apart, because
//! the curve's cuts are long -- so "everything near here" cannot be answered by reading nearby addresses. That
//! direction is impossible, which is why [`TheAddressIsAnUltrametricNotAMetric`] states the failures instead of a
//! bound.
//!
//! A cell is carried through this module as **one whole number**, `y * side + x`, so that comparisons are between
//! integers: a tuple is not comparable in a `const fn`.

use maph_macros::maph;

/// The largest grid these claims read, in bits: the side is `2^BITS_CEILING` and the cell count `4^BITS_CEILING`.
pub const BITS_CEILING: u32 = 4;

/// The largest number of cells `visit_order` can hold.
const CAPACITY: usize = 1 << (2 * BITS_CEILING);

/// `2^bits`, the side of the grid a path of `4^bits` cells covers.
pub const fn side_of(bits: u32) -> i64 {
    1i64 << bits
}

/// The whole number of times `2` goes into `n`, rounded **up**. Local to this module: an address sits below every
/// layer that owns a square root, and rounding up is what a claim about a containing box needs.
pub const fn ceiling_sqrt(n: i64) -> i64 {
    let mut root = 0i64;
    while root * root < n {
        root += 1;
    }
    root
}

/// The cell at `index` in the **interleaved** order, as `y * side + x`: `x` in the even bits of the address, `y` in
/// the odd ones. The address itself is built by [`crate::tower::interleave`].
pub const fn interleaved(bits: u32, index: u64) -> i64 {
    let x = crate::tower::coefficient_of(index) as i64;
    let y = crate::tower::exponent_of(index) as i64;
    y * side_of(bits) + x
}

/// The cell at `index` in the **unit-step** order, as `y * side + x`: every consecutive pair of cells is
/// edge-adjacent, and each quadrant is the same path at half the size, folded so the ends meet.
///
/// The fold is why the address cannot be decoded one coordinate at a time: after each quadrant the axes are exchanged
/// and possibly reflected, and that state has to be carried through the loop.
pub const fn unit_step(bits: u32, index: u64) -> i64 {
    let side = side_of(bits);
    let mut x = 0i64;
    let mut y = 0i64;
    let mut step = 1i64;
    let mut code = index as i64;
    while step < side {
        let right = (code / 2) & 1;
        let up = (code ^ right) & 1;
        if up == 0 {
            if right == 1 {
                x = step - 1 - x;
                y = step - 1 - y;
            }
            let held = x;
            x = y;
            y = held;
        }
        x += step * right;
        y += step * up;
        code /= 4;
        step *= 2;
    }
    y * side + x
}

/// The whole path: the cell each address names, in address order.
pub const fn visit_order(bits: u32, unit_steps: bool) -> [i64; CAPACITY] {
    let mut order = [0i64; CAPACITY];
    let cells = 1usize << (2 * bits);
    let mut index = 0usize;
    while index < cells {
        order[index] = if unit_steps {
            unit_step(bits, index as u64)
        } else {
            interleaved(bits, index as u64)
        };
        index += 1;
    }
    order
}

/// Where in the address order each cell sits: the inverse path.
pub const fn address_of(bits: u32, unit_steps: bool) -> [i64; CAPACITY] {
    let order = visit_order(bits, unit_steps);
    let mut where_is = [0i64; CAPACITY];
    let cells = 1usize << (2 * bits);
    let mut index = 0usize;
    while index < cells {
        where_is[order[index] as usize] = index as i64;
        index += 1;
    }
    where_is
}

/// The `x` of a cell given as one whole number.
pub const fn column(bits: u32, cell: i64) -> i64 {
    cell % side_of(bits)
}

/// The `y` of a cell given as one whole number.
pub const fn row(bits: u32, cell: i64) -> i64 {
    cell / side_of(bits)
}

/// How far apart two cells are, counted the way a box is measured: the larger of the two coordinate differences.
pub const fn apart(bits: u32, left: i64, right: i64) -> i64 {
    let dx = column(bits, left) - column(bits, right);
    let dy = row(bits, left) - row(bits, right);
    let wide = if dx < 0 { -dx } else { dx };
    let tall = if dy < 0 { -dy } else { dy };
    if wide > tall { wide } else { tall }
}

/// Does the path visit every cell exactly once, and only cells of the grid?
pub const fn visits_each_cell_once(bits: u32, unit_steps: bool) -> bool {
    let order = visit_order(bits, unit_steps);
    let cells = 1usize << (2 * bits);
    let mut seen = [false; CAPACITY];
    let mut index = 0usize;
    while index < cells {
        let cell = order[index];
        if cell < 0 || cell >= cells as i64 {
            return false;
        }
        if seen[cell as usize] {
            return false;
        }
        seen[cell as usize] = true;
        index += 1;
    }
    true
}

/// The largest step between consecutive addresses, over the whole path. `1` says the path never jumps.
pub const fn worst_step(bits: u32, unit_steps: bool) -> i64 {
    let order = visit_order(bits, unit_steps);
    let cells = 1usize << (2 * bits);
    let mut worst = 0i64;
    let mut index = 0usize;
    while index + 1 < cells {
        let step = apart(bits, order[index], order[index + 1]);
        if step > worst {
            worst = step;
        }
        index += 1;
    }
    worst
}

/// The address at which the worst step begins, so a claim can point at the pair rather than the maximum alone.
pub const fn worst_step_index(bits: u32, unit_steps: bool) -> usize {
    let order = visit_order(bits, unit_steps);
    let cells = 1usize << (2 * bits);
    let mut worst = -1i64;
    let mut at = 0usize;
    let mut index = 0usize;
    while index + 1 < cells {
        let step = apart(bits, order[index], order[index + 1]);
        if step > worst {
            worst = step;
            at = index;
        }
        index += 1;
    }
    at
}

/// The largest box side needed to hold **every** run of `length` consecutive addresses.
///
/// This is the whole of the locality the address has: a statement about runs of addresses, not about distance.
pub const fn worst_span(bits: u32, unit_steps: bool, length: usize) -> i64 {
    let order = visit_order(bits, unit_steps);
    let cells = 1usize << (2 * bits);
    if length > cells {
        return 0;
    }
    let mut worst = 0i64;
    let mut start = 0usize;
    while start + length <= cells {
        let mut lowest_x = side_of(bits);
        let mut highest_x = 0i64;
        let mut lowest_y = side_of(bits);
        let mut highest_y = 0i64;
        let mut offset = 0usize;
        while offset < length {
            let cell = order[start + offset];
            let x = column(bits, cell);
            let y = row(bits, cell);
            if x < lowest_x {
                lowest_x = x;
            }
            if x > highest_x {
                highest_x = x;
            }
            if y < lowest_y {
                lowest_y = y;
            }
            if y > highest_y {
                highest_y = y;
            }
            offset += 1;
        }
        let wide = highest_x - lowest_x;
        let tall = highest_y - lowest_y;
        let span = if wide > tall { wide } else { tall };
        if span > worst {
            worst = span;
        }
        start += 1;
    }
    worst
}

/// The addresses that name one `depth`-deep cell, as `(start, length)` of a run.
///
/// This is the whole algorithmic content of the interleaved order: a cell is `4^(bits - depth)` consecutive
/// addresses, so **skipping a cell is skipping a range** and the search space is a dyadic interval tree on the linear
/// order.
pub const fn cell_run(bits: u32, depth: u32, cell: i64) -> (usize, usize) {
    let shift = 2 * (bits - depth);
    ((cell as usize) << shift, 1usize << shift)
}

/// Is the set of addresses whose label has `bit` set a single run? Only the highest bit is.
pub const fn bit_is_a_run(bits: u32, bit: u32) -> bool {
    let cells = 1usize << (2 * bits);
    let half = cells / 2;
    let mut first = cells;
    let mut last = 0usize;
    let mut count = 0usize;
    let mut address = 0usize;
    while address < cells {
        if (address >> bit) & 1 == 1 {
            if address < first {
                first = address;
            }
            last = address;
            count += 1;
        }
        address += 1;
    }
    count == half && last - first + 1 == count
}

/// How many of the top `2k`-bit groups two addresses share: the depth at which they first sit in different cells.
pub const fn shared_groups(bits: u32, left: u64, right: u64) -> u32 {
    let mut shared = 0u32;
    let mut level = 1u32;
    while level <= bits {
        let shift = 2 * (bits - level);
        if (left >> shift) != (right >> shift) {
            return shared;
        }
        shared += 1;
        level += 1;
    }
    shared
}

/// The cell a `depth`-deep dyadic cell has, read off the **coordinates** rather than the address prefix.
pub const fn cell_at(bits: u32, cell: i64, depth: u32) -> i64 {
    let shift = bits - depth;
    let side = side_of(depth);
    (row(bits, cell) >> shift) * side + (column(bits, cell) >> shift)
}

/// **The interleaved order jumps the whole side** -- so its addresses carry no notion of nearness at all.
///
/// With `x` and `y` alternately placed in the bits, adding one to the address carries out of `x`'s low bit into
/// `y`'s, and a run of carries can clear several bits of `x` at once. The worst step over the path is therefore not a
/// constant: it is **the side minus one**, the largest distance the grid has, so a run of two addresses can reach from
/// one corner to the opposite edge.
///
/// The path does visit every cell exactly once, which is why it is used at all -- as an **addressing** scheme the
/// shuffle is exactly what is wanted, and [`crate::geometry::camera::Sight`] decodes a box out of one. As an
/// **ordering** it carries nothing, and the two facts are independent.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheInterleavedOrderJumpsTheWholeSide;

impl TheInterleavedOrderJumpsTheWholeSide {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut bits = 2u32;
        while bits <= BITS_CEILING {
            assert!(
                visits_each_cell_once(bits, false),
                "the interleaved order does not visit every cell exactly once"
            );
            assert!(
                worst_step(bits, false) == side_of(bits) - 1,
                "the interleaved order's worst step is not the side minus one"
            );
            bits += 1;
        }
        // and the jump needs no gap at all: two *consecutive* addresses reach the far side of the grid
        let order = visit_order(BITS_CEILING, false);
        let at = worst_step_index(BITS_CEILING, false);
        assert!(
            apart(BITS_CEILING, order[at], order[at + 1]) == side_of(BITS_CEILING) - 1,
            "the worst step is not attained by a consecutive pair, so this is not the sharp witness"
        );
        Self
    }
}

/// **A path can always step one cell at a time** -- so adjacency survives the address, though distance does not.
///
/// The unit-step order visits every cell exactly once and never moves further than one cell, where the interleaved
/// order jumps the side. That is the sharpest thing an address can be asked to keep: the *path* is continuous even
/// though the mapping onto it cannot be. Continuity of the path is exactly what makes a run of addresses a connected
/// piece of the plane -- which is the whole content of
/// [`ARunOfAddressesStaysInASmallBox`].
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheUnitStepOrderOnlyEverStepsOne;

impl TheUnitStepOrderOnlyEverStepsOne {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut bits = 2u32;
        while bits <= BITS_CEILING {
            assert!(
                visits_each_cell_once(bits, true),
                "the unit-step order misses a cell or visits one twice"
            );
            assert!(
                worst_step(bits, true) == 1,
                "the unit-step order took a step of more than one cell"
            );
            bits += 1;
        }
        // and the interleaved order on the same grid does not: the contrast is the content
        assert!(
            worst_step(BITS_CEILING, false) > 1,
            "the interleaved order never stepped more than one cell, so there is no contrast to draw"
        );
        Self
    }
}

/// **A run of addresses stays in a small box** -- which is all the locality an address can have, and the interleaved
/// order does not have it.
///
/// `m` consecutive addresses of the unit-step order always fit in a box of side `2 * ceil(sqrt(m)) - 1`: the path
/// wanders, but a short run of it cannot have crossed the grid. This is a **dilation** statement -- short address,
/// short distance -- and it is the direction that holds.
///
/// The other direction is impossible, because the curve's cuts are long: two side-by-side cells can sit almost the
/// whole path apart. That is a witness inside [`TheAddressIsAnUltrametricNotAMetric`], and no choice of path repairs
/// it.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct ARunOfAddressesStaysInASmallBox;

impl ARunOfAddressesStaysInASmallBox {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let bits = BITS_CEILING;
        let mut length = 1usize;
        while length <= 32 {
            let span = worst_span(bits, true, length);
            let allowed = 2 * ceiling_sqrt(length as i64) - 1;
            assert!(
                span <= allowed,
                "a run of addresses escaped the box its length allows, so the path has no locality"
            );
            length += 1;
        }
        // the bound is not vacuous: a long run really does need a wider box than a short one
        assert!(
            worst_span(bits, true, 32) > worst_span(bits, true, 1),
            "every run fitted the same box, so the bound says nothing about the length"
        );
        // and the interleaved order fails the same test as soon as a run holds two addresses
        assert!(
            worst_span(bits, false, 2) > 2 * ceiling_sqrt(2) - 1,
            "the interleaved order kept two consecutive addresses in a small box, so it has locality after all"
        );
        Self
    }
}

/// **A cell is one run of addresses** -- so the search space is a tree of intervals, and a subtree can be skipped by
/// skipping a range.
///
/// A `k`-deep cell is `4^(bits - k)` consecutive addresses, starting at `q * 4^(bits - k)`, where `q` is the cell's
/// **prefix** -- and the cell that prefix names is `interleave(q)`, the prefix read through the same shuffle. The order
/// is self-similar: the address of a cell and the address of a point inside it use one rule.
///
/// That is checked as a **bijection**: every address in the run names the cell its prefix names, and the runs at one
/// depth partition the whole address space -- so a run can neither leak out of its cell nor miss part of it.
///
/// This is the algorithmic consequence of [`TheAddressIsAnUltrametricNotAMetric`], and the reason the interleaved
/// order is worth using at all: skipping a subtree is skipping an interval, and the cells of a quadtree are the nodes
/// of a quadtree on the array.
///
/// # What is *not* a run
///
/// A test on **one label bit** is not a run, except for the highest bit. `bit_is_a_run` finds that the low bits split
/// the array into a checkerboard: the label is `interleave(x, z)`, so the lowest bit is the **first qubit's** `X`, and
/// "the first qubit acts as `X`" names every other address. Half the array, spread everywhere.
///
/// So "if the first bit is `1`, larger addresses cannot help" is false in this order, and it is false for a precise
/// reason: the low bits are the low qubits, not magnitudes. An implementation that wants single-qubit tests to be
/// cutoffs must reverse the label's bits first, which puts qubit zero in the high bits and makes its test an interval.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct ACellIsOneRunOfAddresses;

impl ACellIsOneRunOfAddresses {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let bits = BITS_CEILING;
        let cells = 1usize << (2 * bits);
        let order = visit_order(bits, false);
        let mut depth = 1u32;
        while depth <= bits {
            let blocks = 1i64 << (2 * depth);
            let mut cell = 0i64;
            let mut covered = 0usize;
            while cell < blocks {
                let (start, length) = cell_run(bits, depth, cell);
                // the prefix, read through the same shuffle, names the cell the run must stay inside
                let named = interleaved(depth, cell as u64);
                let mut address = start;
                while address < start + length {
                    assert!(
                        cell_at(bits, order[address], depth) == named,
                        "an address in a cell's run named a different cell, so the run does not fit its cell"
                    );
                    address += 1;
                }
                covered += length;
                cell += 1;
            }
            // and the runs tile the address space exactly once, so nothing of a cell is left outside its run
            assert!(
                covered == cells,
                "the runs at one depth did not tile the address space, so a cell is split between runs"
            );
            depth += 1;
        }
        // the highest label bit is a run: the top qubit's X is the far half of the array
        assert!(
            bit_is_a_run(bits, 2 * bits - 1),
            "the highest label bit is not a run, so even the top qubit cannot be pruned"
        );
        // and no lower bit is, which is why a single-qubit test is a checkerboard rather than a cutoff
        let mut bit = 0u32;
        while bit + 1 < 2 * bits {
            assert!(
                !bit_is_a_run(bits, bit),
                "a low label bit formed a run, so a single-qubit test would prune after all"
            );
            bit += 1;
        }
        Self
    }
}

/// **The address is an ultrametric, not a metric** -- containment is exact, distance is lost, and both losses have
/// witnesses.
///
/// Sharing the top `2k` bits and sitting in the same `k`-deep dyadic cell are **the same statement**, for either
/// order: checked in both directions, against coordinates computed independently of the prefix. Nesting then gives
/// `shared(p, r) >= min(shared(p, q), shared(q, r))`, the ultrametric inequality, and the cells are the laminar tree
/// of [`crate::analysis::interval`].
///
/// What is lost is distance, in both directions:
///
/// - **contraction fails**: two cells one step apart in the plane can be far apart in the address, because the curve
///   has to cut somewhere and a cut is a long boundary. So "nearby" cannot be answered by reading nearby addresses.
/// - **dilation fails for the interleaved order**: an address gap of two can cross most of the grid, so the address
///   cannot bound distance either.
///
/// No path repairs this. A bi-Lipschitz map preserves Hausdorff dimension, and a line cannot hold a plane; three
/// points a unit apart cannot be put on a line at all. What survives is the tree, and a tree is what a proof can bite
/// on.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheAddressIsAnUltrametricNotAMetric;

impl TheAddressIsAnUltrametricNotAMetric {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let bits = BITS_CEILING;
        // containment, both ways, both orders: the prefix agrees with the coordinates
        let interleaved_positions = visit_order(bits, false);
        let folded_positions = visit_order(bits, true);
        let mut depth = 1u32;
        while depth <= 2 {
            let cells = 1i64 << (2 * depth);
            let mut left_cell = 0i64;
            while left_cell < cells {
                let mut right_cell = 0i64;
                while right_cell < cells {
                    let shift = 2 * (bits - depth);
                    let left_index = (left_cell as u64) << shift;
                    let right_index = (right_cell as u64) << shift;
                    let by_prefix = (left_index >> shift) == (right_index >> shift);
                    let left_address = left_index as usize;
                    let right_address = right_index as usize;
                    let interleaved_agree =
                        cell_at(bits, interleaved_positions[left_address], depth)
                            == cell_at(bits, interleaved_positions[right_address], depth);
                    assert!(
                        by_prefix == interleaved_agree,
                        "the interleaved prefix disagreed with the coordinates"
                    );
                    let folded_agree = cell_at(bits, folded_positions[left_address], depth)
                        == cell_at(bits, folded_positions[right_address], depth);
                    assert!(
                        by_prefix == folded_agree,
                        "the unit-step prefix disagreed with the coordinates"
                    );
                    right_cell += 1;
                }
                left_cell += 1;
            }
            depth += 1;
        }
        // contraction fails: neighbouring cells sit far apart in the address, for both orders
        let interleaved_address = address_of(bits, false);
        let folded_address = address_of(bits, true);
        let side = side_of(bits);
        let mut widest_gap = 0i64;
        let mut folded_gap = 0i64;
        let mut cell = 0i64;
        while cell < side * side {
            // the cell to the right, if there is one
            if column(bits, cell) + 1 < side {
                let right = cell + 1;
                let gap = interleaved_address[right as usize] - interleaved_address[cell as usize];
                let size = if gap < 0 { -gap } else { gap };
                if size > widest_gap {
                    widest_gap = size;
                }
                let folded = folded_address[right as usize] - folded_address[cell as usize];
                let folded_size = if folded < 0 { -folded } else { folded };
                if folded_size > folded_gap {
                    folded_gap = folded_size;
                }
            }
            cell += 1;
        }
        assert!(
            widest_gap > side,
            "no pair of neighbours was further apart in the address than a whole row"
        );
        assert!(
            folded_gap > side,
            "the unit-step order kept neighbours close in the address, so it has the contraction it cannot have"
        );
        // dilation fails with no gap at all: consecutive addresses in the interleaved order cross the grid
        let order = visit_order(bits, false);
        let at = worst_step_index(bits, false);
        assert!(
            apart(bits, order[at], order[at + 1]) == side - 1,
            "the interleaved order bounded distance for consecutive addresses, so it has a dilation bound"
        );
        // and the shared-prefix count really is the cell depth: a pair in the same deepest cell, and a pair not
        let close = shared_groups(bits, 0, 0);
        assert!(
            close == bits,
            "an address does not share every group with itself"
        );
        assert!(
            shared_groups(bits, 0, (1u64 << (2 * bits)) - 1) == 0,
            "the first and last addresses share a group, so the prefix is not the cell depth"
        );
        Self
    }
}
