//! The heat equation's explicit step, as a maph step: `u + k * (left + right - 2u)`.
//!
//! This is the second row over the same machinery as the electromagnetic step, and it exists to keep that machinery
//! honest: a different vocabulary of reads (`u`, `left`, `right`, `k` rather than `here`, `next`, `previous`,
//! `courant`), the same emitter, no second shader backend. If a step were an electromagnetic shape rather than a
//! graph, this file could not exist without one.

use crate::rewrite::{ADD, BodyGraph, MUL, Parameter, Source, VAR};
use crate::step::{Step, ToStep};

/// The explicit heat step on a line.
pub struct Diffuse;

impl ToStep for Diffuse {
    const STEP: Step = Step {
        name: "heat.diffuse",
        build: build,
    };
}

#[cfg(feature = "registry")]
inventory::submit! {
    <Diffuse as ToStep>::STEP
}

/// `u + k * (left + right - 2u)`: the second difference, in the expression vocabulary.
fn build() -> BodyGraph {
    let mut graph = BodyGraph::new();
    let u = graph.add_parameter(Parameter {
        name: "u",
        algebra: "Real",
    });
    let left = graph.add_parameter(Parameter {
        name: "left",
        algebra: "Real",
    });
    let right = graph.add_parameter(Parameter {
        name: "right",
        algebra: "Real",
    });
    let k = graph.add_parameter(Parameter {
        name: "k",
        algebra: "Real",
    });
    let read =
        |graph: &mut BodyGraph, index: u8| graph.add_node(&VAR, vec![Source::Parameter(index)]);
    let centre = read(&mut graph, u);
    let left = read(&mut graph, left);
    let right = read(&mut graph, right);
    let k = read(&mut graph, k);
    let neighbours = graph.add_node(&ADD, vec![Source::Node(left), Source::Node(right)]);
    let doubled = graph.add_node(&MUL, vec![Source::Node(centre), Source::Fixed(-2)]);
    let second = graph.add_node(&ADD, vec![Source::Node(neighbours), Source::Node(doubled)]);
    let scaled = graph.add_node(&MUL, vec![Source::Node(k), Source::Node(second)]);
    graph.output = graph.add_node(&ADD, vec![Source::Node(centre), Source::Node(scaled)]);
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A linear profile has no curvature, so the heat step leaves it exactly alone; a peak diffuses by `2k`.
    #[test]
    fn a_linear_profile_stays_and_a_peak_diffuses() {
        let step = <Diffuse as ToStep>::STEP;

        let flat = step.evaluate(&[1.0, 0.0, 2.0, 0.25]).expect("a step");
        assert!((flat - 1.0).abs() < 1e-6, "a line moved to {flat}");

        let peak = step.evaluate(&[1.0, 0.0, 0.0, 0.25]).expect("a step");
        assert!((peak - 0.5).abs() < 1e-6, "a peak became {peak}");
    }

    #[test]
    fn the_emitted_wgsl_parses() {
        let body = <Diffuse as ToStep>::STEP.wgsl().expect("a shader");
        let module = format!(
            "{body}\n@compute @workgroup_size(1)\nfn main() {{\n    _ = emitted(0.0, 0.0, 0.0, 0.25);\n}}\n"
        );
        naga::front::wgsl::parse_str(&module).expect("the emitted WGSL parses");
    }
}
