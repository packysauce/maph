//! The tree walk, sharing the dependency graph's effect protocol.
//!
//! A dependency graph is flat: a node names the nodes it rests on, and the visitor sees one
//! node at a time. A proof tree is recursive: a node already holds its visited children. The
//! shapes differ, but the protocol does not — [`TreeVisitor`] has the same `Output`, `Final`,
//! `Error`, fallible methods, and one `finish` as [`crate::depgraph::Visitor`]. A renderer can
//! therefore use `?`, `Result`, `Option`, and the adapters in [`TreeVisitorExt`] in the same way
//! on either shape.
//!
//! `render` builds one node's output; `walk` is the driver that calls `render` and then exactly
//! one `finish`. A recursive implementation never calls `finish` on a child, so a visitor that
//! accumulates output cannot accidentally finish once per subtree.

/// A recursive tree that lets a [`TreeVisitor`] decide what its nodes mean.
pub trait Tree {
    /// Build this node's output, visiting its children first.
    fn render<V: TreeVisitor>(&self, visitor: &mut V) -> Result<V::Output, V::Error>;

    /// Visit the whole tree and finish once.
    fn walk<V: TreeVisitor>(&self, visitor: &mut V) -> Result<V::Final, V::Error> {
        let root = self.render(visitor)?;
        visitor.finish(root)
    }
}

/// A destination for a tree walk.
pub trait TreeVisitor {
    /// What one node produces.
    type Output;
    /// What the completed walk produces.
    type Final;
    /// Why the visitor refused.
    type Error;

    /// A leaf that knows its own statement and its own proof term.
    fn leaf(
        &mut self,
        name: &str,
        statement: &str,
        proof: &str,
    ) -> Result<Self::Output, Self::Error>;

    /// A leaf taken on a source's authority: no proof term, and it must render as an axiom.
    fn axiom(
        &mut self,
        name: &str,
        statement: &str,
        source: &str,
    ) -> Result<Self::Output, Self::Error>;

    /// A node: its own name, the field names the derive walked, and its visited children.
    ///
    /// The field names are the edge labels of the tree. Passing them is what stops a node from
    /// being a blank line between its children: a struct can say which step is `values` and
    /// which is `divergence`, not merely that it has thirteen of them.
    fn node(
        &mut self,
        name: &str,
        fields: &'static [&'static str],
        children: Vec<Self::Output>,
    ) -> Result<Self::Output, Self::Error>;

    /// Finish the walk. Called once, after the root's `render`.
    fn finish(&mut self, root: Self::Output) -> Result<Self::Final, Self::Error>;
}

/// Thin adapters, mirroring [`crate::depgraph::VisitorExt`].
pub trait TreeVisitorExt: TreeVisitor + Sized {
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
}

impl<V: TreeVisitor> TreeVisitorExt for V {}

/// The `optional` adapter. A node still renders; the caller can choose to drop it downstream.
pub struct Optional<V> {
    inner: V,
}

impl<V: TreeVisitor> TreeVisitor for Optional<V> {
    type Output = Option<V::Output>;
    type Final = Option<V::Final>;
    type Error = V::Error;

    fn leaf(
        &mut self,
        name: &str,
        statement: &str,
        proof: &str,
    ) -> Result<Option<V::Output>, V::Error> {
        self.inner.leaf(name, statement, proof).map(Some)
    }

    fn axiom(
        &mut self,
        name: &str,
        statement: &str,
        source: &str,
    ) -> Result<Option<V::Output>, V::Error> {
        self.inner.axiom(name, statement, source).map(Some)
    }

    fn node(
        &mut self,
        name: &str,
        fields: &'static [&'static str],
        children: Vec<Option<V::Output>>,
    ) -> Result<Option<V::Output>, V::Error> {
        self.inner
            .node(name, fields, children.into_iter().flatten().collect())
            .map(Some)
    }

    fn finish(&mut self, root: Option<V::Output>) -> Result<Option<V::Final>, V::Error> {
        match root {
            Some(root) => self.inner.finish(root).map(Some),
            None => Ok(None),
        }
    }
}

