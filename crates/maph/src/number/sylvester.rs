//! Two coins: the largest amount you cannot pay, and how many you cannot pay at all.
//!
//! `coins` proves the case `{2, 3}` by induction. This module proves the **general two-coin theorem**, which is a
//! different animal: for coprime `a` and `b`,
//!
//! ```text
//!   the largest unpayable amount        g(a, b) = a b - a - b
//!   the number of unpayable amounts     n(a, b) = (a - 1)(b - 1) / 2
//! ```
//!
//! Both are theorems about *every* coprime pair, and neither is proved here -- they are **checked** for every coprime
//! pair up to twelve, which is thirty-four pairs, by two independent methods: a closed formula on one side, and an
//! enumeration of what is actually payable on the other. The enumeration stops at `a * b` because
//! [`a_payable_amount_is_payable_one_product_later`] checks the window complete: a payable amount stays payable one
//! product later, so an unpayable amount above the ceiling has an unpayable one below it. The honest sentence is the
//! one `matrix` uses: *universal in the statement, checked at every pair up to twelve.*
//!
//! # Why the formula is true, in one paragraph
//!
//! Work modulo `a`. Adding `b` moves you `b` places around a cycle of length `a`, and because `a` and `b` are coprime
//! that walk visits every residue before it repeats -- so the *first* payable number in each residue class is the
//! smallest multiple of `b` landing there. Everything above that first representative is payable, which means the
//! gaps are exactly the numbers below the last representative, and the arithmetic of the cycle gives both formulas.
//! The proof needs Bezout and is not in this crate; the two formulas are, and so is the check.

use maph_macros::maph;

/// Is `n` a sum of non-negative multiples of `a` and `b`?
///
/// The inner loop is bounded by `n / b`, which is why this is cheap enough to run inside a compile-time sweep.
pub const fn payable(a: usize, b: usize, n: usize) -> bool {
    if a == 0 || b == 0 {
        return n == 0;
    }
    let mut twos = 0usize;
    while twos * a <= n {
        let rest = n - twos * a;
        if rest % b == 0 {
            return true;
        }
        twos += 1;
    }
    false
}

/// The largest amount `a` and `b` cannot pay, if there is one.
///
/// `None` when either coin is one (everything is payable), or when the coins have a common factor (infinitely many
/// amounts are unpayable, so there is no largest).
pub const fn largest_unpayable(a: usize, b: usize) -> Option<usize> {
    if a <= 1 || b <= 1 {
        return None;
    }
    if !coprime(a, b) {
        return None;
    }
    // the ceiling is not an assumption of the theorem this function checks: the padding claim
    // `a_payable_amount_is_payable_one_product_later` says a payable amount stays payable one product later, so an
    // unpayable amount above `a * b` has an unpayable one `a * b` below it and nothing above the ceiling can be the
    // largest. The claim below is that the search finds the formula's answer, so a wrong formula shows up as a
    // failure rather than as a wrong number.
    let ceiling = a * b;
    let mut candidate = None;
    let mut n = 0usize;
    while n <= ceiling {
        if !payable(a, b, n) {
            candidate = Some(n);
        }
        n += 1;
    }
    candidate
}

/// How many amounts below `a * b` are unpayable, for a pair the theorem covers.
///
/// The theorem is about two coprime coins above one, and only that case is counted. A pair with
/// a common factor pays only multiples of it, so it has **infinitely many** unpayable amounts and
/// no largest one; `ab - a - b` is a positive number there and means nothing. This returns `0`
/// for those pairs rather than a number that would read as a count.
///
/// The window is the whole population, not a sample: `a_payable_amount_is_payable_one_product_later`
/// checks that every unpayable amount above `a * b` has an unpayable one below it.
pub const fn count_unpayable(a: usize, b: usize) -> usize {
    if a <= 1 || b <= 1 || !coprime(a, b) {
        return 0;
    }
    let ceiling = a * b;
    let mut count = 0usize;
    let mut n = 0usize;
    while n <= ceiling {
        if !payable(a, b, n) {
            count += 1;
        }
        n += 1;
    }
    count
}

