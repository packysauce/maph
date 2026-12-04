//! Characters, as far as they can be said today.
//!
//! A Dirichlet character mod `q` is a function on the residues with three
//! properties: it is zero off the coprimes, one at one, and **multiplicative**.
//! Its values are `q`-th roots of unity, which is why [`symbol`](crate::symbol)
//! came first.
//!
//! # How much of that is sayable here
//!
//! Only the **principal** character: the one whose values are `0` and `1`. Every
//! other character uses a sign or an `n`-th root, and this crate has no signed
//! integers yet — `-1` is `e^(i pi)`, and the angle is available while the sign
//! is not.
//!
//! That is a real limitation and it is one line wide: a sign type. What *is*
//! here is checked, not assumed — multiplicativity becomes a fact about
//! coprimality, and the character's total becomes a count.

use crate::claims::Claim;
use crate::ratio::gcd;

/// Is `a` coprime to `q`? The principal character's whole story.
pub const fn coprime(a: usize, q: usize) -> bool {
    q != 0 && gcd(a, q) == 1
}

/// The principal character mod `Q`.
///
/// `chi(a) = 1` when `a` is coprime to `Q`, and `0` otherwise. Its values are
/// roots of unity — `1` is `e^(2 pi i * 0/1)` — so this is the one character the
/// crate can write without signs.
///
/// ```
/// use proofcarry::character::Principal;
///
/// let chi = Principal::<6>::new();
/// assert_eq!(chi.value(5), 1);   // 5 is coprime to 6
/// assert_eq!(chi.value(4), 0);   // 4 is not
/// assert_eq!(chi.modulus(), 6);
/// ```
///
/// ```compile_fail
/// use proofcarry::character::Principal;
/// // there is no character modulo zero
/// const NONE: Principal<0> = Principal::<0>::new();
/// ```
pub struct Principal<const Q: usize>;

impl<const Q: usize> Principal<Q> {
    /// The character, provided the modulus makes sense.
    pub const fn new() -> Self {
        assert!(Q >= 1, "a character needs a modulus of at least one");
        Self
    }

    /// The value at a residue: one on the coprimes, zero elsewhere.
    pub const fn value(&self, a: usize) -> usize {
        if coprime(a, Q) { 1 } else { 0 }
    }

    /// The modulus.
    pub const fn modulus(&self) -> usize {
        Q
    }
}

