//! The AST as a **graph**, so a pass can name a node instead of matching pieces of syntax.
//!
//! The emitter used to recognise shapes by hand: a `match` over `syn::Expr` that knows paths, calls, binary
//! operators, `while` and `if`, and refuses everything else. That is a translator with a vocabulary of its own, and
//! nothing says which expressions it silently does not model. This module gives each subexpression an id, a `shape`
//! and a `path`, so "what does this target not know how to spell" becomes a question about the graph.
//!
//! # One copy, addressed by path
//!
//! A node does not hold its own expression. It holds the **path** to it -- child indices from the root -- and the
//! graph holds the root. Two copies of a tree drift; a path cannot. Replacing a node's expression is therefore a walk
//! down that path, and re-flattening is how the graph learns a rewrite happened.
//!
//! # The edges are not only subexpressions
//!
//! `syn` already carries the thing the runtime IR cannot express: a **binding**. `let x = ..` and a later `Path("x")`
//! are one node with two positions, and `Shape::Let`/`Shape::Path` are how this graph says so. That is the cell a
//! Lean-low dialect needs, and the reason to start from the AST rather than from a table of operations.

use syn::Expr;

/// A node index in an [`AstGraph`].
pub(crate) type ExprId = usize;

/// The shape of an expression, as much of it as a rule needs to name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// An integer literal.
    Lit(i128),
    /// A name, which may or may not be in scope.
    Path(String),
    /// A binary operator.
    Binary(BinKind),
    /// A prefix operator.
    Unary(UnKind),
    /// A call, by the last path segment.
    Call(String),
    /// A `let`, by the name it binds.
    Let(String),
    /// A block.
    Block,
    /// `if`.
    If,
    /// `while`.
    While,
    /// `for`.
    For,
    /// Indexing.
    Index,
    /// Field access.
    Field(String),
    /// A method call, by its name.
    Method(String),
    /// Anything this graph does not name, which a target must refuse rather than skip.
    Other,
}

/// A binary operator, by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BinKind {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    Other,
}

/// A prefix operator, by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnKind {
    Neg,
    Not,
    Other,
}

/// One node: a shape, and where its expression lives in the root.
#[derive(Clone, Debug)]
pub(crate) struct AstNode {
    /// What the expression is.
    pub(crate) shape: Shape,
    /// Child indices from the root.
    pub(crate) path: Vec<usize>,
    /// How many subexpressions this node has, in the order [`children`] yields them.
    pub(crate) arity: usize,
    /// The names this node binds. A block binds what its `let` statements name, and an `Expr::Let` binds its pattern;
    /// nothing else binds anything.
    pub(crate) binds: Vec<String>,
}

/// The names a block binds, in order.
fn bound_by(expression: &Expr) -> Vec<String> {
    let mut names = Vec::new();
    if let Expr::Block(block) = expression {
        for statement in &block.block.stmts {
            if let syn::Stmt::Local(local) = statement
                && let syn::Pat::Ident(ident) = &local.pat
            {
                names.push(ident.ident.to_string());
            }
        }
    }
    if let Expr::Let(let_) = expression
        && let syn::Pat::Ident(ident) = &*let_.pat
    {
        names.push(ident.ident.to_string());
    }
    names
}

/// The body as a graph of named nodes.
#[derive(Clone, Debug)]
pub(crate) struct AstGraph {
    /// The expression the paths are relative to.
    pub(crate) root: Expr,
    /// Every node, children before parents.
    pub(crate) nodes: Vec<AstNode>,
}

/// The subexpressions of an expression, in the order a path index addresses them.
///
/// A variant this does not name yields **no** children, which is why [`Shape::Other`] exists: the graph says "there is
/// something here I cannot see into" rather than pretending the expression is a leaf.
pub(crate) fn children(expression: &Expr) -> Vec<&Expr> {
    match expression {
        Expr::Binary(binary) => vec![&binary.left, &binary.right],
        Expr::Unary(unary) => vec![&unary.expr],
        Expr::Call(call) => call.args.iter().collect(),
        Expr::MethodCall(method) => {
            let mut out = vec![&*method.receiver];
            out.extend(method.args.iter());
            out
        }
        Expr::Index(index) => vec![&index.expr, &index.index],
        Expr::Field(field) => vec![&field.base],
        Expr::Paren(paren) => vec![&paren.expr],
        Expr::Group(group) => vec![&group.expr],
        // a block is not an expression child: `if`/`while`/`for` contribute their scrutinee, and the body is
        // reached through its own statements when something models blocks
        Expr::If(if_) => vec![&if_.cond],
        Expr::While(while_) => vec![&while_.cond],
        Expr::ForLoop(for_) => vec![&for_.expr],
        Expr::Block(block) => block
            .block
            .stmts
            .iter()
            .filter_map(statement_expr)
            .collect(),
        Expr::Let(let_) => vec![&let_.expr],
        _ => Vec::new(),
    }
}

/// The expression a statement carries, if it carries one.
fn statement_expr(statement: &syn::Stmt) -> Option<&Expr> {
    match statement {
        syn::Stmt::Expr(expression, _) => Some(expression),
        syn::Stmt::Local(local) => local.init.as_ref().map(|init| &*init.expr),
        _ => None,
    }
}

