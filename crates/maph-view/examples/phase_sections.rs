//! The class section map: the quat rung's 34 classes grouped by tier,
//! with the invariant columns that split the operational classes from the
//! data classes:
//!   m (popcount), tier, ANF terms, ANF degree, slot lit / 16,
//!   slot units, W support / 256, W units.
//! Rows are sorted by (tier, popcount, class index); blank gutters mark the
//! tier sections (2, 4, 9, 12, 16). The sparse/blank W-support classes are
//! the tier-<=4 classes + c27 (the rotation class).
use maph::search::gale_dd::parse_checkpoint_file;
use maph::structure::gaussian_integers::Zig;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];
const RAMP: [[u8; 3]; 5] = [
    [0x1b, 0x2a, 0x4a],
    [0x2f, 0x6e, 0x8f],
    [0x6c, 0xf0, 0xb5],
    [0xff, 0xd4, 0x79],
    [0xff, 0x8b, 0xa5],
];
const TIER_COL: [[u8; 3]; 5] = [
    [0xff, 0x8b, 0xa5], // tier 2
    [0xff, 0xd4, 0x79], // tier 4
    [0x6c, 0xf0, 0xb5], // tier 9
    [0x7f, 0xb3, 0xff], // tier 12
    [0xc7, 0x8b, 0xff], // tier 16
];

const GLYPHS: [(&str, [u8; 5]); 11] = [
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
];

fn rect(img: &mut [u8], w: usize, x: usize, y: usize, cw: usize, ch: usize, c: [u8; 3]) {
    for dy in 0..ch {
        for dx in 0..cw {
            let i = ((y + dy) * w + x + dx) * 3;
            if i + 3 <= img.len() {
                img[i..i + 3].copy_from_slice(&c);
            }
        }
    }
}

