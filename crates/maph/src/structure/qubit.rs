//! A qubit's amplitudes over `Z[ζ₈]`, and the factor of two that is a denominator rather than a surd.
//!
//! `H = (1/√2)[[1,1],[1,-1]]` looks like it needs a square root, and it does not. In `Z[ζ₈]`,
//!
//! ```text
//!   √2   =  ζ₈ + ζ₈⁻¹        an element of the ring
//!   1/√2 =  (ζ₈ + ζ₈⁻¹) / 2  that element over two
//! ```
//!
//! so the only division is by **two**, which is a shift. The claim [`the_surd_is_a_denominator`] states it: the
//! element squares to two exactly, and it is not a rational number -- a surd that is *in* the ring is a numerator.
//!
//! # The state is a numerator and a scale
//!
//! Every gate but `H` has entries in `Z[ζ₈]`: `X`, `Z`, `S = diag(1, ζ₈²)` and `T = diag(1, ζ₈)`. `H` contributes
//! exactly one factor of two, because `2H = (ζ₈ + ζ₈⁻¹)[[1,1],[1,-1]]`. So a state after a word of Clifford and `T`
//! gates is
//!
//! ```text
//!   (a, b) / 2^h          a, b in Z[ζ₈],  h the number of Hadamards in the word
//! ```
//!
//! and the arithmetic never divides. The register is four cyclotomic coefficients and a small exponent, and
//! [`the_norm_is_the_hadamard_count`] checks the pair is still a state: `a ā + b b̄ = 4^h`, exactly, for every word of
//! depth up to three.
//!
//! # Why the norm is the check and not a decoration
//!
//! `a ā` is not always rational in `Z[ζ₈]` -- for `a = 1 + ζ₈` it is `2 + √2` -- so the sum being the *integer*
//! `4^h` is a real constraint. A wrong `H` numerator, a miscounted scale, or a gate that is not unitary each break it,
//! and they break it as a different integer rather than as a near miss. That is the property a floating-point
//! simulator does not have: it can only be wrong by an amount somebody has to choose a tolerance for.
//!
//! # Where it stops
//!
//! The scale grows with the **Hadamard count**, not the depth, so a circuit of `h` Hadamards needs `h` bits of scale
//! and four cyclotomic coefficients with as many bits as the word is deep. That is finite and exact, and it is the
//! whole representation: there is no rounding to bound and no error term to cite.

use crate::gauss::{Elem, Root};
use maph_macros::maph;

/// An amplitude: an element of `Z[ζ₈]`, whose `Φ₈` is `x⁴ + 1`.
///
/// The ceiling is nine because a product of two degree-four polynomials reaches degree six before reduction, and the
/// reduction indexes one past that.
pub type Amplitude = Elem<Root<8, 9>, 9>;

/// A qubit state, as `(zero, one) / 2^scale`.
#[derive(Clone, Copy)]
pub struct State {
    /// The amplitude of `|0>`.
    pub zero: Amplitude,
    /// The amplitude of `|1>`.
    pub one: Amplitude,
    /// The power of two the numerators are divided by. Equal to the number of Hadamards applied.
    pub scale: u32,
}

/// `|0>`.
pub const ZERO: State = State {
    zero: Amplitude::one(),
    one: Amplitude::zero(),
    scale: 0,
};

/// `|1>`.
pub const ONE: State = State {
    zero: Amplitude::zero(),
    one: Amplitude::one(),
    scale: 0,
};

/// `√2`, the element `ζ₈ + ζ₈⁻¹`.
pub const fn root_two() -> Amplitude {
    Amplitude::root(1).add(&Amplitude::root(7))
}

/// The Hadamard: `a, b -> √2 (a + b)/2, √2 (a - b)/2`, so the numerator grows by `√2` and the scale by one.
pub const fn hadamard(state: &State) -> State {
    let root_two = root_two();
    State {
        zero: root_two.multiply(&state.zero.add(&state.one)),
        one: root_two.multiply(&state.zero.add(&state.one.neg())),
        scale: state.scale + 1,
    }
}

/// `X`: swap the two amplitudes.
pub const fn x_gate(state: &State) -> State {
    State {
        zero: state.one,
        one: state.zero,
        scale: state.scale,
    }
}

/// `Z`: negate the second amplitude.
pub const fn z_gate(state: &State) -> State {
    State {
        zero: state.zero,
        one: state.one.neg(),
        scale: state.scale,
    }
}

/// `S = diag(1, i)`, with `i = ζ₈²`.
pub const fn s_gate(state: &State) -> State {
    State {
        zero: state.zero,
        one: Amplitude::root(2).multiply(&state.one),
        scale: state.scale,
    }
}

