//! The roll census: which class pairs are related by a pure torus roll?
//! The eye caught c18 = c17 shifted one cell; the arithmetic verifies
//! it and sweeps all 34x34 pairs over the four roll directions. A
//! zero-distance pair = the same mask at a different phase — the roll
//! is the class separation's mechanism, or the canonicalization's
//! phase choice made visible.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    // the bit at (fa, fb): v = fa * 16 + fb
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * 16 + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };
    // the rolls: the fa+da mod 16 (the column roll), the fb+db mod 16
    let roll_dist = |ci: usize, cj: usize, da: i64, db: i64| -> usize {
        let mut d = 0usize;
        for fa in 0..16usize {
            for fb in 0..16usize {
                let fa2 = ((fa as i64 + da).rem_euclid(16)) as usize;
                let fb2 = ((fb as i64 + db).rem_euclid(16)) as usize;
                if at(&masks[ci], fa, fb) != at(&masks[cj], fa2, fb2) {
                    d += 1;
                }
            }
        }
        d
    };
    // the c17 -> c18 verification, all four directions
    for (da, db, name) in [
        (1i64, 0i64, "fa+1"),
        (-1, 0, "fa-1"),
        (0, 1, "fb+1"),
        (0, -1, "fb-1"),
    ] {
        println!(
            "c17 vs c18 rolled by {}: distance {} (0 = exact)",
            name,
            roll_dist(17, 18, da, db)
        );
    }
    println!("(the raw distance c17 vs c18: {})", roll_dist(17, 18, 0, 0));
    // the delta's cells: where they disagree, and its edge structure
    let delta_cells: Vec<(usize, usize)> = (0..16usize)
        .flat_map(|fa| (0..16usize).map(move |fb| (fa, fb)))
        .filter(|&(fa, fb)| at(&masks[17], fa, fb) != at(&masks[18], fa, fb))
        .collect();
    println!("the delta's {} cells (fa, fb):", delta_cells.len());
    for &(fa, fb) in &delta_cells {
        print!(" ({},{})", fa, fb);
    }
    println!();
    // the edge test: is each delta cell adjacent (in the shift
    // direction) to a cell where the two agree? the partial-edge read:
    // the delta cells should form 1-thick stripes
    let ascii = |ci: usize| {
        for fa in 0..16usize {
            let mut row = String::new();
            for fb in 0..16usize {
                row.push(if at(&masks[ci], fa, fb) { '#' } else { '.' });
            }
            println!("  {}", row);
        }
    };
    println!("c17:");
    ascii(17);
    println!("c18:");
    ascii(18);
    println!("the delta (x = disagree):");
    for fa in 0..16usize {
        let mut row = String::new();
        for fb in 0..16usize {
            let d = at(&masks[17], fa, fb) != at(&masks[18], fa, fb);
            row.push(if d { 'x' } else { '.' });
        }
        println!("  {}", row);
    }
    println!();
    // the census: every pair, every roll in +-1 in fa and fb
    println!("== the roll-mate census (distance 0 pairs) ==");
    let mut found = 0usize;
    for ci in 0..34usize {
        for cj in (ci + 1)..34usize {
            for (da, db) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                if roll_dist(ci, cj, da, db) == 0 {
                    found += 1;
                    println!("c{} = c{} rolled by ({}, {})", ci, cj, da, db);
                }
            }
        }
    }
    println!("(the exact roll-mates: {})", found);
    // the near-misses: the pairs within distance 8 (the almost-rolls)
    println!();
    println!("== the near-roll pairs (distance 1..=8) ==");
    for ci in 0..34usize {
        for cj in (ci + 1)..34usize {
            for (da, db) in [(1i64, 0i64), (0, 1)] {
                let d = roll_dist(ci, cj, da, db);
                if d > 0 && d <= 8 {
                    println!(
                        "c{} vs c{} rolled by ({}, {}): distance {}",
                        ci, cj, da, db, d
                    );
                }
            }
        }
    }
}
