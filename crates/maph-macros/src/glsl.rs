//! One body, a second rendering: a Rust function compiled to GLSL.
//!
//! This is the same idea as [`LeanVisitor`](../maph/src/pipeline/lean.rs): the item is the source of truth, and a
//! visitor decides what it reads as. Here the item is a Rust function, the visitor walks its `syn` tree, and the output
//! is a GLSL definition plus the list of functions it calls.
//!
//! The subset is deliberately small, and everything outside it is a **compile error naming the construct**. A shader
//! that silently mistranslates a body is a picture that lies, which is worse than a refusal.
//!
//! The shapes that are accepted:
//!
//! ```text
//!   fn name(params) -> type { statements }
//!   const NAME: f32 = <literal>;
//! ```
//!
//! Inside a body: typed `let`s, assignment, `if`/`else if`/`else`, `while`, `for i in 0..n`, `break`, `continue`,
//! `return`, and expressions built from literals, variables, calls, fields, casts, unary and binary operators.
//!
//! # Why the type annotation is required
//!
//! GLSL has no inferred local types, and a Rust `let` has no type in its token stream. So `let x = ...` is refused and
//! `let x: f32 = ...` is required. That is the one extra keystroke the translation costs, and it is also the thing that
//! makes the emitted shader readable.

use proc_macro::TokenStream;
use quote::{format_ident, quote};

/// Names GLSL already has, so a call to one is not a dependency on a `#[glsl]` item.
const BUILTINS: &[&str] = &[
    "abs",
    "acos",
    "asin",
    "atan",
    "ceil",
    "clamp",
    "cos",
    "cross",
    "degrees",
    "distance",
    "dot",
    "exp",
    "exp2",
    "faceforward",
    "floor",
    "fract",
    "inversesqrt",
    "length",
    "log",
    "log2",
    "max",
    "min",
    "mix",
    "mod",
    "normalize",
    "pow",
    "radians",
    "reflect",
    "refract",
    "sign",
    "sin",
    "smoothstep",
    "sqrt",
    "step",
    "tan",
    "vec2",
    "vec3",
    "vec4",
    "mat2",
    "mat3",
    "mat4",
    "float",
    "int",
    "bool",
    // Rust-side names that render to a GLSL builtin; see `glsl_name`.
    "mix_vec",
    "mix_col",
];

/// Words that look like calls to [`crate::calls_in`] but are control flow.
const KEYWORDS: &[&str] = &[
    "if", "else", "while", "for", "loop", "match", "return", "break", "continue", "let", "in",
    "as", "move", "ref", "mut", "true", "false", "self", "Self",
];

pub(crate) fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
}

pub(crate) fn is_keyword(name: &str) -> bool {
    KEYWORDS.contains(&name)
}

/// The GLSL spelling of a Rust helper that exists only because Rust has no overloading.
fn glsl_name(name: &str) -> &str {
    match name {
        "mix_vec" | "mix_col" => "mix",
        other => other,
    }
}

/// The arguments `#[glsl(...)]` accepts: `deps(A, B)`, and the node row's `node`, `domain`, `error`.
///
/// A call is visible in the token stream; a *read* of a constant is not, so the constants a body uses are named. A
/// missing one is a compile error on the synthesised `GLSL_A` path, which is the gate. `node` names the
/// `FunctionSpec`; `domain`/`error` are the numeric contract.
#[derive(Default)]
pub(crate) struct GlslArgs {
    pub(crate) deps: Vec<syn::Ident>,
    pub(crate) node: Option<String>,
    pub(crate) domain: Option<String>,
    pub(crate) error: Option<String>,
    /// The ceiling a `while` renders as. GLSL ES 1.00 has no `while` at all, and every `for` must compare against a
    /// constant, so a Rust loop that leaves on a data-dependent test is emitted as a counted loop with an early
    /// `break`. The author decides where it stops; this is that decision.
    pub(crate) ceiling: Option<u32>,
}