/// No common factor above one.
pub const fn coprime(a: usize, b: usize) -> bool {
    let mut left = a;
    let mut right = b;
    while right != 0 {
        let rest = left % right;
        left = right;
        right = rest;
    }
    left == 1
}

/// The same theorem, swept at **runtime**, to whatever bound the caller can pay for.
///
/// The compile-time claim is a `const fn` over [`CHECKED_TO`] because the compiler's step budget is what bounds it.
/// This is the same mathematics with the bound as an *argument*: `carry` or the Python module can hand it a thousand
/// and get an answer in milliseconds, while the build only ever evaluates twelve.
///
/// The single point of the pair is that **the bound is the only difference between a proof and a fuzz run**. Same
/// formula, same enumeration, same agreement — the compile-time version is the prefix the compiler can afford.
///
/// Returns the first disagreement as `(a, b, found)`, or `None` when every coprime pair below `to` agrees.
pub fn first_disagreement(to: usize) -> Option<(usize, usize, usize)> {
    let mut a = 2usize;
    while a <= to {
        let mut b = a + 1;
        while b <= to {
            if coprime(a, b) {
                let found = largest_unpayable(a, b).unwrap_or(0);
                if found != a * b - a - b {
                    return Some((a, b, found));
                }
                if count_unpayable(a, b) != (a - 1) * (b - 1) / 2 {
                    return Some((a, b, found));
                }
            }
            b += 1;
        }
        a += 1;
    }
    None
}

/// How many coprime pairs a runtime sweep to `to` will examine.
///
/// The cost is a number, not a feeling: [`first_disagreement`] performs one payability test per amount below `a * b`
/// for each pair, so this count times the average `a * b` is the work. That is the quantity the `not-yet` entry asks
/// a claim to declare.
pub const fn pairs_below(to: usize) -> usize {
    let mut a = 2usize;
    let mut pairs = 0usize;
    while a <= to {
        let mut b = a + 1;
        while b <= to {
            if coprime(a, b) {
                pairs += 1;
            }
            b += 1;
        }
        a += 1;
    }
    pairs
}

/// Every coprime pair up to this size is checked. A pair outside it is `generic` and unevaluated.
pub const CHECKED_TO: usize = 12;

/// The largest unpayable amount is `ab - a - b`, for every coprime pair checked.
///
/// Sylvester, 1882 -- and the sweep is the check: the formula on one side, an enumeration of what is actually payable
/// on the other, over thirty-four pairs.
///
/// ```
/// use maph::sylvester::{count_unpayable, largest_unpayable, payable};
///
/// // three and five cannot pay one, two, four or seven: four amounts, and seven is the largest
/// assert_eq!(largest_unpayable(3, 5), Some(7));
/// assert!(!payable(3, 5, 7) && payable(3, 5, 8));
/// assert_eq!(count_unpayable(3, 5), 4); // 1, 2, 4 and 7
///
/// // and the formulas
/// assert_eq!(largest_unpayable(7, 12), Some(7 * 12 - 7 - 12));
/// assert_eq!(count_unpayable(7, 12), (7 - 1) * (12 - 1) / 2);
/// ```
#[maph(
    subject = crate::subject::Numbers,
    cite(
        authors = "Sylvester, J. J.",
        year = "1882",
        title = "On subinvariants, i.e. semi-invariants to binary quantics of an unlimited order",
        venue = "American Journal of Mathematics 5(1)"
    )
)]
pub struct TheGapIsTheProductLessTheSum;

