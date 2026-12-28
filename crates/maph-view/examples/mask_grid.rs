//! The mask raster: each facet class's tight-vertex mask as the strategy
//! table itself — rows = Alice's strategies, columns = Bob's, one cell
//! per vertex, lit where the facet's hyperplane touches. The bit-pattern
//! view that leaks the bands and blocks; the IPv6 method's own lesson:
//! the prefix-first ordering makes the structure readable. The data is
//! the walk's, the layout is the vertex order's, nothing is smoothed.
use maph::number::frac::Frac;
use maph::search::gale_dd::{HoloPolicy, walk_classes};

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const OFF: [u8; 3] = [0x0b, 0x11, 0x1e]; // the off cells: distinct from the void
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

fn main() {
    let joined = std::env::args().skip(1).collect::<Vec<_>>().join(",");
    let nums: Vec<usize> = joined
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    let (sa, oa, sb, ob) = match nums.as_slice() {
        [a, b, c, d] => (*a, *b, *c, *d),
        _ => (2, 2, 2, 4),
    };
    let report = walk_classes(sa, oa, sb, ob, 100_000, HoloPolicy::Auto, None).expect("the walk");
    let q = ob;
    let fibres_a = oa.pow(sa as u32); // the Alice strategies: the rows
    let fibres_b = ob.pow(sb as u32); // the Bob strategies: the columns

    // the square panels: the answer layout (rows = 4q, cols = q) drawn
    // into a square frame — the cells become tall rectangles, the data
    // layout stays truthful, the canvas obeys the eye
    let board_rows = sa * oa * ob; // (a0, a1, b0)
    let board_cols = ob; // b1
    let side = 512usize; // the square panel's side
    let cell_h = side / board_rows;
    let cell_w = side / board_cols;
    let pad = 64usize; // the label gutter
    let board = side + 2;
    let width = pad + report.classes.len() * (board + pad);
    let height = pad + side + 2 * pad;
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

    for (ci, mask) in report.masks.iter().enumerate() {
        let x0 = (pad + ci * (board + pad)) as i64;
        let y0 = pad as i64;
        // the tag
        let tag = format!("c{} m{}", report.classes[ci].id, report.classes[ci].m);
        draw_text(&mut rgb, width, x0, y0 - 24, &tag, INK);
        // the bit pattern: the mask's bits, laid out as the strategy table
        // vertex index v = fa * fibres_b + fb — row fa, column fb
        for v in 0..(fibres_a * fibres_b) {
            let word = v / 64;
            let bit = v % 64;
            let lit = mask.get(word).map(|w| (w >> bit) & 1 == 1).unwrap_or(false);
            // the ANSWER layout: every answer whole on one axis. The
            // vertex index v = fa * fibres_b + fb with fa = a0*2 + a1 and
            // fb = b0 + q*b1 (the low-order mixed radix: the FIRST
            // setting's answer in the lowest digits). Rows = (a0, a1,
            // b0) = 4q, columns = b1 = q — no answer straddles the
            // row/col boundary, no bit-reversed reading. The earlier
            // bit-half split put b0's digits on both axes: the
            // "diagonal staircases" were partly that artifact.
            let fa = v / fibres_b;
            let fb = v % fibres_b;
            let a0 = fa / oa;
            let a1 = fa % oa;
            let b0 = fb % ob;
            let b1 = fb / ob;
            let row = (a0 * oa + a1) * ob + b0;
            let col = b1;
            let cx0 = x0 + (col * cell_w) as i64 + 1;
            let cy0 = y0 + (row * cell_h) as i64 + 1;
            for dy in 0..(cell_h - 1) as i64 {
                for dx in 0..(cell_w - 1) as i64 {
                    let border = dx == 0 || dy == 0;
                    let c = if lit {
                        if border { GRID } else { GOLD }
                    } else if border {
                        GRID
                    } else {
                        OFF
                    };
                    put(cx0 + dx, cy0 + dy, c, &mut rgb);
                }
            }
        }
        // the row/col labels: the strategy values, dim, every 2nd
        let n_rows = board_rows;
        let n_cols = board_cols;
        for k in (0..n_rows).step_by(2) {
            draw_text(
                &mut rgb,
                width,
                x0 - 20,
                y0 + (k * cell_h) as i64,
                &k.to_string(),
                DIM,
            );
        }
        for k in (0..n_cols).step_by(2) {
            draw_text(
                &mut rgb,
                width,
                x0 + (k * cell_w) as i64,
                y0 + n_rows as i64 * cell_h as i64 + 6,
                &k.to_string(),
                DIM,
            );
        }
    }
    let path = format!(
        "/Users/packy/.hermes/profiles/haskell/cache/scratch/masks_{}{}{}{}.png",
        sa, oa, sb, ob
    );
    let file = std::fs::File::create(&path).expect("the file");
    let w = &mut std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    println!(
        "wrote {path} ({} classes, the strategy table {}x{} per panel)",
        report.classes.len(),
        fibres_a,
        fibres_b
    );
}
