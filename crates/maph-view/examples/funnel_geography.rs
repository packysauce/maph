//! The funnel geography: the 34 certified classes ordered by Hamming
//! distance to the noble gas c15 (the certified descent layers — the
//! similarity ordering), each panel's 16x16 subnet runs tinted per
//! CIDR block. The encoding: under each panel, an ENTROPY BAR (the
//! run count, banded: mint < 40, dim the 40-plateau, rose the comet
//! set >= 43, cyan the pole) — so the entropy ladder rides the funnel
//! ladder and their independence is visible: c16 sits second-nearest
//! to the attractor yet carries one of the longest bars. The entropy-
//! ordered sibling lives in run_geography.rs.
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];
const CYAN: [u8; 3] = [0x62, 0xe3, 0xff];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const ROSE: [u8; 3] = [0xff, 0x8b, 0xa5];
const MINT: [u8; 3] = [0x6c, 0xf0, 0xb5];

const HUES: [[u8; 3]; 8] = [
    [0xff, 0xd4, 0x79],
    [0x62, 0xe3, 0xff],
    [0x6c, 0xf0, 0xb5],
    [0xff, 0x8b, 0xa5],
    [0xb5, 0x8b, 0xff],
    [0xff, 0xb0, 0x60],
    [0x50, 0xd0, 0xc0],
    [0xff, 0x6c, 0xb5],
];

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
    ("9", [0b111, 0b101, 0b111, 0b101, 0b111]),
    ("c", [0b000, 0b111, 0b100, 0b100, 0b111]),
    (":", [0b000, 0b010, 0b000, 0b010, 0b000]),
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

fn runs_of(mask: &[u64], total: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for v in 0..total {
        let lit = mask
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        if lit && start.is_none() {
            start = Some(v);
        }
        if !lit && start.is_some() {
            out.push((start.unwrap(), v - start.unwrap()));
            start = None;
        }
    }
    if let Some(s) = start {
        out.push((s, total - s));
    }
    out
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    let total = masks.first().map(|m| m.len() * 64).unwrap_or(0);
    let ham = |i: usize, j: usize| -> usize {
        masks[i]
            .iter()
            .zip(masks[j].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };

    // the funnel ladder: the distance to the noble gas, ascending
    let goal = 15usize;
    let mut geo: Vec<(usize, Vec<(usize, usize)>, usize)> = (0..n)
        .map(|c| {
            let runs = runs_of(&masks[c], total);
            let d = ham(c, goal);
            (c, runs, d)
        })
        .collect();
    geo.sort_by_key(|&(c, ref runs, d)| (d, runs.len(), c));

    let cell = 8usize;
    let panel = 16 * cell;
    let cols = 6usize;
    let rows = (n + cols - 1) / cols;
    let gap = 14usize;
    let left = 44usize;
    let top = 46usize;
    let label_h = 32usize;
    let width = left + cols * (panel + gap) + 20;
    let strip_h = 140usize;
    let height = top + rows * (panel + label_h + gap) + strip_h + 30;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }

    for (rank, &(c, ref runs, d)) in geo.iter().enumerate() {
        let col = rank % cols;
        let row = rank / cols;
        let x0 = left + col * (panel + gap);
        let y0 = top + row * (panel + label_h + gap);
        let mut run_id = vec![usize::MAX; total];
        for (ri, (s, l)) in runs.iter().enumerate() {
            for v in *s..*s + *l {
                run_id[v] = ri;
            }
        }
        for v in 0..total {
            let vx = v % 16;
            let vy = v / 16;
            let color = if run_id[v] == usize::MAX {
                VOID
            } else {
                HUES[run_id[v] % HUES.len()]
            };
            for dy in 0..cell {
                for dx in 0..cell {
                    let px = x0 + vx * cell + dx;
                    let py = y0 + vy * cell + dy;
                    let i = (py * width + px) * 3;
                    if i + 3 <= rgb.len() {
                        rgb[i..i + 3].copy_from_slice(&color);
                    }
                }
            }
        }
        // the label: the id and its funnel distance
        let lc = if c == goal {
            CYAN
        } else if c == 16 {
            GOLD
        } else if c == 27 {
            ROSE
        } else {
            DIM
        };
        draw_text(
            &mut rgb,
            width,
            x0 as i64,
            (y0 + panel + 4) as i64,
            &format!("c{}:{}", c, d),
            lc,
        );
        // the entropy bar: the run count, the band's hue
        let bc = if c == goal {
            CYAN
        } else if runs.len() >= 43 {
            ROSE
        } else if runs.len() >= 40 {
            DIM
        } else {
            MINT
        };
        let bw = runs.len() * 2;
        for dy in 0..9usize {
            for dx in 0..bw {
                let px = x0 + dx;
                let py = y0 + panel + 22 + dy;
                let i = (py * width + px) * 3;
                if i + 3 <= rgb.len() {
                    rgb[i..i + 3].copy_from_slice(&bc);
                }
            }
        }
    }

    // the strip: the funnel distances in the same order
    let base_y = top + rows * (panel + label_h + gap) + 28;
    let bar_w = 20usize;
    let bar_gap = 6usize;
    let max_d = geo.iter().map(|&(_, _, d)| d).max().unwrap_or(1);
    draw_text(&mut rgb, width, 8, (base_y - 18) as i64, "c:d15", DIM);
    for (rank, &(c, _, d)) in geo.iter().enumerate() {
        let h = (d * 96 / max_d.max(1)).max(1);
        let x = left + rank * (bar_w + bar_gap);
        let color = if c == goal {
            CYAN
        } else if c == 16 {
            GOLD
        } else if c == 27 {
            ROSE
        } else {
            HUES[rank % HUES.len()]
        };
        for dy in 0..h {
            for dx in 0..bar_w {
                let px = x + dx;
                let py = base_y + (100 - dy);
                let i = (py * width + px) * 3;
                if i + 3 <= rgb.len() {
                    rgb[i..i + 3].copy_from_slice(&color);
                }
            }
        }
        if rank % 4 == 0 {
            draw_text(
                &mut rgb,
                width,
                x as i64 - 4,
                (base_y + 104) as i64,
                &format!("c{}", c),
                DIM,
            );
        }
    }

    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/funnel_geography.png";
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
    let order: Vec<(usize, usize)> = geo.iter().map(|&(c, _, d)| (c, d)).collect();
    println!("the funnel order: {:?}", order);
}
