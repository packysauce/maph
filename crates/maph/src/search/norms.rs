//! The cyclotomic norm court: the checkpoint rays decoded block by
//! block into their carrier's lattice points (Z[i] for the 4-outcome
//! side, Z[w] for the 3-outcome side), with the norm inventory, the
//! primitivity census, and the norm-3 impossibility certificate.
//!
//! The session's findings this module carries:
//! - The (2,4,2,4)'s 34 classes split at the norm ladder: the
//!   structured half sits at the levels {0, 1, 2} (the units and the
//!   zeta_8 level), the fragmentary half climbs 4, 5, 8, 9, 10, 13.
//! - Norm 3 is IMPOSSIBLE for Z[i] (3 is not a sum of two squares) —
//!   the shell model's falsifier, verified: zero norm-3 blocks.
//! - 20 of the 34 classes are PRIMITIVE-ONLY: every nonzero block a
//!   Gauss-irreducible point (gcd(a, b) = 1). The primitive-only set
//!   includes c27 (the purest: the levels {0, 1, 2, 5, 10} — every
//!   present level primitive, every absent one imprimitive).
//!
//! The API is generic over the scenario so the other checkpoints
//! (the trit worlds' Eisenstein reads) land on the same functions.
use maph::number::frac::Frac;

/// The Gaussian read of a (q-1)-coefficient block row: the IPv6
/// session's convention — (c1, c2, c3) -> (-c2, c1 - c3) for the
/// 4-outcome blocks. Returns (a, b) of a + bi.
pub const fn gauss_read3(c1: i128, c2: i128, c3: i128) -> (i128, i128) {
    (-c2, c1 - c3)
}

/// The Eisenstein read of a 2-coefficient block row: (c1, c2) ->
/// (-c2, c1 - c2) of a + bw.
pub const fn eisen_read2(c1: i128, c2: i128) -> (i128, i128) {
    (-c2, c1 - c2)
}

/// The Gaussian norm: a^2 + b^2.
pub const fn gnorm(a: i128, b: i128) -> i128 {
    a * a + b * b
}

/// The Eisenstein norm: a^2 - ab + b^2.
pub const fn enorm(a: i128, b: i128) -> i128 {
    a * a - a * b + b * b
}

/// The primitivity: gcd(a, b) == 1 (the zero block counts as
/// primitive-trivial; the caller filters it by the norm).
pub const fn is_primitive(a: i128, b: i128) -> bool {
    if a == 0 && b == 0 {
        return true;
    }
    // the const gcd
    let (mut x, mut y) = (a.abs(), b.abs());
    while y != 0 {
        let t = x % y;
        x = y;
        y = t;
    }
    x == 1
}

/// The block layout of a CG ray for (sa, oa, sb, ob): the entry counts.
/// The A marginals: sa * (oa - 1); the B: sb * (ob - 1); the joints:
/// sa * sb blocks of (oa - 1) * (ob - 1).
pub const fn cg_layout(sa: usize, oa: usize, sb: usize, ob: usize) -> (usize, usize, usize) {
    (sa * (oa - 1), sb * (ob - 1), sa * sb * (oa - 1) * (ob - 1))
}

/// The ray's block norms, Gaussian side: (the norm, the primitivity)
/// per block row, in the layout order (the A marginals, the B
/// marginals, the joint rows). The (4-outcome) read.
pub fn ray_gauss_norms(
    ray: &[i128],
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
) -> Vec<(i128, bool)> {
    let (a_marg, b_marg, _) = cg_layout(sa, oa, sb, ob);
    let mut out = Vec::new();
    let mut base = 0usize;
    for _s in 0..sa {
        let (a, b) = gauss_read3(ray[base], ray[base + 1], ray[base + 2]);
        out.push((gnorm(a, b), is_primitive(a, b)));
        base += oa - 1;
    }
    for _s in 0..sb {
        let (a, b) = gauss_read3(ray[base], ray[base + 1], ray[base + 2]);
        out.push((gnorm(a, b), is_primitive(a, b)));
        base += ob - 1;
    }
    let _ = a_marg + b_marg;
    // the joints: each block's (oa-1) rows of (ob-1) coefficients
    for _j in 0..(sa * sb) {
        for _r in 0..(oa - 1) {
            let (a, b) = gauss_read3(ray[base], ray[base + 1], ray[base + 2]);
            out.push((gnorm(a, b), is_primitive(a, b)));
            base += ob - 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_norm3_impossibility_is_finite_checked() {
        // 3 is not a sum of two squares: the exhaustive check over the
        // |a|, |b| <= 2 (any larger gives a norm > 3)
        for a in -2i128..=2 {
            for b in -2i128..=2 {
                assert!(gnorm(a, b) != 3, "a norm-3 point exists?!");
            }
        }
    }

    #[test]
    fn the_primitive_levels_match_the_c27_reading() {
        // the primitive norms under 11: {1, 2, 5, 10} — c27's levels
        // exactly; the imprimitive {4, 8, 9} absent there
        let mut primitive_norms = std::collections::BTreeSet::new();
        for a in -4i128..=4 {
            for b in -4i128..=4 {
                let n = gnorm(a, b);
                if n > 0 && n < 11 && is_primitive(a, b) {
                    primitive_norms.insert(n);
                }
            }
        }
        assert_eq!(
            primitive_norms,
            std::collections::BTreeSet::from([1, 2, 5, 10]),
            "the primitive norm ladder drifted"
        );
    }

    #[test]
    fn the_layout_widths_match_the_checkpoint() {
        // (2,4,2,4): the A 6, the B 6, the joints 36: the CG total 48;
        // the checkpoint's ray width 49 = 48 + the homogeneous tail
        let (a, b, j) = cg_layout(2, 4, 2, 4);
        assert_eq!((a, b, j), (6, 6, 36));
        assert_eq!(a + b + j + 1, 49);
    }

    #[test]
    fn the_eisenstein_read_matches_the_trit_units() {
        // the trit's unit law: the (2,3,2,3) classes' blocks decode to
        // the six Eisenstein units or zero — the session's measured law
        // spot-checked through the read: eisen2(1, 0) = (0, 1) = w,
        // norm 1
        let (a, b) = eisen_read2(1, 0);
        assert_eq!(enorm(a, b), 1);
    }
}
