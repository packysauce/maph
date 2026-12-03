//! The first user of the tactic: division's quotient and remainder.

use proofcarry::binary::divide;
use proofcarry_tactic::{Case, Mirror, Mutation, Seed, Sibling, fuzz, shrink};

/// Where the "only when large" sibling goes wrong. Nothing in the first sweep
/// reaches it, which is the point.
const LARGE: usize = 1000;

/// "Division leaves a quotient and a remainder: `q·d + r = n` and `r < d`."
///
/// One type, three values: the claim, a mutant that breaks the sum, and a mutant
/// that is only wrong in a region the cases have not visited yet.
struct QuotientAndRemainder {
    fault: Fault,
}

enum Fault {
    /// The claim.
    None,
    /// `q + 1` — the sum stops adding up, everywhere.
    OffByOneQuotient,
    /// Correct for small numbers, wrong past [`LARGE`].
    OnlyWhenLarge,
}

impl QuotientAndRemainder {
    fn sound() -> Self {
        Self { fault: Fault::None }
    }
}

impl Mirror for QuotientAndRemainder {
    fn holds(&self, case: &Case) -> bool {
        let (n, d) = (case.at(0), case.at(1));
        if d == 0 {
            // The claim is about non-zero divisors; say nothing about the rest.
            return true;
        }
        // The same kernel the compile-time sweep checks the tower against.
        let (mut q, r) = divide(n, d);
        match self.fault {
            Fault::OffByOneQuotient => q += 1,
            Fault::OnlyWhenLarge if n > LARGE => q += 1,
            _ => {}
        }
        q * d + r == n && r < d
    }
}

impl Mutation for QuotientAndRemainder {
    fn siblings(&self) -> Vec<Sibling<Self>> {
        vec![
            Sibling::new("quotient off by one", Self { fault: Fault::OffByOneQuotient }),
            Sibling::new("only when large", Self { fault: Fault::OnlyWhenLarge }),
        ]
    }
}

/// Cases shaped by the claim, not by the dice: boundaries are where statements
/// break, and uniform sampling walks straight past them.
fn shaped() -> Vec<Case> {
    let mut cases = Vec::new();
    for d in 1..=8usize {
        for n in [0, 1, d.saturating_sub(1), d, d + 1, 2 * d, d * d] {
            cases.push(Case::new([n, d]));
        }
    }
    cases
}

/// A deterministic sweep over the small numbers.
fn swept(count: usize) -> Vec<Case> {
    let mut seed = Seed::new(0x5eed);
    (0..count)
        .map(|_| Case::new([seed.below(500) as usize, 1 + seed.below(37) as usize]))
        .collect()
}

/// And one that reaches past the sibling's hiding place.
fn swept_large(count: usize) -> Vec<Case> {
    let mut seed = Seed::new(0x1a2b);
    (0..count)
        .map(|_| {
            Case::new([
                LARGE + 1 + seed.below(400) as usize,
                1 + seed.below(37) as usize,
            ])
        })
        .collect()
}

fn report(claim: &QuotientAndRemainder, cases: &[Case]) -> proofcarry_tactic::Verdict {
    let verdict = fuzz(claim, cases);
    println!("\n{} cases", verdict.checked);
    println!("  claim held everywhere: {}", verdict.held());
    for witness in &verdict.witnesses {
        let small = shrink(claim, witness.sibling, &witness.case);
        println!(
            "  killed   {:22} at n={} d={}   (found at n={} d={})",
            witness.sibling,
            small.at(0),
            small.at(1),
            witness.case.at(0),
            witness.case.at(1)
        );
    }
    for survivor in &verdict.survivors {
        println!("  SURVIVED {survivor}");
    }
    verdict
}

#[test]
fn a_narrow_sweep_leaves_one_sibling_alive() {
    let mut cases = shaped();
    cases.extend(swept(200));
    let verdict = report(&QuotientAndRemainder::sound(), &cases);

    assert!(verdict.held(), "the claim rejected its own cases");
    assert_eq!(verdict.killed(), (1, 2));
    assert_eq!(verdict.survivors, vec!["only when large"]);
}

#[test]
fn widening_the_cases_kills_the_survivor() {
    // The statement was never the problem: the *cases* were too thin. A survivor
    // is a question about the corpus before it is a question about the claim.
    let mut cases = shaped();
    cases.extend(swept(200));
    cases.extend(swept_large(200));
    let verdict = report(&QuotientAndRemainder::sound(), &cases);

    assert!(verdict.held());
    assert_eq!(verdict.killed(), (2, 2));
    assert!(verdict.survivors.is_empty());

    let large = verdict
        .witnesses
        .iter()
        .find(|w| w.sibling == "only when large")
        .expect("the sibling should have died once the cases reached it");
    let small = shrink(&QuotientAndRemainder::sound(), large.sibling, &large.case);
    assert_eq!(small.at(0), LARGE + 1, "the smallest witness is the boundary");
}
