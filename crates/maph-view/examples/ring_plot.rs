//! The mode-plane plot, maph-native: each class's lit modes drawn on the
//! (b0, b1) frequency plane — the integer-radius rings as cyan circles,
//! the lit modes gold, the dark irrational shells rose-hatched — written
//! as a real PNG with zero dependencies (stored-deflate: IHDR, IDAT,
//! IEND, CRC32, Adler32 by hand). The data comes from the same
//! dot-transform-decode the `maph gale modes` verb prints; the picture
//! and the JSON cannot disagree because they share the code path.
use maph::number::frac::Frac;

use maph::search::cyclo::{Cyclo, transform4d};
use maph::search::facets::{affine_coordinates, behaviours};
use maph::search::gale_dd::{HoloPolicy, lit_modes_public, walk_classes};

// ---- the png codec: the dev-dependency, not hand-rolled ----

use std::fs::File;
use std::io::BufWriter;

fn write_png(path: &str, width: usize, height: usize, rgb: &[u8]) -> std::io::Result<()> {
    let file = File::create(path)?;
    let w = &mut BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(rgb)?;
    Ok(())
}

// ---- the 3x5 bitmap font: digits + the label letters, const ----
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
                        for sy in 0..2 {
                            for sx in 0..2 {
                                let px = cx + col as i64 * 4 + sx * 2;
                                let py = y + row as i64 * 4 + sy * 2;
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

// ---- the plot ----

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const CYAN: [u8; 3] = [0x8f, 0xec, 0xff];
const ROSE: [u8; 3] = [0xff, 0x8b, 0xa5];
const INK: [u8; 3] = [0xff, 0xff, 0xff];

fn main() {
    // one panel per class of one scenario; the CLI arg picks the scenario
    let joined = std::env::args().skip(1).collect::<Vec<_>>().join(",");
    let nums: Vec<usize> = joined
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    let (sa, oa, sb, ob) = match nums.as_slice() {
        [a, b, c, d] => (*a, *b, *c, *d),
        _ => (2, 2, 2, 4), // the rung where sqrt2 goes dark with four classes
    };
    let report = walk_classes(sa, oa, sb, ob, 100_000, HoloPolicy::Auto).expect("the walk");
    let vertices = behaviours(sa, oa, sb, ob);
    let (coords, _) = affine_coordinates(&vertices);
    let hom_rows: Vec<Vec<Frac>> = coords
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let q = ob;
    let _ = vertices;
    let n = 4 * q * q;

    // the raster: one panel per class, side by side
    let panel = 640usize; // the canvas at 2x
    let pad = 48usize;
    let width = pad + report.classes.len() * (panel + pad);
    let height = panel + 2 * pad;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    let put = |x: i64, y: i64, c: [u8; 3], rgb: &mut [u8]| {
        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
            let i = (y as usize * width + x as usize) * 3;
            rgb[i..i + 3].copy_from_slice(&c);
        }
    };

    for (ci, class) in report.classes.iter().enumerate() {
        let ray = &report.rays[ci];
        let lit_json = match q {
            2 => lit_modes_public::<2>(ray, &hom_rows, n, q),
            3 => lit_modes_public::<3>(ray, &hom_rows, n, q),
            4 => lit_modes_public::<4>(ray, &hom_rows, n, q),
            5 => lit_modes_public::<5>(ray, &hom_rows, n, q),
            6 => lit_modes_public::<6>(ray, &hom_rows, n, q),
            7 => lit_modes_public::<7>(ray, &hom_rows, n, q),
            8 => lit_modes_public::<8>(ray, &hom_rows, n, q),
            _ => panic!("the plot's ladder covers q = 2..8"),
        };
        // parse the tuples back: [index, a0, a1, b0, b1, r2]
        let mut lit = Vec::new();
        let mut num = 0i64;
        let mut cur = Vec::new();
        for ch in lit_json.chars() {
            if ch.is_ascii_digit() {
                num = num * 10 + (ch as u8 - b'0') as i64;
            } else {
                cur.push(num);
                num = 0;
                if cur.len() == 6 {
                    lit.push((cur[0], cur[1], cur[2], cur[3], cur[4], cur[5]));
                    cur.clear();
                }
            }
        }
        let x0 = (pad + ci * (panel + pad)) as i64;
        let y0 = pad as i64;
        let tag = format!("c{} m{}", report.classes[ci].id, report.classes[ci].m);
        draw_text(&mut rgb, width, x0, y0 - 4, &tag, INK);
        let half_i = panel as i64 / 2;
        let half = panel / 2;
        // the integer-radius rings: cyan circles at r = 1..q/2
        let rmax = q / 2;
        for r in 1..=rmax {
            let rr = (r * half) as f64 / rmax as f64;
            // the radius label at the ring's top
            let lr = format!("{}", r);
            draw_text(
                &mut rgb,
                width,
                x0 + half as i64 + 4,
                y0 + half as i64 - (rr as i64) - 2,
                &lr,
                CYAN,
            );
            let mut a = 0.0f64;
            while a < 2.0 * std::f64::consts::PI {
                for t in 0..2 {
                    put(
                        x0 + half_i + ((rr + t as f64) * a.cos()) as i64,
                        y0 + half_i + ((rr + t as f64) * a.sin()) as i64,
                        CYAN,
                        &mut rgb,
                    );
                }
                a += 0.008;
            }
        }
        // the axes, dim ink
        for t in 0..panel {
            put(x0 + half_i, y0 + t as i64, [0x2c, 0x42, 0x6b], &mut rgb);
            put(x0 + t as i64, y0 + half_i, [0x2c, 0x42, 0x6b], &mut rgb);
        }
        // the lit modes: each (a-part, b-pair) combo drawn, colored by
        // the a-part — the class's fingerprint lives in which a-parts
        // ride which b-pairs. (0,0) gold, (1,0) mint, (0,1) rose-bright.
        const A00: [u8; 3] = [0xff, 0xd4, 0x79]; // gold
        const A10: [u8; 3] = [0x6c, 0xf0, 0xb5]; // mint
        const A01: [u8; 3] = [0x8a, 0xb4, 0xff]; // soft blue
        for &(_i, a0, a1, b0, b1, _r2) in &lit {
            let tint = match (a0, a1) {
                (0, 0) => A00,
                (1, 0) => A10,
                (0, 1) => A01,
                _ => continue, // (1,1) never lights
            };
            let x = x0 + half_i + (b0 as i64 * half as i64) / q as i64;
            let y = y0 + half_i + (b1 as i64 * half as i64) / q as i64;
            for dx in -4i64..=4 {
                for dy in -4i64..=4 {
                    if dx * dx + dy * dy <= 16 {
                        put(x + dx, y + dy, tint, &mut rgb);
                    }
                }
            }
        }
        // the dark irrational shells: rose hatch at the two-square-free
        // integer-radius-free... the irrational radii near the lit dots:
        // hatch the (1,1) diagonal — THE sqrt2 shell
        for k in 0..q {
            for (b0, b1) in [(k, k), (k, q - k)] {
                let r2 = nb2(b0, b1, q);
                let s = (r2 as f64).sqrt() as usize;
                if s * s == r2 {
                    continue; // integer radius: not a dark shell
                }
                let x = x0 + half_i + (b0 as i64 * half as i64) / q as i64;
                let y = y0 + half_i + (b1 as i64 * half as i64) / q as i64;
                for t in -4..=4 {
                    put(x + t, y + t, ROSE, &mut rgb);
                    put(x + t, y - t, ROSE, &mut rgb);
                    put(x + t + 1, y + t, ROSE, &mut rgb);
                    put(x + t, y - t + 1, ROSE, &mut rgb);
                }
            }
        }
    }
    let _ = INK;
    // the matrix-strip render: each class ray's EXACT integer
    // coefficients, one crisp cell per entry — sign -> hue (positive
    // gold, negative rose, zero void), magnitude -> intensity. The QR
    // style: no softness, the values are what they are. The IPv6
    // monkey-mode's own lesson: prefix-first ordering makes the
    // structure readable — the cells sit in the ray's layout order.
    let cellpx = 56usize;
    let gap = 8usize;
    let strip_w = 6 * q - 3; // the ray's coordinate count: the rank + 1
    let gutter = 112usize;
    let w_img = gutter + strip_w * (cellpx + gap) + 2 * pad;
    let h_img = report.classes.len() * (cellpx + gap) + 2 * pad + 12;
    let mut mrgb = vec![0u8; w_img * h_img * 3];
    for px in mrgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    let mut vmax = 1i128;
    for ray in &report.rays {
        for &v in ray {
            vmax = vmax.max(v.abs());
        }
    }
    let mput = |x: i64, y: i64, c: [u8; 3], rgb: &mut [u8]| {
        if x >= 0 && y >= 0 && (x as usize) < w_img && (y as usize) < h_img {
            let i = (y as usize * w_img + x as usize) * 3;
            rgb[i..i + 3].copy_from_slice(&c);
        }
    };
    for (ci, ray) in report.rays.iter().enumerate() {
        let y0 = (pad + ci * (cellpx + gap)) as i64;
        let tag = format!("c{} m{}", report.classes[ci].id, report.classes[ci].m);
        draw_text(
            &mut mrgb,
            w_img,
            pad as i64 - 2,
            y0 + (cellpx / 2) as i64 - 3,
            &tag,
            INK,
        );
        for (k, &v) in ray.iter().enumerate() {
            let x0 = (gutter + k * (cellpx + gap)) as i64;
            let tint = if v == 0 {
                VOID
            } else if v > 0 {
                let t = v as f64 / vmax as f64;
                [
                    (GOLD[0] as f64 * (0.25 + 0.75 * t)) as u8,
                    (GOLD[1] as f64 * (0.25 + 0.75 * t)) as u8,
                    (GOLD[2] as f64 * (0.25 + 0.75 * t)) as u8,
                ]
            } else {
                let t = (-v) as f64 / vmax as f64;
                [
                    (ROSE[0] as f64 * (0.25 + 0.75 * t)) as u8,
                    (ROSE[1] as f64 * (0.25 + 0.75 * t)) as u8,
                    (ROSE[2] as f64 * (0.25 + 0.75 * t)) as u8,
                ]
            };
            for dy in 0..cellpx as i64 {
                for dx in 0..cellpx as i64 {
                    let border =
                        dy == 0 || dx == 0 || dy == cellpx as i64 - 1 || dx == cellpx as i64 - 1;
                    let c = if border { [0x1c, 0x2b, 0x47] } else { tint };
                    mput(x0 + dx, y0 + dy, c, &mut mrgb);
                }
            }
        }
    }
    for k in (0..strip_w).step_by(4) {
        let x = (gutter + k * (cellpx + gap)) as i64;
        draw_text(
            &mut mrgb,
            w_img,
            x,
            (h_img - 10) as i64,
            &k.to_string(),
            [0x83, 0x94, 0xb2],
        );
    }
    let mpath = format!(
        "/Users/packy/.hermes/profiles/haskell/cache/scratch/matrix_{}{}{}{}.png",
        sa, oa, sb, ob
    );
    write_png(&mpath, w_img, h_img, &mrgb).expect("the matrix png wrote");
    println!(
        "wrote {mpath} ({} classes x {} exact cells)",
        report.classes.len(),
        strip_w
    );
    let path = format!(
        "/Users/packy/.hermes/profiles/haskell/cache/scratch/modes_{}{}{}{}.png",
        sa, oa, sb, ob
    );
    write_png(&path, width, height, &rgb).expect("the png wrote");
    println!("wrote {path} ({} classes, q = {})", report.classes.len(), q);
}

fn nb2(b0: usize, b1: usize, q: usize) -> usize {
    let nb = |k: usize| k.min(q - k);
    nb(b0) * nb(b0) + nb(b1) * nb(b1)
}

/// One class ray's spectrum as render blobs: (x, y, |F|^2) over the
/// (b0, b1) frequency plane. The energies are exact real-subfield values
/// widened to f64 — the domain tag: the floats are the render, the
/// receipts live in the registry.
fn density_blobs<const Q: usize>(
    ray: &[i128],
    hom_rows: &[Vec<Frac>],
    n: usize,
    q: usize,
) -> Vec<(f64, f64, f64)> {
    let zeta = Cyclo::<Q>::root();
    let mut fs: Vec<Cyclo<Q>> = Vec::with_capacity(n);
    for row in hom_rows {
        let mut s = 0i128;
        for (r, x) in ray.iter().zip(row.iter()) {
            s += r * x.numerator();
        }
        fs.push(Cyclo::<Q>::from_frac(Frac::new(s, 1)));
    }
    let fwd = transform4d(&fs, zeta);
    let mut blobs = Vec::new();
    for (mi, e) in fwd.iter().enumerate() {
        // |F|^2 = F . conj(F): each coeff times its conjugate partner —
        // the real-subfield confinement's render form
        let c = &e.coeffs;
        let m = c.len();
        let mut e2 = 0f64;
        for i in 0..m {
            let a = c[i].numerator() as f64 / c[i].denominator() as f64;
            let b = c[(m - i) % m].numerator() as f64 / c[(m - i) % m].denominator() as f64;
            e2 += a * b;
        }
        if e2 == 0.0 {
            continue;
        }
        let b0 = mi % q;
        let b1 = (mi / q) % q;
        // the signed representatives: the ± identification puts the
        // origin at the center, the axial modes on the centered cross
        let sgn = |k: usize| -> f64 {
            if k <= q / 2 {
                k as f64
            } else {
                k as f64 - q as f64
            }
        };
        let x = sgn(b0) / q as f64 * 2.0;
        let y = sgn(b1) / q as f64 * 2.0;
        if std::env::var("BLOB_DEBUG").is_ok() {
            eprintln!("blob: b0={b0} b1={b1} e2={e2}");
        }
        blobs.push((x, y, e2));
    }
    blobs
}
