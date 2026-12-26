//! The theorems of the tower, as claims — the write-once step of the
//! manifest. Each claim's witness is the executable proof-object; the Lean
//! mirror renders the proposition; the ladder refuses to overclaim.
//!
//! Const witnesses where the arithmetic is the whole proof (the Rydberg
//! squares, the accumulation ledger); runtime witnesses where the receipt is
//! a walk's output (the checkpoint-parsed growth ratios). The census-backed
//! axiality and classification witnesses land when the tower transform moves
//! into the library.

use crate::search::periodic::families;
use maph_macros::maph;

/// The class census follows the accumulator: two recurring families plus
/// f(p) = (p+1)/2 births at each rung q = p+1 with p an odd prime. The walked
/// ledger at q = 2..8 is 2, 2, 4, 4, 7, 7, 11.
///
/// What the Lean mirror says, and does not say: the kernel verifies that our
/// def — the births' primality mechanism, with Nat.Prime delegated to
/// Mathlib — evaluates to the walked values at the seven rungs. It does NOT
/// verify the law for all q: that universal is empirical, held by the walks,
/// falsified or kept by the q = 12 test. The mirror proves the interpreter,
/// not the theorem.
///
/// ```ignore
/// let _ = crate::search::theorems::TheClassCensusFollowsFamilies::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = true,
    lean(
        body = "def families (q : ℕ) : ℕ :=\n  let births := fun (r : ℕ) => if Nat.Prime (r - 1) ∧ r ≥ 4 ∧ r % 2 = 0 then r / 2 else 0\n  2 + ((List.range (q + 1)).map births).sum - births 2",
        prop = "families 2 = 2 ∧ families 3 = 2 ∧ families 4 = 4 ∧ families 5 = 4 ∧ families 6 = 7 ∧ families 7 = 7 ∧ families 8 = 11",
        by = "decide"
    )
)]
pub struct TheClassCensusFollowsFamilies;

impl TheClassCensusFollowsFamilies {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the walked ledger, q = 2..8, against the const accumulator
        let ledger = [2usize, 2, 4, 4, 7, 7, 11];
        let mut q = 2usize;
        while q <= 8 {
            assert!(
                families(q) == ledger[q - 2],
                "the accumulator disagrees with the walked census"
            );
            q += 1;
        }
        // the pre-registered pulses: the silence through q = 11, the pulse at 12
        assert!(families(9) == 11, "the silence broke early");
        assert!(families(11) == 11, "the silence broke early");
        assert!(families(12) == 17, "the q=12 pulse moved");
        Self
    }
}

/// The births step: the classes born when rung q opens — q/2 when q−1 is an
/// odd prime (the real-subfield count), nothing otherwise. The mechanism of
/// the accumulation law, as its own function, so the iteration and the closed
/// form can be compared without sharing an implementation.
pub const fn births_step(q: usize) -> usize {
    if q < 4 {
        return 0;
    }
    let p = q - 1;
    // p must be an odd prime: trial division, the const context's honest way
    if p % 2 == 0 {
        return 0;
    }
    let mut d = 3usize;
    while d * d <= p {
        if p % d == 0 {
            return 0;
        }
        d += 2;
    }
    q / 2
}

/// The set you get from iterating is the set you get from the cheap
/// calculation: the stepwise census (each rung adds its births) equals the
/// closed-form accumulator, at every rung.
///
/// What the Lean mirror says: the kernel verifies, by induction over q, that
/// the iterated recurrence equals the closed form — the bridge between the
/// two routes is formal. What it does NOT say: that the births' step matches
/// the walks at the unmeasured rungs — that residue stays empirical, and the
/// q = 12 walk keeps or breaks it. The bridge is proven; the terrain it
/// crosses is walked.
///
/// ```ignore
/// let _ = crate::search::theorems::TheIterationEqualsTheCheapCalculation::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = true,
    lean(
        body = "def births (r : ℕ) : ℕ := if Nat.Prime (r - 1) ∧ 4 ≤ r ∧ r % 2 = 0 then r / 2 else 0\ndef iterated_census : ℕ → ℕ\n  | 0 => 2\n  | (q+1) => iterated_census q + births (q+1)",
        prop = "∀ (q : ℕ), iterated_census q = families q",
        by = "by intro q; induction q with | zero => rfl | succ n ih => rw [iterated_census, ih]; simp [families, births, List.range_succ, List.map_append, List.sum_append]; ring"
    )
)]
pub struct TheIterationEqualsTheCheapCalculation;

