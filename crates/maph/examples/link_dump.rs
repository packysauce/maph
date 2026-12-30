//! The U(1) link layer on the blanket lattice, exact.
//!
//! Search terms: gauge dump, link, Wilson loop, winding, action.
//!
//! ```text
//! cargo run -p maph --example link_dump
//! ```
//!
//! The blanket's bits are the charge sheet; Gauss's law is solved
//! exactly in a definite gauge; greedy plaquette flips relax the
//! field. The report: the two global Wilson loops (the torus's
//! noncontractible windings — the topological sector, untouched by
//! local flips), the action's decay, and the fine-vortex count, which
//! stays near its ceiling because the blanket's charge sheet is
//! maximally rough: flux lives between every pair of neighbouring
//! opposite charges.

use maph::pipeline::link::*;
use maph::structure::lattice_loop::winding_walk;

fn main() {
    let charges = blanket_charges();
    let mut links = solve_gauss(&charges);
    println!(
        "global windings at the solution: wx = {} wy = {}",
        winding_walk(&links, 0),
        winding_walk(&links, 1)
    );
    let mut previous = action(&links);
    println!("action at the solution: {previous}");
    for sweep in 1..=16 {
        relax_sweep(&mut links);
        if sweep % 4 == 0 {
            let now = action(&links);
            println!(
                "sweep {:2}: action {} (dx {}) · windings wx {} wy {}",
                sweep,
                now,
                previous as i64 - now as i64,
                winding_walk(&links, 0),
                winding_walk(&links, 1)
            );
            previous = now;
        }
    }
    let vortices = (0..SIDE * SIDE)
        .filter(|&i| plaquette(&links, i % SIDE, i / SIDE) != 0)
        .count();
    println!(
        "fine vortices: {vortices} of {} — the charge sheet is maximally rough, so the flux is too",
        SIDE * SIDE
    );
}
