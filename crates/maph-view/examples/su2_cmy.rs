//! The SU(2) torus after a thermal run, drawn as bitplanes.
//!
//! Writes a 2x2 PNG of a 24x24 square-torus lattice driven by the exact
//! Metropolis move (`structure::thermal`) at beta = 1:
//!
//! - top left: the x-links' Q8 part (the 2^3 bits) as three inks — the sign
//!   bit cyan, the axis low bit magenta, the axis high bit yellow;
//!   subtractive mixing puts the eight Q8 units on the eight corners of
//!   the colour cube;
//! - top right: the y-links the same way;
//! - bottom left: the Z/3 coset of the x-links (the trit);
//! - bottom right: the plaquette action 0..=4 as a heat ramp.
//!
//! ```sh
//! cargo run -q -p maph-view --example su2_cmy -- [--out PATH]
//! ```

use maph::structure::su2_lattice::*;
use maph::structure::thermal::{Boltzmann, Rng, metropolis};
use std::io::Write;

const TILE: usize = 512;
const MARGIN: usize = 30;
const N: usize = 24;

const BG: [u8; 3] = [0x06, 0x08, 0x12];
const TRIT: [[u8; 3]; 3] = [[0xff, 0xd4, 0x79], [0xff, 0x7a, 0xc8], [0x6c, 0xf0, 0xd0]];
const RAMP: [[u8; 3]; 5] = [
    [0x10, 0x14, 0x28],
    [0x2c, 0x4c, 0xa8],
    [0x8c, 0x3c, 0xd0],
    [0xe8, 0x44, 0x90],
    [0xff, 0xf8, 0xe0],
];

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

/// The subtractive composite of three bit inks: cyan ink absorbs red,
/// magenta absorbs green, yellow absorbs blue, so `R = 1−c`, `G = 1−m`,
/// `B = 1−y` and the eight three-bit values land on the eight corners of
/// the colour cube (none = white, C, M, Y, C+M = blue, C+Y = green,
/// M+Y = red, all three = black).
fn cmy(bits: [u8; 3]) -> [u8; 3] {
    let ink = [
        255 * (1 - bits[0] as i32),
        255 * (1 - bits[1] as i32),
        255 * (1 - bits[2] as i32),
    ];
    // a little background so the plate sits in the dark frame
    [
        ((ink[0] * 7 + BG[0] as i32 * 3) / 10) as u8,
        ((ink[1] * 7 + BG[1] as i32 * 3) / 10) as u8,
        ((ink[2] * 7 + BG[2] as i32 * 3) / 10) as u8,
    ]
}

fn cell_box(tx: usize, ty: usize, x: usize, y: usize) -> (i64, i64, i64, i64) {
    let cell = (TILE - 2 * MARGIN) / N;
    let x0 = (tx + MARGIN + x * cell) as i64;
    let y0 = (ty + MARGIN + y * cell) as i64;
    (x0, y0, x0 + cell as i64, y0 + cell as i64)
}

fn draw_links(
    img: &mut [u8],
    w: usize,
    h: usize,
    tx: usize,
    ty: usize,
    l: &Su2Links<N>,
    dir: usize,
) {
    for y in 0..N {
        for x in 0..N {
            let u = l.link(dir, x, y);
            let colour = cmy(q8_bits(&u));
            let (a, b, c, d) = cell_box(tx, ty, x, y);
            rect(img, w, h, a + 1, b + 1, c, d, colour);
        }
    }
}

fn draw_cosets(img: &mut [u8], w: usize, h: usize, tx: usize, ty: usize, l: &Su2Links<N>) {
    for y in 0..N {
        for x in 0..N {
            let u = l.link(0, x, y);
            let k = coset(&u) as usize;
            let (a, b, c, d) = cell_box(tx, ty, x, y);
            rect(img, w, h, a + 1, b + 1, c, d, TRIT[k]);
        }
    }
}

fn draw_action(img: &mut [u8], w: usize, h: usize, tx: usize, ty: usize, l: &Su2Links<N>) {
    for y in 0..N {
        for x in 0..N {
            let s = action_of(&plaquette(l, x, y)).clamp(0, 4) as usize;
            let (a, b, c, d) = cell_box(tx, ty, x, y);
            rect(img, w, h, a + 1, b + 1, c, d, RAMP[s]);
        }
    }
}

fn main() {
    let mut out = "/Users/packy/.hermes/profiles/maph/cache/scratch/su2_cmy.png".to_string();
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
    // thermal run at beta = 1 from the vacuum
    let mut l = Su2Links::<N>::vacuum();
    let table = Boltzmann::new(1.0);
    let mut rng = Rng::new(0x00c0_ffee_1234_5678);
    let sweeps = 40usize;
    for _ in 0..sweeps {
        metropolis(&mut l, &table, &mut rng);
    }
    let a = action(&l);
    println!(
        "SU(2) {N}x{N} torus, {sweeps} Metropolis sweeps at beta 1: action {a} (max {})",
        4 * N * N
    );
    let mut cosets = [0usize; 3];
    for y in 0..N {
        for x in 0..N {
            cosets[coset(&l.link(0, x, y)) as usize] += 1;
        }
    }
    println!("x-link coset histogram (omega^k Q8): {cosets:?}");
    let w = TILE * 2;
    let h = TILE * 2;
    let mut rgb = vec![0u8; w * h * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&BG);
    }
    draw_links(&mut rgb, w, h, 0, 0, &l, 0);
    draw_links(&mut rgb, w, h, TILE, 0, &l, 1);
    draw_cosets(&mut rgb, w, h, 0, TILE, &l);
    draw_action(&mut rgb, w, h, TILE, TILE, &l);
    let file = std::fs::File::create(&out).expect("the output file");
    let mut bw = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut bw, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    writer.finish().expect("the finish");
    bw.flush().expect("the flush");
    println!("wrote {out} ({w}x{h})");
}
