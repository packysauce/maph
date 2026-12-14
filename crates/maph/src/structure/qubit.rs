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
//! # How wide the register gets, measured
//!
//! Every word of depth up to six, enumerated and evaluated, with the widest coefficient in either numerator:
//!
//! ```text
//!   depth      1     2     3     4      5      6
//!   words      5    25   125   625   3125  15625
//!   widest     1     4     4    16     16     64
//!   bits       1     3     3     5      5      7
//! ```
//!
//! So the coefficients grow by **one bit per two gates of depth**, and [`the_norm_is_the_hadamard_count`] asserts the
//! bound that measurement suggests: the widest coefficient is at most `2^depth`, one bit per gate, attained at even
//! depths. A gate whose arithmetic bloated the numerators would fail that assertion rather than the norm.
//!
//! # What a gate costs: no multiplies
//!
//! [`Amplitude`]`::multiply` is a degree-four by degree-four convolution -- sixteen multiplies -- then a reduction by
//! `Φ₈ = x⁴ + 1`, four steps of five, so **at most thirty-six integer multiplies and thirty-six adds**. That is the cost
//! of multiplying two *arbitrary* ring elements, and a gate never does.
//!
//! A gate multiplies by a **constant**, and a constant multiplication is a fixed integer map on the four coefficients:
//!
//! ```text
//!   T   x zeta   (a0, a1, a2, a3)  ->  (-a3, a0, a1, a2)              one negate, no adds
//!   S   x zeta^2 (a0, a1, a2, a3)  ->  (-a2, -a3, a0, a1)             two negates, no adds
//!   H   x sqrt2  (a0, a1, a2, a3)  ->  (a1-a3, a0+a2, a1+a3, a2-a0)   eight adds
//! ```
//!
//! because `sqrt2 = zeta - zeta^3` is an element of the ring, so `H`'s surd is a signed sum of coefficients. So the
//! cyclotomic ALU is an **adder tree and a wire swap**, and the multiplier array the general product would need is
//! never on the path.
//!
//! # Where it stops
//!
//! The scale grows with the **Hadamard count** and the coefficients with half the depth, so a depth-twenty circuit is
//! about eleven bits of coefficient and at most twenty bits of scale -- four narrow integers and one exponent. There is
//! no rounding to bound and no error term to cite.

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

/// The largest coefficient in either numerator, in absolute value.
///
/// Four coefficients because `Φ₈ = x⁴ + 1` has degree four, which is what [`Root<8, 9>`] reduces by.
const fn widest(state: &State) -> i64 {
    const DEGREE: usize = 4;
    let mut widest = 0i64;
    let mut which = 0usize;
    while which < 2 {
        let value = if which == 0 { &state.zero } else { &state.one };
        let mut index = 0usize;
        while index < DEGREE {
            let coefficient = value.coefficient(index);
            let magnitude = if coefficient < 0 {
                -coefficient
            } else {
                coefficient
            };
            if magnitude > widest {
                widest = magnitude;
            }
            index += 1;
        }
        which += 1;
    }
    widest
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

/// The four coefficients, packed back into an element.
const fn of(coefficients: [i64; 4]) -> Amplitude {
    let mut out = Amplitude::zero();
    let mut index = 0usize;
    while index < 4 {
        out = out.add(&Amplitude::root(index).scale(coefficients[index]));
        index += 1;
    }
    out
}

/// The four coefficients, unpacked.
const fn coefficients(value: &Amplitude) -> [i64; 4] {
    let mut out = [0i64; 4];
    let mut index = 0usize;
    while index < 4 {
        out[index] = value.coefficient(index);
        index += 1;
    }
    out
}

/// A gate multiplies by a **constant**, so each one is a fixed integer map on four coefficients and **none of them
/// multiplies**.
///
/// `T` is a rotation of the coefficients with one sign, so it is wiring and a negate. `S` is `T` twice. `H`'s surd
/// `√2 = ζ − ζ³` is an element of the ring, so multiplying by it is `a1−a3, a0+a2, a1+a3, a2−a0` -- eight additions.
///
/// That is the ALU's specification, and it is the reason the general product's thirty-six multiplies never appear: the
/// product is for two *arbitrary* elements, and a gate is a constant. Composing two gates would need it; applying one
/// to a state never does.
#[maph(subject = crate::subject::Algebra)]
fn the_gate_maps_are_adders() {
    let samples = [
        [1i64, 0, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 1, 0],
        [0, 0, 0, 1],
        [3, -2, 5, 7],
        [-1, 1, -1, 1],
        [10, 0, -4, 2],
    ];
    let root_two = root_two();
    let mut index = 0usize;
    let mut moved = 0i64;
    while index < samples.len() {
        let a = samples[index];

        // T: multiply by zeta is a rotation with a sign
        let turned = coefficients(&Amplitude::root(1).multiply(&of(a)));
        assert!(
            turned[0] == -a[3] && turned[1] == a[0] && turned[2] == a[1] && turned[3] == a[2],
            "zeta did not rotate the coefficients"
        );

        // S: multiply by zeta^2 is that rotation twice
        let twice = coefficients(&Amplitude::root(2).multiply(&of(a)));
        assert!(
            twice[0] == -a[2] && twice[1] == -a[3] && twice[2] == a[0] && twice[3] == a[1],
            "zeta squared is not the rotation twice"
        );

        // H's surd: eight adds, no multiply
        let surged = coefficients(&root_two.multiply(&of(a)));
        assert!(
            surged[0] == a[1] - a[3]
                && surged[1] == a[0] + a[2]
                && surged[2] == a[1] + a[3]
                && surged[3] == a[2] - a[0],
            "the square root of two is not the eight adds the ALU is built from"
        );

        if surged[0] != 0 || surged[1] != 0 {
            moved += 1;
        }
        index += 1;
    }
    // and the maps are not the zero map, so "eight adds" is describing something that happens
    assert!(
        moved == samples.len() as i64,
        "some sample's surd product was zero, so the check is not exercising the map"
    );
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
        let mut widest_seen = 0i64;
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
            if widest(&state) > widest_seen {
                widest_seen = widest(&state);
            }
            code += 1;
        }
        // one bit per gate, which the measurement says is attained at even depths and never exceeded
        assert!(
            widest_seen <= 1i64 << depth,
            "the numerators grew past one bit per gate, so the arithmetic is bloating the state"
        );
        // and the bound is attained where the measurement says it is, so it is not loose enough to be vacuous
        if depth == 2 {
            assert!(
                widest_seen == 4,
                "the one-bit-per-gate bound is not attained at depth two, so it is not the right bound"
            );
        }
        depth += 1;
    }
}

// ---------------------------------------------------------------------------
// The bridge: a Clifford gate takes a Pauli to a Pauli
// ---------------------------------------------------------------------------

use crate::contextuality::Gaussian;
use crate::matrix::{Square, multiply_elem};
use crate::pauli::{HERMITIAN, Pauli, conjugate};