impl syn::parse::Parse for GlslArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut args = Self::default();
        while !input.is_empty() {
            let keyword: syn::Ident = input.parse()?;
            match keyword.to_string().as_str() {
                "deps" => {
                    let content;
                    syn::parenthesized!(content in input);
                    let list = content.parse_terminated(
                        <syn::Ident as syn::parse::Parse>::parse,
                        syn::Token![,],
                    )?;
                    args.deps.extend(list);
                }
                "node" | "domain" | "error" => {
                    input.parse::<syn::Token![=]>()?;
                    let value: syn::LitStr = input.parse()?;
                    match keyword.to_string().as_str() {
                        "node" => args.node = Some(value.value()),
                        "domain" => args.domain = Some(value.value()),
                        _ => args.error = Some(value.value()),
                    }
                }
                "ceil" => {
                    input.parse::<syn::Token![=]>()?;
                    let value: syn::LitInt = input.parse()?;
                    args.ceiling = Some(value.base10_parse()?);
                }
                other => {
                    return Err(syn::Error::new(
                        keyword.span(),
                        format!(
                            "`#[glsl]` takes `deps(A, B)`, `node = \"...\"`, `domain = \"...\"`, `error = \"...\"` or `ceil = N`, not `{other}`"
                        ),
                    ));
                }
            }
            if input.peek(syn::Token![,]) {
                input.parse::<syn::Token![,]>()?;
            }
        }
        Ok(args)
    }
}

pub(crate) fn pascal_case(name: &str) -> String {
    let mut out = String::new();
    for part in name.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.extend(chars);
        }
    }
    out
}

fn option_lit(value: Option<String>, span: proc_macro2::Span) -> proc_macro2::TokenStream {
    match value {
        Some(value) => {
            let literal = syn::LitStr::new(&value, span);
            quote!(Some(#literal))
        }
        None => quote!(None),
    }
}

/// The GLSL spelling of a Rust type, or a refusal.
fn glsl_ty(ty: &syn::Type) -> Result<String, syn::Error> {
    match ty {
        syn::Type::Tuple(tuple) if tuple.elems.is_empty() => Ok("void".to_string()),
        syn::Type::Path(path) => {
            let Some(segment) = path.path.segments.last() else {
                return Err(syn::Error::new_spanned(ty, "a GLSL type needs a name"));
            };
            let spelled = segment.ident.to_string();
            let out = match spelled.as_str() {
                "f32" | "f64" => "float",
                "i32" | "u32" | "i64" | "u64" | "usize" | "isize" => "int",
                "bool" => "bool",
                "V2" => "vec2",
                "V3" => "vec3",
                "V4" => "vec4",
                other => {
                    return Err(syn::Error::new_spanned(
                        ty,
                        format!(
                            "GLSL has no type `{other}`; use f32, i32, usize, bool, V2, V3 or V4"
                        ),
                    ));
                }
            };
            Ok(out.to_string())
        }
        other => Err(syn::Error::new_spanned(
            other,
            "GLSL has no type for this; use f32, i32, usize, bool, V2, V3 or V4",
        )),
    }
}

fn glsl_binop(op: &syn::BinOp) -> Result<&'static str, syn::Error> {
    Ok(match op {
        syn::BinOp::Add(_) => "+",
        syn::BinOp::Sub(_) => "-",
        syn::BinOp::Mul(_) => "*",
        syn::BinOp::Div(_) => "/",
        syn::BinOp::Rem(_) => "%",
        syn::BinOp::And(_) => "&&",
        syn::BinOp::Or(_) => "||",
        syn::BinOp::Eq(_) => "==",
        syn::BinOp::Ne(_) => "!=",
        syn::BinOp::Lt(_) => "<",
        syn::BinOp::Le(_) => "<=",
        syn::BinOp::Gt(_) => ">",
        syn::BinOp::Ge(_) => ">=",
        other => {
            return Err(syn::Error::new_spanned(
                other,
                "GLSL cannot render this binary operator",
            ));
        }
    })
}

fn glsl_unop(op: &syn::UnOp) -> Result<&'static str, syn::Error> {
    Ok(match op {
        syn::UnOp::Neg(_) => "-",
        syn::UnOp::Not(_) => "!",
        other => {
            return Err(syn::Error::new_spanned(
                other,
                "GLSL cannot render this unary operator",
            ));
        }
    })
}

