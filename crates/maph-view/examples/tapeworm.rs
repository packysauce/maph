//! The tapeworm reading: the mask tape read two ways — as the 1-D cyclic
//! string (the scootch: shift the address string one cell, unbunched) and
//! as the bunched 16x16 torus (the roll: cyclic shift in (fa, fb)).
//! Question: which class relations live on the unbunched tape, which only
//! on the bunch? Plus the tight-set rank facts the DNA reading leans on:
//! the 34 masks span 33 (over Q and F2), the single circuit is
//! {c2, c7, c16, c22}, and as 0/1 functions c2 + c7 = c16 + c22
//! pointwise — the residual 64 vertices split 36/12/12/4.
//!
//! Everything here rides the crate's own const-generic bitmask:
//! `Pow2Mask<4>` (256 bits, `Words<4>: Pow2`), its const ops (`from_words`,
//! `test`, `popcount`, `apply`) and `orbit_masks::mask_eq`. The two shifts
//! are `apply` of const-built vertex permutations.
use maph::pow2_mask::Pow2Mask;
use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::orbit_masks::mask_eq;
use std::path::Path;

/// The 256-bit mask: W = 4 64-bit words, a power of two as `Pow2` requires.
type Tape = Pow2Mask<4>;
const N: usize = 256;
const W: usize = 4;
const SIDE: usize = 16;

/// The 1-D scootch as a vertex permutation: v ↦ (v + s) mod 256.
const fn scoot_perm(s: usize) -> [usize; N] {
    let mut g = [0usize; N];
    let mut v = 0usize;
    while v < N {
        g[v] = (v + s) % N;
        v += 1;
    }
    g
}

/// Reduce to 0..16 without `rem_euclid` (not const) or closures (not const-callable).
const fn mod16(x: i64) -> usize {
    let mut y = x;
    while y < 0 {
        y += SIDE as i64;
    }
    while y >= SIDE as i64 {
        y -= SIDE as i64;
    }
    y as usize
}

/// The bunched torus roll as a vertex permutation: (fa, fb) ↦ (fa+da, fb+db) mod 16.
const fn roll_perm(da: i64, db: i64) -> [usize; N] {
    let mut g = [0usize; N];
    let mut fa = 0usize;
    while fa < SIDE {
        let mut fb = 0usize;
        while fb < SIDE {
            g[fa * SIDE + fb] = mod16(fa as i64 + da) * SIDE + mod16(fb as i64 + db);
            fb += 1;
        }
        fa += 1;
    }
    g
}

const fn rot1d(m: Tape, s: usize) -> Tape {
    let g = scoot_perm(s);
    m.apply(&g)
}

const fn roll(m: Tape, da: i64, db: i64) -> Tape {
    let g = roll_perm(da, db);
    m.apply(&g)
}

/// The reading frame's alphabet: the 16-bit row words of the bunched
/// matrix (row fa = the fb string), and how many are distinct.
fn row_tier(m: &Tape) -> usize {
    let mut rows: Vec<u16> = Vec::with_capacity(SIDE);
    for fa in 0..SIDE {
        let mut w = 0u16;
        for fb in 0..SIDE {
            if m.test(fa * SIDE + fb) {
                w |= 1 << fb;
            }
        }
        rows.push(w);
    }
    rows.sort_unstable();
    rows.dedup();
    rows.len()
}

/// The GF(2) span: (rank, the dependency subsets as class-index bitmasks).
/// Basis rows are keyed by their leading bit, so reduction strictly lowers
/// the leading bit and terminates.
fn gf2_span(vs: &[Tape]) -> (usize, Vec<u64>) {
    let mut pivot_at: Vec<Option<usize>> = vec![None; N];
    let mut basis: Vec<(Tape, u64)> = Vec::new();
    let mut deps = Vec::new();
    for (idx, v) in vs.iter().enumerate() {
        let mut w = *v;
        let mut c = 1u64 << idx;
        let mut is_dep = true;
        while let Some(p) = (0..N).rev().find(|&p| w.test(p)) {
            match pivot_at[p] {
                Some(k) => {
                    // xor by the union/intersect identity: a ^ b = (a | b) & !(a & b)
                    let or = w.union(&basis[k].0);
                    let and = w.intersect(&basis[k].0);
                    let mut out = Tape::zero();
                    for j in 0..W {
                        out.w[j] = or.w[j] & !and.w[j];
                    }
                    w = out;
                    c ^= basis[k].1;
                }
                None => {
                    pivot_at[p] = Some(basis.len());
                    basis.push((w, c));
                    is_dep = false;
                    break;
                }
            }
        }
        if is_dep {
            deps.push(c);
        }
    }
    (basis.len(), deps)
}

fn mod_pow(mut b: i128, mut e: i128, p: i128) -> i128 {
    let mut r = 1i128;
    b %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r
}