impl<const Q: usize> Copy for Principal<Q> {}
impl<const Q: usize> Clone for Principal<Q> {
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that the principal character is multiplicative at a given pair.
///
/// `chi(a*b) = chi(a) * chi(b)`, which for this character is a theorem about
/// coprimality: `a*b` shares a factor with `Q` exactly when one of `a`, `b`
/// does. Checked by `gcd`, for the pair named.
///
/// ```
/// use proofcarry::character::Multiplicative;
///
/// // 2 and 5 are both coprime to 9, and so is their product
/// let ok = Multiplicative::<9, 2, 5>::witness();
/// # let _ = ok;
/// ```
pub struct Multiplicative<const Q: usize, const A: usize, const B: usize>;

impl<const Q: usize, const A: usize, const B: usize> Multiplicative<Q, A, B> {
    /// Hand over the pair, or refuse.
    pub const fn witness() -> Self {
        assert!(Q >= 1, "a character needs a modulus of at least one");
        let left = coprime(A * B, Q) as usize;
        let right = (coprime(A, Q) as usize) * (coprime(B, Q) as usize);
        assert!(left == right, "the character is not multiplicative here");
        Self
    }
}

impl<const Q: usize, const A: usize, const B: usize> Copy for Multiplicative<Q, A, B> {}
impl<const Q: usize, const A: usize, const B: usize> Clone for Multiplicative<Q, A, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const Q: usize, const A: usize, const B: usize> crate::claims::sealed::Sealed
    for Multiplicative<Q, A, B>
{
}
impl<const Q: usize, const A: usize, const B: usize> Claim for Multiplicative<Q, A, B> {}

/// The claim that the principal character's values sum to `PHI` over `0..Q`.
///
/// That total is Euler's totient, and it is where the character story meets the
/// arithmetic the tower already does: the sum over a complete residue system is
/// exactly the count of residues coprime to `Q`.
///
/// ```
/// use proofcarry::character::SumsToTotient;
///
/// // mod 6 the coprimes below are 1 and 5, so the total is 2
/// let two = SumsToTotient::<6, 2>::witness();
/// # let _ = two;
/// ```
///
/// ```compile_fail
/// use proofcarry::character::SumsToTotient;
/// // the total for mod 6 is 2, not 3
/// const WRONG: SumsToTotient<6, 3> = SumsToTotient::<6, 3>::witness();
/// ```
pub struct SumsToTotient<const Q: usize, const PHI: usize>;

impl<const Q: usize, const PHI: usize> SumsToTotient<Q, PHI> {
    /// Hand over the count, or refuse.
    pub const fn witness() -> Self {
        assert!(Q >= 1, "a character needs a modulus of at least one");
        let mut a = 0;
        let mut total = 0;
        while a < Q {
            if coprime(a, Q) {
                total += 1;
            }
            a += 1;
        }
        assert!(total == PHI, "the principal character does not sum to this");
        Self
    }
}

impl<const Q: usize, const PHI: usize> Copy for SumsToTotient<Q, PHI> {}
impl<const Q: usize, const PHI: usize> Clone for SumsToTotient<Q, PHI> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const Q: usize, const PHI: usize> crate::claims::sealed::Sealed for SumsToTotient<Q, PHI> {}
impl<const Q: usize, const PHI: usize> Claim for SumsToTotient<Q, PHI> {}

/// The character mod four: `1` on `1`, `-1` on `3`, `0` on the evens.
///
/// The smallest non-principal character, and the reason the sign had to exist: its
/// values are `1, 0, -1, 0`, and `-1 = e^(i pi)` in the roots of unity.
///
/// ```
/// use proofcarry::character::ModFour;
///
/// let chi = ModFour::new();
/// assert_eq!(chi.value(1), (false, 1, 1));   // +1
/// assert_eq!(chi.value(3), (true, 1, 1));    // -1
/// assert_eq!(chi.value(2), (false, 0, 1));   //  0
/// ```
pub struct ModFour;

impl ModFour {
    /// The character.
    pub const fn new() -> Self {
        Self
    }

    /// The value at `a`, as `(negative, numerator, denominator)`.
    pub const fn value(&self, a: usize) -> (bool, usize, usize) {
        match a % 4 {
            1 => (false, 1, 1),
            3 => (true, 1, 1),
            _ => (false, 0, 1),
        }
    }
}

impl Copy for ModFour {}
impl Clone for ModFour {
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that the character mod four is multiplicative at a given pair.
///
/// Checked by integer arithmetic on the residues: `chi(ab) = chi(a) chi(b)`, with
/// the values carried as directed fractions so the sign survives.
///
/// ```
/// use proofcarry::character::ModFourMultiplicative;
///
/// // 3 and 3 are both -1, and 9 is 1 mod 4
/// let ok = ModFourMultiplicative::<3, 3>::witness();
/// # let _ = ok;
/// ```
///
/// # A claim that can never refuse
///
/// Multiplicativity holds for *every* pair, so this witness is a **verification**,
/// not a gate: there is no input that makes it panic. That is worth saying out
/// loud, because the rest of the crate's claims do refuse, and a reader should be
/// able to tell which kind they are holding.
///
/// ```text
/// a gate       refuses something real     e.g. Principal<0>, TrivialZero<0>
/// a check      can only ever succeed      this one
/// ```
///
/// Where a claim has no failing case, its value is the arithmetic it runs, not the
/// refusal it saves.
pub struct ModFourMultiplicative<const A: usize, const B: usize>;

impl<const A: usize, const B: usize> ModFourMultiplicative<A, B> {
    /// Hand over the pair, or refuse.
    pub const fn witness() -> Self {
        let chi = ModFour::new();
        let left = chi.value(A * B);
        let right = crate::signed::multiply(chi.value(A), chi.value(B));
        assert!(
            left.0 == right.0 && left.1 == right.1 && left.2 == right.2,
            "the character is not multiplicative here"
        );
        Self
    }
}

impl<const A: usize, const B: usize> Copy for ModFourMultiplicative<A, B> {}
impl<const A: usize, const B: usize> Clone for ModFourMultiplicative<A, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const A: usize, const B: usize> crate::claims::sealed::Sealed for ModFourMultiplicative<A, B> {}
impl<const A: usize, const B: usize> Claim for ModFourMultiplicative<A, B> {}
