//! The Bell machine as a type: `Bell<SA, OA, SB, OB>` — the scenario as
//! const generics, the measured laws as associated consts, and the
//! orbit-canonical machinery as methods. The P-side of the narrow P/NP
//! boundary, compiled.
//!
//! The shape contract is the root-bug lesson built into the type: the
//! vertices are the **deterministic strategies** — `N = OA^SA · OB^SB`
//! (Alice's functions over Bob's) — NOT the entry count
//! `SA·SB·OA·OB`. Spike 004 died for a full evening because a
//! generator table sized by the entry count was indexed by strategy
//! ids; here the two are distinct consts and the generators are
//! injectivity-checked at construction.
//!
//! The binary family's laws live on the binary shape only —
//! `impl<const OB> Bell<2, 2, 2, OB>` — which is exactly the measured
//! domain. The wider alphabets' laws are pending their courts (the
//! Eisenstein f-ladder, the c-selection rule, the strata theory) and
//! stay measured tables until then.

use std::collections::{HashMap, HashSet};

const FX_SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

const fn pow(base: usize, exp: usize) -> usize {
    let mut acc = 1;
    let mut i = 0;
    while i < exp {
        acc *= base;
        i += 1;
    }
    acc
}

/// The scenario machine. Construct with [`Bell::new`], which builds and
/// verifies the strategy-space action (the generator tables are checked
/// injective — a non-permutation action is unrepresentable).
pub struct Bell<const SA: usize, const OA: usize, const SB: usize, const OB: usize> {
    /// the strategy count — the mask width, the generator table size
    pub n: usize,
    /// Bob's strategy space (the packing base for Alice's digits)
    pub fibres_b: usize,
    gens: Vec<Vec<usize>>,
}

impl<const SA: usize, const OA: usize, const SB: usize, const OB: usize> Bell<SA, OA, SB, OB> {
    /// Alice's strategy count: functions SA -> OA
    pub const ALICE_STRATEGIES: usize = pow(OA, SA);
    /// Bob's strategy count: functions SB -> OB
    pub const BOB_STRATEGIES: usize = pow(OB, SB);
    /// the vertex count: every deterministic strategy pair
    pub const N: usize = Self::ALICE_STRATEGIES * Self::BOB_STRATEGIES;
    /// the affine dimension of the local polytope (the corank law's engine)
    pub const AFFINE_DIM: usize = SA * SB * (OA - 1) * (OB - 1) + SA * (OA - 1) + SB * (OB - 1);

    /// decode a vertex into (Alice's strategy, Bob's strategy) — each a
    /// packed digit tuple, Alice's digits base OA (little-endian over her
    /// settings), Bob's base OB
    pub const fn digits(v: usize) -> (usize, usize) {
        (v / Self::BOB_STRATEGIES, v % Self::BOB_STRATEGIES)
    }

    fn digit_at(f: usize, base: usize, setting: usize) -> usize {
        (f / pow(base, setting)) % base
    }

    fn with_digit(f: usize, base: usize, setting: usize, val: usize) -> usize {
        let scale = pow(base, setting);
        let old = (f / scale) % base;
        if val >= old {
            f + (val - old) * scale
        } else {
            f - (old - val) * scale
        }
    }