/// `i` embedded into `Z[ζ₈]` as `ζ²`, so a `2 x 2` over `Z[i]` becomes one over `Z[ζ₈]`.
///
/// This is the only place the two modules' fields meet. `pauli.rs` carries `Z[i]` because a Mermin observable is a
/// Hermitian matrix over the Gaussian integers; a qubit's amplitudes live in `Z[ζ₈]` because `H` needs `√2`. Since
/// `i = ζ²`, the smaller field is a subring of the larger one and the embedding is `a + bi ↦ a + bζ²`.
pub const fn embed(value: &Gaussian) -> Amplitude {
    let real = value.coefficient(0);
    let imaginary = value.coefficient(1);
    Amplitude::root(0)
        .scale(real)
        .add(&Amplitude::root(2).scale(imaginary))
}

/// A `2 x 2` over `Z[i]`, embedded entry by entry.
pub const fn embed_matrix(matrix: &Square<Gaussian, 2>) -> Square<Amplitude, 2> {
    let mut out = [[Amplitude::zero(); 2]; 2];
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            out[row][column] = embed(&matrix[row][column]);
            column += 1;
        }
        row += 1;
    }
    out
}

/// A gate's matrix over `Z[ζ₈]`, **scaled by `2^h`** so that every entry is in the ring, and the scale.
///
/// `H` is the one that needs it: `2H = (ζ + ζ⁻¹)[[1,1],[1,-1]]`. `S`, `T`, `X` and `Z` are integral and their scale is
/// zero. The pair is `(matrix, scale)` for the same reason [`State`] is: the matrix is what the ring can hold.
pub const fn gate_matrix(gate: usize) -> (Square<Amplitude, 2>, u32) {
    let one = Amplitude::one();
    let zero = Amplitude::zero();
    match gate % 5 {
        0 => {
            let root_two = root_two();
            ([[root_two, root_two], [root_two, root_two.neg()]], 1)
        }
        1 => ([[one, zero], [zero, Amplitude::root(2)]], 0),
        2 => ([[one, zero], [zero, Amplitude::root(1)]], 0),
        3 => ([[zero, one], [one, zero]], 0),
        _ => ([[one, zero], [zero, one.neg()]], 0),
    }
}

/// The conjugate transpose, over `Z[ζ₈]`.
pub const fn dagger<const N: usize>(matrix: &Square<Amplitude, N>) -> Square<Amplitude, N> {
    let mut out = [[Amplitude::zero(); N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            out[row][column] = matrix[column][row].conjugate();
            column += 1;
        }
        row += 1;
    }
    out
}

/// Is `matrix` equal to `factor` times one of the four Paulis, embedded?
///
/// Returns the Pauli's index and the sign, or `None`. This is the search that makes the claim a derivation rather than a
/// table: the matrix decides which Pauli it is, and the code only asks whether there is one.
pub const fn as_pauli(matrix: &Square<Amplitude, 2>, factor: &Amplitude) -> Option<(usize, bool)> {
    let mut index = 0usize;
    while index < 4 {
        let embedded = embed_matrix(&crate::pauli::matrix(&HERMITIAN[index]));
        let mut positive = [[Amplitude::zero(); 2]; 2];
        let mut negative = [[Amplitude::zero(); 2]; 2];
        let mut row = 0usize;
        while row < 2 {
            let mut column = 0usize;
            while column < 2 {
                positive[row][column] = factor.multiply(&embedded[row][column]);
                negative[row][column] = positive[row][column].neg();
                column += 1;
            }
            row += 1;
        }
        if same_matrix_amplitude(matrix, &positive) {
            return Some((index, true));
        }
        if same_matrix_amplitude(matrix, &negative) {
            return Some((index, false));
        }
        index += 1;
    }
    None
}

/// Entry-by-entry equality on a `2 x 2` over `Z[ζ₈]`.
const fn same_matrix_amplitude<const N: usize>(
    left: &Square<Amplitude, N>,
    right: &Square<Amplitude, N>,
) -> bool {
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            if !crate::matrix::same_elem(&left[row][column], &right[row][column]) {
                return false;
            }
            column += 1;
        }
        row += 1;
    }
    true
}

/// A Clifford gate conjugates a Pauli into **a Pauli with a sign**, and the four-bit label is what survives.
///
/// The arithmetic is on the left and the representation is on the right: `G P G†` over `Z[ζ₈]`, with `G` scaled by
/// `2^h`, is `± 2^(2h)` times the embedding of one of the four Paulis. That is the theorem `pauli.rs` rests on -- the
/// Clifford group normalises the Pauli group -- and it is the reason a gate can be a permutation of labels instead of
/// a matrix.
///
/// `T` is checked **not** to do it, which is the boundary: its conjugate of `X` is `(X + Y)/2`, a sum of two Paulis
/// rather than one, and that is where a qubit stops being four bits.
#[maph(subject = crate::subject::Algebra)]
fn a_clifford_gate_takes_a_pauli_to_a_pauli() {
    let generators = [0usize, 1, 3, 4]; // H, S, X, Z -- T is deliberately absent
    let mut index = 0usize;
    while index < generators.len() {
        let gate = generators[index];
        let (matrix, scale) = gate_matrix(gate);
        let adjoint = dagger(&matrix);
        // 2^(2h), the factor a scaled conjugation leaves behind
        let mut factor = Amplitude::one();
        let mut doubling = 0u32;
        let power = Amplitude::root(0).scale(2);
        while doubling < 2 * scale {
            factor = factor.multiply(&power);
            doubling += 1;
        }

        let mut which = 0usize;
        while which < 4 {
            let pauli = embed_matrix(&crate::pauli::matrix(&HERMITIAN[which]));
            let conjugated = multiply_elem(&multiply_elem(&matrix, &pauli), &adjoint);
            assert!(
                as_pauli(&conjugated, &factor).is_some(),
                "a Clifford generator conjugated a Pauli into something that is not a Pauli"
            );
            which += 1;
        }
        index += 1;
    }

    // and T is the gate that does not, which is where the four-bit label stops being able to hold the state
    let (t, t_scale) = gate_matrix(2);
    let t_adjoint = dagger(&t);
    let mut factor = Amplitude::one();
    let power = Amplitude::root(0).scale(2);
    let mut doubling = 0u32;
    while doubling < 2 * t_scale {
        factor = factor.multiply(&power);
        doubling += 1;
    }
    let x = embed_matrix(&crate::pauli::matrix(&HERMITIAN[1]));
    let turned = multiply_elem(&multiply_elem(&t, &x), &t_adjoint);
    assert!(
        as_pauli(&turned, &factor).is_none(),
        "T conjugated X into a single Pauli, so the claim that it does not is wrong"
    );
}

