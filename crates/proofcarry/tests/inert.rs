//! The inert primes: the residues halve exactly, the primes inherit it only on average.

use proofcarry::inert::{
    TheClassificationIsAPartition, TheLeadIsNotLostInTheWindow, TheResiduesSplitEvenly, inert,
    is_prime, period, positive_residues, prime_count, ramified, split,
};

const PARTITION: TheClassificationIsAPartition = TheClassificationIsAPartition::witness();
const HALVED: TheResiduesSplitEvenly = TheResiduesSplitEvenly::witness();
const BIASED: TheLeadIsNotLostInTheWindow = TheLeadIsNotLostInTheWindow::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (PARTITION, HALVED, BIASED);
}

#[test]
fn the_three_classes_are_a_partition_of_the_primes() {
    for d in proofcarry::kronecker::D_VALUES {
        for limit in [13usize, 50, 120] {
            assert_eq!(
                inert(d, limit) + split(d, limit) + ramified(d, limit),
                prime_count(limit),
                "d={d} limit={limit}"
            );
        }
    }
}

#[test]
fn the_residue_classes_balance_over_a_period() {
    for d in proofcarry::kronecker::D_VALUES {
        assert_eq!(
            positive_residues(d),
            proofcarry::inert::negative_residues(d),
            "d={d} over a period of {}",
            period(d)
        );
    }
}

#[test]
fn the_prime_count_agrees_with_a_sieve() {
    // a sieve, so the trial-division counter has something to disagree with
    const CEILING: usize = 500;
    let mut sieve = [true; CEILING + 1];
    sieve[0] = false;
    sieve[1] = false;
    let mut i = 2usize;
    while i * i <= CEILING {
        if sieve[i] {
            let mut j = i * i;
            while j <= CEILING {
                sieve[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    let sieved = sieve.iter().filter(|flag| **flag).count();
    assert_eq!(prime_count(CEILING), sieved);
    for (n, flag) in sieve.iter().enumerate() {
        assert_eq!(is_prime(n), *flag, "n={n}");
    }
}

#[test]
fn the_inert_primes_are_the_three_mod_four_ones() {
    // for d = -4 the symbol is the character mod four, so the classification is legible
    for p in 2usize..200 {
        if !is_prime(p) {
            continue;
        }
        let expected = match p % 4 {
            1 => 1,
            3 => -1,
            _ => 0,
        };
        assert_eq!(
            proofcarry::kronecker::kronecker(-4, p as i64),
            expected,
            "p={p}"
        );
    }
}
