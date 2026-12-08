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
    /// Child indices from the root. Read by the tests and by [`AstGraph::at`], which is what proves a node still
    /// names the expression it was made from.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) path: Vec<usize>,
    /// How many subexpressions this node has, in the order [`children`] yields them.
    #[cfg_attr(not(test), allow(dead_code))]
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
        // the callee is part of the expression: `Chi::<5>::value(-1)` names `Chi`, and leaving the path out meant a
        // type-root inside a call was invisible
        Expr::Call(call) => std::iter::once(&*call.func)
            .chain(call.args.iter())
            .collect(),
        Expr::MethodCall(method) => {
            let mut out = vec![&*method.receiver];
            out.extend(method.args.iter());
            out
        }
        Expr::Index(index) => vec![&index.expr, &index.index],
        Expr::Field(field) => vec![&field.base],
        Expr::Paren(paren) => vec![&paren.expr],
        Expr::Group(group) => vec![&group.expr],
        // A block *is* a source of children: its statements. Leaving them out hid the whole body of an `if` from the
        // graph, which the corpus test caught the same way it caught the assignment -- by disagreeing with the token
        // walker about who a function calls.
        Expr::If(if_) => std::iter::once(&*if_.cond)
            .chain(block_exprs(&if_.then_branch))
            .chain(
                if_.else_branch
                    .iter()
                    .flat_map(|(_, other)| match &**other {
                        Expr::Block(block) => block_exprs(&block.block),
                        other => vec![other],
                    }),
            )
            .collect(),
        Expr::While(while_) => std::iter::once(&*while_.cond)
            .chain(block_exprs(&while_.body))
            .collect(),
        Expr::ForLoop(for_) => std::iter::once(&*for_.expr)
            .chain(block_exprs(&for_.body))
            .collect(),
        Expr::Block(block) => block
            .block
            .stmts
            .iter()
            .filter_map(statement_expr)
            .collect(),
        Expr::Let(let_) => vec![&let_.expr],
        // The forms a body actually uses that are not leaves. Every one of these was found by the corpus test
        // disagreeing with the token walker -- `x = x + cdiv(..)` hid its whole right-hand side because an assignment
        // had no children, which is the failure this graph exists to make impossible.
        Expr::Assign(assign) => vec![&assign.left, &assign.right],
        Expr::Cast(cast) => vec![&cast.expr],
        Expr::Reference(reference) => vec![&reference.expr],
        Expr::Tuple(tuple) => tuple.elems.iter().collect(),
        Expr::Array(array) => array.elems.iter().collect(),
        Expr::Try(try_) => vec![&try_.expr],
        Expr::Return(return_) => return_.expr.iter().map(|expr| &**expr).collect(),
        Expr::Match(match_) => std::iter::once(&*match_.expr)
            .chain(match_.arms.iter().map(|arm| &*arm.body))
            .collect(),
        Expr::Range(range) => range
            .start
            .iter()
            .map(|expr| &**expr)
            .chain(range.end.iter().map(|expr| &**expr))
            .collect(),
        _ => Vec::new(),
    }
}

/// The arguments of a macro that are expressions, by splitting the token stream on top-level commas.
///
/// `assert!(a == b, "why")` is `(a == b)` and `("why")`: the first parses as an expression and the second does not, so
/// a part that will not parse is skipped rather than guessed at. A macro whose arguments are not expressions --
/// `vec![1, 2]` is, `write!`'s format string is not -- contributes only the parts that are.
fn macro_arguments(mac: &syn::Macro) -> Vec<Expr> {
    use proc_macro2::{TokenStream, TokenTree};

    fn split(tokens: TokenStream, parts: &mut Vec<TokenStream>) {
        let mut current = TokenStream::new();
        for token in tokens {
            match &token {
                TokenTree::Punct(punct) if punct.as_char() == ',' => {
                    parts.push(std::mem::take(&mut current));
                }
                _ => current.extend(std::iter::once(token)),
            }
        }
        if !current.is_empty() {
            parts.push(current);
        }
    }

    let mut parts = Vec::new();
    split(mac.tokens.clone(), &mut parts);
    parts
        .into_iter()
        .filter_map(|part| syn::parse2::<Expr>(part).ok())
        .collect()
}