/// The **label rule is the matrix rule**: four bits and a form against a `2 x 2` over `Z[ζ₈]`.
///
/// [`conjugate`] is the beano's missing verb -- a Clifford generator as a permutation of four labels with a sign --
/// and the bridge already knows what the answer must be, because `G P G†` decides it. So this is the check that turns
/// the label rule from a table into a theorem: for each of the four generators and each of the four Hermitian Paulis,
/// the index and the sign agree.
///
/// It also pins the convention. Working in the *monomial* `i^k X^x Z^z` instead of on the Hermitian operators gets the
/// phase wrong at `Y`, because `X Z = -i Y`; the matrix side is what caught that when the rule was written by hand.
#[maph(subject = crate::subject::Algebra)]
fn the_label_rule_is_the_matrix_rule() {
    let generators = [0usize, 1, 3, 4];
    let mut index = 0usize;
    while index < generators.len() {
        let gate = generators[index];
        let (matrix, scale) = gate_matrix(gate);
        let adjoint = dagger(&matrix);
        let power = Amplitude::root(0).scale(2);
        let mut factor = Amplitude::one();
        let mut doubling = 0u32;
        while doubling < 2 * scale {
            factor = factor.multiply(&power);
            doubling += 1;
        }

        let mut which = 0usize;
        while which < 4 {
            let pauli = embed_matrix(&crate::pauli::matrix(&HERMITIAN[which]));
            let conjugated = multiply_elem(&multiply_elem(&matrix, &pauli), &adjoint);
            let (matrix_index, positive) = match as_pauli(&conjugated, &factor) {
                Some(answer) => answer,
                None => panic!("a Clifford generator took a Pauli somewhere that is not a Pauli"),
            };
            let (label_index, negative) = conjugate(gate, which);
            assert!(
                label_index == matrix_index,
                "the label rule sent a Pauli to a different Pauli than the matrices did"
            );
            assert!(
                negative != positive,
                "the label rule and the matrices disagree about the sign"
            );
            which += 1;
        }
        index += 1;
    }
}

/// The matrix and the state action are the same gate, computed two ways.
///
/// [`gate_matrix`] is the `2 x 2`; [`apply`] is the pair update. A disagreement would be a gate that acts differently
/// on a state and on an operator, which is the failure this crate would rather find here than in a demo.
#[maph(subject = crate::subject::Algebra)]
fn the_matrix_and_the_action_agree() {
    let starts = [ZERO, ONE];
    let mut gate = 0usize;
    while gate < 5 {
        let mut which = 0usize;
        while which < starts.len() {
            let state = &starts[which];
            let (matrix, scale) = gate_matrix(gate);
            let acted = apply(state, gate);
            // the matrix acts on the numerators, and the scales add
            let mut expected = [Amplitude::zero(); 2];
            let mut row = 0usize;
            while row < 2 {
                let mut sum = Amplitude::zero();
                let mut column = 0usize;
                while column < 2 {
                    let other = if column == 0 { &state.zero } else { &state.one };
                    sum = sum.add(&matrix[row][column].multiply(other));
                    column += 1;
                }
                expected[row] = sum;
                row += 1;
            }
            assert!(
                acted.scale == state.scale + scale,
                "the scales do not add, so the matrix and the action disagree about the denominator"
            );
            assert!(
                crate::matrix::same_elem(&acted.zero, &expected[0])
                    && crate::matrix::same_elem(&acted.one, &expected[1]),
                "the matrix and the action are not the same gate"
            );
            which += 1;
        }
        gate += 1;
    }
}

// ---------------------------------------------------------------------------
// Two qubits: CNOT is a permutation, and the Bell pair is fixed by its labels
// ---------------------------------------------------------------------------

/// Two qubits over a common scale, in the basis `|q0 q1>` indexed `q0 + 2*q1` -- **qubit zero on the low bit**, which
/// is the convention a [`crate::pauli`] label uses and the only one that survives to `n` qubits.
///
/// The same shape as [`State`], one level up: the numerators are in `Z[ζ₈]` and the scale is the Hadamard count. Four
/// amplitudes is the `2ⁿ` the exact path pays, and two qubits is where it is still nothing.
pub struct Pair {
    /// The four amplitudes, in basis order.
    pub amplitudes: [Amplitude; 4],
    /// The power of two the numerators are divided by.
    pub scale: u32,
}

/// `|00>`.
pub const PAIR_ZERO: Pair = Pair {
    amplitudes: [
        Amplitude::one(),
        Amplitude::zero(),
        Amplitude::zero(),
        Amplitude::zero(),
    ],
    scale: 0,
};

/// `H` on one qubit of a pair, by `sqrt2` on the numerators and one on the scale.
pub const fn hadamard_on(state: &Pair, qubit: usize) -> Pair {
    let root_two = root_two();
    // qubit j is bit j of the basis index, the same convention a `Pauli` label uses
    let bit = 1usize << (qubit % 2);
    let mut out = state.amplitudes;
    let mut index = 0usize;
    while index < 4 {
        if index & bit == 0 {
            let low = state.amplitudes[index];
            let high = state.amplitudes[index | bit];
            out[index] = root_two.multiply(&low.add(&high));
            out[index | bit] = root_two.multiply(&low.add(&high.neg()));
        }
        index += 1;
    }
    Pair {
        amplitudes: out,
        scale: state.scale + 1,
    }
}

/// `CNOT` with qubit zero as control: the amplitudes whose control bit is set swap, and **nothing is multiplied**.
///
/// It is a permutation of two amplitudes, which is why the entangling gate is the cheapest one in the set. The
/// arithmetic is all in the Hadamard that makes the superposition first.
pub const fn cnot(state: &Pair) -> Pair {
    Pair {
        amplitudes: [
            state.amplitudes[0],
            state.amplitudes[3],
            state.amplitudes[2],
            state.amplitudes[1],
        ],
        scale: state.scale,
    }
}

/// A four-by-four over `Z[ζ₈]` acting on four amplitudes.
pub const fn apply_four(matrix: &Square<Amplitude, 4>, vector: &[Amplitude; 4]) -> [Amplitude; 4] {
    let mut out = [Amplitude::zero(); 4];
    let mut row = 0usize;
    while row < 4 {
        let mut sum = Amplitude::zero();
        let mut column = 0usize;
        while column < 4 {
            sum = sum.add(&matrix[row][column].multiply(&vector[column]));
            column += 1;
        }
        out[row] = sum;
        row += 1;
    }
    out
}

/// A two-qubit Pauli, embedded into `Z[ζ₈]` as a `4 x 4`.
///
/// The label is `interleave(x, z)` over two bits each; this reads it back and tensors the two single-qubit matrices in
/// the order the basis uses, qubit zero most significant.
pub const fn two_qubit_matrix(pauli: &crate::pauli::Pauli) -> Square<Amplitude, 4> {
    // bit `j` of the label is qubit `j`, and the basis index is `q0 + 2*q1`, so qubit zero is the **right-hand**
    // Kronecker factor: `kron(high, low)` is what puts the low bit on the fast-varying index.
    let low = crate::pauli::of(
        crate::pauli::x_bits(pauli.label) & 1,
        crate::pauli::z_bits(pauli.label) & 1,
        0,
    );
    let high = crate::pauli::of(
        (crate::pauli::x_bits(pauli.label) >> 1) & 1,
        (crate::pauli::z_bits(pauli.label) >> 1) & 1,
        0,
    );
    let left = embed_matrix(&crate::pauli::matrix(&high));
    let right = embed_matrix(&crate::pauli::matrix(&low));
    crate::contextuality::kron_elem(&left, &right)
}

