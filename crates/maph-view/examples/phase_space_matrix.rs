//! Monkey-mode phase-space charts for the quat rung (2,4,2,4), 34 classes.
//!
//! Two exact, color-coded matrices:
//!   phase_space_quat_phase.png  — the quat analog of the trit phase matrix:
//!       34 class rows x 16 Gaussian slots (A0,A1,B0,B1, J0r0..J3r2),
//!       each slot's read `gauss_read3` colored by its unit phase in Z[i]
//!       (1 gold, i mint, -1 sky, -i rose) or by its norm level (non-unit).
//!   phase_space_wigner.png      — the (Z/4)^4 phase-space transform of each
//!       class mask: 34 panels of 16 x 16, rows = Alice's dual point
//!       (xa0,xa1), cols = Bob's dual point (xb0,xb1). The value
//!       W(xi) = sum_v f(v) i^<v,xi> over Z[i], with the per-party symplectic
//!       form <v,xi> = a0 xa1 - a1 xa0 + b0 xb1 - b1 xb0. Hue = argument
//!       octant, brightness = norm bucket, dark = zero.
use maph::search::gale_dd::parse_checkpoint_file;
use maph::structure::gaussian_integers::Zig;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];

// unit phases in Z[i]
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79]; // 1
const MINT: [u8; 3] = [0x6c, 0xf0, 0xb5]; // i
const SKY: [u8; 3] = [0x7f, 0xb3, 0xff]; // -1
const ROSE: [u8; 3] = [0xff, 0x8b, 0xa5]; // -i
// non-unit norm levels
const N2: [u8; 3] = [0x9a, 0x7c, 0xff];
const N45: [u8; 3] = [0x6a, 0x64, 0xa8];
const N810: [u8; 3] = [0x4a, 0x47, 0x7a];
const NBIG: [u8; 3] = [0x33, 0x2f, 0x52];

// argument-octant hues for the phase-space transform
const HUES: [[u8; 3]; 8] = [
    [0xff, 0xd4, 0x79], // 0 deg  gold
    [0xff, 0x9f, 0x6c], // 45     orange
    [0x6c, 0xf0, 0xb5], // 90     mint
    [0x6c, 0xd8, 0xf0], // 135    cyan
    [0xff, 0x8b, 0xa5], // 180    rose
    [0xc7, 0x8b, 0xff], // 225    violet
    [0x7f, 0x9c, 0xff], // 270    blue
    [0xb5, 0xd8, 0x6c], // 315    lime
];
const SCALE: [f32; 5] = [0.28, 0.45, 0.7, 1.0, 1.0];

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

fn blend(c: [u8; 3], f: f32) -> [u8; 3] {
    [
        (c[0] as f32 * f).round() as u8,
        (c[1] as f32 * f).round() as u8,
        (c[2] as f32 * f).round() as u8,
    ]
}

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

