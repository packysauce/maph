//! The 45-degree un-rotation: c27's pattern reads as a rotated
//! structure sampled on the parity sublattice (the mode-7 lost data).
//! The rotated frame: u = (fa + fb) / 2, v = (fa - fb) / 2 on the even
//! cells — the anti-diagonal coordinate. If the rotated image is clean
//! (the nested shrinking boxes or the Pascal triangle), the recursive
//! algebra is the binomial tower in rotated coordinates.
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
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let lit = |v: usize| -> bool {
        masks[27]
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };
    // the rotated frame: the even-parity cells (fa + fb even) map to
    // u = (fa + fb) / 2 in 0..16, v = (fa - fb) / 2 in -(8..8) — shift
    // v by 8: the grid 16 x 16 again, half of it reachable (the parity
    // cuts u + v even... the (u, v) reachable set = u + v even)
    let cell = 20usize;
    let pad = 40usize;
    let board = 16 * cell + 1;
    let width = pad + board + pad + 8;
    let height = pad + board + 40;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    for fa in 0..16usize {
        for fb in 0..16usize {
            let v = fa * 16 + fb;
            if (fa + fb) % 2 != 0 {
                continue; // the lost half: the odd-parity cells
            }
            let u = (fa + fb) / 2;
            let vd: i64 = (fa as i64 - fb as i64) / 2;
            let vv = (vd + 8) as usize;
            // the label: the popcount row check — draw the lit cell
            if lit(v) {
                for dy in 1..cell {
                    for dx in 1..cell {
                        let px = pad + u * cell + dx;
                        let py = pad + vv * cell + dy;
                        let i = (py * width + px) * 3;
                        rgb[i..i + 3].copy_from_slice(&GOLD);
                    }
                }
            } else {
                for dy in 1..cell {
                    for dx in 1..cell {
                        let px = pad + u * cell + dx;
                        let py = pad + vv * cell + dy;
                        let i = (py * width + px) * 3;
                        rgb[i..i + 3].copy_from_slice(&OFF);
                    }
                }
            }
        }
    }
    // the grid lines every 4
    for k in (0..16).step_by(4) {
        for t in 0..board {
            let i = ((pad + k * cell) * width + pad + t) * 3;
            if i + 3 <= rgb.len() {
                rgb[i..i + 3].copy_from_slice(&[0x2c, 0x42, 0x6b]);
            }
            let i2 = ((pad + t) * width + pad + k * cell) * 3;
            if i2 + 3 <= rgb.len() {
                rgb[i2..i2 + 3].copy_from_slice(&[0x2c, 0x42, 0x6b]);
            }
        }
    }
    draw_text(
        &mut rgb,
        width,
        pad as i64,
        8,
        "c27 un-rotated: u=(fa+fb)/2 down, v=(fa-fb)/2 across",
        INK,
    );
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/rotate_c27.png";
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
    println!("wrote rotate_c27.png");
}
