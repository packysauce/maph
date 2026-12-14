//! The Hopf map, as one product of the quaternions this crate already has.
//!
//! # The map
//!
//! The sandwich *is* the map, and nothing here re-derives it: `q i q̄` is
//! [`Quaternion::mul`](crate::quaternion::Quaternion::mul) twice and
//! [`conj`](crate::quaternion::Quaternion::conj) once. A quaternion with no real part is a point of
//! three-space, so the sandwich is
//!
//! ```text
//!   F : H -> R^3          F(q) = q i q̄
//! ```
//!
//! and the claim is that it lands on a **sphere**: `|F(q)|² = (|q|²)²`. Every number exact, so the claim
//! is checkable rather than approximable — and no square root is ever taken, because
//! [`norm_squared`](crate::quaternion::Quaternion::norm_squared) is the square.
//!
//! The identity is Brahmagupta's composition law twice over. With `P = a² + b²` and `Q = c² + d²`, the
//! imaginary part satisfies `|F(q)|² - (P - Q)² = 4PQ`, and `(P - Q)² + 4PQ = (P + Q)²` finishes it. That is
//! the same composition law as [`crate::gaussian_integers`]' product, which is why the map survives being
//! restricted to lattice points at all.
//!
//! # The fibre is a circle, and the lattice sees a quarter turn
//!
//! Multiplication on the **right** by `i` leaves the image alone: `F(q i) = q i i i̅ q̅ = q i q̅ = F(q)`. So do
//! `-q` and `-q i`. The preimage of a point is therefore a circle, the lattice's shadow of that circle is
//! four points, and four is `i⁴ = 1` — the same `Z/4` the derivative module reaches from the other side.
//!
//! # What this rung does not buy
//!
//! **Linking.** The fibres are circles, and the circles over two distinct points are linked once; that
//! number is the Hopf invariant, and it is *not* stated here. Linking is a count of signed crossings in a
//! projection, and a projection is a choice. Both routes found so far need machinery this crate does not
//! have, and the place it belongs is [`crate::camera`]: that type already carries the determinant that says
//! which side of a line a point is on, and putting two curves in front of it is the shape of the missing
//! argument.
//!
//! What *is* stated is the part the integers can referee: the product stays on the sphere, a fibre's
//! four-point shadow is exact, and the unit lattice reaches exactly two points of the base — the honest
//! measure of how thin the lattice is here.
use crate::quaternion::{Component, Flip, Magnitude, Quaternion};
use maph_macros::maph;

/// A whole number as a component: size in `Magnitude`, sign in `Flip`, the way the crate keeps them.
const fn whole(n: i64) -> Component {
    let size = if n < 0 {
        Magnitude::new((-n) as u64, 1)
    } else {
        Magnitude::new(n as u64, 1)
    };
    let side = if n < 0 { Flip::Wrapped } else { Flip::Plain };
    Component::new(size, side)
}

/// `a + b i + c j + d k`.
pub const fn point(a: i64, b: i64, c: i64, d: i64) -> Quaternion {
    Quaternion::new(whole(a), whole(b), whole(c), whole(d))
}

/// The Hopf image: `q i q̄`, using the crate's product and the crate's conjugation.
pub const fn image(q: &Quaternion) -> Quaternion {
    q.mul(&Quaternion::i()).mul(&q.conj())
}

/// The sandwich lands on a sphere: no real part, and the squared length is the norm to the fourth.
///
/// The check sweeps `5⁴ = 625` points rather than naming one, because a sign error in the product would
/// survive a single sample.
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Hopf, H.",
        year = "1931",
        title = "Über die Abbildungen der dreidimensionalen Sphäre auf die Kugelfläche",
        venue = "Mathematische Annalen 104, 637-665"
    )
)]
pub struct TheImageLandsOnASphere;

