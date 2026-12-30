//! The triangular lattice on the torus, drawn from the core primitives.
//!
//! Four tiles:
//! - top left: the square chart the workbench already maps (the 2-grid) with
//!   the coil: the (1, 1) diagonal bond in every cell, the 3-colouring under it;
//! - top right: the same torus in the axial (hex) chart — the 60° rhombus,
//!   the six directions, the 120° turn fixing the colour;
//! - bottom left: the coil on the donut: the flat torus uv chart the surface
//!   shader samples, coloured by the coil's 3-colouring, the 2-grid lines dark
//!   and the coil bonds bright — the diagonal stripes are helical windings
//!   around the tube;
//! - bottom right: the colour wrap of N = 255 (3 | N: closes) against N = 256
//!   (twist 1: the seam repeats its colour instead of advancing).
//!
//! ```sh
//! cargo run -q -p maph-view --example hex_coil -- [--out PATH]
//! ```

use maph::structure::triangular::{Coil, NEIGHBOURS, Triangular};
use std::io::Write;

const TILE: usize = 512;
const MARGIN: usize = 30;

const BG: [u8; 3] = [0x06, 0x08, 0x12];
const PALETTE: [[u8; 3]; 3] = [
    [0xff, 0xd4, 0x79], // 0: gold
    [0xff, 0x7a, 0xc8], // 1: rose
    [0x6c, 0xf0, 0xd0], // 2: mint
];
const COIL: [u8; 3] = [0xff, 0xff, 0xff];
const GRID: [u8; 3] = [0x14, 0x1a, 0x2e];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];

fn put(img: &mut [u8], w: usize, h: usize, x: i64, y: i64, c: [u8; 3]) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        let i = ((y as usize) * w + x as usize) * 3;
        img[i..i + 3].copy_from_slice(&c);
    }
}

fn rect(img: &mut [u8], w: usize, h: usize, x0: i64, y0: i64, x1: i64, y1: i64, c: [u8; 3]) {
    for y in y0..y1 {
        for x in x0..x1 {
            put(img, w, h, x, y, c);
        }
    }
}

fn line(img: &mut [u8], w: usize, h: usize, x0: i64, y0: i64, x1: i64, y1: i64, c: [u8; 3]) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let steps = dx.max(dy).max(1);
    for k in 0..=steps {
        let t = k as f64 / steps as f64;
        let x = (x0 as f64 + (x1 - x0) as f64 * t).round() as i64;
        let y = (y0 as f64 + (y1 - y0) as f64 * t).round() as i64;
        put(img, w, h, x, y, c);
        put(img, w, h, x + 1, y, c);
        put(img, w, h, x, y + 1, c);
    }
}

/// A small bitmap digit font for the N labels.
const DIGITS: [(&str, [u8; 5]); 10] = [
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
];

fn draw_number(img: &mut [u8], w: usize, h: usize, x: i64, y: i64, s: &str, c: [u8; 3]) {
    let mut cx = x;
    for ch in s.chars() {
        if let Some((_, g)) = DIGITS.iter().find(|(t, _)| t.chars().next() == Some(ch)) {
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        let px = cx + col as i64 * 3;
                        let py = y + row as i64 * 3;
                        rect(img, w, h, px, py, px + 3, py + 3, c);
                    }
                }
            }
        }
        cx += 12;
    }
}

