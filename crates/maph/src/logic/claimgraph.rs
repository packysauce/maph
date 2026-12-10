//! The claim graph, and the visitors that render it.
//!
//! Every claim already knows the two things an edge needs: its name, and the names it says it rests on. What was
//! missing was a **type** holding that shape, so the three questions asked of it -- print it, draw it, order it --
//! were three hand-written traversals instead of three visitors.
//!
//! This is `LeanVisitor`'s pattern applied to the registry: the graph knows its shape, the visitor decides the
//! dialect. The same shape answers all three:

// The registry is `std`-only, and so is the rendering: a `no_std` build has no linker table to walk.
#[cfg(feature = "registry")]
use crate::registry::{ClaimSpec, inventory};

/// One claim, and what it rests on.
#[derive(Clone, Debug)]
pub struct Node {
    /// The claim's name, which is also its identity.
    pub name: &'static str,
    /// The claims it rests on, **derived from the body**: the calls in its own source that name another node.
    ///
    /// This used to be a `&'static [&'static str]` filled from a `needs = "..."` list on the claim, which meant the
    /// graph was what the author typed rather than what the compiler checks. It is owned now because the intersection
    /// with the registered names is computed at build time, and `&'static` could not hold it.
    pub needs: Vec<&'static str>,
    /// What it says, when the doc comment gave a sentence.
    pub says: Option<&'static str>,
}

impl Node {
    /// A claim that rests on nothing: a foundation, or an undeclared gap -- the visitor cannot tell which.
    pub const fn is_foundation(&self) -> bool {
        self.needs.is_empty()
    }
}

/// What a visitor produces for one node, given its position in the walk.
pub trait ClaimVisitor {
    /// What one visit produces.
    type Output;

    /// One claim, with its dependencies already visited.
    fn claim(&mut self, node: &Node) -> Self::Output;

    /// What the walk produces at the end, from every visited claim in order.
    fn finish(&mut self, visited: Vec<Self::Output>) -> Self::Output;
}

/// A graph that can be walked, which is the whole of what the registry is for this purpose.
pub trait Walk {
    /// Walk every claim, letting the visitor decide what it reads as.
    fn walk<V: ClaimVisitor>(&self, visitor: &mut V) -> V::Output;
}

/// The claim registry, as a graph.
#[derive(Clone, Debug, Default)]
pub struct ClaimGraph {
    nodes: Vec<Node>,
}

impl ClaimGraph {
    /// Build it from the linker registry, with the edges read off the **bodies**.
    ///
    /// A claim's premises are the calls in its own source that name another node: `let _ =
    /// a_character_value_is_a_root_of_unity();` is a premise the compiler evaluates, and a name in a list was not.
    /// A claim is a `struct` with a `witness()`, and that body is not extracted — so a `struct` claim is a foundation
    /// here, which is honest: nothing in the graph can see inside it.
    #[cfg(feature = "registry")]
    pub fn from_registry() -> Self {
        Self::build(false)
    }

    /// The same graph, widened to the **nodes**: a function that returns its own `At` type is a rung the
    /// picture needs, even though it is not a proposition.
    ///
    /// A node's row is its calls, so a family written as nodes and calls draws itself. This is the same
    /// `Vec<Node>` and the same [`Mermaid`] visitor as the claim graph; only the population differs.
    #[cfg(feature = "registry")]
    pub fn from_registry_with_nodes() -> Self {
        Self::build(true)
    }

