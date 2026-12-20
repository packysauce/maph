//! Building a [`BodyGraph`] by handles: the proxy a geometry call becomes.
//!
//! A [`Value`] is a source — a node, a free parameter, or a literal — plus the graded type it has. Each method
//! looks its operation up by **signature** in [`crate::operators::OPS`] and appends a node, so a call resolves to
//! the one row with that `(algebra, name, inputs)` — the same declaration the rewrite pass, the node picture and
//! the dialects read. The graph is the closure: [`Body::build`] hands it over for `ill_typed`, for
//! `lower::Emit` per dialect, and for the exact evaluator.
//!
//! Nothing here computes geometry. The arithmetic is in [`crate::structure::pga`]; this module is only the
//! handle that records which operation was asked for, with which inputs, so the question can be typechecked and
//! lowered later.

use crate::operators::{OPS, OpSpec};
use crate::rewrite::{BodyGraph, NodeId, Parameter, Source};
use crate::structure::pga::{Pga, homogeneous, plane};

/// A value in a body under construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
    source: Source,
    ty: &'static str,
}

impl Value {
    /// Where the value comes from: a node, a parameter or a literal.
    pub const fn source(&self) -> Source {
        self.source
    }

    /// The graded type name the value has.
    pub const fn ty(&self) -> &'static str {
        self.ty
    }

    /// The node that produces the value, when it is a node and not a boundary.
    pub const fn node(&self) -> Option<NodeId> {
        match self.source {
            Source::Node(id) | Source::NodePort(id, _) => Some(id),
            Source::Fixed(_) | Source::FixedFloat(_) | Source::Parameter(_) => None,
        }
    }
}

/// The one operation row with this algebra, name and input types.
///
/// Panics when the table has no such row or more than one: an ambiguous signature is a table bug, not a
/// dialect gap, and it is better to fail here than to pick a row by iteration order.
fn row(algebra: &str, name: &str, inputs: &[&str]) -> &'static OpSpec {
    let mut found: Option<&'static OpSpec> = None;
    for op in OPS {
        if op.algebra != algebra || op.name != name || op.inputs.len() != inputs.len() {
            continue;
        }
        let mut same = true;
        let mut index = 0usize;
        while index < inputs.len() {
            if op.inputs[index] != inputs[index] {
                same = false;
            }
            index += 1;
        }
        if same {
            assert!(found.is_none(), "two operation rows share one signature");
            found = Some(op);
        }
    }
    match found {
        Some(op) => op,
        None => panic!("no operation row: {algebra}.{name} with these inputs"),
    }
}

/// A body graph under construction.
#[derive(Debug, Default)]
pub struct Body {
    graph: BodyGraph,
}

impl Body {
    /// An empty body.
    pub fn new() -> Self {
        Self {
            graph: BodyGraph::new(),
        }
    }

    /// A free input of the given graded type, supplied by the caller at evaluation time.
    pub fn parameter(&mut self, name: &'static str, ty: &'static str) -> Value {
        let index = self.graph.add_parameter(Parameter { name, algebra: ty });
        Value {
            source: Source::Parameter(index),
            ty,
        }
    }

    /// A literal of the given graded type, not attached to a node.
    pub fn constant(&mut self, value: i64, ty: &'static str) -> Value {
        Value {
            source: Source::Fixed(value),
            ty,
        }
    }

    /// The plane `a x + b y + c z + d w = 0`.
    pub fn plane(&mut self, a: i64, b: i64, c: i64, d: i64) -> Value {
        self.construct("plane", [a, b, c, d])
    }

    /// The homogeneous point `(x, y, z, w)`: `w = 1` is a finite point and `w = 0` a direction.
    pub fn point(&mut self, x: i64, y: i64, z: i64, w: i64) -> Value {
        self.construct("point", [x, y, z, w])
    }

    /// The wedge: the meet of two elements, or the side of a plane read at a point.
    pub fn wedge(&mut self, left: Value, right: Value) -> Value {
        self.apply("wedge", &[left, right])
    }

    /// The Poincaré dual.
    pub fn dual(&mut self, value: Value) -> Value {
        self.apply("dual", &[value])
    }

    /// Order reversal of the basis vectors in every blade.
    pub fn reverse(&mut self, value: Value) -> Value {
        self.apply("reverse", &[value])
    }

    /// The scalar part of the geometric product: for two planes, the normals' dot.
    pub fn inner(&mut self, left: Value, right: Value) -> Value {
        self.apply("inner", &[left, right])
    }

