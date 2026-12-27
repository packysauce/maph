//! The descent tree: the machine's certified Collatz graph. Each
//! state's route = the greedy descent (the nearest neighbor strictly
//! closer to c15, the kernel-checked claim's own walk), the tree =
//! the union of the routes, rooted at the attractor. The tidy-tree
//! layout (the post-order subtree widths), the depth profile, and the
//! hunt for the machine's "27" — the longest flight. Collatz's tree
//! shape without Collatz's open problem: the convergence is proven.
use maph::search::gale_dd::parse_checkpoint_file;

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const CYAN: [u8; 3] = [0x62, 0xe3, 0xff];
const ROSE: [u8; 3] = [0xff, 0x8b, 0xa5];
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
    let n = masks.len();
    let goal = 15usize;
    let ham = |i: usize, j: usize| -> usize {
        masks[i]
            .iter()
            .zip(masks[j].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };
    // the parent: the nearest neighbor strictly downhill (the claim's
    // own greedy walk); the goal is the root
    let mut parent: Vec<usize> = vec![usize::MAX; n];
    let mut depth: Vec<usize> = vec![0; n];
    parent[goal] = goal;
    for i in 0..n {
        if i == goal {
            continue;
        }
        let mut cur = i;
        while cur != goal {
            let d_cur = ham(cur, goal);
            let mut best = goal;
            let mut best_d = d_cur;
            for j in 0..n {
                if j == cur {
                    continue;
                }
                let d = ham(cur, j);
                if d < best_d {
                    best_d = d;
                    best = j;
                }
            }
            parent[cur] = best;
            cur = best;
        }
    }
    // the depths: the distance to the root along the tree
    for i in 0..n {
        let mut cur = i;
        let mut d = 0usize;
        while cur != goal {
            cur = parent[cur];
            d += 1;
        }
        depth[i] = d;
    }
    let max_depth = *depth.iter().max().unwrap();
    println!(
        "== the descent tree: {} states, the max flight {} hops ==",
        n, max_depth
    );
    // the depth histogram
    let mut hist = vec![0usize; max_depth + 1];
    for &d in &depth {
        hist[d] += 1;
    }
    for (d, c) in hist.iter().enumerate() {
        println!("  depth {:>2}: {} states", d, c);
    }
    // the champions: the longest flights (the machine's "27")
    let mut ranked: Vec<usize> = (0..n).collect();
    ranked.sort_by_key(|&i| std::cmp::Reverse(depth[i]));
    println!(
        "the longest flights: {}",
        ranked
            .iter()
            .take(4)
            .map(|&i| format!("c{} ({} hops)", i, depth[i]))
            .collect::<Vec<_>>()
            .join(", ")
    );
    // the children lists
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..n {
        if i != goal {
            children[parent[i]].push(i);
        }
    }
    // the tidy layout: the post-order subtree widths
    let mut subtree: Vec<f64> = vec![0.0; n];
    fn compute_subtree(at: usize, children: &[Vec<usize>], subtree: &mut [f64]) -> f64 {
        let kids = &children[at];
        if kids.is_empty() {
            subtree[at] = 1.0;
        } else {
            let mut sum = 0.0;
            for &c in kids {
                sum += compute_subtree(c, children, subtree);
            }
            subtree[at] = sum;
        }
        subtree[at]
    }
    compute_subtree(goal, &children, &mut subtree);
    // the x = the in-order position (the recursive left-to-right walk)
    let mut xpos: Vec<f64> = vec![0.0; n];
    let mut cursor = 0.0f64;
    let mut stack = vec![(goal, false)];
    while let Some((at, done)) = stack.pop() {
        if done {
            let kids = &children[at];
            if kids.is_empty() {
                xpos[at] = cursor;
                cursor += 1.0;
            } else {
                let sum: f64 = kids.iter().map(|&c| subtree[c]).sum();
                let start = cursor - sum;
                let mut acc = 0.0f64;
                for &c in kids {
                    xpos[at] += subtree[c] * (start + acc + subtree[c] / 2.0) / subtree[at];
                    acc += subtree[c];
                }
            }
            continue;
        }
        stack.push((at, true));
        for &c in children[at].iter().rev() {
            stack.push((c, false));
        }
    }
    // the canvas: the root at the BOTTOM, the flights rising
    let width = 1400usize;
    let height = 900usize;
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
    let max_x = xpos.iter().cloned().fold(0.0f64, f64::max).max(1.0);
    let pos = |i: usize| -> (f64, f64) {
        let x = 80.0 + (width as f64 - 160.0) * xpos[i] / max_x;
        let y = (height - 100) as f64
            - (height as f64 - 200.0) * depth[i] as f64 / (max_depth + 1) as f64;
        (x, y)
    };
    // the edges: the parent tubes
    for i in 0..n {
        if i == goal {
            continue;
        }
        let (x1, y1) = pos(i);
        let (x2, y2) = pos(parent[i]);
        let steps = ((x2 - x1).hypot(y2 - y1) as usize).max(1);
        for s in 0..=steps {
            let f = s as f64 / steps as f64;
            let x = x1 + f * (x2 - x1);
            let y = y1 + f * (y2 - y1);
            put(x as i64, y as i64, [0x2c, 0x42, 0x6b], &mut rgb);
        }
    }
    // the nodes: the gold, the root cyan, the champions rose
    let champion_set: std::collections::BTreeSet<usize> = ranked.iter().take(2).cloned().collect();
    for i in 0..n {
        let (x, y) = pos(i);
        let (xi, yi) = (x as i64, y as i64);
        let r = if i == goal { 10 } else { 7 };
        let c = if i == goal {
            CYAN
        } else if champion_set.contains(&i) {
            ROSE
        } else {
            GOLD
        };
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    put(xi + dx, yi + dy, c, &mut rgb);
                }
            }
        }
        draw_text(
            &mut rgb,
            width,
            xi + r + 2,
            yi - 2,
            &format!("c{} d{}", i, depth[i]),
            if i == goal { CYAN } else { DIM },
        );
    }
    draw_text(
        &mut rgb,
        width,
        20,
        20,
        "the certified Collatz tree: every flight ends, c15 the proven 1 — the rose = the longest flights",
        DIM,
    );
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/descent_tree.png";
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
}