    #[cfg(feature = "registry")]
    fn build(with_nodes: bool) -> Self {
        let mut claims: Vec<(&'static str, &'static [&'static str])> =
            inventory::iter::<ClaimSpec>()
                .filter(|claim| claim.is_claim)
                .map(|claim| (claim.name, claim.needs))
                .chain(
                    inventory::iter::<crate::registry::SentenceSpec>()
                        .map(|sentence| (sentence.name, sentence.needs)),
                )
                .collect();
        if with_nodes {
            // A node is a function whose return type is its own `At`. Its calls are the edges, so the row
            // is the signature's body and not a list somebody keeps.
            claims.extend(
                crate::registry::functions()
                    .filter(|spec| spec.returns.ends_with("At"))
                    .map(|spec| (spec.name, spec.calls)),
            );
        }
        let declared: Vec<&'static str> = claims.iter().map(|(name, _)| *name).collect();
        let mut nodes: Vec<Node> = claims
            .into_iter()
            .map(|(name, declared_needs)| {
                // the body's calls, kept only where they name a node: a call to `factorial` is arithmetic, not an
                // edge, and `dangling` must not report it
                let called = crate::registry::functions()
                    .find(|spec| spec.name == name)
                    .map(|spec| spec.calls.to_vec())
                    .unwrap_or_default();
                let mut needs: Vec<&'static str> = called
                    .into_iter()
                    .filter(|call| declared.iter().any(|other| other == call))
                    .collect();
                for need in declared_needs {
                    if !needs.contains(need) {
                        needs.push(need);
                    }
                }
                Node {
                    name,
                    needs,
                    says: None,
                }
            })
            .collect();
        nodes.sort_unstable_by_key(|node| node.name);
        Self { nodes }
    }

    /// The nodes, in name order.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// How many edges the graph declares.
    pub fn edges(&self) -> usize {
        self.nodes.iter().map(|node| node.needs.len()).sum()
    }

    /// How many claims rest on nothing.
    pub fn foundations(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.is_foundation())
            .count()
    }

    /// The edges that name a claim which does not exist.
    pub fn dangling(&self) -> Vec<(&'static str, &'static str)> {
        let mut found = Vec::new();
        for node in &self.nodes {
            for need in &node.needs {
                if !self.nodes.iter().any(|other| other.name == *need) {
                    found.push((node.name, *need));
                }
            }
        }
        found
    }

    /// Who rests on this claim.
    pub fn rested_on_by(&self, name: &str) -> Vec<&'static str> {
        self.nodes
            .iter()
            .filter(|node| node.needs.contains(&name))
            .map(|node| node.name)
            .collect()
    }

    /// A **topological order**: every claim after the ones it rests on.
    ///
    /// A graph with a cycle has no such order, so the cycle check *is* the order's failure -- the peel-and-retry loop
    /// that stood in `maph deps` was this algorithm with the answer thrown away.
    pub fn order(&self) -> Result<Vec<&'static str>, Vec<&'static str>> {
        let mut remaining: Vec<&'static str> = self.nodes.iter().map(|node| node.name).collect();
        let mut ordered: Vec<&'static str> = Vec::new();
        loop {
            let ready: Vec<&'static str> = remaining
                .iter()
                .copied()
                .filter(|name| {
                    self.nodes
                        .iter()
                        .find(|node| node.name == *name)
                        .map(|node| node.needs.iter().all(|need| !remaining.contains(need)))
                        .unwrap_or(true)
                })
                .collect();
            if ready.is_empty() {
                break;
            }
            ordered.extend(ready.iter().copied());
            remaining.retain(|name| !ready.contains(name));
        }
        if remaining.is_empty() {
            Ok(ordered)
        } else {
            Err(remaining)
        }
    }
}

impl Walk for ClaimGraph {
    fn walk<V: ClaimVisitor>(&self, visitor: &mut V) -> V::Output {
        let visited: Vec<V::Output> = self.nodes.iter().map(|node| visitor.claim(node)).collect();
        visitor.finish(visited)
    }
}

/// The visitor that prints one line per claim: what it rests on, and what rests on it.
#[cfg(feature = "std")]
#[derive(Default)]
#[cfg(feature = "std")]
pub struct Text {
    /// Lines accumulated.
    pub lines: Vec<String>,
    /// The graph being described, for the reverse edges.
    pub graph: ClaimGraph,
}

#[cfg(feature = "std")]
impl Text {
    /// A visitor over `graph`.
    pub const fn of(graph: ClaimGraph) -> Self {
        Self {
            lines: Vec::new(),
            graph,
        }
    }
}

#[cfg(feature = "std")]
impl ClaimVisitor for Text {
    type Output = ();

    fn claim(&mut self, node: &Node) {
        if node.is_foundation() {
            self.lines
                .push(format!("{}\\n  rests on nothing", node.name));
            return;
        }
        let above = self.graph.rested_on_by(node.name);
        self.lines.push(format!(
            "{}\\n  rests on:     {}\\n  rested on by: {}",
            node.name,
            node.needs.join(", "),
            if above.is_empty() {
                "nothing".to_string()
            } else {
                above.join(", ")
            }
        ));
    }

    fn finish(&mut self, _visited: Vec<()>) -> () {}
}

