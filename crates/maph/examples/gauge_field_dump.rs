//! The gauge field as raw bytes: the matter phase and the plaquette
//! flux, both u16 little-endian, site by site — the exact engine
//! values for a renderer to paint.
//!
//! ```text
//! cargo run -q -p maph --example gauge_field_dump -- <out.bin>
//! ```
//!
//! Layout: `256*256` sites, then per site `phase: u16`, `flux: u16`.
//! The field is Gauss's law solved on the blanket's charges, the
//! matter relaxed four dyadic sweeps — the same configuration the
//! bevy gauge seed shows.

use maph::pipeline::link::*;

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "gauge_field.bin".into());
    let charges = blanket_charges();
    let links = solve_gauss(&charges);
    let mut matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    let mut bytes = Vec::with_capacity(SIDE * SIDE * 4);
    for i in 0..SIDE * SIDE {
        let (y, x) = (i / SIDE, i % SIDE);
        let phase = matter.at(x, y).to_le_bytes();
        let flux = plaquette(&links, x, y).to_le_bytes();
        bytes.extend_from_slice(&phase);
        bytes.extend_from_slice(&flux);
    }
    std::fs::write(&out, bytes).expect("write");
    println!(
        "wrote {out}: {} sites, action {}",
        SIDE * SIDE,
        coupled_action(&links, &matter)
    );
}
