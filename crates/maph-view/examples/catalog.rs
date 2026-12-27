//! The full catalog: all 34 certified classes of (2,2,4,4), one strip
//! each, sorted by density — pop in and see what the polytope fuss is
//! about. Every cell an exact bit of a certified mask; the labels the
//! checkpoint's own ids and popcounts; the layout the strategy-pair
//! table (the rows the Bob answer functions, the columns the Alice's).
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];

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
    let (_scenario, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n_strat = 16usize; // the strategies per side: oa^sa = 4^2 = 16 = 2^4
    let total = n_strat * n_strat;
    // the catalog rows: (class index, popcount), sorted densest first
    let mut rows: Vec<(usize, usize)> = masks
        .iter()
        .enumerate()
        .map(|(ci, m)| (ci, m.iter().map(|w| w.count_ones() as usize).sum()))
        .collect();
    rows.sort_by_key(|&(_, m)| std::cmp::Reverse(m));
    let cell = 10usize;
    let per_row = 6usize;
    let pad = 30usize;
    let board = n_strat * cell + 1;
    let cols = per_row.min(rows.len());
    let n_rows = (rows.len() + per_row - 1) / per_row;
    let width = pad + cols * (board + pad);
    let height = pad + n_rows * (board + 44) + pad;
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
    for (ri, &(ci, m)) in rows.iter().enumerate() {
        let gx = ri % per_row;
        let gy = ri / per_row;
        let x0 = (pad + gx * (board + pad)) as i64;
        let y0 = (pad + gy * (board + 44)) as i64;
        let tag = format!("c{} m{}", ci, m);
        draw_text(&mut rgb, width, x0, y0, &tag, INK);
        let yb = y0 + 22;
        // the substrate
        for gy2 in 0..board {
            for gx2 in 0..board {
                let px = x0 as usize + gx2;
                let py = yb as usize + gy2;
                let i = (py * width + px) * 3;
                rgb[i..i + 3].copy_from_slice(&OFF);
            }
        }
        // the cells: the vertex order v = fa * n_strat + fb
        let mask = &masks[ci];
        let words = (total + 63) / 64;
        for v in 0..total {
            let lit = mask
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            if !lit {
                continue;
            }
            let fa = v / n_strat;
            let fb = v % n_strat;
            for dy in 1..cell {
                for dx in 1..cell {
                    let px = x0 as i64 + (fa * cell) as i64 + dx as i64;
                    let py = yb + (fb * cell) as i64 + dy as i64;
                    put(px, py, GOLD, &mut rgb);
                }
            }
        }
        // the 2-Sylow frame: the strategy = (Z/4)^2, its two 2-bit
        // answer digits are the 4x4 blocks — the block boundaries drawn
        for k in (0..16).step_by(4) {
            for t in 0..(16 * cell) {
                let gx = x0 as usize + k * cell;
                let gy = yb as usize + t;
                let i = (gy * width + gx) * 3;
                if i + 3 <= rgb.len() {
                    rgb[i..i + 3].copy_from_slice(&[0x2c, 0x42, 0x6b]);
                }
                let i2 = ((yb as usize + k * cell) * width + x0 as usize + t) * 3;
                if i2 + 3 <= rgb.len() {
                    rgb[i2..i2 + 3].copy_from_slice(&[0x2c, 0x42, 0x6b]);
                }
            }
        }
    }
    // the header
    draw_text(
        &mut rgb,
        width,
        pad as i64,
        8,
        "2,4,2,4: 34 classes, densest first",
        DIM,
    );
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/catalog_2242.png";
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
    println!("wrote catalog_2242.png ({} classes)", rows.len());
}
