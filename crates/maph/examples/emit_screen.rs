//! Emit the gale kernel sources to stdout — the compile-receipt driver
//! (`xcrun metal -c` verifies the MSL; the rungs append their kernels).
//!
//! cargo run -p maph --example emit_screen > kernels.metal

fn main() {
    print!("{}", maph::search::gale_metal::gale_screen_metal_source());
    print!("{}", maph::search::gale_metal::gale_test_adj_metal_source());
    print!("{}", maph::search::gale_metal::gale_breed_metal_source());
}