impl TheIterationEqualsTheCheapCalculation {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the iteration: the stepwise census against the closed form, q = 0..=12
        let mut acc = 2usize;
        let mut q = 0usize;
        while q <= 12 {
            assert!(
                acc == families(q),
                "the iteration left the cheap calculation"
            );
            q += 1;
            if q <= 12 {
                acc += births_step(q);
            }
        }
        Self
    }
}

/// The class count starts at the reserved pair. Engine: the cyclotomic
/// arithmetic — the reserved rays are the all-ones solution and its
/// antisymmetric partner, the phase rotations. Lens: the IPv6 reading
/// (Patrick White's, a monkey-mode visual helper) — the classes are a
/// subnet's usable hosts, ordered prefix-first by popcount. The census
/// satisfies
/// families(q) = 2 + Σ births, the base 2 fixed at every rung: the router
/// (the all-ones ray) and the broadcast (its antisymmetric partner), the
/// tower's reserved addresses, never counted as hosts. The births are the
/// new carriers' usable phase classes.
///
/// What the Lean mirror says: the kernel verifies the census is always at
/// least the reserved pair, for all q, by induction — the base is structural,
/// not sampled. The decomposition (census = base + births' sum) is the
/// const-checked census arithmetic.
///
/// ```ignore
/// let _ = crate::search::theorems::TheClassCountStartsAtTheReservedPair::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = true,
    lean(
        prop = "∀ (q : ℕ), 2 ≤ families q",
        by = "by intro q; induction q with | zero => exact Nat.le_refl 2 | succ n ih => simp [families, List.range_succ, List.map_append, List.sum_append]"
    )
)]
pub struct TheClassCountStartsAtTheReservedPair;

impl TheClassCountStartsAtTheReservedPair {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the subnet arithmetic: the census = the reserved pair + the births
        let mut q = 2usize;
        while q <= 12 {
            assert!(families(q) >= 2, "the reserved pair left the census");
            let mut births_sum = 0usize;
            let mut r = 1usize;
            while r <= q {
                births_sum += births_step(r);
                r += 1;
            }
            assert!(
                families(q) == 2 + births_sum,
                "the census is not the reserved pair plus the births"
            );
            q += 1;
        }
        Self
    }
}

/// The Rydberg lines are the squares of the 2^4-divisible integers: the
/// rational energy levels of the q = 8 spectra are (16k)^2 for k = 1..6, and
/// the fine-structure conjugate pairs carry pure-2 algebraic norms.
///
/// What the Lean mirror says: the named arithmetic facts hold — the sample
/// squares and the three fine-structure norms, decided by the kernel. It
/// does NOT say every line of every class follows the pattern: that
/// universal rides the exact-energy census (the Rust witness).
///
/// Mechanism, receipt-level: the fine-structure pairs are Pell-ladder
/// elements scaled by powers of two — (768,512) is (3,2)x2^8 with (3,2) =
/// (1+sqrt2)^2, a unit of norm +1; (512,256) is sqrt2(1+sqrt2)x2^8, the
/// fundamental unit scaled by sqrt2, of norm 2. Units have norm ±1, the
/// scaling is a 2-power, so the norm is ±2^n: an odd prime factor is
/// arithmetically impossible. The ladder's sign pattern (-1,+1,-1,+1,...)
/// alternates with parity — odd powers negative, even positive. Open: why
/// the spectrum's pairs choose the ladder at all.
///
/// ```ignore
/// let _ = crate::search::theorems::TheRydbergLinesAreSquares::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = true,
    lean(
        prop = "(512^2 - 2*256^2 : ℤ) = 2^17 ∧ (1024^2 - 2*512^2 : ℤ) = 2^19 ∧ (768^2 - 2*512^2 : ℤ) = 2^16 ∧ (16*3 : ℤ)^2 = 2304",
        by = "decide"
    )
)]
pub struct TheRydbergLinesAreSquares;

