//! The unintelligent number, kept exactly.
//!
//! Every other carrier in this crate is exact. `binary` counts, `Frac` carries a fraction, `Fix` carries a scale.
//! A `f64` is exact in **storage** too: every bit pattern is one well-defined number, and `to_bits`/`from_bits` are
//! lossless in both directions. What rounds is the **operations**. Writing that down is the whole point of this
//! module — "floating point is approximate" is false as stated, and the true statement is sharper and provable.
//!
//! So the claims here are not cautions. They are counterexamples, in the register this crate already uses for
//! `Broken` and `the_transposition_is_not_in_su3`: a refusal, discharged by exhibiting the witness.
//!
//! # A float cannot be a const parameter, and *that* is the theorem
//!
//! ```compile_fail
//! struct F<const X: f64>;
//! ```
//!
//! `rustc` refuses with "`f64` is forbidden as the type of a const generic parameter — the only supported types are
//! integers, `bool`, and `char`". The reason is [`NaN`](f64::NAN): a const parameter has to be comparable enough for
//! the compiler to tell two instantiations apart, and `NaN != NaN` means one instantiation is not identical to
//! itself. [`NaNIsNotEqualToItself`] states it, so the refusal has a witness instead of a citation.
//!
//! # But the bits are permitted, so a float *is* placeable in a type position
//!
//! `to_bits` has been const since 1.83, so the value goes in as a `u64` and comes back out exactly. That is the
//! beano applied to a double: the number is a type, and its logarithm is integer arithmetic on the exponent field.
//!
//! ```
//! use maph::double::Double;
//!
//! // half, exactly, as a type
//! type Half = Double<{ 0.5f64.to_bits() }>;
//! assert_eq!(Half::value(), 0.5);
//!
//! // and its logarithm, read out of the exponent field rather than computed
//! assert_eq!(Half::exponent(), -1);
//! assert_eq!(Double::<{ 8.0f64.to_bits() }>::exponent(), 3);
//! ```
//!
//! # What a `const fn` may actually do with one, probed on 1.100.1
//!
//! The split is clean and worth knowing before reaching for a float: everything **bit-level or comparative** is
//! const, and everything that needs libm is not.
//!
//! | const | not const |
//! |---|---|
//! | `+ - * /`, `== < <=`, casts, unary `-` | `sqrt`, `cbrt`, `hypot` |
//! | `abs` `signum` `copysign` `min` `max` `clamp` (1.85) | `powi`, `powf`, `rem_euclid` |
//! | `floor` `ceil` `round` `trunc` `fract` (1.90), `mul_add` (1.94) | `exp`, `ln`, `sin`, `atan2` |
//! | `is_nan` `is_finite` `is_sign_negative` (1.83), `to_bits` `from_bits` (1.83) | `total_cmp` |
//!
//! The refused column is a list of *calls that have not been made const*, not operations that are unavailable. Every
//! one of them is writable from the allowed column — a square root is Newton's iteration, which is `while`, `*`, `-`
//! and `<`.
use maph_macros::maph;

/// The fraction field, without the exponent or the sign.
const FRACTION: u64 = 0x000f_ffff_ffff_ffff;

/// The exponent field, in place.
const EXPONENT: u64 = 0x7ff0_0000_0000_0000;

/// The sign bit.
const SIGN: u64 = 0x8000_0000_0000_0000;

/// One IEEE-754 binary64, carried as its bits.
///
/// The parameter is the *number*, not a precision hint: `Double<{0.1f64.to_bits()}>` and `Double<{0.3f64.to_bits()}>`
/// are different types, and neither is an approximation of the other. Two instantiations differ exactly when the two
/// numbers differ, which is the property `f64` itself cannot have as a const parameter.
pub struct Double<const BITS: u64>;

impl<const BITS: u64> Double<BITS> {
    // No `self` anywhere: the type parameter is the whole value, so an instance would be a value carrying the same
    // fact the type already carries. `Rotor::<K, N>::turn()` reads the same way, for the same reason.

    /// The bits, unchanged.
    pub const fn bits() -> u64 {
        BITS
    }

    /// The number itself.
    pub const fn value() -> f64 {
        f64::from_bits(BITS)
    }

    /// The unbiased exponent — the floor of the base-two logarithm, for a normal number.
    ///
    /// This is the logarithm the crate can *carry*: no libm, no iteration, a subtraction and a mask. A subnormal
    /// reports its field value rather than its true exponent, and a zero reports `-1023`, which is why this is a
    /// reading of the encoding and not a claim about the number.
    pub const fn exponent() -> i32 {
        (((BITS & EXPONENT) >> 52) as i32) - 1023
    }

