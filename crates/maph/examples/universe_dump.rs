//! The universe dump: the MVC controller for the CA's space-time block.
//!
//! Search terms: universe dump, hex dump, IPv6, step, census, de Bruijn,
//! generation, 256 strings.
//!
//! The model lives in `pipeline::universe` (a 256-bit ring stacked one
//! row per step, rule 110 over the `B(4, 4)` de Bruijn ring). This
//! example is the controller and the view: each generation prints as an
//! IPv6-lookin row — 16 groups of four hex digits, colon-separated — and
//! the whole block reads like a hex dump of the universe, one step at a
//! time.
//!
//! ```text
//! cargo run -p maph --example universe_dump -- --steps 8
//! cargo run -p maph --example universe_dump -- --steps 256 --census 4 4
//! ```
//!
//! Seeded from the certified (2,4,2,4) class machine's first class when
//! the checkpoint is on disk, else from the single bit at cell 0.
//!
//! `--census m n` runs the sliding-window census over the accumulated
//! block: how many distinct `m x n` torus windows it holds against how
//! many positions. A 256 x 256 block whose 4x4 census reaches 65,536 is
//! the perfect map — the video's every-4x4-window image.

use maph::pipeline::donut::{CELLS, Machine, Mask, popcount};
use maph::pipeline::universe::{Universe, ipv6, window_census};
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn seed_mask() -> (Mask, String) {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    if let Ok((scenario, _rays, masks)) = parse_checkpoint_file(ckpt) {
        if let Ok(machine) = Machine::new([scenario.0, scenario.1, scenario.2, scenario.3], masks) {
            let seed = machine.state(0);
            return (seed, format!("class 0 / {}", machine.len()));
        }
    }
    let mut seed = [0u64; 4];
    seed[0] = 1;
    (seed, "cell 0".to_string())
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut steps = 8usize;
    let mut census: Option<(usize, usize)> = None;
    let mut index = 0;
    while index < arguments.len() {
        match arguments[index].as_str() {
            "--steps" => {
                index += 1;
                steps = arguments
                    .get(index)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(8);
            }
            "--census" => {
                index += 1;
                let m = arguments
                    .get(index)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(4);
                index += 1;
                let n = arguments
                    .get(index)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(4);
                census = Some((m, n));
            }
            other => {
                eprintln!(
                    "unknown argument {other}; usage: universe_dump [--steps N] [--census M N]"
                );
                std::process::exit(2);
            }
        }
        index += 1;
    }

    let (seed, origin) = seed_mask();
    let mut universe = Universe::new(seed);
    println!("universe · {origin} seed · ring = B(4,4) · rule 110");
    println!("gen      pop  ipv6");
    for _ in 0..steps {
        universe.step();
    }
    for (generation, row) in universe.rows().iter().enumerate() {
        println!("{generation:3}  {:5}  {}", popcount(row), ipv6(row));
    }

    if let Some((m, n)) = census {
        let (distinct, total) = window_census(universe.rows(), m, n);
        println!(
            "census {m}x{n}: {distinct} distinct / {total} windows ({:.1}% unique)",
            100.0 * distinct as f64 / total.max(1) as f64
        );
        if total == 1usize << (m * n) && distinct == total {
            println!("perfect map: every {m}x{n} window exactly once");
        }
    }
}