/// The square chart with the coil: the 2-grid plus the (1, 1) diagonal bond.
fn square_chart<const N: usize>(img: &mut [u8], w: usize, h: usize, tx: usize, ty: usize) {
    let cell = (TILE - 2 * MARGIN) / N;
    let x0 = (tx + MARGIN) as i64;
    let y0 = (ty + MARGIN) as i64;
    for cy in 0..N {
        for cx in 0..N {
            let c = Coil::<N, 1, 1>::colour_at(cx, cy) as usize;
            let px = x0 + (cx * cell) as i64;
            let py = y0 + (cy * cell) as i64;
            rect(
                img,
                w,
                h,
                px + 1,
                py + 1,
                px + cell as i64,
                py + cell as i64,
                PALETTE[c],
            );
        }
    }
    for k in 0..=N {
        let p = x0 + (k * cell) as i64;
        line(img, w, h, p, y0, p, y0 + (N * cell) as i64, GRID);
        line(img, w, h, x0, p, x0 + (N * cell) as i64, p, GRID);
    }
    for cy in 0..N {
        for cx in 0..N {
            let px = x0 + (cx * cell) as i64;
            let py = y0 + (cy * cell) as i64;
            line(img, w, h, px, py, px + cell as i64, py + cell as i64, COIL);
        }
    }
    for cy in 0..N {
        for cx in 0..N {
            let px = x0 + (cx * cell) as i64;
            let py = y0 + (cy * cell) as i64;
            rect(
                img,
                w,
                h,
                px - 1,
                py - 1,
                px + 2,
                py + 2,
                [0xff, 0xff, 0xff],
            );
        }
    }
}

/// The axial (hex) chart: the 60° rhombus fundamental domain, the six
/// directions, the 3-colouring.
fn hex_chart<const N: usize>(img: &mut [u8], w: usize, h: usize, tx: usize, ty: usize) {
    let s = (TILE as f64 - 2.0 * MARGIN as f64) / (1.5 * N as f64);
    let span_y = 0.866_025_4 * N as f64 * s;
    let px0 = tx as f64 + MARGIN as f64 + 8.0;
    let py0 = ty as f64 + (TILE as f64 - span_y) / 2.0;
    let at = |x: usize, y: usize| -> (f64, f64) {
        (
            px0 + (x as f64 + 0.5 * y as f64) * s,
            py0 + 0.866_025_4 * y as f64 * s,
        )
    };
    // bonds along the three axial directions that stay inside the rhombus
    for y in 0..N {
        for x in 0..N {
            let (cx, cy) = at(x, y);
            for dir in 0..3usize {
                let (dx, dy) = NEIGHBOURS[dir];
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0 || ny < 0 || nx >= N as i32 || ny >= N as i32 {
                    continue;
                }
                let (ex, ey) = at(nx as usize, ny as usize);
                line(img, w, h, cx as i64, cy as i64, ex as i64, ey as i64, GRID);
            }
        }
    }
    // the vertices as small round cells
    let r = 0.42 * s;
    for y in 0..N {
        for x in 0..N {
            let (cx, cy) = at(x, y);
            let c = Triangular::<N>::colour_at(x, y) as usize;
            let ri = r as i64;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    if (dx * dx + dy * dy) as f64 <= r * r {
                        put(img, w, h, cx as i64 + dx, cy as i64 + dy, PALETTE[c]);
                    }
                }
            }
        }
    }
    // the rhombus outline (the torus period vectors N·a1, N·a2)
    let p00 = (px0, py0);
    let p10 = (px0 + N as f64 * s, py0);
    let p11 = (px0 + 1.5 * N as f64 * s, py0 + span_y);
    let p01 = (px0 + 0.5 * N as f64 * s, py0 + span_y);
    for (a, b) in [(p00, p10), (p10, p11), (p11, p01), (p01, p00)] {
        line(
            img, w, h, a.0 as i64, a.1 as i64, b.0 as i64, b.1 as i64, COIL,
        );
    }
}

