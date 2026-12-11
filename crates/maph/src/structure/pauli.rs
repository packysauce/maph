//! A Pauli operator as **four bits**, and the symplectic form as the product.
//!
//! Every Pauli on `n` qubits is `i^k X^x Z^z` for one `k` in `Z/4` and two `n`-bit integers, so the whole operator is
//! `2n + 2` bits: the label is [`crate::tower::interleave`]`(x, z)` -- the `X` half at even bits, the `Z` half at odd
//! -- and the phase is a byte in `Z/4`. Two qubits is **6 bits** against the `4 x 4` matrix over `Z[i]`, which is
//! thirty-two integers.
//!
//! # Why the small form is not an approximation
//!
//! The multiplication rule is exact:
//!
//! ```text
//!   i^k1 X^x1 Z^z1  ·  i^k2 X^x2 Z^z2   =   i^(k1 + k2 + 2 z1·x2)  X^(x1^x2) Z^(z1^z2)
//! ```
//!
//! One `XOR` on the label, one `count_ones` on the crossing, one add on the phase. The crossed term is `Z` moving past
//! `X` and picking up a sign, and doubled it lands in the phase because `-1 = i^2`.
//!
//! The commutator is the antisymmetrised version of the same thing, and it is the reason the form is worth having: two
//! Paulis commute exactly when the crossing is even,
//!
//! ```text
//!   p • q  =  parity( (p & (q >> 1)) | ((p >> 1) & q) )     commute when it is zero
//! ```
//!
//! which is two shifts, two `AND`s, one `XOR` and one popcount -- the beano's membership test with a stride of two.
//! The `XOR` rather than an `OR` is what makes the form **antisymmetric**: an operator crosses itself twice, and the
//! two crossings cancel.
//!
//! # What is checked, and how
//!
//! The label rule and the dense rule are computed by different arithmetic: the label path is `XOR`, `count_ones` and
//! a table lookup, and the dense path is a `2 x 2` product over `Z[i]` built from [`crate::contextuality`]'s own
//! matrices. So their agreement is a fact about the representation rather than a restatement of it, which is the
//! crate's preferred kind of check.
//!
//! The two-qubit sweep -- sixty-four operators against sixty-four, through [`crate::contextuality::kron_elem`] -- is
//! a test and not a claim: four thousand dense products is past what a `const` body should walk.
//!
//! # Where it stops
//!
//! `T = diag(1, ζ_8)` sends `X` to `(X + Y)/√2`, so the set of Paulis is no longer closed and the label stops being
//! able to hold the state. That is the boundary of the representation, and it is exactly the boundary of the Clifford
//! group: **the beano carries the Clifford half, and a non-Clifford gate is where a qubit stops being bits.**

use crate::contextuality::{Gaussian, identity_two, pauli_x, pauli_z};
use crate::matrix::{Square, multiply_elem, same_elem};
use crate::tower::{coefficient_of, exponent_of, interleave};
use maph_macros::maph;

/// The even bits: the `X` half of a label.
const EVEN: u64 = 0x5555_5555_5555_5555;

/// A Pauli: `i^phase X^x Z^z`, with the two exponents packed as [`crate::tower::interleave`]`(x, z)`.
///
/// The phase is kept in `Z/4` rather than `{0, 1}` because the product is only closed that way: `X` times `Z` is
/// `-i Y`, whose phase is three. Restricting to the Hermitian operators is a separate question and a separate costly
/// check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pauli {
    /// `interleave(x, z)`: `x` at the even bits, `z` at the odd.
    pub label: u64,
    /// The power of `i` in front, in `Z/4`.
    pub phase: u8,
}

/// The identity.
pub const IDENTITY: Pauli = Pauli { label: 0, phase: 0 };

/// `X` on qubit zero.
pub const X: Pauli = Pauli { label: 1, phase: 0 };

/// `Z` on qubit zero.
pub const Z: Pauli = Pauli { label: 2, phase: 0 };

/// `Y` on qubit zero, which is `i X Z`.
pub const Y: Pauli = Pauli { label: 3, phase: 1 };

/// The `X` half of a label, as an `n`-bit integer: the crate's own reader for a beano word.
pub const fn x_bits(label: u64) -> u32 {
    coefficient_of(label)
}

