//! The Sylow pair: the q3 and q4 class masks rendered side by side,
//! the vertex address split so each Sylow structure shows. The Alice
//! bits are the 2-Sylow: (Z/2)^2, the four strategies — drawn as row
//! groups with gaps. The Bob answers are the q-radix: at q3 the trit's
//! 3x3 grid (the F3^2 plane, the Eisenstein lattice); at q4 the 4x4
//! binary block (the 2-Sylow's own product structure). Same walk, same
//! masks, the Sylow anatomy exposed by the layout.
use maph::search::gale_dd::{HoloPolicy, walk_classes};

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const GRID: [u8; 3] = [0x1c, 0x2b, 0x47];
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

/// One scenario's class panels: rows = the (a0,a1) groups x b0 with the
/// Alice-group gaps, cols = b1. Returns the drawn width.
fn draw_scenario(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    q: usize,
    x_origin: i64,
    cell: usize,
    rgb: &mut [u8],
    width: usize,
    height: usize,
) -> i64 {
    let report = walk_classes(sa, oa, sb, ob, 200_000, HoloPolicy::Auto, None).expect("the walk");
    let n_a = oa.pow(sa as u32); // the Alice strategies: the 2-Sylow rows
    let group_gap = 6usize; // the 2-Sylow separator
    let panel_gap = 28usize;
    let mut x = x_origin;
    // the Sylow caption
    let caption = if q % 2 == 1 {
        format!("q{}: the 3-Sylow side (trit, 3x3)", q)
    } else {
        format!("q{}: the 2-Sylow side (4x4)", q)
    };
    draw_text(rgb, width, x, 20, &caption, INK);
    let mut y_top = 48usize;
    for (ci, mask) in report.masks.iter().enumerate() {
        let class = &report.classes[ci];
        let tag = format!("c{} m{}", class.id, class.m);
        draw_text(rgb, width, x, y_top as i64, &tag, INK);
        y_top += 24;
        // the panel: n_a row-groups of ob rows each, ob cols
        let rows_panel = n_a * ob + (n_a - 1) * group_gap;
        let board_w = ob * cell + 1;
        let board_h = rows_panel * cell + 1;
        // the off substrate
        for gy in 0..board_h {
            for gx in 0..board_w {
                let px = x as usize + gx;
                let py = y_top + gy;
                let i = (py * width + px) * 3;
                if i + 3 <= rgb.len() {
                    rgb[i..i + 3].copy_from_slice(&OFF);
                }
            }
        }
        // the cells: vertex v = fa * q^2 + b0 + q * b1
        let total = 4 * q * q;
        for v in 0..total {
            let lit = mask
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            let fa = v / (q * q);
            let rest = v % (q * q);
            let b0 = rest % q;
            let b1 = rest / q;
            let row = fa * (ob + group_gap) + b0;
            let col = b1;
            for dy in 1..cell {
                for dx in 1..cell {
                    let px = x as usize + col * cell + dx;
                    let py = y_top + row * cell + dy;
                    let i = (py * width + px) * 3;
                    if i + 3 <= rgb.len() {
                        let c = if lit { GOLD } else { VOID };
                        rgb[i..i + 3].copy_from_slice(&c);
                    }
                }
            }
        }
        x += (board_w + panel_gap) as i64;
        y_top += board_h + 12;
    }
    x
}

fn main() {
    let cell = 16usize;
    // the canvas: the q3 pair left, the q4 set right
    let w_q3 = 2 * (3 * cell + 29) + 16;
    let w_q4 = 4 * (4 * cell + 29) + 16;
    let width = 24 + w_q3 + 40 + w_q4 + 24;
    let height = 48 + (4 * 3 + 3 * 6) * cell + 2 * 24 + 120;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    let x3 = draw_scenario(2, 2, 2, 3, 3, 24, cell, &mut rgb, width, height);
    draw_scenario(2, 2, 2, 4, 4, x3 + 40, cell, &mut rgb, width, height);
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/sylow_pair.png";
    let file = std::fs::File::create(path).expect("the file");
    let w = &mut std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    println!("wrote {path}");
}
