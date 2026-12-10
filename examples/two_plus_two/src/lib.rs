//! `2 + 2 = 4`, as the smallest complete proof in the crate.
//!
//! The shape is three things, and every other crate in `examples/` is this with more steps: a **claim**
//! ([`SameNumber`]), a **term** that can only be written when the claim is true ([`SameNumber::refl`]), and the
//! compiler doing the arithmetic that decides it.
//!
//! ```
//! use maph::claims::SameNumber;
//!
//! // the only maker there is
//! let _ = SameNumber::<{ 2 + 2 }, 4>::refl();
//! ```
//!
//! Move either side by one and there is nothing to write:
//!
//! ```compile_fail
//! use maph::claims::SameNumber;
//!
//! let _ = SameNumber::<{ 2 + 2 }, 5>::refl();
//! ```

use maph::claims::SameNumber;

/// The claim, held: `2 + 2` and `4` are the same number.
pub const THEOREM: SameNumber<{ 2 + 2 }, 4> = SameNumber::<{ 2 + 2 }, 4>::refl();

/// The same equation with something to compute on each side, so the arithmetic is the compiler's rather than the
/// reader's.
pub const ALSO: SameNumber<{ 255 + 1 }, { 2 * 128 }> =
    SameNumber::<{ 255 + 1 }, { 2 * 128 }>::refl();