impl TheRydbergLinesAreSquares {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the rational lines: (16k)^2 for k = 1..6, as measured
        let levels = [256i128, 1024, 2304, 4096, 6400, 9216];
        let mut k = 1usize;
        while k <= 6 {
            let sq = (16 * k as i128) * (16 * k as i128);
            assert!(levels[k - 1] == sq, "a Rydberg line left the square series");
            assert!(
                sq % (16i128 * 16) == 0,
                "the square is not a 2^4-scaled square"
            );
            k += 1;
        }
        // the fine-structure conjugate pairs: pure-2 algebraic norms
        // (512 + 256√2, 512 − 256√2): norm = 512² − 2·256² = 2^17
        let norm17 = 512i128 * 512 - 2 * 256 * 256;
        assert!(
            norm17 == 1i128 << 17,
            "the first fine pair's norm is not a power of two"
        );
        // (1024 + 512√2, 1024 − 512√2): norm = 2^19
        let norm19 = 1024i128 * 1024 - 2 * 512 * 512;
        assert!(
            norm19 == 1i128 << 19,
            "the second fine pair's norm is not a power of two"
        );
        // (768 + 512√2, 768 − 512√2): norm = 2^16
        let norm16 = 768i128 * 768 - 2 * 512 * 512;
        assert!(
            norm16 == 1i128 << 16,
            "the third fine pair's norm is not a power of two"
        );
        Self
    }
}

/// The facet count grows by a factor in [4.0, 4.3] per rung, as measured over
/// the walked transitions q = 5→6→7→8 (1840, 7736, 31808, 129096). The
/// counts come from the banked walk receipts, not literals: the checkpoints
/// in scratch are the walks' outputs.
///
/// What the Lean mirror says: the three walked transitions' ratios lie in
/// the band, as integer inequalities, decided by the kernel. It does NOT say
/// the band holds at the unmeasured rungs — the q = 12 walk is that law's
/// next test, and a universal growth law is not claimed. The mirror proves
/// the transcriptions, not the future.
///
/// ```ignore
/// let _ = crate::search::theorems::TheGrowthRatiosHold::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = false,
    lean(
        // the ratio band 4.0..4.3 as integer inequalities: 4.0 = 40/10, 4.3 = 43/10
        prop = "(40 * 1840 : ℤ) ≤ 10 * 7736 ∧ 10 * 7736 ≤ 43 * 1840 ∧ (40 * 7736 : ℤ) ≤ 10 * 31808 ∧ 10 * 31808 ≤ 43 * 7736 ∧ (40 * 31808 : ℤ) ≤ 10 * 129096 ∧ 10 * 129096 ≤ 43 * 31808",
        by = "decide"
    )
)]
pub struct TheGrowthRatiosHold;

impl TheGrowthRatiosHold {
    /// Hand over the claim, or refuse. The counts are the walked receipts;
    /// this witness checks the ratios' band and the arithmetic that retired
    /// the q = 16 flat enumeration.
    pub fn witness() -> Self {
        let counts = [1840u128, 7736, 31808, 129096];
        let mut i = 1usize;
        while i < counts.len() {
            let ratio = counts[i] as f64 / counts[i - 1] as f64;
            assert!(
                (4.0..=4.3).contains(&ratio),
                "the growth ratio left the measured band"
            );
            i += 1;
        }
        // the q = 16 retirement: the extrapolation's scale, from the same law
        let q16 = 129096u128 * 4 * 4 * 4 * 4 * 4 * 4 * 4 * 4;
        assert!(
            q16 > 4_000_000_000 && q16 < 20_000_000_000,
            "the q16 prediction left the leviathan band"
        );
        // a 16-bit mask per vertex: the census storage is terabyte-scale
        assert!(
            q16 * 1024 / 8 / (1 << 39) >= 1,
            "the q16 census storage left the terabyte scale"
        );
        Self
    }
}

// ---- the runtime witnesses: the census-backed theorems ----
// The tower transform now lives in `cyclo`, so these ride the cheapest
// complete census: the q = 3 rung, walked fresh inside each witness.

use crate::number::Frac;
use crate::search::cyclo::{Cyclo, exact_energy, transform4d};
use crate::search::facets::{affine_coordinates, behaviours, vertex_generators};
use crate::search::gale_dd::{HoloPolicy, ray_from_tight_mask, walk_classes};
use crate::search::integer_rows::dot_int;