/// 0 = zero, 1..=4 = units 1, i, -1, -i, 5 = non-unit.
fn unit_phase(z: Zig) -> u8 {
    match (z.a, z.b) {
        (0, 0) => 0,
        (1, 0) => 1,
        (0, 1) => 2,
        (-1, 0) => 3,
        (0, -1) => 4,
        _ => 5,
    }
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let ((sa, oa, sb, ob), rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    assert_eq!((sa, oa, sb, ob), (2, 4, 2, 4));
    let n = masks.len();
    let scratch = "/Users/packy/.hermes/profiles/maph/cache/scratch";

    // ---------- chart 1: the quat phase matrix (34 x 16 Gaussian slots) ----------
    // slot list: A0,A1,B0,B1, then J{j}r{row} for j in 0..sa*sb, row in 0..(oa-1)
    let mut slots: Vec<String> = Vec::new();
    for s in 0..sa {
        slots.push(format!("A{s}"));
    }
    for s in 0..sb {
        slots.push(format!("B{s}"));
    }
    for j in 0..sa * sb {
        for r in 0..oa - 1 {
            slots.push(format!("J{j}r{r}"));
        }
    }
    let _ = &slots;
    let ns = slots.len(); // 16
    let cell = 26usize;
    let gap = 4usize;
    let gutter = 72usize;
    let pad = 28usize;
    let top = 54usize;
    let width = gutter + ns * (cell + gap) + pad;
    let height = top + n * (cell + gap) + pad;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    // top legend: 4 unit phases then 4 norm shades
    let legend = [GOLD, MINT, SKY, ROSE, N2, N45, N810, NBIG];
    for (k, c) in legend.iter().enumerate() {
        rect(&mut rgb, width, gutter + k * 34, 16, 22, 22, *c);
    }
    let mut counts = [[0usize; 16]; 6];
    for (ci, ray) in rays.iter().enumerate() {
        let mut vals: Vec<Zig> = Vec::new();
        let mut base = 0usize;
        for _ in 0..sa {
            vals.push(gauss_read3(ray[base], ray[base + 1], ray[base + 2]));
            base += oa - 1;
        }
        for _ in 0..sb {
            vals.push(gauss_read3(ray[base], ray[base + 1], ray[base + 2]));
            base += ob - 1;
        }
        for _ in 0..sa * sb {
            for _ in 0..oa - 1 {
                vals.push(gauss_read3(ray[base], ray[base + 1], ray[base + 2]));
                base += ob - 1;
            }
        }
        let y0 = top + ci * (cell + gap);
        draw_text(&mut rgb, width, 8, y0 as i64 + 6, &format!("c{ci}"), DIM, 2);
        for (si, z) in vals.iter().enumerate() {
            let ph = unit_phase(*z);
            counts[ph as usize][si] += 1;
            let col = match ph {
                0 => OFF,
                1 => GOLD,
                2 => MINT,
                3 => SKY,
                4 => ROSE,
                _ => match z.norm() {
                    2 => N2,
                    4 | 5 => N45,
                    8 | 9 | 10 => N810,
                    _ => NBIG,
                },
            };
            rect(
                &mut rgb,
                width,
                gutter + si * (cell + gap),
                y0,
                cell,
                cell,
                col,
            );
        }
    }
    write_png(
        &format!("{scratch}/phase_space_quat_phase.png"),
        &rgb,
        width,
        height,
    );
    print!("quat slot phase counts (row = class, col = slot): ");
    let _ = &counts;

    // ---------- chart 2: the (Z/4)^4 phase-space transform panels ----------
    // dual point xi = (xa0,xa1,xb0,xb1); vertex v digits (a0,a1,b0,b1)
    let mut wvals: Vec<Vec<Zig>> = Vec::with_capacity(n);
    for m in &masks {
        let mut out = Vec::with_capacity(256);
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
                                        if !bit(m, v) {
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
                        out.push(acc);
                    }
                }
            }
        }
        wvals.push(out);
    }
    let pcell = 5usize;
    let psize = 16 * pcell; // 80
    let gcols = 6usize;
    let grows = (n + gcols - 1) / gcols;
    let gx = 30usize;
    let gy = 34usize;
    let left = 44usize;
    let wtop = 30usize;
    let width2 = left + gcols * (psize + gx) + 10;
    let height2 = wtop + grows * (psize + gy) + 10;
    let mut rgb2 = vec![0u8; width2 * height2 * 3];
    for px in rgb2.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    // top legend: 8 hue swatches
    for (k, c) in HUES.iter().enumerate() {
        rect(&mut rgb2, width2, left + k * 30, 10, 20, 14, *c);
    }
    for ci in 0..n {
        let gr = ci / gcols;
        let gc = ci % gcols;
        let x0 = left + gc * (psize + gx);
        let y0 = wtop + gr * (psize + gy);
        draw_text(
            &mut rgb2,
            width2,
            x0 as i64,
            (y0 - 16) as i64,
            &format!("c{ci}"),
            DIM,
            1,
        );
        for xi in 0..256 {
            let pa = xi / 16; // Alice dual (xa0 + 4 xa1)
            let pb = xi % 16; // Bob dual (xb0 + 4 xb1)
            let z = wvals[ci][xi];
            let nrm = z.norm();
            let col = if nrm == 0 {
                OFF
            } else {
                let ang = (z.b as f64).atan2(z.a as f64);
                let sector =
                    ((ang / (std::f64::consts::PI / 4.0)).round() as i64).rem_euclid(8) as usize;
                let b = if nrm < 4 {
                    0
                } else if nrm < 16 {
                    1
                } else if nrm < 64 {
                    2
                } else if nrm < 256 {
                    3
                } else {
                    4
                };
                blend(HUES[sector], SCALE[b])
            };
            rect(
                &mut rgb2,
                width2,
                x0 + pb * pcell,
                y0 + pa * pcell,
                pcell,
                pcell,
                col,
            );
        }
    }
    write_png(
        &format!("{scratch}/phase_space_wigner.png"),
        &rgb2,
        width2,
        height2,
    );
    // summary of the transform support
    for ci in 0..n {
        let zeros = wvals[ci].iter().filter(|z| z.norm() == 0).count();
        let units = wvals[ci].iter().filter(|z| z.norm() == 1).count();
        let big = wvals[ci].iter().filter(|z| z.norm() >= 256).count();
        println!("c{ci}: zeros {zeros} units {units} big {big}");
    }
}