/// The visitor that writes a Mermaid flowchart: an arrow from a claim to what it rests on.
#[cfg(feature = "std")]
#[derive(Default)]
#[cfg(feature = "std")]
pub struct Mermaid {
    /// The diagram so far.
    pub text: String,
}

#[cfg(feature = "std")]
impl ClaimVisitor for Mermaid {
    type Output = ();

    fn claim(&mut self, node: &Node) {
        if node.needs.is_empty() {
            return;
        }
        for need in &node.needs {
            self.text
                .push_str(&format!("  {} --> {}\n", node.name, need));
        }
    }

    fn finish(&mut self, _visited: Vec<()>) -> () {
        let edges = self.text.clone();
        self.text = format!("flowchart RL\n{edges}");
    }
}

/// The claim graph as **data** rather than a drawing: owned strings, so it outlives the linker table and can be
/// serialized for a host that has no registry of its own.
///
/// `Mermaid` renders the same shape into text a human reads in a chat; this renders it into JSON a program draws.
/// Blender is the reason it exists -- `nodegraph::Graph` wants node indices, and a claim's `needs` are *names*, so
/// something has to resolve names to positions. That resolution is [`Export::from_graph`], and doing it in Rust
/// means a host cannot get it wrong: an edge that names nothing is dropped here and reported, not left dangling
/// in a scene where it silently fails to link.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Export {
    /// Every claim, in topological order when the graph has one.
    pub claims: Vec<ExportClaim>,
    /// `(claim, what it rests on)` as indices into [`Export::claims`].
    pub edges: Vec<[usize; 2]>,
    /// Edges whose target names no claim: findings, not dead links.
    pub dangling: Vec<(String, String)>,
    /// Is there an ordering at all? A cycle means the depth below is a guess.
    pub acyclic: bool,
    /// The declared function nodes, with their resolved call edges as indices into [`Export::functions`].
    #[serde(default)]
    pub functions: Vec<ExportFunction>,
    /// The conservation laws the claims state, so a host wires physics from declared balances rather than
    /// guessing which nodes repel. Each row is one `#[maph(conserved)]` claim.
    #[serde(default)]
    pub laws: Vec<ExportLaw>,
}

/// One function node: what `maph function --mermaid` draws, as data.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExportFunction {
    /// The name, as the `fn` is spelled.
    pub name: String,
    /// What it says it returns.
    pub returns: String,
    /// Its subject marker, when it carried one.
    pub subject: Option<String>,
    /// The functions this one calls, as indices into [`Export::functions`]. Solid edges.
    pub calls: Vec<usize>,
    /// The functions it is merely bound to define it. Dotted edges.
    pub bounds: Vec<usize>,
}

/// One claim, with everything a renderer needs to place and label it.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExportClaim {
    /// The claim's name.
    pub name: String,
    /// Which module declares it.
    pub module: String,
    /// What it says, when a sentence was written.
    pub says: Option<String>,
    /// Its subject marker, when it carried one.
    pub subject: Option<String>,
    /// How deep it sits: `0` rests on nothing.
    pub depth: usize,
    /// How many claims rest on it.
    pub rested_on_by: usize,
}

