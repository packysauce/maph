//! The exponential, as the **point on the circle**.
//!
//! `e^(i theta)` is not a number here and never will be: it is the point `theta` of the way round the unit circle, and
//! the crate's exact vocabulary for that point is the turn. So the exponential takes a turn and returns the node at
//! that turn -- and sine and cosine are the two coordinates read off it, which is why [`sine`](crate::turn::sine) and
//! [`cosine`](crate::turn::cosine) are calls rather than series.
//!
//! # Euler's formula is the definition, not an evaluation
//!
//! `e^(i theta) = cos(theta) + i sin(theta)` is what the function *is*. Writing a body that computed it would need a
//! series, a truncation, and an error term -- three things that are not the exponential. So the body is `todo!()`, and
//! the definition lives in [`Exponential::RULES`].
//!
//! # What is exact
//!
//! The four quarter turns, where the pair is `(1,0)`, `(0,1)`, `(-1,0)`, `(0,-1)`. Nothing else has a value: there is no
//! decimal in this crate, so `e^(i/8)` is a point the crate can name and cannot evaluate.

use crate::defined::Defined;
use crate::ratio::Ratio;
use crate::turn::{CosineAt, SineAt};
use core::marker::PhantomData;
use maph_macros::maph;

/// The exponential, as a shape: a turn in, the point at that turn out.
#[maph(
    tex = r"e^{i\theta}",
    typst = "e^(i theta)",
    subject = crate::subject::Geometry,
    definition = r"e^{i\theta} = \cos\theta + i\sin\theta",
    definition_typst = "e^(i theta) = cos(theta) + i sin(theta)",
    rule(
        "exp(a + b) = exp(a) exp(b)",
        "the defining property of the exponential: it turns addition into multiplication",
        "the_turns_add_on_the_circle"
    ),
    rule(
        "exp(0) = 1",
        "the previous rule with b = -a, since 1 is the only such value",
        "the_turns_add_on_the_circle"
    ),
    rule(
        "exp(2 pi i K/N) is the K-th N-th root of unity",
        "Euler's formula at a rational fraction of a full turn, checked by the powers closing",
        "the_turns_add_on_the_circle"
    ),
    rule(
        "exp(i theta) has size exactly one, whatever theta is",
        "Euler's formula with cos^2 + sin^2 = 1, which is the circle"
    ),
    rule(
        "e^(i theta) is the point theta of the way round the unit circle",
        "the exponential's imaginary argument is the angle, by Euler's formula",
        "the_quarter_turns_are_exact"
    ),
    rule(
        "e^(i(t + 1/2)) = -e^(i t)",
        "half a turn is the reflection through the centre",
        "the_half_turn_is_a_reflection"
    )
)]
pub const fn exponential<const N: usize, const D: usize>(turn: Ratio<N, D>) -> ExponentialAt<N, D>
where
    // Euler, read upwards: the point is its two projections, and they are what define it. The relation is a bound
    // rather than a call, so the definition is checked by the compiler instead of looping at run time.
    CosineAt<N, D>: Defined,
    SineAt<N, D>: Defined,
{
    let _ = turn;
    // Euler's read of the point is the circle's, and the circle is the quarter turns
    let _ = crate::turn::the_quarter_turns_are_exact();
    let _ = crate::turn::the_half_turn_is_a_reflection();
    // and the arithmetic underneath: turns add, which is what makes this a group and not a table
    the_turns_add_on_the_circle();
    ExponentialAt(PhantomData)
}

impl<const N: usize, const D: usize> Defined for ExponentialAt<N, D> {}

impl Exponential {
    /// The point a rational fraction of a turn reaches, as `(numerator, denominator)`.
    ///
    /// The reduced turn, which is what makes `2/8` and `1/4` the same point rather than two spellings of one.
    ///
    /// ```
    /// use maph::exp::Exponential;
    ///
    /// // a quarter of a turn is the fourth root of unity
    /// assert_eq!(Exponential::at_turn(1, 4), (1, 4));
    /// // no turn at all is the point one
    /// assert_eq!(Exponential::at_turn(0, 1), (0, 1));
    /// ```
    pub const fn at_turn(turns: usize, per_turn: usize) -> (usize, usize) {
        assert!(per_turn >= 1, "a turn needs at least one division");
        let numerator = turns % per_turn;
        let divisor = crate::ratio::gcd(numerator, per_turn);
        if divisor == 0 {
            (0, 1)
        } else {
            (numerator / divisor, per_turn / divisor)
        }
    }