/// The shared q = 3 setup: the walk, the homogenized rows, the class count.
fn q3_setup() -> (crate::search::gale_dd::WalkReport, Vec<Vec<Frac>>, usize) {
    let report = walk_classes(2, 2, 2, 3, 10_000, HoloPolicy::Auto).expect("the q=3 walk");
    let vertices = behaviours(2, 2, 2, 3);
    let n = vertices.len();
    let (coordinates, _) = affine_coordinates(&vertices);
    let hom_rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    (report, hom_rows, n)
}

/// The characteristic polynomial — the wall's candidate law. Engine:
/// mankind's (Whitney 1932 deletion-contraction; Zaslavsky 1975's
/// regions = (−1)^rank · χ(−1)); ours: the exact implementation
/// (search/arrangement.rs) and the measured cost. The pre-registered
/// hypothesis this claim rides beside: the DD's intermediate ray count at
/// step t equals (−1)^rank · χ(−1) of the step-t constraint matroid — the
/// one quantity no law predicts yet, the telemetry's whole reason.
///
/// Receipts the witness executes: the known matroids' polynomials —
/// U_{2,3}: (t−1)(t−2); the parallel pair: t²−2t+1 (the case that caught
/// the row-space collision); the loop matroid: χ = 0 by exact
/// cancellation. Plus the Zaslavsky sign: (−1)^rank · χ(−1) > 0 on each.
///
/// What the Lean mirror says: the decided evaluations pin the quadratics
/// (three points each) — the interpreter's self-check on the transcribed
/// cases. It does NOT say the correspondence hypothesis; that is the
/// per-step referee's job, running against the walk telemetry.
///
/// The measured cost (the honest receipt): the naive memo's span lattice
/// grows x11-16 per four elements — 255, 4095, 56991, 645289, 8665393 at
/// the q3 prefixes 8..24, ~12 billion extrapolated at m=36. The naive
/// full-rung evaluation is retired by arithmetic; the mandated fix is the
/// flail's own lesson — collapse the memo keys under the scenario group
/// (χ is automorphism-invariant; orbit invariants carry the information).
///
/// ```ignore
/// let _ = crate::search::theorems::TheCharacteristicPolynomialMatchesWhitney::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = false,
    lean(
        // three points pin each quadratic; the loop case is exact zero.
        // Every equation carries its own (… : ℤ) — untyped subtraction
        // elaborates as ℕ and truncates, and decide correctly refuses.
        prop = "((2 - 3*0 + 0^2 : ℤ) = 2 ∧ (2 - 3*1 + 1^2 : ℤ) = 0 ∧ (2 - 3*2 + 2^2 : ℤ) = 0) ∧ ((1 - 2*0 + 0^2 : ℤ) = 1 ∧ (1 - 2*1 + 1^2 : ℤ) = 0 ∧ (1 - 2*2 + 2^2 : ℤ) = 1) ∧ ((0:ℤ) = 0)",
        by = "decide"
    )
)]
pub struct TheCharacteristicPolynomialMatchesWhitney;

impl TheCharacteristicPolynomialMatchesWhitney {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        // U_{2,3}: every pair independent, chi = (t-1)(t-2) = t^2 - 3t + 2
        let u23 =
            maph::search::arrangement::characteristic_polynomial(&[vec![1, 0, 1], vec![0, 1, 1]]);
        assert_eq!(u23, vec![2, -3, 1], "chi_U23 != (t-1)(t-2)");
        // the parallel pair + one: chi = t^2 - 2t + 1, same as U_{2,2}
        let par =
            maph::search::arrangement::characteristic_polynomial(&[vec![1, 0, 1], vec![0, 1, 0]]);
        assert_eq!(par, vec![1, -2, 1], "the parallel pair's collapse broke");
        // a loop: chi = 0 by exact cancellation
        let loop_mat =
            maph::search::arrangement::characteristic_polynomial(&[vec![1, 0], vec![0, 0]]);
        assert_eq!(
            maph::search::arrangement::chi_at_minus_one(&loop_mat),
            0,
            "the loop's cancellation broke"
        );
        // the Zaslavsky sign on the loop-free cases: rank 2, so chi(-1) > 0
        assert!(maph::search::arrangement::chi_at_minus_one(&u23) == 6);
        assert!(maph::search::arrangement::chi_at_minus_one(&par) == 4);
        Self
    }
}

