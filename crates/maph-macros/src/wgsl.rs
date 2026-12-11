//! One body, a third rendering: the same Rust function compiled to WGSL.
//!
//! This is the same idea as the GLSL visitor: the item is the source of truth, and a visitor decides what it
//! reads as. The accepted subset is the *same* subset, because a body that one shader language can render and
//! the other cannot is a body that would drift between two pictures. The differences are spelling only:
//!
//! ```text
//!   GLSL                         WGSL
//!   vec2 f(vec2 a) { ... }       fn f(a: vec2<f32>) -> vec2<f32> { ... }
//!   float x = ...;               let x: f32 = ...;
//!   int i = 0;                   var i: i32 = 0;
//!   for (int i = 0; ...)         for (var i: i32 = 0; ...)
//!   atan(y, x)                   atan2(y, x)
//! ```
//!
//! Everything outside the subset is a **compile error naming the construct**. A shader that silently
//! mistranslates a body is a picture that lies, which is worse than a refusal.

use proc_macro::TokenStream;
use quote::{format_ident, quote};

use crate::glsl::{calls_marked, field_row, pascal_case, signature_row};

/// The arguments `#[wgsl(...)]` accepts: `deps(A, B)`, and the node row's `node`, `domain`, `error`.
///
/// A call is visible in the token stream; a *read* of a constant is not, so the constants a body uses are named.
/// A missing one is a compile error on the synthesised `WGSL_A` path, which is the gate. There is no `ceil`: WGSL
/// has a real `while`, so a data-dependent loop does not have to be rewritten as a counted one.
#[derive(Default)]
pub(crate) struct WgslArgs {
    pub(crate) deps: Vec<syn::Ident>,
    pub(crate) node: Option<String>,
    pub(crate) domain: Option<String>,
    pub(crate) error: Option<String>,
}

impl syn::parse::Parse for WgslArgs {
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
                other => {
                    return Err(syn::Error::new(
                        keyword.span(),
                        format!(
                            "`#[wgsl]` takes `deps(A, B)`, `node = \"...\"`, `domain = \"...\"` or `error = \"...\"`, not `{other}`"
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

/// The WGSL spelling of a Rust type, or a refusal.
fn wgsl_ty(ty: &syn::Type) -> Result<String, syn::Error> {
    match ty {
        syn::Type::Tuple(tuple) if tuple.elems.is_empty() => Ok(String::new()),
        syn::Type::Path(path) => {
            let Some(segment) = path.path.segments.last() else {
                return Err(syn::Error::new_spanned(ty, "a WGSL type needs a name"));
            };
            let spelled = segment.ident.to_string();
            let out = match spelled.as_str() {
                "f32" | "f64" => "f32",
                "i32" | "i64" | "isize" => "i32",
                "u32" | "u64" | "usize" => "u32",
                "bool" => "bool",
                "V2" => "vec2<f32>",
                "V3" => "vec3<f32>",
                "V4" => "vec4<f32>",
                other => {
                    return Err(syn::Error::new_spanned(
                        ty,
                        format!(
                            "WGSL has no type `{other}`; use f32, i32, u32, bool, V2, V3 or V4"
                        ),
                    ));
                }
            };
            Ok(out.to_string())
        }
        other => Err(syn::Error::new_spanned(
            other,
            "WGSL has no type for this; use f32, i32, u32, bool, V2, V3 or V4",
        )),
    }
}

fn wgsl_binop(op: &syn::BinOp) -> Result<&'static str, syn::Error> {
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
                "WGSL cannot render this binary operator",
            ));
        }
    })
}

fn wgsl_unop(op: &syn::UnOp) -> Result<&'static str, syn::Error> {
    Ok(match op {
        syn::UnOp::Neg(_) => "-",
        syn::UnOp::Not(_) => "!",
        other => {
            return Err(syn::Error::new_spanned(
                other,
                "WGSL cannot render this unary operator",
            ));
        }
    })
}

fn wgsl_literal(lit: &syn::Lit) -> Result<String, syn::Error> {
    match lit {
        syn::Lit::Int(value) => Ok(value.base10_digits().to_string()),
        syn::Lit::Float(value) => Ok(value.base10_digits().to_string()),
        syn::Lit::Bool(value) => Ok(value.value.to_string()),
        other => Err(syn::Error::new_spanned(
            other,
            "WGSL has no literal for this",
        )),
    }
}

/// The WGSL spelling of a Rust helper that exists only because Rust has no overloading.
fn wgsl_name(name: &str) -> &str {
    match name {
        "vec2" => "vec2<f32>",
        "vec3" => "vec3<f32>",
        "vec4" => "vec4<f32>",
        "mix_vec" | "mix_col" => "mix",
        "atan" => "atan2",
        other => other,
    }
}

