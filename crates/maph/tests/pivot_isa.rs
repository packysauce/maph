//! Rung A of the A-extension: the certified pivot, executed at scenario scale.
//!
//! The CHSH scenario's template facets are simplices (eight vertices at rank
//! eight), so every one-vertex removal is a true ridge, and the instruction can
//! be executed across all of them. The receipt is the enumeration agreeing with
//! the listing: every landing's canonical form is one of the live walk's class
//! representatives — the pivot lands only where the search already certified a
//! facet.

use maph::search::gale_dd::{HoloPolicy, walk_classes};
use maph::search::pivot::canonical_mask_hybrid;
use maph::search::pivot_isa::{Face, Ridge, Rows, execute_pivot};

fn tight_mask(verts: &[usize], n: usize) -> Vec<u64> {
    let mut mk = vec![0u64; n.div_ceil(64)];
    for &v in verts {
        mk[v / 64] |= 1u64 << (v % 64);
    }
    mk
}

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

/// The CHSH template class's representative mask: `m = 2q^2 = 8` at q = 2.
fn chsh_rep(report: &maph::search::gale_dd::WalkReport) -> Vec<u64> {
    class_rep(report, 8)
}

/// The class representative with vertex count `m`.
fn class_rep(report: &maph::search::gale_dd::WalkReport, m: usize) -> Vec<u64> {
    report
        .classes
        .iter()
        .zip(&report.masks)
        .find(|(c, _)| c.m == m)
        .map(|(_, mk)| mk.clone())
        .unwrap_or_else(|| panic!("no class at m = {m}"))
}

#[test]
fn the_pivot_instruction_walks_the_chsh_scenario() {
    // the same polytope, read twice: once as a machine (the certified rows),
    // once as a map (the walk's facet classes)
    let rows = Rows::of_scenario(2, 2, 2, 2).expect("the scenario certifies");
    assert_eq!(rows.count(), 16, "the deterministic behaviours");
    assert_eq!(rows.width(), 9, "the homogeneous width: affine 8 plus one");
    let report = walk_classes(2, 2, 2, 2, 1_000, HoloPolicy::Auto, None).expect("the walk");
    assert_eq!(report.facets, 24, "the CHSH polytope's facet census");
    assert_eq!(report.classes.len(), 2, "two classes: CHSH and positivity");

    let class = report
        .classes
        .iter()
        .find(|c| c.m == 8)
        .expect("the CHSH template class");
    assert_eq!(class.orbit, 8, "the template law's orbit: m = 2q^2 facets");
    let seed =
        Face::certify(&rows, verts_of(&chsh_rep(&report))).expect("the seed facet certifies");
    assert_eq!(seed.verts().len(), 8, "a simplex facet: rank equals count");

    // the listing's destinations: the walk's class canonicals
    let class_canonicals: Vec<Vec<u64>> = report
        .masks
        .iter()
        .map(|mk| canonical_mask_hybrid(2, 2, 2, 2, mk))
        .collect();
    assert_eq!(class_canonicals.len(), 2);

    // eight instructions: pivot across every one-vertex ridge
    let mut distinct: Vec<Vec<usize>> = Vec::new();
    for drop in 0..seed.verts().len() {
        let sub: Vec<usize> = seed
            .verts()
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != drop)
            .map(|(_, &v)| v)
            .collect();
        let ridge = Ridge::of(&seed, sub).expect("a simplex facet's one-vertex removal is a ridge");
        let trace = execute_pivot(&seed, &ridge).expect("the instruction executes");
        let landed = trace.neighbour;

        // the landing's canonical form is one of the walk's class
        // representatives: the listing agrees with the search
        let landed_canonical =
            canonical_mask_hybrid(2, 2, 2, 2, &tight_mask(landed.verts(), rows.count()));
        assert!(
            class_canonicals.contains(&landed_canonical),
            "the landing is not one of the walk's classes"
        );
        // the ridge survives into the landing, and the swing moved the face
        for &v in ridge.verts() {
            assert!(landed.verts().contains(&v), "the ridge survives the swing");
        }
        assert_ne!(landed.verts(), seed.verts(), "the swing moved the face");
        // the contact step is exact with a positive denominator, by construction
        let (num, den) = trace.step.as_pair();
        assert!(den > 0, "the step's denominator is positive");
        let _ = num;

        if !distinct.iter().any(|d| d.as_slice() == landed.verts()) {
            distinct.push(landed.verts().to_vec());
        }
    }
    eprintln!(
        "pivot rung A: 8 instructions executed, {} distinct landing(s)",
        distinct.len()
    );
    assert!(!distinct.is_empty(), "the pivots landed somewhere");
}

