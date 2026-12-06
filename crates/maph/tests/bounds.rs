//! The compiler's `where` suggestions, measured against the hand-written bounds.
//!
//! `sine`, `logarithm`, `zero_count` and `wobble` each carry a `where` written by hand. `carry
//! bounds --check` asks the compiler whether any `#[maph]` node is missing a bound it infers; on
//! this tree the answer must be no -- the deduction's output against the existing bounds, no
//! diffs. That is the measurement, not the assertion: the tool's job is to reproduce what the
//! author already wrote, and only then to write what they did not.
//!
//! The same check is the ninth `carry verify` gate, so this test only has to keep the verb
//! honest outside the gate. It runs a nested `cargo`, which is why it is ignored by default;
//! `cargo test -- --ignored bounds` runs it.

#[test]
#[ignore = "runs a nested cargo check; the `bounds` gate does this without the test harness"]
fn the_hand_written_bounds_are_the_compiler_s() {
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "run",
            "--quiet",
            "--bin",
            "carry",
            "--features",
            "cli",
            "--",
            "bounds",
            "--check",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo run --bin carry -- bounds --check");
    assert!(
        output.status.success(),
        "bounds --check failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("is the compiler's"),
        "bounds --check did not report the tree current"
    );
}
