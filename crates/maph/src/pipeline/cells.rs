//! A cellular automaton step: rule 90, written in the same vocabulary as Maxwell's equations.
//!
//! This row exists to mark where the "Bresenham feel" of the field picture comes from. At Courant number **1** in one
//! dimension the wave is an *exact shift*: one cell per step, no dispersion, no change of shape, so the energy's
//! worldline is the lattice line `x = ±t`. That is the line Bresenham draws — one axis stepped per unit of the other.
//!
//! Rule 90 is the same kind of object taken to its end: each cell is the XOR of its two neighbours, linear over
//! GF(2), and its space-time picture is the Sierpinski triangle. XOR is `a + b - 2ab` on the values 0 and 1, so the
//! step needs **no new operation** — `add`, `mul` and a literal, which the vocabulary already has.

use crate::rewrite::{ADD, BodyGraph, MUL, NEG, Parameter, Source, VAR};
use crate::step::{Step, ToStep};

/// Rule 90: each cell takes the XOR of its two neighbours.
pub struct Rule90;

impl ToStep for Rule90 {
    const STEP: Step = Step {
        name: "cells.rule90",
        build: build,
    };
}

#[cfg(feature = "registry")]
inventory::submit! {
    <Rule90 as ToStep>::STEP
}

/// `left + right - 2 * left * right`, which is XOR when both operands are bits.
fn build() -> BodyGraph {
    let mut graph = BodyGraph::new();
    let left = graph.add_parameter(Parameter {
        name: "left",
        algebra: "Real",
    });
    let right = graph.add_parameter(Parameter {
        name: "right",
        algebra: "Real",
    });
    let read =
        |graph: &mut BodyGraph, index: u8| graph.add_node(&VAR, vec![Source::Parameter(index)]);
    let l = read(&mut graph, left);
    let r = read(&mut graph, right);
    let sum = graph.add_node(&ADD, vec![Source::Node(l), Source::Node(r)]);
    let product = graph.add_node(&MUL, vec![Source::Node(l), Source::Node(r)]);
    let doubled = graph.add_node(&MUL, vec![Source::Node(product), Source::Fixed(2)]);
    let negated = graph.add_node(&NEG, vec![Source::Node(doubled)]);
    graph.output = graph.add_node(&ADD, vec![Source::Node(sum), Source::Node(negated)]);
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One cell per row, thirty-two rows: the live cells of row `n` are `2^popcount(n)`, which is the triangle.
    #[test]
    fn rule_ninety_draws_the_sierpinski_triangle() {
        let step = <Rule90 as ToStep>::STEP;
        let width = 65usize;
        let mut row = vec![0.0f32; width];
        row[width / 2] = 1.0;

        let mut rows = Vec::new();
        for _ in 0..32 {
            rows.push(row.clone());
            let mut next = vec![0.0f32; width];
            for cell in 0..width {
                let left = row[(cell + width - 1) % width];
                let right = row[(cell + 1) % width];
                next[cell] = step.evaluate(&[left, right]).expect("a step");
            }
            row = next;
        }

        for (index, row) in rows.iter().enumerate() {
            let live = row.iter().filter(|value| **value > 0.5).count();
            assert_eq!(
                live,
                1usize << index.count_ones(),
                "row {index} has {live} live cells, and the triangle says {}",
                1usize << index.count_ones()
            );
            assert!(
                row.iter().all(|value| *value == 0.0 || *value == 1.0),
                "row {index} left the bits"
            );
        }

        for row in &rows[..16] {
            let line: String = row
                .iter()
                .map(|value| if *value > 0.5 { '#' } else { '.' })
                .collect();
            println!("{line}");
        }
    }

    #[test]
    fn the_emitted_wgsl_parses() {
        let body = <Rule90 as ToStep>::STEP.wgsl().expect("a shader");
        let module = format!(
            "{body}\n@compute @workgroup_size(1)\nfn main() {{\n    _ = emitted(1.0, 0.0);\n}}\n"
        );
        naga::front::wgsl::parse_str(&module).expect("the emitted WGSL parses");
    }
}
