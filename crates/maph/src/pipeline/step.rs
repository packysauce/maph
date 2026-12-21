//! A **step**: a graph with named inputs — the one shape a simulation shares across the CPU, the GPU and a picture.
//!
//! A step is a [`BodyGraph`] written in the expression vocabulary (`var`, `zero`, `one`, `add`, `mul`, `neg`), with
//! its free values declared as [`Parameter`]s. That is enough to
//!
//! - **evaluate** it here ([`Step::evaluate`]),
//! - **emit** it as WGSL or GLSL ([`Step::wgsl`], [`Step::glsl`]) through [`crate::lower::Emit`],
//! - **enumerate** it ([`steps`]), so a host can offer every declared step without a list.
//!
//! A step does not know what a lattice is. The host binds `here`, `next`, `previous` to whichever memory it has,
//! which is why one row steps both a 1D ring and a 2D box.
//!
//! # What a step is not
//!
//! A **schedule** — which field a step writes, in what order two steps run, when a source fires, where the walls are
//! — belongs to the host. FDTD needs two steps in a fixed order; heat needs one. That ordering is not a graph: a
//! graph cannot carry a cycle (the numbering claim), and a leapfrog is exactly a cycle in time.

use crate::lower::{Cuda, Emit, EmitError, Glsl, Metal, Wgsl};
use crate::rewrite::{BodyGraph, Source};

/// A step: its name, and the builder for its graph — which carries its own parameters.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// What the step is called.
    pub name: &'static str,
    /// Build the graph. A function pointer, because a graph owns vectors and so cannot be a `const`.
    pub build: fn() -> BodyGraph,
}

impl Step {
    /// The graph, freshly built.
    pub fn graph(&self) -> BodyGraph {
        (self.build)()
    }

    /// The step as a WGSL function, with the helper definitions it calls.
    pub fn wgsl(&self) -> Result<String, EmitError> {
        Wgsl.emit(&self.graph())
    }

    /// The step as a GLSL function.
    pub fn glsl(&self) -> Result<String, EmitError> {
        Glsl.emit(&self.graph())
    }

    /// The step as a CUDA C function.
    pub fn cuda(&self) -> Result<String, EmitError> {
        Cuda.emit(&self.graph())
    }

    /// The step as a Metal Shading Language function.
    pub fn metal(&self) -> Result<String, EmitError> {
        Metal.emit(&self.graph())
    }

    /// One value out, from one value per declared parameter.
    pub fn evaluate(&self, reads: &[f32]) -> Result<f32, String> {
        evaluate(&self.graph(), reads)
    }
}

/// A type that carries a step, the way `ToWgslNode` carries a shader row.
pub trait ToStep {
    /// The step.
    const STEP: Step;
}

#[cfg(feature = "registry")]
inventory::collect!(Step);

/// Every declared step, in the order the linker collected them.
#[cfg(feature = "registry")]
pub fn steps() -> impl Iterator<Item = &'static Step> {
    inventory::iter::<Step>()
}

/// A step **held ready to run**: the graph, its evaluation order, and the scratch values, built once.
///
/// [`evaluate`] walks the graph and allocates its order and values on every call, which is right for one value and
/// fatal for a lattice: a 3D field is twelve evaluations per cell per step, and rebuilding the order each time is
/// most of the run. This is the same arithmetic with the scaffolding kept.
pub struct Evaluator {
    graph: BodyGraph,
    values: Vec<f32>,
}

impl Evaluator {
    /// Build the scoring once.
    pub fn new(step: &Step) -> Self {
        Self {
            graph: step.graph(),
            values: Vec::with_capacity(4),
        }
    }

    /// One value out, from one value per declared parameter.
    pub fn value(&mut self, reads: &[f32]) -> Result<f32, String> {
        self.values.clear();
        self.values.resize(self.graph.len(), 0.0);
        for index in 0..self.graph.len() {
            let node = self.graph.node(index as u32);
            let read = |at: usize, values: &[f32]| -> Result<f32, String> {
                match node.inputs.get(at) {
                    Some(Source::Node(input)) | Some(Source::NodePort(input, _)) => {
                        Ok(values[*input as usize])
                    }
                    Some(Source::Fixed(value)) => Ok(*value as f32),
                    Some(Source::FixedFloat(bits)) => Ok(f32::from_bits(*bits)),
                    Some(Source::Parameter(index)) => reads
                        .get(*index as usize)
                        .copied()
                        .ok_or_else(|| format!("parameter {index} was not supplied")),
                    None => Err(format!("`{}` is missing input {at}", node.op.name)),
                }
            };
            let values = &self.values;
            self.values[index] = match node.op.name {
                "zero" => 0.0,
                "one" => 1.0,
                "var" => read(0, values)?,
                "add" => read(0, values)? + read(1, values)?,
                "mul" => read(0, values)? * read(1, values)?,
                "neg" => -read(0, values)?,
                other => return Err(format!("this evaluator does not know `{other}`")),
            };
        }
        Ok(self.values[self.graph.output as usize])
    }
}