/// The `Z` half, as an `n`-bit integer.
pub const fn z_bits(label: u64) -> u32 {
    exponent_of(label)
}

/// A Pauli from its two exponents, each an `n`-bit pattern.
pub const fn of(x: u32, z: u32, phase: u8) -> Pauli {
    Pauli {
        label: interleave(x, z),
        phase: phase % 4,
    }
}

/// The product. Two `XOR`s, one popcount, one add.
///
/// The crossed term is `z1 . x2`, the parity of the `Z` bits of the left against the `X` bits of the right. Doubled,
/// it is the sign `Z X = -X Z` in the phase, because `-1 = i^2`.
pub const fn multiply(left: &Pauli, right: &Pauli) -> Pauli {
    let x = (left.label ^ right.label) & EVEN;
    let z = ((left.label ^ right.label) >> 1) & EVEN;
    let crossed = (((left.label >> 1) & right.label) & EVEN).count_ones() as u8;
    Pauli {
        label: x | (z << 1),
        phase: (left.phase + right.phase + 2 * crossed) % 4,
    }
}

/// The symplectic form `x1.z2 + z1.x2`, and zero exactly when the two commute.
///
/// Two terms, added **as integers** and taken mod two -- the `XOR` is what makes them cancel when they share a bit,
/// which is what an operator does with itself: `Y` against `Y` contributes twice and must come out zero.
pub const fn crossing(left: &Pauli, right: &Pauli) -> bool {
    let there = ((left.label >> 1) & right.label) & EVEN;
    let back = (left.label & (right.label >> 1)) & EVEN;
    (there ^ back).count_ones() % 2 == 1
}

/// Do the two commute? The form is zero, so the product is the same either way up.
pub const fn commutes(left: &Pauli, right: &Pauli) -> bool {
    !crossing(left, right)
}

/// The dense `2 x 2` over `Z[i]`, for a label on **one** qubit.
///
/// The **monomial** `X^x Z^z`, times `i^phase` -- so the label `3` is `X Z`, which is `-i Y`, and only becomes `Y`
/// when the phase is one. Building it as the product rather than reading `pauli_y()` out of a table is what keeps the
/// convention honest: the matrix is the same expression the label is.
///
/// `X` and `Z` are [`crate::contextuality`]'s own, so the dense path is the matrices the Mermin square is made of, not
/// a second copy of them.
pub const fn matrix(pauli: &Pauli) -> Square<Gaussian, 2> {
    assert!(
        pauli.label < 4,
        "a label on more than one qubit has no single matrix"
    );
    let base = match pauli.label {
        0 => identity_two(),
        1 => pauli_x(),
        2 => pauli_z(),
        _ => multiply_elem(&pauli_x(), &pauli_z()),
    };
    // i^phase, applied to every entry
    let imaginary = Gaussian::root(1);
    let mut out = [[Gaussian::zero(); 2]; 2];
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            let mut value = base[row][column];
            let mut power = 0u8;
            while power < pauli.phase {
                value = value.multiply(&imaginary);
                power += 1;
            }
            out[row][column] = value;
            column += 1;
        }
        row += 1;
    }
    out
}

/// Entry-by-entry equality on a `2 x 2` over `Z[i]`.
const fn same_matrix(left: &Square<Gaussian, 2>, right: &Square<Gaussian, 2>) -> bool {
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            if !same_elem(&left[row][column], &right[row][column]) {
                return false;
            }
            column += 1;
        }
        row += 1;
    }
    true
}

/// One generator's symplectic map and sign, on two bits: `(x, z) -> (x', z', odd)`.
///
/// The map is linear over GF(2) and the sign is a quadratic form, and this is the whole of both. Extracted because
/// [`conjugate`] and [`conjugate_at`] must not be two spellings of one rule.
pub const fn act(gate: usize, x: bool, z: bool) -> (bool, bool, bool) {
    match gate % 5 {
        0 => (z, x, x && z),
        1 => (x, z != x, x && z),
        3 => (x, z, z),
        4 => (x, z, x),
        _ => panic!("T is not a Clifford gate, so it has no action on a label"),
    }
}