#[test]
fn invalid_operands_are_refused_at_the_boundary() {
    let rows = Rows::of_scenario(2, 2, 2, 2).expect("the scenario certifies");

    // the face that fills the polytope, and a rank-deficient subset, are not
    // facet-sized faces
    let all: Vec<usize> = (0..rows.count()).collect();
    assert!(Face::certify(&rows, all).is_err());
    assert!(Face::certify(&rows, vec![0, 1]).is_err());

    // a real facet, then the ridge contracts at the boundary
    let report = walk_classes(2, 2, 2, 2, 1_000, HoloPolicy::Auto, None).expect("the walk");
    let face =
        Face::certify(&rows, verts_of(&chsh_rep(&report))).expect("the seed facet certifies");

    assert!(Ridge::of(&face, Vec::new()).is_err(), "the empty ridge");
    assert!(
        Ridge::of(&face, face.verts().to_vec()).is_err(),
        "the ridge that fills the face"
    );
    let outside = (0..rows.count())
        .find(|v| !face.verts().contains(v))
        .expect("an outside vertex exists");
    assert!(
        Ridge::of(&face, vec![outside]).is_err(),
        "the ridge from outside the face"
    );
    let twice = vec![face.verts()[0], face.verts()[0]];
    assert!(Ridge::of(&face, twice).is_err(), "a repeated vertex");

    // containment certifies a rank-3 subset, but the direction refuses it: a
    // codimension-one face of the facet has rank width - 2, and three vertices
    // do not span it — the instruction cannot execute against a non-ridge
    let three: Vec<usize> = face.verts().iter().take(3).copied().collect();
    let ridge = Ridge::of(&face, three).expect("containment certifies the candidate");
    assert!(
        execute_pivot(&face, &ridge).is_err(),
        "the rank contract refuses a non-ridge"
    );
}

#[test]
fn the_pivot_crosses_real_ridges_of_a_non_simplex_facet() {
    // (2,2,2,3): the template facet has m = 2q^2 = 18 vertices at homogeneous
    // rank 14 — not a simplex, so its ridges are not its one-vertex drops.
    // The crossing itself certifies the ridge: the landing is a hull facet,
    // and the shared face F ∩ F' at the ridge's rank is a face of both.
    let rows = Rows::of_scenario(2, 2, 2, 3).expect("the scenario certifies");
    assert_eq!(rows.count(), 36, "the deterministic behaviours");
    assert_eq!(
        rows.width(),
        15,
        "the homogeneous width: affine 14 plus one"
    );
    let report = walk_classes(2, 2, 2, 3, 5_000, HoloPolicy::Auto, None).expect("the walk");
    assert_eq!(report.facets, 96, "the census's facet count");
    assert_eq!(report.classes.len(), 2, "the CHSH and positivity classes");

    let seed = Face::certify(&rows, verts_of(&class_rep(&report, 18))).expect("the seed certifies");
    assert_eq!(seed.verts().len(), 18, "the template facet at m = 2q^2");
    assert_eq!(
        rows.rank_of(seed.verts()),
        14,
        "not a simplex: rank below count"
    );

    let class_canonicals: Vec<Vec<u64>> = report
        .masks
        .iter()
        .map(|mk| canonical_mask_hybrid(2, 2, 2, 3, mk))
        .collect();

    // the proposals: rank-13 subsets from bounded vertex drops
    let candidates = seed.ridge_candidates(3);
    eprintln!(
        "rung B: {} rank-{} candidate(s) from drops of at most 3",
        candidates.len(),
        rows.width() - 2
    );

    let mut crossings = 0usize;
    let mut landings: Vec<Vec<usize>> = Vec::new();
    let mut ridge_sizes: Vec<usize> = Vec::new();
    for cand in &candidates {
        let ridge = match Ridge::of(&seed, cand.clone()) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let Ok(trace) = execute_pivot(&seed, &ridge) else {
            continue;
        };
        let landed = &trace.neighbour;
        // the retroactive ridge certificate: the shared face has the ridge's rank
        let shared: Vec<usize> = seed
            .verts()
            .iter()
            .filter(|v| landed.verts().contains(v))
            .copied()
            .collect();
        assert!(
            !shared.is_empty(),
            "the landing shares a face with the seed"
        );
        assert_eq!(
            rows.rank_of(&shared),
            rows.width() - 2,
            "the shared face is a true ridge"
        );
        assert!(
            shared.len() >= cand.len(),
            "the proposal was contained in the ridge"
        );
        // the listing agrees with the search: the landing is one of the classes
        let landed_canonical =
            canonical_mask_hybrid(2, 2, 2, 3, &tight_mask(landed.verts(), rows.count()));
        assert!(
            class_canonicals.contains(&landed_canonical),
            "the landing is not one of the walk's classes"
        );
        assert_ne!(landed.verts(), seed.verts(), "the swing moved the face");
        crossings += 1;
        ridge_sizes.push(shared.len());
        if !landings.iter().any(|l| l.as_slice() == landed.verts()) {
            landings.push(landed.verts().to_vec());
        }
    }
    eprintln!(
        "rung B: {crossings} certified crossing(s), {} distinct landing(s), shared-ridge sizes {ridge_sizes:?}",
        landings.len()
    );
    assert!(
        crossings >= 1,
        "the template facet crosses at least one true ridge"
    );

    // the two-hop program: hop 2's operands are certified against hop 1's
    // landing, not the seed — the program counter is real
    let hop1 = Face::certify(&rows, landings[0].clone()).expect("the first landing re-certifies");
    let mut hopped = false;
    for cand in hop1.ridge_candidates(3) {
        let ridge = match Ridge::of(&hop1, cand) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let Ok(trace) = execute_pivot(&hop1, &ridge) else {
            continue;
        };
        let landed_canonical = canonical_mask_hybrid(
            2,
            2,
            2,
            3,
            &tight_mask(trace.neighbour.verts(), rows.count()),
        );
        assert!(
            class_canonicals.contains(&landed_canonical),
            "the second landing is not one of the walk's classes"
        );
        hopped = true;
        eprintln!(
            "rung B: a two-hop program — seed (m {}) -> hop 1 (m {}) -> hop 2 (m {})",
            seed.verts().len(),
            hop1.verts().len(),
            trace.neighbour.verts().len()
        );
        break;
    }
    assert!(hopped, "the program walked a second certified hop");
}