    /// The join `dual(dual a ∧ dual b)`: the line through two points, or the plane through a line and a point.
    pub fn join(&mut self, left: Value, right: Value) -> Value {
        let a = self.dual(left);
        let b = self.dual(right);
        let line = self.wedge(a, b);
        self.dual(line)
    }

    /// The graph, with `root` as its output.
    pub fn build(mut self, root: Value) -> BodyGraph {
        let id = root
            .node()
            .expect("the root of a graph is a node, not a boundary");
        self.graph.output = id;
        self.graph
    }

    /// The graph as it stands, for inspection before a root is chosen.
    pub fn graph(&self) -> &BodyGraph {
        &self.graph
    }

    fn construct(&mut self, name: &'static str, coefficients: [i64; 4]) -> Value {
        let inputs = ["PGA3:s"; 4];
        let op = row("PGA3", name, &inputs);
        let sources = coefficients
            .iter()
            .map(|coefficient| Source::Fixed(*coefficient))
            .collect();
        let id = self.graph.add_node(op, sources);
        Value {
            source: Source::Node(id),
            ty: op.output,
        }
    }

    fn apply(&mut self, name: &'static str, values: &[Value]) -> Value {
        let mut types: Vec<&'static str> = Vec::with_capacity(values.len());
        for value in values {
            types.push(value.ty);
        }
        let op = row("PGA3", name, &types);
        let sources: Vec<Source> = values.iter().map(|value| value.source).collect();
        let id = self.graph.add_node(op, sources);
        Value {
            source: Source::Node(id),
            ty: op.output,
        }
    }
}

/// Evaluate a PGA3 body graph exactly: one value out, one per declared parameter in.
///
/// The graph is walked in [`BodyGraph::evaluation_order`]; each node's row picks the operation in
/// [`crate::structure::pga`], so the evaluator adds no arithmetic of its own. A literal boundary is a scalar,
/// a parameter is read from `reads` by position, and a graph that is ill-typed, cyclic, short of a parameter or
/// carries an operation this evaluator does not know is an error rather than a wrong number.
pub fn evaluate(graph: &BodyGraph, reads: &[Pga]) -> Result<Pga, String> {
    if let Some(why) = graph.ill_typed() {
        return Err(format!("{why}"));
    }
    let order = graph
        .evaluation_order()
        .map_err(|node| format!("the graph closes a cycle at node {node}"))?;
    let mut values: Vec<Pga> = vec![Pga::zero(); graph.len()];
    for id in order {
        let node = graph.node(id);
        let read = |index: usize| -> Result<Pga, String> {
            let source = node
                .inputs
                .get(index)
                .ok_or_else(|| format!("`{}` is missing input {index}", node.op.name))?;
            match *source {
                Source::Node(input) | Source::NodePort(input, _) => Ok(values[input as usize]),
                Source::Fixed(value) => Ok(Pga::scalar(value)),
                Source::FixedFloat(bits) => Err(format!(
                    "exact PGA3 evaluator refuses float literal {}",
                    f32::from_bits(bits)
                )),
                Source::Parameter(index) => reads
                    .get(index as usize)
                    .copied()
                    .ok_or_else(|| format!("parameter {index} was not supplied")),
            }
        };
        let scalar = |index: usize| -> Result<i64, String> {
            let value = read(index)?;
            if !value.is_grade(0) {
                return Err(format!("`{}` input {index} is not a scalar", node.op.name));
            }
            Ok(value.scalar_part())
        };
        let value = match (node.op.algebra, node.op.name) {
            ("PGA3", "plane") => plane(scalar(0)?, scalar(1)?, scalar(2)?, scalar(3)?),
            ("PGA3", "point") => homogeneous(scalar(0)?, scalar(1)?, scalar(2)?, scalar(3)?),
            ("PGA3", "wedge") => read(0)?.wedge(&read(1)?),
            ("PGA3", "dual") => read(0)?.dual(),
            ("PGA3", "reverse") => read(0)?.reverse(),
            ("PGA3", "inner") => read(0)?.inner(&read(1)?),
            (algebra, name) => {
                return Err(format!("the evaluator does not know `{algebra}` `{name}`"));
            }
        };
        values[id as usize] = value;
    }
    values
        .get(graph.output as usize)
        .copied()
        .ok_or_else(|| "the graph has no output".to_string())
}
