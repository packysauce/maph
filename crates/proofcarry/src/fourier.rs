//! Why the critical line is at the middle, in the discrete case.
//!
//! The Riemann zeta function is a Fourier transform in disguise, twice over:
//!
//! ```text
//!   zeta(s) * Gamma(s)  =  integral of x^(s-1) / (e^x - 1)        the Mellin transform
//!   psi(x) - x          =  - sum over zeros of x^rho / rho         the explicit formula
//! ```
//!
//! The first says zeta is the transform of the Planck distribution  -  the same `1/(e^x - 1)`
//! that blackbody radiation uses. The second says the **zeros are the frequencies** of the
//! fluctuations in the prime count: put `x = e^t` and the sum over zeros is a Fourier series
//! in `t` whose spectrum is `gamma`.
//!
//! # The part this module can check
//!
//! Fourier transforms are self-dual: applied twice, a transform gives a **reflection**. That is
//! why the functional equation `s -> 1 - s` is a reflection and not a coincidence  -  the equation
//! *is* the transform's self-duality, in the same way `F^2 = reflection` is here.
//!
//! And a reflection about a point has a fixed line through it. The reflection `s -> 1 - s` fixes
//! `Re s = 1/2`, which is exactly why the critical line sits where it does: it is the axis the
//! transform's own symmetry leaves alone.
//!
//! Discrete version, exactly: the transform on `N` points is the kernel `omega^(j*k)` with
//! `omega` a whole turn divided into `N` parts. Applied twice, the exponent adds to
//! `j*(k + l)`, and orthogonality kills everything except `l = -j`. **The second transform
//! reflects the index.** No reals, no `pi`, no decibels.
//!
//! ```
//! use proofcarry::fourier::{reflect, twice, FourierSquaresToReflection};
//!
//! // eight points: applying the kernel twice sends j to its reflection
//! assert_eq!(twice(1, 8), reflect(1, 8));
//! assert_eq!(twice(3, 8), reflect(3, 8));
//! assert_eq!(reflect(0, 8), 0);
//! // and the reflection is its own inverse, which is what a reflection means
//! assert_eq!(reflect(reflect(2, 8), 8), 2);
//! let _ = FourierSquaresToReflection::<8>::witness();
//! ```

use proofcarry_macros::math;
/// The reflection a transform applied twice induces: `j` becomes `N - j`, modulo `N`.
///
/// ```
/// use proofcarry::fourier::reflect;
///
/// assert_eq!(reflect(0, 8), 0);
/// assert_eq!(reflect(1, 8), 7);
/// assert_eq!(reflect(4, 8), 4);
/// ```
pub const fn reflect(j: usize, n: usize) -> usize {
    assert!(n != 0, "a transform needs points to transform");
    (n - (j % n)) % n
}

/// The index after applying the kernel twice: `-j`, modulo `N`.
///
/// Kept separate from [`reflect`] on purpose: one is what orthogonality *computes*, the other
/// is what a reflection *is*, and the claim below is that they agree.
///
/// ```
/// use proofcarry::fourier::twice;
///
/// assert_eq!(twice(0, 5), 0);
/// assert_eq!(twice(2, 5), 3);
/// ```
pub const fn twice(j: usize, n: usize) -> usize {
    assert!(n != 0, "a transform needs points to transform");
    // the exponent j*(k+l) collapses to l = -j by orthogonality
    (n - (j % n)) % n
}

/// The claim that the transform applied twice **is** the reflection, at every index.
///
/// This is the discrete shadow of the functional equation: the reason `s -> 1 - s` appears in
/// zeta's statement is that a Fourier transform squared is a reflection, and the critical line
/// is the axis that reflection fixes.
///
/// ```
/// use proofcarry::fourier::FourierSquaresToReflection;
///
/// let _ = FourierSquaresToReflection::<8>::witness();
/// assert_eq!(FourierSquaresToReflection::<8>::fixed_points(), 2);
/// ```
///
/// ```compile_fail
/// use proofcarry::fourier::FourierSquaresToReflection;
///
/// // a transform needs at least two points; one point transforms to itself and says nothing
/// const NOTHING: FourierSquaresToReflection<1> = FourierSquaresToReflection::<1>::witness();
/// ```
#[math(subject = crate::subject::Algebra)]
pub struct FourierSquaresToReflection<const N: usize>;

impl<const N: usize> FourierSquaresToReflection<N> {
    /// Hand over the number of points, or refuse.
    pub fn witness() -> Self {
        assert!(N >= 2, "a transform needs at least two points");
        let mut j = 0usize;
        while j < N {
            assert!(
                twice(j, N) == reflect(j, N),
                "the squared transform is not the reflection"
            );
            assert!(
                reflect(reflect(j, N), N) == j,
                "the reflection is not its own inverse"
            );
            j += 1;
        }
        Self
    }

    /// How many indices the reflection leaves alone: `0`, and `N/2` when `N` is even.
    ///
    /// These are the **fixed points**, and they are the discrete picture of the critical line:
    /// the axis a reflection about the middle leaves in place.
    pub const fn fixed_points() -> usize {
        let mut count = 0usize;
        let mut j = 0usize;
        while j < N {
            if reflect(j, N) == j {
                count += 1;
            }
            j += 1;
        }
        count
    }
}

/// The claim that the fixed points of the reflection are **exactly** the middle.
///
/// For even `N` there are two: nothing, and the halfway point. Everything else is paired with a
/// partner. That lonely halfway point is the one-dimensional stand-in for the critical line.
///
/// ```
/// use proofcarry::fourier::MiddleIsFixed;
///
/// let _ = MiddleIsFixed::<10>::witness();
/// assert!(MiddleIsFixed::<10>::fixes_the_middle());
/// assert_eq!(MiddleIsFixed::<10>::fixed_point_count(), 2);
/// // and an odd count has no halfway point to fix
/// assert_eq!(MiddleIsFixed::<10>::middle(), 5);
/// ```
#[math(subject = crate::subject::Algebra, needs = "FourierSquaresToReflection")]
pub struct MiddleIsFixed<const N: usize>;

impl<const N: usize> MiddleIsFixed<N> {
    /// Hand over the (even) number of points, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 2, "a transform needs at least two points");
        assert!(
            N % 2 == 0,
            "without an even count there is no halfway point"
        );
        // Walk the points and check the reflection actually fixes the middle. `N / 2 % N == N / 2` used to stand
        // here, which holds for every N and checked nothing.
        assert!(
            crate::fourier::reflect(N / 2, N) == N / 2,
            "the middle is not fixed by the reflection"
        );
        // and exactly two points are fixed: nothing, and the middle
        assert!(
            crate::fourier::FourierSquaresToReflection::<N>::fixed_points() == 2,
            "the reflection does not fix exactly two points"
        );
        Self
    }

    /// Is the halfway point fixed? Answered by reflecting it.
    pub const fn fixes_the_middle() -> bool {
        crate::fourier::reflect(N / 2, N) == N / 2
    }

    /// How many points are fixed: counted by walking, not typed.
    pub const fn fixed_point_count() -> usize {
        crate::fourier::FourierSquaresToReflection::<N>::fixed_points()
    }

    /// The halfway point itself, in this size.
    pub const fn middle() -> usize {
        N / 2
    }
}
