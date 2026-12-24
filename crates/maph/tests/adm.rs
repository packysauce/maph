//! The recursive ADM against its own leaf: the const core is decided by the compiler on a cube,
//! the drivers are checked against the flat double description on a small scenario, and the
//! class #6 closure of `(2,2,4,4)` is checked against the Haskell-proven report when
//! `ADM_CHECKPOINT` points at the class-walk checkpoint.

use maph::number::frac::Frac;
use maph::search::adm::{
    ClosureMemo, close_facet_by_recursive_adm, close_facet_by_recursive_adm_with_memo,
    pivot_face_generic, seed_facet_of,
};
use maph::search::facets::{affine_coordinates, behaviours};
use maph::search::pivot::{canonical_mask_hybrid, gift_wrap_classes};

/// A whole fraction, as a `const` shorthand.
const fn f(n: i128) -> Frac {
    Frac::new(n, 1)
}

/// The 3-cube's eight corners as homogeneous rows of width 4, flattened: vertex order is
/// `(0,0,0) (1,0,0) (0,1,0) (0,0,1) (1,1,0) (1,0,1) (0,1,1) (1,1,1)`.
const CUBE_ROWS: [Frac; 32] = [
    f(1),
    f(0),
    f(0),
    f(0), //
    f(1),
    f(1),
    f(0),
    f(0), //
    f(1),
    f(0),
    f(1),
    f(0), //
    f(1),
    f(0),
    f(0),
    f(1), //
    f(1),
    f(1),
    f(1),
    f(0), //
    f(1),
    f(1),
    f(0),
    f(1), //
    f(1),
    f(0),
    f(1),
    f(1), //
    f(1),
    f(1),
    f(1),
    f(1),
];

/// The pivot across the `x = 0, z = 0` edge of the `x = 0` face, const-evaluated: the compiler
/// itself has to agree the neighbouring face is `z = 0`, namely vertices `0, 1, 2, 4`.
#[test]
fn the_cube_pivot_is_decided_at_compile_time() {
    const CUBE_PIVOT: ([usize; 8], usize) = {
        let rows = CUBE_ROWS;
        let face = [0usize, 2, 3, 6];
        let sub = [0usize, 2];
        let mut work_face = [Frac::zero(); 32];
        let mut work_sub = [Frac::zero(); 32];
        let mut pivots = [0usize; 4];
        let mut null_face = [Frac::zero(); 16];
        let mut null_sub = [Frac::zero(); 16];
        let mut h = [Frac::zero(); 4];
        let mut u = [Frac::zero(); 4];
        let mut out = [0usize; 8];
        let count = match pivot_face_generic(
            &rows,
            8,
            4,
            4,
            &face,
            &sub,
            &mut work_face,
            &mut work_sub,
            &mut pivots,
            &mut null_face,
            &mut null_sub,
            &mut h,
            &mut u,
            &mut out,
        ) {
            Some(c) => c,
            None => 0,
        };
        (out, count)
    };
    assert_eq!(CUBE_PIVOT.1, 4, "the pivot found the z = 0 face");
    assert_eq!(&CUBE_PIVOT.0[..4], &[0usize, 1, 2, 4]);
}

/// The polar-tilting seed, const-evaluated: the first tilt along `x` already exposes the
/// `x = 0` face, vertices `0, 2, 3, 6`.
#[test]
fn the_cube_seed_facet_is_decided_at_compile_time() {
    const CUBE_SEED: ([usize; 8], usize) = {
        let rows = CUBE_ROWS;
        let mut work = [Frac::zero(); 36];
        let mut pivots = [0usize; 4];
        let mut nulls = [Frac::zero(); 16];
        let mut c = [Frac::zero(); 4];
        let mut u = [Frac::zero(); 4];
        let mut xbar = [Frac::zero(); 4];
        let mut slacks = [Frac::zero(); 8];
        let mut out = [0usize; 8];
        let count = match seed_facet_of(
            &rows,
            8,
            4,
            4,
            &mut work,
            &mut pivots,
            &mut nulls,
            &mut c,
            &mut u,
            &mut xbar,
            &mut slacks,
            &mut out,
        ) {
            Some(k) => k,
            None => 0,
        };
        (out, count)
    };
    assert_eq!(CUBE_SEED.1, 4, "the tilt found a facet of the cube");
    assert_eq!(&CUBE_SEED.0[..4], &[0usize, 2, 3, 6]);
}

