//! The run geography: the 34 certified classes as subnets, rendered.
//! Each class's 256-bit mask is a 16x16 panel; every maximal run
//! (the CIDR block) is tinted its own hue, so aggregation reads as
//! clean continents and fragmentation as color noise. The panels are
//! sorted by run count ascending — the noble gas c15 (5 runs: four
//! aligned /12 blocks and a /192 mega-block) opens the map as the
//! continent; the gateway hub c16 (46 runs) closes it as the
//! archipelago. The bottom strip: the run-count spectrum, all 34.
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const DIM: [u8; 3] = [0x83, 0x94, 0xb2];
const CYAN: [u8; 3] = [0x62, 0xe3, 0xff];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const ROSE: [u8; 3] = [0xff, 0x8b, 0xa5];

// the run hues: eight of them, cycled — the fragmentation shows as
// hue noise, the aggregation as coherent blobs
const HUES: [[u8; 3]; 8] = [
    [0xff, 0xd4, 0x79], // gold
    [0x62, 0xe3, 0xff], // cyan
    [0x6c, 0xf0, 0xb5], // mint
    [0xff, 0x8b, 0xa5], // rose
    [0xb5, 0x8b, 0xff], // lavender
    [0xff, 0xb0, 0x60], // amber
    [0x50, 0xd0, 0xc0], // teal
    [0xff, 0x6c, 0xb5], // pink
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

/// The maximal contiguous lit runs of a mask: (start, len), ordered.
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

    // the geography data: the runs per class, sorted by run count
    let mut geo: Vec<(usize, Vec<(usize, usize)>)> =
        (0..n).map(|c| (c, runs_of(&masks[c], total))).collect();
    geo.sort_by_key(|(c, runs)| (runs.len(), *c));

    // the layout: 6 columns of 16x16 panels, cell = 8px
    let cell = 8usize;
    let panel = 16 * cell; // 128
    let cols = 6usize;
    let rows = (n + cols - 1) / cols;
    let gap = 14usize;
    let left = 44usize;
    let top = 46usize;
    let label_h = 26usize;
    let width = left + cols * (panel + gap) + 20;
    let bars_h = 120usize;
    let height = top + rows * (panel + label_h + gap) + bars_h + 30;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }

    for (rank, (c, runs)) in geo.iter().enumerate() {
        let col = rank % cols;
        let row = rank / cols;
        let x0 = left + col * (panel + gap);
        let y0 = top + row * (panel + label_h + gap);
        // the run-id lookup: which run each lit cell belongs to
        let mut run_id = vec![usize::MAX; total];
        for (ri, (s, l)) in runs.iter().enumerate() {
            for v in *s..*s + *l {
                run_id[v] = ri;
            }
        }
        // the panel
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
        // the label: the class and its run count, the named trio tinted
        let label_color = if *c == 15 {
            CYAN
        } else if *c == 16 {
            GOLD
        } else if *c == 27 {
            ROSE
        } else {
            DIM
        };
        draw_text(
            &mut rgb,
            width,
            x0 as i64,
            (y0 + panel + 6) as i64,
            &format!("c{}:{}", c, runs.len()),
            label_color,
        );
    }

    // the spectrum strip: the run-count bars in the same sorted order
    let base_y = top + rows * (panel + label_h + gap) + 24;
    let bar_w = 20usize;
    let bar_gap = 6usize;
    let max_runs = geo.iter().map(|(_, r)| r.len()).max().unwrap_or(1);
    draw_text(&mut rgb, width, 8, (base_y - 18) as i64, "c:runs", DIM);
    for (rank, (c, runs)) in geo.iter().enumerate() {
        let h = runs.len() * (80 / max_runs.max(1)).max(1);
        let x = left + rank * (bar_w + bar_gap);
        let color = if *c == 15 {
            CYAN
        } else if *c == 16 {
            GOLD
        } else if *c == 27 {
            ROSE
        } else {
            HUES[rank % HUES.len()]
        };
        for dy in 0..h {
            for dx in 0..bar_w {
                let px = x + dx;
                let py = base_y + (84 - dy);
                let i = (py * width + px) * 3;
                if i + 3 <= rgb.len() {
                    rgb[i..i + 3].copy_from_slice(&color);
                }
            }
        }
        // the tick: the class id under its bar (every 4th to fit)
        if rank % 4 == 0 {
            draw_text(
                &mut rgb,
                width,
                x as i64 - 4,
                (base_y + 88) as i64,
                &format!("c{}", c),
                DIM,
            );
        }
    }

    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/run_geography.png";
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
    // the census line: the spectrum's shape
    let counts: Vec<usize> = geo.iter().map(|(_, r)| r.len()).collect();
    println!("the run counts, sorted: {:?}", counts);
}
