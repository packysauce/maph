//! The machine family: how general is the machine? Every certified
//! checkpoint on disk — the (2,2,2,q) ladder, the (2,4,2,4) machine,
//! and the unloaded humdingers (2,3,3,3) and (2,3,3,4) — loaded, and
//! the machine's laws re-tested on each:
//!   1. the shape: the vertex grid (fibres_a x fibres_b) and the
//!      class count;
//!   2. the combinatorial entropy: the row-vocabulary census per
//!      class (the tier structure — does {2,4,9,12,16} repeat?);
//!   3. the funnel rule: the monotone goal-closer walk, the funnel
//!      vs the direct jumps, the >=3-class rule.
//! And the color matrix rendered for the two newcomers: the CIDR
//! runs tinted per block, the panel = fibres_a rows x fibres_b cols.
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let certs = [
        "bell_2222_classes.masks",
        "bell_2223_classes.masks",
        "bell_2227_classes.masks",
        "bell_2228_classes.masks",
        "bell_2244_34classes.masks",
        "bell_2333_classes.masks",
        "bell_2334_classes.masks",
    ];
    let mut rendered: Vec<(String, Vec<Vec<u64>>, usize, usize, usize)> = Vec::new();
    for file in certs {
        let path = Path::new("/Users/packy/haskell-playground/cert").join(file);
        let (scen, _r, masks) = match parse_checkpoint_file(&path) {
            Ok(x) => x,
            Err(e) => {
                println!("{}: unreadable ({e})", file);
                continue;
            }
        };
        let (sa, oa, sb, ob) = (scen.0, scen.1, scen.2, scen.3);
        let fa_count = oa.pow(sa as u32);
        let fb_count = ob.pow(sb as u32);
        let verts = fa_count * fb_count;
        let n = masks.len();
        println!(
            "== {} ({:?}): the grid {} x {} = {} vertices, {} classes ==",
            file, scen, fa_count, fb_count, verts, n
        );

        let ham = |i: usize, j: usize| -> usize {
            masks[i]
                .iter()
                .zip(masks[j].iter())
                .map(|(a, b)| (a ^ b).count_ones() as usize)
                .sum()
        };
        // the row vocabulary per class: the row = the fa-row's lit
        // vector over the fb columns, as a bitset word vector
        let row_key = |m: &[u64], fa: usize| -> Vec<u64> {
            let mut out = vec![0u64; (fb_count + 63) / 64];
            for fb in 0..fb_count {
                let v = fa * fb_count + fb;
                if m.get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false)
                {
                    out[fb / 64] |= 1 << (fb % 64);
                }
            }
            out
        };
        let mut vocab_tiers: std::collections::BTreeMap<usize, usize> = Default::default();
        for m in &masks {
            let mut rows: Vec<Vec<u64>> = (0..fa_count).map(|fa| row_key(m, fa)).collect();
            rows.sort();
            rows.dedup();
            *vocab_tiers.entry(rows.len()).or_insert(0) += 1;
        }
        let tiers: Vec<String> = vocab_tiers
            .iter()
            .map(|(k, v)| format!("{}x{}", k, v))
            .collect();
        println!("  the vocabulary tiers: {}", tiers.join(" "));

        // the funnel census: the max-arrivals attractor, the monotone
        // walk, the funnel rule
        let mut arrivals = vec![0usize; n];
        for i in 0..n {
            let mut best = i;
            let mut best_d = usize::MAX;
            for j in 0..n {
                if j == i {
                    continue;
                }
                let d = ham(i, j);
                if d < best_d {
                    best_d = d;
                    best = j;
                }
            }
            arrivals[best] += 1;
        }
        let goal = (0..n).max_by_key(|&i| arrivals[i]).unwrap();
        let mut funnel = 0usize;
        for s in 0..n {
            if s == goal {
                continue;
            }
            let mut cur = s;
            let mut rode = false;
            while cur != goal {
                let d_cur = ham(cur, goal);
                let mut nxt = None;
                for j in 0..n {
                    if j != cur && j != goal && ham(j, goal) < d_cur {
                        nxt = Some(j);
                        break;
                    }
                }
                match nxt {
                    Some(j) => {
                        rode = true;
                        cur = j;
                    }
                    None => cur = goal,
                }
            }
            if rode {
                funnel += 1;
            }
        }
        let direct = n - 1 - funnel;
        println!(
            "  the funnel: the attractor c{}, {} riders vs {} direct jumps (n = {})",
            goal, funnel, direct, n
        );

        if n <= 64 && verts <= 1024 {
            rendered.push((file.to_string(), masks, fa_count, fb_count, n));
        }
    }

    // the color matrix for the newcomers
    for (file, masks, fa_count, fb_count, n) in &rendered {
        if !file.contains("2333") && !file.contains("2334") {
            continue;
        }
        render_family(file, masks, *fa_count, *fb_count, *n);
    }
}

fn render_family(file: &str, masks: &[Vec<u64>], fa_count: usize, fb_count: usize, n: usize) {
    let total = fa_count * fb_count;
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * fb_count + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };
    let cell = if fb_count > 32 { 4usize } else { 6usize };
    let panel_w = fb_count * cell;
    let panel_h = fa_count * cell;
    let cols = ((34usize).min(n) + 5) / 6; // up to 6 per row
    let cols = cols.max(1);
    let rows_p = (n + cols - 1) / cols;
    let width = 44 + cols * (panel_w + 14) + 20;
    let height = 46 + rows_p * (panel_h + 30) + 30;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&[0x04, 0x07, 0x0e]);
    }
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
    for (c, m) in masks.iter().enumerate() {
        let col = c % cols;
        let row = c / cols;
        let x0 = 44 + col * (panel_w + 14);
        let y0 = 46 + row * (panel_h + 30);
        // the runs
        let mut run_id = vec![usize::MAX; total];
        let mut ri = 0usize;
        let mut prev = false;
        for v in 0..total {
            let fa = v / fb_count;
            let fb = v % fb_count;
            let lit = at(m, fa, fb);
            if lit && !prev {
                ri += 1;
            }
            if lit {
                run_id[v] = ri - 1;
            }
            prev = lit;
        }
        for fa in 0..fa_count {
            for fb in 0..fb_count {
                let v = fa * fb_count + fb;
                let color = if run_id[v] == usize::MAX {
                    [0x04, 0x07, 0x0e]
                } else {
                    HUES[run_id[v] % HUES.len()]
                };
                for dy in 0..cell {
                    for dx in 0..cell {
                        let px = x0 + fb * cell + dx;
                        let py = y0 + fa * cell + dy;
                        let i = (py * width + px) * 3;
                        if i + 3 <= rgb.len() {
                            rgb[i..i + 3].copy_from_slice(&color);
                        }
                    }
                }
            }
        }
    }
    let tag = file.trim_end_matches("_classes.masks").to_string();
    let path = format!(
        "/Users/packy/.hermes/profiles/haskell/cache/scratch/family_{}.png",
        tag
    );
    let f = std::fs::File::create(&path).expect("the file");
    let mut bw = std::io::BufWriter::new(f);
    let mut encoder = png::Encoder::new(&mut bw, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    use std::io::Write;
    drop(writer);
    bw.flush().expect("the flush");
    println!("wrote {path}");
}