    /// The fraction field, with the implicit leading bit *not* restored.
    pub const fn fraction() -> u64 {
        BITS & FRACTION
    }

    /// Is the sign bit set? Not the same question as "is it below zero" — a negative zero says yes and is not below.
    pub const fn sign_is_negative() -> bool {
        BITS & SIGN != 0
    }

    /// Is the exponent field all ones and the fraction zero?
    pub const fn is_infinite() -> bool {
        BITS & EXPONENT == EXPONENT && BITS & FRACTION == 0
    }

    /// Is the exponent field all ones and the fraction non-zero?
    pub const fn is_nan() -> bool {
        BITS & EXPONENT == EXPONENT && BITS & FRACTION != 0
    }

    /// Is it a number with a finite value?
    pub const fn is_finite() -> bool {
        BITS & EXPONENT != EXPONENT
    }
}

impl<const BITS: u64> Copy for Double<BITS> {}
impl<const BITS: u64> Clone for Double<BITS> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Add two doubles, returning the bits of the sum.
///
/// The operands are exact and the result is exact; what happened in between is that the infinite-precision sum was
/// **rounded** to the nearest representable double. Naming the rounding is the whole content of the function.
pub const fn add(a: u64, b: u64) -> u64 {
    (f64::from_bits(a) + f64::from_bits(b)).to_bits()
}

/// Subtract two doubles, returning the bits of the difference.
pub const fn subtract(a: u64, b: u64) -> u64 {
    (f64::from_bits(a) - f64::from_bits(b)).to_bits()
}

/// Multiply two doubles, returning the bits of the product.
pub const fn multiply(a: u64, b: u64) -> u64 {
    (f64::from_bits(a) * f64::from_bits(b)).to_bits()
}

/// A tenth plus a fifth is **not** three tenths.
///
/// The canonical demonstration, and it is worth having in a proof checker rather than a README: the two sums differ
/// in the last bit of the significand, `…34` against `…33`.
///
/// ```
/// use maph::double::add;
///
/// assert!(add(0.1f64.to_bits(), 0.2f64.to_bits()) != 0.3f64.to_bits());
/// ```
#[maph]
fn a_tenth_and_a_fifth_are_not_a_third() {
    let sum = add(0.1f64.to_bits(), 0.2f64.to_bits());
    assert!(
        sum == 0x3fd3_3333_3333_3334,
        "the sum of a tenth and a fifth was not the value the claim names"
    );
    assert!(
        sum != 0.3f64.to_bits(),
        "a tenth plus a fifth came out as three tenths after all"
    );
}

/// Addition of doubles is **not** associative.
///
/// A witness rather than a sweep: `(0.1 + 0.1) + 0.4` is `0.6000000000000001` and `0.1 + (0.1 + 0.4)` is `0.6`.
/// This is the axiom a field cannot lose, so its failure is the first thing to exhibit.
///
/// ```
/// use maph::double::add;
///
/// let left = add(add(0.1f64.to_bits(), 0.1f64.to_bits()), 0.4f64.to_bits());
/// let right = add(0.1f64.to_bits(), add(0.1f64.to_bits(), 0.4f64.to_bits()));
/// assert!(left != right);
/// ```
#[maph]
fn addition_is_not_associative() {
    let left = add(add(0.1f64.to_bits(), 0.1f64.to_bits()), 0.4f64.to_bits());
    let right = add(0.1f64.to_bits(), add(0.1f64.to_bits(), 0.4f64.to_bits()));
    assert!(
        left == 0x3fe3_3333_3333_3334,
        "the left grouping was not the value the claim names"
    );
    assert!(
        right == 0x3fe3_3333_3333_3333,
        "the right grouping was not the value the claim names"
    );
    assert!(left != right, "the two groupings agreed after all");
}

/// Multiplication of doubles does **not** distribute over addition.
///
/// `0.1 * (0.2 + 1.0)` is `0.12` and `0.1 * 0.2 + 0.1 * 1.0` is `0.12000000000000001`. The other distributive law
/// fails too, and neither is rescued by reordering.
///
/// ```
/// use maph::double::{add, multiply};
///
/// let factored = multiply(0.1f64.to_bits(), add(0.2f64.to_bits(), 1.0f64.to_bits()));
/// let expanded = add(
///     multiply(0.1f64.to_bits(), 0.2f64.to_bits()),
///     multiply(0.1f64.to_bits(), 1.0f64.to_bits()),
/// );
/// assert!(factored != expanded);
/// ```
#[maph]
fn multiplication_does_not_distribute() {
    let factored = multiply(0.1f64.to_bits(), add(0.2f64.to_bits(), 1.0f64.to_bits()));
    let expanded = add(
        multiply(0.1f64.to_bits(), 0.2f64.to_bits()),
        multiply(0.1f64.to_bits(), 1.0f64.to_bits()),
    );
    assert!(factored != expanded, "the two sides agreed after all");
}