/// The writer: a Rust body walked into WGSL, one statement at a time.
struct Body {
    indent: usize,
    out: String,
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
                let (pattern, ty) = match &local.pat {
                    syn::Pat::Type(typed) => match &*typed.pat {
                        syn::Pat::Ident(pattern) => (pattern, &typed.ty),
                        other => {
                            return Err(syn::Error::new_spanned(
                                other,
                                "a WGSL local must name one variable",
                            ));
                        }
                    },
                    other => {
                        return Err(syn::Error::new_spanned(
                            other,
                            "a WGSL local needs a type annotation: `let x: f32 = ...`",
                        ));
                    }
                };
                let Some(init) = &local.init else {
                    return Err(syn::Error::new_spanned(
                        &local.pat,
                        "a WGSL local needs a value",
                    ));
                };
                let name = pattern.ident.to_string();
                let ty = wgsl_ty(ty)?;
                let value = self.expression(&init.expr)?;
                // `let` is immutable in WGSL; a Rust `let mut` is `var`, and the type is required either way.
                let keyword = if pattern.mutability.is_some() {
                    "var"
                } else {
                    "let"
                };
                self.line(&format!("{keyword} {name}: {ty} = {value};"));
                Ok(())
            }
            syn::Stmt::Expr(expression, _) => self.expression_statement(expression, last),
            syn::Stmt::Item(item) => Err(syn::Error::new_spanned(
                item,
                "a WGSL body holds no nested items",
            )),
            syn::Stmt::Macro(mac) => Err(syn::Error::new_spanned(
                mac,
                "WGSL cannot render a macro in a body",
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
                        "WGSL only knows `else if` and `else { }`",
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
                "a WGSL loop must name one counter",
            ));
        };
        let syn::Expr::Range(range) = &*it.expr else {
            return Err(syn::Error::new_spanned(
                &it.expr,
                "a WGSL loop must be over `0..n` or `0..=n`",
            ));
        };
        let start = match &range.start {
            Some(start) => self.expression(start)?,
            None => "0".to_string(),
        };
        let Some(end) = &range.end else {
            return Err(syn::Error::new_spanned(
                &it.expr,
                "a WGSL loop needs an end",
            ));
        };
        let end = self.expression(end)?;
        let comparison = match range.limits {
            syn::RangeLimits::Closed(_) => "<=",
            syn::RangeLimits::HalfOpen(_) => "<",
        };
        let counter = pattern.ident.to_string();
        self.line(&format!(
            "for (var {counter}: i32 = {start}; {counter} {comparison} {end}; {counter} = {counter} + 1) {{"
        ));
        self.indent += 1;
        self.block(&it.body)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    /// WGSL has a `while`, so the loop stays the loop the author wrote.
    fn while_statement(&mut self, it: &syn::ExprWhile) -> Result<(), syn::Error> {
        let condition = self.expression(&it.cond)?;
        self.line(&format!("while ({condition}) {{"));
        self.indent += 1;
        self.block(&it.body)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    fn expression(&mut self, expression: &syn::Expr) -> Result<String, syn::Error> {
        Ok(match expression {
            syn::Expr::Lit(lit) => wgsl_literal(&lit.lit)?,
            syn::Expr::Path(path) => {
                let Some(ident) = path.path.get_ident() else {
                    return Err(syn::Error::new_spanned(
                        path,
                        "WGSL cannot render a multi-segment path",
                    ));
                };
                ident.to_string()
            }
            syn::Expr::Paren(paren) => format!("({})", self.expression(&paren.expr)?),
            syn::Expr::Binary(binary) => {
                let left = self.expression(&binary.left)?;
                let right = self.expression(&binary.right)?;
                format!("({left} {} {right})", wgsl_binop(&binary.op)?)
            }
            syn::Expr::Unary(unary) => {
                let value = self.expression(&unary.expr)?;
                format!("({}{value})", wgsl_unop(&unary.op)?)
            }
            syn::Expr::Call(call) => {
                let syn::Expr::Path(function) = &*call.func else {
                    return Err(syn::Error::new_spanned(
                        &call.func,
                        "WGSL can only call a named function",
                    ));
                };
                let Some(name) = function.path.get_ident() else {
                    return Err(syn::Error::new_spanned(
                        function,
                        "WGSL can only call a bare function name",
                    ));
                };
                let mut arguments = Vec::new();
                for argument in &call.args {
                    arguments.push(self.expression(argument)?);
                }
                format!("{}({})", wgsl_name(&name.to_string()), arguments.join(", "))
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
                format!("{}({value})", wgsl_ty(&cast.ty)?)
            }
            other => {
                return Err(syn::Error::new_spanned(
                    other,
                    "WGSL cannot render this expression; the subset is literals, paths, calls, fields, casts, binary, unary and parentheses",
                ));
            }
        })
    }
}

fn definition(function: &syn::ItemFn) -> Result<String, syn::Error> {
    if !function.sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &function.sig.generics,
            "WGSL has no generics; write a monomorphic function",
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
                        "a WGSL parameter must name one variable",
                    ));
                };
                parameters.push(format!("{}: {}", pattern.ident, wgsl_ty(&typed.ty)?));
            }
            syn::FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    "WGSL functions have no `self`",
                ));
            }
        }
    }
    let returns = match &function.sig.output {
        syn::ReturnType::Default => String::new(),
        syn::ReturnType::Type(_, ty) => format!(" -> {}", wgsl_ty(ty)?),
    };
    let mut body = Body {
        indent: 1,
        out: String::new(),
    };
    body.block(&function.block)?;
    Ok(format!(
        "fn {name}({}){returns} {{\n{}}}\n",
        parameters.join(", "),
        body.out
    ))
}

