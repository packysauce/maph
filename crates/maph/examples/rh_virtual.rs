//! The library's 2026 wiring, as a runnable example.
//!
//! The nodes live in `maph::analysis::rh_map`; the library's own `#[maph]` const already
//! ran them at build time. This example is only a handle for a person.

fn main() {
    maph::analysis::rh_map::the_exponent_is_one_half();
    println!("the library chain ran");
}