/// The phase a Hermitian Pauli has: one `i` for each qubit with **both** bits set.
///
/// `Y = i X Z`, so a qubit contributing `(1,1)` to `(x,z)` is carrying an `i`. A tensor product of them carries the
/// count, which is why this is a count and not a flag -- and why a phase cannot be "adjusted" one qubit at a time.
pub const fn canonical_phase(label: u64) -> u8 {
    (coefficient_of(label) & exponent_of(label)).count_ones() as u8 % 4
}

/// The same rule on **one qubit of a many-qubit label**, with the phase recomputed rather than nudged.
///
/// The phase is the part that a single-qubit rule cannot prepare you for. Conjugation is linear over `i`, so a Pauli
/// `i^k X^x Z^z` is `i^(k - c)` times a Hermitian operator, where `c` is [`canonical_phase`]; the answer is
/// `i^(k - c)` times a sign times the new Hermitian operator, whose own canonical phase is `c'`. Hence
///
/// ```text
///   k'  =  k - c(L) + c(L') + 2 * odd     (mod 4)
/// ```
///
/// and the `-c(L) + c(L')` is exactly what an "add the sign to the phase" rule gets wrong.
pub const fn conjugate_at(gate: usize, qubit: usize, pauli: &Pauli) -> Pauli {
    let qubit = qubit % 32;
    let x = (coefficient_of(pauli.label) >> qubit) & 1 == 1;
    let z = (exponent_of(pauli.label) >> qubit) & 1 == 1;
    let (next_x, next_z, odd) = act(gate, x, z);

    let mut x_bits = coefficient_of(pauli.label);
    let mut z_bits = exponent_of(pauli.label);
    if next_x {
        x_bits |= 1 << qubit;
    } else {
        x_bits &= !(1 << qubit);
    }
    if next_z {
        z_bits |= 1 << qubit;
    } else {
        z_bits &= !(1 << qubit);
    }
    let label = interleave(x_bits, z_bits);
    let phase = (pauli.phase + 4 - canonical_phase(pauli.label)
        + canonical_phase(label)
        + if odd { 2 } else { 0 })
        % 4;
    Pauli { label, phase }
}

/// The row-echelon basis of the group the `generators` generate, with the pivot bits marked.
///
/// The one elimination in the module: [`depends`] asks it a membership question and [`rank`] counts its pivots, so the
/// two cannot drift. The pivot is the lowest set bit of a label, which is why the `used` array is indexed by a bit of a
/// `u64` -- sixty-four, the same number a label has.
pub const fn basis_of<const N: usize>(generators: &[Pauli; N]) -> ([Pauli; 32], [bool; 64], u32) {
    assert!(N <= 32, "a stabiliser has at most one generator per qubit");
    let mut basis = [IDENTITY; 32];
    let mut used = [false; 64];
    let mut rank = 0u32;

    let mut index = 0usize;
    while index < N {
        let mut row = generators[index];
        loop {
            let bit = row.label.trailing_zeros();
            if bit == 64 {
                break;
            }
            if used[bit as usize] {
                row = multiply(&row, &basis[bit as usize]);
            } else {
                basis[bit as usize] = row;
                used[bit as usize] = true;
                rank += 1;
                break;
            }
        }
        index += 1;
    }
    (basis, used, rank)
}

/// How many independent generators the set has: `N` means they span an `N`-dimensional group.
pub const fn rank<const N: usize>(generators: &[Pauli; N]) -> u32 {
    let (_, _, rank) = basis_of(generators);
    rank
}

/// A stabiliser state: `N` generators on `N` qubits, pairwise commuting and independent.
///
/// The two conditions are what make the set describe a *state* rather than a group: commuting means the generators can
/// be measured together, and rank `N` means the group fixes exactly one ray. [`new`](Stabilizer::new) asserts both, so
/// a `Stabilizer` that exists is a state -- the same trade [`crate::matrix::Matrix`] makes with a shape.
pub struct Stabilizer<const N: usize> {
    generators: [Pauli; N],
}

impl<const N: usize> Stabilizer<N> {
    /// The state these generators describe, provided they describe one.
    pub const fn new(generators: [Pauli; N]) -> Self {
        let mut left = 0usize;
        while left < N {
            let mut right = left + 1;
            while right < N {
                assert!(
                    commutes(&generators[left], &generators[right]),
                    "two generators of a stabiliser do not commute, so they cannot be measured together"
                );
                right += 1;
            }
            left += 1;
        }
        assert!(
            rank(&generators) as usize == N,
            "the generators are not independent, so they do not fix a single state"
        );
        Self { generators }
    }