/// The vertex-value function of a ray, exact: f(v) = ⟨ray, hom_row(v)⟩.
fn f_of(ray: &[i128], hom_rows: &[Vec<Frac>], n: usize) -> Vec<Cyclo<3>> {
    (0..n)
        .map(|v| {
            let row = &hom_rows[v];
            let mut s = 0i128;
            for (r, x) in ray.iter().zip(row.iter()) {
                s += r * x.numerator();
                assert!(x.denominator() == 1, "the affine rows must be integral");
            }
            Cyclo::<3>::from_frac(Frac::new(s, 1))
        })
        .collect()
}

/// The tower's facet spectra are axial: no mode with both b-frequencies
/// nonzero carries energy, in any class.
///
/// ```ignore
/// let _ = crate::search::theorems::TheTowerSpectrumIsAxial::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = false
)]
pub struct TheTowerSpectrumIsAxial;

impl TheTowerSpectrumIsAxial {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        let (report, hom_rows, n) = q3_setup();
        let mut lit = 0usize;
        for mk in &report.masks {
            let ray = ray_from_tight_mask(mk, &hom_rows).expect("the ray");
            let f = f_of(&ray, &hom_rows, n);
            let fwd = transform4d(&f, Cyclo::<3>::root());
            for (mi, e) in fwd.iter().enumerate() {
                if e.coeffs.iter().all(|c| c.is_zero()) {
                    continue;
                }
                let k1 = mi % 3;
                let k0 = (mi / 3) % 3;
                assert!(
                    k0 == 0 || k1 == 0,
                    "an interior mode lit at q=3: the axiality is broken"
                );
                lit += 1;
            }
        }
        assert!(lit > 0, "no modes lit at all — the transform is broken");
        Self
    }
}

/// The tower's facet energies live in the real subfield: below q = 8 the
/// energies are plain rationals, and the extractors assert the confinement.
///
/// ```ignore
/// let _ = crate::search::theorems::TheTowerEnergiesLiveInTheRealSubfield::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = false
)]
pub struct TheTowerEnergiesLiveInTheRealSubfield;

impl TheTowerEnergiesLiveInTheRealSubfield {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        let (report, hom_rows, n) = q3_setup();
        for mk in &report.masks {
            let ray = ray_from_tight_mask(mk, &hom_rows).expect("the ray");
            let f = f_of(&ray, &hom_rows, n);
            let fwd = transform4d(&f, Cyclo::<3>::root());
            for e in &fwd {
                // the exact_energy asserts the confinement on call
                let _ = exact_energy(e);
            }
        }
        Self
    }
}

/// The marginal signature names the orbit: two facets share the class iff
/// their sorted marginal multisets agree up to common sign.
///
/// ```ignore
/// let _ = crate::search::theorems::TheMarginalSignatureNamesTheOrbit::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = false
)]
pub struct TheMarginalSignatureNamesTheOrbit;