/// The donut: the torus surface in uv; the square chart (2-grid dark, the
/// coil (1,1) diagonal bright) and the 3-colouring. `SEAM` draws the u = 0
/// meridian, the place where the N = 256 twist slips.
fn donut<const N: usize, const SEAM: bool>(
    img: &mut [u8],
    w: usize,
    h: usize,
    tx: usize,
    ty: usize,
) {
    let tilt = 1.0f64;
    let (st, ct) = tilt.sin_cos();
    let (big, tube) = (1.0f64, 0.45f64);
    let scale = TILE as f64 / 3.4;
    let half = TILE as f64 / 2.0;
    let light = (-0.35f64, -0.45f64, 0.82f64);
    let ln = (light.0 * light.0 + light.1 * light.1 + light.2 * light.2).sqrt();
    for py in 0..TILE {
        for px in 0..TILE {
            let xcam = (px as f64 - half) / scale;
            let ycam = (half - py as f64) / scale;
            let mut t = 1.6f64;
            let mut hit = None;
            while t > -1.6 {
                let x = xcam;
                let y = ct * ycam + st * t;
                let z = -st * ycam + ct * t;
                let rho = (x * x + y * y).sqrt();
                let q = rho - big;
                if q * q + z * z - tube * tube <= 0.0 {
                    hit = Some((x, y, z));
                    break;
                }
                t -= 0.01;
            }
            let Some((x, y, z)) = hit else { continue };
            let rho = (x * x + y * y).sqrt();
            let phi = z.atan2(rho - big);
            let theta = y.atan2(x);
            let u = (theta / std::f64::consts::TAU).rem_euclid(1.0);
            let v = (phi / std::f64::consts::TAU).rem_euclid(1.0);
            let fx = u * N as f64;
            let fy = v * N as f64;
            let ix = (fx.floor() as usize) % N;
            let iy = (fy.floor() as usize) % N;
            let cls = Coil::<N, 1, 1>::colour_at(ix, iy) as usize;
            let nx = phi.cos() * theta.cos();
            let ny = phi.cos() * theta.sin();
            let nz = phi.sin();
            let ndl = ((nx * light.0 + ny * light.1 + nz * light.2) / ln).max(0.0);
            let shade = 0.30 + 0.70 * ndl;
            let mut rgb = [
                (PALETTE[cls][0] as f64 * shade) as u8,
                (PALETTE[cls][1] as f64 * shade) as u8,
                (PALETTE[cls][2] as f64 * shade) as u8,
            ];
            let ux = fx - fx.floor();
            let vy = fy - fy.floor();
            if ux < 0.09 || ux > 0.91 || vy < 0.09 || vy > 0.91 {
                rgb = [
                    (rgb[0] as f64 * 0.35) as u8,
                    (rgb[1] as f64 * 0.35) as u8,
                    (rgb[2] as f64 * 0.35) as u8,
                ];
            }
            let d = (ux - vy).abs();
            if d < 0.09 || d > 0.91 {
                rgb = [
                    (0.55 * rgb[0] as f64 + 0.45 * 255.0) as u8,
                    (0.55 * rgb[1] as f64 + 0.45 * 255.0) as u8,
                    (0.55 * rgb[2] as f64 + 0.45 * 255.0) as u8,
                ];
            }
            if SEAM && (u < 0.012 || u > 0.988) {
                rgb = [0x20, 0x90, 0xff];
            }
            put(img, w, h, (tx + px) as i64, (ty + py) as i64, rgb);
        }
    }
}