    /// build the machine: the fibre group's generators on the strategy
    /// space — Bob's adjacent outcome transpositions per setting, the
    /// adjacent setting transpositions, and Alice's ditto. For
    /// (2,2,2,q) this is exactly the 18-generator set the walks and the
    /// orbit-canonical courts measured.
    pub fn new() -> Self {
        assert!(
            SA >= 2 && OA >= 2 && SB >= 2 && OB >= 2,
            "the machine needs room to relabel"
        );
        let n = Self::N;
        let mut gens: Vec<Vec<usize>> = Vec::new();
        // Bob's adjacent outcome transpositions, per setting
        for s in 0..SB {
            for o in 0..OB - 1 {
                let mut g = vec![0usize; n];
                for v in 0..n {
                    let (fa, fb) = Self::digits(v);
                    let cur = Self::digit_at(fb, OB, s);
                    let nxt = if cur == o {
                        o + 1
                    } else if cur == o + 1 {
                        o
                    } else {
                        cur
                    };
                    g[v] = Self::with_digit(fb, OB, s, nxt) + fa * Self::BOB_STRATEGIES;
                }
                gens.push(g);
            }
        }
        // the adjacent setting transpositions (Bob)
        for s in 0..SB - 1 {
            let mut g = vec![0usize; n];
            for v in 0..n {
                let (fa, fb) = Self::digits(v);
                let d0 = Self::digit_at(fb, OB, s);
                let d1 = Self::digit_at(fb, OB, s + 1);
                let swapped = Self::with_digit(Self::with_digit(fb, OB, s, d1), OB, s + 1, d0);
                g[v] = swapped + fa * Self::BOB_STRATEGIES;
            }
            gens.push(g);
        }
        // Alice's adjacent outcome transpositions, per setting
        for s in 0..SA {
            for o in 0..OA - 1 {
                let mut g = vec![0usize; n];
                for v in 0..n {
                    let (fa, fb) = Self::digits(v);
                    let cur = Self::digit_at(fa, OA, s);
                    let nxt = if cur == o {
                        o + 1
                    } else if cur == o + 1 {
                        o
                    } else {
                        cur
                    };
                    g[v] = Self::with_digit(fa, OA, s, nxt) * Self::BOB_STRATEGIES + fb;
                }
                gens.push(g);
            }
        }
        // the adjacent setting transpositions (Alice)
        for s in 0..SA - 1 {
            let mut g = vec![0usize; n];
            for v in 0..n {
                let (fa, fb) = Self::digits(v);
                let d0 = Self::digit_at(fa, OA, s);
                let d1 = Self::digit_at(fa, OA, s + 1);
                let swapped = Self::with_digit(Self::with_digit(fa, OA, s, d1), OA, s + 1, d0);
                g[v] = swapped * Self::BOB_STRATEGIES + fb;
            }
            gens.push(g);
        }
        // THE GUARD: every generator must be a permutation. The root bug
        // of spike 004 was a non-injective action; here it is
        // unrepresentable — construction panics on any collision.
        for (gi, g) in gens.iter().enumerate() {
            let mut sorted = g.clone();
            sorted.sort_unstable();
            let dup = sorted.windows(2).any(|w| w[0] == w[1]);
            assert!(
                !dup,
                "generator {gi} is not injective — the action bug, caught"
            );
        }
        Bell {
            n,
            fibres_b: Self::BOB_STRATEGIES,
            gens,
        }
    }

    /// the bit-testing layer: apply a generator to a support mask (the
    /// words may be wider than N — the DD's pow2 padding — but only
    /// bits < N are ever set, so the tables are never indexed past N)
    pub fn apply(&self, mask: &[u64], g: &[usize]) -> Vec<u64> {
        let words = mask.len();
        let mut out = vec![0u64; words];
        for (wi, &word) in mask.iter().enumerate() {
            let mut w = word;
            while w != 0 {
                let bit = w.trailing_zeros();
                w &= w - 1;
                let v = (wi << 6) + bit as usize;
                let u = g[v];
                out[u >> 6] |= 1u64 << (u & 63);
            }
        }
        out
    }

    pub fn digest(mask: &[u64]) -> u64 {
        let mut h: u64 = 0;
        for &w in mask {
            h = (h.rotate_left(5) ^ w).wrapping_mul(FX_SEED);
        }
        h
    }

    /// the generators (public read access — the tests pin the action's
    /// properties; the construction already asserts injectivity)
    pub fn generators(&self) -> &[Vec<usize>] {
        &self.gens
    }

    /// the orbit of a mask under the action (the whole set, BFS to
    /// closure)
    pub fn orbit_of(&self, mask: &[u64]) -> Vec<Vec<u64>> {
        let mut seen: HashSet<u64> = HashSet::with_capacity(4096);
        let mut orbit: Vec<Vec<u64>> = Vec::with_capacity(4096);
        let mut frontier: Vec<Vec<u64>> = vec![mask.to_vec()];
        seen.insert(Self::digest(mask));
        while let Some(cur) = frontier.pop() {
            for g in &self.gens {
                let nxt = self.apply(&cur, g);
                let d = Self::digest(&nxt);
                if seen.insert(d) {
                    orbit.push(nxt.clone());
                    frontier.push(nxt);
                }
            }
        }
        orbit
    }

