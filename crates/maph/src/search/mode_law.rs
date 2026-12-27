//! The mode law as const instructions — no numbers, operators all the way
//! down.
//!
//! A mode on the binary tower's torus `(Z/2)^2 x (Z/q)^2` is an index
//! `[a0, a1, b0, b1]`, and everything the law says about it is a const
//! instruction on that index: the b-plane radius squared, whether it is a
//! perfect square, whether the mode is forbidden, whether the mode may
//! carry facet energy. The rung `Q` is the const the way the mask width
//! already is — the compiler holds the tower's shape, and the mode law
//! evaluates inside it with no heap and no runtime number.
//!
//! The transcendental-flavored quantities never appear as numbers here:
//! the radius "√2" is not a value, it is the *instruction* `radius_squared
//! = 2` failing the perfect-square test — the irrational is the refusal,
//! evaluated by rustc. That is the crate's standing treatment (the
//! phasor's covered symbols, the cyclotomic root operators) applied to the
//! mode gallery.

/// The b-plane representatives of a mode's two Z/q frequencies: the
/// circle distance `min(k, q - k)`, the ring coordinate.
pub const fn ring_coord<const Q: usize>(k: usize) -> usize {
    let k = k % Q;
    if k <= Q - k { k } else { Q - k }
}

/// The b-plane radius squared: the instruction the law speaks. The
/// Pythagorean lattice lives here — `radius_squared([_, _, b0, b1])`
/// perfect-square means the mode sits on an integer-radius ring.
pub const fn b_radius_squared<const Q: usize>(b0: usize, b1: usize) -> usize {
    let n0 = ring_coord::<Q>(b0);
    let n1 = ring_coord::<Q>(b1);
    n0 * n0 + n1 * n1
}

/// A mode is forbidden iff both Alice frequencies are nonzero or both
/// Bob frequencies are nonzero — the certify law's own instruction.
pub const fn is_forbidden<const Q: usize>(a0: usize, a1: usize, b0: usize, b1: usize) -> bool {
    (a0 != 0 && a1 != 0) || (b0 != 0 && b1 != 0)
}

/// The perfect-square test, const: the integer-radius predicate.
/// The irrationals are the `false` branch, never a float.
pub const fn is_perfect_square(n: usize) -> bool {
    let mut s = 0usize;
    while s * s < n {
        s += 1;
    }
    s * s == n
}

/// The mode law as a single const instruction: within the axial support,
/// a mode may carry facet energy iff its b-plane radius is an integer
/// ring coordinate and it is not forbidden.
pub const fn may_carry_energy<const Q: usize>(a0: usize, a1: usize, b0: usize, b1: usize) -> bool {
    if is_forbidden::<Q>(a0, a1, b0, b1) {
        return false;
    }
    is_perfect_square(b_radius_squared::<Q>(b0, b1))
}

/// The legal-mode counting identity, evaluated by rustc: `6q - 3` —
/// `q^2 + 3(q-1)^2` of the `4q^2` modes are forbidden.
pub const fn legal_modes<const Q: usize>() -> usize {
    let mut legal = 0usize;
    let mut a0 = 0usize;
    while a0 < 2 {
        let mut a1 = 0usize;
        while a1 < 2 {
            let mut b0 = 0usize;
            while b0 < Q {
                let mut b1 = 0usize;
                while b1 < Q {
                    if !is_forbidden::<Q>(a0, a1, b0, b1) {
                        legal += 1;
                    }
                    b1 += 1;
                }
                b0 += 1;
            }
            a1 += 1;
        }
        a0 += 1;
    }
    legal
}

/// The integer-radius ring's mode census at rung Q: every axial,
/// non-forbidden mode whose b-plane radius squared is the given ring.
/// The multiplicity the gallery renders per shell.
pub const fn ring_modes<const Q: usize>(r_squared: usize) -> usize {
    let mut count = 0usize;
    let mut a0 = 0usize;
    while a0 < 2 {
        let mut a1 = 0usize;
        while a1 < 2 {
            if !(a0 != 0 && a1 != 0) {
                let mut b0 = 0usize;
                while b0 < Q {
                    let mut b1 = 0usize;
                    while b1 < Q {
                        if b_radius_squared::<Q>(b0, b1) == r_squared
                            && !is_forbidden::<Q>(a0, a1, b0, b1)
                        {
                            count += 1;
                        }
                        b1 += 1;
                    }
                    b0 += 1;
                }
            }
            a1 += 1;
        }
        a0 += 1;
    }
    count
}

