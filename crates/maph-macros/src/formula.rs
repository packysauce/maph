//! The `formula!` front end: a small ideal-format parser that lowers to the const IR.
//!
//! The grammar is deliberately tiny and readable:
//!
//! ```text
//! forall n, (n + 0 = n)
//! and(isPrime(7), 7 % 4 = 3)
//! not P implies Q
//! ```
//!
//! `forall` binds a name; the builder resolves it to a de Bruijn index. `and`, `or`, `not`, `implies` are words,
//! so the input stays Rust-tokenizable. Calls are `name(args...)`; a bare name is a free variable.
//!
//! The output is a `maph::formula::Graph` expression: a `const` node slice and the root index. It can be used in a
//! `const` item or at runtime.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, LitBool, LitInt, Result, Token, parenthesized};

pub fn expand(input: TokenStream) -> TokenStream {
    match syn::parse::<Formula>(input) {
        Ok(formula) => formula.expand().into(),
        Err(error) => error.to_compile_error().into(),
    }
}

struct Formula {
    expression: Expr,
}

impl Parse for Formula {
    fn parse(input: ParseStream) -> Result<Self> {
        let expression = parse_formula(input)?;
        if !input.is_empty() {
            return Err(input.error("unexpected tokens after the formula"));
        }
        Ok(Self { expression })
    }
}

