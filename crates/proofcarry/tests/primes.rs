#![recursion_limit = "4096"]

//! Larger primes than the unit tests dare.
//!
//! The search walks from 2 to the square root, so its depth grows with the
//! divisor bound: the default limit of 128 covers primes up to about a thousand,
//! and 65521 needs a few thousand. If this file overflows, the search is not
//! looping; it is deeper than the limit.

use proofcarry::binary::{Prime, number};

fn prime<N: Prime>() {}

#[test]
fn larger_primes_resolve() {
    prime::<number!(251)>();
    prime::<number!(257)>();
    prime::<number!(1009)>();
    prime::<number!(4093)>();
    prime::<number!(65521)>();
}
