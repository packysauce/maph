//! The intermediate-size law's curve runner — the court's data source.
//!
//! For one scenario, the live set's sign-split size at every cut of the
//! NS solve (the prefix-DD trick: the live set entering cut j is the
//! prefix system's ray set), printed with the per-cut step — the raw
//! material for the species fit. The mid-solve steps are the target:
//! the binary family's read −(4q − 2) = the x-form (x² q − x) at x = 2;
//! this runner supplies the x = 3 (trit) and x = 4 (quat) curves.
//!
//! usage: `cargo run --release -p maph --example size_curve -- 2,3,2,4 [max_cut]`

use maph::search::gale_dd::{HoloPolicy, gale_dual_dd_with_holo, ns_gale_constraints};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scen = args
        .get(1)
        .unwrap_or_else(|| panic!("usage: size_curve sa,oa,sb,ob [max_cut]"));
    let parts: Vec<usize> = scen
        .split(',')
        .map(|x| {
            x.parse()
                .unwrap_or_else(|e| panic!("scenario part `{x}`: {e}"))
        })
        .collect();
    assert_eq!(parts.len(), 4, "the scenario is sa,oa,sb,ob");
    let (sa, oa, sb, ob) = (parts[0], parts[1], parts[2], parts[3]);
    let max_cut: Option<usize> = args.get(2).and_then(|x| x.parse().ok());

    let (m, _k, rows) = ns_gale_constraints(sa, oa, sb, ob);
    let last = max_cut.unwrap_or(rows.len() - 1).min(rows.len() - 1);
    println!(
        "scenario ({sa},{oa},{sb},{ob}): m={m}, {} rows — the size curve",
        rows.len()
    );

    let mut prev: Option<usize> = None;
    for cut in 1..=last {
        let prefix: Vec<Vec<i128>> = rows[..cut].to_vec();
        let rays: Vec<Vec<i128>> = if prefix.is_empty() {
            (0..m)
                .map(|i| {
                    let mut r = vec![0i128; m];
                    r[i] = 1;
                    r
                })
                .collect()
        } else {
            match gale_dual_dd_with_holo(m, &prefix, 2_000_000, true, HoloPolicy::Off) {
                Ok(res) => res.rays,
                Err(e) => {
                    eprintln!("cut {cut}: the prefix DD failed: {e}");
                    break;
                }
            }
        };
        let row = &rows[cut];
        let (mut pos, mut neg) = (0usize, 0usize);
        for ray in &rays {
            let dot: i128 = row.iter().zip(ray.iter()).map(|(a, b)| a * b).sum();
            if dot > 0 {
                pos += 1;
            } else if dot < 0 {
                neg += 1;
            }
        }
        let live = pos + neg;
        let step = match prev {
            Some(p) => live as i64 - p as i64,
            None => 0,
        };
        println!("  cut {cut:>2}: pos+neg {live:>7}  step {step:>+6}");
        prev = Some(live);
    }
}
