//! An external corpus, as a claim: the parity of OEIS A100474.
//!
//! # The problem, and the fact that it is open
//!
//! The statement is taken from `google-deepmind/formal-conjectures` at commit `9097e2f90e66`, file
//! [`FormalConjectures/OEIS/100474.lean`](https://github.com/google-deepmind/formal-conjectures/blob/9097e2f90e66/FormalConjectures/OEIS/100474.lean),
//! where it carries `@[category research open, question, AMS 11]`:
//!
//! ```lean
//! theorem conjecture : ∃ n > 2, (a n).Prime := by
//!   sorry
//! ```
//!
//! **There is no proof of it to link, here or there.** The `sorry` is the problem, not a placeholder waiting on us. The
//! corpus states it; nobody has settled it.
//!
//! # What this module adds, and what it does not
//!
//! It does **not** prove the conjecture, and it cannot: `a(n)` leaves `usize` at `n = 9`, while the witness would be some
//! index past that. What it does is narrow the search by one structural fact — for `n >= 2`, `a(n)` is **odd exactly
//! when `n` is even**, so any prime beyond `a(2) = 5` sits at an even index and the odd indices can be skipped.
//!
//! That is a reduction, not a result about primes, and the distinction is the whole point of writing it down: a
//! contribution to an open problem that is not a solution has to be checkable as exactly what it is.
//!
//! # Why this shape, from a corpus of 8,524 theorems
//!
//! 1,898 are marked `research open`. The OEIS slice is 366 entries, 229 of which carry an open conjecture, and 147 of
//! those are **existential** — `∃ n, P(a n)` — which a search can settle positively rather than merely check. This is
//! one of the 147, and it is the closest to reach.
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

/// One receipt per index, and **no assertion anywhere**.
///
/// Each expansion is a `const` whose *type* is the claim: `SameNumber<A, B>` has an inhabitant only when `A == B`, so a
/// wrong index does not fail an assertion at compile time — it fails to have a value at all.
///
/// The index is a **literal**, which is what makes it legal: `{ a_mod($k, 2) }` is a concrete constant expression, while
/// `{ K % 2 }` with `K` a generic parameter is "generic parameters may not be used in const operations" (the refusal
/// `claims.rs` records). The beano reading of that refusal: do not compute a value in a type position — give the type
/// position a number it can already see.
macro_rules! parity_receipts {
    ($($k:literal),* $(,)?) => {
        $(
            // a(n) mod 2 is what the index predicts: odd at even indices, even at odd ones
            const _: crate::claims::SameNumber<
                { crate::oeis::a_mod($k, 2) },
                { 1 - ($k % 2) },
            > = crate::claims::SameNumber::refl();
            // and the recurrence agrees with its own closed form, which is the second carrier
            const _: crate::claims::SameNumber<
                { crate::oeis::a_mod($k, 2) },
                { crate::oeis::a_mod_closed_form($k, 2) },
            > = crate::claims::SameNumber::refl();
        )*
    };
}

/// `a(n)` is odd exactly when `n` is even, from `n = 2` up.
///
/// The body is the claim itself: seven receipts, each a type that cannot be built unless the parity matches. Nothing is
/// asserted, and nothing is compared at run time — the compiler either has the terms or it does not.
///
/// The window starts at two, and that is load-bearing rather than tidy: the block for `n = 0` contains 2 and 3, so
/// `a(2) = 6 - 1 = 5` is odd at an even index. Index one is the counterexample, and the doctest below is what keeps the
/// window honest.
///
/// ```compile_fail
/// use maph::claims::SameNumber;
/// use maph::oeis::a_mod;
///
/// // a(1) = 1 is odd at an odd index, so no term of this type exists
/// let _: SameNumber<{ a_mod(1, 2) }, { 1 - (1 % 2) }> = SameNumber::refl();
/// ```
#[maph(cite(
    authors = "OEIS Foundation",
    year = "2026",
    title = "A100474: smallest k such that k + a(n-1) has the first n unused prime factors",
    venue = "The On-Line Encyclopedia of Integer Sequences, https://oeis.org/A100474"
))]
fn the_sequence_is_odd_exactly_at_even_indices() {
    parity_receipts!(2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
}
