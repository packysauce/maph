//! The polytope map's emitter: the whole-machine incidence matrix,
//! driven by the crate's own calculations. Every number on the page
//! is computed here from the banked checkpoint via maph's parser:
//! the funnel order (the Hamming layers to c15), the run counts, the
//! row vocabularies, the tiers, the popcounts, and the 34 masks as
//! hex. The page (playground/visual/polytope_map.html) renders the
//! big matrix — 34 class-rows x 256 vertex-columns — with the
//! click-through sub-matrices. Regenerate with:
//!   cargo run --release -p maph-view --example polytope_map
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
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
    let popcount = |m: &[u64]| -> usize { m.iter().map(|w| w.count_ones() as usize).sum() };
    let runs_of = |m: &[u64]| -> usize {
        let mut runs = 0usize;
        let mut prev = false;
        for v in 0..256usize {
            let lit = m
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            if lit && !prev {
                runs += 1;
            }
            prev = lit;
        }
        runs
    };
    let vocab_of = |m: &[u64]| -> usize {
        let mut rows: Vec<u16> = (0..16usize)
            .map(|fa| {
                let mut w = 0u16;
                for fb in 0..16usize {
                    let v = fa * 16 + fb;
                    if m.get(v / 64)
                        .map(|w| (w >> (v % 64)) & 1 == 1)
                        .unwrap_or(false)
                    {
                        w |= 1 << fb;
                    }
                }
                w
            })
            .collect();
        rows.sort();
        rows.dedup();
        rows.len()
    };

    // the funnel order
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&c| (ham(c, goal), runs_of(&masks[c]), c));

    let mut out = String::new();
    out.push_str("// GENERATED FILE — do not edit. Emitted by:\n");
    out.push_str("//   cargo run --release -p maph-view --example polytope_map\n");
    out.push_str("// from the banked checkpoint bell_2244_34classes.masks via maph's\n");
    out.push_str("// parse_checkpoint_file; the masks hex-decode to the certified\n");
    out.push_str("// class masks, the order is the funnel ladder to c15.\n");
    out.push_str("window.POLYTOPE_MAP = {\n");
    out.push_str(&format!("  scenario: [2, 4, 2, 4],\n"));
    out.push_str(&format!("  goal: {},\n", goal));
    out.push_str(&format!("  n: {},\n", n));
    out.push_str(&format!(
        "  order: [{}],\n",
        order
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str(&format!(
        "  dist: [{}],\n",
        order
            .iter()
            .map(|c| ham(*c, goal).to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str(&format!(
        "  runs: [{}],\n",
        order
            .iter()
            .map(|c| runs_of(&masks[*c]).to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str(&format!(
        "  vocab: [{}],\n",
        order
            .iter()
            .map(|c| vocab_of(&masks[*c]).to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str(&format!(
        "  pop: [{}],\n",
        order
            .iter()
            .map(|c| popcount(&masks[*c]).to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str("  masks: [\n");
    for c in &order {
        let m = &masks[*c];
        let mut hex = String::new();
        for w in m {
            hex.push_str(&format!("{:016x}", w));
        }
        out.push_str(&format!("    \"{}\",\n", hex));
    }
    out.push_str("  ],\n};\n");

    let path = Path::new(
        "/Users/packy/src/maph.worktrees/pivot-isa/playground/visual/polytope_map_data.js",
    );
    std::fs::write(path, out).expect("the write");
    println!("wrote {}", path.display());
}