fn glsl_literal(lit: &syn::Lit) -> Result<String, syn::Error> {
    match lit {
        syn::Lit::Int(value) => Ok(value.base10_digits().to_string()),
        syn::Lit::Float(value) => Ok(value.base10_digits().to_string()),
        syn::Lit::Bool(value) => Ok(value.value.to_string()),
        other => Err(syn::Error::new_spanned(
            other,
            "GLSL has no literal for this",
        )),
    }
}

/// The writer: a Rust body walked into GLSL, one statement at a time.
struct Body {
    indent: usize,
    out: String,
    /// The ceiling a `while` is rendered with, and a counter so nested loops do not share a name.
    ceiling: u32,
    loops: usize,
}

impl Body {
    fn line(&mut self, text: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn block(&mut self, block: &syn::Block) -> Result<(), syn::Error> {
        let count = block.stmts.len();
        for (index, statement) in block.stmts.iter().enumerate() {
            self.statement(statement, index + 1 == count)?;
        }
        Ok(())
    }

    fn statement(&mut self, statement: &syn::Stmt, last: bool) -> Result<(), syn::Error> {
        match statement {
            syn::Stmt::Local(local) => {
                // syn 3 keeps `let x: f32 = ...` as a typed *pattern*; the annotation is required, because GLSL has no
                // inferred locals and the token stream does not carry a type anywhere else.
                let (pattern, ty) = match &local.pat {
                    syn::Pat::Type(typed) => match &*typed.pat {
                        syn::Pat::Ident(pattern) => (pattern, &typed.ty),
                        other => {
                            return Err(syn::Error::new_spanned(
                                other,
                                "a GLSL local must name one variable",
                            ));
                        }
                    },
                    other => {
                        return Err(syn::Error::new_spanned(
                            other,
                            "a GLSL local needs a type annotation: `let x: f32 = ...`",
                        ));
                    }
                };
                let Some(init) = &local.init else {
                    return Err(syn::Error::new_spanned(
                        &local.pat,
                        "a GLSL local needs a value",
                    ));
                };
                let name = pattern.ident.to_string();
                let ty = glsl_ty(ty)?;
                let value = self.expression(&init.expr)?;
                self.line(&format!("{ty} {name} = {value};"));
                Ok(())
            }
            syn::Stmt::Expr(expression, _) => self.expression_statement(expression, last),
            syn::Stmt::Item(item) => Err(syn::Error::new_spanned(
                item,
                "a GLSL body holds no nested items",
            )),
            syn::Stmt::Macro(mac) => Err(syn::Error::new_spanned(
                mac,
                "GLSL cannot render a macro in a body",
            )),
        }
    }

    fn expression_statement(
        &mut self,
        expression: &syn::Expr,
        last: bool,
    ) -> Result<(), syn::Error> {
        match expression {
            syn::Expr::If(it) => self.if_statement(it),
            syn::Expr::While(it) => self.while_statement(it),
            syn::Expr::ForLoop(it) => self.for_statement(it),
            syn::Expr::Assign(it) => {
                let left = self.expression(&it.left)?;
                let right = self.expression(&it.right)?;
                self.line(&format!("{left} = {right};"));
                Ok(())
            }
            syn::Expr::Break(_) => {
                self.line("break;");
                Ok(())
            }
            syn::Expr::Continue(_) => {
                self.line("continue;");
                Ok(())
            }
            syn::Expr::Return(it) => {
                let value = match &it.expr {
                    Some(value) => format!(" {}", self.expression(value)?),
                    None => String::new(),
                };
                self.line(&format!("return{value};"));
                Ok(())
            }
            other => {
                let value = self.expression(other)?;
                if last {
                    self.line(&format!("return {value};"));
                } else {
                    self.line(&format!("{value};"));
                }
                Ok(())
            }
        }
    }

    fn if_statement(&mut self, it: &syn::ExprIf) -> Result<(), syn::Error> {
        let condition = self.expression(&it.cond)?;
        self.line(&format!("if ({condition}) {{"));
        self.indent += 1;
        self.block(&it.then_branch)?;
        self.indent -= 1;
        match &it.else_branch {
            Some((_, alternative)) => match &**alternative {
                syn::Expr::If(nested) => {
                    self.line("} else {");
                    self.indent += 1;
                    self.if_statement(nested)?;
                    self.indent -= 1;
                    self.line("}");
                }
                syn::Expr::Block(block) => {
                    self.line("} else {");
                    self.indent += 1;
                    self.block(&block.block)?;
                    self.indent -= 1;
                    self.line("}");
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        "GLSL only knows `else if` and `else { }`",
                    ));
                }
            },
            None => self.line("}"),
        }
        Ok(())
    }

    fn for_statement(&mut self, it: &syn::ExprForLoop) -> Result<(), syn::Error> {
        let syn::Pat::Ident(pattern) = &*it.pat else {
            return Err(syn::Error::new_spanned(
                &it.pat,
                "a GLSL loop must name one counter",
            ));
        };
        let syn::Expr::Range(range) = &*it.expr else {
            return Err(syn::Error::new_spanned(
                &it.expr,
                "a GLSL loop must be over `0..n` or `0..=n`",
            ));
        };
        let start = match &range.start {
            Some(start) => self.expression(start)?,
            None => "0".to_string(),
        };
        let Some(end) = &range.end else {
            return Err(syn::Error::new_spanned(
                &it.expr,
                "a GLSL loop needs an end",
            ));
        };
        let end = self.expression(end)?;
        let comparison = match range.limits {
            syn::RangeLimits::Closed(_) => "<=",
            syn::RangeLimits::HalfOpen(_) => "<",
        };
        let counter = pattern.ident.to_string();
        self.line(&format!(
            "for (int {counter} = {start}; {counter} {comparison} {end}; {counter}++) {{"
        ));
        self.indent += 1;
        self.block(&it.body)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    /// A Rust `while` as a counted GLSL loop with an early exit.
    ///
    /// The arithmetic is unchanged: the emitted loop tries the same test at the top of each pass and leaves on it.
    /// What changes is that GLSL ES 1.00 can compile it -- a `while` there is not merely discouraged but absent from
    /// the language, and a `for` whose condition is not a constant expression is refused as well. So the count is a
    /// constant the author names (`loop = N`), and the data-dependent exit is a `break` inside it.
    ///
    /// Rust keeps the `while` because the alternative is worse: a `for` over a `Range` is not `const`, so writing it
    /// that way would take a claim out of the compiler's hands and into a test run.
    fn while_statement(&mut self, it: &syn::ExprWhile) -> Result<(), syn::Error> {
        let index = self.loops;
        self.loops += 1;
        let counter = format!("_loop{index}");
        let ceiling = self.ceiling;
        let condition = self.expression(&it.cond)?;
        self.line(&format!(
            "for (int {counter} = 0; {counter} < {ceiling}; {counter}++) {{"
        ));
        self.indent += 1;
        self.line(&format!("if (!{condition}) {{ break; }}"));
        self.block(&it.body)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    fn expression(&mut self, expression: &syn::Expr) -> Result<String, syn::Error> {
        Ok(match expression {
            syn::Expr::Lit(lit) => glsl_literal(&lit.lit)?,
            syn::Expr::Path(path) => {
                let Some(ident) = path.path.get_ident() else {
                    return Err(syn::Error::new_spanned(
                        path,
                        "GLSL cannot render a multi-segment path",
                    ));
                };
                ident.to_string()
            }
            syn::Expr::Paren(paren) => format!("({})", self.expression(&paren.expr)?),
            syn::Expr::Binary(binary) => {
                let left = self.expression(&binary.left)?;
                let right = self.expression(&binary.right)?;
                format!("({left} {} {right})", glsl_binop(&binary.op)?)
            }
            syn::Expr::Unary(unary) => {
                let value = self.expression(&unary.expr)?;
                format!("({}{value})", glsl_unop(&unary.op)?)
            }
            syn::Expr::Call(call) => {
                let syn::Expr::Path(function) = &*call.func else {
                    return Err(syn::Error::new_spanned(
                        &call.func,
                        "GLSL can only call a named function",
                    ));
                };
                let Some(name) = function.path.get_ident() else {
                    return Err(syn::Error::new_spanned(
                        function,
                        "GLSL can only call a bare function name",
                    ));
                };
                let mut arguments = Vec::new();
                for argument in &call.args {
                    arguments.push(self.expression(argument)?);
                }
                format!("{}({})", glsl_name(&name.to_string()), arguments.join(", "))
            }
            syn::Expr::Field(field) => {
                let base = self.expression(&field.base)?;
                let member = match &field.member {
                    syn::Member::Named(name) => name.to_string(),
                    syn::Member::Unnamed(index) => index.index.to_string(),
                };
                format!("{base}.{member}")
            }
            syn::Expr::Cast(cast) => {
                let value = self.expression(&cast.expr)?;
                format!("{}({value})", glsl_ty(&cast.ty)?)
            }
            other => {
                return Err(syn::Error::new_spanned(
                    other,
                    "GLSL cannot render this expression; the subset is literals, paths, calls, fields, casts, binary, unary and parentheses",
                ));
            }
        })
    }
}

fn definition(function: &syn::ItemFn, ceiling: Option<u32>) -> Result<String, syn::Error> {
    if !function.sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &function.sig.generics,
            "GLSL has no generics; write a monomorphic function",
        ));
    }
    let name = function.sig.ident.to_string();
    let mut parameters = Vec::new();
    for argument in &function.sig.inputs {
        match argument {
            syn::FnArg::Typed(typed) => {
                let syn::Pat::Ident(pattern) = &*typed.pat else {
                    return Err(syn::Error::new_spanned(
                        typed,
                        "a GLSL parameter must name one variable",
                    ));
                };
                parameters.push(format!("{} {}", glsl_ty(&typed.ty)?, pattern.ident));
            }
            syn::FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    "GLSL functions have no `self`",
                ));
            }
        }
    }
    let returns = match &function.sig.output {
        syn::ReturnType::Default => "void".to_string(),
        syn::ReturnType::Type(_, ty) => glsl_ty(ty)?,
    };
    let mut body = Body {
        indent: 1,
        out: String::new(),
        ceiling: ceiling.unwrap_or(1024),
        loops: 0,
    };
    body.block(&function.block)?;
    Ok(format!(
        "{returns} {name}({}) {{\n{}}}\n",
        parameters.join(", "),
        body.out
    ))
}

