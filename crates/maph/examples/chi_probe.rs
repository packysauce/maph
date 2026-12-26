//! The χ measurement probe: the growth curve of the span lattice on
//! prefixes of the q=3 Gale matrix. The blind run died with no telemetry;
//! this one reports spans seen, memo hits, and time per prefix length.

use maph::number::Frac;

fn main() {
    let vertices = maph::search::facets::behaviours(2, 2, 2, 3);
    let (coords, _) = maph::search::facets::affine_coordinates(&vertices);
    let hom_rows: Vec<Vec<Frac>> = coords
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let gale = maph::search::gale_dd::gale_constraints(&hom_rows);
    let k = gale.len();
    let m = gale.first().map(|r| r.len()).unwrap_or(0);
    println!("k={k} m={m}");
    let mut prev_spans = 0usize;
    for prefix in (8..=m).step_by(4) {
        let cut: Vec<Vec<i128>> = gale
            .iter()
            .map(|row| row[..prefix.min(m)].to_vec())
            .collect();
        let t0 = std::time::Instant::now();
        let (poly, spans, hits) = maph::search::arrangement::characteristic_polynomial_stats(&cut);
        let dt = t0.elapsed().as_secs_f64();
        let growth = if prev_spans > 0 {
            format!("x{:.2}", spans as f64 / prev_spans as f64)
        } else {
            "-".to_string()
        };
        println!(
            "prefix={prefix:3}  spans={spans:9}  hits={hits:10}  growth={growth:8}  {dt:7.2}s  chi(-1)={}",
            maph::search::arrangement::chi_at_minus_one(&poly)
        );
        prev_spans = spans;
        if dt > 20.0 {
            println!("the curve is steep enough; stopping the sweep here");
            break;
        }
    }
}
