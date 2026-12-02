//! The harness has one job: never report a claim as proved when it was not.

use std::path::{Path, PathBuf};

use proofcarry::breakit::{Case, Expect, Report, run};

fn core() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn scratch(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/harness")
        .join(name)
}

fn only_report(name: &str, case: Case) -> Report {
    run(&[case], &core(), &scratch(name)).unwrap()
}

#[test]
fn a_claim_that_builds_when_it_should_not_is_toothless() {
    let report = only_report(
        "toothless",
        Case {
            name: "built_anyway".into(),
            owner: "built_anyway".into(),
            source: "use proofcarry::claims::*;\n\
                     pub const RECEIPT: SameNumber<2, 2> = SameNumber::refl();\n"
                .into(),
            expect: Expect::Fail,
        },
    );

    assert_eq!(
        report.toothless().len(),
        1,
        "a variant that built was not reported"
    );
    assert_eq!(report.killed(), (0, 1));
}

#[test]
fn a_failing_control_is_not_counted_as_a_kill() {
    let report = only_report(
        "control",
        Case {
            name: "control".into(),
            owner: "control".into(),
            source: "use proofcarry::claims::*;\n\
                     pub const RECEIPT: SameNumber<2, 3> = SameNumber::refl();\n"
                .into(),
            expect: Expect::Build,
        },
    );

    assert_eq!(
        report.broken_controls().len(),
        1,
        "the broken control went unnoticed"
    );
    assert_eq!(report.toothless().len(), 0);
    assert_eq!(report.killed(), (0, 0));
}
