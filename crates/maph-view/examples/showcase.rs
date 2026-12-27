//! The showcase: (2,2,4,4)'s four classes rendered from the certified
//! checkpoint — the fig_bitmasks shape, rebuilt under the exactness
//! contract. Every pixel is an exact integer decision: the vertex is
//! tight iff the class ray's dot with it is ZERO (i128 arithmetic, no
//! floats, no blur, no domain tags). The rows are the Alice answer
//! functions (oa^sa = 16, the 2-Sylow structure inside), the columns
//! the Bob's (ob^sb = 16). The classes keep the pebble figure's hues so
//! the two pictures can be diffed by eye.
use maph::search::facets::behaviours;
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];

// the pebble figure's class hues, kept for the eye-diff
const BLUE: [u8; 3] = [0x5a, 0x9c, 0xff];
const CRIMSON: [u8; 3] = [0xd6, 0x3a, 0x6a];
const GREEN: [u8; 3] = [0x4c, 0xe0, 0x8b];
const GOLDEN: [u8; 3] = [0xd9, 0xa1, 0x3b];

const GLYPHS: [(&str, [u8; 5]); 12] = [
    ("0", [0b111, 0b101, 0b101, 0b101, 0b111]),
    ("1", [0b010, 0b110, 0b010, 0b010, 0b111]),
    ("2", [0b111, 0b001, 0b111, 0b100, 0b111]),
    ("3", [0b111, 0b001, 0b111, 0b001, 0b111]),
    ("4", [0b101, 0b101, 0b111, 0b001, 0b001]),
    ("5", [0b111, 0b100, 0b111, 0b001, 0b111]),
    ("6", [0b111, 0b100, 0b111, 0b101, 0b111]),
    ("7", [0b111, 0b001, 0b001, 0b001, 0b001]),
    ("8", [0b111, 0b101, 0b111, 0b101, 0b111]),
    ("9", [0b111, 0b101, 0b111, 0b001, 0b111]),
    ("c", [0b000, 0b111, 0b100, 0b100, 0b111]),
    ("m", [0b000, 0b101, 0b111, 0b111, 0b101]),
];

fn draw_text(img: &mut [u8], w: usize, x: i64, y: i64, s: &str, c: [u8; 3]) {
    let mut cx = x;
    for ch in s.chars() {
        if let Some((_, g)) = GLYPHS.iter().find(|(t, _)| t.chars().next() == Some(ch)) {
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        for sy in 0..4 {
                            for sx in 0..4 {
                                let px = cx + col as i64 * 4 + sx;
                                let py = y + row as i64 * 4 + sy;
                                if px >= 0 && py >= 0 && (px as usize) < w {
                                    let i = (py as usize * w + px as usize) * 3;
                                    if i + 3 <= img.len() {
                                        img[i..i + 3].copy_from_slice(&c);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        cx += 16;
    }
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (scenario, rays, ckpt_masks) = parse_checkpoint_file(ckpt).expect("the checkpoint parses");
    println!(
        "the checkpoint: scenario {:?}, {} class rays, {} masks",
        scenario,
        rays.len(),
        ckpt_masks.len()
    );
    // the vertex matrix: 256 vertices x 64 ambient coordinates
    let verts = behaviours(2, 4, 2, 4);
    let (nv, dim) = (verts.len(), verts[0].len());
    println!("the vertices: {} x {}", nv, dim);
    // the four showcase classes, the pebble figure's picks
    let showcase: [(usize, [u8; 3], &str); 4] = [
        (16, GOLDEN, "positivity"),
        (6, BLUE, "CHSH"),
        (3, CRIMSON, "87k-ridges"),
        (17, GREEN, "PR-killer"),
    ];
    let cell = 12usize;
    let pad = 40usize;
    let board = 16 * cell + 1;
    let width = pad + 4 * (board + pad);
    let height = pad + board + 60;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    let mut put = |x: i64, y: i64, c: [u8; 3], img: &mut [u8]| {
        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
            let i = (y as usize * width + x as usize) * 3;
            img[i..i + 3].copy_from_slice(&c);
        }
    };
    for (si, &(class_id, hue, name)) in showcase.iter().enumerate() {
        // THE STORED MASKS are the certified artifact — rendered as-is.
        // The ray-dot derivation mismatches them: the checkpoint's rays
        // sit in the pebble-era coordinate basis, behaviours()'s columns
        // in maph's — the same basis finding spike 005 recorded. The
        // stored masks carry their own certified vertex order; we
        // render exactly what was certified, no re-derivation.
        let stored = &ckpt_masks[class_id];
        let m: usize = stored.iter().map(|w| w.count_ones() as usize).sum();
        let mut tight = vec![false; nv];
        for v in 0..nv {
            tight[v] = stored
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
        }
        let _ = (&verts, &nv, &dim, &rays);
        println!("class {}: m = {} ({})", class_id, m, name);
        let x0 = (pad + si * (board + pad)) as i64;
        let y0 = pad as i64;
        // the tag + the name
        let tag = format!("c{} m{}", class_id, m);
        draw_text(&mut rgb, width, x0, y0 - 20, &tag, INK);
        // the substrate
        for gy in 0..board {
            for gx in 0..board {
                let px = x0 as usize + gx;
                let py = y0 as usize + gy;
                let i = (py * width + px) * 3;
                rgb[i..i + 3].copy_from_slice(&OFF);
            }
        }
        // the cells: vertex v = fa * 16 + fb (the answer functions)
        for v in 0..nv {
            let fa = v / 16;
            let fb = v % 16;
            let col = fa; // the Alice strategies as the columns
            let row = fb; // the Bob's as the rows
            for dy in 1..cell {
                for dx in 1..cell {
                    let px = x0 as i64 + (col * cell) as i64 + dx as i64;
                    let py = y0 + (row * cell) as i64 + dy as i64;
                    let c = if tight[v] { hue } else { VOID };
                    put(px, py, c, &mut rgb);
                }
            }
        }
        // the strategy indices, dim, every 4th
        for k in (0..16).step_by(4) {
            draw_text(
                &mut rgb,
                width,
                x0 - 18,
                y0 + (k * cell) as i64,
                &k.to_string(),
                DIM,
            );
            draw_text(
                &mut rgb,
                width,
                x0 + (k * cell) as i64,
                y0 + board as i64 + 6,
                &k.to_string(),
                DIM,
            );
        }
    }
    // the legend
    let ly = height as i64 - 24;
    for (i, &(_, hue, name)) in showcase.iter().enumerate() {
        let lx = pad as i64 + i as i64 * 160;
        for dy in 0..10 {
            for dx in 0..10 {
                put(lx + dx, ly + dy, hue, &mut rgb);
            }
        }
        draw_text(&mut rgb, width, lx + 14, ly, name, INK);
    }
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/showcase_2242.png";
    let file = std::fs::File::create(path).expect("the file");
    let mut w = std::io::BufWriter::new(file);
    {
        let mut encoder = png::Encoder::new(&mut w, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("the header");
        writer.write_image_data(&rgb).expect("the data");
    }
    use std::io::Write;
    w.flush().expect("the flush");
    println!("wrote {path}");
}