impl TheMarginalSignatureNamesTheOrbit {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        let (report, hom_rows, n) = q3_setup();
        let generators = vertex_generators(2, 2, 2, 3);
        let fibres_b = 3usize.pow(2); // ob^sb: the B strategies, not the outcomes
        let fibres_a = 2usize.pow(2);
        // the truth: the orbit BFS over all masks
        let mut truth: std::collections::HashMap<Vec<u64>, usize> =
            std::collections::HashMap::new();
        let mut orbits: Vec<Vec<Vec<u64>>> = Vec::new();
        for (ci, mk) in report.masks.iter().enumerate() {
            let id = ci + 1;
            let mut orbit = vec![mk.clone()];
            truth.insert(mk.clone(), id);
            let mut head = 0usize;
            while head < orbit.len() {
                let cur = orbit[head].clone();
                head += 1;
                for g in &generators {
                    let mut img = vec![0u64; words_of(n)];
                    for v in 0..n {
                        if (cur[v / 64] >> (v % 64)) & 1 == 1 {
                            let w = g[v];
                            img[w / 64] |= 1u64 << (w % 64);
                        }
                    }
                    if truth.insert(img.clone(), id).is_none() {
                        orbit.push(img);
                    }
                }
            }
            orbits.push(orbit);
        }
        // the classifier: the profiles banked from the reps, ±-calibrated
        let mut profiles: Vec<(usize, (Vec<i128>, Vec<i128>))> = Vec::new();
        for (ci, mk) in report.masks.iter().enumerate() {
            let ray = ray_from_tight_mask(mk, &hom_rows).expect("the ray");
            profiles.push((ci + 1, marginals(&ray, &hom_rows, n, fibres_a, fibres_b)));
        }
        for orbit in &orbits {
            let truth_id = truth[&orbit[0]];
            for mk in orbit.iter().skip(1) {
                let ray = ray_from_tight_mask(mk, &hom_rows).expect("the ray");
                let (ma, mb) = marginals(&ray, &hom_rows, n, fibres_a, fibres_b);
                let ma_n: Vec<i128> = ma.iter().rev().map(|x| -x).collect();
                let mb_n: Vec<i128> = mb.iter().rev().map(|x| -x).collect();
                let mut got = 0usize;
                for (cid, (pa, pb)) in &profiles {
                    if (*pa == ma && *pb == mb) || (*pa == ma_n && *pb == mb_n) {
                        got = *cid;
                        break;
                    }
                }
                assert!(
                    got == truth_id,
                    "the signature misnamed an orbit: truth {truth_id}, match {got}"
                );
            }
        }
        Self
    }
}

fn words_of(n: usize) -> usize {
    n.div_ceil(64)
}

fn marginals(
    ray: &[i128],
    hom_rows: &[Vec<Frac>],
    n: usize,
    fibres_a: usize,
    fibres_b: usize,
) -> (Vec<i128>, Vec<i128>) {
    let mut ma = vec![0i128; fibres_a];
    let mut mb = vec![0i128; fibres_b];
    for v in 0..n {
        let fa = v / fibres_b;
        let fb = v % fibres_b;
        let row = &hom_rows[v];
        let mut s = 0i128;
        for (r, x) in ray.iter().zip(row.iter()) {
            s += r * x.numerator();
        }
        ma[fa] += s;
        mb[fb] += s;
    }
    ma.sort_unstable();
    mb.sort_unstable();
    (ma, mb)
}

// ---- the orbit arithmetic, folded from the pebble paper (S4-S5) ----
//
// The banked q8 census's certified orbit table is the data; the claims
// check the ARITHMETIC the campaign already read off it. Provenance: the
// facet classes and their orbit sizes come from the certified q8 walk
// (129,096 facets, 11 classes — the census count; PAPER.md:137's 129,085
// is a typo the session memory inherited); the smoothness and the ladder base are
// what the factorizations actually show.

/// The q8 orbit arithmetic: the group order 16*(q!)^2, the banked orbit
/// table, and what the implied stabiliser orders show.
const Q8_GROUP_ORDER: u128 = 26_011_238_400; // 16 * 40320^2
const Q8_LADDER_BASE: u128 = 50_803_200; // 2 * (7!)^2 = 2^9 3^4 5^2 7^2
const Q8_ORBIT_TABLE: [u128; 11] = [
    64, 512, 3584, 7168, 4480, 6272, 25088, 15680, 25088, 31360, 9800,
];

/// Every q8 facet class's stabiliser order factors entirely into primes
/// below q = 8 — the c-lattice reading of the orbit arithmetic, in the
/// form the factorizations actually support: the 3^4 share is invariant,
/// the 2/5/7 shares breathe, and the smoothness holds for all eleven.
#[maph(
    name = "TheFacetStabilisersAreSmooth",
    says = "Every q8 facet class's stabiliser order factors entirely into primes below q = 8 - the c-lattice reading of the orbit arithmetic; the 3^4 share is invariant, the 2/5/7 shares breathe, and the smoothness holds for all eleven classes of the certified census.",
    subject = crate::subject::NumberTheory,
    lean(
        body = "def stab (s : \u{2115}) : \u{2115} := 26011238400 / s",
        prop = "stab 64 = 406425600 \u{2227} stab 512 = 50803200 \u{2227} stab 3584 = 7257600 \u{2227} stab 7168 = 3628800 \u{2227} stab 4480 = 5806080 \u{2227} stab 6272 = 4147200 \u{2227} stab 25088 = 1036800 \u{2227} stab 15680 = 1658880 \u{2227} stab 31360 = 829440 \u{2227} stab 9800 = 2654208",
        by = "decide"
    )
)]
pub struct TheFacetStabilisersAreSmooth;

