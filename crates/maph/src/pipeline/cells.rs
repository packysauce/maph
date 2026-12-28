//! Cellular automaton steps: rule 90 and its non-linear twin rule 110, in the same vocabulary as
//! Maxwell's equations.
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

/// Rule 110: `center OR right`, unless all three cells are live.
///
/// Rule 90 above is linear over GF(2); rule 110 is the non-linear twin. Its algebraic normal form
/// over GF(2) is `right XOR center XOR (center AND right) XOR (left AND center AND right)`: the
/// first two monomials are the linear half, and the degree-3 monomial is what no affine combination
/// of the inputs can produce — rule 90 sits inside the linear world, this row provably does not.
/// On the integers the same function closes as `center + right - center*right - left*center*right`
/// — `(center OR right) AND NOT (left AND center AND right)` when the inputs are bits — so the
/// step needs no constant and no new operation, and every intermediate is an integer in -1..=2,
/// which f32 holds exactly on {0,1}.
pub struct Rule110;

impl ToStep for Rule110 {
    const STEP: Step = Step {
        name: "cells.rule110",
        build: build_rule_one_ten,
    };
}

#[cfg(feature = "registry")]
inventory::submit! {
    <Rule110 as ToStep>::STEP
}

/// `center + right - center * right - left * center * right`.
fn build_rule_one_ten() -> BodyGraph {
    let mut graph = BodyGraph::new();
    let left = graph.add_parameter(Parameter {
        name: "left",
        algebra: "Real",
    });
    let center = graph.add_parameter(Parameter {
        name: "center",
        algebra: "Real",
    });
    let right = graph.add_parameter(Parameter {
        name: "right",
        algebra: "Real",
    });
    let read =
        |graph: &mut BodyGraph, index: u8| graph.add_node(&VAR, vec![Source::Parameter(index)]);
    let l = read(&mut graph, left);
    let c = read(&mut graph, center);
    let r = read(&mut graph, right);
    let sum = graph.add_node(&ADD, vec![Source::Node(c), Source::Node(r)]);
    let product = graph.add_node(&MUL, vec![Source::Node(c), Source::Node(r)]);
    let negated = graph.add_node(&NEG, vec![Source::Node(product)]);
    let either = graph.add_node(&ADD, vec![Source::Node(sum), Source::Node(negated)]);
    let chain = graph.add_node(&MUL, vec![Source::Node(l), Source::Node(c)]);
    let all_three = graph.add_node(&MUL, vec![Source::Node(chain), Source::Node(r)]);
    let all_three_negated = graph.add_node(&NEG, vec![Source::Node(all_three)]);
    graph.output = graph.add_node(
        &ADD,
        vec![Source::Node(either), Source::Node(all_three_negated)],
    );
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

    /// All eight neighbourhoods, straight from the rule-110 table: bit `4*left + 2*center + right`
    /// of 110. The table is exhaustive on {0,1}^3, so this pins the step completely.
    #[test]
    fn rule_one_ten_matches_the_table() {
        let step = <Rule110 as ToStep>::STEP;
        for &left in &[0.0f32, 1.0] {
            for &center in &[0.0f32, 1.0] {
                for &right in &[0.0f32, 1.0] {
                    let index = (4.0 * left + 2.0 * center + right) as u32;
                    let expected = ((110u32 >> index) & 1) as f32;
                    let value = step.evaluate(&[left, center, right]).expect("a step");
                    assert_eq!(
                        value, expected,
                        "left {left}, center {center}, right {right}"
                    );
                }
            }
        }
    }

    /// From one live cell the step never leaves the bits, for the same reason: the table is
    /// exhaustive, so induction over generations keeps every value at 0 or 1.
    #[test]
    fn rule_one_ten_stays_on_the_bits() {
        let step = <Rule110 as ToStep>::STEP;
        let width = 65usize;
        let mut row = vec![0.0f32; width];
        row[width / 2] = 1.0;
        for generation in 0..64 {
            let mut next = vec![0.0f32; width];
            for cell in 0..width {
                let left = row[(cell + width - 1) % width];
                let center = row[cell];
                let right = row[(cell + 1) % width];
                next[cell] = step.evaluate(&[left, center, right]).expect("a step");
                assert!(
                    next[cell] == 0.0 || next[cell] == 1.0,
                    "generation {generation}, cell {cell}: {} left the bits",
                    next[cell]
                );
            }
            row = next;
        }
    }

    #[test]
    fn rule_one_ten_wgsl_parses() {
        let body = <Rule110 as ToStep>::STEP.wgsl().expect("a shader");
        let module = format!(
            "{body}\n@compute @workgroup_size(1)\nfn main() {{\n    _ = emitted(1.0, 0.0, 0.0);\n}}\n"
        );
        naga::front::wgsl::parse_str(&module).expect("the emitted WGSL parses");
    }
}
