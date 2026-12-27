//! The rung-12 census, mace edition: hunt a seed budget at (2,2,2,12),
//! certify every strike over Q(zeta_12), and classify by the marginal
//! orbit signature (Theorem B) — the class count is the judgment.
//!
//! The pre-registered numbers riding this run:
//!   * 17 classes: the birth law's pulse at q = 11 + 1 (15 born + 2 reserved)
//!   * ~35,028,253 facets: the growth law's next rung
//!   * neither: the silence-pulse rhythm needs surgery
//!
//! The mace never materializes the DD's intermediate ray set, so the wall
//! that killed the walk at DD step 409 is not on this path.

use maph::number::frac::Frac;
use maph::search::mace::Tower;

/// The facet's homogenized ray: (c, b) over the raw strategy vertices.
fn ray_of(f: &maph::search::mace::Facet) -> Vec<i128> {
    let mut r = f.c.clone();
    r.push(f.b);
    r
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// The marginal orbit signature (Theorem B): the sorted multiset of the
/// per-party marginals of the vertex-value function, up to common sign.
/// The vertex-value function is f(v) = ray . (v, 1); the coordinate layout
/// is behaviours' own: cell(x, y, a, b) = ((x*2 + y)*2 + a)*q + b.
fn signature(ray: &[i128], q: usize) -> String {
    let m = ray.len() - 1;
    let cell = |x: usize, y: usize, a: usize, b: usize| ((x * 2 + y) * 2 + a) * q + b;
    let f = |idx: usize| -> Frac { Frac::new(ray[idx], 1) };
    let last = Frac::new(ray[m], 1);
    let mut amarg: Vec<Frac> = Vec::new();
    for x in 0..2 {
        for a in 0..2 {
            let mut s = last;
            for y in 0..2 {
                for b in 0..q {
                    s = s + f(cell(x, y, a, b));
                }
            }
            amarg.push(s);
        }
    }
    let mut bmarg: Vec<Frac> = Vec::new();
    for y in 0..2 {
        for b in 0..q {
            let mut s = last;
            for x in 0..2 {
                for a in 0..2 {
                    s = s + f(cell(x, y, a, b));
                }
            }
            bmarg.push(s);
        }
    }
    let mut a_sorted = amarg.clone();
    let mut b_sorted = bmarg.clone();
    a_sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
    b_sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let norm = |vals: &[Frac]| -> Vec<i128> {
        let l = vals
            .iter()
            .map(|x| x.denominator())
            .fold(1i128, |a, b| a * b / gcd(a, b));
        let ints: Vec<i128> = vals
            .iter()
            .map(|x| ((*x) * Frac::new(l, 1)).numerator())
            .collect();
        let sign = ints
            .iter()
            .find(|x| **x != 0)
            .map(|x| if *x < 0 { -1 } else { 1 });
        match sign {
            Some(-1) => ints.iter().map(|x| -x).collect(),
            _ => ints,
        }
    };
    format!("A{:?}|B{:?}", norm(&a_sorted), norm(&b_sorted))
}

fn main() {
    let t = Tower::<12, 96>::new();
    println!(
        "rung 12: {} vertices, affine dim {}, the wall's rung on the mace's path",
        t.verts.len(),
        t.dim
    );
    let budget = 48usize;
    let scale = 0i128; // the refined hunter needs no rounding hand-off
    let _ = scale;
    let mut strikes_vec: Vec<(maph::search::mace::Facet, maph::search::mace::FacetCert)> =
        Vec::new();
    let mut refusals: Vec<String> = Vec::new();
    for seed in 0..budget {
        let dir = maph::search::mace::seed_direction(&t, seed);
        match maph::search::mace::swing_refined::<12, 96>(&t, &dir, 32) {
            Ok(pair) => strikes_vec.push(pair),
            Err(e) => refusals.push(format!("seed {seed}: {e}")),
        }
    }
    for r in &refusals {
        println!("refused: {r}");
    }
    let mut classes: Vec<String> = Vec::new();
    let mut strikes = 0usize;
    for (seed, (facet, cert)) in strikes_vec.iter().enumerate() {
        strikes += 1;
        let sig = signature(&ray_of(facet), 12);
        if !classes.contains(&sig) {
            classes.push(sig.clone());
            println!(
                "strike {seed:3}: NEW CLASS {} of {}  (hits {})",
                classes.len(),
                classes.len(),
                cert.hits
            );
        } else {
            println!("strike {seed:3}: certified, known class");
        }
    }
    println!(
        "=== the rung-12 receipt: {strikes} certified strikes, {} refusals, {} distinct classes ===",
        budget - strikes,
        classes.len()
    );
    println!("=== the prediction on trial: 17 (the birth law's pulse) ===");
}