/// `T = diag(1, ζ₈)`.
pub const fn t_gate(state: &State) -> State {
    State {
        zero: state.zero,
        one: Amplitude::root(1).multiply(&state.one),
        scale: state.scale,
    }
}

/// One gate by index: `0` is `H`, `1` is `S`, `2` is `T`, `3` is `X`, `4` is `Z`.
pub const fn apply(state: &State, gate: usize) -> State {
    match gate % 5 {
        0 => hadamard(state),
        1 => s_gate(state),
        2 => t_gate(state),
        3 => x_gate(state),
        _ => z_gate(state),
    }
}

/// The squared norm of the numerators, exactly: `a ā + b b̄`.
///
/// `None` when a term is not rational in `Z[ζ₈]`, which is possible for a single amplitude and impossible for the
/// sum of a valid state.
pub const fn squared_norm(state: &State) -> Option<i64> {
    let zero = state.zero.multiply(&state.zero.conjugate());
    let one = state.one.multiply(&state.one.conjugate());
    zero.add(&one).as_rational()
}

/// Is the element the whole number `want`? `as_rational() == Some(want)` is not a `const` comparison.
const fn is_whole(value: &Amplitude, want: i64) -> bool {
    match value.as_rational() {
        Some(number) => number == want,
        None => false,
    }
}

/// `4^h`, by repeated multiplication, because `pow` is not a `const fn`.
const fn four_to(power: u32) -> i64 {
    let mut out = 1i64;
    let mut index = 0u32;
    while index < power {
        out *= 4;
        index += 1;
    }
    out
}

/// The surd is a **numerator**, and the only division is by two.
///
/// Three facts, each arithmetic in `Z[ζ₈]` rather than in floats:
///
/// - `(ζ₈ + ζ₈⁻¹)² = 2`, so `√2` is an element of the ring;
/// - it is not a rational number, so it is genuinely a surd and the ring genuinely holds it;
/// - `2H = (ζ₈ + ζ₈⁻¹)[[1,1],[1,-1]]`, and its square is `4I` -- which is `(2H)² = 4H²` and uses the first fact.
#[maph(subject = crate::subject::Algebra)]
fn the_surd_is_a_denominator() {
    let root_two = root_two();
    let squared = root_two.multiply(&root_two);
    assert!(
        is_whole(&squared, 2),
        "the element (zeta + zeta^-1) does not square to two"
    );
    assert!(
        !is_whole(&root_two, 0) && root_two.as_rational().is_none(),
        "the square root of two was said to be rational"
    );

    // 2H, the numerator, and its square: 4I because H is its own inverse
    let scale = root_two;
    let numerator = [[scale, scale], [scale, scale.neg()]];
    let mut square = [[Amplitude::zero(); 2]; 2];
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            let mut sum = Amplitude::zero();
            let mut inner = 0usize;
            while inner < 2 {
                sum = sum.add(&numerator[row][inner].multiply(&numerator[inner][column]));
                inner += 1;
            }
            square[row][column] = sum;
            column += 1;
        }
        row += 1;
    }
    let four = Amplitude::one().scale(4);
    let zero = Amplitude::zero();
    let expected = [[four, zero], [zero, four]];
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            assert!(
                crate::matrix::same_elem(&square[row][column], &expected[row][column]),
                "(2H)^2 is not 4I, so H is not its own inverse"
            );
            column += 1;
        }
        row += 1;
    }
}

/// Every word of depth up to three keeps the state exact: `a ā + b b̄ = 4^h`, where `h` is the Hadamard count.
///
/// `5 + 25 + 125 = 155` words, and the check is the *integer* `4^h` on the nose rather than a tolerance. The scale is
/// the count by construction, so what this earns is that the numerators never lose the property: no gate introduces a
/// denominator, and no word makes the pair irrational in a way that the sum should hide.
#[maph(subject = crate::subject::Algebra)]
fn the_norm_is_the_hadamard_count() {
    let mut depth = 1usize;
    while depth <= 3 {
        let mut total = 1usize;
        let mut power = 0usize;
        while power < depth {
            total *= 5;
            power += 1;
        }
        let mut code = 0usize;
        while code < total {
            let mut state = ZERO;
            let mut hadamards = 0u32;
            let mut rest = code;
            let mut place = 0usize;
            while place < depth {
                let gate = rest % 5;
                rest /= 5;
                if gate == 0 {
                    hadamards += 1;
                }
                state = apply(&state, gate);
                place += 1;
            }
            assert!(
                state.scale == hadamards,
                "the scale is not the number of Hadamards in the word"
            );
            match squared_norm(&state) {
                Some(norm) => assert!(
                    norm == four_to(hadamards),
                    "the state's norm is not 4 to the Hadamard count, so the amplitudes are not a state"
                ),
                None => panic!("a state's norm was not rational, so it is not a norm"),
            }
            code += 1;
        }
        depth += 1;
    }
}
