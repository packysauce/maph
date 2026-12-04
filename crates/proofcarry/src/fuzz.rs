//! The fuzz phase: run every mirror, and notice when one stops dying.
//!
//! A mirror only matters if something runs it, and a survivor only matters if
//! somebody remembers it. `carry fuzz` does both: it runs the workspace's tests,
//! reads the `@@FUZZ@@` lines the tactic prints, and compares the result against
//! the committed report.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// The marker a mirror test prints, so the tool can find it in test output.
pub const MARKER: &str = "@@FUZZ@@";

/// One claim's run.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClaimRun {
    /// The claim, as the macro names it.
    pub claim: String,
    /// How many cases were pushed through it.
    pub checked: usize,
    /// Siblings that were killed, with the case that killed them.
    pub killed: BTreeMap<String, String>,
    /// Siblings nothing could kill.
    pub survivors: Vec<String>,
}

impl ClaimRun {
    /// Parse a `@@FUZZ@@{...}` line.
    ///
    /// The marker is found anywhere in the line, not only at its start: tests
    /// run in parallel and their output interleaves, so a stricter rule reads
    /// some runs as silence.
    pub fn from_line(line: &str) -> Option<Self> {
        let start = line.find(MARKER)? + MARKER.len();
        serde_json::from_str(&line[start..]).ok()
    }

    /// The line a test prints for this run.
    pub fn to_line(&self) -> String {
        format!(
            "{MARKER}{}",
            serde_json::to_string(self).expect("serialisable")
        )
    }
}

/// Everything the last run saw.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Report {
    /// Format marker, so a stale file is refused rather than misread.
    pub format: u32,
    /// One entry per claim, by name.
    pub claims: BTreeMap<String, ClaimRun>,
}

const FORMAT: u32 = 1;

impl Report {
    /// Read the committed report, if there is one.
    ///
    /// A file with a different format is an error rather than a guess: silently
    /// ignoring it would lose the very regressions this exists to catch.
    pub fn load(path: &Path) -> Result<Option<Self>, String> {
        if !path.is_file() {
            return Ok(None);
        }
        let text =
            fs::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
        let report: Self = serde_json::from_str(&text)
            .map_err(|e| format!("{} is not a fuzz report: {e}", path.display()))?;
        if report.format != FORMAT {
            return Err(format!(
                "{} is format {} and this build writes {FORMAT}",
                path.display(),
                report.format
            ));
        }
        Ok(Some(report))
    }

    /// Write the report back, atomically.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("creating {}: {e}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temp = PathBuf::from(format!("{}.tmp", path.display()));
        fs::write(&temp, text).map_err(|e| format!("writing {}: {e}", temp.display()))?;
        fs::rename(&temp, path).map_err(|e| format!("replacing {}: {e}", path.display()))?;
        Ok(())
    }

    /// Siblings that used to die and now survive.
    ///
    /// This is the whole point of keeping the file: a corpus that stopped
    /// reaching a fault is a silent loss of evidence, and the reported numbers
    /// would still look healthy.
    pub fn regressions(&self, previous: &Self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, was) in &previous.claims {
            let Some(now) = self.claims.get(name) else {
                out.push(format!("{name}: gone from this run"));
                continue;
            };
            for sibling in was.killed.keys() {
                if now.survivors.iter().any(|s| s == sibling) {
                    out.push(format!("{name}: `{sibling}` used to die and now survives"));
                }
            }
        }
        out
    }

    /// A one-line summary, for a terminal.
    pub fn summary(&self) -> String {
        let claims = self.claims.len();
        let checked: usize = self.claims.values().map(|c| c.checked).sum();
        let killed: usize = self.claims.values().map(|c| c.killed.len()).sum();
        let survivors: usize = self.claims.values().map(|c| c.survivors.len()).sum();
        format!(
            "mirrors: {claims} claim(s) · {checked} case(s) · {killed} killed · {survivors} survivor(s)"
        )
    }
}

/// Run the workspace's tests and collect the runs they printed.
pub fn collect() -> Result<Report, String> {
    let output = Command::new("cargo")
        .args(["test", "--workspace", "--quiet", "--", "--nocapture"])
        .output()
        .map_err(|e| format!("running cargo test: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut report = Report {
        format: FORMAT,
        claims: BTreeMap::new(),
    };
    for line in text.lines() {
        if let Some(run) = ClaimRun::from_line(line) {
            report.claims.insert(run.claim.clone(), run);
        }
    }
    // A failing test is a failing fuzz run: the mirrors are the evidence.
    if !output.status.success() {
        return Err(format!(
            "the workspace tests failed, so the mirrors did not finish\n{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(claim: &str, killed: &[&str], survivors: &[&str]) -> ClaimRun {
        ClaimRun {
            claim: claim.into(),
            checked: 10,
            killed: killed
                .iter()
                .map(|k| (k.to_string(), "n = 1".to_string()))
                .collect(),
            survivors: survivors.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn report(claims: Vec<ClaimRun>) -> Report {
        Report {
            format: FORMAT,
            claims: claims.into_iter().map(|c| (c.claim.clone(), c)).collect(),
        }
    }

    #[test]
    fn a_line_round_trips() {
        let original = run("Thing", &["off by one"], &["hidden"]);
        let parsed = ClaimRun::from_line(&original.to_line()).expect("parses");
        assert_eq!(parsed, original);
        assert!(ClaimRun::from_line("not a marker line").is_none());

        // interleaved output: another test's text in front of the marker
        let noisy = format!(
            "test something ... ok @@FUZZ@@{}",
            &original.to_line()[MARKER.len()..]
        );
        assert_eq!(ClaimRun::from_line(&noisy), Some(original));
    }

    #[test]
    fn losing_a_kill_is_a_regression() {
        let before = report(vec![run("Thing", &["off by one"], &[])]);
        let after = report(vec![run("Thing", &[], &["off by one"])]);
        let found = after.regressions(&before);
        assert_eq!(found.len(), 1);
        assert!(
            found[0].contains("used to die and now survives"),
            "{found:?}"
        );
    }

    #[test]
    fn a_claim_that_disappears_is_a_regression_too() {
        let before = report(vec![run("Thing", &["x"], &[])]);
        let after = report(vec![]);
        assert_eq!(
            after.regressions(&before),
            vec!["Thing: gone from this run"]
        );
    }

    #[test]
    fn holding_steady_is_not_a_regression() {
        let before = report(vec![run("Thing", &["a"], &["b"])]);
        let after = report(vec![run("Thing", &["a"], &["b"])]);
        assert!(after.regressions(&before).is_empty());
    }
}