/// The tight vertex set of an integer facet ray over affine coordinates — the crate's rays carry
/// the constant term last (`ray[dim]`), the coefficients first. Dot every vertex, refuse a
/// negative slack.
fn tight_of(ray: &[i128], coords: &[Vec<Frac>]) -> Vec<usize> {
    let dim = coords[0].len();
    let constant = ray[dim];
    let mut tight = Vec::new();
    for (v, point) in coords.iter().enumerate() {
        let mut dot = constant;
        for (j, x) in point.iter().enumerate() {
            dot += ray[j] * x.numerator();
        }
        assert!(dot >= 0, "the ray is negative at vertex {v}: not a facet");
        if dot == 0 {
            tight.push(v);
        }
    }
    tight
}

/// The mask of a tight set over the scenario's vertices.
fn mask_of(tight: &[usize], n: usize) -> Vec<u64> {
    let mut mask = vec![0u64; n.div_ceil(64)];
    for &v in tight {
        mask[v / 64] |= 1u64 << (v % 64);
    }
    mask
}

/// On the small `(2,2,3,3)` — whose class list is complete in the literature — the recursion
/// with a leaf cap that forces it to engage must agree with the same closure run flat, and
/// every ridge of the positivity class must swing to a listed class.
#[test]
fn the_recursion_agrees_with_the_flat_leaf() {
    let (sa, oa, sb, ob) = (2, 3, 2, 3);
    let classes = gift_wrap_classes(sa, oa, sb, ob);
    assert!(classes.len() >= 2, "the walk found the classes");
    let vertices = behaviours(sa, oa, sb, ob);
    let n = vertices.len();
    let (coords, _dim) = affine_coordinates(&vertices);

    let tight_sets: Vec<Vec<usize>> = classes.iter().map(|r| tight_of(r, &coords)).collect();
    let known: Vec<(usize, Vec<u64>)> = classes
        .iter()
        .enumerate()
        .zip(&tight_sets)
        .map(|((i, _), tight)| {
            (
                i + 1,
                canonical_mask_hybrid(sa, oa, sb, ob, &mask_of(tight, n)),
            )
        })
        .collect();

    // the positivity class: the tightest set is the seed facet's own
    let (ray, _tight) = classes
        .iter()
        .zip(&tight_sets)
        .max_by_key(|(_, t)| t.len())
        .expect("a class exists");

    let flat = close_facet_by_recursive_adm(sa, oa, sb, ob, 200, ray, &known);
    let deep = close_facet_by_recursive_adm(sa, oa, sb, ob, 40, ray, &known);
    assert!(!flat.truncated && !deep.truncated);
    assert_eq!(flat.stab_order, deep.stab_order, "the stabiliser agrees");
    assert_eq!(
        flat.ridge_orbits, deep.ridge_orbits,
        "the recursion found the flat run's ridge orbits"
    );
    assert_eq!(
        flat.total_ridges, deep.total_ridges,
        "the recursion found the flat run's ridge total"
    );
    assert!(deep.ridge_orbits > 0);
    assert!(
        deep.unlisted.is_empty(),
        "a complete scenario swings nowhere unlisted"
    );
    assert!(!deep.classes_hit.is_empty());
}