/// The functions a body calls, minus builtins and control-flow words. These become `GLSL_*` dependencies.
pub(crate) fn calls(function: &syn::ItemFn) -> Vec<syn::Ident> {
    calls_marked(function, "GLSL")
}

/// The same walk, with the constant prefix the dialect uses: `GLSL_` or `WGSL_`.
pub(crate) fn calls_marked(function: &syn::ItemFn, mark: &str) -> Vec<syn::Ident> {
    // the AST graph, not a token scan: `crate::ast` proves it finds the same names in the same order on every shader
    // body in this repository, and the five gated pages are the oracle for the emitted text
    let body = syn::Expr::Block(syn::ExprBlock {
        attrs: Vec::new(),
        label: None,
        block: (*function.block).clone(),
    });
    let graph = crate::ast::AstGraph::of(&body);
    // a proc macro is the least observable thing in the crate: `MAPH_AST=1` is how you look at what it saw
    if std::env::var_os("MAPH_AST").is_some() {
        eprintln!(
            "maph: {} -- {} ast node(s), {} unnamed, binds {:?}",
            function.sig.ident,
            graph.len(),
            graph.unrecognised(),
            graph.binds()
        );
    }
    graph
        .called()
        .into_iter()
        .filter(|called| !is_builtin(called) && !is_keyword(called))
        .map(|called| format_ident!("{}_{}", mark, called.to_uppercase()))
        .collect()
}

