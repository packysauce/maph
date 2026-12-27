//! The physarum state graph: the 34 certified states, the nearest-
//! neighbor tubes, and the slime mold's demand push with the noble gas
//! (c15) as the goal — the census's recurring thread as the food
//! source. The conductance is the inverse delta (the shorter
//! instruction = the fatter tube); the tubes that carry flux thicken,
//! the ones that starve die. The render: the nodes on the census
//! circle, the living tubes at their measured widths.
use maph::search::gale_dd::parse_checkpoint_file;
use maph::structure::flow::{DEMAND, Flow, ride};

const VOID: [u8; 3] = [0x04, 0x07, 0x0e];
const INK: [u8; 3] = [0xff, 0xff, 0xff];
const GOLD: [u8; 3] = [0xff, 0xd4, 0x79];
const CYAN: [u8; 3] = [0x62, 0xe3, 0xff];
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

// the Flow node: the state's nearest-neighbor tubes
struct StateNode {
    idx: usize,
    needs: Vec<usize>,
    conduct: Vec<u32>,
    sinks: Vec<usize>, // the rim states: the demand's termini
}

impl Flow for StateNode {
    fn needs(&self) -> &[usize] {
        &self.needs
    }
    fn absorbs(&self) -> bool {
        self.idx == 15 // the noble gas eats: the demand's terminus
    }
    fn conductance(&self, at: usize) -> u32 {
        self.conduct[at]
    }
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    let ham = |i: usize, j: usize| -> usize {
        masks[i]
            .iter()
            .zip(masks[j].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };
    // the k nearest DOWNHILL tubes: the neighbors strictly closer to
    // the goal — the gradient makes the graph a DAG by construction;
    // the states with no downhill neighbor are the local minima: the
    // basins where the demand dies (the physarum's natural sinks)
    let k = 4usize;
    let goal = 15usize; // the noble gas: the demand's source
    let goal_dist = |i: usize| -> usize { ham(i, goal) };
    let mut sinks: Vec<usize> = Vec::new();
    let mut nodes: Vec<StateNode> = Vec::new();
    for i in 0..n {
        let mut downhill: Vec<usize> = (0..n)
            .filter(|&j| j != i && goal_dist(j) < goal_dist(i))
            .collect();
        downhill.sort_by_key(|&j| ham(i, j));
        if downhill.is_empty() {
            sinks.push(i); // the basin: no way down
        }
        let needs: Vec<usize> = downhill.iter().take(k).cloned().collect();
        let conduct: Vec<u32> = needs
            .iter()
            .map(|&j| (1 + 96 / ham(i, j).max(1)) as u32)
            .collect();
        nodes.push(StateNode {
            idx: i,
            needs,
            conduct,
            sinks: sinks.clone(),
        });
    }
    println!("the basins (the local minima from c15): {:?}", sinks);
    // the physarum convergence: the demand originates at EACH state
    // (one unit each) and flows DOWNHILL into c15, which absorbs. One
    // ride per source on the gradient DAG, the per-tube flux summed.
    let mut tube_loads: std::collections::HashMap<(usize, usize), u64> = Default::default();
    let per_source = DEMAND / (n as u64 - 1);
    for src in 0..n {
        if src == goal {
            continue;
        }
        let node_loads = ride(&nodes, src, per_source);
        for node in &nodes {
            let arriving = node_loads[node.idx];
            if arriving == 0 || node.absorbs() {
                continue;
            }
            let total: u64 = node.conduct.iter().map(|&c| c as u64).sum();
            let mut remaining = arriving;
            let mut best_at = 0usize;
            let mut best_share = 0u64;
            let start = tube_loads.len();
            for (at, &need) in node.needs.iter().enumerate() {
                let share = arriving * node.conduct[at] as u64 / total;
                if share > best_share {
                    best_share = share;
                    best_at = at;
                }
                *tube_loads.entry((node.idx, need)).or_insert(0) += share;
                remaining -= share;
            }
            // the remainder to the heaviest tube
            let key = (node.idx, node.needs[best_at]);
            *tube_loads.entry(key).or_insert(0) += remaining;
        }
    }
    let tube_loads: Vec<(usize, usize, u64)> = tube_loads
        .into_iter()
        .map(|((i, j), l)| (i, j, l))
        .collect();
    let max_load = tube_loads.iter().map(|&(_, _, l)| l).max().unwrap_or(1);
    // the force-directed layout: the tubes are springs whose strength
    // is their flux (the physarum's own adaptation — the carrying tubes
    // pull their endpoints together), the nodes repel, the machine
    // organizes itself. The circle is only the seed.
    let side = 1100usize;
    let cx = (side / 2) as f64;
    let cy = (side / 2) as f64;
    let radius = 460.0f64;
    let pos_seed = |i: usize| -> (f64, f64) {
        let th = 2.0 * std::f64::consts::PI * i as f64 / n as f64 - std::f64::consts::PI / 2.0;
        (cx + radius * th.cos(), cy + radius * th.sin())
    };
    let mut pos_xy: Vec<(f64, f64)> = (0..n).map(pos_seed).collect();
    let living: Vec<(usize, usize, f64)> = tube_loads
        .iter()
        .filter(|&&(_, _, l)| l > 0)
        .map(|&(i, j, l)| (i, j, l as f64 / max_load as f64))
        .collect();
    let rest = 120.0f64; // the tube's rest length
    let mut temp = 60.0f64;
    for _iter in 0..600 {
        let mut fx = vec![0.0f64; n];
        let mut fy = vec![0.0f64; n];
        // the springs: the living tubes pull, the strength = the flux
        for &(i, j, w) in &living {
            let (x1, y1) = pos_xy[i];
            let (x2, y2) = pos_xy[j];
            let (dx, dy) = (x2 - x1, y2 - y1);
            let d = (dx.hypot(dy)).max(1.0);
            let f = w * (d - rest) / d * 0.08;
            fx[i] += f * dx;
            fy[i] += f * dy;
            fx[j] -= f * dx;
            fy[j] -= f * dy;
        }
        // the repulsion: every pair pushes apart
        for i in 0..n {
            for j in (i + 1)..n {
                let (x1, y1) = pos_xy[i];
                let (x2, y2) = pos_xy[j];
                let (dx, dy) = (x1 - x2, y1 - y2);
                let d2 = (dx * dx + dy * dy).max(25.0);
                let d = d2.sqrt();
                let f = 24000.0 / d2;
                fx[i] += f * dx / d;
                fy[i] += f * dy / d;
                fx[j] -= f * dx / d;
                fy[j] -= f * dy / d;
            }
        }
        // the centering pull + the cooled step
        for i in 0..n {
            fx[i] += (cx - pos_xy[i].0) * 0.002;
            fy[i] += (cy - pos_xy[i].1) * 0.002;
            let step = (fx[i].hypot(fy[i])).min(temp);
            let d = (fx[i].hypot(fy[i])).max(1e-9);
            pos_xy[i].0 += fx[i] / d * step;
            pos_xy[i].1 += fy[i] / d * step;
        }
        temp *= 0.99;
    }
    let mut rgb = vec![0u8; side * side * 3];
    for px in rgb.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    let put = |x: i64, y: i64, c: [u8; 3], img: &mut [u8]| {
        if x >= 0 && y >= 0 && (x as usize) < side && (y as usize) < side {
            let i = (y as usize * side + x as usize) * 3;
            img[i..i + 3].copy_from_slice(&c);
        }
    };
    let pos = |i: usize| -> (f64, f64) { pos_xy[i] };
    // the tubes: the widths ∝ the sqrt of the load
    for &(i, j, load) in &tube_loads {
        if load == 0 {
            continue; // the starved tube dies
        }
        let (x1, y1) = pos(i);
        let (x2, y2) = pos(j);
        let thickness = 1.0 + 5.0 * (load as f64 / max_load as f64).sqrt();
        // the line walk
        let steps = ((x2 - x1).hypot(y2 - y1) as usize).max(1);
        for s in 0..=steps {
            let f = s as f64 / steps as f64;
            let x = x1 + f * (x2 - x1);
            let y = y1 + f * (y2 - y1);
            let half = (thickness / 2.0) as i64;
            for dy in -half..=half {
                for dx in -half..=half {
                    put(x as i64 + dx, y as i64 + dy, [0x2c, 0x42, 0x6b], &mut rgb);
                }
            }
        }
    }
    // the nodes: the gold dots, the goal highlighted cyan, the labels
    for i in 0..n {
        let (x, y) = pos(i);
        let (xi, yi) = (x as i64, y as i64);
        let r = if i == goal { 10 } else { 6 };
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    put(
                        xi + dx,
                        yi + dy,
                        if i == goal { CYAN } else { GOLD },
                        &mut rgb,
                    );
                }
            }
        }
        draw_text(
            &mut rgb,
            side,
            xi + r + 2,
            yi - 2,
            &format!("c{}", i),
            if i == goal { CYAN } else { DIM },
        );
    }
    draw_text(
        &mut rgb,
        side,
        20,
        20,
        "the physarum state graph: the demand at c15, the tubes that carried",
        DIM,
    );
    let path = "/Users/packy/.hermes/profiles/haskell/cache/scratch/physarum_graph.png";
    // ---- the layered (Sugiyama) render: the y = the hop-depth from
    // c15 on the living tubes, the x = the barycenter-ordered — the
    // crossings minimized, the hierarchy vertical, the oddballs loud
    let side2 = 1100usize;
    let mut rgb2 = vec![0u8; side2 * side2 * 3];
    for px in rgb2.chunks_mut(3) {
        px.copy_from_slice(&VOID);
    }
    // the BFS depth from c15 on the living tubes (the undirected)
    let mut depth: Vec<i64> = vec![-1; n];
    depth[goal] = 0;
    let mut frontier = vec![goal];
    while !frontier.is_empty() {
        let mut next_f = Vec::new();
        for &u in &frontier {
            for &(i, j, _) in &tube_loads {
                if i == u || j == u {
                    let v = if i == u { j } else { i };
                    if depth[v] < 0 {
                        depth[v] = depth[u] + 1;
                        next_f.push(v);
                    }
                }
            }
        }
        frontier = next_f;
    }
    let max_depth = depth.iter().cloned().max().unwrap_or(0);
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); (max_depth + 1) as usize];
    for i in 0..n {
        let d = if depth[i] < 0 {
            max_depth + 1
        } else {
            depth[i]
        };
        layers[d as usize].push(i);
    }
    let nl = layers.len();
    // the barycenter ordering: 8 sweeps over the layers
    let mut order: Vec<f64> = (0..n).map(|i| i as f64).collect();
    for _sweep in 0..8 {
        for d in 1..nl {
            let mut keyed: Vec<(f64, usize)> = layers[d]
                .iter()
                .map(|&i| {
                    let bs: Vec<f64> = tube_loads
                        .iter()
                        .filter(|&&(a, b, l)| l > 0 && (a == i || b == i))
                        .map(|&(a, b, _)| if a == i { order[b] } else { order[a] })
                        .collect();
                    let mean = if bs.is_empty() {
                        order[i]
                    } else {
                        bs.iter().sum::<f64>() / bs.len() as f64
                    };
                    (mean, i)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for (rank, &(_, i)) in keyed.iter().enumerate() {
                order[i] = rank as f64;
            }
            layers[d] = keyed.iter().map(|&(_, i)| i).collect();
        }
        for d in (0..nl.saturating_sub(1)).rev() {
            let mut keyed: Vec<(f64, usize)> = layers[d]
                .iter()
                .map(|&i| {
                    let bs: Vec<f64> = tube_loads
                        .iter()
                        .filter(|&&(a, b, l)| l > 0 && (a == i || b == i))
                        .map(|&(a, b, _)| if a == i { order[b] } else { order[a] })
                        .collect();
                    let mean = if bs.is_empty() {
                        order[i]
                    } else {
                        bs.iter().sum::<f64>() / bs.len() as f64
                    };
                    (mean, i)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for (rank, &(_, i)) in keyed.iter().enumerate() {
                order[i] = rank as f64;
            }
            layers[d] = keyed.iter().map(|&(_, i)| i).collect();
        }
    }
    // the positions: the y = the layer (the flow falls down), the x = the order
    let pos2 = |i: usize| -> (f64, f64) {
        let d = if depth[i] < 0 {
            max_depth + 1
        } else {
            depth[i]
        };
        let li = layers[d as usize].iter().position(|&x| x == i).unwrap_or(0);
        let lw = layers[d as usize].len().max(1);
        let x = 90.0 + (side2 as f64 - 180.0) * (li as f64 + 0.5) / lw as f64;
        let y = (side2 - 120) as f64 - (side2 as f64 - 240.0) * d as f64 / nl as f64;
        (x, y)
    };
    let put2 = |x: i64, y: i64, c: [u8; 3], img: &mut [u8]| {
        if x >= 0 && y >= 0 && (x as usize) < side2 && (y as usize) < side2 {
            let i = (y as usize * side2 + x as usize) * 3;
            img[i..i + 3].copy_from_slice(&c);
        }
    };
    for &(i, j, load) in &tube_loads {
        if load == 0 {
            continue;
        }
        let (x1, y1) = pos2(i);
        let (x2, y2) = pos2(j);
        let thickness = 1.0 + 5.0 * (load as f64 / max_load as f64).sqrt();
        let steps = ((x2 - x1).hypot(y2 - y1) as usize).max(1);
        for s in 0..=steps {
            let f = s as f64 / steps as f64;
            let x = x1 + f * (x2 - x1);
            let y = y1 + f * (y2 - y1);
            let half = (thickness / 2.0) as i64;
            for dy in -half..=half {
                for dx in -half..=half {
                    put2(x as i64 + dx, y as i64 + dy, [0x2c, 0x42, 0x6b], &mut rgb2);
                }
            }
        }
    }
    for i in 0..n {
        let (x, y) = pos2(i);
        let (xi, yi) = (x as i64, y as i64);
        let r = if i == goal { 10 } else { 6 };
        let c = if i == 27 {
            [0xff, 0x8b, 0xa5]
        } else if i == goal {
            CYAN
        } else {
            GOLD
        };
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    put2(xi + dx, yi + dy, c, &mut rgb2);
                }
            }
        }
        draw_text(
            &mut rgb2,
            side2,
            xi + r + 2,
            yi - 2,
            &format!("c{}", i),
            if i == 27 { [0xff, 0x8b, 0xa5] } else { DIM },
        );
    }
    draw_text(
        &mut rgb2,
        side2,
        20,
        20,
        "the layered physarum: the y = the hop-depth from c15, the crossings barycenter-minimized, c27 the rose",
        DIM,
    );
    let path2 = "/Users/packy/.hermes/profiles/haskell/cache/scratch/physarum_layers.png";
    let file2 = std::fs::File::create(path2).expect("the file");
    let mut bw2 = std::io::BufWriter::new(file2);
    let mut enc2 = png::Encoder::new(&mut bw2, side2 as u32, side2 as u32);
    enc2.set_color(png::ColorType::Rgb);
    enc2.set_depth(png::BitDepth::Eight);
    let mut w2 = enc2.write_header().expect("the header");
    w2.write_image_data(&rgb2).expect("the data");
    drop(w2);
    bw2.flush().expect("the flush");
    println!("wrote {path2}");
    let file = std::fs::File::create(path).expect("the file");
    let mut bw = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut bw, side as u32, side as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header");
    writer.write_image_data(&rgb).expect("the data");
    use std::io::Write;
    drop(writer);
    bw.flush().expect("the flush");
    println!("wrote {path}");
    // the census: the top tubes
    let mut top = tube_loads.clone();
    top.sort_by_key(|&(_, _, l)| std::cmp::Reverse(l));
    println!("== the top tubes ==");
    for (i, j, l) in top.iter().take(10) {
        println!("  c{} -> c{}: load {}", i, j, l);
    }
    let alive = tube_loads.iter().filter(|&&(_, _, l)| l > 0).count();
    println!("(the living tubes: {} of {} laid)", alive, tube_loads.len());
}
