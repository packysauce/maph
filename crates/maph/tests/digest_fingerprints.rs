//! The tower catalogue probe (untracked, never committed): every class of
//! the binary-row tower q = 2..8, each emitting its exact vertex-value
//! function over the strategy torus — the DFT input for the class catalogue.
//! q = 3, 4, 8 come from the banked checkpoints; q = 2 is walked live.

use maph::search::gale_dd::{HoloPolicy, walk_classes};
use maph::search::integer_rows::dot_int;
use maph::search::pivot_isa::{Face, Rows};

fn verts_of(mask: &[u64]) -> Vec<usize> {
    let mut out = Vec::new();
    for (w, word) in mask.iter().enumerate() {
        for b in 0..64u64 {
            if (word >> b) & 1 == 1 {
                out.push(w * 64 + b as usize);
            }
        }
    }
    out
}

fn emit_scenario(
    scenarios: &mut Vec<serde_json::Value>,
    rows: &Rows,
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    rays: &[Vec<i128>],
) {
    let mut classes = Vec::new();
    for (ci, ray) in rays.iter().enumerate() {
        assert_eq!(ray.len(), rows.width(), "the ray fits the lift");
        let mut tight = 0usize;
        let mut vals: Vec<i64> = Vec::new();
        for v in 0..rows.count() {
            let s = dot_int(ray, rows.row(v));
            if s == 0 {
                tight += 1;
            }
            vals.push(s as i64);
        }
        classes.push(serde_json::json!({ "class": ci, "tight": tight, "f": vals }));
    }
    scenarios.push(serde_json::json!({
        "scenario": [sa, oa, sb, ob],
        "n": rows.count(),
        "width": rows.width(),
        "classes": classes,
    }));
}

fn parse_checkpoint(path: &str) -> (Vec<usize>, Vec<Vec<i128>>) {
    let text = std::fs::read_to_string(path).expect("the checkpoint reads");
    let lines: Vec<&str> = text.lines().collect();
    let scenario: Vec<usize> = lines[1]
        .strip_prefix("scenario ")
        .expect("the scenario header")
        .split_whitespace()
        .map(|t| t.parse().expect("a scenario int"))
        .collect();
    let out: usize = lines[2]
        .strip_prefix("out ")
        .expect("the out header")
        .parse()
        .expect("an out int");
    let rays: Vec<Vec<i128>> = lines
        .iter()
        .skip(3)
        .take(out)
        .map(|l| {
            l.split_whitespace()
                .map(|t| t.parse::<i128>().expect("a ray integer"))
                .collect()
        })
        .collect();
    (scenario, rays)
}

#[test]
fn the_tower_catalogue_emits() {
    let mut scenarios: Vec<serde_json::Value> = Vec::new();

    // q = 2: walked live, two classes, rays computed exactly
    {
        let rows = Rows::of_scenario(2, 2, 2, 2).expect("q=2 certifies");
        assert_eq!((rows.count(), rows.width()), (16, 9));
        let report = walk_classes(2, 2, 2, 2, 1_000, HoloPolicy::Auto, None).expect("the walk");
        let mut rays = Vec::new();
        for mk in &report.masks {
            let face = Face::certify(&rows, verts_of(mk)).expect("the class certifies");
            let (ray, _) = rows.facet_ray(face.verts()).expect("the ray computes");
            rays.push(ray);
        }
        emit_scenario(&mut scenarios, &rows, 2, 2, 2, 2, &rays);
    }

    // q = 3, 4, 8: the banked checkpoints (machine-local scratch;
    // absent off the authoring machine — the probe skips, the
    // laws.rs convention)
    for q in [3usize, 4, 8] {
        let path = format!("/Users/packy/haskell-playground/scratch/ckpt_test_222{q}.masks");
        let alt = format!("/Users/packy/haskell-playground/scratch/bell_222{q}_recheck.masks");
        let (scenario, rays) = if std::path::Path::new(&path).exists() {
            parse_checkpoint(&path)
        } else if std::path::Path::new(&alt).exists() {
            parse_checkpoint(&alt)
        } else {
            eprintln!("skipped q={q}: no banked checkpoint on this machine");
            continue;
        };
        assert_eq!(scenario, vec![2, 2, 2, q], "the header is the authority");
        let rows = Rows::of_scenario(2, 2, 2, q).expect("the scenario certifies");
        emit_scenario(&mut scenarios, &rows, 2, 2, 2, q, &rays);
    }

    println!(
        "===TOWER_FP===\n{}\n===END===",
        serde_json::to_string_pretty(&scenarios).expect("serialises")
    );
}
