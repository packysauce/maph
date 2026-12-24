//! The census's own measurements, pinned on hand-built masks whose structure
//! is known by construction.

/// A mask from (row, col) cells, sixteen-by-sixteen.
fn mask_from(cells: &[(usize, usize)]) -> Vec<u64> {
    let mut words = vec![0u64; 4];
    for &(r, c) in cells {
        let v = r * 16 + c;
        words[v / 64] |= 1 << (v % 64);
    }
    words
}

fn popcount(words: &[u64]) -> usize {
    words.iter().map(|w| w.count_ones() as usize).sum()
}

#[test]
fn the_containment_defect_counts_bits_outside() {
    let a = mask_from(&[(0, 0), (0, 1), (1, 0)]);
    let b = mask_from(&[(0, 0), (0, 1)]);
    assert_eq!(maph::search::census::containment_defect(&a, &b), 1);
    assert_eq!(maph::search::census::containment_defect(&b, &a), 0);
    assert_eq!(maph::search::census::containment_defect(&b, &b), 0);
}

#[test]
fn a_full_grid_covers_in_one_rectangle_and_a_diagonal_shatters() {
    let full: Vec<(usize, usize)> = (0..16).flat_map(|r| (0..16).map(move |c| (r, c))).collect();
    assert_eq!(maph::search::census::rectangle_cover(&full), 1);
    let diagonal: Vec<(usize, usize)> = (0..16).map(|i| (i, i)).collect();
    assert_eq!(maph::search::census::rectangle_cover(&diagonal), 16);
    // everything minus a four-by-four corner block: two rectangles
    let mut core = Vec::new();
    for r in 0..16 {
        for c in 0..16 {
            if !(r < 4 && c >= 12) {
                core.push((r, c));
            }
        }
    }
    assert_eq!(maph::search::census::rectangle_cover(&core), 2);
}

#[test]
fn the_flag_trit_reading_is_perfect_on_cycle_blind_masks() {
    // cycle-blind: tight on full outcome orbits at anchor zero (rows: whole
    // grid; the reading is over the row coordinate's strategy blocks)
    let mut blind = Vec::new();
    for col in 0..16 {
        for high in 0..4 {
            for o in [1usize, 2, 3] {
                blind.push((high * 4 + o, col));
            }
        }
    }
    // this mask is tight on every strategy whose low digit is cycled, all
    // anchors close it perfectly on the row coordinate
    let reading = maph::search::census::trit_reading(&blind, 0, 'a');
    assert_eq!(reading.closed, reading.total);
    assert_eq!(reading.closure(), 1.0);
}

#[test]
fn the_phase_cells_flag_discriminating_blocks() {
    // phase-resolved: one block partially tight at the low digit
    let mut resolved = Vec::new();
    for col in 0..16 {
        for high in 0..4 {
            resolved.push((high * 4 + 1, col));
        }
    }
    let reading = maph::search::census::trit_reading(&resolved, 0, 'a');
    assert!(
        reading.closed < reading.total,
        "a partial orbit must not close"
    );
    assert_eq!(reading.total, 64);
}

#[test]
fn the_census_reports_the_aggregate_hierarchy() {
    // a core: everything minus a corner block; a subnet: the core minus a
    // trit orbit; an outsider: a diagonal
    let mut core = Vec::new();
    for r in 0..16 {
        for c in 0..16 {
            if !(r < 4 && c >= 12) {
                core.push((r, c));
            }
        }
    }
    let mut subnet = core.clone();
    subnet.retain(|&(r, c)| !(r == 6 && c < 4));
    let diagonal: Vec<(usize, usize)> = (0..16).map(|i| (i, i)).collect();
    let core_m = mask_from(&core);
    let subnet_m = mask_from(&subnet);
    let outsider_m = mask_from(&diagonal);
    let report =
        maph::search::census::census(&[core_m.clone(), subnet_m.clone(), outsider_m.clone()]);
    assert_eq!(report.classes.len(), 3);
    assert_eq!(report.classes[0].m, 240);
    let subnet_row = &report.classes[1];
    let inside_core = subnet_row
        .inside
        .iter()
        .find(|&&(id, _)| id == 1)
        .expect("the subnet sits inside the core");
    assert_eq!(
        inside_core.1, 0,
        "a strict subnet carries zero bits outside its aggregate"
    );
    assert_eq!(
        maph::search::census::containment_defect(&core_m, &subnet_m),
        4,
        "the subnet drops one trit orbit of four cells from the core"
    );
    // the core contains the subnet; the diagonal contains nobody
    assert!(report.contains.iter().any(|&(id, _)| id == 1));
    assert!(!report.contains.iter().any(|&(id, _)| id == 3));
    // the core is trit-blind on both coordinates
    assert_eq!(report.classes[0].trit_a.closure(), 1.0);
    assert_eq!(report.classes[0].trit_b.closure(), 1.0);
}