#[cfg(feature = "std")]
impl Export {
    /// Resolve the registry's names to indices, and compute each claim's depth from the edges.
    ///
    /// Depth is the longest path down, which is what makes a picture readable: foundations land on the floor and a
    /// theorem floats above everything it needs. It is computed by repeated relaxation over the topological order,
    /// so a cycle would spin -- hence [`Export::acyclic`] records whether the order existed.
    pub fn from_graph(graph: &ClaimGraph) -> Self {
        let order = match graph.order() {
            Ok(order) => (order, true),
            Err(order) => (order, false),
        };
        let index: std::collections::BTreeMap<&str, usize> = graph
            .nodes()
            .iter()
            .enumerate()
            .map(|(i, node)| (node.name, i))
            .collect();

        let mut depth = vec![0usize; graph.nodes().len()];
        // Relax along the order until nothing moves: bounded by the node count because a finished graph is stable.
        for _ in 0..graph.nodes().len() {
            let mut moved = false;
            for node in graph.nodes() {
                let Some(&here) = index.get(node.name) else {
                    continue;
                };
                for need in &node.needs {
                    if let Some(&there) = index.get(*need)
                        && depth[there] + 1 > depth[here]
                    {
                        depth[here] = depth[there] + 1;
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
        }

        let claims = graph
            .nodes()
            .iter()
            .enumerate()
            .map(|(i, node)| ExportClaim {
                name: node.name.to_string(),
                module: String::new(),
                says: node.says.map(str::to_string),
                subject: None,
                depth: depth[i],
                rested_on_by: graph.rested_on_by(node.name).len(),
            })
            .collect();

        let mut edges: Vec<[usize; 2]> = Vec::new();
        for node in graph.nodes() {
            let Some(&from) = index.get(node.name) else {
                continue;
            };
            for need in &node.needs {
                if let Some(&to) = index.get(*need) {
                    edges.push([from, to]);
                }
            }
        }

        let dangling = graph
            .dangling()
            .into_iter()
            .map(|(from, to)| (from.to_string(), to.to_string()))
            .collect();

        let _ = &order;
        Self {
            claims,
            edges,
            dangling,
            acyclic: order.1,
            functions: Vec::new(),
            laws: Vec::new(),
        }
    }

    /// Build straight from the linker registry, filling in the fields [`ClaimGraph`] does not carry.
    #[cfg(feature = "registry")]
    pub fn from_registry() -> Self {
        use crate::registry::{ClaimSpec, FunctionSpec, SentenceSpec, inventory};
        let mut export = Self::from_graph(&ClaimGraph::from_registry());
        let mut specs: Vec<&'static FunctionSpec> = inventory::iter::<FunctionSpec>().collect();
        specs.sort_by_key(|spec| spec.name);
        let mut functions: Vec<ExportFunction> = specs
            .iter()
            .map(|spec| ExportFunction {
                name: spec.name.to_string(),
                returns: spec.returns.to_string(),
                subject: spec.subject.map(str::to_string),
                calls: Vec::new(),
                bounds: Vec::new(),
            })
            .collect();
        for (index, spec) in specs.iter().enumerate() {
            for target in spec.called(&specs) {
                if let Some(at) = functions.iter().position(|f| f.name == target) {
                    functions[index].calls.push(at);
                }
            }
            for target in spec.bound(&specs) {
                if let Some(at) = functions.iter().position(|f| f.name == target) {
                    functions[index].bounds.push(at);
                }
            }
        }
        // specs were sorted before building, so `functions` is already in name order and the indices hold.
        export.functions = functions;
        let mut laws: Vec<ExportLaw> = crate::registry::conserved()
            .map(|law| ExportLaw {
                claim: law.claim.to_string(),
                quantity: law.quantity.to_string(),
                over: law.over.to_string(),
                equals: law.equals.to_string(),
            })
            .collect();
        laws.sort_by(|a, b| a.claim.cmp(&b.claim));
        export.laws = laws;
        let mut meta: std::collections::BTreeMap<&str, (&str, Option<&str>)> =
            inventory::iter::<ClaimSpec>()
                .map(|claim| (claim.name, (claim.module, claim.subject)))
                .chain(
                    inventory::iter::<SentenceSpec>()
                        .map(|sentence| (sentence.name, (sentence.module, None))),
                )
                .collect();
        for claim in &mut export.claims {
            if let Some((module, subject)) = meta.remove(claim.name.as_str()) {
                claim.module = module.to_string();
                claim.subject = subject.map(str::to_string);
            }
        }
        export
    }

    /// The subjects present, each with how many claims carry it. Sorted, so a caller can assign colours once and
    /// have them mean the same thing in every render.
    #[cfg(feature = "std")]
    pub fn subjects(&self) -> Vec<(String, usize)> {
        let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
        for claim in &self.claims {
            *counts
                .entry(claim.subject.as_deref().unwrap_or("Unmarked"))
                .or_default() += 1;
        }
        counts
            .into_iter()
            .map(|(name, count)| (name.to_string(), count))
            .collect()
    }

    /// The deepest claim: what the whole argument is standing on top of.
    pub fn apex(&self) -> Option<&ExportClaim> {
        self.claims.iter().max_by_key(|claim| claim.depth)
    }
}

/// One conservation law, as `maph conserved` prints it.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExportLaw {
    /// The claim that states it.
    pub claim: String,
    /// What is conserved.
    pub quantity: String,
    /// Over what.
    pub over: String,
    /// What the total equals.
    pub equals: String,
}