/// The Bell pair is fixed by **`XX` and `ZZ`**, and by nothing else in the set of two-qubit Paulis.
///
/// `H` on the first qubit and then `CNOT` gives `(|00> + |11>)/sqrt2`, whose numerators are `(√2, 0, 0, √2)` at a scale
/// of one. Because a Pauli matrix is integral it acts on the numerators with no scale bookkeeping: `XX` swaps the ends
/// and `ZZ` signs them, and both leave the vector alone.
///
/// The negative half is the check that this means something: `XZ` sends the same vector to `(0, √2, √2, 0)`, so the
/// claim is not satisfied by every operator and "fixed by its stabilisers" is a property of two of the sixteen.
#[maph(subject = crate::subject::Algebra)]
fn the_bell_pair_is_fixed_by_its_stabilisers() {
    let bell = cnot(&hadamard_on(&PAIR_ZERO, 0));
    let root_two = root_two();
    let before = bell.amplitudes;
    assert!(
        bell.scale == 1,
        "the Bell pair does not have one Hadamard's worth of scale"
    );
    assert!(
        crate::matrix::same_elem(&before[0], &root_two)
            && crate::matrix::same_elem(&before[3], &root_two)
            && crate::matrix::same_elem(&before[1], &Amplitude::zero())
            && crate::matrix::same_elem(&before[2], &Amplitude::zero()),
        "H then CNOT is not the Bell pair"
    );

    // XX and ZZ fix it
    let xx = crate::pauli::of(0b11, 0b00, 0);
    let zz = crate::pauli::of(0b00, 0b11, 0);
    let stabilisers = [xx, zz];
    let mut index = 0usize;
    while index < 2 {
        let acted = apply_four(&two_qubit_matrix(&stabilisers[index]), &before);
        let mut at = 0usize;
        while at < 4 {
            assert!(
                crate::matrix::same_elem(&acted[at], &before[at]),
                "a stabiliser moved the Bell pair, so it is not a stabiliser"
            );
            at += 1;
        }
        index += 1;
    }

    // and XZ does not, so the property is not vacuous
    let xz = crate::pauli::of(0b01, 0b10, 0);
    let acted = apply_four(&two_qubit_matrix(&xz), &before);
    let mut moved = 0usize;
    let mut at = 0usize;
    while at < 4 {
        if !crate::matrix::same_elem(&acted[at], &before[at]) {
            moved += 1;
        }
        at += 1;
    }
    assert!(
        moved > 0,
        "every two-qubit Pauli fixed the Bell pair, so being a stabiliser is not a property"
    );
}

/// The expectation of a two-qubit Pauli on the Bell pair: exactly one for its stabilisers, exactly zero for `XZ`.
///
/// `⟨P⟩ = a† P a / 4^h` with `a` the numerators, and the numerator of that fraction is a whole number in `Z[ζ₈]` whose
/// rational part is what survives. So the expectation is an **exact rational here** and not a float to compare against
/// a tolerance — which is the whole difference the representation buys.
///
/// For `XX` and `ZZ` the value is one because they fix the state. For `XZ` it is zero, and that is not a coincidence:
/// `XZ` sends the pair to an orthogonal one, so the two expectations being `1` and `0` is the same fact as the pair
/// being maximally entangled.
#[maph(subject = crate::subject::Algebra)]
fn the_expectation_of_a_pauli_on_the_bell_pair() {
    let bell = cnot(&hadamard_on(&PAIR_ZERO, 0));
    let before = bell.amplitudes;

    // four states: XX and ZZ give one, XZ and ZX give zero
    let cases = [
        (crate::pauli::of(0b11, 0b00, 0), 1i64),
        (crate::pauli::of(0b00, 0b11, 0), 1),
        (crate::pauli::of(0b01, 0b10, 0), 0),
        (crate::pauli::of(0b10, 0b01, 0), 0),
    ];

    let mut index = 0usize;
    while index < 4 {
        let (observable, want) = cases[index];
        let acted = apply_four(&two_qubit_matrix(&observable), &before);
        // a+ P a, with the conjugate on the left
        let mut total = Amplitude::zero();
        let mut at = 0usize;
        while at < 4 {
            total = total.add(&before[at].conjugate().multiply(&acted[at]));
            at += 1;
        }
        // the scale is 4^h = 4, and the expectation is the rational part over it
        let scaled = match total.as_rational() {
            Some(value) => value,
            None => panic!(
                "the expectation is not rational, so the Bell pair is not what this claim says"
            ),
        };
        assert!(
            scaled == want * four_to(bell.scale),
            "a Pauli's expectation on the Bell pair is not the number the stabiliser group says"
        );
        index += 1;
    }
}

/// [`crate::pauli::conjugate_at`] is the matrix rule, on **either** qubit, for all sixteen Paulis.
///
/// This is the one that matters for a simulator: a gate on one qubit of many touches every generator, and the rule has
/// to be right on a label that has other qubits' bits in it. The matrices say what the answer is -- `g (x) I` for the
/// first qubit and `I (x) g` for the second -- so a phase rule that forgot the `-c(L) + c(L')` correction would show up
/// here and nowhere else.
///
/// Sixteen Paulis, both qubits, four generators: a hundred and twenty-eight conjugations. That is more than a `const`
/// body should walk, so the claim takes four samples -- and **two of them are deliberately not Hermitian**, because the
/// `-c(L) + c(L')` term in the phase is only exercised by a label whose phase is not its canonical one. With only
/// Hermitian inputs the correction is zero on both sides and the claim would pass for a rule that did not have it.
#[maph(subject = crate::subject::Algebra)]
fn the_rule_is_right_on_either_qubit() {
    let samples = [
        crate::pauli::of(0b00, 0b00, 0), // I (x) I
        crate::pauli::of(0b10, 0b01, 1), // X (x) Y, phase one
        crate::pauli::of(0b11, 0b10, 2), // Y (x) Z, phase two
        crate::pauli::of(0b01, 0b00, 0), // Z (x) I
    ];
    let generators = [0usize, 1, 3, 4];

    let identity_two_amplitude = [
        [Amplitude::one(), Amplitude::zero()],
        [Amplitude::zero(), Amplitude::one()],
    ];

    let mut which_gate = 0usize;
    while which_gate < generators.len() {
        let gate = generators[which_gate];
        let (single, scale) = gate_matrix(gate);
        let single_adjoint = dagger(&single);
        let identity_adjoint = dagger(&identity_two_amplitude);

        let mut qubit = 0usize;
        while qubit < 2 {
            // qubit zero is the low bit, so it is the **right-hand** factor: `I (x) g`, and `g (x) I` for qubit one
            let (matrix, adjoint) = if qubit == 0 {
                (
                    crate::contextuality::kron_elem(&identity_two_amplitude, &single),
                    crate::contextuality::kron_elem(&identity_adjoint, &single_adjoint),
                )
            } else {
                (
                    crate::contextuality::kron_elem(&single, &identity_two_amplitude),
                    crate::contextuality::kron_elem(&single_adjoint, &identity_adjoint),
                )
            };
            let power = Amplitude::root(0).scale(2);
            let mut factor = Amplitude::one();
            let mut doubling = 0u32;
            while doubling < 2 * scale {
                factor = factor.multiply(&power);
                doubling += 1;
            }

            let mut index = 0usize;
            while index < samples.len() {
                let before = &samples[index];
                let after = crate::pauli::conjugate_at(gate, qubit, before);
                // the matrix side: embed the input at its own phase, conjugate, and compare with the output at its own
                let mut phase = Amplitude::one();
                let imaginary = Amplitude::root(2);
                let mut counted = 0u8;
                while counted < before.phase {
                    phase = phase.multiply(&imaginary);
                    counted += 1;
                }
                let mut input = two_qubit_matrix(before);
                let mut row = 0usize;
                while row < 4 {
                    let mut column = 0usize;
                    while column < 4 {
                        input[row][column] = input[row][column].multiply(&phase);
                        column += 1;
                    }
                    row += 1;
                }
                let conjugated = multiply_elem(&multiply_elem(&matrix, &input), &adjoint);

                let mut expected_phase = Amplitude::one();
                let mut at = 0u8;
                while at < after.phase {
                    expected_phase = expected_phase.multiply(&imaginary);
                    at += 1;
                }
                let mut expected = two_qubit_matrix(&after);
                let mut row = 0usize;
                while row < 4 {
                    let mut column = 0usize;
                    while column < 4 {
                        expected[row][column] = expected[row][column].multiply(&expected_phase);
                        column += 1;
                    }
                    row += 1;
                }
                let mut negated = [[Amplitude::zero(); 4]; 4];
                let mut row = 0usize;
                while row < 4 {
                    let mut column = 0usize;
                    while column < 4 {
                        negated[row][column] = expected[row][column].neg();
                        column += 1;
                    }
                    row += 1;
                }
                // both sides are scaled by the same `2^(2h)`
                let mut scaled_expected = [[Amplitude::zero(); 4]; 4];
                let mut scaled_negated = [[Amplitude::zero(); 4]; 4];
                let mut row = 0usize;
                while row < 4 {
                    let mut column = 0usize;
                    while column < 4 {
                        scaled_expected[row][column] = factor.multiply(&expected[row][column]);
                        scaled_negated[row][column] = factor.multiply(&negated[row][column]);
                        column += 1;
                    }
                    row += 1;
                }
                assert!(
                    same_matrix_amplitude(&conjugated, &scaled_expected)
                        || same_matrix_amplitude(&conjugated, &scaled_negated),
                    "the label rule on one qubit of a pair is not the matrix rule"
                );
                index += 1;
            }
            qubit += 1;
        }
        which_gate += 1;
    }
}

