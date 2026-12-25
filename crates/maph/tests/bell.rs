//! The Bell type's gates: the compile-time laws and the class sweep's
//! agreement with the walked checkpoints. The dump files live in the
//! playground; the tests skip cleanly when absent (CI).

use maph::search::bell::Bell;

/// The compile-time laws: the class count, the orbits, and the shape
/// contract — rustc evaluating the binary family's laws for any q.
#[test]
fn the_binary_laws_compile() {
    // the walked ledger, q = 2..9 (the eighth point is the flat-11 court)
    const LEDGER: [(usize, usize); 8] = [
        (2, 2),
        (3, 2),
        (4, 4),
        (5, 4),
        (6, 7),
        (7, 7),
        (8, 11),
        (9, 11),
    ];
    for &(q, classes) in &LEDGER {
        assert_eq!(
            {
                // the associated const via a monomorphised helper
                match q {
                    2 => Bell::<2, 2, 2, 2>::CLASS_COUNT,
                    3 => Bell::<2, 2, 2, 3>::CLASS_COUNT,
                    4 => Bell::<2, 2, 2, 4>::CLASS_COUNT,
                    5 => Bell::<2, 2, 2, 5>::CLASS_COUNT,
                    6 => Bell::<2, 2, 2, 6>::CLASS_COUNT,
                    7 => Bell::<2, 2, 2, 7>::CLASS_COUNT,
                    8 => Bell::<2, 2, 2, 8>::CLASS_COUNT,
                    9 => Bell::<2, 2, 2, 9>::CLASS_COUNT,
                    _ => unreachable!(),
                }
            },
            classes,
            "the class-count law at q={q}"
        );
    }

    // and the compile-time constants, evaluated by rustc itself
    const C8: usize = Bell::<2, 2, 2, 8>::CLASS_COUNT;
    const _: () = assert!(C8 == 11, "the q=8 verdict, compiled");
    const P8: usize = Bell::<2, 2, 2, 8>::ORBIT_POSITIVITY;
    const _: () = assert!(P8 == 64, "the positivity orbit at q=8, compiled");
    const T8: usize = Bell::<2, 2, 2, 8>::ORBIT_TEMPLATE;
    const _: () = assert!(T8 == 512, "the template orbit at q=8, compiled");

    // the group orders against the stabiliser ledger (five points)
    const G: [(usize, usize); 5] = [
        (3, 576),
        (4, 9216),
        (5, 230400),
        (6, 8294400),
        (7, 406425600),
    ];
    for &(q, g) in &G {
        let got = match q {
            3 => Bell::<2, 2, 2, 3>::group_order(),
            4 => Bell::<2, 2, 2, 4>::group_order(),
            5 => Bell::<2, 2, 2, 5>::group_order(),
            6 => Bell::<2, 2, 2, 6>::group_order(),
            7 => Bell::<2, 2, 2, 7>::group_order(),
            _ => unreachable!(),
        };
        assert_eq!(got, g, "the group order at q={q}");
    }
}

/// The action guard: popcount preserved, orbits closed, the tables
/// injective (the construction asserts the latter; this test pins the
/// former — the property whose absence tainted spike 004).
#[test]
fn the_action_preserves_masks() {
    let mach = Bell::<2, 2, 2, 8>::new();
    let seed: Vec<u64> = vec![0xff, 0xff, 0, 0];
    let pop = |m: &[u64]| m.iter().map(|w| w.count_ones()).sum::<u32>();
    for g in mach.generators() {
        let out = mach.apply(&seed, g);
        assert_eq!(pop(&out), pop(&seed), "popcount must be preserved");
    }
    // the orbit stays inside itself (closure = the generators compose to
    // group elements): every generator applied to an orbit member lands
    // back in the orbit
    let orbit = mach.orbit_of(&seed);
    let orbit_set: std::collections::HashSet<u64> = orbit
        .iter()
        .chain(std::iter::once(&seed))
        .map(|m| Bell::<2, 2, 2, 8>::digest(m))
        .collect();
    assert!(
        !orbit.is_empty(),
        "a symmetric seed still has a nontrivial orbit"
    );
    for m in orbit.iter().take(64) {
        for g in mach.generators() {
            let nxt = mach.apply(m, g);
            assert!(
                orbit_set.contains(&Bell::<2, 2, 2, 8>::digest(&nxt)),
                "the orbit must be closed under the generators"
            );
        }
    }
}