/// The expressions a block's statements carry, in order.
fn block_exprs(block: &syn::Block) -> Vec<&Expr> {
    block.stmts.iter().filter_map(statement_expr).collect()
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

    /// The types the body names as a **path root** -- `Rotor` in `Rotor::<1, 1>::turn()`.
    ///
    /// Neither a call nor a bound: `turn` is a method, so it is not a call to a declared function, and `Rotor` is not
    /// in a `where` clause, so it is not a bound. But it is the type the statement is *about*, and without it the
    /// statement `the_error_is_one_rotor_below_the_main_term` had no edge to `Rotor` anywhere in the graph.
    ///
    /// An uppercase path segment followed by `::`, which in the AST is a `Path` whose segment count exceeds one. A
    /// lowercase root is a module (`crate`, `core`, `std`), and a type written through a module path still ends in its
    /// own uppercase segment, so the rule finds it either way.
    pub(crate) fn types(&self) -> Vec<String> {
        fn walk(expression: &Expr, found: &mut Vec<String>) {
            if let Expr::Path(path) = expression
                && path.path.segments.len() > 1
            {
                // any uppercase segment, not just the first: `crate::ratio::Ratio::<1, 1>::new()` roots at `Ratio`,
                // and reading only the first segment missed it
                for segment in &path.path.segments {
                    let spelled = segment.ident.to_string();
                    if spelled.chars().next().is_some_and(char::is_uppercase)
                        && !found.contains(&spelled)
                    {
                        found.push(spelled);
                    }
                }
            }
            if let Expr::Macro(mac) = expression {
                for argument in macro_arguments(&mac.mac) {
                    walk(&argument, found);
                }
                return;
            }
            match expression {
                Expr::Block(block) => walk_block(&block.block, found),
                Expr::If(if_) => {
                    walk(&if_.cond, found);
                    walk_block(&if_.then_branch, found);
                    if let Some((_, other)) = &if_.else_branch {
                        walk(other, found);
                    }
                }
                Expr::While(while_) => {
                    walk(&while_.cond, found);
                    walk_block(&while_.body, found);
                }
                Expr::ForLoop(for_) => {
                    walk(&for_.expr, found);
                    walk_block(&for_.body, found);
                }
                other => {
                    for child in children(other) {
                        walk(child, found);
                    }
                }
            }
        }

        fn walk_block(block: &syn::Block, found: &mut Vec<String>) {
            for statement in &block.stmts {
                match statement {
                    syn::Stmt::Expr(expression, _) => walk(expression, found),
                    syn::Stmt::Local(local) => {
                        if let Some(init) = &local.init {
                            walk(&init.expr, found);
                        }
                    }
                    syn::Stmt::Macro(mac) => {
                        for argument in macro_arguments(&mac.mac) {
                            walk(&argument, found);
                        }
                    }
                    _ => {}
                }
            }
        }

        let mut found = Vec::new();
        walk(&self.root, &mut found);
        found
    }

    /// The names the body binds, in order. A block binds what its `let` statements name; nothing else binds.
    pub(crate) fn binds(&self) -> Vec<String> {
        self.nodes
            .iter()
            .flat_map(|node| node.binds.iter().cloned())
            .collect()
    }

    /// How many nodes are shapes this graph cannot name -- each one is an expression a target must refuse rather
    /// than skip, and counting them is the point of saying so.
    pub(crate) fn unrecognised(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.shape == Shape::Other)
            .count()
    }

    /// Every node whose shape the graph cannot name, printed, so a gap is a message rather than a silence.
    #[cfg(test)]
    pub(crate) fn unrecognised_shapes(&self) -> Vec<String> {
        self.nodes
            .iter()
            .filter(|node| node.shape == Shape::Other)
            .filter_map(|node| self.at(&node.path))
            .map(|expression| quote::quote!(#expression).to_string())
            .collect()
    }

    /// The expression at a path.
    #[cfg(test)]
    pub(crate) fn at(&self, path: &[usize]) -> Option<&Expr> {
        let mut here = &self.root;
        for index in path {
            here = *children(here).get(*index)?;
        }
        Some(here)
    }
}

impl AstGraph {
    /// A function body as a graph: the block is the root.
    pub(crate) fn of_block(block: &syn::Block) -> Self {
        Self::of(&Expr::Block(syn::ExprBlock {
            attrs: Vec::new(),
            label: None,
            block: block.clone(),
        }))
    }

    /// Everyone this body **calls**, in the order the token walker used to find them: callee before its arguments.
    ///
    /// The order is not incidental. `#[glsl]` builds `GLSL_*` dependency names from this list, so a different order is
    /// a different emitted file, and the pages are gated against exactly that.
    ///
    /// A method call is not a call here, and neither is an operator: this is the set of *named functions*, which is
    /// what a target has to have a spelling for.
    pub(crate) fn called(&self) -> Vec<String> {
        fn walk(expression: &Expr, found: &mut Vec<String>) {
            if let Shape::Call(name) = shape(expression)
                && !found.contains(&name)
            {
                found.push(name);
            }
            // A macro is opaque to the graph -- `assert!(even == parity_sign(..))` has calls inside its tokens, and no
            // expression node can hold them. The collector can still see them by parsing the arguments, which is
            // exactly what the token walker did; the graph keeps saying `Other`, because a target really cannot spell
            // a macro. A *statement* macro is not an expression at all, which is the second reason this walk is over
            // statements rather than over `children`.
            if let Expr::Macro(mac) = expression {
                for argument in macro_arguments(&mac.mac) {
                    walk(&argument, found);
                }
                return;
            }
            match expression {
                Expr::Block(block) => walk_block(&block.block, found),
                Expr::If(if_) => {
                    walk(&if_.cond, found);
                    walk_block(&if_.then_branch, found);
                    if let Some((_, other)) = &if_.else_branch {
                        walk(other, found);
                    }
                }
                Expr::While(while_) => {
                    walk(&while_.cond, found);
                    walk_block(&while_.body, found);
                }
                Expr::ForLoop(for_) => {
                    walk(&for_.expr, found);
                    walk_block(&for_.body, found);
                }
                other => {
                    for child in children(other) {
                        walk(child, found);
                    }
                }
            }
        }

        fn walk_block(block: &syn::Block, found: &mut Vec<String>) {
            for statement in &block.stmts {
                match statement {
                    syn::Stmt::Expr(expression, _) => walk(expression, found),
                    syn::Stmt::Local(local) => {
                        if let Some(init) = &local.init {
                            walk(&init.expr, found);
                        }
                    }
                    syn::Stmt::Macro(mac) => {
                        for argument in macro_arguments(&mac.mac) {
                            walk(&argument, found);
                        }
                    }
                    _ => {}
                }
            }
        }

        let mut found = Vec::new();
        walk(&self.root, &mut found);
        found
    }
}

/// The token walker this graph replaced, kept **only** as the oracle.
///
/// It is frozen: no call site uses it, so it cannot drift toward the graph, and the corpus test below compares the
/// two on every shader body in the repository. A reference implementation that is allowed to change agrees with
/// whatever it was changed to agree with.
#[cfg(test)]
pub(crate) mod reference {
    use quote::ToTokens;

    /// Everyone a body calls, by scanning tokens for `ident (`.
    pub(crate) fn calls_in(block: &syn::Block) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        collect_calls(block.to_token_stream(), &mut found);
        found
    }

    /// The recursive half of [`calls_in`]: a closure cannot call itself, so the walk is a function.
    fn collect_calls(tokens: proc_macro2::TokenStream, found: &mut Vec<String>) {
        use proc_macro2::{Delimiter, TokenTree};
        let mut previous: Option<String> = None;
        // set by a `.` and cleared by the next token: the identifier right after one is a method's name
        let mut after_dot = false;
        // the last path segment named, used only when a `::` run intervened before the paren: `factorial_of::<N>()` is
        // a call to `factorial_of`, and the `>` before the paren used to erase the name. Without the `::` guard the
        // fallback invented callees -- `#[glsl]` builds its `GLSL_*` dependency names from this list and started asking
        // for `GLSL_D`, a name that was never called.
        let mut path_segment: Option<String> = None;
        let mut saw_path = false;
        let mut colons = 0u8;
        // inside a turbofish the idents are *arguments* (`factorial_of::<N>`), not new path segments, so they must not
        // overwrite the name the call belongs to
        let mut angle_depth = 0u8;
        for token in tokens {
            match token {
                TokenTree::Punct(punct) => {
                    after_dot = punct.as_char() == '.';
                    match punct.as_char() {
                        ':' => {
                            colons += 1;
                            if colons >= 2 && angle_depth == 0 {
                                saw_path = true;
                            }
                        }
                        '<' => {
                            colons = 0;
                            if saw_path {
                                angle_depth += 1;
                            }
                        }
                        '>' => {
                            colons = 0;
                            if angle_depth > 0 {
                                angle_depth -= 1;
                            }
                        }
                        _ => colons = 0,
                    }
                    previous = None;
                }
                TokenTree::Ident(ident) => {
                    if angle_depth == 0 {
                        let spelled = ident.to_string();
                        previous = if after_dot {
                            None
                        } else {
                            Some(spelled.clone())
                        };
                        path_segment = if after_dot { None } else { Some(spelled) };
                        saw_path = false;
                        colons = 0;
                    }
                    after_dot = false;
                }
                TokenTree::Group(group) => {
                    if group.delimiter() == Delimiter::Parenthesis
                        && let Some(called) = previous
                            .take()
                            .or_else(|| if saw_path { path_segment.clone() } else { None })
                        && !found.contains(&called)
                    {
                        found.push(called);
                    }
                    after_dot = false;
                    saw_path = false;
                    colons = 0;
                    angle_depth = 0;
                    collect_calls(group.stream(), found);
                }
                _ => {
                    previous = None;
                    after_dot = false;
                    colons = 0;
                }
            }
        }
    }

    pub(crate) fn types_in(block: &syn::Block) -> Vec<String> {
        use proc_macro2::{Delimiter, TokenTree};

        fn walk(tokens: proc_macro2::TokenStream, found: &mut Vec<String>) {
            let all: Vec<TokenTree> = tokens.into_iter().collect();
            for (index, token) in all.iter().enumerate() {
                if let TokenTree::Group(group) = token {
                    if group.delimiter() != Delimiter::Bracket {
                        walk(group.stream(), found);
                    }
                    continue;
                }
                let TokenTree::Ident(ident) = token else {
                    continue;
                };
                let spelled = ident.to_string();
                let uppercase = spelled.chars().next().is_some_and(char::is_uppercase);
                let after_dot = index > 0
                    && matches!(&all[index - 1], TokenTree::Punct(punct) if punct.as_char() == '.');
                let path = matches!(all.get(index + 1), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
                    && matches!(all.get(index + 2), Some(TokenTree::Punct(punct)) if punct.as_char() == ':');
                if uppercase && path && !after_dot && !found.contains(&spelled) {
                    found.push(spelled);
                }
            }
        }

        let mut found: Vec<String> = Vec::new();
        walk(block.to_token_stream(), &mut found);
        found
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

    /// The graph and the token walker agree on every shader body in this repository.
    ///
    /// This is the oracle for replacing `calls_in`: the five web pages are built from those bodies, and a dependency
    /// list that gains or loses a name changes the emitted file. The bodies are parsed out of the sources rather than
    /// copied, so a new shader joins the corpus by existing.
    #[test]
    fn the_graph_finds_the_same_calls_the_token_walker_did() {
        let sources = [
            include_str!("../../maph/src/gl/zeta.rs"),
            include_str!("../../maph/src/gl/quaternion.rs"),
            include_str!("../../maph/src/analysis/lseries.rs"),
        ];
        let mut checked = 0usize;
        for source in sources {
            let file = syn::parse_file(source).expect("the source parses");
            for item in file.items {
                let syn::Item::Fn(function) = item else {
                    continue;
                };
                let shader = function.attrs.iter().any(|attribute| {
                    attribute
                        .path()
                        .segments
                        .iter()
                        .any(|segment| segment.ident == "glsl" || segment.ident == "maph")
                });
                if !shader {
                    continue;
                }
                let body = Expr::Block(syn::ExprBlock {
                    attrs: Vec::new(),
                    label: None,
                    block: (*function.block).clone(),
                });
                let graph = AstGraph::of(&body);
                // the comparison is over the names `calls()` would keep: a builtin or a control-flow word is in
                // neither dependency list, and the token walker sees `if` in `if (a) < b` as an identifier too
                let keep = |name: &String| {
                    !crate::glsl::is_builtin(name) && !crate::glsl::is_keyword(name)
                };
                let ours: Vec<String> = graph.called().into_iter().filter(keep).collect();
                let theirs: Vec<String> = reference::calls_in(&function.block)
                    .into_iter()
                    .filter(keep)
                    .collect();
                assert_eq!(
                    ours, theirs,
                    "`{}` disagrees about who it calls",
                    function.sig.ident
                );
                let ours: Vec<String> = graph.types();
                let theirs: Vec<String> = reference::types_in(&function.block);
                assert_eq!(
                    ours, theirs,
                    "`{}` disagrees about which types it names",
                    function.sig.ident
                );
                checked += 1;
            }
        }
        assert!(checked >= 20, "the corpus shrank to {checked} functions");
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
