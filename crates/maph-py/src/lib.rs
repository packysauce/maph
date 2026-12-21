//! maph inside Blender.
//!
//! A `cdylib` that Blender's own Python imports. Nothing here decides anything: the graph is built by `maph`,
//! and this only **carries it into `bpy`**, where a failure comes back as a Python exception rather than a broken
//! file discovered later.
//!
//! That is the whole reason it exists. The JSON path stays for anything that cannot load a wheel; this is the path
//! that can tell you *which* `nodes.new` threw, in the same process, with the Rust value still in hand.

use maph::nodegraph::{Graph, Source};
use pyo3::prelude::*;

// The Rust function is `maph_py` so it does not shadow the `maph` crate it wraps; the **Python**
// module is called `maph`, which is what a Blender user types.
#[pymodule]
#[pyo3(name = "maph")]
fn maph_py(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add_function(wrap_pyfunction!(version, module)?)?;
    module.add_function(wrap_pyfunction!(smoke, module)?)?;
    module.add_function(wrap_pyfunction!(claims, module)?)?;
    module.add_function(wrap_pyfunction!(by_subject, module)?)?;
    module.add_function(wrap_pyfunction!(claim_graph, module)?)?;
    module.add_function(wrap_pyfunction!(demo_graph, module)?)?;
    module.add_function(wrap_pyfunction!(borealis_graph, module)?)?;
    module.add_function(wrap_pyfunction!(build, module)?)?;
    Ok(())
}

#[pyfunction]
fn version() -> String {
    format!("maph {}", env!("CARGO_PKG_VERSION"))
}

/// The crate's own claims, filtered — the registry, visible from Blender's console.
#[pyfunction]
#[pyo3(signature = (phrase=None))]
fn claims(phrase: Option<&str>) -> Vec<String> {
    let needle = phrase.map(str::to_lowercase);
    maph::registry::inventory::iter::<maph::registry::ClaimSpec>()
        .filter(|claim| match &needle {
            None => true,
            Some(needle) => {
                claim.name.to_lowercase().contains(needle)
                    || claim.says.unwrap_or("").to_lowercase().contains(needle)
            }
        })
        .map(|claim| claim.name.to_string())
        .collect()
}

/// The claims, **grouped by the subject marker they carry**.
///
/// A subject is a marker type in Rust (`#[maph(subject = Algebra)]`), and grouping here rather than in Python means the
/// buckets are the ones the crate declares: a claim cannot land in a name nobody chose, and a new marker appears in
/// Blender the moment it exists. The list is already sorted, so a node tree built from it is stable between runs.
///
/// Claims that named no subject are collected under "Unmarked" rather than dropped: an absence is information.
#[pyfunction]
#[pyo3(signature = (phrase=None))]
fn by_subject(phrase: Option<&str>) -> Vec<(String, Vec<String>)> {
    let needle = phrase.map(str::to_lowercase);
    let mut buckets: Vec<(String, Vec<String>)> = Vec::new();
    for claim in maph::registry::inventory::iter::<maph::registry::ClaimSpec>() {
        if let Some(needle) = &needle {
            let named = claim.name.to_lowercase().contains(needle)
                || claim.says.unwrap_or("").to_lowercase().contains(needle);
            if !named {
                continue;
            }
        }
        let subject = claim.subject.unwrap_or("Unmarked").to_string();
        match buckets.iter_mut().find(|(name, _)| *name == subject) {
            Some((_, claims)) => claims.push(claim.name.to_string()),
            None => buckets.push((subject, vec![claim.name.to_string()])),
        }
    }
    for (_, claims) in buckets.iter_mut() {
        claims.sort();
    }
    buckets.sort_by(|left, right| left.0.cmp(&right.0));
    buckets
}

/// The claim graph as **JSON a renderer can draw**: every claim with its subject, module, sentence, depth and
/// in-degree, plus the resolved edges and any dangling names.
///
/// This is the whole reason Blender can draw the argument rather than a list of it. `by_subject` gives buckets of
/// names; the *edges* live in `ClaimSpec::needs`, which only Rust can read because the registry is a linker table.
/// Depth is computed there too, so a scene places foundations on the floor without inventing its own traversal.
#[pyfunction]
fn claim_graph() -> PyResult<String> {
    let export = maph::claimgraph::Export::from_registry();
    serde_json::to_string(&export).map_err(|error| pyo3::exceptions::PyValueError::new_err(error.to_string()))
}

