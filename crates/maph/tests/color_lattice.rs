use maph::structure::color_lattice::*;
use maph::structure::su3::{Monomial, TheMonomialGroupCloses};
use maph::structure::triangular::Triangular;

fn clock_power(k: usize) -> Monomial {
    let c = Monomial::clock();
    match k % 3 {
        0 => Monomial::identity(),
        1 => c,
        _ => c.mul(&c),
    }
}

fn lcg(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*seed >> 33) % 27) as usize
}

fn disordered<const N: usize>(seed0: u64) -> ColorLinks<N> {
    let elements = TheMonomialGroupCloses::elements();
    let mut seed = seed0;
    let n = N * N;
    ColorLinks {
        one: (0..n).map(|_| elements[lcg(&mut seed)]).collect(),
        two: (0..n).map(|_| elements[lcg(&mut seed)]).collect(),
        three: (0..n).map(|_| elements[lcg(&mut seed)]).collect(),
    }
}

#[test]
fn the_vacuum_and_the_flat_colouring_are_zero_action() {
    let l = ColorLinks::<24>::vacuum();
    assert_eq!(action(&l), 0, "the vacuum was not zero action");
    assert_eq!(winding_loop(&l, 0), Monomial::identity());
    assert_eq!(winding_loop(&l, 1), Monomial::identity());
    let flat = ColorLinks::<24>::flat_colouring();
    assert_eq!(action(&flat), 0, "the flat colouring was not zero action");
    // 24 = 3*8: the colour closes, so both winding loops are identity
    assert_eq!(winding_loop(&flat, 0), Monomial::identity());
    assert_eq!(winding_loop(&flat, 1), Monomial::identity());
    // every triangle holonomy is the identity
    for y in 0..24 {
        for x in 0..24 {
            assert_eq!(holonomy_up(&flat, x, y), Monomial::identity());
            assert_eq!(holonomy_down(&flat, x, y), Monomial::identity());
        }
    }
    // 256 = 3*85 + 1: the colour slip is a Z/3 centre flux
    let twist = ColorLinks::<256>::flat_colouring();
    assert_eq!(action(&twist), 0, "the twisted colouring was not flat");
    assert_eq!(winding_loop(&twist, 0), clock_power(1), "x winding");
    assert_eq!(winding_loop(&twist, 1), clock_power(2), "y winding");
    assert_eq!(Triangular::<256>::twist(), 1);
}

#[test]
fn the_colouring_is_a_gauge_transform_of_the_vacuum() {
    let mut l = ColorLinks::<12>::vacuum();
    let n = 12usize;
    let mut g = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let c = Triangular::<12>::colour_at(x, y) as usize;
            g.push(clock_power((3 - c) % 3));
        }
    }
    gauge_transform(&mut l, &g);
    assert_eq!(l, ColorLinks::<12>::flat_colouring());
    assert_eq!(action(&l), 0);
}

#[test]
fn the_action_is_gauge_invariant() {
    let mut l = disordered::<12>(0x1234_5678_9abc_def0);
    let a0 = action(&l);
    println!("disordered 12x12 action {a0} (max {})", 9 * 2 * 12 * 12);
    assert!(a0 > 0);
    let elements = TheMonomialGroupCloses::elements();
    let mut seed = 0xfeed_face_dead_beef;
    let n = 12usize;
    let g: Vec<Monomial> = (0..n * n).map(|_| elements[lcg(&mut seed)]).collect();
    let w0 = winding_loop(&l, 0);
    gauge_transform(&mut l, &g);
    assert_eq!(action(&l), a0, "the gauge transform changed the action");
    // the winding loop is conjugated by the gauge at the basepoint
    let g0 = g[0];
    let expect = g0.mul(&w0).mul(&g0.inverse());
    assert_eq!(
        winding_loop(&l, 0),
        expect,
        "the winding loop was not conjugated"
    );
}

#[test]
fn a_greedy_sweep_lowers_the_action_to_a_local_minimum() {
    let mut l = disordered::<12>(0x0bad_f00d_1234_5678);
    let a0 = action(&l);
    let moved = relax_sweep(&mut l);
    let a1 = action(&l);
    println!("greedy 12x12: action {a0} -> {a1} (moved {moved})");
    assert!(moved > 0, "the first sweep moved nothing");
    assert!(a1 < a0, "the first sweep did not lower the action");
    // the next sweep is frozen: no single-link move lowers it further
    assert_eq!(relax_sweep(&mut l), 0, "a second sweep moved a link");
    assert_eq!(action(&l), a1);
}

#[test]
fn the_sweep_leaves_the_flat_sector_alone() {
    let mut flat = ColorLinks::<24>::flat_colouring();
    assert_eq!(relax_sweep(&mut flat), 0, "the flat sector was disturbed");
    assert_eq!(flat, ColorLinks::<24>::flat_colouring());
    let mut vac = ColorLinks::<12>::vacuum();
    assert_eq!(relax_sweep(&mut vac), 0, "the vacuum was disturbed");
}

#[test]
fn a_single_link_defect_is_healed_by_one_sweep() {
    // the vacuum with one link multiplied by the shift: what does it cost,
    // and does one sweep heal it?
    let mut l = ColorLinks::<12>::vacuum();
    l.one[(5 * 12 + 5) as usize] = Monomial::shift();
    let a0 = action(&l);
    println!("one-shift-link defect action {a0}");
    assert!(a0 > 0, "the defect cost nothing");
    let moved = relax_sweep(&mut l);
    println!("after one sweep: moved {moved}, action {}", action(&l));
    assert_eq!(
        action(&l),
        0,
        "one sweep did not heal the single-link defect"
    );
}
