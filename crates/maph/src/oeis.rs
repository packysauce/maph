//! An external corpus, as claims: the parity of OEIS A100474.
//!
//! # Why this module exists
//!
//! `google-deepmind/formal-conjectures` states 8,524 theorems and marks 1,898 of them `research open`. The OEIS slice
//! is 366 entries, 229 of which carry an open conjecture, and 147 of those are **existential** — `∃ n, P(a n)` — which
//! a search can settle positively rather than merely check.
//!
//! This is one of them, and the honest reach is small: `a(n)` leaves `usize` at `n = 9`, so the conjecture itself is out
//! of range. What is *not* out of range is a structural fact about the recurrence, and it is a real reduction: any
//! prime beyond `a(2) = 5` sits at an even index.
//!
//! # The sequence
//!
//! ```text
//!   a(0) = 0,  a(1) = 1
//!   a(n+2) = (product of primes with index in [tri(n+1)-1, tri(n+2)-1)) - a(n+1)
//! ```
//!
//! # The claim
//!
//! For `n >= 2`, `a(n)` is odd exactly when `n` is even. The reason is the recurrence mod two and nothing else: every
//! prime in the block has index at least 2, so every one is odd, so the block product is odd, so `a(n+2) = 1 - a(n+1)`
//! flips the parity at every step. The `n >= 2` bound is load-bearing because the block for `n = 0` contains 2 and 3,
//! making `a(2) = 5` odd at an even index — which is the base case, not a counterexample.

use maph_macros::maph;

/// The n-th triangular number.
pub const fn triangular(n: usize) -> usize {
    n * (n + 1) / 2
}

/// Is `n` prime? Trial division.
pub const fn is_prime(n: usize) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2usize;
    while d <= n / d {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// The `i`-th prime, counting from zero: `nth_prime(0) = 2`.
pub const fn nth_prime(i: usize) -> usize {
    let mut seen = 0usize;
    let mut candidate = 2usize;
    loop {
        if is_prime(candidate) {
            if seen == i {
                return candidate;
            }
            seen += 1;
        }
        candidate += 1;
    }
}

/// The product of the primes in A100474's `n`-th block, modulo `q`.
pub const fn block_product_mod(n: usize, q: usize) -> usize {
    let mut product = 1usize % q;
    let mut k = triangular(n + 1) - 1;
    let end = triangular(n + 2) - 1;
    while k < end {
        product = (product * (nth_prime(k) % q)) % q;
        k += 1;
    }
    product
}

/// `a(n)` modulo `q`, carried through the recurrence.
pub const fn a_mod(n: usize, q: usize) -> usize {
    if n == 0 {
        return 0 % q;
    }
    if n == 1 {
        return 1 % q;
    }
    let mut a = 1 % q;
    let mut m = 0usize;
    while m + 2 <= n {
        let product = block_product_mod(m, q);
        a = (product + q - a % q) % q;
        m += 1;
    }
    a
}

/// The same number by the **closed form**, so the recurrence is never compared against itself.
///
/// Unrolling `a(m+2) = P(m) - a(m+1)` gives an alternating sum of block products plus one term: the geometric shape
/// with a sign, in integers. Two carriers of one number is a cross-check; one carrier twice would be a copy.
pub const fn a_mod_closed_form(n: usize, q: usize) -> usize {
    if n == 0 {
        return 0 % q;
    }
    let mut total = 0usize;
    let mut m = 0usize;
    while m + 2 <= n {
        let product = block_product_mod(m, q);
        let sign = (n - 2 - m) % 2;
        total = if sign == 0 {
            (total + product) % q
        } else {
            (total + q - product) % q
        };
        m += 1;
    }
    let last_sign = (n - 1) % 2;
    if last_sign == 0 {
        (total + 1) % q
    } else {
        (total + q - 1) % q
    }
}

/// An index of the sequence, as a type.
pub trait Index {
    /// Which term.
    const N: usize;
}

/// The premise: the index is past the block that contains `2` and `3`, so its product is odd.
pub trait BeyondTheFirstBlock: Index {}

pub struct Two;
pub struct Three;
pub struct Four;
pub struct Six;
pub struct Eight;
pub struct Ten;
pub struct Twelve;

impl Index for Two {
    const N: usize = 2;
}
impl Index for Three {
    const N: usize = 3;
}
impl Index for Four {
    const N: usize = 4;
}
impl Index for Six {
    const N: usize = 6;
}
impl Index for Eight {
    const N: usize = 8;
}
impl Index for Ten {
    const N: usize = 10;
}
impl Index for Twelve {
    const N: usize = 12;
}

impl BeyondTheFirstBlock for Two {}
impl BeyondTheFirstBlock for Three {}
impl BeyondTheFirstBlock for Four {}
impl BeyondTheFirstBlock for Six {}
impl BeyondTheFirstBlock for Eight {}
impl BeyondTheFirstBlock for Ten {}
impl BeyondTheFirstBlock for Twelve {}

/// `a(n)` is odd exactly when `n` is even, for every index past the first block.
///
/// One body, every instance. The first assertion catches an index that is outside the premise — which is what makes the
/// `n >= 2` bound a claim rather than a comment.
pub const fn a_is_odd_exactly_at_even_indices<T: BeyondTheFirstBlock>() {
    assert!(T::N >= 2, "the index is below the premise's range");
    let want = if T::N % 2 == 0 { 1 } else { 0 };
    assert!(
        a_mod(T::N, 2) == want,
        "a(n) did not have the parity its index predicts"
    );
}

/// Every index in the window has the parity its index predicts, and **both carriers agree**.
pub const fn every_index_below(up_to: usize) -> bool {
    let mut n = 2usize;
    while n <= up_to {
        if a_mod(n, 2) != a_mod_closed_form(n, 2) {
            return false;
        }
        let want = if n % 2 == 0 { 1 } else { 0 };
        if a_mod(n, 2) != want {
            return false;
        }
        n += 1;
    }
    true
}

/// The instances are the claim, and they are evaluated while the crate compiles.
#[maph(cite(
    authors = "OEIS Foundation",
    year = "2026",
    title = "A100474: smallest k such that k + a(n-1) has the first n unused prime factors",
    venue = "The On-Line Encyclopedia of Integer Sequences, https://oeis.org/A100474"
))]
fn the_sequence_is_odd_exactly_at_even_indices() {
    a_is_odd_exactly_at_even_indices::<Two>();
    a_is_odd_exactly_at_even_indices::<Three>();
    a_is_odd_exactly_at_even_indices::<Four>();
    a_is_odd_exactly_at_even_indices::<Six>();
    a_is_odd_exactly_at_even_indices::<Eight>();
    a_is_odd_exactly_at_even_indices::<Ten>();
    a_is_odd_exactly_at_even_indices::<Twelve>();
    assert!(
        every_index_below(13),
        "the sweep found an index whose parity disagreed"
    );
}