/// The final-only adapter: per-node outputs stay untouched, the finished document changes.
pub struct MapFinal<V, F> {
    inner: V,
    map: F,
}

impl<V, U, F> TreeVisitor for MapFinal<V, F>
where
    V: TreeVisitor,
    F: FnMut(V::Final) -> U,
{
    type Output = V::Output;
    type Final = U;
    type Error = V::Error;

    fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> Result<V::Output, V::Error> {
        self.inner.leaf(name, statement, proof)
    }

    fn axiom(&mut self, name: &str, statement: &str, source: &str) -> Result<V::Output, V::Error> {
        self.inner.axiom(name, statement, source)
    }

    fn node(
        &mut self,
        name: &str,
        fields: &'static [&'static str],
        children: Vec<V::Output>,
    ) -> Result<V::Output, V::Error> {
        self.inner.node(name, fields, children)
    }

    fn finish(&mut self, root: V::Output) -> Result<U, V::Error> {
        self.inner.finish(root).map(&mut self.map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    enum Node {
        Leaf,
        Branch(Vec<Node>),
    }

    impl Tree for Node {
        fn render<V: TreeVisitor>(&self, visitor: &mut V) -> Result<V::Output, V::Error> {
            match self {
                Node::Leaf => visitor.leaf("leaf", "True", "trivial"),
                Node::Branch(children) => {
                    let children = children
                        .iter()
                        .map(|child| child.render(visitor))
                        .collect::<Result<Vec<_>, _>>()?;
                    visitor.node("branch", &["children"], children)
                }
            }
        }
    }

    struct Sum;

    impl TreeVisitor for Sum {
        type Output = usize;
        type Final = usize;
        type Error = core::convert::Infallible;

        fn leaf(
            &mut self,
            _name: &str,
            _statement: &str,
            _proof: &str,
        ) -> Result<usize, Self::Error> {
            Ok(1)
        }

        fn axiom(
            &mut self,
            _name: &str,
            _statement: &str,
            _source: &str,
        ) -> Result<usize, Self::Error> {
            Ok(1)
        }

        fn node(
            &mut self,
            _name: &str,
            _fields: &'static [&'static str],
            children: Vec<usize>,
        ) -> Result<usize, Self::Error> {
            Ok(children.into_iter().sum())
        }

        fn finish(&mut self, root: usize) -> Result<usize, Self::Error> {
            Ok(root)
        }
    }

    #[test]
    fn a_tree_walk_finishes_once_with_the_root_output() {
        let tree = Node::Branch(vec![Node::Leaf, Node::Branch(vec![Node::Leaf])]);
        assert_eq!(tree.walk(&mut Sum).unwrap(), 2);
    }

    #[test]
    fn a_final_composes_without_touching_nodes() {
        let tree = Node::Branch(vec![Node::Leaf, Node::Leaf]);
        let mut visitor = Sum.map_final(|count| format!("{count} leaves"));
        assert_eq!(tree.walk(&mut visitor).unwrap(), "2 leaves");
    }

    #[test]
    fn an_optional_tree_keeps_the_same_shape() {
        let tree = Node::Branch(vec![Node::Leaf, Node::Leaf]);
        let mut visitor = Sum.optional();
        assert_eq!(tree.walk(&mut visitor).unwrap(), Some(2));
    }

    struct Refuses;

    impl TreeVisitor for Refuses {
        type Output = ();
        type Final = ();
        type Error = &'static str;

        fn leaf(&mut self, _name: &str, _statement: &str, _proof: &str) -> Result<(), Self::Error> {
            Err("refused")
        }

        fn axiom(
            &mut self,
            _name: &str,
            _statement: &str,
            _source: &str,
        ) -> Result<(), Self::Error> {
            Err("refused")
        }

        fn node(
            &mut self,
            _name: &str,
            _fields: &'static [&'static str],
            _children: Vec<()>,
        ) -> Result<(), Self::Error> {
            Err("refused")
        }

        fn finish(&mut self, _root: ()) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    #[test]
    fn a_refusal_stops_the_walk() {
        assert_eq!(Node::Leaf.walk(&mut Refuses).unwrap_err(), "refused");
    }
}