/// The tower's own dot product on the mode index: the frequency radius
/// squared over all four coordinates — the FULL norm, kept for the
/// comparisons the b-plane law contrasts itself against.
pub const fn full_radius_squared<const Q: usize>(
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
) -> usize {
    let n0 = ring_coord::<Q>(b0);
    let n1 = ring_coord::<Q>(b1);
    a0 * a0 + a1 * a1 + n0 * n0 + n1 * n1
}

// ---- the compile-time receipts: rustc is the grader ----

// the counting identity at the rungs the census walked
const _: () = assert!(legal_modes::<2>() == 9);
const _: () = assert!(legal_modes::<3>() == 15);
const _: () = assert!(legal_modes::<4>() == 21);
const _: () = assert!(legal_modes::<8>() == 45);
const _: () = assert!(legal_modes::<12>() == 69);

// the law's own closed form: the enumeration IS the identity
const fn legal_closed<const Q: usize>() -> usize {
    6 * Q - 3
}
const _: () = assert!(legal_modes::<7>() == legal_closed::<7>());

// the b-plane law's shape at q=4: the lit rings are the integer radii
const _: () = assert!(is_perfect_square(b_radius_squared::<4>(1, 0))); // r = 1
const _: () = assert!(is_perfect_square(b_radius_squared::<4>(2, 0))); // r = 2
const _: () = assert!(!is_perfect_square(b_radius_squared::<4>(1, 1))); // sqrt2 dark
const _: () = assert!(!is_perfect_square(b_radius_squared::<4>(1, 2))); // sqrt5 dark
const _: () = assert!(!is_perfect_square(b_radius_squared::<4>(2, 2))); // sqrt8 dark

// the mixed mode rides its b-partner's ring: (a=1, b=1) is legal at q=4
const _: () = assert!(may_carry_energy::<4>(1, 0, 1, 0));
// the forbidden ones never do
const _: () = assert!(!may_carry_energy::<4>(1, 1, 0, 0));
const _: () = assert!(!may_carry_energy::<4>(0, 0, 1, 1));

// the q16 prediction's arithmetic: the radius-5 ring (3,4) is Pythagorean
const _: () = assert!(is_perfect_square(b_radius_squared::<16>(3, 4))); // 25 = 3^2 + 4^2
// the q16 ring census, MEASURED (rustc refused my guessed 48): the
// radius-5 ring's lit capacity is 12 — the (3,4) Pythagorean points are
// forbidden (both b-frequencies nonzero, Theorem A's axiality), so only
// the axis points (±5,0),(0,±5) light, x3 axial a-parts. The plan's
// 4*r2(25) = 48 counted the unfiltered ring; the honest capacity is
// 3 * (the axis points of the ring).
const _: () = assert!(ring_modes::<16>(0) == 3);
const _: () = assert!(ring_modes::<16>(1) == 12);
const _: () = assert!(ring_modes::<16>(4) == 12);
const _: () = assert!(ring_modes::<16>(9) == 12);
const _: () = assert!(ring_modes::<16>(16) == 12);
const _: () = assert!(ring_modes::<16>(25) == 12);

// the structure behind the table: every r >= 1 ring's lit capacity is
// 3 * 4 = 12 — the axiality reduces each two-square family to its axis
// points, whatever the radius's richness
const fn axis_points(r: usize) -> usize {
    if r == 0 { 1 } else { 4 }
}
const _: () = assert!(ring_modes::<16>(25) == 3 * axis_points(5));
const _: () = assert!(ring_modes::<16>(9) == 3 * axis_points(3));

// ---- the capacity is a step function of the ring's POSITION ----
//
// "12 for everybody" was the interior-ring sample talking. The honest
// law: the circle's ±r antipodes collapse at the top ring — k = q/2 is
// self-inverse, so the boundary ring carries 2 axis points (6 modes),
// the interior rings carry 4 (12 modes), the origin carries 1 (3 modes).
// The radius's two-square richness NEVER matters: the axiality forbids
// every off-axis point at every rung.
const _: () = assert!(ring_modes::<4>(4) == 6); // r = q/2: the boundary ring halves
const _: () = assert!(ring_modes::<2>(1) == 6); // q=2's only ring is the boundary
const _: () = assert!(ring_modes::<4>(1) == 12); // interior: full
const _: () = assert!(ring_modes::<6>(9) == 6); // r=3 = q/2 at q=6: boundary
const _: () = assert!(ring_modes::<6>(4) == 12); // r=2 interior at q=6

