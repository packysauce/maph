//! The phase matrix: the trit's classes as program listings — the
//! slots are the registers, the phases {0, 1, w, w^2} are the ISA
//! opcodes, and the lit cell per register names the instruction it
//! holds. The mod-3 "on/off" answer: the phase-membership matrix, the
//! same dense strip grammar as the CG matrix view, monkey-mode
//! legible. The insight banked: the phase is the instruction from the
//! ISA view (Patrick's), the register file is the slot pattern.
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];

// the phase hues: 1 = gold, w = mint, w^2 = rose, 0 = the void
const PHI1: [u8; 3] = [0xff, 0xd4, 0x79];
const PHIW: [u8; 3] = [0x6c, 0xf0, 0xb5];
const PHIW2: [u8; 3] = [0xff, 0x8b, 0xa5];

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
    ("J", [0b111, 0b001, 0b111, 0b101, 0b101]),
    ("A", [0b111, 0b101, 0b111, 0b101, 0b101]),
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

/// The Eisenstein read: (c1, c2) -> the (a, b) of a + bw; the phase
/// classification: (0, 0) = the zero (the NOP register), the norm-1
/// points = the units: (1, 0) = 1, (0, 1) = w, (-1, 1) = w^2, and the
/// negations. The norm-1 test: a^2 - ab + b^2 == 1.
fn phase_of(a: i128, b: i128) -> u8 {
    let n = a * a - a * b + b * b;
    if a == 0 && b == 0 {
        return 0; // the zero register
    }
    if n != 1 {
        return 255; // the non-unit: not in the pure trit grammar
    }
    // the six units -> the 3 phases up to sign: the pair (a, b) and
    // its negation are the same instruction bit; map by the sextant
    let sextant = if a > 0 && b >= 0 {
        1 // 1 = (1, 0)
    } else if a <= 0 && b > 0 {
        2 // w = (0, 1)
    } else {
        3 // w^2 = (-1, 1) and the mirrored
    };
    sextant
}

fn main() {
    let ckpt = std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2333_classes.masks");
    let (_s, rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    // the slot list: A0, A1, B0, B1, J0r0, J0r1, J1r0, J1r1, J2r0,
    // J2r1, J3r0, J3r1 — the layout order
    let mut slots: Vec<String> = Vec::new();
    for s in ["A0", "A1", "B0", "B1"] {
        slots.push(s.to_string());
    }
    for j in 0..4 {
        for r in 0..2 {
            slots.push(format!("J{}r{}", j, r));
        }
    }
    let n_slots = slots.len(); // 12
    let n_phases = 4usize; // 0, 1, w, w^2
    let cell = 40usize;
    let pad = 60usize;
    let gutter = 100usize;
    let width = gutter + n_phases * (cell + 6) + pad;
    let height = pad + 4 * (n_slots * (cell + 6) + 30) + pad;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    // the phase headers once at the top
    let headers = ["0", "1", "w", "w2"];
    for (pi, h) in headers.iter().enumerate() {
        draw_text(
            &mut rgb,
            width,
            (gutter + pi * (cell + 6) + cell / 2 - 8) as i64,
            (pad - 30) as i64,
            h,
            DIM,
        );
    }
    for (ci, ray) in rays.iter().enumerate() {
        // the slots' (a, b) reads
        let mut vals: Vec<(i128, i128)> = Vec::new();
        let mut base = 0usize;
        for _s in 0..2 {
            vals.push((-ray[base + 1], ray[base] - ray[base + 1]));
            base += 2;
        }
        for _s in 0..2 {
            vals.push((-ray[base + 1], ray[base] - ray[base + 1]));
            base += 2;
        }
        for _j in 0..4 {
            for _r in 0..2 {
                vals.push((-ray[base + 1], ray[base] - ray[base + 1]));
                base += 2;
            }
        }
        let y0 = pad + ci * (n_slots * (cell + 6) + 30);
        let m: usize = masks[ci].iter().map(|w| w.count_ones() as usize).sum();
        let tag = format!("c{} m{}", ci, m);
        draw_text(&mut rgb, width, (gutter / 2) as i64, y0 as i64, &tag, INK);
        for (si, (name, (a, b))) in slots.iter().zip(vals.iter()).enumerate() {
            let ph = phase_of(*a, *b);
            // the row label
            draw_text(
                &mut rgb,
                width,
                8,
                (y0 + si * (cell + 6) + 12) as i64,
                name,
                DIM,
            );
            for pi in 0..n_phases {
                let x = (gutter + pi * (cell + 6)) as i64;
                let y = (y0 + si * (cell + 6)) as i64;
                let lit = ph as usize == pi;
                let tint = match pi {
                    1 => PHI1,
                    2 => PHIW,
                    3 => PHIW2,
                    _ => OFF,
                };
                for dy in 0..cell {
                    for dx in 0..cell {
                        let border = dy == 0 || dx == 0 || dy == cell - 1 || dx == cell - 1;
                        let c = if lit {
                            if border { VOID } else { tint }
                        } else if border {
                            [0x1c, 0x2b, 0x47]
                        } else {
                            OFF
                        };
                        let i = ((y + dy as i64) as usize * width + (x + dx as i64) as usize) * 3;
                        if i + 3 <= rgb.len() {
                            rgb[i..i + 3].copy_from_slice(&c);
                        }
                    }
                }
            }
        }
    }
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/phase_matrix.png";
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