fn names(set: u64) -> String {
    (0..64)
        .filter(|i| (set >> i) & 1 == 1)
        .map(|i| format!("c{i}"))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_scen, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let v: Vec<Tape> = masks.iter().map(|m| Tape::from_words(m)).collect();
    let n = v.len();
    println!(
        "the checkpoint: {n} masks, {N}-bit tape each (Pow2Mask<{}>)",
        256 / 64
    );

    // ---- the reading frame: the bunched 16x16 matrix per class ----
    println!("\n== the bunched reading frame (16x16 row alphabet) ==");
    let mut tiers = vec![0usize; 20];
    for (ci, m) in v.iter().enumerate() {
        let t = row_tier(m);
        tiers[t] += 1;
        let p1 = (1..=N)
            .find(|&s| mask_eq(&rot1d(*m, s).w, &m.w))
            .unwrap_or(N);
        let stab = (0..16i64)
            .flat_map(|da| (0..16i64).map(move |db| (da, db)))
            .filter(|&(da, db)| mask_eq(&roll(*m, da, db).w, &m.w))
            .count();
        let lit = m.popcount();
        let half_tape = mask_eq(&rot1d(*m, 128).w, &m.w);
        let half_row = mask_eq(&rot1d(*m, 8).w, &m.w);
        println!(
            "  c{ci:<2} lit {lit:>3}  tier {t:>2}  1d-period {p1:>3}  torus-stab {stab:>3}  half-tape {half_tape}  half-row {half_row}"
        );
    }
    println!(
        "  the tier census: {:?}",
        (0..20)
            .filter(|&t| tiers[t] > 0)
            .map(|t| (t, tiers[t]))
            .collect::<Vec<_>>()
    );

    // ---- the tapeworm's two shift algebras: 1-D scootch vs torus roll ----
    println!("\n== shift relations between classes ==");
    let mut one_d_rels = 0usize;
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let shifts: Vec<usize> = (1..N)
                .filter(|&s| mask_eq(&rot1d(v[i], s).w, &v[j].w))
                .collect();
            if !shifts.is_empty() {
                one_d_rels += 1;
                println!("  1-D scootch: c{i} -> c{j} at shifts {shifts:?}");
            }
        }
    }
    println!("  (1-D shift class relations: {one_d_rels})");
    let mut roll_rels = 0usize;
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let rols: Vec<(i64, i64)> = (0..16i64)
                .flat_map(|da| (0..16i64).map(move |db| (da, db)))
                .filter(|&(da, db)| (da, db) != (0, 0) && mask_eq(&roll(v[i], da, db).w, &v[j].w))
                .collect();
            if !rols.is_empty() {
                roll_rels += 1;
                println!("  torus roll:  c{i} -> c{j} at {rols:?}");
            }
        }
    }
    println!("  (torus roll class relations: {roll_rels})");

    // ---- the rank facts ----
    println!("\n== the tight-set rank: Q and F2 ==");
    // the Q-rank is bracketed by a prime-field rank (a nonzero p-minor is a
    // nonzero integer minor) and the explicit integer dependency below:
    // c2 + c7 - c16 - c22 == 0 pointwise gives rank <= 33.
    for &p in &[1_000_000_007i128, 998_244_353i128] {
        let mut a: Vec<Vec<i128>> = v
            .iter()
            .map(|m| (0..N).map(|c| m.test(c) as i128).collect())
            .collect();
        let mut rank = 0usize;
        for col in 0..N {
            let piv = (rank..n).find(|&r| a[r][col] % p != 0);
            let Some(piv) = piv else { continue };
            a.swap(rank, piv);
            let pv = a[rank][col];
            let inv = mod_pow(pv % p, p - 2, p);
            for i in rank + 1..n {
                if a[i][col] % p != 0 {
                    let f = a[i][col] * inv % p;
                    for c in col..N {
                        a[i][c] = (a[i][c] - f * a[rank][c]) % p;
                    }
                }
            }
            rank += 1;
            if rank == n {
                break;
            }
        }
        println!("  rank mod {p}: {rank}/{n}");
    }
    let (grank, deps) = gf2_span(&v);
    println!("  F2-rank {grank}/{n};  F2 circuits {}", deps.len());
    for d in &deps {
        println!("  circuit: {}", names(*d));
    }

    // ---- the circuit as 0/1 functions: c2 + c7 == c16 + c22 pointwise ----
    if n > 22 {
        let (a, b, c, d) = (v[2], v[7], v[16], v[22]);
        let pointwise = (0..N).all(|k| {
            (c.test(k) as usize + d.test(k) as usize) == (a.test(k) as usize + b.test(k) as usize)
        });
        println!("\n== the circuit as functions ==\n  c2 + c7 == c16 + c22 pointwise: {pointwise}");
        // the six-cell census
        let mut census = std::collections::BTreeMap::new();
        for k in 0..N {
            *census
                .entry((
                    c.test(k) as u8,
                    d.test(k) as u8,
                    a.test(k) as u8,
                    b.test(k) as u8,
                ))
                .or_insert(0usize) += 1;
        }
        for (key, cnt) in census {
            println!("  c16,c22,c2,c7 = {key:?}: {cnt}");
        }
    }
}

// Compile-time receipts: the const permutation algebra and the const mask
// ops agree with hand arithmetic, checked by the compiler before any run.
const _: () = {
    // a scootch of the unit tape moves bit 0 to bit 7
    let m = Tape::bit(0);
    let moved = rot1d(m, 7);
    assert!(moved.test(7));
    assert!(moved.popcount() == 1);
    // a torus roll of the unit tape at (1, 0) moves (0,0) to (1,0) = bit 16
    let rolled = roll(Tape::bit(0), 1, 0);
    assert!(rolled.test(16));
    // roll by (0,1) wraps the fb edge: bit 15 -> bit 0
    let wrapped = roll(Tape::bit(15), 0, 1);
    assert!(wrapped.test(0));
    // union/intersect on the 256-bit mask
    let u = Tape::bit(3).union(&Tape::bit(200));
    assert!(u.popcount() == 2);
    assert!(u.intersect(&Tape::bit(3)).popcount() == 1);
};
