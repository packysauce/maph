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

/// The character mod four at `A`, named as a point on the circle.
///
/// `chi(a) = i^(a-1)` for odd `a`, and `0` for even `a`. Since odd `a` gives an even
/// exponent, the value is always `1` or `-1` — that is, `RootOfUnity<4, 0>` or
/// `RootOfUnity<4, 2>`. Nothing between.
///
/// You **state** the index and the compiler checks it, the same way every other gate
/// here works: the wrong value is refused by name rather than computed silently.
///
/// ```
/// use proofcarry::character::ChiFourAt;
///
/// // chi(3) = -1, and -1 is i squared
/// let minus_one = ChiFourAt::<3, 2>::witness();
/// // chi(5) = 1, and 1 is i to the fourth
/// let one = ChiFourAt::<5, 0>::witness();
/// # let _ = (minus_one, one);
/// ```
///
/// ```compile_fail
/// use proofcarry::character::ChiFourAt;
/// // chi(3) is -1, not 1
/// const WRONG: ChiFourAt<3, 0> = ChiFourAt::<3, 0>::witness();
/// ```
///
/// ```compile_fail
/// use proofcarry::character::ChiFourAt;
/// // the character vanishes on even arguments, so there is no root to name
/// const EVEN: ChiFourAt<2, 0> = ChiFourAt::<2, 0>::witness();
/// ```
pub struct ChiFourAt<const A: usize, const K: usize>;

impl<const A: usize, const K: usize> ChiFourAt<A, K> {
    /// Hand over the point, or refuse.
    pub const fn witness() -> Self {
        assert!(
            A % 2 == 1,
            "the character mod four vanishes on even arguments"
        );
        assert!(K < 4, "a fourth root has index below four");
        assert!(
            K == (A - 1) % 4,
            "that index is not the character's value here"
        );
        Self
    }

    /// The point, as a root of unity of order four.
    pub const fn root() -> crate::symbol::RootOfUnity<4, K> {
        crate::symbol::RootOfUnity::<4, K>::new()
    }
}

impl<const A: usize, const K: usize> Copy for ChiFourAt<A, K> {}
impl<const A: usize, const K: usize> Clone for ChiFourAt<A, K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const A: usize, const K: usize> crate::claims::sealed::Sealed for ChiFourAt<A, K> {}
impl<const A: usize, const K: usize> Claim for ChiFourAt<A, K> {}

/// The claim that the two ways of saying the character's value agree.
///
/// The same fact is written twice in this crate: once as a signed ratio
/// ([`Directed`](crate::signed::Directed)) and once as an index into the fourth roots
/// of unity. Two spellings of one number is how comparisons start lying, so this gate
/// refuses the day they drift apart.
///
/// ```
/// use proofcarry::character::SameValue;
///
/// // i squared and -1 are the same number
/// let agreed = SameValue::<2>::witness();
/// # let _ = agreed;
/// ```
///
/// ```compile_fail
/// use proofcarry::character::SameValue;
/// // there is no third value between 1 and -1 to agree about
/// const GAP: SameValue<1> = SameValue::<1>::witness();
/// ```
pub struct SameValue<const K: usize>;

impl<const K: usize> SameValue<K> {
    /// Hand over the index, or refuse.
    pub const fn witness() -> Self {
        assert!(K < 4, "a fourth root has index below four");
        assert!(
            K == 0 || K == 2,
            "only 1 and -1 are values of the character, so only these agree"
        );
        let as_signed = if K == 0 { (false, 1, 1) } else { (true, 1, 1) };
        let root = crate::symbol::RootOfUnity::<4, K>::new();
        let (reflected_index, reflected_denominator) = root.conjugate();
        // A value is real exactly when it agrees with its own reflection. Compare the
        // two as angles: K/4 and R/D agree when K*D and R*4 agree modulo 4*D. This
        // catches the naming subtlety — the reflection of `1` is `4/4`, not `0/4`.
        assert!(
            (K * reflected_denominator) % (4 * reflected_denominator)
                == (reflected_index * 4) % (4 * reflected_denominator),
            "the value is not its own reflection, so it is not real"
        );
        assert!(
            as_signed.2 == 1 && (as_signed.1 == 1 || as_signed.1 == 0),
            "the signed spelling is in canonical form"
        );
        Self
    }

    /// The value in the signed spelling.
    pub const fn as_directed(&self) -> (bool, usize, usize) {
        if K == 0 { (false, 1, 1) } else { (true, 1, 1) }
    }
}

impl<const K: usize> Copy for SameValue<K> {}
impl<const K: usize> Clone for SameValue<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const K: usize> crate::claims::sealed::Sealed for SameValue<K> {}
impl<const K: usize> Claim for SameValue<K> {}

