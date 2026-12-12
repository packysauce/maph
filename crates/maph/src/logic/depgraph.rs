//! The dependency graph: names, edges, one topological order, and one visitor protocol.
//!
//! The claim graph and the declaration graph were the same shape with different payloads: a node has a name and the
//! names it rests on, and the useful operations -- edges, dangling edges, reverse edges, topological order, weak
//! components -- never looked at the payload. This module owns that shape once. A renderer is a [`Visitor`] over the
//! graph; `Text`, `Mermaid`, a JSON projection and a declaration summary are visitors, not traversals.
//!
//! # Effect composition
//!
//! A visitor's `node`/`finish` return `Result<Output, Error>`. `Option` is not an error: a renderer that wants to
//! skip a node returns `Option<Output>` in its own [`Visitor::Output`]. The [`VisitorExt`] adapters are deliberately
//! thin: `map` and `optional` compose with the standard `Result`/`Option` combinators, and an async driver can wrap
//! the same visitor without making every text renderer asynchronous. The recursive counterpart is
//! [`crate::tree::TreeVisitor`], which keeps the same `Output`/`Final`/`Error`/`finish` protocol.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::Future;

/// A node in a name-to-name dependency graph.
pub trait DepNode {
    /// The identity, which is also the name an edge uses.
    fn name(&self) -> &'static str;
    /// The names this node rests on.
    fn needs(&self) -> &[&'static str];
    /// Is this a root? A declaration graph uses this; a claim graph may ignore it.
    fn is_root(&self) -> bool {
        false
    }
}

/// A weak component of a dependency graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// The names in the component, sorted.
    pub names: Vec<&'static str>,
    /// Does the component contain at least one root?
    pub has_root: bool,
}

/// A name-to-name dependency graph.
#[derive(Clone, Debug)]
pub struct DepGraph<N> {
    nodes: Vec<N>,
    index: BTreeMap<&'static str, usize>,
}

impl<N> Default for DepGraph<N> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            index: BTreeMap::new(),
        }
    }
}

impl<N: DepNode> DepGraph<N> {
    /// Build a graph from nodes. A later duplicate name replaces the first in the index, matching the old
    /// declaration graph.
    pub fn new(nodes: Vec<N>) -> Self {
        let mut index = BTreeMap::new();
        for (position, node) in nodes.iter().enumerate() {
            index.insert(node.name(), position);
        }
        Self { nodes, index }
    }

    /// The nodes, in insertion order.
    pub fn nodes(&self) -> &[N] {
        &self.nodes
    }

    /// The node named `name`, when it exists.
    pub fn node(&self, name: &str) -> Option<&N> {
        self.index.get(name).map(|position| &self.nodes[*position])
    }

    /// How many edges the graph has.
    pub fn edges(&self) -> usize {
        self.nodes.iter().map(|node| node.needs().len()).sum()
    }

    /// The edges whose target is not a node.
    pub fn dangling(&self) -> Vec<(&'static str, &'static str)> {
        let mut found = Vec::new();
        for node in &self.nodes {
            for need in node.needs() {
                if !self.index.contains_key(need) {
                    found.push((node.name(), *need));
                }
            }
        }
        found
    }

