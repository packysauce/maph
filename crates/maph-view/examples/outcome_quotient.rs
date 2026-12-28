//! Outcome quotients of the 34 quat-rung class masks: one line per class with its
//! effective-alphabet partition, the smaller-torus slice it pulls back from, and the
//! 10 + 13 + 10 + 1 census by effective outcome count.
//!
//! Run: `cargo run --release -p maph-view --example outcome_quotient [-- <checkpoint>]`

use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::quotient::{
    QuotientSlice, effective_outcomes, outcome_partitions, pullback_mask, quotient_slice,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn fmt_blocks(blocks: &[Vec<usize>]) -> String {
    blocks
        .iter()
        .map(|b| b.iter().map(|o| o.to_string()).collect::<Vec<_>>().join(""))
        .collect::<Vec<_>>()
        .join("|")
}

fn fmt_slice(slice: &QuotientSlice) -> String {
    let words: Vec<String> = slice.words.iter().map(|w| format!("{w:016x}")).collect();
    let cells = slice.rows * slice.cols;
    let mut bits = String::new();
    if cells <= 64 {
        for r in 0..slice.rows {
            if r > 0 {
                bits.push('/');
            }
            for c in 0..slice.cols {
                bits.push(if slice.bit(r, c) { '1' } else { '0' });
            }
        }
    }
    if bits.is_empty() {
        format!(
            "q={}x{}={} slice={}/{} words=[{}]",
            slice.rows,
            slice.cols,
            cells,
            slice.popcount(),
            cells,
            words.join(",")
        )
    } else {
        format!(
            "q={}x{}={} slice={}/{} bits={} word=0x{:x}",
            slice.rows,
            slice.cols,
            cells,
            slice.popcount(),
            cells,
            bits,
            slice.words.first().copied().unwrap_or(0)
        )
    }
}

fn main() {
    let path: PathBuf = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks")
        });
    if !path.exists() {
        println!("(no checkpoint at {})", path.display());
        return;
    }
    let (scenario, _rays, masks) = parse_checkpoint_file(&path).expect("checkpoint parses");
    println!(
        "== outcome quotients: scenario {:?}, {} classes, {} vertices ==",
        scenario,
        masks.len(),
        maph::search::quotient::vertex_count(scenario)
    );
    let mut full = Vec::new();
    let mut mixed = Vec::new();
    let mut binary = Vec::new();
    let mut positivity = Vec::new();
    let mut groups: BTreeMap<Vec<u64>, Vec<usize>> = BTreeMap::new();
    let mut pullback_ok = 0usize;
    for (ci, mask) in masks.iter().enumerate() {
        let parts = outcome_partitions(mask, scenario);
        let eff = effective_outcomes(&parts);
        let slice =
            quotient_slice(mask, scenario, &parts).expect("mask is constant on coarse cells");
        if &pullback_mask(&slice, scenario) == mask {
            pullback_ok += 1;
        }
        let block_text: Vec<String> = parts.iter().map(|b| fmt_blocks(b)).collect();
        println!(
            "c{:<2} eff[{}] blocks [{}] {}",
            ci,
            eff.iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join(","),
            block_text.join("; "),
            fmt_slice(&slice)
        );
        let eff_slice = slice.effective.as_slice();
        if eff_slice == [4, 4, 4, 4] {
            full.push(ci);
        } else if eff_slice == [2, 2, 2, 2] {
            binary.push(ci);
            groups.entry(slice.words.clone()).or_default().push(ci);
        } else if eff_slice == [1, 2, 1, 2] {
            positivity.push(ci);
            groups.entry(slice.words.clone()).or_default().push(ci);
        } else {
            mixed.push(ci);
            groups.entry(slice.words.clone()).or_default().push(ci);
        }
    }
    println!(
        "\nlift census: full-4 {} + mixed-3 {} + binary {} + positivity {} = {}",
        full.len(),
        mixed.len(),
        binary.len(),
        positivity.len(),
        masks.len()
    );
    println!("full-4      {full:?}");
    println!("binary-2    {binary:?}");
    println!("positivity  {positivity:?}");
    println!("mixed-3     {mixed:?}");
    println!("pullback exact: {pullback_ok}/{}", masks.len());
    println!("shared quotient slices (identical words across lifted classes):");
    for (words, ids) in &groups {
        println!(
            "  classes {ids:?} words {:?}",
            words.iter().map(|w| format!("{w:x}")).collect::<Vec<_>>()
        );
    }
}