/// One scenario's tour measurement: the seed's direct class reach, and the
/// depth-first route's outcome.
struct TourReceipt {
    done: bool,
    path: Vec<(usize, usize)>,
    seed_reaches: Vec<(usize, usize)>,
    class_count: usize,
}

fn tour_classes(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    ray_cap: usize,
    use_dd: bool,
) -> TourReceipt {
    let rows = Rows::of_scenario(sa, oa, sb, ob).expect("the scenario certifies");
    let report = walk_classes(sa, oa, sb, ob, ray_cap, HoloPolicy::Auto, None).expect("the walk");
    let class_canonicals: Vec<Vec<u64>> = report
        .masks
        .iter()
        .map(|mk| canonical_mask_hybrid(sa, oa, sb, ob, mk))
        .collect();
    let classify = |verts: &[usize]| -> Option<usize> {
        let mk = tight_mask(verts, rows.count());
        class_canonicals
            .iter()
            .position(|c| *c == canonical_mask_hybrid(sa, oa, sb, ob, &mk))
    };

    // the seed: the template class's representative, m = 2q^2
    let template_m = 2 * ob * ob;
    let seed = Face::certify(&rows, verts_of(&class_rep(&report, template_m)))
        .expect("the seed certifies");
    let seed_class = classify(seed.verts()).expect("the seed classifies");

    // a frame: the facet we hop from, with its executing landings — one per
    // reachable class, computed once — and how many were tried
    struct Frame {
        landings: Vec<(usize, Vec<usize>)>,
        next: usize,
    }
    let build_frame = |verts: &[usize]| -> Frame {
        let face = Face::certify(&rows, verts.to_vec()).expect("the frontier certifies");
        let candidates = if use_dd {
            // the complete ridge set: the flat double description, the leaf
            // the ADM's descent also lands on
            rows.ridges_of(face.verts())
        } else {
            face.ridge_candidates(3)
        };
        let mut landings: Vec<(usize, Vec<usize>)> = Vec::new();
        for cand in candidates {
            let Ok(ridge) = Ridge::of(&face, cand.clone()) else {
                continue;
            };
            let Ok(trace) = execute_pivot(&face, &ridge) else {
                continue;
            };
            if let Some(cid) = classify(trace.neighbour.verts()) {
                if !landings.iter().any(|(c, _)| *c == cid) {
                    landings.push((cid, trace.neighbour.verts().to_vec()));
                }
            }
        }
        Frame { landings, next: 0 }
    };

    // the tour: a depth-first route over the class graph, backtracking when
    // a frontier is exhausted; the path is the program listing
    let seed_frame = build_frame(seed.verts());
    let seed_reaches: Vec<(usize, usize)> = seed_frame
        .landings
        .iter()
        .map(|(c, v)| (*c, v.len()))
        .collect();
    eprintln!(
        "rung C ({sa},{oa},{sb},{ob}): the seed (m {template_m}, class {seed_class}) reaches directly: {}",
        seed_reaches
            .iter()
            .map(|(c, m)| format!("class {c} (m {m})"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut stack: Vec<Frame> = vec![seed_frame];
    let mut path: Vec<(usize, usize)> = Vec::new();
    let mut budget = 12usize;
    let mut done = false;
    while let Some(frame) = stack.last_mut() {
        if done || budget == 0 {
            break;
        }
        let mut on_path: Vec<usize> = vec![seed_class];
        on_path.extend(path.iter().map(|(c, _)| *c));
        let mut took = false;
        while frame.next < frame.landings.len() {
            let (cid, verts) = frame.landings[frame.next].clone();
            frame.next += 1;
            if !on_path.contains(&cid) {
                path.push((cid, verts.len()));
                budget -= 1;
                eprintln!(
                    "rung C ({sa},{oa},{sb},{ob}): hop {} -> class {cid} (m {})",
                    path.len(),
                    verts.len()
                );
                stack.push(build_frame(&verts));
                took = true;
                break;
            }
        }
        if !took {
            // this frontier is exhausted: backtrack, un-taking its hop
            stack.pop();
            if !path.is_empty() && stack.len() == path.len() {
                path.pop();
            }
            continue;
        }
        let mut all: Vec<usize> = vec![seed_class];
        all.extend(path.iter().map(|(c, _)| *c));
        all.sort_unstable();
        all.dedup();
        if all.len() == class_canonicals.len() {
            done = true;
        }
    }
    eprintln!(
        "rung C ({sa},{oa},{sb},{ob}): the tour {} — {} certified instruction(s) on the taken path",
        if done {
            "closed"
        } else {
            "stalled at the drop cap"
        },
        path.len()
    );
    TourReceipt {
        done,
        path,
        seed_reaches,
        class_count: class_canonicals.len(),
    }
}

#[test]
fn a_bounded_program_tours_every_class() {
    // rung C's germ: the class tour. From one seed facet, a bounded program
    // of certified pivot instructions visits every class of the scenario —
    // the moves stay within a class (bit routing), the pivots cross classes
    // (the arithmetic), and the class spectrum unfolds from one seed by
    // listing. The committed rungs are the ones the lean route closes.
    for (sa, oa, sb, ob, ray_cap, classes) in [(2, 2, 2, 2, 1_000, 2usize), (2, 2, 2, 3, 5_000, 2)]
    {
        let receipt = tour_classes(sa, oa, sb, ob, ray_cap, false);
        assert_eq!(receipt.class_count, classes, "the census's class count");
        assert!(
            receipt.done,
            "the bounded program must tour every class at this rung"
        );
        assert!(
            receipt.path.len() >= classes - 1,
            "at best one hop per new class"
        );
    }
}

#[test]
fn the_fourth_rungs_adjacency_is_measured_not_promised() {
    // the measured boundary: at (2,2,2,4) the template facet's drop-3 class
    // adjacency is exactly the positivity class, and the route stalls there —
    // the remaining classes live past the m = 4q^2 - 2q facets' ridges, which
    // run beyond the drop cap. The ADM's recursive descent is the named unlock.
    // Gated like the laws battery's wide rungs: LAWS_FULL=1 runs it.
    if std::env::var("LAWS_FULL").is_err() {
        eprintln!("skipped: LAWS_FULL gates the wide rungs");
        return;
    }
    let receipt = tour_classes(2, 2, 2, 4, 20_000, false);
    assert_eq!(receipt.class_count, 4, "the census's class count");
    assert_eq!(
        receipt.seed_reaches.len(),
        1,
        "the template's drop-3 reach is exactly one class: {:?}",
        receipt.seed_reaches
    );
    assert_eq!(
        receipt.seed_reaches[0].1, 56,
        "the reached class is the positivity family at m = 4q^2 - 2q"
    );
    assert!(
        !receipt.done,
        "the drop-cap route is not the whole story — the ADM descent is"
    );
}

#[test]
fn the_periodic_skeleton_is_closed_form() {
    // the O(1) skeleton, checked against the walked and measured facts
    use maph::search::periodic::*;
    // Gauss's representation numbers at the walked shell radii
    assert_eq!(
        (circle_points(0), circle_points(1)),
        (1, 4),
        "the degenerate circle is one point"
    );
    assert_eq!((circle_points(2), circle_points(3)), (4, 4));
    assert_eq!(circle_points(4), 4, "16 = 0²+4² only");
    assert_eq!(circle_points(5), 12, "25 = 0²+5² and 3²+4²: 4 + 8");
    assert_eq!(
        circle_points(7),
        4,
        "49: the axis points only — 7 ≡ 3 mod 4 cancels"
    );
    // the torus wrap: capacity halves at the Nyquist radius, zero past it
    assert_eq!(torus_shell_capacity(8, 0), 1);
    assert_eq!(
        torus_shell_capacity(8, 4),
        2,
        "(±4,0) and (0,±4) self-coincide mod 8"
    );
    assert_eq!(torus_shell_capacity(8, 5), 0, "past the Nyquist radius");
    assert_eq!(torus_shell_capacity(4, 2), 2, "q=4's top ring");
    // the walked table (the aufbau scan, 2026-12-27): q=8's shells 0..4
    let caps: Vec<i64> = (0..5).map(|r| torus_shell_capacity(8, r)).collect();
    assert_eq!(caps, vec![1, 4, 4, 4, 2]);
    // the width law and the accumulator, against the walked ledger
    assert_eq!(
        (2..=8).map(legal_modes).collect::<Vec<_>>(),
        vec![9, 15, 21, 27, 33, 39, 45]
    );
    let walked: Vec<usize> = (2..=8).map(families).collect();
    assert_eq!(
        walked,
        vec![2, 2, 4, 4, 7, 7, 11],
        "the walked ledger [2,2,4,4,7,7,11]"
    );
}

#[test]
fn the_facet_ray_computes_and_recertifies() {
    // rung E's handoff: the facet's exposing ray, computed exactly from the
    // tight rows, re-certified by its own zero set — the ray's face IS the
    // facet, and the ray is positive at every vertex outside it
    let rows = Rows::of_scenario(2, 2, 2, 2).expect("the scenario certifies");
    let report = walk_classes(2, 2, 2, 2, 1_000, HoloPolicy::Auto, None).expect("the walk");
    let seed = Face::certify(&rows, verts_of(&chsh_rep(&report))).expect("the seed certifies");
    let (ray, den) = rows.facet_ray(seed.verts()).expect("the ray computes");
    assert!(den > 0, "the ray's denominator is positive");

    let mut zero: Vec<usize> = Vec::new();
    for v in 0..rows.count() {
        let s = maph::search::integer_rows::dot_int(&ray, rows.row(v));
        if s == 0 {
            zero.push(v);
        } else {
            assert!(s > 0, "the exposing ray is positive outside the facet");
        }
    }
    let mut face_verts = seed.verts().to_vec();
    face_verts.sort_unstable();
    zero.sort_unstable();
    assert_eq!(face_verts, zero, "the ray's zero set is the facet");
    Face::certify(&rows, zero).expect("the ray's zero set re-certifies");
}

#[test]
fn the_fourth_rungs_tour_closes_through_the_double_description() {
    // the unlock, measured: with the complete ridge sets from the flat double
    // description — the leaf the ADM's descent also lands on — the fourth
    // rung's class tour closes where the bounded drops stalled. Gated like
    // the laws battery's wide rungs: LAWS_FULL=1 runs it.
    if std::env::var("LAWS_FULL").is_err() {
        eprintln!("skipped: LAWS_FULL gates the wide rungs");
        return;
    }
    let receipt = tour_classes(2, 2, 2, 4, 20_000, true);
    assert_eq!(receipt.class_count, 4, "the census's class count");
    assert!(
        receipt.done,
        "the DD-supplied tour must close at the fourth rung"
    );
    assert!(
        receipt.path.len() >= 3,
        "at best one hop per new class, three new ones here: {:?}",
        receipt.path
    );
}
