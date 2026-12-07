//! A ledger for arguments: nodes, edges, and what each node stands on.
//!
//! The typed trees check wiring by construction — a step is only built from its
//! premise. This ledger trades that check for **sharing**: nodes are named by id,
//! so one premise can feed several steps and the argument is a DAG rather than a
//! list.
//!
//! The shape is the one a driver-facing context has: build a mutable value, call
//! it to record what you need and what you provide, and keep the value afterwards.

use std::fmt::Write;

/// What a node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The claim being argued for.
    Claim,
    /// The tower proves it.
    Checked,
    /// Someone else did; the label names the source.
    Cited,
    /// Named, not yet known.
    Blank,
}

impl Kind {
    /// The word used in renderings.
    pub const fn label(self) -> &'static str {
        match self {
            Kind::Claim => "claim",
            Kind::Checked => "checked",
            Kind::Cited => "cited",
            Kind::Blank => "blank",
        }
    }
}

/// A node's identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId(pub usize);

/// One node.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub kind: Kind,
    pub label: &'static str,
}

/// A directed acyclic graph, built by mutation.
///
/// Capacities are const generics, so an argument that outgrows its ledger fails
/// to compile rather than silently dropping an edge.
pub struct Graph<const NODES: usize, const EDGES: usize> {
    nodes: [Option<Node>; NODES],
    edges: [(NodeId, NodeId); EDGES],
    len: usize,
    edge_len: usize,
}

impl<const NODES: usize, const EDGES: usize> Graph<NODES, EDGES> {
    /// An empty graph.
    pub const fn new() -> Self {
        Self {
            nodes: [None; NODES],
            edges: [(NodeId(0), NodeId(0)); EDGES],
            len: 0,
            edge_len: 0,
        }
    }

    /// Record a node and get its id.
    pub const fn node(&mut self, kind: Kind, label: &'static str) -> NodeId {
        let id = NodeId(self.len);
        self.nodes[self.len] = Some(Node { kind, label });
        self.len += 1;
        id
    }

    /// Record that `node` stands on `premise`.
    pub const fn depends_on(&mut self, node: NodeId, premise: NodeId) {
        self.edges[self.edge_len] = (premise, node);
        self.edge_len += 1;
    }

    /// How many nodes have been recorded.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether nothing has been recorded.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// How many edges have been recorded.
    pub const fn edge_count(&self) -> usize {
        self.edge_len
    }

    /// Look a node up.
    pub fn node_at(&self, id: NodeId) -> Option<Node> {
        self.nodes.get(id.0).copied().flatten()
    }

    /// The first node whose label is exactly `label`.
    pub fn find(&self, label: &str) -> Option<NodeId> {
        self.nodes[..self.len]
            .iter()
            .position(|node| node.is_some_and(|node| node.label == label))
            .map(NodeId)
    }

    /// How many premises a node stands on.
    pub fn in_degree(&self, id: NodeId) -> usize {
        self.edges[..self.edge_len]
            .iter()
            .filter(|(_, dependent)| *dependent == id)
            .count()
    }

    /// How many nodes carry a kind.
    pub fn count(&self, kind: Kind) -> usize {
        self.nodes[..self.len]
            .iter()
            .flatten()
            .filter(|node| node.kind == kind)
            .count()
    }

    /// An indented listing: each node, then what it stands on.
    pub fn ledger(&self) -> String {
        let mut out = String::new();
        for index in 0..self.len {
            let node = self.nodes[index].expect("recorded node");
            let _ = writeln!(out, "[{}] {}", node.kind.label(), node.label);
            for (premise, dependent) in &self.edges[..self.edge_len] {
                if dependent.0 == index {
                    let premise = self.nodes[premise.0].expect("recorded premise");
                    let _ = writeln!(out, "    <- [{}] {}", premise.kind.label(), premise.label);
                }
            }
        }
        out
    }

    /// Mermaid, for a graph viewer: premises point at what they support.
    pub fn mermaid(&self) -> String {
        let mut out = String::from("graph TD\n");
        for (index, node) in self.nodes[..self.len].iter().enumerate() {
            let node = node.expect("recorded node");
            let label = node.label.replace('"', "'");
            let _ = writeln!(out, "  n{index}[\"[{}] {label}\"]", node.kind.label());
        }
        for (premise, dependent) in &self.edges[..self.edge_len] {
            let _ = writeln!(out, "  n{} --> n{}", premise.0, dependent.0);
        }
        out
    }
}

impl<const NODES: usize, const EDGES: usize> Default for Graph<NODES, EDGES> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn small() -> Graph<4, 4> {
        let mut graph = Graph::new();
        let root = graph.node(Kind::Claim, "the claim");
        let lemma = graph.node(Kind::Cited, "a lemma");
        let checked = graph.node(Kind::Checked, "an arithmetic fact");
        let gap = graph.node(Kind::Blank, "the missing step");
        graph.depends_on(lemma, root);
        graph.depends_on(gap, lemma);
        graph.depends_on(gap, checked);
        graph
    }

    #[test]
    fn a_premise_can_feed_several_steps() {
        const GRAPH: Graph<4, 4> = small();
        let gap = GRAPH.find("the missing step").unwrap();
        assert_eq!(GRAPH.in_degree(gap), 2);
        assert_eq!(GRAPH.len(), 4);
        assert_eq!(GRAPH.edge_count(), 3);
    }

    #[test]
    fn the_ledger_and_the_mermaid_agree() {
        const GRAPH: Graph<4, 4> = small();
        let ledger = GRAPH.ledger();
        assert!(ledger.contains("[blank] the missing step"));
        assert!(ledger.contains("<- [cited] a lemma"));
        let mermaid = GRAPH.mermaid();
        assert!(mermaid.starts_with("graph TD"));
        assert_eq!(mermaid.matches("-->").count(), 3);
    }
}
