//! Emit the gale screen kernel source to stdout — the compile-receipt
//! driver (`xcrun metal -c` verifies the MSL, rung 1's machine check).
//!
//! cargo run -p maph --example emit_screen > screen.metal

fn main() {
    print!("{}", maph::search::gale_metal::gale_screen_metal_source());
}
