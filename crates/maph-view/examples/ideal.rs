//! The ideal check: is each class mask an ORDER IDEAL in the strategy
//! grid — corner-anchored, closed under the coordinate-wise decrease?
//! The "little top-left matrices" reading (the nested Ferrers boxes).
//! The down-set test: every lit cell implies all cells above-left lit.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    println!("== the order-ideal check (the corner-anchored staircase) ==");
    for (ci, mask) in masks.iter().enumerate() {
        let m: usize = mask.iter().map(|w| w.count_ones() as usize).sum();
        // the violations: a lit cell with an unlit cell above-left of it
        let mut violations = 0usize;
        for fa in 0..16 {
            for fb in 0..16 {
                let v = fa * 16 + fb;
                let lit = mask
                    .get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false);
                if !lit {
                    continue;
                }
                // the ancestors: (fa' <= fa, fb' <= fb), not both equal
                for a in 0..=fa {
                    for b in 0..=fb {
                        if a == fa && b == fb {
                            continue;
                        }
                        let u = a * 16 + b;
                        let lit_u = mask
                            .get(u / 64)
                            .map(|w| (w >> (u % 64)) & 1 == 1)
                            .unwrap_or(false);
                        if !lit_u {
                            violations += 1;
                        }
                    }
                }
            }
        }
        let ideal = violations == 0;
        println!(
            "c{} (m = {}): {} ({} violations)",
            ci,
            m,
            if ideal {
                "IDEAL — the staircase"
            } else {
                "not an ideal"
            },
            violations
        );
    }
}