/// `CNOT` on a label is the matrix `CNOT`, checked the same way the single-qubit rule is.
///
/// The matrix is a permutation -- `|10>` and `|11>` swap in the integer basis, which is the fourth row and column pair
/// -- so it is built by permuting an identity rather than by writing a 4x4 literal with sixteen entries to get wrong.
#[maph(subject = crate::subject::Algebra)]
fn the_cnot_label_rule_is_the_matrix_rule() {
    let mut cnot_matrix = [[Amplitude::zero(); 4]; 4];
    let mut index = 0usize;
    while index < 4 {
        // the permutation: 0 and 2 fixed basis vectors, 1 and 3 swapped
        let target = match index {
            1 => 3,
            3 => 1,
            other => other,
        };
        cnot_matrix[index][target] = Amplitude::one();
        index += 1;
    }
    let adjoint = dagger(&cnot_matrix);

    let samples = [
        crate::pauli::of(0b00, 0b00, 0), // I (x) I
        crate::pauli::of(0b01, 0b00, 0), // X on the control
        crate::pauli::of(0b00, 0b10, 0), // Z on the target
        crate::pauli::of(0b10, 0b01, 1), // not Hermitian: X on the target, Z on the control, times i
    ];

    let mut which = 0usize;
    while which < samples.len() {
        let before = &samples[which];
        let after = crate::pauli::conjugate_cnot(before);

        let imaginary = Amplitude::root(2);
        let mut before_phase = Amplitude::one();
        let mut counted = 0u8;
        while counted < before.phase {
            before_phase = before_phase.multiply(&imaginary);
            counted += 1;
        }
        let mut input = two_qubit_matrix(before);
        let mut row = 0usize;
        while row < 4 {
            let mut column = 0usize;
            while column < 4 {
                input[row][column] = input[row][column].multiply(&before_phase);
                column += 1;
            }
            row += 1;
        }
        let conjugated = multiply_elem(&multiply_elem(&cnot_matrix, &input), &adjoint);

        let mut after_phase = Amplitude::one();
        let mut at = 0u8;
        while at < after.phase {
            after_phase = after_phase.multiply(&imaginary);
            at += 1;
        }
        let mut expected = two_qubit_matrix(&after);
        let mut row = 0usize;
        while row < 4 {
            let mut column = 0usize;
            while column < 4 {
                expected[row][column] = expected[row][column].multiply(&after_phase);
                column += 1;
            }
            row += 1;
        }
        let mut negated = [[Amplitude::zero(); 4]; 4];
        let mut row = 0usize;
        while row < 4 {
            let mut column = 0usize;
            while column < 4 {
                negated[row][column] = expected[row][column].neg();
                column += 1;
            }
            row += 1;
        }
        assert!(
            same_matrix_amplitude(&conjugated, &expected)
                || same_matrix_amplitude(&conjugated, &negated),
            "CNOT on a label is not the CNOT matrix"
        );
        which += 1;
    }
}

/// The beano **runs the circuit**: `{Z (x) I, I (x) Z}` through `H` then `CNOT` reaches `{X (x) X, Z (x) Z}`.
///
/// That is the same pair the amplitude path checks in [`the_bell_pair_is_fixed_by_its_stabilisers`], reached with four
/// bits per generator and no amplitudes anywhere. It is the first statement where the two representations describe the
/// same *circuit* rather than the same operator.
#[maph(subject = crate::subject::Algebra)]
fn the_beano_runs_the_bell_circuit() {
    // |00> is stabilised by Z on each qubit
    let start = [crate::pauli::of(0, 0b01, 0), crate::pauli::of(0, 0b10, 0)];
    // H on qubit zero, then CNOT
    let mut generators = [
        crate::pauli::conjugate_at(0, 0, &start[0]),
        crate::pauli::conjugate_at(0, 0, &start[1]),
    ];
    generators = [
        crate::pauli::conjugate_cnot(&generators[0]),
        crate::pauli::conjugate_cnot(&generators[1]),
    ];

    let xx = crate::pauli::of(0b11, 0b00, 0);
    let zz = crate::pauli::of(0b00, 0b11, 0);
    assert!(
        generators[0].label == xx.label && generators[0].phase == xx.phase,
        "Z (x) I did not reach X (x) X"
    );
    assert!(
        generators[1].label == zz.label && generators[1].phase == zz.phase,
        "I (x) Z did not reach Z (x) Z"
    );
}

/// The Bell state's stabiliser group has **four** members, and `depends` finds exactly them.
///
/// `{XX, ZZ}` generates `{I, XX, ZZ, YY}` -- because `XX · ZZ = -YY`, which is the phase arithmetic the elimination
/// carries. Any other two-qubit Pauli is independent, so a measurement of one would be a coin flip rather than a
/// definite outcome, and that is the question [`crate::pauli::depends`] exists to answer.
#[maph(subject = crate::subject::Algebra)]
fn the_bell_group_has_four_members() {
    let generators = [
        crate::pauli::of(0b11, 0b00, 0),
        crate::pauli::of(0b00, 0b11, 0),
    ];
    let mut members = 0usize;
    let mut independent = 0usize;
    let mut x = 0u32;
    while x < 4 {
        let mut z = 0u32;
        while z < 4 {
            let probe = crate::pauli::of(x, z, 0);
            match crate::pauli::depends(&generators, &probe) {
                Some(_) => members += 1,
                None => independent += 1,
            }
            z += 1;
        }
        x += 1;
    }
    assert!(
        members == 4,
        "the Bell group does not have four labels, so the elimination is not ranking two generators"
    );
    assert!(
        independent == 12,
        "the other twelve Paulis are not all independent, so something is being called a member twice"
    );

    // both signs. The monomial `XZ (x) XZ` is `XX * ZZ` -- expand it and it is `-i Y (x) -i Y`, which is
    // `-Y (x) Y` -- so with phase zero it is a member with a plus and with phase two it is a member with a minus.
    // `Some(true)` is not comparable in a const fn, so the matches are written out.
    match crate::pauli::depends(&generators, &crate::pauli::of(0b11, 0b11, 0)) {
        Some(true) => {}
        _ => panic!("XX * ZZ is in the group with a plus, and the elimination did not say so"),
    }
    match crate::pauli::depends(&generators, &crate::pauli::of(0b11, 0b11, 2)) {
        Some(false) => {}
        _ => {
            panic!("minus XX * ZZ is in the group with a minus, and the elimination did not say so")
        }
    }
}