impl Formula {
    fn expand(&self) -> TokenStream2 {
        let mut nodes = Vec::new();
        let mut scope = Vec::new();
        let root = build(&self.expression, &mut scope, &mut nodes);
        let definitions = nodes.iter().map(|node| {
            let kind = &node.kind;
            let ty = &node.ty;
            let children = &node.children;
            quote! {
                ::maph::formula::Node::new(#kind, #ty, &[#(#children as u32),*])
            }
        });
        quote!({
            const NODES: &[::maph::formula::Node<'static>] = &[#(#definitions),*];
            ::maph::formula::Graph::new(NODES, #root as u32)
        })
    }
}

enum Expr {
    Lit(i128),
    Var(String),
    Call(String, Vec<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mod(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Eq(Box<Expr>, Box<Expr>),
    Lt(Box<Expr>, Box<Expr>),
    Le(Box<Expr>, Box<Expr>),
    Gt(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Implies(Box<Expr>, Box<Expr>),
    Forall(String, DomainSpec, Box<Expr>),
    True,
}

/// The domain annotation on a binder: which numbers it ranges over, not what type it has.
///
/// `Nat` is every natural, `usize` is a natural **below the machine's width**, `Int` is a signed integer, and
/// `Fin n` is the bound as the subject. The three Rust spellings are the three Lean domains, and the difference is
/// the one `maph` cares about: a `Nat` standing in for a `usize` is a statement stronger than the code evaluated.
enum DomainSpec {
    /// `Nat` — every natural.
    Unbounded,
    /// `usize`, `u32`, … — a natural below the machine's width, with the bound generated as a premise.
    Bounded(u128),
    /// `Fin n` — the bound is the statement, so the binder is `Fin n` and there is no premise.
    Finite(u128),
    /// `Int` — a signed integer, which is what `Directed<NEG, N, D>` is.
    Directed,
    /// Any other type the IR names: `Complex`, `Rat`, a marker. A binder still says what it ranges over.
    Typed(TypeSpec),
}

impl DomainSpec {
    fn of(name: &str) -> Self {
        match name {
            "Nat" | "nat" => Self::Unbounded,
            "usize" => Self::Bounded(1 << 64),
            "u64" => Self::Bounded(1 << 64),
            "u32" => Self::Bounded(1 << 32),
            "u16" => Self::Bounded(1 << 16),
            "u8" => Self::Bounded(1 << 8),
            "Int" | "int" | "i64" | "isize" => Self::Directed,
            "i32" | "i16" | "i8" => Self::Directed,
            other => Self::Typed(TypeSpec::of(other)),
        }
    }

    fn tokens(&self) -> TokenStream2 {
        match self {
            Self::Unbounded => quote!(::maph::formula::Domain::Unbounded),
            Self::Bounded(bound) => quote!(::maph::formula::Domain::Bounded(#bound)),
            Self::Finite(bound) => quote!(::maph::formula::Domain::Finite(#bound)),
            Self::Directed => quote!(::maph::formula::Domain::Directed),
            Self::Typed(spec) => {
                let ty = spec.tokens();
                quote!(::maph::formula::Domain::Typed(#ty))
            }
        }
    }
}

/// A type annotation the IR can name, for a binder that is not a number.
enum TypeSpec {
    Nat,
    Bool,
    Prop,
    Rat,
    Real,
    Complex,
    Type,
    Named(String),
}

impl TypeSpec {
    fn of(name: &str) -> Self {
        match name {
            "Nat" => Self::Nat,
            "Bool" => Self::Bool,
            "Prop" => Self::Prop,
            "Rat" => Self::Rat,
            "Real" => Self::Real,
            "Complex" => Self::Complex,
            "Type" => Self::Type,
            other => Self::Named(other.to_string()),
        }
    }

    fn tokens(&self) -> TokenStream2 {
        match self {
            Self::Nat => quote!(::maph::formula::Ty::Nat),
            Self::Bool => quote!(::maph::formula::Ty::Bool),
            Self::Prop => quote!(::maph::formula::Ty::Prop),
            Self::Rat => quote!(::maph::formula::Ty::Rat),
            Self::Real => quote!(::maph::formula::Ty::Real),
            Self::Complex => quote!(::maph::formula::Ty::Complex),
            Self::Type => quote!(::maph::formula::Ty::Type),
            Self::Named(name) => {
                let marker = syn::Ident::new(name, Span::call_site());
                quote!(::maph::formula::Ty::Named(
                    <#marker as ::maph::formula::TypeNode>::DATA
                ))
            }
        }
    }
}

fn parse_formula(input: ParseStream) -> Result<Expr> {
    if eat_keyword(input, "forall") {
        let name: Ident = input.parse()?;
        let domain = if input.peek(Token![:]) {
            let _: Token![:] = input.parse()?;
            let spelling: Ident = input.parse()?;
            let name_text = spelling.to_string();
            if name_text == "Fin" {
                // `Fin 12`: the bound is the subject, so it is written where a type would go.
                let bound: syn::LitInt = input.parse()?;
                DomainSpec::Finite(bound.base10_parse()?)
            } else {
                DomainSpec::of(&name_text)
            }
        } else {
            DomainSpec::Unbounded
        };
        let _: Token![,] = input.parse()?;
        let body = parse_formula(input)?;
        return Ok(Expr::Forall(name.to_string(), domain, Box::new(body)));
    }
    parse_implies(input)
}

fn parse_implies(input: ParseStream) -> Result<Expr> {
    let mut left = parse_or(input)?;
    while eat_keyword(input, "implies") {
        let right = parse_or(input)?;
        left = Expr::Implies(Box::new(left), Box::new(right));
    }
    Ok(left)
}

fn parse_or(input: ParseStream) -> Result<Expr> {
    let mut left = parse_and(input)?;
    while eat_keyword(input, "or") {
        let right = parse_and(input)?;
        left = Expr::Or(Box::new(left), Box::new(right));
    }
    Ok(left)
}

fn parse_and(input: ParseStream) -> Result<Expr> {
    let mut left = parse_not(input)?;
    while eat_keyword(input, "and") {
        let right = parse_not(input)?;
        left = Expr::And(Box::new(left), Box::new(right));
    }
    Ok(left)
}

fn parse_not(input: ParseStream) -> Result<Expr> {
    if eat_keyword(input, "not") {
        return Ok(Expr::Not(Box::new(parse_not(input)?)));
    }
    parse_relation(input)
}

fn parse_relation(input: ParseStream) -> Result<Expr> {
    let left = parse_sum(input)?;
    if input.peek(Token![=]) {
        let _: Token![=] = input.parse()?;
        return Ok(Expr::Eq(Box::new(left), Box::new(parse_sum(input)?)));
    }
    if input.peek(Token![<=]) {
        let _: Token![<=] = input.parse()?;
        return Ok(Expr::Le(Box::new(left), Box::new(parse_sum(input)?)));
    }
    if input.peek(Token![<]) {
        let _: Token![<] = input.parse()?;
        return Ok(Expr::Lt(Box::new(left), Box::new(parse_sum(input)?)));
    }
    if input.peek(Token![>]) {
        let _: Token![>] = input.parse()?;
        return Ok(Expr::Gt(Box::new(left), Box::new(parse_sum(input)?)));
    }
    Ok(left)
}

fn parse_sum(input: ParseStream) -> Result<Expr> {
    let mut left = parse_product(input)?;
    loop {
        if input.peek(Token![+]) {
            let _: Token![+] = input.parse()?;
            left = Expr::Add(Box::new(left), Box::new(parse_product(input)?));
        } else if input.peek(Token![-]) {
            let _: Token![-] = input.parse()?;
            left = Expr::Sub(Box::new(left), Box::new(parse_product(input)?));
        } else {
            return Ok(left);
        }
    }
}

fn parse_product(input: ParseStream) -> Result<Expr> {
    let mut left = parse_power(input)?;
    loop {
        if input.peek(Token![*]) {
            let _: Token![*] = input.parse()?;
            left = Expr::Mul(Box::new(left), Box::new(parse_power(input)?));
        } else if input.peek(Token![%]) {
            let _: Token![%] = input.parse()?;
            left = Expr::Mod(Box::new(left), Box::new(parse_power(input)?));
        } else {
            return Ok(left);
        }
    }
}

fn parse_power(input: ParseStream) -> Result<Expr> {
    let left = parse_atom(input)?;
    if input.peek(Token![^]) {
        let _: Token![^] = input.parse()?;
        return Ok(Expr::Pow(Box::new(left), Box::new(parse_power(input)?)));
    }
    Ok(left)
}

fn parse_atom(input: ParseStream) -> Result<Expr> {
    if input.peek(syn::token::Paren) {
        let content;
        parenthesized!(content in input);
        let expression = parse_formula(&content)?;
        if !content.is_empty() {
            return Err(content.error("unexpected tokens inside parentheses"));
        }
        return Ok(expression);
    }
    if input.peek(LitInt) {
        let literal: LitInt = input.parse()?;
        return Ok(Expr::Lit(literal.base10_parse::<i128>()?));
    }
    if input.peek(LitBool) {
        let _: LitBool = input.parse()?;
        return Ok(Expr::True);
    }
    if input.peek(Ident) {
        let ident: Ident = input.parse()?;
        let name = ident.to_string();
        if name == "true" {
            return Ok(Expr::True);
        }
        if input.peek(syn::token::Paren) {
            let content;
            parenthesized!(content in input);
            let mut arguments = Vec::new();
            while !content.is_empty() {
                arguments.push(parse_formula(&content)?);
                if content.peek(Token![,]) {
                    let _: Token![,] = content.parse()?;
                } else if !content.is_empty() {
                    return Err(content.error("expected `,` between call arguments"));
                }
            }
            let mut arguments = arguments.into_iter();
            return Ok(match (name.as_str(), arguments.len()) {
                ("and", 2) => Expr::And(
                    Box::new(arguments.next().expect("two arguments")),
                    Box::new(arguments.next().expect("two arguments")),
                ),
                ("or", 2) => Expr::Or(
                    Box::new(arguments.next().expect("two arguments")),
                    Box::new(arguments.next().expect("two arguments")),
                ),
                ("implies", 2) => Expr::Implies(
                    Box::new(arguments.next().expect("two arguments")),
                    Box::new(arguments.next().expect("two arguments")),
                ),
                ("not", 1) => Expr::Not(Box::new(arguments.next().expect("one argument"))),
                _ => Expr::Call(name, arguments.collect()),
            });
        }
        return Ok(Expr::Var(name));
    }
    Err(input.error("expected a number, a name, a call, or a parenthesised formula"))
}

fn eat_keyword(input: ParseStream, word: &str) -> bool {
    let fork = input.fork();
    if let Ok(ident) = fork.parse::<Ident>() {
        if ident.to_string() == word {
            let _: Ident = input.parse().expect("the fork parsed the same identifier");
            return true;
        }
    }
    false
}

struct BuiltNode {
    kind: TokenStream2,
    ty: TokenStream2,
    children: Vec<usize>,
}

fn push_node(
    nodes: &mut Vec<BuiltNode>,
    kind: TokenStream2,
    ty: TokenStream2,
    children: Vec<usize>,
) -> usize {
    let id = nodes.len();
    nodes.push(BuiltNode { kind, ty, children });
    id
}

fn build(expression: &Expr, scope: &mut Vec<String>, nodes: &mut Vec<BuiltNode>) -> usize {
    match expression {
        Expr::Lit(value) => push_node(
            nodes,
            quote!(::maph::formula::Kind::Lit(#value)),
            quote!(::maph::formula::Ty::Nat),
            vec![],
        ),
        Expr::Var(name) => {
            if let Some(index) = scope.iter().rev().position(|binding| binding == name) {
                push_node(
                    nodes,
                    quote!(::maph::formula::Kind::Bound(#index as u32)),
                    quote!(::maph::formula::Ty::Nat),
                    vec![],
                )
            } else {
                let name = syn::LitStr::new(name, Span::call_site());
                push_node(
                    nodes,
                    quote!(::maph::formula::Kind::Free(#name)),
                    quote!(::maph::formula::Ty::Nat),
                    vec![],
                )
            }
        }
        Expr::Call(name, arguments) => {
            let children: Vec<usize> = arguments
                .iter()
                .map(|argument| build(argument, scope, nodes))
                .collect();
            let marker = syn::Ident::new(&pascal_case(name), Span::call_site());
            push_node(
                nodes,
                quote!(::maph::formula::Kind::Call(
                    <#marker as ::maph::formula::FunctionNode>::DATA
                )),
                quote!(<#marker as ::maph::formula::FunctionNode>::DATA.return_ty),
                children,
            )
        }
        Expr::Add(left, right) => binary(nodes, left, right, scope, quote!(Add)),
        Expr::Mul(left, right) => binary(nodes, left, right, scope, quote!(Mul)),
        Expr::Sub(left, right) => binary(nodes, left, right, scope, quote!(Sub)),
        Expr::Mod(left, right) => binary(nodes, left, right, scope, quote!(Mod)),
        Expr::Pow(left, right) => binary(nodes, left, right, scope, quote!(Pow)),
        Expr::Eq(left, right) => proposition(nodes, left, right, scope, quote!(Eq)),
        Expr::Lt(left, right) => proposition(nodes, left, right, scope, quote!(Lt)),
        Expr::Le(left, right) => proposition(nodes, left, right, scope, quote!(Le)),
        Expr::Gt(left, right) => proposition(nodes, left, right, scope, quote!(Gt)),
        Expr::And(left, right) => proposition(nodes, left, right, scope, quote!(And)),
        Expr::Or(left, right) => proposition(nodes, left, right, scope, quote!(Or)),
        Expr::Implies(left, right) => proposition(nodes, left, right, scope, quote!(Implies)),
        Expr::Not(inner) => {
            let inner = build(inner, scope, nodes);
            push_node(
                nodes,
                quote!(::maph::formula::Kind::Not),
                quote!(::maph::formula::Ty::Prop),
                vec![inner],
            )
        }
        Expr::Forall(name, domain, body) => {
            scope.push(name.clone());
            let body = build(body, scope, nodes);
            scope.pop();
            let name = syn::LitStr::new(name, Span::call_site());
            let domain = domain.tokens();
            push_node(
                nodes,
                quote!(::maph::formula::Kind::Forall { name: #name, domain: #domain }),
                quote!(::maph::formula::Ty::Prop),
                vec![body],
            )
        }
        Expr::True => push_node(
            nodes,
            quote!(::maph::formula::Kind::True),
            quote!(::maph::formula::Ty::Bool),
            vec![],
        ),
    }
}

fn binary(
    nodes: &mut Vec<BuiltNode>,
    left: &Expr,
    right: &Expr,
    scope: &mut Vec<String>,
    kind: TokenStream2,
) -> usize {
    let left = build(left, scope, nodes);
    let right = build(right, scope, nodes);
    push_node(
        nodes,
        quote!(::maph::formula::Kind::#kind),
        quote!(::maph::formula::Ty::Nat),
        vec![left, right],
    )
}

fn proposition(
    nodes: &mut Vec<BuiltNode>,
    left: &Expr,
    right: &Expr,
    scope: &mut Vec<String>,
    kind: TokenStream2,
) -> usize {
    let left = build(left, scope, nodes);
    let right = build(right, scope, nodes);
    push_node(
        nodes,
        quote!(::maph::formula::Kind::#kind),
        quote!(::maph::formula::Ty::Prop),
        vec![left, right],
    )
}

fn pascal_case(name: &str) -> String {
    name.split('_')
        .map(|word| {
            let mut letters = word.chars();
            match letters.next() {
                Some(first) => first.to_uppercase().chain(letters).collect::<String>(),
                None => String::new(),
            }
        })
        .collect()
}