/// The lit capacity of the ring at coordinate r, rung Q — the step
/// function: 3 at the origin, 12 in the interior, 6 at the q/2 boundary.
pub const fn ring_capacity<const Q: usize>(r: usize) -> usize {
    if r == 0 {
        3
    } else if 2 * r < Q {
        12
    } else {
        6
    }
}
const _: () = assert!(ring_capacity::<16>(5) == 12);
const _: () = assert!(ring_capacity::<16>(8) == 6);
const _: () = assert!(ring_capacity::<10>(5) == 6);
const _: () = assert!(ring_capacity::<11>(5) == 12);

// the total: the legal modes = the sum of the ring capacities over the
// visible rings — the counting identity rebuilt from the step function
const fn ring_sum<const Q: usize>() -> usize {
    let mut total = 0usize;
    let mut r = 0usize;
    while 2 * r <= Q {
        total += ring_capacity::<Q>(r);
        r += 1;
    }
    total
}
const _: () = assert!(ring_sum::<2>() == 9);
const _: () = assert!(ring_sum::<4>() == 21);
const _: () = assert!(ring_sum::<8>() == 45);
const _: () = assert!(ring_sum::<12>() == 69);

// ---- the periodic table, as const code ----
//
// Pebble's table thread (PLAN.md §1) becomes maph code with the
// corrections this week earned: the shell capacity is the axiality-
// filtered 3 * axis_points(r), not the plan's unfiltered 4 * r2(r^2) —
// rustc refused the 48 and measured the 12.

/// One rung's periodic-table row, evaluated by rustc: the classes so
/// far (the accumulator), the births this rung, the visible rings
/// (|k| in {0..floor(q/2)}, the last one fully visible when q is odd),
/// and the lit capacity each visible ring carries.
pub const fn periodic_row<const Q: usize>() -> (usize, usize, usize, usize) {
    // the accumulator classes(q) = 2 + sum over odd primes p <= q-1 of (p+1)/2
    let mut classes = 2usize;
    let mut p = 3usize;
    while p < Q {
        // odd prime test, const
        let mut is_p = true;
        let mut d = 3usize;
        while d * d <= p {
            if p % d == 0 {
                is_p = false;
            }
            d += 2;
        }
        if is_p {
            classes += (p + 1) / 2;
        }
        p += 2;
    }
    // the births this rung: q/2 when q-1 is an odd prime and q >= 4 even
    let mut births = 0usize;
    if Q >= 4 && Q % 2 == 0 {
        let n = Q - 1;
        let mut is_p = n >= 3;
        if is_p {
            let mut d = 3usize;
            while d * d <= n {
                if n % d == 0 {
                    is_p = false;
                }
                d += 2;
            }
        }
        if is_p {
            births = Q / 2;
        }
    }
    let rings = Q / 2 + 1; // |k| in {0..floor(q/2)}
    let capacity = ring_modes::<Q>(1); // every r >= 1 ring carries 12 at the tower
    (classes, births, rings, capacity)
}

/// The table's spine, compiled: the class ledger at the certified rungs
/// against the accumulator — the same rows the disk census banked
/// (SNAPSHOT.md's 96/2, 424/4, 1840/4, 7736/7, 31808/7, 129096/11).
const _: () = assert!(periodic_row::<2>().0 == 2);
const _: () = assert!(periodic_row::<3>().0 == 2);
const _: () = assert!(periodic_row::<4>().0 == 4);
const _: () = assert!(periodic_row::<5>().0 == 4);
const _: () = assert!(periodic_row::<6>().0 == 7);
const _: () = assert!(periodic_row::<7>().0 == 7);
const _: () = assert!(periodic_row::<8>().0 == 11);

// the births: silence through q=10, the pulse at q=12 (the pre-registered
// 17 = 11 + 6: the q=12 birth is 12/2 = 6 since 11 is an odd prime)
const _: () = assert!(periodic_row::<10>().1 == 0);
const _: () = assert!(periodic_row::<11>().1 == 0);
const _: () = assert!(periodic_row::<12>().1 == 6);
const _: () = assert!(periodic_row::<12>().0 == 17);

// the shell structure: the rings and their capacity at the walked rungs
const _: () = assert!(periodic_row::<4>().2 == 3);
const _: () = assert!(periodic_row::<8>().2 == 5);
const _: () = assert!(periodic_row::<16>().2 == 9);
const _: () = assert!(periodic_row::<4>().3 == 12);
const _: () = assert!(periodic_row::<16>().3 == 12);