/// The CPU reading of the expression vocabulary, in evaluation order.
///
/// An operation this interpreter does not know is refused by name rather than defaulted: a step written in an
/// algebra operation has a GPU rendering and no CPU twin, and saying so is more useful than returning a zero.
pub fn evaluate(graph: &BodyGraph, reads: &[f32]) -> Result<f32, String> {
    let order = graph
        .evaluation_order()
        .map_err(|node| format!("the step closes a cycle at node {node}"))?;
    let mut values = vec![0.0f32; graph.len()];
    for id in order {
        let node = graph.node(id);
        let read = |index: usize| -> Result<f32, String> {
            match node.inputs.get(index) {
                Some(Source::Node(input)) | Some(Source::NodePort(input, _)) => {
                    Ok(values[*input as usize])
                }
                Some(Source::Fixed(value)) => Ok(*value as f32),
                Some(Source::FixedFloat(bits)) => Ok(f32::from_bits(*bits)),
                Some(Source::Parameter(index)) => reads
                    .get(*index as usize)
                    .copied()
                    .ok_or_else(|| format!("parameter {index} was not supplied")),
                None => Err(format!("`{}` is missing input {index}", node.op.name)),
            }
        };
        values[id as usize] = match node.op.name {
            "var" => read(0)?,
            "zero" => 0.0,
            "one" => 1.0,
            "add" => read(0)? + read(1)?,
            "mul" => read(0)? * read(1)?,
            "neg" => -read(0)?,
            other => return Err(format!("this interpreter does not evaluate `{other}`")),
        };
    }
    Ok(values[graph.output as usize])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rewrite::{ADD, MUL, Parameter, Source, VAR};

    /// `previous + courant * (next - here)`, with the negation written out — the shape a wave step needs.
    fn advance() -> BodyGraph {
        let mut graph = BodyGraph::new();
        let here = graph.add_parameter(Parameter {
            name: "here",
            algebra: "Real",
        });
        let next = graph.add_parameter(Parameter {
            name: "next",
            algebra: "Real",
        });
        let previous = graph.add_parameter(Parameter {
            name: "previous",
            algebra: "Real",
        });
        let courant = graph.add_parameter(Parameter {
            name: "courant",
            algebra: "Real",
        });
        let read =
            |graph: &mut BodyGraph, index: u8| graph.add_node(&VAR, vec![Source::Parameter(index)]);
        let h = read(&mut graph, here);
        let n = read(&mut graph, next);
        let p = read(&mut graph, previous);
        let s = read(&mut graph, courant);
        let negated = graph.add_node(&crate::rewrite::NEG, vec![Source::Node(h)]);
        let difference = graph.add_node(&ADD, vec![Source::Node(n), Source::Node(negated)]);
        let scaled = graph.add_node(&MUL, vec![Source::Node(s), Source::Node(difference)]);
        graph.output = graph.add_node(&ADD, vec![Source::Node(p), Source::Node(scaled)]);
        graph
    }

    #[test]
    fn a_step_evaluates_and_emits() {
        let step = Step {
            name: "test.advance",
            build: advance,
        };
        // 10 + 0.5 * (3 - 1)
        let value = step.evaluate(&[1.0, 3.0, 10.0, 0.5]).expect("a step");
        assert!((value - 11.0).abs() < 1e-6, "{value}");

        let wgsl = step.wgsl().expect("a shader");
        assert!(
            wgsl.contains("fn emitted(here: f32, next: f32, previous: f32, courant: f32) -> f32"),
            "{wgsl}"
        );
        // the operators are infix and the leaves are arguments: a call emitter would have written `+(n1, n4)`
        assert!(wgsl.contains("(-n0)"), "{wgsl}");
        assert!(wgsl.contains(" + "), "{wgsl}");
        assert!(wgsl.contains(" * "), "{wgsl}");
        assert!(!wgsl.contains("add("), "{wgsl}");
    }

    /// The same graph writes for CUDA and Metal through the same leaves: infix operators, C locals.
    #[test]
    fn a_step_emits_cuda_and_metal() {
        let step = Step {
            name: "test.advance",
            build: advance,
        };
        for (target, text) in [
            ("cuda", step.cuda().expect("a kernel body")),
            ("metal", step.metal().expect("a kernel body")),
        ] {
            assert!(
                text.contains(
                    "float emitted(float here, float next, float previous, float courant)"
                ),
                "{target}: {text}"
            );
            assert!(text.contains("(-n0)"), "{target}: {text}");
            assert!(text.contains(" + "), "{target}: {text}");
            assert!(text.contains(" * "), "{target}: {text}");
            assert!(!text.contains("add("), "{target}: {text}");
        }
    }

    /// Every registered step writes for both CUDA and Metal: the leaf vocabulary is filled for the graph.
    #[cfg(feature = "registry")]
    #[test]
    fn every_registered_step_writes_cuda_and_metal() {
        for step in crate::step::steps() {
            let metal = step
                .metal()
                .unwrap_or_else(|error| panic!("{}: {error}", step.name));
            let cuda = step
                .cuda()
                .unwrap_or_else(|error| panic!("{}: {error}", step.name));
            assert!(metal.contains("float n"), "{metal}");
            assert!(cuda.contains("float n"), "{cuda}");
        }
    }

    #[test]
    fn the_emitted_wgsl_parses() {
        let step = Step {
            name: "test.advance",
            build: advance,
        };
        let body = step.wgsl().expect("a shader");
        let module = format!(
            "{body}\n@compute @workgroup_size(1)\nfn main() {{\n    _ = emitted(0.0, 0.0, 0.0, 0.5);\n}}\n"
        );
        if let Err(error) = naga::front::wgsl::parse_str(&module) {
            panic!("the emitted WGSL does not parse: {error}");
        }
    }
}
