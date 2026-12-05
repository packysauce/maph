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
#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// The claim's name, which is also its identity.
    pub name: &'static str,
    /// The claims it says it rests on.
    pub needs: &'static [&'static str],
    /// What it says, when the doc comment gave a sentence.
    pub says: Option<&'static str>,
}

impl Node {
    /// A claim that rests on nothing: a foundation, or an undeclared gap -- the visitor cannot tell which.
    pub fn is_foundation(&self) -> bool {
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
    /// Build it from the linker registry.
    #[cfg(feature = "registry")]
    pub fn from_registry() -> Self {
        let mut nodes: Vec<Node> = inventory::iter::<ClaimSpec>()
            .filter(|claim| claim.is_claim)
            .map(|claim| Node {
                name: claim.name,
                needs: claim.needs,
                says: claim.says,
            })
            // a sentence is a check too, and it carries its own edges
            .chain(
                inventory::iter::<crate::registry::SentenceSpec>().map(|sentence| Node {
                    name: sentence.name,
                    needs: sentence.needs,
                    says: None,
                }),
            )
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
            for need in node.needs {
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
    /// that stood in `carry deps` was this algorithm with the answer thrown away.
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
    pub fn of(graph: ClaimGraph) -> Self {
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
        for need in node.needs {
            self.text
                .push_str(&format!("  {} --> {}\n", node.name, need));
        }
    }

    fn finish(&mut self, _visited: Vec<()>) -> () {
        let edges = self.text.clone();
        self.text = format!("flowchart RL\n{edges}");
    }
}
