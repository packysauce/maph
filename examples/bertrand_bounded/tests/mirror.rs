//! The same theorem, as a mirror the tactic can fuzz.
//!
//! The receipt in the library is checked by the compiler once, at a fixed
//! bound. This is the other half: a callable restatement, plus damaged copies
//! of it, run over generated cases. One macro writes all of it.

use proofcarry::binary::is_prime;
use proofcarry::fuzz::{ClaimRun, MARKER};
use proofcarry_tactic::{Case, Mirror, Seed, Verdict, claim, fuzz, shrink};

claim! {
    /// "There is a prime strictly between n and 2n."
    HasPrimeBetween(n: usize) -> bool {
        n >= 2 && {
            let mut p = n + 1;
            let mut found = false;
            while p < 2 * n {
                if is_prime(p) { found = true; break; }
                p += 1;
            }
            found
        }
    }

    /// Searches a window too narrow to hold the witness: only up to n + 2.
    fault narrow_window "only looks at n+1 and n+2" (n: usize) {
        n >= 2 && {
            let mut p = n + 1;
            let mut found = false;
            while p < n + 2 {
                if is_prime(p) { found = true; break; }
                p += 1;
            }
            found
        }
    }

    /// Right where the shaped cases look, wrong past a thousand.
    fault only_below_1000 "gives up past 1000" (n: usize) {
        n <= 1000 && {
            let mut p = n + 1;
            let mut found = false;
            while p < 2 * n {
                if is_prime(p) { found = true; break; }
                p += 1;
            }
            found
        }
    }
}

fn shaped() -> Vec<Case> {
    (2..40).map(|n| Case::new([n])).collect()
}

fn swept(count: usize) -> Vec<Case> {
    let mut seed = Seed::new(0xbeef);
    (0..count)
        .map(|_| Case::new([2 + seed.below(398) as usize]))
        .collect()
}

fn swept_large(count: usize) -> Vec<Case> {
    let mut seed = Seed::new(0x1dea);
    (0..count)
        .map(|_| Case::new([1000 + seed.below(400) as usize]))
        .collect()
}

#[test]
fn the_mirror_agrees_with_the_receipt_where_the_receipt_reaches() {
    let mut cases = shaped();
    cases.extend(swept(200));
    let verdict = fuzz(&HasPrimeBetween::SOUND, &cases);
    assert!(verdict.held(), "the mirror rejected its own cases");

    for n in 2..15usize {
        assert!(HasPrimeBetween::SOUND.holds(&Case::new([n])), "n = {n}");
        assert!(bertrand_bounded::prime_between(n) < 2 * n, "n = {n}");
    }
}

#[test]
fn one_sibling_dies_and_one_hides_past_the_cases() {
    let mut cases = shaped();
    cases.extend(swept(200));
    let verdict = fuzz(&HasPrimeBetween::SOUND, &cases);
    println!("survivors: {:?}", verdict.survivors);
    assert_eq!(verdict.killed(), (1, 2));
    assert_eq!(verdict.survivors, vec!["gives up past 1000"]);
}

#[test]
fn widening_reaches_the_hidden_one() {
    let mut cases = shaped();
    cases.extend(swept(200));
    cases.extend(swept_large(200));
    let verdict = fuzz(&HasPrimeBetween::SOUND, &cases);
    print_run(&verdict, &cases);
    assert_eq!(verdict.killed(), (2, 2));

    let large = verdict
        .witnesses
        .iter()
        .find(|w| w.sibling == "gives up past 1000")
        .expect("the sibling should have died");
    let small = shrink(&HasPrimeBetween::SOUND, large.sibling, &large.case);
    println!("smallest witness: n = {}", small.at(0));
    assert!(small.at(0) > 1000);
}

/// Print the line `carry fuzz` reads.
fn print_run(verdict: &Verdict, _cases: &[Case]) {
    let run = ClaimRun {
        claim: "HasPrimeBetween".into(),
        checked: verdict.checked,
        killed: verdict
            .witnesses
            .iter()
            .map(|w| (w.sibling.to_string(), format!("n = {}", w.case.at(0))))
            .collect(),
        survivors: verdict.survivors.iter().map(|s| s.to_string()).collect(),
    };
    println!("{MARKER}{}", serde_json::to_string(&run).unwrap());
}