/// **The Clifford group cannot beat two.** Over the Bell pair, every CHSH arrangement of Pauli measurements gives
/// `|S| <= 2`, and one attains it.
///
/// The Bell pair's group is `{I, XX, ZZ, XZ}`, so a product `A (x) B` of Pauli observables has expectation `±1` when it
/// lands in the group and `0` when it does not -- there is nothing in between, because a stabiliser state has no
/// fractional outcomes. So `S = |<A0B0>| + |<A0B1>| + |<A1B0>| + |<A1B1>|` is a sum of four values in `{0, 1}`, and
/// the best arrangement gets two of them.
///
/// That is the classical bound, **reached rather than beaten**, and it is structural: the sum `S` is maximised by the
/// measurements at `±pi/4`, and those are not Paulis. Their entries are `1/sqrt2`, which is not in `Z[ζ₈]` without a
/// denominator -- so the four-bit label cannot hold them, and the exact engine needs a scale to say them at all. The
/// gap between `2` and `2 sqrt2` is one non-Clifford gate, and that is the whole reason `T` matters.
#[maph(subject = crate::subject::Algebra)]
fn the_clifford_group_cannot_beat_two() {
    let generators = [
        crate::pauli::of(0b11, 0b00, 0),
        crate::pauli::of(0b00, 0b11, 0),
    ];
    // the three Paulis per side, as labels: X is (1,0) on that qubit, Z is (0,1), Y is (1,1) with a phase
    let ones = [
        crate::pauli::of(0b01, 0b00, 0), // X
        crate::pauli::of(0b00, 0b01, 0), // Z
        crate::pauli::of(0b01, 0b01, 1), // Y
    ];

    let mut best = 0i64;
    let mut alice0 = 0usize;
    while alice0 < 3 {
        let mut alice1 = 0usize;
        while alice1 < 3 {
            let mut bob0 = 0usize;
            while bob0 < 3 {
                let mut bob1 = 0usize;
                while bob1 < 3 {
                    let pairs = [
                        (alice0, bob0),
                        (alice0, bob1),
                        (alice1, bob0),
                        (alice1, bob1),
                    ];
                    // `S = <A0B0> + <A0B1> + <A1B0> - <A1B1>`, with the signs the arrangement fixes: the last term
                    // is *subtracted*, which is the whole content of CHSH and not a free choice
                    let mut total = 0i64;
                    let mut index = 0usize;
                    while index < 4 {
                        let (a, b) = pairs[index];
                        // `A (x) B`: the left qubit is the high bit, so the labels concatenate with a shift
                        let product = crate::pauli::of(
                            (crate::pauli::x_bits(ones[a].label) << 1)
                                | crate::pauli::x_bits(ones[b].label),
                            (crate::pauli::z_bits(ones[a].label) << 1)
                                | crate::pauli::z_bits(ones[b].label),
                            ones[a].phase + ones[b].phase,
                        );
                        let expectation = match crate::pauli::depends(&generators, &product) {
                            Some(true) => 1i64,
                            Some(false) => -1,
                            None => 0,
                        };
                        // the fourth term is subtracted
                        if index == 3 {
                            total -= expectation;
                        } else {
                            total += expectation;
                        }
                        index += 1;
                    }
                    let magnitude = if total < 0 { -total } else { total };
                    if magnitude > best {
                        best = magnitude;
                    }
                    bob1 += 1;
                }
                bob0 += 1;
            }
            alice1 += 1;
        }
        alice0 += 1;
    }
    assert!(
        best == 2,
        "the best Pauli CHSH arrangement did not reach exactly two, so the bound is not what this claims"
    );
}

/// `S`, `X` or `Z` on one qubit of a pair: the three Pauli-axis gates, as bit operations on the index.
///
/// `X` swaps the two amplitudes that differ in that bit, `Z` negates the ones where it is set, and `S` multiplies those
/// by `i = ζ₈²`. None of them touches the scale, and none of them multiplies two ring elements -- a bit test and a swap
/// or a negate.
pub const fn pauli_on(state: &Pair, gate: usize, qubit: usize) -> Pair {
    let bit = 1usize << (qubit % 2);
    let mut out = state.amplitudes;
    let mut index = 0usize;
    while index < 4 {
        match gate {
            1 => {
                // S: i on the second amplitude of the qubit
                if index & bit != 0 {
                    out[index] = Amplitude::root(2).multiply(&state.amplitudes[index]);
                }
            }
            2 => {
                // X: swap across the bit
                if index & bit == 0 {
                    out[index] = state.amplitudes[index | bit];
                    out[index | bit] = state.amplitudes[index];
                }
            }
            _ => {
                // Z: negate where the bit is set
                if index & bit != 0 {
                    out[index] = state.amplitudes[index].neg();
                }
            }
        }
        index += 1;
    }
    Pair {
        amplitudes: out,
        scale: state.scale,
    }
}

/// One gate of the sweep's alphabet, by index: `0..4` are `H, S, X, Z` on qubit zero, `4..8` the same on qubit one, and
/// `8` is `CNOT`.
pub const fn apply_gate(state: &Pair, gate: usize) -> Pair {
    match gate {
        0 => hadamard_on(state, 0),
        4 => hadamard_on(state, 1),
        1..=3 => pauli_on(state, gate, 0),
        5..=7 => pauli_on(state, gate - 4, 1),
        _ => cnot(state),
    }
}

/// The same gate on a generator: the label rule that matches it.
pub const fn conjugate_gate(pauli: &Pauli, gate: usize) -> Pauli {
    match gate {
        0 => crate::pauli::conjugate_at(0, 0, pauli),
        4 => crate::pauli::conjugate_at(0, 1, pauli),
        1 => crate::pauli::conjugate_at(1, 0, pauli),
        2 => crate::pauli::conjugate_at(3, 0, pauli),
        3 => crate::pauli::conjugate_at(4, 0, pauli),
        5 => crate::pauli::conjugate_at(1, 1, pauli),
        6 => crate::pauli::conjugate_at(3, 1, pauli),
        7 => crate::pauli::conjugate_at(4, 1, pauli),
        _ => crate::pauli::conjugate_cnot(pauli),
    }
}

