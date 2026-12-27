//! Spike 006, adopted: the trit re-addressed. The (2,3,2,3)'s four
//! walked classes, their term space mapped onto the Eisenstein
//! lattice — each 3-outcome marginal block one hex cell, axial cube
//! coordinates (x + y + z = 0) — rendered as hex-lattice patterns.
//! The prediction this spike carries: the bands that scattered under
//! the dyadic CIDR come into register on the hex grid, because the
//! trit's phases are native to the hexagonal geometry. The lens: the
//! IPv6 session's own registration; the engine: Z[w], the units law.
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const ROSE: [u8; 3] = [0xff, 0x8b, 0xa5];
const MINT: [u8; 3] = [0x6c, 0xf0, 0xb5];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];

const GLYPHS: [(&str, [u8; 5]); 14] = [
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
    ("w", [0b101, 0b101, 0b101, 0b101, 0b111]),
    (":", [0b000, 0b010, 0b000, 0b010, 0b000]),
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

/// The Eisenstein read of a 2-coefficient row: (c1, c2) -> (-c2,
/// c1 - c2) — a + bw, then the axial cube coords: u = a, v = b
/// (the third coordinate w = -a - b implied).
fn eisen_read(c1: i128, c2: i128) -> (i128, i128) {
    (-c2, c1 - c2)
}

/// The hex cell's pixel center: the axial (q, r) on the pointy-top
/// grid: x = size * sqrt(3) * (q + r/2), y = size * 3/2 * r
fn hex_center(q: i64, r: i64, cx: i64, cy: i64, size: i64) -> (i64, i64) {
    let x = cx + size * 17 * (q + r) / 10 + size * q * 17 / 10;
    let _ = x;
    // the flat-top: x = size * 3/2 * q, y = size * sqrt(3) * (r + q/2)
    let px = cx + size * 3 * q / 2;
    let py = cy + size * 17 * r / 10 + size * 17 * q / 20;
    (px, py)
}

fn main() {
    let ckpt = std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2333_classes.masks");
    let (scenario, rays, _masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    println!("the scenario: {:?}", scenario);
    let (sa, oa, sb, ob) = scenario;
    println!(
        "the sides: sa {} oa {} sb {} ob {}; the ray width {}",
        sa,
        oa,
        sb,
        ob,
        rays[0].len()
    );
    // the layout per the IPv6 session's decode: the A marginals (2
    // settings x (oa-1) = 2), the B marginals (2), the joints (4 x 2)
    let a_marg = sa * (oa - 1);
    let b_marg = sb * (ob - 1);
    let joint = sa * sb * (oa - 1) * (ob - 1);
    println!(
        "the CG: the A {} the B {} the joints {}; the total {} (+1)",
        a_marg,
        b_marg,
        joint,
        a_marg + b_marg + joint
    );
    // the canvas: the hex grid over the axial range
    let size = 26i64;
    let pad = 60i64;
    let span = 4i64; // the axial coords range over -4..4 at this scale
    let width = (pad + (span * 2 + 1) as i64 * size * 3 / 2 + pad) as usize;
    let height = (pad + (span * 2 + 1) as i64 * size * 17 / 10 + pad + 40) as usize;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    let put = |x: i64, y: i64, c: [u8; 3], img: &mut [u8]| {
        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
            let i = (y as usize * width + x as usize) * 3;
            img[i..i + 3].copy_from_slice(&c);
        }
    };
    // the four classes stacked vertically, each its own hex panel
    let hues: [[u8; 3]; 4] = [GOLD, MINT, ROSE, INK];
    for (ci, ray) in rays.iter().enumerate() {
        // the blocks: the A0, A1, B0, B1, then the 4 joints' 2 rows
        let mut slots: Vec<(String, i128, i128)> = Vec::new();
        let mut base = 0usize;
        for s in 0..sa {
            let (a, b) = eisen_read(ray[base], ray[base + 1]);
            slots.push((format!("A{}", s), a, b));
            base += oa - 1;
        }
        for s in 0..sb {
            let (a, b) = eisen_read(ray[base], ray[base + 1]);
            slots.push((format!("B{}", s), a, b));
            base += ob - 1;
        }
        for j in 0..(sa * sb) {
            for r in 0..(oa - 1) {
                let (a, b) = eisen_read(ray[base], ray[base + 1]);
                slots.push((format!("J{}r{}", j, r), a, b));
                base += ob - 1;
            }
        }
        // the print: the session's own table form
        let desc: Vec<String> = slots
            .iter()
            .map(|(name, a, b)| {
                if *a == 0 && *b == 0 {
                    format!("{}:0", name)
                } else {
                    format!("{}:({},{})", name, a, b)
                }
            })
            .collect();
        println!("c{}: {}", ci, desc.join(" "));
        // the flower projection: the 7-cell hexagon (the center = the
        // zero, the six around = the units at their cube directions).
        // The block's (a, b) IS its flower cell: (0, 0) the center,
        // (1, 0)/(0, 1)/(-1, 1)/(-1, 0)/(0, -1)/(1, -1) the petals.
        let cy = pad + ci as i64 * (height as i64 - pad * 2) / 4;
        // draw the 7 cells first (the substrate)
        let flower: [(i64, i64); 7] = [(0, 0), (1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];
        for &(u, v) in &flower {
            let (px, py) = hex_center(u, v, pad + size, cy, size);
            let r = size / 2;
            for dy in -r..=r {
                for dx in -r..=r {
                    let dist = (dx.abs() + dy.abs() + (dx + dy).abs()) / 2;
                    if dist <= r - 1 {
                        put(px + dx, py + dy, OFF, &mut rgb);
                    }
                }
            }
        }
        // the class's blocks lit at their phase cells
        for (name, a, b) in slots.iter() {
            let (u, v) = (*a as i64, *b as i64);
            let (px, py) = hex_center(u, v, pad + size, cy, size);
            let r = size / 2;
            for dy in -r..=r {
                for dx in -r..=r {
                    let dist = (dx.abs() + dy.abs() + (dx + dy).abs()) / 2;
                    if dist <= r - 2 {
                        let c = hues[ci % 4];
                        put(px + dx, py + dy, c, &mut rgb);
                    }
                }
            }
            // the slot's label, dim, near its cell
            draw_text(&mut rgb, width, px + r + 2, py - 2, name, DIM);
        }
        // the class tag
        let m: usize = _masks[ci].iter().map(|w| w.count_ones() as usize).sum();
        let tag = format!("c{} m{}", ci, m);
        draw_text(&mut rgb, width, pad as i64, cy - size - 16, &tag, INK);
    }
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/hex_trit.png";
    let file = std::fs::File::create(path).expect("the file");
    let mut bw = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut bw, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    use std::io::Write;
    drop(writer);
    bw.flush().expect("the flush");
    println!("wrote {path}");
}