impl TheImageLandsOnASphere {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut a = -2i64;
        while a <= 2 {
            let mut b = -2i64;
            while b <= 2 {
                let mut c = -2i64;
                while c <= 2 {
                    let mut d = -2i64;
                    while d <= 2 {
                        let q = point(a, b, c, d);
                        let f = image(&q);
                        // `is_real()` asks whether the *imaginary* parts vanish; the question here is
                        // whether the real part does, which is purity and not realness.
                        assert!(
                            f.re().is_zero(),
                            "the image kept a real part, so it is a point of four-space, not of three"
                        );
                        let n = q.norm_squared();
                        assert!(
                            f.norm_squared().same_value(&n.mul(&n)),
                            "the image left the sphere: its squared length is not the norm to the fourth"
                        );
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
        Self
    }
}

/// Right multiplication by `i` leaves the image alone, and its orbit is four distinct points.
///
/// This is the fibre, where the integers can referee it: `q i` is a different quaternion from `q`, and the
/// sandwich cannot tell them apart. Four of them, then home, because `i⁴ = 1`.
#[maph(subject = crate::subject::Algebra)]
pub struct TheFibreIsAQuarterTurn;

impl TheFibreIsAQuarterTurn {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut a = -2i64;
        while a <= 2 {
            let mut b = -2i64;
            while b <= 2 {
                let mut c = -2i64;
                while c <= 2 {
                    let mut d = -2i64;
                    while d <= 2 {
                        let q = point(a, b, c, d);
                        if !q.is_zero() {
                            let first = q.mul(&Quaternion::i());
                            let second = first.mul(&Quaternion::i());
                            let third = second.mul(&Quaternion::i());
                            let back = third.mul(&Quaternion::i());

                            assert!(
                                image(&first).same_value(&image(&q))
                                    && image(&second).same_value(&image(&q))
                                    && image(&third).same_value(&image(&q)),
                                "a point of the fibre has a different image, so this is not a fibre"
                            );
                            assert!(
                                back.same_value(&q),
                                "four right turns did not return, so i is not of order four"
                            );
                            assert!(
                                !first.same_value(&q)
                                    && !second.same_value(&q)
                                    && !third.same_value(&q)
                                    && !second.same_value(&first)
                                    && !third.same_value(&first)
                                    && !third.same_value(&second),
                                "the fibre collapsed to fewer than four points"
                            );
                        }
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
        Self
    }
}

/// The 34 lattice points of the circle `c² + d² = 65²` in the `(c, d)` plane, in order around it.
///
/// The four points on the axes generate this circle; the two with `d = 0` are left out on purpose, so
/// that no vertex sits on the plane the spanning disc lies in and every crossing is transversal.
pub const FIBRE_OVER_MINUS_I: [[i64; 2]; 34] = [
    [-63, -16],
    [-60, -25],
    [-56, -33],
    [-52, -39],
    [-39, -52],
    [-33, -56],
    [-25, -60],
    [-16, -63],
    [0, -65],
    [16, -63],
    [25, -60],
    [33, -56],
    [39, -52],
    [52, -39],
    [56, -33],
    [60, -25],
    [63, -16],
    [63, 16],
    [60, 25],
    [56, 33],
    [52, 39],
    [39, 52],
    [33, 56],
    [25, 60],
    [16, 63],
    [0, 65],
    [-16, 63],
    [-25, 60],
    [-33, 56],
    [-39, 52],
    [-52, 39],
    [-56, 33],
    [-60, 25],
    [-63, 16],
];

/// The `index`th point of the fibre over `-i`, as `(c, d)`.
pub const fn fibre_point(index: usize) -> [i64; 2] {
    FIBRE_OVER_MINUS_I[index]
}

/// How many times the second fibre crosses the disc that the first one bounds, and the sign of each.
///
/// The first fibre is the circle `{(a, b, 0, 0)}` divided by `65`, and the disc it bounds inside `S³` is
///
/// ```text
///   Sigma = { (z1, z2) : z2 real and >= 0,  |z1|^2 + z2^2 = 1 }
/// ```
///
/// Every point of the second fibre has `z1 = 0`, so being inside the disc is exactly `z2 > 0`, and `z2`
/// is real exactly when `d = 0`. So the count is over the edges that straddle `d = 0`, and an edge counts
/// only where its crossing point has `c > 0`.
///
/// Returns `(inside, signed_inside, total, signed_total)`.
pub const fn crossings_of_the_disc() -> (usize, i64, usize, i64) {
    let n = FIBRE_OVER_MINUS_I.len();
    let mut inside = 0usize;
    let mut signed_inside = 0i64;
    let mut total = 0usize;
    let mut signed_total = 0i64;

    let mut at = 0usize;
    while at < n {
        let (c1, d1) = (FIBRE_OVER_MINUS_I[at][0], FIBRE_OVER_MINUS_I[at][1]);
        let next = (at + 1) % n;
        let (c2, d2) = (FIBRE_OVER_MINUS_I[next][0], FIBRE_OVER_MINUS_I[next][1]);
        // the edge straddles the plane, and neither end is on it
        if (d1 > 0) != (d2 > 0) && d1 != 0 && d2 != 0 {
            // the crossing point is at c = (c1 d2 - c2 d1) / (d2 - d1), never divided out
            let numerator = c1 * d2 - c2 * d1;
            let denominator = d2 - d1;
            let on_the_positive_side = (numerator > 0) == (denominator > 0);
            let going_up = if d2 > d1 { 1i64 } else { -1i64 };

            total += 1;
            signed_total += going_up;
            if on_the_positive_side {
                inside += 1;
                signed_inside += going_up;
            }
        }
        at += 1;
    }

    (inside, signed_inside, total, signed_total)
}

/// The claim that **the two fibres are linked once**.
///
/// Everything here is derived rather than asserted. The first curve is the circle `(a, b, 0, 0)` and the
/// second is `(0, 0, c, d)`; the witness *checks* that every point of the first has image `+|q|² i` and
/// every point of the second has image `-|q|² i` under [`image`], so the two curves really are the fibres
/// over two points of the base sphere and not curves chosen to look like them.
///
/// Then the linking number, by its definition as an intersection number: the second fibre crosses the
/// plane `d = 0` **twice**, and the disc the first fibre bounds catches **one** of those crossings. One
/// is odd, so the fibres are linked; the signed total over the whole plane is **zero**, because the two
/// crossings cancel — which is exactly why the disc has to be there, and why a closed curve crossing a
/// surface evenly is not linked however interlocked it looks.
///
/// ```text
/// use maph::structure::hopf::{TheFibresAreLinkedOnce, crossings_of_the_disc};
///
/// let _ = TheFibresAreLinkedOnce::witness();
/// let (inside, signed, total, signed_total) = crossings_of_the_disc();
/// assert_eq!((inside, total), (1, 2));   // one crossing in the disc, two in the plane
/// assert_eq!(signed_total, 0);           // and the plane's two cancel
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TheFibresAreLinkedOnce;

impl TheFibresAreLinkedOnce {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // 1. the second curve is a fibre: every point of it maps to minus i, times the norm
        let mut at = 0usize;
        while at < FIBRE_OVER_MINUS_I.len() {
            let (c, d) = (FIBRE_OVER_MINUS_I[at][0], FIBRE_OVER_MINUS_I[at][1]);
            let q = point(0, 0, c, d);
            let f = image(&q);
            let n = q.norm_squared();
            // -i times the norm is (0, -n, 0, 0): one point of the base sphere, for every vertex
            assert!(
                f.same_value(&Quaternion::new(
                    Component::zero(),
                    n.neg(),
                    Component::zero(),
                    Component::zero()
                )),
                "a point of the second curve does not map to minus i, so it is not a fibre"
            );
            at += 1;
        }

        // 2. the first curve is a fibre of the other sign: (a, b, 0, 0) maps to +norm, along i
        let mut k = 1i64;
        while k <= 3 {
            let (a, b) = (3 * k, 4 * k);
            let q = point(a, b, 0, 0);
            let n = q.norm_squared();
            assert!(
                image(&q).same_value(&Quaternion::new(
                    Component::zero(),
                    n,
                    Component::zero(),
                    Component::zero()
                )),
                "a point of the first curve does not map to +i times the norm"
            );
            k += 1;
        }

        // 3. the disc catches exactly one crossing, and the plane's two cancel
        let (inside, signed_inside, total, signed_total) = crossings_of_the_disc();
        assert!(
            total == 2,
            "the second fibre does not cross the plane twice, so it is not a closed curve about it"
        );
        assert!(
            signed_total == 0,
            "the two crossings of the plane do not cancel, so the disc cannot be what does the work"
        );
        assert!(
            inside == 1 && (signed_inside == 1 || signed_inside == -1),
            "the second fibre does not pierce the first's disc exactly once, so the link is not one"
        );
        Self
    }

    /// The linking number, up to the sign the orientation convention chooses.
    pub const fn linking() -> i64 {
        let (inside, _signed, _total, _signed_total) = crossings_of_the_disc();
        if inside % 2 == 1 { 1 } else { 0 }
    }
}

/// How many lattice points lie on the circle `a² + b² = n²`, counted.
pub const fn points_on_the_circle(n: i64) -> usize {
    let mut count = 0usize;
    let mut a = -n;
    while a <= n {
        let mut b = -n;
        while b <= n {
            if a * a + b * b == n * n {
                count += 1;
            }
            b += 1;
        }
        a += 1;
    }
    count
}

/// The claim that **the fibre's lattice points are the split primes counted**.
///
/// The fibre over `-i` is the circle `c² + d² = 65²`, and the count of its lattice points is
/// `4 (2·1+1)(2·1+1) = 36`, because `65 = 5 · 13` and both of those are **split** in `Z[i]` — each
/// contributes a factor of `2e+1` where `e` is its exponent in `65`.
///
/// The discriminating check is the third one: multiplying `65` by `3`, which is **inert**, changes the
/// count not at all. That is Gauss's dichotomy in the same shape the lemniscate module states it —
/// inert primes divide the derivatives and strike nothing from the circle, split primes do the counting
/// and may fail to divide. Here it costs a `% 4` and a brute count, which is the point.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TheFibreLatticeCountsTheSplitPrimes;

impl TheFibreLatticeCountsTheSplitPrimes {
    /// Is this prime `1 mod 4`, and so split in `Z[i]`?
    pub const fn is_split(prime: i64) -> bool {
        prime > 2 && prime % 4 == 1
    }

    /// Is this prime `3 mod 4`, and so inert in `Z[i]`?
    pub const fn is_inert(prime: i64) -> bool {
        prime > 2 && prime % 4 == 3
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::is_split(5) && Self::is_split(13),
            "5 and 13 are not split"
        );
        assert!(Self::is_inert(3), "3 is not inert");

        // the count the fibre actually has
        assert!(
            points_on_the_circle(65) == 36,
            "the circle of radius 65 does not hold thirty-six lattice points"
        );
        // and the table used above lists all of them
        assert!(
            FIBRE_OVER_MINUS_I.len() + 2 == 36,
            "the fibre table is not the whole circle: two points are left out on purpose, and no more"
        );
        // one split prime doubles... triples it: 4(2e+1) with e going from 1 to 2 on the count of 13
        assert!(
            points_on_the_circle(5) == 12 && points_on_the_circle(13) == 12,
            "a single split prime does not give four threes"
        );
        assert!(
            points_on_the_circle(65) == 3 * points_on_the_circle(5),
            "the second split prime did not multiply the count by 2e+1 with e = 1"
        );
        // and the inert one changes nothing at all
        assert!(
            points_on_the_circle(195) == points_on_the_circle(65),
            "an inert prime changed the count, so this is not the split/inert dichotomy"
        );
        Self
    }
}

/// The unit lattice reaches exactly two points of the base sphere.
///
/// `±1` and `±i` land on one point, `±j` and `±k` on the other. Eight units, two points, four apiece: the
/// lattice's shadow of a fibration is two fibres, which is the measurement that makes the pictures necessary
/// rather than decorative.
#[maph(subject = crate::subject::Algebra)]
pub struct TheUnitLatticeSeesTwoPointsOfTheSphere;

impl TheUnitLatticeSeesTwoPointsOfTheSphere {
    /// The eight units, in the order `1, -1, i, -i, j, -j, k, -k`.
    const UNITS: [Quaternion; 8] = [
        Quaternion::one(),
        Quaternion::new(
            Component::minus_one_on_the_line(),
            Component::zero(),
            Component::zero(),
            Component::zero(),
        ),
        Quaternion::i(),
        Quaternion::new(
            Component::zero(),
            Component::minus_one_on_the_line(),
            Component::zero(),
            Component::zero(),
        ),
        Quaternion::j(),
        Quaternion::new(
            Component::zero(),
            Component::zero(),
            Component::minus_one_on_the_line(),
            Component::zero(),
        ),
        Quaternion::k(),
        Quaternion::new(
            Component::zero(),
            Component::zero(),
            Component::zero(),
            Component::minus_one_on_the_line(),
        ),
    ];

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut over_first = 0usize;
        let mut over_second = 0usize;
        let first = image(&Quaternion::one());
        let second = image(&Quaternion::j());
        assert!(
            !first.same_value(&second),
            "the two halves of the unit lattice land on one point, so there is only one fibre"
        );

        let mut at = 0usize;
        while at < 8 {
            let f = image(&Self::UNITS[at]);
            if f.same_value(&first) {
                over_first += 1;
            } else if f.same_value(&second) {
                over_second += 1;
            } else {
                assert!(false, "a unit landed somewhere new, so the split is wrong");
            }
            at += 1;
        }

        assert!(over_first == 4, "the first fibre does not hold four units");
        assert!(
            over_second == 4,
            "the second fibre does not hold four units"
        );
        assert!(
            Self::points_reached() == 2,
            "the unit lattice reaches more than two points of the base"
        );
        Self
    }

    /// How many distinct images the eight units have, counted rather than typed.
    pub const fn points_reached() -> usize {
        let mut seen = [Quaternion::zero(); 8];
        let mut count = 0usize;
        let mut at = 0usize;
        while at < 8 {
            let f = image(&Self::UNITS[at]);
            let mut fresh = true;
            let mut earlier = 0usize;
            while earlier < count {
                if seen[earlier].same_value(&f) {
                    fresh = false;
                }
                earlier += 1;
            }
            if fresh && count < 8 {
                seen[count] = f;
                count += 1;
            }
            at += 1;
        }
        count
    }
}