/// The closure memo: a fresh deep run writes its closures to a log, and a second run loading
/// that log must produce an identical report while adding nothing to it — every closure
/// comes from the log, the recursion never runs. This is the reboot-resume contract.
#[test]
fn the_closure_memo_resumes_identically() {
    let (sa, oa, sb, ob) = (2, 3, 2, 3);
    let classes = gift_wrap_classes(sa, oa, sb, ob);
    let vertices = behaviours(sa, oa, sb, ob);
    let n = vertices.len();
    let (coords, _dim) = affine_coordinates(&vertices);

    let tight_sets: Vec<Vec<usize>> = classes.iter().map(|r| tight_of(r, &coords)).collect();
    let known: Vec<(usize, Vec<u64>)> = classes
        .iter()
        .enumerate()
        .zip(&tight_sets)
        .map(|((i, _), tight)| {
            (
                i + 1,
                canonical_mask_hybrid(sa, oa, sb, ob, &mask_of(tight, n)),
            )
        })
        .collect();
    let (ray, _tight) = classes
        .iter()
        .zip(&tight_sets)
        .max_by_key(|(_, t)| t.len())
        .expect("a class exists");

    let path = std::env::temp_dir().join("maph_adm_closure_memo_test.jsonl");
    let _ = std::fs::remove_file(&path);

    // pass one: fresh closures, memoised as they complete
    let writer = ClosureMemo::open(&path).expect("opening the memo");
    let fresh =
        close_facet_by_recursive_adm_with_memo(sa, oa, sb, ob, 40, ray, &known, Some(&writer));
    assert!(!writer.is_empty(), "the fresh pass wrote closures");
    let written = writer.len();
    drop(writer);

    // pass two: the reload carries every logged closure, and the run may not add one — the
    // whole closure tree replays from the log alone
    let reader = ClosureMemo::open(&path).expect("reloading the memo");
    assert_eq!(
        reader.len(),
        written,
        "the reload carries the logged closures"
    );
    let resumed =
        close_facet_by_recursive_adm_with_memo(sa, oa, sb, ob, 40, ray, &known, Some(&reader));
    assert_eq!(
        reader.len(),
        written,
        "the resumed pass replayed from the memo alone"
    );

    assert_eq!(fresh.stab_order, resumed.stab_order);
    assert_eq!(fresh.ridge_orbits, resumed.ridge_orbits);
    assert_eq!(fresh.total_ridges, resumed.total_ridges);
    assert_eq!(fresh.classes_hit, resumed.classes_hit);
    assert_eq!(fresh.unlisted.len(), resumed.unlisted.len());
    assert!(fresh.ridge_orbits > 0);
    let _ = std::fs::remove_file(&path);
}

/// The class #6 closure of `(2,2,4,4)` against the Haskell-proven numbers
/// (`21` ridge orbits, `16,560` ridges, `|Stab| = 4,096`). Gated on `ADM_CHECKPOINT`, a path to
/// the class-walk checkpoint; without it the test passes as skipped.
#[test]
fn class6_of_2244_matches_the_haskell_report() {
    let Ok(path) = std::env::var("ADM_CHECKPOINT") else {
        return;
    };
    let text = std::fs::read_to_string(&path).expect("reading the checkpoint");
    let mut lines = text.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("maph class walk checkpoint")
    );
    let scenario: Vec<usize> = lines
        .next()
        .unwrap()
        .strip_prefix("scenario ")
        .expect("the scenario line")
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let (sa, oa, sb, ob) = (scenario[0], scenario[1], scenario[2], scenario[3]);
    assert_eq!((sa, oa, sb, ob), (2, 4, 2, 4), "the (2,2,4,4) checkpoint");

    let mut out_rays: Vec<Vec<i128>> = Vec::new();
    while let Some(line) = lines.next() {
        let mut parts = line.split_whitespace();
        let tag = parts.next().unwrap_or_default();
        let count: usize = parts.next().unwrap_or_default().parse().unwrap_or(0);
        if tag == "out" {
            for _ in 0..count {
                out_rays.push(
                    lines
                        .next()
                        .expect("an out ray")
                        .split_whitespace()
                        .map(|x| x.parse().unwrap())
                        .collect(),
                );
            }
            break;
        }
    }
    assert!(out_rays.len() >= 6, "the checkpoint lists the classes");
    let ray = &out_rays[5];

    let report = close_facet_by_recursive_adm(sa, oa, sb, ob, 32, ray, &[]);
    assert_eq!(report.stab_order, 4096, "|Stab_G(F)| of class #6");
    assert_eq!(report.ridge_orbits, 21, "the Haskell's ridge orbit count");
    assert_eq!(report.total_ridges, 16560, "the Haskell's ridge total");
    assert!(!report.truncated);
}