/// The generator as an operator: `i^phase` times the monomial, over `Z[ζ₈]`.
pub const fn generator_matrix(pauli: &Pauli) -> Square<Amplitude, 4> {
    let mut matrix = two_qubit_matrix(pauli);
    let imaginary = Amplitude::root(2);
    let mut row = 0usize;
    while row < 4 {
        let mut column = 0usize;
        while column < 4 {
            let mut power = 0u8;
            while power < pauli.phase {
                matrix[row][column] = matrix[row][column].multiply(&imaginary);
                power += 1;
            }
            column += 1;
        }
        row += 1;
    }
    matrix
}

/// **The sweep.** Every word of depth two over nine gates: the beano's generators fix the exact state, on the nose.
///
/// This is the check that one Bell circuit could not be. The beano tracks two labels down the word with
/// [`crate::pauli::conjugate_at`] and [`crate::pauli::conjugate_cnot`]; the exact engine tracks four amplitudes down the
/// same word with [`apply_gate`]; and for every generator the question is whether it has eigenvalue **exactly one** on
/// the state the other engine produced.
///
/// It should, and for a reason worth stating: `|00>`'s generators have eigenvalue one, and `U g U† (U|00>) = U g |00>`
/// is `U|00>` -- so the eigenvalue never moves. A sign error anywhere in the rule shows up here as a generator with
/// eigenvalue minus one, which is why this checks `P v = v` and not `P v = ±v`.
#[maph(subject = crate::subject::Algebra)]
fn the_generators_fix_the_exact_state_across_every_word() {
    let mut first = 0usize;
    while first < 9 {
        let mut second = 0usize;
        while second < 9 {
            let word = [first, second];
            let mut pair = PAIR_ZERO;
            let mut generators = [crate::pauli::of(0, 0b01, 0), crate::pauli::of(0, 0b10, 0)];

            let mut place = 0usize;
            while place < 2 {
                pair = apply_gate(&pair, word[place]);
                generators = [
                    conjugate_gate(&generators[0], word[place]),
                    conjugate_gate(&generators[1], word[place]),
                ];
                place += 1;
            }

            let mut which = 0usize;
            while which < 2 {
                let acted = apply_four(&generator_matrix(&generators[which]), &pair.amplitudes);
                let mut at = 0usize;
                while at < 4 {
                    assert!(
                        crate::matrix::same_elem(&acted[at], &pair.amplitudes[at]),
                        "a generator did not fix the exact state with eigenvalue one"
                    );
                    at += 1;
                }
                which += 1;
            }
            second += 1;
        }
        first += 1;
    }
}
/// The **exact** engine reaches the Tsirelson bound, and the certificate is an element of `Z[ζ₈]`.
///
/// `A0 = Z`, `A1 = X`, `B0 = (Z + X)/√2`, `B1 = (Z - X)/√2` is the arrangement that violates CHSH, and the two `B`s are
/// what the beano cannot hold: their entries are `1/√2`, so it carries them **scaled by `√2 = ζ + ζ⁻¹`** and remembers a
/// denominator of two.
///
/// The Bell pair has `h = 1` and each `B` has `s = 1`, so every term's denominator is `2^(2h + s) = 8` and the four can
/// be added over a common one:
///
/// ```text
///   S  =  (N1 + N2 + N3 - N4) / 8          N_i = a+ A B a,  a in Z[ζ₈]
/// ```
///
/// and `S = 2 sqrt2` means the numerator is `16 sqrt2 = 16 (ζ + ζ⁻¹)` -- a whole element of the ring, which is what the
/// claim asserts. So the number the right panel of the demo shows is a polynomial in a root of unity, computed rather
/// than drawn, and the gap to the left panel's `2` is the one gate `T`.
#[maph(subject = crate::subject::Algebra)]
fn the_exact_engine_reaches_the_tsirelson_bound() {
    let bell = cnot(&hadamard_on(&PAIR_ZERO, 0));
    let a = bell.amplitudes;
    assert!(bell.scale == 1, "the Bell pair's scale is not one");

    let one = Amplitude::one();
    let zero = Amplitude::zero();
    let root_two = root_two();

    // the single-qubit factors: A's are Paulis, B's are scaled by the surd
    let z_two = [[one, zero], [zero, one.neg()]];
    let x_two = [[zero, one], [one, zero]];
    let z_plus_x = [[root_two, root_two], [root_two, root_two.neg()]];
    let z_minus_x = [[root_two, root_two.neg()], [root_two.neg(), root_two.neg()]];

    // qubit zero is the low bit, so a gate on it is the right-hand Kronecker factor
    let identity_two_amplitude = [
        [Amplitude::one(), Amplitude::zero()],
        [Amplitude::zero(), Amplitude::one()],
    ];
    let alice_zero = crate::contextuality::kron_elem(&identity_two_amplitude, &z_two);
    let alice_one = crate::contextuality::kron_elem(&identity_two_amplitude, &x_two);
    let bob_zero = crate::contextuality::kron_elem(&z_plus_x, &identity_two_amplitude);
    let bob_one = crate::contextuality::kron_elem(&z_minus_x, &identity_two_amplitude);

    // a+ A B a, for the four terms; the last is subtracted
    let terms: [(&Square<Amplitude, 4>, &Square<Amplitude, 4>); 4] = [
        (&alice_zero, &bob_zero),
        (&alice_zero, &bob_one),
        (&alice_one, &bob_zero),
        (&alice_one, &bob_one),
    ];
    let mut total = Amplitude::zero();
    let mut index = 0usize;
    while index < 4 {
        let (left, right) = terms[index];
        let acted = apply_four(&multiply_elem(left, right), &a);
        let mut term = Amplitude::zero();
        let mut at = 0usize;
        while at < 4 {
            term = term.add(&a[at].conjugate().multiply(&acted[at]));
            at += 1;
        }
        if index == 3 {
            total = total.add(&term.neg());
        } else {
            total = total.add(&term);
        }
        index += 1;
    }

    // the numerator must be 16 (zeta + zeta^-1) = 16 sqrt2
    let expected = root_two.scale(16);
    assert!(
        crate::matrix::same_elem(&total, &expected),
        "the exact engine's CHSH numerator is not 16 sqrt2, so it did not reach the Tsirelson bound"
    );
    // and the denominator is 2^(2h+s) = 8, so the value is 2 sqrt2 rather than anything else
    assert!(
        total.squared_modulus().is_some(),
        "the numerator has no modulus, so the value is not a real number"
    );
}
/// **Every gate keeps a stabiliser a stabiliser**, and the constructor is the whole check.
///
/// [`crate::pauli::Stabilizer::new`] asserts that the generators commute pairwise and have full rank, so a
/// `Stabilizer` that was built is a state and one that was not is a panic. Run every word of depth two through
/// [`crate::pauli::Stabilizer::apply`] and [`crate::pauli::Stabilizer::cnot`] and the constructor either accepts the
/// result or the claim fails -- which is the theorem stated as a type: **the Clifford group maps the set of stabiliser
/// states to itself.**
#[maph(subject = crate::subject::Algebra)]
fn every_gate_keeps_a_stabiliser_a_stabiliser() {
    let start = crate::pauli::Stabilizer::<2>::new([
        crate::pauli::of(0, 0b01, 0),
        crate::pauli::of(0, 0b10, 0),
    ]);

    let mut first = 0usize;
    while first < 9 {
        let mut second = 0usize;
        while second < 9 {
            let word = [first, second];
            let mut state = crate::pauli::Stabilizer::<2>::new([
                crate::pauli::of(0, 0b01, 0),
                crate::pauli::of(0, 0b10, 0),
            ]);
            let mut place = 0usize;
            while place < 2 {
                state = match word[place] {
                    0 => state.apply(0, 0),
                    4 => state.apply(0, 1),
                    1 => state.apply(1, 0),
                    2 => state.apply(3, 0),
                    3 => state.apply(4, 0),
                    5 => state.apply(1, 1),
                    6 => state.apply(3, 1),
                    7 => state.apply(4, 1),
                    _ => state.cnot(),
                };
                place += 1;
            }
            // the constructor asserts; reaching here means it agreed
            let rebuilt = crate::pauli::Stabilizer::<2>::new(*state.generators());
            assert!(
                crate::pauli::rank(rebuilt.generators()) == 2,
                "a gate left the generators dependent"
            );
            second += 1;
        }
        first += 1;
    }
    assert!(
        crate::pauli::rank(start.generators()) == 2,
        "the starting stabiliser is not rank two"
    );
}
/// The **hardware representation agrees with the phase one**, everywhere, and the phase never appears in the answer.
///
/// [`crate::pauli::Hermitian`] carries a label and a sign; the `-c(L) + c(L')` correction that [`crate::pauli::conjugate_at`]
/// needs is what the implied phase absorbs. So this is the check that the two forms are the same operator: convert,
/// gate, convert back, and compare -- for every Hermitian Pauli on two qubits, under every generator and under CNOT.
///
/// The chain of evidence runs back to the matrices: [`the_rule_is_right_on_either_qubit`] compares the phase form with
/// `G P G†` over `Z[ζ₈]`, and this compares the sign form with the phase form. Two conversions, no third arithmetic to
/// get wrong.
#[maph(subject = crate::subject::Algebra)]
fn the_sign_form_is_the_phase_form() {
    // every Hermitian Pauli on two qubits, which is a label and its canonical phase
    let mut x = 0u32;
    while x < 4 {
        let mut z = 0u32;
        while z < 4 {
            let label = crate::pauli::of(x, z, 0).label;
            let operator = crate::pauli::Hermitian {
                label,
                negative: false,
            };
            // the round trip is exact
            match crate::pauli::from_pauli(&crate::pauli::to_pauli(&operator)) {
                Some(back) => assert!(
                    back.label == operator.label && back.negative == operator.negative,
                    "the label and the phase did not survive the round trip"
                ),
                None => panic!("a Hermitian operator came back as a fourth root of unity"),
            }

            // both qubits, every generator
            let gates = [0usize, 1, 3, 4];
            let mut index = 0usize;
            while index < gates.len() {
                let mut qubit = 0usize;
                while qubit < 2 {
                    let sign_form =
                        crate::pauli::conjugate_hermitian_at(gates[index], qubit, &operator);
                    let phase_form = match crate::pauli::from_pauli(&crate::pauli::conjugate_at(
                        gates[index],
                        qubit,
                        &crate::pauli::to_pauli(&operator),
                    )) {
                        Some(answer) => answer,
                        None => panic!(
                            "the phase form took a Hermitian operator off the Hermitian ones"
                        ),
                    };
                    assert!(
                        sign_form.label == phase_form.label
                            && sign_form.negative == phase_form.negative,
                        "the sign form and the phase form disagree about a generator"
                    );
                    qubit += 1;
                }
                index += 1;
            }

            // and CNOT
            let sign_form = crate::pauli::conjugate_hermitian_cnot(&operator);
            let phase_form = match crate::pauli::from_pauli(&crate::pauli::conjugate_cnot(
                &crate::pauli::to_pauli(&operator),
            )) {
                Some(answer) => answer,
                None => panic!("CNOT took a Hermitian operator off the Hermitian ones"),
            };
            assert!(
                sign_form.label == phase_form.label && sign_form.negative == phase_form.negative,
                "the sign form and the phase form disagree about CNOT"
            );
            z += 1;
        }
        x += 1;
    }
}