/// A two-node graph built in Rust and serialized — the input side of [`build`].
#[pyfunction]
fn demo_graph() -> PyResult<String> {
    let mut graph = Graph::default();
    let source = graph.push("FunctionNodeInputVector");
    let target = graph.push("ShaderNodeVectorMath");
    graph
        .feed(target, "Vector", Source::Back { node: source, port: 0 })
        .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("a graph link must point backwards"))?;
    serde_json::to_string(&graph).map_err(|error| pyo3::exceptions::PyValueError::new_err(error.to_string()))
}

/// Lower the `riemann.blend` two-layer volumetric borealis transfer graph (`exp(-42|d|) + 0.004 exp(-3.5|d|)`)
/// straight from `maph::operators::OPS` through `BodyGraph::lower_group(Blender)` as JSON ready for [`build`].
#[pyfunction]
fn borealis_graph() -> PyResult<String> {
    use maph::lower::Blender;
    use maph::operators::OPS;
    use maph::rewrite::{BodyGraph, Parameter, Source as BodySource};

    let op = |algebra: &str, name: &str| {
        OPS.iter()
            .find(|o| o.algebra == algebra && o.name == name)
            .ok_or_else(|| {
                pyo3::exceptions::PyRuntimeError::new_err(format!("missing OpSpec {algebra}/{name}"))
            })
    };
    let mut g = BodyGraph::new();
    let p_d = g.add_parameter(Parameter {
        name: "d",
        algebra: "Real",
    });
    let ad = g.add_node(op("Real", "abs")?, vec![BodySource::Parameter(p_d)]);
    let core_arg = g.add_node(
        op("Real", "mul")?,
        vec![BodySource::Node(ad), BodySource::fixed_f32(-42.0)],
    );
    let core = g.add_node(op("Real", "exp")?, vec![BodySource::Node(core_arg)]);
    let mist_arg = g.add_node(
        op("Real", "mul")?,
        vec![BodySource::Node(ad), BodySource::fixed_f32(-3.5)],
    );
    let mist_e = g.add_node(op("Real", "exp")?, vec![BodySource::Node(mist_arg)]);
    let mist = g.add_node(
        op("Real", "mul")?,
        vec![BodySource::Node(mist_e), BodySource::fixed_f32(0.004)],
    );
    let sum = g.add_node(
        op("Real", "add")?,
        vec![BodySource::Node(core), BodySource::Node(mist)],
    );
    g.output = g.add_node(
        op("Real", "mul")?,
        vec![BodySource::Node(sum), BodySource::fixed_f32(1.2)],
    );
    let port = g.lower_group(Blender).map_err(|why| {
        pyo3::exceptions::PyRuntimeError::new_err(format!("lowering failed: {why}"))
    })?;
    serde_json::to_string(&port)
        .map_err(|error| pyo3::exceptions::PyValueError::new_err(error.to_string()))
}