/// A strip of the colour sequence around the torus with its wrap marked:
/// N = 3k closes (the sequence runs on through the seam), N = 3k + 1
/// repeats its colour at the seam.
fn twist_strip<const N: usize>(
    img: &mut [u8],
    w: usize,
    h: usize,
    tx: usize,
    ty: usize,
    y_top: usize,
) {
    let x0 = tx + MARGIN;
    let x1 = tx + TILE - MARGIN;
    let len = x1 - x0;
    let bar = 36usize;
    for i in 0..len {
        let x = (i * N / len) % N;
        let cls = Coil::<N, 1, 1>::colour_at(x, 0) as usize;
        rect(
            img,
            w,
            h,
            (x0 + i) as i64,
            (ty + y_top) as i64,
            (x0 + i + 1) as i64,
            (ty + y_top + bar) as i64,
            PALETTE[cls],
        );
    }
    // the wrap bond is between x = N - 1 and x = 0: mark the two ends
    for p in [x0 as i64, x1 as i64] {
        line(
            img,
            w,
            h,
            p,
            (ty + y_top) as i64,
            p,
            (ty + y_top + bar) as i64,
            COIL,
        );
    }
    if N % 3 != 0 {
        // the seam's repeated colour: outline both end columns
        let seg = (len / N).max(2);
        rect(
            img,
            w,
            h,
            x0 as i64,
            (ty + y_top) as i64,
            (x0 + seg) as i64,
            (ty + y_top + 4) as i64,
            COIL,
        );
        rect(
            img,
            w,
            h,
            (x1 - seg) as i64,
            (ty + y_top + bar - 4) as i64,
            x1 as i64,
            (ty + y_top + bar) as i64,
            COIL,
        );
    }
    draw_number(
        img,
        w,
        h,
        (tx + MARGIN + 4) as i64,
        (ty + y_top + bar + 14) as i64,
        &N.to_string(),
        DIM,
    );
}

fn main() {
    let mut out = "/Users/packy/.hermes/profiles/maph/cache/scratch/hex_coil.png".to_string();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out = args[i + 1].clone();
            i += 2;
        } else {
            i += 1;
        }
    }
    let w = TILE * 2;
    let h = TILE * 2;
    let mut rgb = vec![0u8; w * h * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&BG);
    }
    const N: usize = 24;
    println!(
        "triangular torus N={N}: colour closes {}, twist {}, coil (1,1) order {}",
        Triangular::<N>::colour_closes(),
        Triangular::<N>::twist(),
        Triangular::<N>::coil_order(1, 1)
    );
    println!(
        "coil N={N} (1,1): triangular {}, has_triangles {}, colour closes {}",
        Coil::<N, 1, 1>::triangular(),
        Coil::<N, 1, 1>::has_triangles(),
        Coil::<N, 1, 1>::colour_closes()
    );
    println!(
        "coil N=256 (1,1): colour closes {}, twist {}, coil order {}",
        Coil::<256, 1, 1>::colour_closes(),
        Coil::<256, 1, 1>::twist(),
        Coil::<256, 1, 1>::coil_order()
    );
    square_chart::<N>(&mut rgb, w, h, 0, 0);
    hex_chart::<N>(&mut rgb, w, h, TILE, 0);
    donut::<48, false>(&mut rgb, w, h, 0, TILE);
    // the twist panel: the two colour wraps (255 closes, 256 slips by one)
    let mut strip = vec![0u8; TILE * TILE * 3];
    for px in strip.chunks_mut(3) {
        px.copy_from_slice(&BG);
    }
    twist_strip::<255>(&mut strip, TILE, TILE, 0, 0, 120);
    twist_strip::<256>(&mut strip, TILE, TILE, 0, 0, 320);
    for y in 0..TILE {
        for x in 0..TILE {
            let si = (y * TILE + x) * 3;
            let di = ((TILE + y) * w + (TILE + x)) * 3;
            rgb[di..di + 3].copy_from_slice(&strip[si..si + 3]);
        }
    }
    // a thin frame between the tiles
    for k in 0..TILE {
        line(
            &mut rgb,
            w,
            h,
            k as i64,
            TILE as i64,
            k as i64,
            TILE as i64,
            DIM,
        );
        line(
            &mut rgb,
            w,
            h,
            TILE as i64,
            k as i64,
            TILE as i64,
            k as i64,
            DIM,
        );
    }
    let file = std::fs::File::create(&out).expect("the output file");
    let mut bw = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut bw, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    writer.finish().expect("the finish");
    bw.flush().expect("the flush");
    let s = std::fs::metadata(&out).expect("the file").len();
    println!("wrote {out} ({w}x{h}, {s} bytes)");
}
