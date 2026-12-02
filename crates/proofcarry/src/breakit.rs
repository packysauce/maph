//! Running the broken variants.
//!
//! A receipt that builds proves nothing on its own. What proves something is that
//! the deliberately false versions of the same claim *do not* build. This crate
//! builds each one in a scratch kit and reports which were killed.

use std::io;
use std::path::Path;
use std::process::Command;

pub use crate::transcribe::{Case, Expect};

/// One attempt, and whether it did what it was supposed to.
#[derive(Debug, Clone)]
pub struct Row {
    pub name: String,
    pub owner: String,
    pub expected_fail: bool,
    pub ok: bool,
}

/// The whole run.
#[derive(Debug, Default)]
pub struct Report {
    pub rows: Vec<Row>,
}

impl Report {
    /// Broken variants that were rejected, over broken variants that should be.
    pub fn killed(&self) -> (usize, usize) {
        let expected = self.rows.iter().filter(|r| r.expected_fail).count();
        let killed = self.rows.iter().filter(|r| r.expected_fail && r.ok).count();
        (killed, expected)
    }

    /// Broken variants that built anyway. Each one is a toothless claim.
    pub fn toothless(&self) -> Vec<&Row> {
        self.rows
            .iter()
            .filter(|r| r.expected_fail && !r.ok)
            .collect()
    }

    /// Whether the control for one receipt built.
    pub fn control_ok_for(&self, owner: &str) -> bool {
        self.rows
            .iter()
            .any(|r| !r.expected_fail && r.owner == owner && r.ok)
    }

    /// Controls that failed to build. Each one means the kit is broken, and every
    /// "must fail" result in the same run is worthless.
    pub fn broken_controls(&self) -> Vec<&Row> {
        self.rows
            .iter()
            .filter(|r| !r.expected_fail && !r.ok)
            .collect()
    }

    /// Broken variants killed, for one owner.
    pub fn killed_for(&self, owner: &str) -> (usize, usize) {
        let mine = self
            .rows
            .iter()
            .filter(|r| r.expected_fail && r.owner == owner);
        let mut killed = 0;
        let mut expected = 0;
        for row in mine {
            expected += 1;
            if row.ok {
                killed += 1;
            }
        }
        (killed, expected)
    }
}

/// Build every case in a scratch kit and report what happened.
pub fn run(cases: &[Case], proofcarry_dir: &Path, work: &Path) -> io::Result<Report> {
    let kit = work.join("kit");
    // Start clean: a stale case must never be read as this run's result.
    let _ = std::fs::remove_dir_all(&kit);
    std::fs::create_dir_all(kit.join("tests"))?;

    let dep = proofcarry_dir
        .canonicalize()?
        .display()
        .to_string()
        .replace('\\', "/");

    let mut manifest = String::from(
        "[workspace]\n\n[package]\nname = \"breakit-kit\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
         [dependencies]\nproofcarry = { path = \"",
    );
    manifest.push_str(&dep);
    manifest.push_str("\" }\n");

    for case in cases {
        manifest.push_str(&format!(
            "\n[[test]]\nname = \"{}\"\npath = \"tests/{}.rs\"\n",
            case.name, case.name
        ));
        std::fs::write(kit.join(format!("tests/{}.rs", case.name)), &case.source)?;
    }
    std::fs::write(kit.join("Cargo.toml"), manifest)?;

    let target = work.join("target");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());

    let mut report = Report::default();
    for case in cases {
        let output = Command::new(&cargo)
            .args(["check", "--quiet", "--manifest-path"])
            .arg(kit.join("Cargo.toml"))
            .args(["--test", &case.name])
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_TERM_COLOR", "never")
            .output()?;

        let built = output.status.success();
        let ok = match case.expect {
            Expect::Build => built,
            Expect::Fail => !built,
        };
        report.rows.push(Row {
            name: case.name.clone(),
            owner: case.owner.clone(),
            expected_fail: case.expect == Expect::Fail,
            ok,
        });
    }

    Ok(report)
}