/// A double has **no usable additive identity** at scale.
///
/// `1e16 + 1.0 - 1e16` is zero. The number that was added is not recovered by subtracting what it was added to, so
/// the arithmetic is not a group on the doubles that occur in practice — which is a different failure from the
/// associativity one, and the reason a "just add a tolerance" fix is not a fix.
///
/// ```
/// use maph::double::{add, subtract};
///
/// let absorbed = subtract(add(1e16f64.to_bits(), 1.0f64.to_bits()), 1e16f64.to_bits());
/// assert!(absorbed == 0);
/// ```
#[maph]
fn a_small_addition_is_absorbed() {
    let absorbed = subtract(add(1e16f64.to_bits(), 1.0f64.to_bits()), 1e16f64.to_bits());
    assert!(
        absorbed == 0.0f64.to_bits(),
        "the small addition survived the round trip"
    );
    assert!(
        absorbed != 1.0f64.to_bits(),
        "subtracting what was added recovered the addend after all"
    );
}

/// `NaN` is **not equal to itself**, which is why `f64` is refused as a const parameter.
///
/// This is the claim that explains a compiler error. Two const arguments are the same instantiation when they compare
/// equal, so a parameter type has to have a reflexive, structural equality — and the one float value produced by
/// every failed operation does not. The refusal of `struct F<const X: f64>` is therefore not an arbitrary limitation
/// of the compiler; it is this, and the crate holds the witness.
///
/// ```
/// use maph::double::Double;
///
/// type NaN = Double<{ f64::NAN.to_bits() }>;
/// assert!(NaN::is_nan());
/// assert!(NaN::value() != NaN::value());
/// ```
#[maph]
fn nan_is_not_equal_to_itself() {
    type NaN = Double<{ f64::NAN.to_bits() }>;
    assert!(NaN::is_nan(), "the quiet NaN did not read back as a NaN");
    assert!(
        NaN::value() != NaN::value(),
        "a NaN compared equal to itself, so the refusal of f64 as a const parameter is unexplained"
    );
    // and every other double does compare equal to itself, so the failure is exactly the one claimed
    type Half = Double<{ 0.5f64.to_bits() }>;
    assert!(
        Half::value() == Half::value(),
        "a finite double was not reflexive"
    );
}

/// A square root, written from the operations a `const fn` is allowed to perform.
///
/// `f64::sqrt` is refused in a const context — but that error is about a *method that has not been made const*, not
/// about roots being unavailable. Newton's iteration is `while`, `*`, `-` and `<`, so the root is writable, and
/// writing it is how the distinction gets tested rather than asserted.
///
/// ```
/// use maph::double::sqrt;
///
/// assert!((sqrt(9.0) - 3.0).abs() < 1e-12);
/// assert!((sqrt(2.0) - 1.4142135623730951).abs() < 1e-15);
/// assert!(sqrt(0.0) == 0.0);
/// ```
pub const fn sqrt(x: f64) -> f64 {
    if x < 0.0 || x.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    // a starting point with the right rough size: the exponent halved
    let mut guess = if x > 1.0 { x } else { 1.0 };
    let mut step = 0;
    while step < 64 {
        let next = 0.5 * (guess + x / guess);
        if next == guess {
            return guess;
        }
        guess = next;
        step += 1;
    }
    guess
}

/// Is `r` a square root of `x` to within `2^-SHIFT` of `x`'s own size?
///
/// The bracket is a **parameter**, not a constant: the precision a claim is made to is part of what is claimed, and
/// a reader who wants to know "to how many bits" reads it off the instantiation. `brackets::<50>` is a different
/// statement from `brackets::<20>`, and a claim that passed the second says nothing about the first.
///
/// ```
/// use maph::double::{brackets, sqrt};
///
/// assert!(brackets::<50>(sqrt(2.0), 2.0));
/// assert!(brackets::<50>(3.0, 9.0));
/// // and a root that is off by a part in a thousand is not in a 50-bit bracket
/// assert!(!brackets::<50>(1.4145, 2.0));
/// ```
pub const fn brackets<const SHIFT: u32>(r: f64, x: f64) -> bool {
    if x <= 0.0 || r.is_nan() {
        return false;
    }
    let residual = r * r - x;
    let size = if residual < 0.0 { -residual } else { residual };
    size <= x / (1u64 << SHIFT) as f64
}