    /// Who rests on this node.
    pub fn rested_on_by(&self, name: &str) -> Vec<&'static str> {
        self.nodes
            .iter()
            .filter(|node| node.needs().contains(&name))
            .map(|node| node.name())
            .collect()
    }

    /// How many nodes rest on nothing.
    pub fn foundations(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.needs().is_empty())
            .count()
    }

    /// How many roots the graph has.
    pub fn roots(&self) -> usize {
        self.nodes.iter().filter(|node| node.is_root()).count()
    }

    /// A topological order: every node after its needs. A cycle is the order's failure.
    pub fn order(&self) -> Result<Vec<&'static str>, Vec<&'static str>> {
        let mut remaining: BTreeSet<&'static str> =
            self.nodes.iter().map(|node| node.name()).collect();
        let mut ordered = Vec::new();
        loop {
            let ready: Vec<&'static str> = remaining
                .iter()
                .copied()
                .filter(|name| {
                    self.index
                        .get(name)
                        .map(|position| {
                            self.nodes[*position].needs().iter().all(|need| {
                                !remaining.contains(need) || !self.index.contains_key(need)
                            })
                        })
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
            Err(remaining.into_iter().collect())
        }
    }

    /// The nodes no root reaches, in name order.
    pub fn orphans(&self) -> Vec<&'static str> {
        let seen = self.reachable();
        let mut names: Vec<&'static str> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(position, _)| !seen[*position])
            .map(|(_, node)| node.name())
            .collect();
        names.sort_unstable();
        names
    }

    /// Which positions a root reaches.
    pub fn reachable(&self) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let mut queue: VecDeque<usize> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.is_root())
            .map(|(position, _)| position)
            .collect();
        while let Some(position) = queue.pop_front() {
            if seen[position] {
                continue;
            }
            seen[position] = true;
            for need in self.nodes[position].needs() {
                if let Some(target) = self.index.get(need)
                    && !seen[*target]
                {
                    queue.push_back(*target);
                }
            }
        }
        seen
    }

    /// Every weak component, with whether it contains a root.
    pub fn components(&self) -> Vec<Component> {
        let mut adjacent: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        for (position, node) in self.nodes.iter().enumerate() {
            for need in node.needs() {
                if let Some(target) = self.index.get(need) {
                    adjacent[position].push(*target);
                    adjacent[*target].push(position);
                }
            }
        }

        let mut seen = vec![false; self.nodes.len()];
        let mut components = Vec::new();
        for start in 0..self.nodes.len() {
            if seen[start] {
                continue;
            }
            let mut queue = VecDeque::from([start]);
            let mut names = Vec::new();
            let mut has_root = false;
            while let Some(position) = queue.pop_front() {
                if seen[position] {
                    continue;
                }
                seen[position] = true;
                has_root |= self.nodes[position].is_root();
                names.push(self.nodes[position].name());
                for next in &adjacent[position] {
                    if !seen[*next] {
                        queue.push_back(*next);
                    }
                }
            }
            names.sort_unstable();
            components.push(Component { names, has_root });
        }
        components.sort_by(|left, right| left.names.cmp(&right.names));
        components
    }

    /// The components with no root.
    pub fn disconnected(&self) -> Vec<Component> {
        self.components()
            .into_iter()
            .filter(|component| !component.has_root)
            .collect()
    }

    /// Walk every node in insertion order, letting the visitor decide what it reads as.
    ///
    /// The walk is fallible because a visitor can refuse; a graph cycle is a separate `order` finding.
    pub fn walk<V: Visitor<N>>(&self, visitor: &mut V) -> Result<V::Final, V::Error> {
        let mut visited = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            visited.push(visitor.node(self, node)?);
        }
        visitor.finish(visited)
    }

    /// The same walk, awaiting each node.
    ///
    /// This is the external-export seam: a visitor can await a file, a socket, or a process without making the
    /// synchronous text renderers asynchronous. Wrap an existing [`Visitor`] with [`VisitorExt::future`] to use it
    /// here.
    pub async fn walk_async<V: AsyncVisitor<N>>(
        &self,
        visitor: &mut V,
    ) -> Result<V::Final, V::Error> {
        let mut visited = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            visited.push(visitor.node(self, node).await?);
        }
        visitor.finish(visited).await
    }
}

/// A renderer over a [`DepGraph`]. The output is a value, not a hidden writer.
pub trait Visitor<N> {
    /// What one node produces.
    type Output;
    /// What the completed walk produces.
    type Final;
    /// Why the visitor refused.
    type Error;
    /// One node, with the graph available for reverse edges and graph-level questions.
    fn node(&mut self, graph: &DepGraph<N>, node: &N) -> Result<Self::Output, Self::Error>;
    /// Combine every visited output. This is where a header, an index, or a depth is assembled.
    fn finish(&mut self, visited: Vec<Self::Output>) -> Result<Self::Final, Self::Error>;
}

/// A renderer over a [`DepGraph`] that awaits each node.
///
/// This is deliberately separate from [`Visitor`]: making the synchronous text renderers return futures would make
/// every caller pay for an executor it does not use. The adapter [`FutureVisitor`] lifts any synchronous [`Visitor`]
/// into this trait.
pub trait AsyncVisitor<N> {
    /// What one node produces.
    type Output;
    /// What the completed walk produces.
    type Final;
    /// Why the visitor refused.
    type Error;

