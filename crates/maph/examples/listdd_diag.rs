// Diagnostic: 2223 in Parity mode with the env-gated dump on, capture stderr.
use maph::search::gale_dd::{AdjacencyMode, DdStats, HoloPolicy, walk_classes_with_mode};
fn main() {
    let mut st = DdStats::default();
    let r = walk_classes_with_mode(
        2,
        2,
        2,
        3,
        100_000,
        HoloPolicy::Auto,
        None,
        AdjacencyMode::Parity,
        Some(&mut st),
    );
    match r {
        Ok(rep) => println!("OK facets={} classes={}", rep.facets, rep.classes.len()),
        Err(e) => println!("ERR {e}"),
    }
}