/// The root a double **refuses** is the rotor's ordinary case.
///
/// This module's `sqrt` is the numeric one, and it exists only to show what a double can be made to do. The crate's
/// actual square root is [`Rotor`](crate::rotor::Rotor), where the half is structural: `Rotor<K, N>` turns by
/// `K/(2N)`, and [`twice`](crate::rotor::Rotor::twice) turns by `K/N`. A rotor *is* a square root of a rotation.
///
/// So the two carriers disagree in the sharpest possible way about the same number. `sqrt(-1)` is a NaN in the
/// doubles — there is no real to give back. In the rotations it costs nothing: half a turn has a root exactly, a
/// quarter turn, and two of them are the half turn that [`EulerIdentity`](crate::symbol::EulerIdentity) already
/// names as minus one.
///
/// ```
/// use maph::double::sqrt;
/// use maph::rotor::Rotor;
///
/// // the numeric carrier refuses the root
/// assert!(sqrt(-1.0).is_nan());
/// // the rotational carrier is built out of it
/// assert_eq!(Rotor::<1, 2>::twice(), (1, 2));
/// ```
#[maph]
fn the_root_a_double_refuses_is_half_a_turn() {
    use crate::rotor::Rotor;
    use crate::symbol::EulerIdentity;

    // the numeric carrier: not a number, and not an error term — a refusal
    assert!(sqrt(-1.0).is_nan(), "the double took the root of minus one");

    // the rotational carrier: the square root of a half turn, exactly
    let (quarter_num, quarter_den) = Rotor::<1, 2>::turn();
    assert!(
        quarter_num == 1 && quarter_den == 4,
        "the rotor's angle was not a quarter turn"
    );
    let (half_num, half_den) = Rotor::<1, 2>::twice();
    assert!(
        half_num == 1 && half_den == 2,
        "two quarter turns did not make a half turn"
    );

    // and that half turn is minus one — the number whose root the double refused
    let identity = EulerIdentity::new();
    let (identity_num, identity_den) = identity.turn();
    assert!(
        identity_num == half_num && identity_den == half_den,
        "the rotors' square did not land on the half turn that names minus one"
    );
    assert!(
        identity.signed().0,
        "the half turn was not on the negative side"
    );
}

/// The written root is exact on the perfect squares and **bracketed** everywhere else.
///
/// The first half of this claim was written as an exact one and the compiler refused it, which is the point worth
/// keeping. Newton's iteration on a double is not correctly rounded: `sqrt(2)` lands one ulp below the intrinsic,
/// `sqrt(13)` one ulp above, and demanding the intrinsic's bit pattern would be asserting an implementation detail
/// of libm rather than a property of roots. What is true — and what this claim states — is:
///
/// - on a perfect square, the iteration stops at the exact double, so the answer has no error at all;
/// - on everything else it is inside `2^-50` of the input, and the bracket has teeth, because a root perturbed by
///   `2^-45` relative fails the same predicate.
///
/// ```
/// use maph::double::{brackets, sqrt};
///
/// assert!(brackets::<50>(sqrt(2.0), 2.0));
/// // and a root off by a part in a thousand is not in a 50-bit bracket
/// assert!(!brackets::<50>(1.4145, 2.0));
/// ```
#[maph]
fn the_written_root_agrees() {
    // exact, where exactness is achievable at all
    assert!(sqrt(1.0).to_bits() == 0x3ff0_0000_0000_0000, "sqrt(1)");
    assert!(sqrt(4.0).to_bits() == 0x4000_0000_0000_0000, "sqrt(4)");
    assert!(sqrt(9.0).to_bits() == 0x4008_0000_0000_0000, "sqrt(9)");
    assert!(sqrt(0.25).to_bits() == 0x3fe0_0000_0000_0000, "sqrt(1/4)");
    assert!(sqrt(0.0).to_bits() == 0, "sqrt(0)");
    // and bracketed, everywhere the answer is irrational
    let mut n = 2u32;
    while n <= 200 {
        let x = n as f64;
        assert!(
            brackets::<50>(sqrt(x), x),
            "the written root left the 50-bit bracket"
        );
        n += 1;
    }
    // the bracket is not vacuous: a root off by 2^-45 relative is outside it
    let spoiled = sqrt(2.0) * (1.0 + 1.0 / (1u64 << 45) as f64);
    assert!(
        !brackets::<50>(spoiled, 2.0),
        "a root off by a part in 2^45 passed the 2^50 bracket, so the bracket proves nothing"
    );
}
