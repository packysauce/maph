//! A byte snapshot of every emitted shader body.
//!
//! The macro side has one walker per dialect and they are being folded into one. This test writes the full
//! emitted text of both dialects so a refactor can be checked byte-for-byte: run it before, run it after,
//! `diff` the two files. It is not a gate on its own (the path is free), it is a receipt.
#[test]
fn shader_snapshot() {
    let text = format!(
        "GLSL\n{}\nWESL-WGSL\n{}\n",
        maph::gl::shader_roots(),
        maph::gl::wgsl_roots()
    );
    let path = std::env::var("SHADER_SNAPSHOT").unwrap_or_else(|_| "/tmp/maph_shaders.txt".into());
    std::fs::write(&path, &text).expect("the snapshot path");
    println!("wrote {} bytes to {path}", text.len());
}
