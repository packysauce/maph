//! The inductive search: is the catalog ONE operator's orbit? The
//! candidate family: T(m) = roll_a(m) XOR roll_b(m) — the walk (the
//! shift) with the one-bit bonk (the XOR of a second shift = the
//! feedback tap). The pure translation orbit is arithmetically
//! impossible (the orbit sizes divide 256; 34 = 2x17 does not); the
//! bonk frees the order. The search: all 256x256 (a, b) pairs, the
//! orbit from each class seed, checking whether it visits all 34
//! certified masks and closes at step 35 (the degenerate repeat).
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    // the masks as the 256-bit sets
    let to_set = |m: &[u64]| -> u256set {
        let mut s = [0u64; 4];
        s.copy_from_slice(m);
        s
    };
    type u256set = [u64; 4];
    // the roll by (da, db) on the (fa, fb) torus
    let roll = |m: &u256set, da: i64, db: i64| -> u256set {
        let mut out = [0u64; 4];
        for fa in 0..16usize {
            for fb in 0..16usize {
                let v = fa * 16 + fb;
                let lit = m
                    .get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false);
                if lit {
                    let fa2 = ((fa as i64 + da).rem_euclid(16)) as usize;
                    let fb2 = ((fb as i64 + db).rem_euclid(16)) as usize;
                    let v2 = fa2 * 16 + fb2;
                    out[v2 / 64] |= 1u64 << (v2 % 64);
                }
            }
        }
        out
    };
    let xor = |a: &u256set, b: &u256set| -> u256set {
        let mut o = [0u64; 4];
        for k in 0..4 {
            o[k] = a[k] ^ b[k];
        }
        o
    };
    let eq = |a: &u256set, b: &u256set| -> bool { a == b };
    // the certified set for the membership test
    let cert: Vec<u256set> = masks.iter().map(|m| to_set(m)).collect();
    let is_cert = |m: &u256set| -> bool { cert.iter().any(|c| eq(c, m)) };
    // the search: the seeds = all 34; the operators = the (a, b) pairs
    // over the 256 roll vectors (a from the 16 fa shifts x 16 fb, the
    // db too: the 256 torus translations)
    let shifts: Vec<(i64, i64)> = (0..16)
        .flat_map(|da| (0..16).map(move |db| (da as i64, db as i64)))
        .collect();
    let mut hits = 0usize;
    for &(da_a, db_a) in &shifts {
        for &(da_b, db_b) in &shifts {
            if (da_a, db_a) == (da_b, db_b) {
                continue;
            }
            // T(m) = roll_a(m) XOR roll_b(m); the orbit from each seed
            for seed in 0..34usize {
                let mut cur = to_set(&masks[seed]);
                let mut visited = vec![seed];
                let mut ok = true;
                for _step in 1..34 {
                    cur = xor(&roll(&cur, da_a, db_a), &roll(&cur, da_b, db_b));
                    // the membership: the next state must be a NEW
                    // certified mask
                    if !is_cert(&cur) {
                        ok = false;
                        break;
                    }
                    let idx = cert.iter().position(|c| eq(c, &cur)).unwrap();
                    if visited.contains(&idx) {
                        ok = false;
                        break;
                    }
                    visited.push(idx);
                }
                if !ok {
                    continue;
                }
                // the 35th step: the degenerate repeat (back to the seed)
                cur = xor(&roll(&cur, da_a, db_a), &roll(&cur, da_b, db_b));
                if is_cert(&cur) && eq(&cur, &cert[seed]) {
                    hits += 1;
                    println!(
                        "HIT: T = roll({},{}) XOR roll({},{}) walks all 34 from c{} and closes at 35",
                        da_a, db_a, da_b, db_b, seed
                    );
                }
            }
        }
    }
    println!(
        "searched {} operator-seed combos; the full-walk hits: {}",
        shifts.len() * shifts.len() * 34,
        hits
    );
}