pub fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let arguments = match syn::parse::<WgslArgs>(arguments) {
        Ok(arguments) => arguments,
        Err(error) => return error.to_compile_error().into(),
    };
    let parsed = match syn::parse::<syn::Item>(item.clone()) {
        Ok(parsed) => parsed,
        // not an item at all: hand it through so the real error points at the real problem
        Err(_) => return item,
    };
    match parsed {
        syn::Item::Fn(function) => {
            let name = function.sig.ident.clone();
            let text = match definition(&function) {
                Ok(text) => text,
                Err(error) => return error.to_compile_error().into(),
            };
            let constant = format_ident!("WGSL_{}", name.to_string().to_uppercase());
            let mut dependencies = calls_marked(&function, "WGSL");
            for extra in &arguments.deps {
                let extra = format_ident!("WGSL_{}", extra.to_string().to_uppercase());
                if !dependencies.contains(&extra) {
                    dependencies.push(extra);
                }
            }
            let node_name = arguments.node.clone().unwrap_or_else(|| name.to_string());
            let name_lit = syn::LitStr::new(&node_name, name.span());
            let node_field = option_lit(arguments.node.clone(), name.span());
            let domain_field = option_lit(arguments.domain.clone(), name.span());
            let error_field = option_lit(arguments.error.clone(), name.span());
            let marker = format_ident!("{}WgslShader", pascal_case(&name.to_string()));
            let text = syn::LitStr::new(&text, name.span());
            let (field_item, field_value) = field_row(&function, "wgsl");
            let signature_value = signature_row(&function);
            quote! {
                #function
                #field_item

                /// The WGSL rendering of the function above, generated from its body.
                #[allow(dead_code)]
                pub const #constant: ::maph::ir::WgslFn = ::maph::ir::WgslFn {
                    name: ::core::stringify!(#name),
                    definition: #text,
                    dependencies: &[ #( & #dependencies ),* ],
                };

                /// The node-side WGSL row.
                #[allow(dead_code)]
                pub struct #marker;

                impl ::maph::ir::ToWgslNode for #marker {
                    const NODE: ::maph::ir::WgslNode = ::maph::ir::WgslNode {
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
                ::maph::ir::inventory::submit! { <#marker as ::maph::ir::ToWgslNode>::NODE }
            }
            .into()
        }
        syn::Item::Const(item_const) => {
            let name = item_const.ident.clone();
            let ty = match wgsl_ty(&item_const.ty) {
                Ok(ty) => ty,
                Err(error) => return error.to_compile_error().into(),
            };
            let syn::Expr::Lit(lit) = &*item_const.expr else {
                return syn::Error::new_spanned(
                    &item_const.expr,
                    "a WGSL constant must be a literal",
                )
                .to_compile_error()
                .into();
            };
            let value = match wgsl_literal(&lit.lit) {
                Ok(value) => value,
                Err(error) => return error.to_compile_error().into(),
            };
            let constant = format_ident!("WGSL_{}", name.to_string().to_uppercase());
            let node_name = arguments.node.clone().unwrap_or_else(|| name.to_string());
            let name_lit = syn::LitStr::new(&node_name, name.span());
            let node_field = option_lit(arguments.node.clone(), name.span());
            let domain_field = option_lit(arguments.domain.clone(), name.span());
            let error_field = option_lit(arguments.error.clone(), name.span());
            let marker = format_ident!("{}WgslShader", pascal_case(&name.to_string()));
            let text = syn::LitStr::new(&format!("const {name}: {ty} = {value};"), name.span());
            quote! {
                #item_const

                /// The WGSL rendering of the constant above.
                #[allow(dead_code)]
                pub const #constant: ::maph::ir::WgslFn = ::maph::ir::WgslFn {
                    name: ::core::stringify!(#name),
                    definition: #text,
                    dependencies: &[],
                };

                /// The node-side WGSL row.
                #[allow(dead_code)]
                pub struct #marker;

                impl ::maph::ir::ToWgslNode for #marker {
                    const NODE: ::maph::ir::WgslNode = ::maph::ir::WgslNode {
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
                ::maph::ir::inventory::submit! { <#marker as ::maph::ir::ToWgslNode>::NODE }
            }
            .into()
        }
        other => syn::Error::new_spanned(
            other,
            "`#[wgsl]` belongs on a function or a literal constant",
        )
        .to_compile_error()
        .into(),
    }
}

fn option_lit(value: Option<String>, span: proc_macro2::Span) -> proc_macro2::TokenStream {
    match value {
        Some(value) => {
            let literal = syn::LitStr::new(&value, span);
            quote!(::core::option::Option::Some(#literal))
        }
        None => quote!(::core::option::Option::None),
    }
}