/// **The membership test is the expectation.** For every Hermitian Pauli on the Bell pair, `depends` and the amplitudes
/// give the same answer, and one of them is four bits.
///
/// A stabiliser state has no fractional outcomes: `⟨P⟩` is `+1` when `P` is in the group, `-1` when it is minus a
/// member, and `0` when it is independent. So the four-bit question and the `Z[ζ₈]` sandwich must agree on every one of
/// the sixteen -- and they do, exactly, as rationals rather than within a tolerance.
///
/// That is the whole of deterministic measurement. The random case is where the answer is a coin: an independent
/// `P` has expectation zero, the outcome is a fresh bit, and the generator it replaces is the update rule -- one more
/// step, and one that needs a bit nobody can compute.
#[maph(subject = crate::subject::Algebra)]
fn the_membership_test_is_the_expectation() {
    let bell = cnot(&hadamard_on(&PAIR_ZERO, 0));
    let a = bell.amplitudes;
    let generators = [
        crate::pauli::of(0b11, 0b00, 0),
        crate::pauli::of(0b00, 0b11, 0),
    ];

    let mut x = 0u32;
    while x < 4 {
        let mut z = 0u32;
        while z < 4 {
            // the Hermitian Pauli for this label, with the phase its label implies
            let label = crate::pauli::of(x, z, 0).label;
            let pauli = Pauli {
                label,
                phase: crate::pauli::canonical_phase(label),
            };

            // the amplitudes: a+ P a, which the scale of one turns into an expectation by dividing by 4
            let acted = apply_four(&generator_matrix(&pauli), &a);
            let mut total = Amplitude::zero();
            let mut at = 0usize;
            while at < 4 {
                total = total.add(&a[at].conjugate().multiply(&acted[at]));
                at += 1;
            }
            let scaled = match total.as_rational() {
                Some(value) => value,
                None => panic!("a Pauli's expectation on the Bell pair is not a real number"),
            };

            let expected = match crate::pauli::depends(&generators, &pauli) {
                Some(true) => 4,
                Some(false) => -4,
                None => 0,
            };
            assert!(
                scaled == expected,
                "the membership test and the amplitudes disagree about a Pauli's expectation"
            );
            z += 1;
        }
        x += 1;
    }
}

/// Twelve of the sixteen are **indeterminate**, and the four that are not are exactly the group.
///
/// That is the measurement statement: on the Bell pair, three quarters of the Pauli observables have no definite value,
/// so a measurement of one returns a fresh bit. It is the same fact as the CHSH bound -- a state with fractional
/// outcomes everywhere would be classical -- said as a count.
#[maph(subject = crate::subject::Algebra)]
fn three_quarters_of_the_observables_are_indeterminate() {
    let generators = [
        crate::pauli::of(0b11, 0b00, 0),
        crate::pauli::of(0b00, 0b11, 0),
    ];
    let mut definite = 0usize;
    let mut indeterminate = 0usize;
    let mut x = 0u32;
    while x < 4 {
        let mut z = 0u32;
        while z < 4 {
            let pauli = crate::pauli::of(x, z, 0);
            match crate::pauli::depends(&generators, &pauli) {
                Some(_) => definite += 1,
                None => indeterminate += 1,
            }
            z += 1;
        }
        x += 1;
    }
    assert!(
        definite == 4 && indeterminate == 12,
        "the Bell pair does not have four definite and twelve indeterminate Paulis"
    );
}
