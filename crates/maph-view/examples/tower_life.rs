//! The dyadic renormalization tower on f32 boards: one board per halving
//! side (256 -> 128 -> ... -> 1), each running its own NCA rule, wired
//! fine <-> coarse by truncated representatives (up = the block mean with
//! its low mantissa bits zeroed, down = the parent broadcast).
//!
//! ```sh
//! cargo run -q -p maph-view --example tower_life -- [--ticks N] [--preset NAME] [--side N] [--out PATH]
//! ```
//!
//! After the ticks it prints one row per rung (side, cells, guard, mean,
//! active share, truncation error) and writes a montage: each rung's board
//! scaled nearest-neighbour to a tile, three tiles per row, finest first.

use maph::pipeline::nca::preset;
use maph::pipeline::renorm::Tower;
use std::io::Write;

const TILE: usize = 256;

fn palette(v: f32) -> [u8; 3] {
    let t = v.clamp(0.0, 1.0);
    let r = 255.0 * (0.04 + 0.72 * t * t * t);
    let g = 255.0 * (0.02 + 0.55 * t * t);
    let b = 255.0 * (0.10 + 0.85 * t);
    [r as u8, g as u8, b as u8]
}

fn main() {
    let mut ticks = 160usize;
    let mut preset_name = "pathways".to_string();
    let mut side = 256usize;
    let mut up = 0.5f32;
    let mut down = 0.25f32;
    let mut out = "/Users/packy/.hermes/profiles/maph/cache/scratch/tower_life.png".to_string();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--ticks" => {
                ticks = args[i + 1].parse().expect("ticks");
                i += 2;
            }
            "--preset" => {
                preset_name = args[i + 1].clone();
                i += 2;
            }
            "--side" => {
                side = args[i + 1].parse().expect("side");
                i += 2;
            }
            "--up" => {
                up = args[i + 1].parse().expect("up");
                i += 2;
            }
            "--down" => {
                down = args[i + 1].parse().expect("down");
                i += 2;
            }
            "--out" => {
                out = args[i + 1].clone();
                i += 2;
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let (rule, _) = preset(&preset_name).expect("a known NCA preset");
    let mut tower = Tower::new(side, rule, 0x5eed);
    tower.up = up;
    tower.down = down;
    println!(
        "the dyadic tower: {} rungs, {} cells total, rule '{preset_name}', {ticks} ticks",
        tower.rungs.len(),
        tower.total_cells()
    );
    for _ in 0..ticks {
        tower.step();
    }
    println!("  rung | side |  cells | guard |   mean  | active | trunc err");
    for r in &tower.rungs {
        let cells = &r.field.cells;
        let mean = cells.iter().sum::<f32>() / cells.len() as f32;
        let active = cells.iter().filter(|&&v| v > 0.5).count() as f32 / cells.len() as f32;
        let err = tower.truncation_error[r.level];
        println!(
            "  {:>4} | {:>4} | {:>6} | {:>5} | {:>7.4} | {:>6.3} | {:>9.2e}",
            r.level,
            r.side,
            cells.len(),
            r.guard,
            mean,
            active,
            err
        );
    }
    // montage: one tile per rung, nearest-neighbour scaled, three per row
    let cols = 3usize;
    let rows = tower.rungs.len().div_ceil(cols);
    let width = cols * TILE;
    let height = rows * TILE;
    let mut rgb = vec![0u8; width * height * 3];
    for (k, r) in tower.rungs.iter().enumerate() {
        let (cx, cy) = (k % cols, k / cols);
        let s = r.side;
        for ty in 0..TILE {
            for tx in 0..TILE {
                let sx = tx * s / TILE;
                let sy = ty * s / TILE;
                let colour = palette(r.field.cells[sy * s + sx]);
                let px = (cy * TILE + ty) * width + (cx * TILE + tx);
                rgb[px * 3..px * 3 + 3].copy_from_slice(&colour);
            }
        }
    }
    let file = std::fs::File::create(&out).expect("the output file");
    let mut bw = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut bw, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    drop(writer);
    bw.flush().expect("the flush");
    println!("wrote {out} ({width}x{height})");
}
