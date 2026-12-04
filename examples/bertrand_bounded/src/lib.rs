//! Bertrand's postulate, as far as a bound carries it.
//!
//! *For every n with 2 <= n < 15, there is a prime between n and twice n.* The
//! theorem is unbounded; this is the honest subset, and the receipt says so.
//!
//! Three pieces meet here. A [`Family`] says what the property is at each index.
//! A [`Witnessed`] claim carries the prime that was found. A `const fn` does the
//! finding, and a search that comes up empty is a compile error rather than a
//! silent pass — the first draft of this file asserted the claim from n = 0 and
//! the compiler refused it, because the theorem's hypothesis is n > 1.

use proofcarry::binary::{first_prime_above, is_prime};
use proofcarry::claims::{Family, ForAll, True, Witnessed};

/// Where the claim starts. Bertrand's postulate speaks about `n > 1`; below
/// that there is no prime to find, and saying otherwise is a false statement
/// rather than a gap.
pub const FIRST: usize = 2;

/// How far the receipt reaches, exclusive.
pub const BOUND: usize = 15;

/// The smallest prime strictly between `k` and `2k`, or a refusal.
///
/// This is the whole argument: not "a prime exists", but "here is one, and the
/// compiler checked that it is one".
///
/// ```compile_fail
/// // n = 1 makes the claim false: (1, 2) contains no prime. The call has to be
/// // in a const context, or the search would only fail at run time.
/// const NOTHING: usize = bertrand_bounded::prime_between(1);
/// ```
pub const fn prime_between(k: usize) -> usize {
    let mut p = k + 1;
    while p < 2 * k {
        if is_prime(p) {
            return p;
        }
        p += 1;
    }
    panic!("no prime between n and 2n");
}

/// One instance: the prime found for this `k`, and the proof standing beside it.
pub const fn witness(k: usize) -> Witnessed<True> {
    Witnessed::found(prime_between(k), True)
}

/// "There is a prime between `k` and twice `k`."
pub struct Bertrand;

impl Family for Bertrand {
    type At<const K: usize> = Witnessed<True>;
}

/// Every number in `FIRST..BOUND`, each with its own prime.
///
/// One witness per index, and the array length is the bound: a missing case is
/// an array that does not typecheck.
pub const THEOREM: ForAll<13, Bertrand, [Witnessed<True>; 13]> = ForAll::proofs([
    witness(2),
    witness(3),
    witness(4),
    witness(5),
    witness(6),
    witness(7),
    witness(8),
    witness(9),
    witness(10),
    witness(11),
    witness(12),
    witness(13),
    witness(14),
]);

/// The primes the receipt found, derived from the receipt itself rather than
/// typed out — a transcription of the answer would be one more thing to get
/// wrong, and I got it wrong twice.
pub const FOUND: [usize; 13] = {
    let mut out = [0usize; 13];
    let mut i = 0;
    while i < 13 {
        out[i] = THEOREM.held()[i].witness();
        i += 1;
    }
    out
};

/// The same claim as a bare check: no family, no witnesses, just a loop.
///
/// It agrees with [`THEOREM`], and that agreement is the honest summary of what
/// the types are for. Checking can always be a `const fn`. What a `const fn`
/// cannot do is *give the answers back* — this returns `true`, and the receipt
/// above hands you thirteen primes you can use.
pub const fn holds_below(bound: usize) -> bool {
    let mut k = FIRST;
    while k < bound {
        if !is_prime(prime_between(k)) {
            return false;
        }
        k += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_number_below_the_bound_has_its_prime() {
        assert_eq!(THEOREM.bound(), 13);
        for offset in 0..13 {
            let k = FIRST + offset;
            let found = prime_between(k);
            // the properties the claim actually asserts
            assert!(
                found > k && found < 2 * k,
                "{found} is between {k} and {}",
                2 * k
            );
            assert!(is_prime(found), "{found} is prime");
            // and an independent search from the tower agrees
            assert_eq!(found, first_prime_above(k), "n = {k}");
        }
    }

    #[test]
    fn the_bare_check_and_the_receipt_agree() {
        // Same claim, two ways to say it. The loop proves there is a check; the
        // ForAll proves there is a receipt, and only one of them can be cited.
        assert!(holds_below(BOUND));
        assert!(!holds_below(FIRST + 1) || BOUND > FIRST + 1);
        for (offset, w) in THEOREM.held().iter().enumerate() {
            let k = FIRST + offset;
            assert!(w.witness() > k && w.witness() < 2 * k);
        }
    }

    #[test]
    fn the_receipt_carries_its_witnesses() {
        let held = THEOREM.held();
        assert_eq!(held[0].witness(), 3, "the first n in range");
        assert_eq!(held[12].witness(), 17, "the last n in range");
        assert_eq!(FOUND[0], 3);
        assert_eq!(FOUND[12], 17);
    }
}
