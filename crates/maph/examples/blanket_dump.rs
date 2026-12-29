//! The derived blanket as an IPv6-lookin hex dump: 256 rows, one per
//! generation slot, each row the 256-bit stretch the CA operates over.
//!
//! Search terms: blanket dump, IPv6, derived blanket, hex dump.
//!
//! ```text
//! cargo run -p maph --example blanket_dump
//! ```
//!
//! The rows come from [`blanket_derived`], the weave from canonical
//! generators only — prefer-nine steps, a difference loop from the
//! closure kernel, Walsh starting colours. The census at the end is
//! the whole point: 65,536 distinct 4x4 torus windows.

use maph::pipeline::donut::Mask;
use maph::pipeline::universe::{blanket_derived, ipv6};

fn main() {
    let map = blanket_derived();
    for row in 0..256 {
        let mut mask: Mask = [0u64; 4];
        for col in 0..256 {
            if map.get(row, col) {
                let word = col / 64;
                mask[word] |= 1u64 << (63 - col % 64);
            }
        }
        println!("{row:3}  {}", ipv6(&mask));
    }
    let (distinct, total) = map.census::<4, 4>();
    println!();
    println!("census: {distinct} / {total} distinct 4x4 torus windows");
}
