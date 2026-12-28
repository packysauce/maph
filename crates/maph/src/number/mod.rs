//! Whole numbers, and the structures built directly on them.
//!
//! The tower (`binary`), the bases it can be read in (`radix`), the things you can divide (`divisors`), and the
//! predicates that decide questions about them. Nothing here needs a limit or a field: if a module in this domain has a
//! claim, the claim is closed arithmetic.

pub mod address;
pub mod binary;
pub mod circle;
pub mod coins;
pub mod collatz;
pub mod convolution;
pub mod de_bruijn;
pub mod divisors;
pub mod double;
pub mod fix;
pub mod frac;
pub use frac::Frac;
pub mod index;
#[cfg(feature = "std")]
pub mod inert;
pub mod limbs;
pub mod log2;
pub mod monomial;
pub mod order;
pub mod phasor;
#[cfg(feature = "std")]
pub mod poly;
pub mod progression;
pub mod radix;
pub mod ramification;
pub mod ratio;
pub mod real;
pub mod ring;
pub mod series;
pub mod sign;
pub mod signed;
pub mod stern;
pub mod sylvester;
pub mod tower;
pub mod zero;