/// The shape of an expression.
pub(crate) fn shape(expression: &Expr) -> Shape {
    match expression {
        Expr::Lit(lit) => match &lit.lit {
            syn::Lit::Int(int) => int
                .base10_parse::<i128>()
                .map(Shape::Lit)
                .unwrap_or(Shape::Other),
            _ => Shape::Other,
        },
        Expr::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| Shape::Path(segment.ident.to_string()))
            .unwrap_or(Shape::Other),
        Expr::Binary(binary) => Shape::Binary(match binary.op {
            syn::BinOp::Add(_) => BinKind::Add,
            syn::BinOp::Sub(_) => BinKind::Sub,
            syn::BinOp::Mul(_) => BinKind::Mul,
            syn::BinOp::Div(_) => BinKind::Div,
            syn::BinOp::Rem(_) => BinKind::Rem,
            syn::BinOp::Lt(_) => BinKind::Lt,
            syn::BinOp::Le(_) => BinKind::Le,
            syn::BinOp::Gt(_) => BinKind::Gt,
            syn::BinOp::Ge(_) => BinKind::Ge,
            syn::BinOp::Eq(_) => BinKind::Eq,
            syn::BinOp::Ne(_) => BinKind::Ne,
            syn::BinOp::And(_) => BinKind::And,
            syn::BinOp::Or(_) => BinKind::Or,
            _ => BinKind::Other,
        }),
        Expr::Unary(unary) => Shape::Unary(match unary.op {
            syn::UnOp::Neg(_) => UnKind::Neg,
            syn::UnOp::Not(_) => UnKind::Not,
            _ => UnKind::Other,
        }),
        Expr::Call(call) => match &*call.func {
            Expr::Path(path) => path
                .path
                .segments
                .last()
                .map(|segment| Shape::Call(segment.ident.to_string()))
                .unwrap_or(Shape::Other),
            _ => Shape::Other,
        },
        Expr::MethodCall(method) => Shape::Method(method.method.to_string()),
        Expr::Field(field) => match &field.member {
            syn::Member::Named(ident) => Shape::Field(ident.to_string()),
            syn::Member::Unnamed(index) => Shape::Field(index.index.to_string()),
        },
        Expr::Let(let_) => match &*let_.pat {
            syn::Pat::Ident(ident) => Shape::Let(ident.ident.to_string()),
            _ => Shape::Other,
        },
        Expr::Block(_) => Shape::Block,
        Expr::If(_) => Shape::If,
        Expr::While(_) => Shape::While,
        Expr::ForLoop(_) => Shape::For,
        Expr::Index(_) => Shape::Index,
        _ => Shape::Other,
    }
}

impl AstGraph {
    /// Flatten an expression into nodes, children first.
    pub(crate) fn of(expression: &Expr) -> Self {
        fn walk(expression: &Expr, path: &mut Vec<usize>, nodes: &mut Vec<AstNode>) {
            let kids = children(expression);
            for (index, child) in kids.iter().enumerate() {
                path.push(index);
                walk(child, path, nodes);
                path.pop();
            }
            nodes.push(AstNode {
                shape: shape(expression),
                path: path.clone(),
                arity: kids.len(),
                binds: bound_by(expression),
            });
        }

        let mut nodes = Vec::new();
        walk(expression, &mut Vec::new(), &mut nodes);
        Self {
            root: expression.clone(),
            nodes,
        }
    }

    /// How many nodes the graph has.
    pub(crate) fn len(&self) -> usize {
        self.nodes.len()
    }

    /// How many nodes are shapes this graph cannot name -- each one is an expression a target must refuse rather
    /// than skip, and counting them is the point of saying so.
    pub(crate) fn unrecognised(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.shape == Shape::Other)
            .count()
    }

    /// The expression at a path.
    pub(crate) fn at(&self, path: &[usize]) -> Option<&Expr> {
        let mut here = &self.root;
        for index in path {
            here = *children(here).get(*index)?;
        }
        Some(here)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn a_binary_expression_is_three_nodes_in_child_order() {
        let expression: Expr = parse_quote!(a + 1);
        let graph = AstGraph::of(&expression);
        assert_eq!(graph.len(), 3);
        // children first: the leaf, the literal, then the operator
        assert_eq!(graph.nodes[0].shape, Shape::Path("a".into()));
        assert_eq!(graph.nodes[1].shape, Shape::Lit(1));
        assert_eq!(graph.nodes[2].shape, Shape::Binary(BinKind::Add));
        assert!(graph.nodes[2].path.is_empty(), "the root has an empty path");
    }

    #[test]
    fn every_path_resolves_back_to_the_expression_it_names() {
        let expression: Expr = parse_quote!((a / b) * b == a);
        let graph = AstGraph::of(&expression);
        assert!(graph.len() > 5);
        for node in &graph.nodes {
            let found = graph.at(&node.path).expect("a node's path resolves");
            assert_eq!(shape(found), node.shape, "a path named a different node");
        }
    }

    /// A binder is a node like any other, which is what the runtime IR cannot say.
    #[test]
    fn a_let_names_what_it_binds() {
        let expression: Expr = parse_quote!({
            let d = 2;
            d
        });
        let graph = AstGraph::of(&expression);
        assert!(
            graph
                .nodes
                .iter()
                .any(|node| node.binds.contains(&"d".to_string())),
            "the binder was not named"
        );
    }

    #[test]
    fn a_shape_the_graph_cannot_name_is_counted() {
        let expression: Expr = parse_quote!(unsafe { x });
        let graph = AstGraph::of(&expression);
        assert!(
            graph.unrecognised() > 0,
            "an unnamed shape was silently treated as a leaf"
        );
    }
}