    /// Compose two points of the circle: the turns **add**.
    ///
    /// `p/q` and `r/s` go to `(ps + rq)/(qs)`, reduced. This is `exp(a + b) = exp(a) exp(b)` on the one grid the
    /// crate has exact values on, and it is why a power of a root of unity is a turn root rather than a second object.
    ///
    /// ```
    /// use maph::exp::Exponential;
    ///
    /// // a quarter and a quarter is a half
    /// assert_eq!(
    ///     Exponential::compose(Exponential::at_turn(1, 4), Exponential::at_turn(1, 4)),
    ///     Exponential::at_turn(1, 2)
    /// );
    /// ```
    pub const fn compose(first: (usize, usize), second: (usize, usize)) -> (usize, usize) {
        let (p, q) = first;
        let (r, s) = second;
        Self::at_turn(p * s + r * q, q * s)
    }
}

/// Are these two points the same one? Field-free comparison, because a tuple's `==` is not a `const fn`.
const fn same_point(first: (usize, usize), second: (usize, usize)) -> bool {
    first.0 == second.0 && first.1 == second.1
}

/// The turns are a **group**, and the circle is what they are a group of.
///
/// `at_turn` takes turns added to points composed, which is the exponential's defining property
/// `exp(a + b) = exp(a) exp(b)` -- checked where the crate has values, on the reduced rational turns, rather than
/// written as the sentence that property is.
///
/// Three things, and the third is the one that earns the node: the point at no turn is one, turns add, and `n` steps
/// of one `n`-th of a turn close at one and at **no fewer**. The last is what `e^(2 pi i K/N)` being an `N`-th root of
/// unity means, and a homomorphism alone does not give it -- a map into the circle that sent every turn to one would
/// satisfy the first two.
#[maph(subject = crate::subject::Geometry)]
fn the_turns_add_on_the_circle() {
    // no turn at all is the point one, at every division the grid has
    let mut per_turn = 1usize;
    while per_turn <= 12 {
        assert!(
            same_point(Exponential::at_turn(0, per_turn), (0, 1)),
            "no turn did not land on the point one"
        );
        per_turn += 1;
    }

    // the homomorphism, at every pair of turns inside the grid
    let mut q = 1usize;
    while q <= 12 {
        let mut p = 0usize;
        while p < q {
            let mut r = 0usize;
            while r < q {
                let added = Exponential::at_turn(p + r, q);
                let composed =
                    Exponential::compose(Exponential::at_turn(p, q), Exponential::at_turn(r, q));
                assert!(
                    same_point(added, composed),
                    "turns did not add up to composed points"
                );
                r += 1;
            }
            p += 1;
        }
        q += 1;
    }

    // the order: `n` steps of one `n`-th of a turn come back to one, and nothing short of `n` does
    let mut n = 1usize;
    while n <= 12 {
        let mut point = (0usize, 1usize);
        let mut steps = 0usize;
        while steps < n {
            point = Exponential::compose(point, Exponential::at_turn(1, n));
            steps += 1;
            if steps < n {
                assert!(
                    !same_point(point, (0, 1)),
                    "one n-th of a turn came back to one before n steps"
                );
            }
        }
        assert!(
            same_point(point, (0, 1)),
            "n steps of one n-th of a turn did not close"
        );
        n += 1;
    }
}

impl<const N: usize, const D: usize> ExponentialAt<N, D> {
    /// The point's horizontal coordinate, which is `cos`.
    pub const fn real(&self) -> CosineAt<N, D> {
        todo!()
    }

    /// The point's vertical coordinate, which is `sin`.
    pub const fn imaginary(&self) -> SineAt<N, D> {
        todo!()
    }
}
