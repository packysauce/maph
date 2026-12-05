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

use crate::ratio::Ratio;
use crate::turn::{CosineAt, SineAt};
use proofcarry_macros::function;

/// The exponential, as a shape: a turn in, the point at that turn out.
#[function(
    tex = r"e^{i\theta}",
    typst = "e^(i theta)",
    subject = crate::subject::Geometry,
    definition = r"e^{i\theta} = \cos\theta + i\sin\theta",
    definition_typst = "e^(i theta) = cos(theta) + i sin(theta)",
    needs = "TheQuarterTurnsAreExact",
    rule(
        "e^(i theta) is the point theta of the way round the unit circle",
        "the exponential's imaginary argument is the angle, by Euler's formula",
        "TheQuarterTurnsAreExact"
    ),
    rule(
        "e^(i(t + 1/2)) = -e^(i t)",
        "half a turn is the reflection through the centre",
        "TheHalfTurnIsAReflection"
    ),
    rule(
        "e^(i a) e^(i b) = e^(i(a + b))",
        "turns add, which is what makes the roots of unity a group",
        ""
    )
)]
pub const fn exponential<const N: usize, const D: usize>(turn: Ratio<N, D>) -> ExponentialAt<N, D> {
    let _ = turn;
    todo!()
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
