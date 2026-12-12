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

/// Build a graph in `bpy`: one node per step, one link per input.
///
/// The walk is single pass because `Graph` can only point backwards, so a link's source node always exists by the
/// time it is wired. Every failure names the node it happened on -- that is what the file could not do.
#[pyfunction]
#[pyo3(signature = (graph_json, name="maph"))]
fn build(py: Python<'_>, graph_json: &str, name: &str) -> PyResult<String> {
    let graph: Graph = serde_json::from_str(graph_json)
        .map_err(|error| pyo3::exceptions::PyValueError::new_err(format!("not a graph: {error}")))?;

    let bpy = py.import("bpy")?;
    let group = bpy
        .getattr("data")?
        .getattr("node_groups")?
        .call_method1("new", (name, "GeometryNodeTree"))?;
    let nodes = group.getattr("nodes")?;
    let links = group.getattr("links")?;

    let mut made: Vec<Bound<'_, PyAny>> = Vec::new();
    for (index, node) in graph.nodes().iter().enumerate() {
        let built = nodes.call_method1("new", (node.kind.as_str(),)).map_err(|error| {
            pyo3::exceptions::PyRuntimeError::new_err(format!(
                "node {index} (`{}`) was refused by Blender: {error}",
                node.kind
            ))
        })?;
        built.setattr("location", (index as f64 * 180.0, 0.0))?;
        // Sockets are wired by **position**: the protocol's names are the definition's parameter names (`a`, `b`)
        // and Blender's are Blender's (`A`, `B`), so translating would need a table per node kind. The declaration
        // order is the contract both sides already share.
        for (slot, input) in node.inputs.iter().enumerate() {
            let into = built.getattr("inputs")?.get_item(slot)?;
            match input.source {
                Source::Back { node: from, port } => {
                    let source = made.get(from as usize).ok_or_else(|| {
                        pyo3::exceptions::PyRuntimeError::new_err(format!(
                            "node {index} reads node {from}, which has not been built yet"
                        ))
                    })?;
                    let out = source.getattr("outputs")?.get_item(port as usize)?;
                    links.call_method1("new", (out, into))?;
                }
                Source::Fixed(value) => {
                    // A constant has no node behind it, so it is written into the socket.
                    into.setattr("default_value", value as f64)?;
                }
            }
        }
        made.push(built);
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