    /// One node, with the graph available for reverse edges and graph-level questions.
    fn node<'a>(
        &'a mut self,
        graph: &'a DepGraph<N>,
        node: &'a N,
    ) -> impl Future<Output = Result<Self::Output, Self::Error>> + 'a
    where
        Self::Output: 'a,
        Self::Error: 'a;

    /// Combine every visited output.
    fn finish<'a>(
        &'a mut self,
        visited: Vec<Self::Output>,
    ) -> impl Future<Output = Result<Self::Final, Self::Error>> + 'a
    where
        Self::Final: 'a,
        Self::Error: 'a;
}

/// Lift a synchronous [`Visitor`] into an [`AsyncVisitor`].
///
/// The adapter returns `ready` futures: a text renderer remains synchronous, but it can be driven by an async
/// export without a second implementation. The reverse direction is intentionally not provided; an asynchronous
/// visitor that really awaits I/O cannot be made synchronous without blocking.
pub struct FutureVisitor<V> {
    inner: V,
}

impl<V> FutureVisitor<V> {
    /// Wrap a visitor.
    pub fn of(inner: V) -> Self {
        Self { inner }
    }
}

impl<N, V: Visitor<N>> AsyncVisitor<N> for FutureVisitor<V> {
    type Output = V::Output;
    type Final = V::Final;
    type Error = V::Error;

    fn node<'a>(
        &'a mut self,
        graph: &'a DepGraph<N>,
        node: &'a N,
    ) -> impl Future<Output = Result<Self::Output, Self::Error>> + 'a
    where
        Self::Output: 'a,
        Self::Error: 'a,
    {
        core::future::ready(self.inner.node(graph, node))
    }

    fn finish<'a>(
        &'a mut self,
        visited: Vec<Self::Output>,
    ) -> impl Future<Output = Result<Self::Final, Self::Error>> + 'a
    where
        Self::Final: 'a,
        Self::Error: 'a,
    {
        core::future::ready(self.inner.finish(visited))
    }
}

/// The plain-text renderer: one line per node, with its needs and who rests on it.
#[cfg(feature = "std")]
pub struct Text<N: DepNode> {
    /// Lines accumulated.
    pub lines: Vec<String>,
    /// The graph being described, for the reverse edges.
    pub graph: DepGraph<N>,
}

#[cfg(feature = "std")]
impl<N: DepNode> Text<N> {
    /// A visitor over `graph`.
    pub fn of(graph: impl Into<DepGraph<N>>) -> Self {
        Self {
            lines: Vec::new(),
            graph: graph.into(),
        }
    }
}

#[cfg(feature = "std")]
impl<N: DepNode> Visitor<N> for Text<N> {
    type Output = ();
    type Final = ();
    type Error = core::convert::Infallible;

    fn node(&mut self, graph: &DepGraph<N>, node: &N) -> Result<(), Self::Error> {
        if node.needs().is_empty() {
            self.lines
                .push(format!("{}\n  rests on nothing", node.name()));
            return Ok(());
        }
        let above = graph.rested_on_by(node.name());
        self.lines.push(format!(
            "{}\n  rests on:     {}\n  rested on by: {}",
            node.name(),
            node.needs().join(", "),
            if above.is_empty() {
                "nothing".to_string()
            } else {
                above.join(", ")
            }
        ));
        Ok(())
    }

    fn finish(&mut self, _visited: Vec<()>) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// The Mermaid renderer for any dependency graph.
#[cfg(feature = "std")]
#[derive(Default)]
pub struct Mermaid {
    /// The diagram so far.
    pub text: String,
}

#[cfg(feature = "std")]
impl<N: DepNode> Visitor<N> for Mermaid {
    type Output = ();
    type Final = ();
    type Error = core::convert::Infallible;

    fn node(&mut self, _graph: &DepGraph<N>, node: &N) -> Result<(), Self::Error> {
        if node.needs().is_empty() {
            return Ok(());
        }
        for need in node.needs() {
            self.text
                .push_str(&format!("  {} --> {}\n", node.name(), need));
        }
        Ok(())
    }

    fn finish(&mut self, _visited: Vec<()>) -> Result<(), Self::Error> {
        let edges = self.text.clone();
        self.text = format!("flowchart RL\n{edges}");
        Ok(())
    }
}

/// A graph that can be walked by a [`Visitor`].
pub trait Walk {
    /// The node type.
    type Node;
    /// Walk this graph.
    fn walk<V: Visitor<Self::Node>>(&self, visitor: &mut V) -> Result<V::Final, V::Error>;
}

/// Thin adapters, so renderers compose with the standard combinators instead of inventing a traversal.
pub trait VisitorExt<N>: Visitor<N> + Sized {
    /// Keep a node's output or turn it into `None`, without making absence an error.
    fn optional(self) -> Optional<Self> {
        Optional { inner: self }
    }