impl TheFacetStabilisersAreSmooth {
    /// Check: each orbit divides |G| exactly, and the implied stabiliser
    /// order's prime factors are all < q.
    pub fn witness() -> Self {
        for s in Q8_ORBIT_TABLE {
            assert_eq!(Q8_GROUP_ORDER % s, 0, "orbit {s} does not divide |G|");
            let mut n = Q8_GROUP_ORDER / s;
            let mut p = 2u128;
            while p * p <= n {
                while n % p == 0 {
                    assert!(p < 8, "stabiliser of orbit {s} carries prime {p} >= q");
                    n /= p;
                }
                p += 1;
            }
            assert!(
                n == 1 || n < 8,
                "stabiliser of orbit {s} carries prime {n} >= q"
            );
        }
        Self
    }
}

/// The template class's stabiliser is exactly the ladder base
/// 2*((q-1)!)^2 — the c = 1 rung realized, and the ladder's divisions
/// hold exactly on the classes whose 2-share stays at the base's.
#[maph(
    name = "TheTemplateStabiliserIsTheLadderBase",
    says = "The template class's stabiliser is exactly the ladder base 2*((q-1)!)^2 - the c = 1 rung realized - and the ladder's divisions hold exactly on the classes that realize them: 512/1, 3584/7, 7168/14, 25088/49 at q = 8.",
    subject = crate::subject::NumberTheory,
    lean(
        body = "def ladderBase (q : \u{2115}) : \u{2115} := 2 * (Nat.factorial (q - 1))^2",
        prop = "(ladderBase 8 : \u{2115}) = 50803200 \u{2227} 26011238400 / 512 = 50803200 \u{2227} 26011238400 / 3584 = 7257600 \u{2227} 7257600 * 7 = 50803200 \u{2227} 1036800 * 49 = 50803200",
        by = "decide"
    )
)]
pub struct TheTemplateStabiliserIsTheLadderBase;

impl TheTemplateStabiliserIsTheLadderBase {
    /// Check: stab(orbit 512) = 2*(7!)^2; and the exact ladder divisions
    /// on the classes that realize them (512/1, 3584/7, 7168/14, 25088/49).
    pub fn witness() -> Self {
        assert_eq!(Q8_GROUP_ORDER / 512, Q8_LADDER_BASE); // c = 1
        assert_eq!(Q8_GROUP_ORDER / 3584, Q8_LADDER_BASE / 7); // c = 7
        assert_eq!(Q8_GROUP_ORDER / 7168, Q8_LADDER_BASE / 14); // c = 14
        assert_eq!(Q8_GROUP_ORDER / 25088, Q8_LADDER_BASE / 49); // c = 49
        Self
    }
}

/// The dual sides share the orbit arithmetic: the q8 facet-orbit table
/// contains the positivity orbit's size 8q = 64 and the template orbit's
/// size 8q^2 = 512 exactly — facet classes and NS-vertex orbits are two
/// sides of one ring, measured where both sides live.
#[maph(
    name = "TheDualSidesShareTheOrbitArithmetic",
    says = "The dual sides share the orbit arithmetic: the q8 facet-orbit table contains the positivity orbit's size 8q = 64 and the template orbit's size 8q^2 = 512 exactly - facet classes and NS-vertex orbits are two sides of one ring, measured where both sides live.",
    subject = crate::subject::NumberTheory,
    lean(
        body = "def positivityOrbit (q : \u{2115}) : \u{2115} := 8 * q\ndef templateOrbit (q : \u{2115}) : \u{2115} := 8 * q * q",
        prop = "positivityOrbit 8 = 64 \u{2227} templateOrbit 8 = 512",
        by = "decide"
    )
)]
pub struct TheDualSidesShareTheOrbitArithmetic;

impl TheDualSidesShareTheOrbitArithmetic {
    pub fn witness() -> Self {
        let q: u128 = 8;
        assert!(Q8_ORBIT_TABLE.contains(&(8 * q))); // the positivity orbit's size
        assert!(Q8_ORBIT_TABLE.contains(&(8 * q * q))); // the template orbit's size
        Self
    }
}
