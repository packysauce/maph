//! The regen pipeline — the playground's `regen_all.sh` workflow, in-crate.
//! The NS solve cut by cut, CPU against GPU, the exact-set verdict and
//! both engines' timings at every cut, and the report as an artifact.

fn main() {
    let text = match maph_gpu::regen_report() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("regen failed: {e}");
            std::process::exit(1);
        }
    };
    println!("{text}");
    let out = std::path::Path::new("regen_report.txt");
    if let Err(e) = std::fs::write(out, &text) {
        eprintln!("(could not write the report: {e})");
    } else {
        eprintln!("report written: {}", out.display());
    }
}