/// Build a graph in `bpy`: one node per step, one link per input.
///
/// Handles both GeometryNodeTree and ShaderNodeTree (`tree_type`), `.operation` modes on native
/// `ShaderNodeMath`/`ShaderNodeVectorMath` nodes, `Source::FixedFloat` defaults, `NodeGroupInput`
/// sockets when `graph.parameters` is non-empty, `NodeGroupOutput` wired to the final node, and
/// `ShaderNodeGroup` calls when a node's kind names an existing `bpy.data.node_groups` entry.
#[pyfunction]
#[pyo3(signature = (graph_json, name="maph", tree_type="GeometryNodeTree"))]
fn build(py: Python<'_>, graph_json: &str, name: &str, tree_type: &str) -> PyResult<String> {
    let graph: Graph = serde_json::from_str(graph_json)
        .map_err(|error| pyo3::exceptions::PyValueError::new_err(format!("not a graph: {error}")))?;

    let bpy = py.import("bpy")?;
    let node_groups = bpy.getattr("data")?.getattr("node_groups")?;
    let group = node_groups.call_method1("new", (name, tree_type))?;
    let nodes = group.getattr("nodes")?;
    let links = group.getattr("links")?;

    // If the graph declares parameters (lowered via `BodyGraph::lower_group`), create a NodeGroupInput
    // and register its typed interface sockets so Blender exposes sliders / inputs automatically.
    let group_input = if !graph.parameters.is_empty() {
        let iface = group.getattr("interface")?;
        for param in &graph.parameters {
            let sock_type = match param.algebra.as_str() {
                "Vec3" | "Color" | "Complex2" | "Complex" => "NodeSocketVector",
                "I32" | "U32" => "NodeSocketInt",
                _ => "NodeSocketFloat",
            };
            let kwargs = pyo3::types::PyDict::new(py);
            kwargs.set_item("name", param.name.as_str())?;
            kwargs.set_item("in_out", "INPUT")?;
            kwargs.set_item("socket_type", sock_type)?;
            iface.call_method("new_socket", (), Some(&kwargs))?;
        }
        let inp_node = nodes.call_method1("new", ("NodeGroupInput",))?;
        inp_node.setattr("location", (-220.0, 0.0))?;
        Some(inp_node)
    } else {
        None
    };

    let mut made: Vec<Bound<'_, PyAny>> = Vec::new();
    for (index, node) in graph.nodes().iter().enumerate() {
        let built = if let Ok(existing_group) = node_groups.call_method1("get", (node.kind.as_str(),))
            && !existing_group.is_none()
        {
            let group_id = if tree_type == "ShaderNodeTree" {
                "ShaderNodeGroup"
            } else {
                "GeometryNodeGroup"
            };
            let gnode = nodes.call_method1("new", (group_id,))?;
            gnode.setattr("node_tree", existing_group)?;
            gnode.setattr("label", node.kind.as_str())?;
            gnode
        } else {
            nodes.call_method1("new", (node.kind.as_str(),)).map_err(|error| {
                pyo3::exceptions::PyRuntimeError::new_err(format!(
                    "node {index} (`{}`) was refused by Blender: {error}",
                    node.kind
                ))
            })?
        };
        if let Some(op) = &node.operation {
            built.setattr("operation", op.as_str())?;
        }
        built.setattr("location", (index as f64 * 190.0, 0.0))?;
        for (slot, input) in node.inputs.iter().enumerate() {
            let into = built.getattr("inputs")?.get_item(slot)?;
            match &input.source {
                Source::Back { node: from, port } => {
                    let source = made.get(*from as usize).ok_or_else(|| {
                        pyo3::exceptions::PyRuntimeError::new_err(format!(
                            "node {index} reads node {from}, which has not been built yet"
                        ))
                    })?;
                    let out = source.getattr("outputs")?.get_item(*port as usize)?;
                    links.call_method1("new", (out, into))?;
                }
                Source::Fixed(value) => {
                    into.setattr("default_value", *value as f64)?;
                }
                Source::FixedFloat(bits) => {
                    into.setattr("default_value", f32::from_bits(*bits) as f64)?;
                }
                Source::Parameter { index: pidx, .. } => {
                    let inp_node = group_input.as_ref().ok_or_else(|| {
                        pyo3::exceptions::PyRuntimeError::new_err(format!(
                            "node {index} reads parameter {pidx}, but graph declared no parameters"
                        ))
                    })?;
                    let out = inp_node.getattr("outputs")?.get_item(*pidx as usize)?;
                    links.call_method1("new", (out, into))?;
                }
            }
        }
        made.push(built);
    }

    // Wire the final node to NodeGroupOutput when parameters were declared (so it acts as a callable node group)
    if !graph.parameters.is_empty()
        && let Some(last) = made.last()
    {
        let iface = group.getattr("interface")?;
        let kwargs = pyo3::types::PyDict::new(py);
        kwargs.set_item("name", "Result")?;
        kwargs.set_item("in_out", "OUTPUT")?;
        kwargs.set_item("socket_type", "NodeSocketFloat")?;
        iface.call_method("new_socket", (), Some(&kwargs))?;
        let out_node = nodes.call_method1("new", ("NodeGroupOutput",))?;
        out_node.setattr("location", (made.len() as f64 * 190.0, 0.0))?;
        let out_sock = last.getattr("outputs")?.get_item(0)?;
        let in_sock = out_node.getattr("inputs")?.get_item(0)?;
        links.call_method1("new", (out_sock, in_sock))?;
    }

    Ok(format!(
        "{} node(s), {} link(s) in {name}",
        nodes.len()?,
        links.len()?
    ))
}

/// A two-node tree built from Rust, read back out of Blender.
#[pyfunction]
fn smoke(py: Python<'_>) -> PyResult<String> {
    let bpy = py.import("bpy")?;
    let group = bpy
        .getattr("data")?
        .getattr("node_groups")?
        .call_method1("new", ("maphSmoke", "GeometryNodeTree"))?;
    let nodes = group.getattr("nodes")?;
    let source = nodes.call_method1("new", ("FunctionNodeInputVector",))?;
    let target = nodes.call_method1("new", ("ShaderNodeVectorMath",))?;
    let out = source.getattr("outputs")?.get_item(0)?;
    let into = target.getattr("inputs")?.get_item(0)?;
    group.getattr("links")?.call_method1("new", (out, into))?;
    Ok(format!("{} node(s), {} link(s)", nodes.len()?, group.getattr("links")?.len()?))
}