    /// the class sweep: the memoized orbit-canonical grouping over a
    /// dumped mask set — every orbit walked exactly once, every member
    /// mapped thereafter. This is the grouping engine that replaced
    /// grid_group at the widths where the permutation lists bail
    /// ((2,2,2,9): 520,272 masks, 11 classes, 2.6s). Returns the class
    /// buckets as (canonical digest, size), largest first.
    pub fn classes_from_masks(&self, masks: &[Vec<u64>]) -> Vec<(u64, usize)> {
        let mut memo: HashMap<u64, u64> = HashMap::with_capacity(1 << 20);
        let mut buckets: HashMap<u64, usize> = HashMap::new();
        for m in masks {
            let d = Self::digest(m);
            if let Some(&can) = memo.get(&d) {
                *buckets.entry(can).or_insert(0) += 1;
                continue;
            }
            let mut members: Vec<Vec<u64>> = Vec::with_capacity(4096);
            let mut seen: HashSet<u64> = HashSet::with_capacity(4096);
            let mut frontier: Vec<Vec<u64>> = vec![m.clone()];
            seen.insert(d);
            while let Some(cur) = frontier.pop() {
                for g in &self.gens {
                    let nxt = self.apply(&cur, g);
                    let nd = Self::digest(&nxt);
                    if seen.insert(nd) {
                        members.push(nxt.clone());
                        frontier.push(nxt);
                    }
                }
            }
            members.push(m.clone());
            let mut best: &Vec<u64> = &members[0];
            for member in &members {
                if member < best {
                    best = member;
                }
            }
            let best_d = Self::digest(best);
            for member in &members {
                memo.insert(Self::digest(member), best_d);
            }
            *buckets.entry(best_d).or_insert(0) += 1;
        }
        let mut list: Vec<(u64, usize)> = buckets.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1));
        list
    }
}

impl Default for Bell<2, 2, 2, 8> {
    fn default() -> Self {
        Self::new()
    }
}

/// The binary family's measured laws — on the binary shape only, which
/// is exactly the measured domain (the wider alphabets' laws are
/// pending their courts and stay measured tables).
impl<const OB: usize> Bell<2, 2, 2, OB>
where
    Bell<2, 2, 2, OB>: Sized,
{
    /// q — the width of the varying outcome digit
    pub const Q: usize = OB;

    /// the class count: the nesting accumulator,
    /// classes(q) = 2 + Σ_{p ≤ q−1, p odd prime} (p+1)/2.
    /// CONFIRMED at eight rungs: 2, 2, 4, 4, 7, 7, 11, 11.
    pub const CLASS_COUNT: usize = crate::search::gale_dd::nesting_class_count(OB);

    /// the fibre group order: |G| = 16·(q!)² (five points, q = 3..7,
    /// plus the orbit-stabiliser consistency at q = 8 and 9).
    pub fn group_order() -> usize {
        let mut fact = 1usize;
        for i in 2..=OB {
            fact *= i;
        }
        16 * fact * fact
    }

    /// the positivity family's orbit: the 8q coordinate facets (six
    /// points, q = 4..9)
    pub const ORBIT_POSITIVITY: usize = 8 * OB;

    /// the template family's orbit: 8q², with m = 2q² (six points,
    /// q = 4..9)
    pub const ORBIT_TEMPLATE: usize = 8 * OB * OB;
}

// the shape contract, compile-time: the strategy count must exceed the
// entry count whenever the outcome digits are non-trivial — the
// entry-count trap that killed spike 004 is a compile error here.
// Written as an inequality: `2 * 2 * 2 * 8 == 64` folds both sides to
// the same constant and trips clippy::eq_op, and the inequality is the
// property the comment actually names.
const _: () = assert!(
    Bell::<2, 2, 2, 8>::N == 256 && Bell::<2, 2, 2, 8>::N > 2 * 2 * 2 * 8,
    "the strategy count is not the entry count"
);
const _: () = assert!(Bell::<2, 2, 2, 9>::N == 324);
const _: () = assert!(Bell::<2, 3, 2, 4>::N == 144);