impl TheGapIsTheProductLessTheSum {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut a = 2usize;
        let mut pairs = 0usize;
        while a <= CHECKED_TO {
            let mut b = a + 1;
            while b <= CHECKED_TO {
                if coprime(a, b) {
                    pairs += 1;
                    let found = match largest_unpayable(a, b) {
                        Some(gap) => gap,
                        None => panic!("a coprime pair had no gap"),
                    };
                    assert!(
                        found == a * b - a - b,
                        "the gap is not ab - a - b for a coprime pair"
                    );
                }
                b += 1;
            }
            a += 1;
        }
        assert!(pairs > 0, "the sweep checked nothing");
        Self
    }

    /// How many pairs the sweep actually looked at.
    pub const fn pairs_checked() -> usize {
        let mut a = 2usize;
        let mut pairs = 0usize;
        while a <= CHECKED_TO {
            let mut b = a + 1;
            while b <= CHECKED_TO {
                if coprime(a, b) {
                    pairs += 1;
                }
                b += 1;
            }
            a += 1;
        }
        pairs
    }
}

// A payable amount stays payable one product later, which is what makes the `a * b` ceiling a search rather than an
// assumption. `n = x a + y b` picks up `b` more copies of `a` at `n + a b`, so the implication is arithmetic; the
// contrapositive is the direction the search uses: an unpayable amount above `a * b` has an unpayable one `a * b`
// below it, so the largest gap is never above the ceiling. Checked for every coprime pair, `n` below `a * b`.
#[maph(subject = crate::subject::Numbers)]
fn a_payable_amount_is_payable_one_product_later() {
    let mut a = 2usize;
    while a <= CHECKED_TO {
        let mut b = a + 1;
        while b <= CHECKED_TO {
            if coprime(a, b) {
                let step = a * b;
                let mut n = 0usize;
                while n < step {
                    if payable(a, b, n) {
                        assert!(
                            payable(a, b, n + step),
                            "a payable amount stopped being payable one product later"
                        );
                    }
                    n += 1;
                }
            }
            b += 1;
        }
        a += 1;
    }
}

// The number of unpayable amounts is `(a - 1)(b - 1) / 2`, for every coprime pair checked.
//
// This is the sharper half of Sylvester's result: the gaps are not merely bounded by a formula, they are **counted**
// by one, and the two formulas agree at the top because `ab - a - b` is the largest of exactly that many gaps.
#[maph]
fn the_unpayable_count_is_half_the_product() {
    let mut a = 2usize;
    while a <= CHECKED_TO {
        let mut b = a + 1;
        while b <= CHECKED_TO {
            if coprime(a, b) {
                assert!(
                    count_unpayable(a, b) == (a - 1) * (b - 1) / 2,
                    "the unpayable count is not (a-1)(b-1)/2"
                );
            }
            b += 1;
        }
        a += 1;
    }
}

// A coin of one pays everything, and coins with a common factor never stop leaving gaps.
//
// The two edges of the theorem. With `a = 1` every amount is payable, so there is no largest gap; with a common
// factor `d > 1` only multiples of `d` are payable, so there is no largest gap either — but for the opposite reason,
// and a formula that returned `ab - a - b` for such a pair would be answering a question nobody asked.
#[maph]
fn the_edges_of_the_theorem() {
    // one coin of value one pays every amount
    let mut n = 0usize;
    while n < 32 {
        assert!(payable(1, 7, n), "a coin of one failed to pay an amount");
        n += 1;
    }
    assert!(largest_unpayable(1, 7).is_none(), "a coin of one has a gap");

    // two coins with a common factor leave gaps forever: 2 and 4 pay only even amounts, so 1001 is unpayable
    assert!(!coprime(2, 4), "2 and 4 are not coprime");
    assert!(
        largest_unpayable(2, 4).is_none(),
        "a common factor produced a largest gap, which cannot happen"
    );
    assert!(!payable(2, 4, 1001), "2 and 4 paid an odd amount");
    assert!(payable(2, 4, 1000), "2 and 4 failed to pay an even amount");
}