    /// The generators, in the order they were given.
    pub const fn generators(&self) -> &[Pauli; N] {
        &self.generators
    }

    /// A single-qubit gate on one qubit: every generator is conjugated, which is every generator updated.
    pub const fn apply(&self, gate: usize, qubit: usize) -> Self {
        let mut out = [IDENTITY; N];
        let mut index = 0usize;
        while index < N {
            out[index] = conjugate_at(gate, qubit, &self.generators[index]);
            index += 1;
        }
        Self { generators: out }
    }

    /// `CNOT` with qubit zero as control.
    pub const fn cnot(&self) -> Self {
        let mut out = [IDENTITY; N];
        let mut index = 0usize;
        while index < N {
            out[index] = conjugate_cnot(&self.generators[index]);
            index += 1;
        }
        Self { generators: out }
    }
}

/// The four Hermitian operators, as labels.
pub const HERMITIAN: [Pauli; 4] = [IDENTITY, X, Y, Z];

/// The label product **is** the matrix product, for all sixteen pairs.
///
/// Two paths: the left side is `XOR`, `count_ones` and a table lookup, and the right is a `2 x 2` product over
/// `Z[i]` built from [`crate::contextuality`]'s matrices. Four bits against thirty-two integers, and the check is that
/// they never disagree.
#[maph(subject = crate::subject::Algebra)]
fn the_label_product_is_the_dense_product() {
    let mut left = 0usize;
    while left < 4 {
        let mut right = 0usize;
        while right < 4 {
            let labelled = matrix(&multiply(&HERMITIAN[left], &HERMITIAN[right]));
            let dense = multiply_elem(&matrix(&HERMITIAN[left]), &matrix(&HERMITIAN[right]));
            assert!(
                same_matrix(&labelled, &dense),
                "a label product is not the matrix product, so the four bits have lost something"
            );
            right += 1;
        }
        left += 1;
    }
}

/// The symplectic form **is** the commutator, and a sign is where it shows.
///
/// `crossing` is one popcount over two `AND`s. The dense side multiplies both ways and compares. For `X` and `Z` the
/// form is one, and the matrices differ by a sign; for `X` and `X` it is zero and they are equal.
#[maph(subject = crate::subject::Algebra)]
fn the_symplectic_form_is_the_commutator() {
    let mut left = 0usize;
    while left < 4 {
        let mut right = 0usize;
        while right < 4 {
            let forwards = multiply_elem(&matrix(&HERMITIAN[left]), &matrix(&HERMITIAN[right]));
            let backwards = multiply_elem(&matrix(&HERMITIAN[right]), &matrix(&HERMITIAN[left]));
            assert!(
                commutes(&HERMITIAN[left], &HERMITIAN[right]) == same_matrix(&forwards, &backwards),
                "the symplectic form says commute when the matrices say otherwise"
            );
            right += 1;
        }
        left += 1;
    }
    // and the form is not vacuous: X and Z cross, so they do not commute
    assert!(crossing(&X, &Z), "X and Z were said to commute");
    assert!(commutes(&X, &X), "X did not commute with itself");
}

/// Composing two labels is `XOR` on each half -- the group is `(Z/2)^(2n)`, with the phase as the only twist.
///
/// The check is against [`crate::tower`]'s own readers, so the packing and the unpacking are the crate's beano rather
/// than a second copy of it.
#[maph(subject = crate::subject::Algebra)]
fn the_labels_form_a_vector_space() {
    let mut x = 0u32;
    while x < 8 {
        let mut z = 0u32;
        while z < 8 {
            let left = of(x, z, 0);
            assert!(
                x_bits(left.label) == x && z_bits(left.label) == z,
                "a label did not read back as the exponents it was packed from"
            );
            let mut x2 = 0u32;
            while x2 < 8 {
                let mut z2 = 0u32;
                while z2 < 8 {
                    let right = of(x2, z2, 1);
                    let product = multiply(&left, &right);
                    assert!(
                        x_bits(product.label) == (x ^ x2) && z_bits(product.label) == (z ^ z2),
                        "the label product is not the exclusive or of the exponents"
                    );
                    z2 += 1;
                }
                x2 += 1;
            }
            z += 1;
        }
        x += 1;
    }
}