fn draw_text(img: &mut [u8], w: usize, x: i64, y: i64, s: &str, c: [u8; 3], sc: i64) {
    let mut cx = x;
    for ch in s.chars() {
        if let Some((_, g)) = GLYPHS.iter().find(|(t, _)| t.chars().next() == Some(ch)) {
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        for sy in 0..sc {
                            for sx in 0..sc {
                                let px = cx + col as i64 * sc + sx;
                                let py = y + row as i64 * sc + sy;
                                if px >= 0 && py >= 0 && (px as usize) < w {
                                    let i = (py as usize * w + px as usize) * 3;
                                    if i + 3 <= img.len() {
                                        let i = (py as usize * w + px as usize) * 3;
                                        img[i..i + 3].copy_from_slice(&c);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        cx += 4 * sc;
    }
}

fn write_png(path: &str, rgb: &[u8], w: usize, h: usize) {
    let file = std::fs::File::create(path).expect("the file");
    let mut bw = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut bw, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(rgb).expect("the data");
    use std::io::Write;
    drop(writer);
    bw.flush().expect("the flush");
    println!("wrote {path}");
}

fn bit(m: &[u64], v: usize) -> bool {
    m.get(v / 64)
        .map(|w| (w >> (v % 64)) & 1 == 1)
        .unwrap_or(false)
}

fn gauss_read3(c1: i128, c2: i128, c3: i128) -> Zig {
    Zig::new(-c2 as i64, (c1 - c3) as i64)
}

fn anf_stats(m: &[u64]) -> (usize, usize) {
    let mut a = [0u8; 256];
    for v in 0..256 {
        a[v] = bit(m, v) as u8;
    }
    for b in 0..8 {
        for v in 0..256 {
            if v & (1 << b) != 0 {
                a[v] ^= a[v ^ (1 << b)];
            }
        }
    }
    let mut terms = 0usize;
    let mut maxdeg = 0usize;
    for v in 0..256 {
        if a[v] != 0 {
            terms += 1;
            let d = v.count_ones() as usize;
            if d > maxdeg {
                maxdeg = d;
            }
        }
    }
    (terms, maxdeg)
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let ((sa, oa, sb, ob), rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    let rows_a = oa.pow(sa as u32);
    let rows_b = ob.pow(sb as u32);

    // invariant rows: (class, m, tier, anf_terms, anf_deg, slot_lit, slot_units, w_support, w_units)
    let mut rows: Vec<[usize; 9]> = Vec::new();
    for ci in 0..n {
        let m = masks[ci]
            .iter()
            .map(|w| w.count_ones() as usize)
            .sum::<usize>();
        // tier: distinct row words over the fa x fb matrix
        let mut words: Vec<Vec<bool>> = Vec::new();
        for fa in 0..rows_a {
            let w: Vec<bool> = (0..rows_b)
                .map(|fb| bit(&masks[ci], fa * rows_b + fb))
                .collect();
            if !words.contains(&w) {
                words.push(w);
            }
        }
        let tier = words.len();
        let (anf_terms, anf_deg) = anf_stats(&masks[ci]);
        // quat slot read: 16 Gaussian slots
        let ray = &rays[ci];
        let mut lit = 0usize;
        let mut units = 0usize;
        let mut base = 0usize;
        let mut push = |z: Zig| {
            if z.norm() > 0 {
                lit += 1;
                if z.norm() == 1 {
                    units += 1;
                }
            }
        };
        for _ in 0..sa {
            push(gauss_read3(ray[base], ray[base + 1], ray[base + 2]));
            base += oa - 1;
        }
        for _ in 0..sb {
            push(gauss_read3(ray[base], ray[base + 1], ray[base + 2]));
            base += ob - 1;
        }
        for _ in 0..sa * sb {
            for _ in 0..oa - 1 {
                push(gauss_read3(ray[base], ray[base + 1], ray[base + 2]));
                base += ob - 1;
            }
        }
        // W: symplectic FT over (Z/4)^4
        let mut w_support = 0usize;
        let mut w_units = 0usize;
        for xa0 in 0..4 {
            for xa1 in 0..4 {
                for xb0 in 0..4 {
                    for xb1 in 0..4 {
                        let mut acc = Zig::new(0, 0);
                        for a0 in 0..4 {
                            for a1 in 0..4 {
                                for b0 in 0..4 {
                                    for b1 in 0..4 {
                                        let v = ((a0 * 4 + a1) * 4 + b0) * 4 + b1;
                                        if !bit(&masks[ci], v) {
                                            continue;
                                        }
                                        let ph = (a0 * xa1 - a1 * xa0 + b0 * xb1 - b1 * xb0)
                                            .rem_euclid(4);
                                        let term = match ph {
                                            0 => Zig::new(1, 0),
                                            1 => Zig::new(0, 1),
                                            2 => Zig::new(-1, 0),
                                            _ => Zig::new(0, -1),
                                        };
                                        acc = acc.add(&term);
                                    }
                                }
                            }
                        }
                        if acc.norm() > 0 {
                            w_support += 1;
                            if acc.norm() == 1 {
                                w_units += 1;
                            }
                        }
                    }
                }
            }
        }
        rows.push([
            ci, m, tier, anf_terms, anf_deg, lit, units, w_support, w_units,
        ]);
    }
    rows.sort_by_key(|r| (r[2], r[1], r[0]));
    println!("class m   tier anf deg slotlit slotun wsup wun");
    for r in &rows {
        println!(
            "c{:<2} {:3} {:4} {:3} {:3} {:3} {:3} {:4} {:3}",
            r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8]
        );
    }
    // render the section map: 34 rows x 8 columns (m, tier, anf terms, anf deg, slot lit, slot units, W support, W units)
    let cols = 8usize;
    let cell = 30usize;
    let gap = 6usize;
    let gutter = 72usize;
    let pad = 24usize;
    let top = 40usize;
    let width = gutter + cols * (cell + gap) + pad;
    let height = top + rows.len() * (cell + gap) + pad;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    // column ranges for normalisation
    let mut mins = [usize::MAX; 8];
    let mut maxs = [0usize; 8];
    for r in &rows {
        for c in 0..cols {
            let v = r[c + 1];
            if v < mins[c] {
                mins[c] = v;
            }
            if v > maxs[c] {
                maxs[c] = v;
            }
        }
    }
    for (ri, r) in rows.iter().enumerate() {
        let y = top + ri * (cell + gap);
        draw_text(
            &mut rgb,
            width,
            8,
            y as i64 + 9,
            &format!("c{}", r[0]),
            DIM,
            2,
        );
        for c in 0..cols {
            let v = r[c + 1];
            let col = if c == 1 {
                // tier categorical
                TIER_COL[match v {
                    2 => 0,
                    4 => 1,
                    9 => 2,
                    12 => 3,
                    _ => 4,
                }]
            } else {
                let span = maxs[c].saturating_sub(mins[c]).max(1);
                let bucket = ((v - mins[c]) * 4 / span).min(4);
                RAMP[bucket]
            };
            rect(
                &mut rgb,
                width,
                gutter + c * (cell + gap),
                y,
                cell,
                cell,
                col,
            );
        }
    }
    write_png(
        "/Users/packy/.hermes/profiles/maph/cache/scratch/phase_sections.png",
        &rgb,
        width,
        height,
    );
    let _ = (INK, OFF);
}
