//! Where the enumerator stops. Run with `--ignored --nocapture` to see the rungs.

use maph::search::facets::enumerate;
use std::time::Instant;

#[test]
#[ignore]
fn rungs() {
    let cases = [
        (2usize, 2, 2, 2),
        (2, 2, 3, 2),
        (2, 3, 2, 2),
        (2, 4, 2, 2),
        (2, 2, 3, 3),
        (2, 3, 2, 3),
        (2, 2, 4, 3),
        (2, 3, 2, 4),
    ];
    for (sa, oa, sb, ob) in cases {
        let start = Instant::now();
        let run = enumerate(sa, oa, sb, ob);
        println!(
            "({sa},{oa},{sb},{ob}): vertices {:>4} dim {:>3} facets {:>6}  {:.2}s",
            run.vertex_count,
            run.affine_dimension,
            run.facets.len(),
            start.elapsed().as_secs_f64()
        );
    }
}