// ---------------------------------------------------------------------------
// The missing verb: a Clifford gate acting on a label
// ---------------------------------------------------------------------------

/// A Clifford generator's action on the four Hermitian Paulis: a **permutation with a sign**.
///
/// The indices are the [`HERMITIAN`] order, `I, X, Y, Z`, and the gates are numbered the way
/// [`crate::qubit::apply`] numbers them: `0` is `H`, `1` is `S`, `3` is `X`, `4` is `Z`. `T` is refused, because
/// `T X T† = (X + Y)/2` is a sum of two Paulis and no permutation can say that.
///
/// # The two pieces
///
/// The **label** moves by a symplectic map over GF(2) -- `H` swaps `x` and `z`, `S` adds `x` into `z`, `X` and `Z`
/// leave it alone -- and the **sign** is a quadratic form on the label:
///
/// ```text
///   H, S   x z        the only negative is Y, the label with both bits set
///   X      z          conjugating by X flips Z and Y
///   Z      x          conjugating by Z flips X and Y
/// ```
///
/// # Why the answer is an index and a sign rather than a phase
///
/// Because the monomial `X^x Z^z` is not Hermitian at `(1,1)`: `X Z = -i Y`. Working in the monomial convention makes
/// the correction a fourth root of unity that depends on the target as well as the sign, which is the thing that goes
/// wrong when this is derived by hand. On the four *Hermitian* operators the correction is one bit, and the matrix the
/// claim compares against is the one the Pauli algebra actually has.
pub const fn conjugate(gate: usize, which: usize) -> (usize, bool) {
    // the label bits of the four Hermitian operators, in HERMITIAN order
    let bits = [(false, false), (true, false), (true, true), (false, true)];
    let (x, z) = bits[which % 4];
    let (next_x, next_z, odd) = act(gate, x, z);
    let index = match (next_x, next_z) {
        (false, false) => 0,
        (true, false) => 1,
        (true, true) => 2,
        (false, true) => 3,
    };
    (index, odd)
}

/// `CNOT` on a two-qubit label: control is qubit zero, target is qubit one.
///
/// ```text
///   x0' = x0            z0' = z0 ^ z1
///   x1' = x1 ^ x0       z1' = z1
/// ```
///
/// The control's `z` picks up the target's, and the target's `x` picks up the control's -- which is the pair of
/// moves that make `X (x) I` become `X (x) X` and `I (x) Z` become `Z (x) Z`, the two conjugations CNOT is known for.
///
/// The phase is recomputed exactly as [`conjugate_at`] does it, with no sign term: CNOT's form is zero, and the claim
/// is what says so rather than this docstring.
pub const fn conjugate_cnot(pauli: &Pauli) -> Pauli {
    let x = coefficient_of(pauli.label);
    let z = exponent_of(pauli.label);
    let x0 = x & 1 == 1;
    let z0 = z & 1 == 1;
    let x1 = (x >> 1) & 1 == 1;
    let z1 = (z >> 1) & 1 == 1;

    // closures are not const, so the two bit writes are written out
    let mut next_x = x & !2;
    if x1 != x0 {
        next_x |= 2;
    }
    let mut next_z = z & !1;
    if z0 != z1 {
        next_z |= 1;
    }

    let label = interleave(next_x, next_z);
    let phase = (pauli.phase + 4 - canonical_phase(pauli.label) + canonical_phase(label)) % 4;
    Pauli { label, phase }
}

// ---------------------------------------------------------------------------
// The group a set of commuting labels generates
// ---------------------------------------------------------------------------