    /// Transform only the finished document.
    fn map_final<U, F>(self, map: F) -> MapFinal<Self, F>
    where
        F: FnMut(Self::Final) -> U,
    {
        MapFinal { inner: self, map }
    }

    /// Lift this visitor into the async protocol with `ready` futures.
    fn future(self) -> FutureVisitor<Self> {
        FutureVisitor::of(self)
    }
}

impl<N, V: Visitor<N>> VisitorExt<N> for V {}

/// The `optional` adapter. A node still renders; the caller can choose to drop it downstream.
pub struct Optional<V> {
    inner: V,
}

impl<N, V: Visitor<N>> Visitor<N> for Optional<V> {
    type Output = Option<V::Output>;
    type Final = Option<V::Final>;
    type Error = V::Error;

    fn node(&mut self, graph: &DepGraph<N>, node: &N) -> Result<Option<V::Output>, V::Error> {
        self.inner.node(graph, node).map(Some)
    }

    fn finish(&mut self, visited: Vec<Option<V::Output>>) -> Result<Option<V::Final>, V::Error> {
        self.inner
            .finish(visited.into_iter().flatten().collect())
            .map(Some)
    }
}

/// The final-only adapter: per-node outputs stay untouched, the finished document changes.
pub struct MapFinal<V, F> {
    inner: V,
    map: F,
}

impl<N, V, U, F> Visitor<N> for MapFinal<V, F>
where
    V: Visitor<N>,
    F: FnMut(V::Final) -> U,
{
    type Output = V::Output;
    type Final = U;
    type Error = V::Error;

    fn node(&mut self, graph: &DepGraph<N>, node: &N) -> Result<V::Output, V::Error> {
        self.inner.node(graph, node)
    }

    fn finish(&mut self, visited: Vec<V::Output>) -> Result<U, V::Error> {
        self.inner.finish(visited).map(&mut self.map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    struct TestNode(&'static str, Vec<&'static str>, bool);

    impl DepNode for TestNode {
        fn name(&self) -> &'static str {
            self.0
        }

        fn needs(&self) -> &[&'static str] {
            &self.1
        }

        fn is_root(&self) -> bool {
            self.2
        }
    }

    fn graph() -> DepGraph<TestNode> {
        DepGraph::new(vec![
            TestNode("a", vec!["b", "missing"], true),
            TestNode("b", vec!["c"], false),
            TestNode("c", vec![], false),
        ])
    }

    #[test]
    fn one_shape_orders_and_reports_dangling_edges() {
        let graph = graph();
        assert_eq!(graph.order().unwrap(), vec!["c", "b", "a"]);
        assert_eq!(graph.dangling(), vec![("a", "missing")]);
        assert_eq!(graph.rested_on_by("c"), vec!["b"]);
        assert_eq!(graph.roots(), 1);
    }

    struct Count;

    impl Visitor<TestNode> for Count {
        type Output = usize;
        type Final = usize;
        type Error = core::convert::Infallible;

        fn node(&mut self, _: &DepGraph<TestNode>, _: &TestNode) -> Result<usize, Self::Error> {
            Ok(1)
        }

        fn finish(&mut self, visited: Vec<usize>) -> Result<usize, Self::Error> {
            Ok(visited.iter().sum())
        }
    }

    #[test]
    fn a_visitor_composes_through_optional() {
        let graph = graph();
        let mut visitor = Count.optional();
        assert_eq!(graph.walk(&mut visitor).unwrap(), Some(3));
    }

    #[test]
    fn a_final_composes_without_touching_nodes() {
        let graph = graph();
        let mut visitor = Count.map_final(|count| format!("{count} nodes"));
        assert_eq!(graph.walk(&mut visitor).unwrap(), "3 nodes");
    }

    struct Noop;

    impl std::task::Wake for Noop {
        fn wake(self: std::sync::Arc<Self>) {}
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let waker = std::task::Waker::from(std::sync::Arc::new(Noop));
        let mut context = std::task::Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(value) => value,
            std::task::Poll::Pending => panic!("the ready adapter returned Pending"),
        }
    }

    #[test]
    fn a_sync_visitor_rides_the_future_adapter() {
        let graph = graph();
        let mut visitor = Count.future();
        assert_eq!(block_on(graph.walk_async(&mut visitor)).unwrap(), 3);
    }
}