fn load_masks(path: &str) -> Option<Vec<Vec<u64>>> {
    let text = std::fs::read_to_string(path).ok()?;
    let masks: Vec<Vec<u64>> = text
        .lines()
        .filter_map(|line| {
            let toks: Vec<&str> = line.split_whitespace().collect();
            if toks.is_empty() {
                return None;
            }
            toks.iter()
                .map(|t| u64::from_str_radix(t, 16).ok())
                .collect::<Option<Vec<u64>>>()
        })
        .collect();
    if masks.is_empty() { None } else { Some(masks) }
}

fn playground(path: &str) -> Option<String> {
    let base = std::env::var("LAWS_CERT_DIR")
        .unwrap_or_else(|_| "/Users/packy/haskell-playground".to_string());
    let full = format!("{base}/{path}");
    if std::path::Path::new(&full).exists() {
        Some(full)
    } else {
        None
    }
}

/// The sweep's agreement with the walks: the (2,2,2,8) dump groups into
/// exactly 11 classes summing to 129,096 — the two-phase walk's verdict,
/// reproduced by the orbit-canonical engine.
#[test]
fn the_sweep_reproduces_the_q8_verdict() {
    let Some(path) = playground("scratch/masks_2228.txt") else {
        eprintln!("skipped: the q=8 dump is not on this machine");
        return;
    };
    let Some(masks) = load_masks(&path) else {
        eprintln!("skipped: the q=8 dump did not parse");
        return;
    };
    assert_eq!(masks.len(), 129096, "the walked facet count");
    let mach = Bell::<2, 2, 2, 8>::new();
    let classes = mach.classes_from_masks(&masks);
    assert_eq!(classes.len(), 11, "the class count");
    let total: usize = classes.iter().map(|&(_, c)| c).sum();
    assert_eq!(total, 129096, "the total");
    // the positivity and template orbits, as the two smallest buckets'
    // floor: 64 and 512 must appear among the bucket sizes
    let sizes: Vec<usize> = classes.iter().map(|&(_, c)| c).collect();
    assert!(sizes.contains(&64), "the positivity orbit (8q = 64)");
    assert!(sizes.contains(&512), "the template orbit (8q^2 = 512)");
}

/// The flat-11 court: the (2,2,2,9) dump groups into 11 classes summing
/// to 520,272 — the nesting law's sharpest prediction, reproduced.
#[test]
fn the_sweep_reproduces_the_q9_flat_verdict() {
    let Some(path) = playground("scratch/masks_2229.txt") else {
        eprintln!("skipped: the q=9 dump is not on this machine");
        return;
    };
    let Some(masks) = load_masks(&path) else {
        eprintln!("skipped: the q=9 dump did not parse");
        return;
    };
    assert_eq!(masks.len(), 520272, "the probe's facet count");
    let mach = Bell::<2, 2, 2, 9>::new();
    let classes = mach.classes_from_masks(&masks);
    assert_eq!(classes.len(), 11, "the flat-11 registration");
    let total: usize = classes.iter().map(|&(_, c)| c).sum();
    assert_eq!(total, 520272, "the total");
    let sizes: Vec<usize> = classes.iter().map(|&(_, c)| c).collect();
    assert!(sizes.contains(&72), "the positivity orbit (8q = 72)");
    assert!(sizes.contains(&648), "the template orbit (8q^2 = 648)");
}