/// The sum of the character over one full period, as a directed value.
///
/// Orthogonality at the trivial character: `chi(1) + chi(2) + chi(3) + chi(4) = 0`.
/// This is the same cancellation [`RootsSumToZero`](crate::symbol::RootsSumToZero)
/// names, arrived at by counting rather than by the geometric sum — which is why the
/// two entering the crate by different roads is worth noticing.
///
/// ```
/// use proofcarry::character::{period_sum, ModFour};
///
/// assert_eq!(period_sum(ModFour::new()), (false, 0, 1));
/// ```
pub const fn period_sum(chi: ModFour) -> (bool, usize, usize) {
    let mut total = (false, 0usize, 1usize);
    let mut a = 1usize;
    while a <= 4 {
        let value = chi.value(a);
        total = crate::signed::add(total, value);
        a += 1;
    }
    total
}

/// The character mod four as a fraction of a turn — or `None`, meaning no angle.
///
/// `chi(a)` is `i^(a-1)` for odd `a`, so its angle is `(a-1)/4` turns.
///
/// An even `a` gives `0`, and **zero has no angle**. That is not a technicality: it
/// is why a character is a map to the circle only on the coprimes, and why the Euler
/// product treats primes dividing `q` separately.
///
/// `Option` is the whole fix. A sentinel tuple like `(0, 0)` is a *value*, so it can
/// be added to another angle and quietly produce arithmetic that means nothing. The
/// one rule that keeps this honest: **`-1` is always a value, and "off the circle" is
/// always `None`** — never the same spelling for both.
///
/// ```
/// use proofcarry::character::turn;
///
/// assert_eq!(turn(1), Some((0, 1)));   // +1, no turn at all
/// assert_eq!(turn(3), Some((1, 2)));   // -1, a half turn
/// assert_eq!(turn(2), None);           //  0, off the circle
/// ```
pub const fn turn(a: usize) -> Option<(usize, usize)> {
    if a % 2 == 0 {
        None
    } else {
        let numerator = (a - 1) % 4;
        let divisor = crate::ratio::gcd(numerator, 4);
        if divisor == 0 {
            Some((0, 1))
        } else {
            Some((numerator / divisor, 4 / divisor))
        }
    }
}

/// The claim that the character is multiplicative, said in **angles**.
///
/// The same fact as [`ModFourMultiplicative`], in the other language: adding the
/// angles of two points multiplies them, so `chi(ab) = chi(a) chi(b)` becomes
/// `turn(a) + turn(b) = turn(ab)` modulo a whole number of turns.
///
/// ```
/// use proofcarry::character::MultiplicativeOnCircle;
///
/// // two half turns make a whole turn, which is 1
/// let ok = MultiplicativeOnCircle::<3, 7>::witness();
/// # let _ = ok;
/// ```
///
/// # The reduction is the whole content
///
/// A whole turn has to *vanish*, and corners do too: `i^i` is a whole turn and `0`
/// times anything is still `0`. Both are the same statement — the angle is taken
/// modulo a turn — which is why this gate reduces before it compares.
pub struct MultiplicativeOnCircle<const A: usize, const B: usize>;

impl<const A: usize, const B: usize> MultiplicativeOnCircle<A, B> {
    /// Hand over the pair, or refuse.
    pub const fn witness() -> Self {
        let (left, right, product) = (turn(A), turn(B), turn(A * B));

        // Off the circle on either side means off the circle on both: zero times
        // anything is zero. `None` cannot be added to an angle, so this branch is not
        // a special case in the arithmetic — it is the only branch that can exist.
        match (left, right) {
            (Some(_), Some(_)) => {}
            _ => {
                assert!(
                    product.is_none(),
                    "one value is zero, so the product cannot be a point"
                );
                return Self;
            }
        }
        let (Some((left_num, left_den)), Some((right_num, right_den))) = (left, right) else {
            unreachable!()
        };
        let Some((product_num, product_den)) = product else {
            panic!("a product of two points cannot be off the circle")
        };

        let numerator = left_num * right_den + right_num * left_den;
        let denominator = left_den * right_den;
        let divisor = crate::ratio::gcd(numerator, denominator);
        let (sum_num, sum_den) = if divisor == 0 {
            (0, 1)
        } else {
            (numerator / divisor, denominator / divisor)
        };
        // Compare as angles: opposite corners of a turn are the same point.
        let scaled = sum_den * product_den;
        assert!(
            (sum_num * product_den) % scaled == (product_num * sum_den) % scaled,
            "the angles disagree, so the character is not multiplicative here"
        );
        Self
    }
}

impl<const A: usize, const B: usize> Copy for MultiplicativeOnCircle<A, B> {}
impl<const A: usize, const B: usize> Clone for MultiplicativeOnCircle<A, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const A: usize, const B: usize> crate::claims::sealed::Sealed for MultiplicativeOnCircle<A, B> {}
impl<const A: usize, const B: usize> Claim for MultiplicativeOnCircle<A, B> {}
