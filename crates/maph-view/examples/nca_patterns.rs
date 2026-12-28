//! Neural Patterns contact sheet: the nine neuralpatterns.io presets run on a
//! 32x32 torus for 40 frames, rendered 3x3 and upscaled 4x.
//!
//! Run: `cargo run --release -p maph-view --example nca_patterns [-- <out.png>]`

use maph::pipeline::nca::presets;
use png::Encoder;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

const TILE: usize = 32;
const SCALE: usize = 4;
const FRAMES: usize = 40;
const BG: [u8; 3] = [5, 8, 15];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let float = args.iter().any(|a| a == "--float");
    let out: PathBuf = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(if float {
                "/Users/packy/.hermes/profiles/maph/cache/scratch/nca_patterns_float.png"
            } else {
                "/Users/packy/.hermes/profiles/maph/cache/scratch/nca_patterns.png"
            })
        });
    let list = presets();
    let cols = 3usize;
    let rows = list.len().div_ceil(cols);
    let width = cols * TILE * SCALE;
    let height = rows * TILE * SCALE;
    let mut rgb = vec![0u8; width * height * 3];
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 3;
            rgb[i..i + 3].copy_from_slice(&BG);
        }
    }
    let palette: [[u8; 3]; 3] = [[255, 210, 122], [108, 240, 181], [127, 179, 255]];
    for (index, (name, nca, init)) in list.iter().enumerate() {
        let mut nca = *nca;
        if float {
            nca.quantize = false;
        }
        let start = nca.init(*init, TILE, TILE, 0x5eed + index as u64);
        let field = start.run(&nca, FRAMES);
        let nonzero = field.cells.iter().filter(|v| **v != 0.0).count();
        let min = field.cells.iter().cloned().fold(f32::INFINITY, f32::min);
        let max = field
            .cells
            .iter()
            .cloned()
            .fold(f32::NEG_INFINITY, f32::max);
        println!("{name:<12} nonzero {nonzero:>4}/{TILE} cells  range [{min:.3}, {max:.3}]");
        let col = palette[index % palette.len()];
        let ox = (index % cols) * TILE * SCALE;
        let oy = (index / cols) * TILE * SCALE;
        for y in 0..TILE {
            for x in 0..TILE {
                let v = field.get(x as isize, y as isize).clamp(0.0, 1.0);
                let (r, g, b) = (
                    (BG[0] as f32 + v * col[0] as f32) as u8,
                    (BG[1] as f32 + v * col[1] as f32) as u8,
                    (BG[2] as f32 + v * col[2] as f32) as u8,
                );
                for sy in 0..SCALE {
                    for sx in 0..SCALE {
                        let px = ox + x * SCALE + sx;
                        let py = oy + y * SCALE + sy;
                        let i = (py * width + px) * 3;
                        rgb[i] = r;
                        rgb[i + 1] = g;
                        rgb[i + 2] = b;
                    }
                }
            }
        }
    }
    let file = File::create(&out).expect("create png");
    let mut encoder = Encoder::new(BufWriter::new(file), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(&rgb).expect("png data");
    println!("wrote {}", out.display());
}