/// The slots a shader type occupies in the flat field ABI: `f32` is one, `V2` is two, and so on.
///
/// `None` means the signature is outside the ABI. The node is still a shader; it is simply not a field.
fn shape(ty: &syn::Type) -> Option<(&'static [&'static str], u8)> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    let name = path.path.segments.last()?.ident.to_string();
    match name.as_str() {
        "f32" => Some((&[], 1)),
        "V2" => Some((&["x", "y"], 2)),
        "V3" => Some((&["x", "y", "z"], 3)),
        "V4" => Some((&["x", "y", "z", "w"], 4)),
        _ => None,
    }
}

/// The CPU evaluator for a shader body, from its signature.
///
/// Returns the shim item and the value of the row's `field`, or an empty item and `None` when the signature
/// is outside the ABI. A refusal here is not an error: a shader may take an enum, a bool, or a reference and
/// still be a perfectly good picture; it simply cannot be sampled by a flat slice.
pub(crate) fn field_row(
    function: &syn::ItemFn,
    prefix: &str,
) -> (proc_macro2::TokenStream, proc_macro2::TokenStream) {
    let none = || (quote!(), quote!(::core::option::Option::None));
    let mut cursor = 0u8;
    let mut arguments = Vec::new();
    for input in &function.sig.inputs {
        let syn::FnArg::Typed(argument) = input else {
            return none();
        };
        let ty = &*argument.ty;
        let Some((fields, width)) = shape(ty) else {
            return none();
        };
        if fields.is_empty() {
            let index = syn::Index::from(cursor as usize);
            arguments.push(quote!(__input[#index]));
        } else {
            let mut parts = Vec::new();
            for (offset, field) in fields.iter().enumerate() {
                let index = syn::Index::from(cursor as usize + offset);
                let field = format_ident!("{}", field);
                parts.push(quote!(#field: __input[#index]));
            }
            arguments.push(quote!(#ty { #(#parts),* }));
        }
        cursor = cursor.saturating_add(width);
    }
    let syn::ReturnType::Type(_, ty) = &function.sig.output else {
        return none();
    };
    let Some((fields, outputs)) = shape(ty) else {
        return none();
    };
    let name = &function.sig.ident;
    let shim = format_ident!("__sample_{}_{}", prefix, name);
    let pack = if fields.is_empty() {
        quote!(out[0] = result;)
    } else {
        let mut stores = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let slot = syn::Index::from(index);
            let field = format_ident!("{}", field);
            stores.push(quote!(out[#slot] = result.#field;));
        }
        quote!(#(#stores)*)
    };
    let inputs = syn::LitInt::new(&cursor.to_string(), name.span());
    let outputs = syn::LitInt::new(&outputs.to_string(), name.span());
    let item = quote! {
        /// The CPU evaluator for the shader body above, generated from its signature.
        #[allow(dead_code)]
        fn #shim(__input: &[f32]) -> [f32; 4] {
            let result = #name(#(#arguments),*);
            let mut out = [0.0f32; 4];
            #pack
            out
        }
    };
    let value = quote! {
        ::core::option::Option::Some(::maph::ir::Field {
            at: #shim,
            inputs: #inputs,
            outputs: #outputs,
        })
    };
    (item, value)
}

/// The signature of a shader body, as the row declares it.
///
/// `None` when the signature is outside the shape ABI: an enum return or a reference parameter is still a fine
/// shader, but it is not a socket a renderer can bind by name.
pub(crate) fn signature_row(function: &syn::ItemFn) -> proc_macro2::TokenStream {
    let none = || quote!(::core::option::Option::None);
    let mut ports = Vec::new();
    for input in &function.sig.inputs {
        let syn::FnArg::Typed(argument) = input else {
            return none();
        };
        let syn::Pat::Ident(pattern) = &*argument.pat else {
            return none();
        };
        let syn::Type::Path(path) = &*argument.ty else {
            return none();
        };
        let Some((_, slots)) = shape(&argument.ty) else {
            return none();
        };
        let Some(segment) = path.path.segments.last() else {
            return none();
        };
        let name = syn::LitStr::new(&pattern.ident.to_string(), pattern.ident.span());
        let shape = syn::LitStr::new(&segment.ident.to_string(), segment.ident.span());
        let slots = syn::LitInt::new(&slots.to_string(), segment.ident.span());
        ports.push(quote!(::maph::ir::Port { name: #name, shape: #shape, slots: #slots }));
    }
    let syn::ReturnType::Type(_, ty) = &function.sig.output else {
        return none();
    };
    let syn::Type::Path(path) = &**ty else {
        return none();
    };
    let Some((_, slots)) = shape(ty) else {
        return none();
    };
    let Some(segment) = path.path.segments.last() else {
        return none();
    };
    let output = syn::LitStr::new(&segment.ident.to_string(), segment.ident.span());
    let slots = syn::LitInt::new(&slots.to_string(), segment.ident.span());
    quote! {
        ::core::option::Option::Some(::maph::ir::Signature {
            inputs: &[ #(#ports),* ],
            output: #output,
            slots: #slots,
        })
    }
}

/// The rows one **function** emits: the rendered definition, the marker, the node row and the inventory submission.
///
/// Shared by `#[glsl]` and by `#[maph(shader(..))]`, so a body that moves from one attribute to the other is rendered
/// by the same code and cannot drift between them.
pub(crate) fn fn_rows(
    function: &syn::ItemFn,
    args: &GlslArgs,
    emit_item: bool,
) -> Result<TokenStream, syn::Error> {
    fn render(
        function: &syn::ItemFn,
        args: &GlslArgs,
        emit_item: bool,
    ) -> Result<proc_macro2::TokenStream, syn::Error> {
        let name = function.sig.ident.clone();
        let text = match definition(function, args.ceiling) {
            Ok(text) => text,
            Err(error) => return Err(error),
        };
        let constant = format_ident!("GLSL_{}", name.to_string().to_uppercase());
        let mut dependencies = calls(function);
        for extra in &args.deps {
            let extra = format_ident!("GLSL_{}", extra.to_string().to_uppercase());
            if !dependencies.contains(&extra) {
                dependencies.push(extra);
            }
        }
        let node_name = args.node.clone().unwrap_or_else(|| name.to_string());
        let name_lit = syn::LitStr::new(&node_name, name.span());
        let node_field = option_lit(args.node.clone(), name.span());
        let domain_field = option_lit(args.domain.clone(), name.span());
        let error_field = option_lit(args.error.clone(), name.span());
        let marker = format_ident!("{}Shader", pascal_case(&name.to_string()));
        let text = syn::LitStr::new(&text, name.span());
        let (field_item, field_value) = field_row(function, "glsl");
        let signature_value = signature_row(function);
        // `#[glsl]` owns the item, so it emits it. `#[maph(shader(..))]` already emitted it in the ordinary path,
        // and emitting it twice is a duplicate definition.
        let item = if emit_item {
            quote! { #function }
        } else {
            quote! {}
        };
        Ok(quote! {
            #item
            #field_item

            /// The GLSL rendering of the function above, generated from its body.
            #[allow(dead_code)]
            pub const #constant: ::maph::ir::GlslFn = ::maph::ir::GlslFn {
                name: ::core::stringify!(#name),
                definition: #text,
                dependencies: &[ #( & #dependencies ),* ],
            };

            /// The node-side shader row.
            #[allow(dead_code)]
            pub struct #marker;

            impl ::maph::ir::ToShaderNode for #marker {
                const NODE: ::maph::ir::ShaderNode = ::maph::ir::ShaderNode {
                    name: #name_lit,
                    node: #node_field,
                    root: &#constant,
                    domain: #domain_field,
                    error: #error_field,
                    field: #field_value,
                    signature: #signature_value,
                };
            }

            #[cfg(feature = "registry")]
            ::maph::ir::inventory::submit! { <#marker as ::maph::ir::ToShaderNode>::NODE }
        })
    }
    render(function, args, emit_item).map(Into::into)
}

pub fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let arguments = match syn::parse::<GlslArgs>(arguments) {
        Ok(arguments) => arguments,
        Err(error) => return error.to_compile_error().into(),
    };
    let arguments = arguments;
    let parsed = match syn::parse::<syn::Item>(item.clone()) {
        Ok(parsed) => parsed,
        // not an item at all: hand it through so the real error points at the real problem
        Err(_) => return item,
    };
    match parsed {
        syn::Item::Fn(function) => match fn_rows(&function, &arguments, true) {
            Ok(tokens) => tokens,
            Err(error) => error.to_compile_error().into(),
        },
        syn::Item::Const(item_const) => {
            let name = item_const.ident.clone();
            let ty = match glsl_ty(&item_const.ty) {
                Ok(ty) => ty,
                Err(error) => return error.to_compile_error().into(),
            };
            let syn::Expr::Lit(lit) = &*item_const.expr else {
                return syn::Error::new_spanned(
                    &item_const.expr,
                    "a GLSL constant must be a literal",
                )
                .to_compile_error()
                .into();
            };
            let value = match glsl_literal(&lit.lit) {
                Ok(value) => value,
                Err(error) => return error.to_compile_error().into(),
            };
            let constant = format_ident!("GLSL_{}", name.to_string().to_uppercase());
            let node_name = arguments.node.clone().unwrap_or_else(|| name.to_string());
            let name_lit = syn::LitStr::new(&node_name, name.span());
            let node_field = option_lit(arguments.node.clone(), name.span());
            let domain_field = option_lit(arguments.domain.clone(), name.span());
            let error_field = option_lit(arguments.error.clone(), name.span());
            let marker = format_ident!("{}Shader", pascal_case(&name.to_string()));
            let text = syn::LitStr::new(&format!("const {ty} {name} = {value};"), name.span());
            quote! {
                #item_const

                /// The GLSL rendering of the constant above.
                #[allow(dead_code)]
                pub const #constant: ::maph::ir::GlslFn = ::maph::ir::GlslFn {
                    name: ::core::stringify!(#name),
                    definition: #text,
                    dependencies: &[],
                };

                /// The node-side shader row.
                #[allow(dead_code)]
                pub struct #marker;

                impl ::maph::ir::ToShaderNode for #marker {
                    const NODE: ::maph::ir::ShaderNode = ::maph::ir::ShaderNode {
                        name: #name_lit,
                        node: #node_field,
                        root: &#constant,
                        domain: #domain_field,
                        error: #error_field,
                        field: ::core::option::Option::None,
                        signature: ::core::option::Option::None,
                    };
                }

                #[cfg(feature = "registry")]
                ::maph::ir::inventory::submit! { <#marker as ::maph::ir::ToShaderNode>::NODE }
            }
            .into()
        }
        other => syn::Error::new_spanned(
            other,
            "`#[glsl]` belongs on a function or a literal constant",
        )
        .to_compile_error()
        .into(),
    }
}