/// Is `p` in the group the `generators` generate, and is it `+` or `-` a product of them?
///
/// Gaussian elimination over GF(2) on the labels, with the phase carried through every multiply. The pivot is the
/// **lowest set bit** of a label: each row is reduced by the basis row that shares that bit until it either reaches
/// zero or finds a bit nothing else has, which is the row-echelon form in `2n` bits.
///
/// The generators are assumed to **commute**, which a stabiliser's always do, so the order of the products does not
/// matter and the phase arithmetic is unambiguous. A non-commuting set is not a stabiliser state and this function has
/// nothing to say about one -- [`multiply`] would still be right, but "the group" would not be the abelian one the
/// answer means.
///
/// `None` when `p` is independent of the generators, which is the interesting answer: it is the question a measurement
/// asks, and the one a simulator answers before it decides whether an outcome is deterministic.
pub const fn depends<const N: usize>(generators: &[Pauli; N], p: &Pauli) -> Option<bool> {
    let (basis, used, _) = basis_of(generators);

    let mut rest = *p;
    loop {
        let bit = rest.label.trailing_zeros();
        if bit == 64 {
            break;
        }
        if !used[bit as usize] {
            return None;
        }
        rest = multiply(&rest, &basis[bit as usize]);
    }
    match rest.phase {
        0 => Some(true),
        2 => Some(false),
        _ => panic!("a commuting Hermitian product landed on a fourth root of unity"),
    }
}
/// A Pauli that **is** Hermitian, carried as a label and a sign: the phase is implied by the label.
///
/// A [`Pauli`] carries a phase in `Z/4` because the monomial `X^x Z^z` is not Hermitian at `(1,1)` -- `X Z = -i Y`. A
/// stabiliser's generators are always Hermitian, and a Clifford gate maps a Hermitian Pauli to **`±` a Hermitian
/// Pauli**, so the sign is all the freedom there is and the phase is `canonical_phase(label) + 2 * negative`.
///
/// That is the whole reason this type exists, and it is worth the four lines of conversion: with the phase implied, the
/// `-c(L) + c(L')` term in [`conjugate_at`] **cancels** and a gate becomes
///
/// ```text
///   s'  =  s XOR odd
/// ```
///
/// two bits read, two bits written, one sign flipped. No fourth root, no popcount, no `c`.
///
/// The type is closed under conjugation by a Clifford gate and **not** under multiplication: `X Y = i Z`, so the product
/// of two of these is a [`Pauli`] rather than one of them. That is the right place to stop -- a generator is a
/// Hermitian operator, a product of generators is only up to a phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hermitian {
    /// `interleave(x, z)`, the same packing a [`Pauli`] uses.
    pub label: u64,
    /// Is the operator minus the monomial's Hermitian representative?
    pub negative: bool,
}

/// The Pauli a Hermitian operator is, with the phase its label implies.
pub const fn to_pauli(operator: &Hermitian) -> Pauli {
    Pauli {
        label: operator.label,
        phase: (canonical_phase(operator.label) + if operator.negative { 2 } else { 0 }) % 4,
    }
}

/// The same operator as a label and a sign, when the phase is one a Hermitian operator can have.
///
/// `None` for a phase of `i` or `-i` times the Hermitian representative, which is a legitimate [`Pauli`] and not a
/// Hermitian one.
pub const fn from_pauli(pauli: &Pauli) -> Option<Hermitian> {
    let canonical = canonical_phase(pauli.label);
    if pauli.phase == canonical {
        Some(Hermitian {
            label: pauli.label,
            negative: false,
        })
    } else if pauli.phase == (canonical + 2) % 4 {
        Some(Hermitian {
            label: pauli.label,
            negative: true,
        })
    } else {
        None
    }
}

/// A Clifford generator on one qubit, with **no canonical-phase term**: the label moves and the sign flips.
pub const fn conjugate_hermitian_at(gate: usize, qubit: usize, operator: &Hermitian) -> Hermitian {
    let qubit = qubit % 32;
    let x = (coefficient_of(operator.label) >> qubit) & 1 == 1;
    let z = (exponent_of(operator.label) >> qubit) & 1 == 1;
    let (next_x, next_z, odd) = act(gate, x, z);

    let mut x_bits = coefficient_of(operator.label);
    let mut z_bits = exponent_of(operator.label);
    if next_x {
        x_bits |= 1 << qubit;
    } else {
        x_bits &= !(1 << qubit);
    }
    if next_z {
        z_bits |= 1 << qubit;
    } else {
        z_bits &= !(1 << qubit);
    }
    Hermitian {
        label: interleave(x_bits, z_bits),
        negative: operator.negative != odd,
    }
}

/// `CNOT` on a Hermitian pair, which is the same statement with no sign term.
pub const fn conjugate_hermitian_cnot(operator: &Hermitian) -> Hermitian {
    let moved = conjugate_cnot(&to_pauli(operator));
    match from_pauli(&moved) {
        Some(answer) => answer,
        None => panic!("CNOT took a Hermitian pair to a fourth root of unity"),
    }
}
