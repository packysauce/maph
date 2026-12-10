//! Two kernels, one recurrence: the Lean `partialSums` must agree with the Rust `partial_sum` at every index.
//!
//! This exists because they did not. The Lean `def` counted *nonzero terms* and `partial_sum` counts the series'
//! index, so `partialSums 5` was `789/945` and `partial_sum(5)` was `13/15` — the same numbers at different places,
//! and nothing compared them. The old test was `2 * p > q`, a boolean that agreed at both indices by luck.
//!
//! The comparison happens **in Lean**, not here: the Rust side reduces by `gcd` and the Lean side does not, so the
//! two fractions are equal exactly when their cross products are, and only Lean has the bignums for the 48th one.
//! Lean prints `true` or `false`; this test reads it.
//!
//! Lean is not a build dependency of the crate, so the test says it skipped and returns when `lake` is absent — the
//! same contract `lean_shim` has.

#![cfg(feature = "registry")]

use std::path::PathBuf;
use std::process::Command;

use maph::leibniz::partial_sum;

/// Every index the claim covers, `0..=48`, and the module's own horizon is 48 terms.
const INDICES: usize = 48;

fn lake() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let candidate = PathBuf::from(home).join(".elan/bin/lake");
    if candidate.is_file() {
        return Some(candidate);
    }
    let candidate = PathBuf::from("lake");
    Command::new(&candidate)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|_| candidate)
}

#[test]
fn the_two_kernels_compute_the_same_partial_sums() {
    let Some(lake) = lake() else {
        eprintln!("skipping the cross-kernel check: `lake` is not installed");
        return;
    };

    let body = maph::registry::lean_claims()
        .into_iter()
        .find(|(name, _, _, _)| *name == "partial_sums_clear")
        .map(|(_, _, _, body)| body)
        .expect("`partial_sums_clear` carries a Lean body");

    // The Rust side's own values, reduced, as Lean literals.
    let expected: Vec<String> = (0..=INDICES)
        .map(|terms| {
            let (negative, numerator, denominator) = partial_sum(terms);
            assert!(!negative, "no partial sum of this series is negative");
            format!("({numerator}, {denominator})")
        })
        .collect();

    let probe = format!(
        "import Std\n\n{body}\n\n\
         -- the Rust side's `partial_sum`, reduced, for every index the claim covers\n\
         def expected : List (Nat × Nat) := [{}]\n\n\
         -- unreduced on one side and reduced on the other, so equality is the cross product\n\
         #eval ((List.range {}).map partialSums).zip expected\n\
           |>.all (fun (s, e) => s.1 * e.2 == e.1 * s.2)\n",
        expected.join(", "),
        INDICES + 1
    );

    let file = std::env::temp_dir().join(format!("maph_cross_kernel_{}.lean", std::process::id()));
    std::fs::write(&file, &probe).expect("write the probe");
    let output = Command::new(lake)
        .args(["env", "lean"])
        .arg(&file)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output();
    std::fs::remove_file(&file).expect("remove the probe");
    let output = output.expect("run lake env lean");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "Lean refused the probe.\nstdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.trim().ends_with("true"),
        "the two kernels disagree on some index up to {INDICES}: {stdout}"
    );
}
