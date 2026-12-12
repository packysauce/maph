//! The N-th roots of unity sum to zero, in `Z[zeta_N]`.
//!
//! It lived in `analysis::symbol` beside the constant `pi`, and the whole file therefore needed `gauss` — a carrier
//! — which made `symbol` unable to move down to where the rest of the circle lives. The claim is arithmetic over
//! cyclotomic integers, so it belongs with them.

use maph_macros::maph;

/// The claim that the `N`-th roots of unity sum to zero.
///
/// The one non-trivial rule in the table, and the reason characters are
/// orthogonal — the engine behind every `sum over chi` in the theory.
///
/// ```
/// use maph::roots::RootsSumToZero;
///
/// // the fourth roots cancel pairwise
/// let cancel = RootsSumToZero::<4>::witness();
/// # let _ = cancel;
/// ```
///
/// ```compile_fail
/// use maph::roots::RootsSumToZero;
/// // there is only one first root, and it is 1, which is not zero
/// const ONE: RootsSumToZero<1> = RootsSumToZero::<1>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct RootsSumToZero<const N: usize>;

impl<const N: usize> RootsSumToZero<N> {
    /// Hand over the cancellation, or refuse.
    ///
    /// The sum itself: `1 + zeta + zeta^2 + ... + zeta^(N-1)` in `Z[zeta_N]`, which the geometric series sends to
    /// zero because `zeta^N = 1` and `zeta != 1`.
    pub const fn witness() -> Self {
        assert!(N >= 2, "one root is just 1, which does not sum to zero");
        let mut total = crate::gauss::Elem::<crate::gauss::Root<N>>::zero();
        let mut k = 0usize;
        while k < N {
            total = total.add(&crate::gauss::Elem::<crate::gauss::Root<N>>::root(k));
            k += 1;
        }
        assert!(
            matches!(total.as_rational(), Some(0)),
            "the N-th roots of unity did not sum to zero"
        );
        // The control: one root short, the sum is `-zeta^(N-1)`, which is not a whole number for `N >= 2`. So this
        // is arithmetic and not a gate -- a body that summed the wrong number of roots would not pass.
        let mut short = crate::gauss::Elem::<crate::gauss::Root<N>>::zero();
        let mut k = 0usize;
        while k + 1 < N {
            short = short.add(&crate::gauss::Elem::<crate::gauss::Root<N>>::root(k));
            k += 1;
        }
        assert!(
            !matches!(short.as_rational(), Some(0)),
            "a sum one root short also vanished, so the sweep is not doing the arithmetic"
        );
        Self
    }
}
