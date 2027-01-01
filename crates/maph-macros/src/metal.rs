//! One body, a fifth rendering: the same Rust function compiled to Metal Shading Language.
//!
//! The same subset as the GLSL, WGSL and CUDA visitors (one walker, [`crate::shader`]), in MSL spelling. What
//! is Metal's own here:
//!
//! ```text
//!   MSL                              Rust
//!   ulong f(ulong x) { ... }         u64 f(u64 x)
//!   ulong y = ...;                   let y: u64 = ...
//!   for (int i = 0; i < n; i++)      for i in 0..n
//!   x >> 1, x & m, x | y             the bitwise operators, which the GLSL and WGSL tables refuse
//!   popcount(x), clz(x)              x.count_ones(), x.leading_zeros()
//! ```
//!
//! 64-bit integers are real in MSL (`ulong`, `long`), and there is no `double`: `f64` is a refusal. The
//! emitted body is a plain function — kernel entry points (buffers, threadgroup memory, barriers) are the
//! host's wrapper, as the GLSL entry point is.

use proc_macro::TokenStream;
use quote::{format_ident, quote};

use crate::glsl::{calls_marked, field_row, pascal_case, signature_row};

/// The arguments `#[metal(...)]` accepts: `deps(A, B)`, and the node row's `node`, `domain`, `error`.
///
/// A call is visible in the token stream; a *read* of a constant is not, so the constants a body uses are named.
/// A missing one is a compile error on the synthesised `METAL_A` path, which is the gate. There is no `ceil`: METAL
/// has a real `while`, so a data-dependent loop does not have to be rewritten as a counted one.
#[derive(Default)]
pub(crate) struct MetalArgs {
    pub(crate) deps: Vec<syn::Ident>,
    pub(crate) node: Option<String>,
    pub(crate) domain: Option<String>,
    pub(crate) error: Option<String>,
    /// Const generic parameters and the integer each one means in the emitted text: `#[metal(FIBRE = 16)]`.
    pub(crate) consts: Vec<(String, String)>,
}

impl syn::parse::Parse for MetalArgs {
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
                    // anything else in the form `NAME = 16` folds a const generic parameter to that literal
                    if input.peek(syn::Token![=]) {
                        input.parse::<syn::Token![=]>()?;
                        let value: syn::LitInt = input.parse()?;
                        args.consts
                            .push((other.to_string(), value.base10_digits().to_string()));
                    } else {
                        return Err(syn::Error::new(
                            keyword.span(),
                            format!(
                                "`#[metal]` takes `deps(A, B)`, `node = \"...\"`, `domain = \"...\"`, `error = \"...\"` or a const parameter `NAME = 16`, not `{other}`"
                            ),
                        ));
                    }
                }
            }
            if input.peek(syn::Token![,]) {
                input.parse::<syn::Token![,]>()?;
            }
        }
        Ok(args)
    }
}

/// The MSL spelling of a Rust type, or a refusal.
fn metal_ty(ty: &syn::Type) -> Result<String, syn::Error> {
    match ty {
        syn::Type::Tuple(tuple) if tuple.elems.is_empty() => Ok(String::new()),
        syn::Type::Path(path) => {
            let Some(segment) = path.path.segments.last() else {
                return Err(syn::Error::new_spanned(ty, "a MSL type needs a name"));
            };
            let spelled = segment.ident.to_string();
            let out = match spelled.as_str() {
                "f32" => "float",
                "i32" => "int",
                "u32" => "uint",
                "i64" | "isize" => "long",
                "u64" | "usize" => "ulong",
                "bool" => "bool",
                "V2" => "float2",
                "V3" => "float3",
                "V4" => "float4",
                other => {
                    return Err(syn::Error::new_spanned(
                        ty,
                        format!(
                            "MSL has no type `{other}`; use f32, i32, u32, i64, u64, usize, bool, V2, V3 or V4"
                        ),
                    ));
                }
            };
            Ok(out.to_string())
        }
        other => Err(syn::Error::new_spanned(
            other,
            "MSL has no type for this; use f32, i32, u32, i64, u64, bool, V2, V3 or V4",
        )),
    }
}

fn metal_binop(op: &syn::BinOp) -> Result<&'static str, syn::Error> {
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
        // the bit operators: the canonicaliser's whole vocabulary is these, and the GLSL/WGSL tables refuse them
        syn::BinOp::Shl(_) => "<<",
        syn::BinOp::Shr(_) => ">>",
        syn::BinOp::BitAnd(_) => "&",
        syn::BinOp::BitOr(_) => "|",
        syn::BinOp::BitXor(_) => "^",
        other => {
            return Err(syn::Error::new_spanned(
                other,
                "METAL cannot render this binary operator",
            ));
        }
    })
}

fn metal_unop(op: &syn::UnOp) -> Result<&'static str, syn::Error> {
    Ok(match op {
        syn::UnOp::Neg(_) => "-",
        syn::UnOp::Not(_) => "!",
        other => {
            return Err(syn::Error::new_spanned(
                other,
                "METAL cannot render this unary operator",
            ));
        }
    })
}

fn metal_literal(lit: &syn::Lit) -> Result<String, syn::Error> {
    match lit {
        syn::Lit::Int(value) => Ok(value.base10_digits().to_string()),
        syn::Lit::Float(value) => Ok(value.base10_digits().to_string()),
        syn::Lit::Bool(value) => Ok(value.value.to_string()),
        other => Err(syn::Error::new_spanned(
            other,
            "METAL has no literal for this",
        )),
    }
}

/// The MSL spelling of a Rust helper that exists only because Rust has no overloading.
///
/// `atan` is Rust's two-argument arctangent; MSL calls that `atan2`. `vec2(..)` is `float2(..)`. The bit
/// intrinsics: `popcount` is MSL's own name, `leading_zeros` is `clz`.
fn metal_name(name: &str) -> &str {
    match name {
        "vec2" => "float2",
        "vec3" => "float3",
        "vec4" => "float4",
        "atan" => "atan2",
        "leading_zeros" => "clz",
        other => other,
    }
}

/// The METAL spelling table for the shared walker in [`crate::shader`].
pub(crate) struct Metal;

impl crate::shader::Spelling for Metal {
    const NAME: &'static str = "MSL";
    /// MSL has a `while`.
    const HAS_WHILE: bool = true;
    const DEFAULT_CEILING: u32 = 1024;

    fn ty(ty: &syn::Type) -> Result<String, syn::Error> {
        metal_ty(ty)
    }

    fn binop(op: &syn::BinOp) -> Result<&'static str, syn::Error> {
        metal_binop(op)
    }

    fn unop(op: &syn::UnOp) -> Result<&'static str, syn::Error> {
        metal_unop(op)
    }

    fn literal(lit: &syn::Lit) -> Result<String, syn::Error> {
        metal_literal(lit)
    }

    fn call_name(name: &str) -> String {
        metal_name(name).to_string()
    }

    fn local(_mutable: bool, ty: &str, name: &str, value: &str) -> String {
        format!("{ty} {name} = {value};")
    }

    fn for_header(counter: &str, start: &str, comparison: &str, end: &str) -> String {
        format!("for (int {counter} = {start}; {counter} {comparison} {end}; {counter}++) {{")
    }

    /// Slice parameters are MSL `device` pointers: kernels pass device buffers straight in, no thread-local
    /// copy. (Fixed-size array parameters stay generic, so local arrays can still flow through them.)
    fn slice_parameter(name: &str, element: &str) -> String {
        format!("device {element}* {name}")
    }

    fn parameter(name: &str, ty: &str) -> String {
        format!("{ty} {name}")
    }

    fn signature(name: &str, parameters: &[String], returns: Option<&str>) -> String {
        format!(
            "{} {name}({}) {{",
            returns.unwrap_or("void"),
            parameters.join(", ")
        )
    }
}

fn definition(function: &syn::ItemFn, consts: &[(String, String)]) -> Result<String, syn::Error> {
    crate::shader::definition::<Metal>(function, None, consts)
}

pub fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let arguments = match syn::parse::<MetalArgs>(arguments) {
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
            let text = match definition(&function, &arguments.consts) {
                Ok(text) => text,
                Err(error) => return error.to_compile_error().into(),
            };
            let template_text = match crate::shader::template::<Metal>(&function, None) {
                Ok(text) => text,
                Err(error) => return error.to_compile_error().into(),
            };
            let param_names: Vec<syn::LitStr> = function
                .sig
                .generics
                .params
                .iter()
                .filter_map(|parameter| match parameter {
                    syn::GenericParam::Const(parameter) => Some(syn::LitStr::new(
                        &parameter.ident.to_string(),
                        parameter.ident.span(),
                    )),
                    _ => None,
                })
                .collect();
            let default_rows: Vec<proc_macro2::TokenStream> = arguments
                .consts
                .iter()
                .map(|(key, value)| {
                    let key = syn::LitStr::new(key, function.sig.ident.span());
                    let value = syn::LitStr::new(value, function.sig.ident.span());
                    quote! { (#key, #value) }
                })
                .collect();
            let constant = format_ident!("METAL_{}", name.to_string().to_uppercase());
            let mut dependencies = calls_marked(&function, "METAL");
            // the METAL table renames a few Rust helpers to intrinsics; they are not rows to link against
            for intrinsic in ["METAL_POPCOUNT", "METAL_LEADING_ZEROS"] {
                dependencies.retain(|d| d != intrinsic);
            }
            for extra in &arguments.deps {
                let extra = format_ident!("METAL_{}", extra.to_string().to_uppercase());
                if !dependencies.contains(&extra) {
                    dependencies.push(extra);
                }
            }
            let node_name = arguments.node.clone().unwrap_or_else(|| name.to_string());
            let name_lit = syn::LitStr::new(&node_name, name.span());
            let node_field = option_lit(arguments.node.clone(), name.span());
            let domain_field = option_lit(arguments.domain.clone(), name.span());
            let error_field = option_lit(arguments.error.clone(), name.span());
            let marker = format_ident!("{}MetalShader", pascal_case(&name.to_string()));
            let text = syn::LitStr::new(&text, name.span());
            let template_text = syn::LitStr::new(&template_text, name.span());
            let (field_item, field_value) = field_row(&function, "metal", &arguments.consts);
            let signature_value = signature_row(&function);
            quote! {
                #function
                #field_item

                /// The METAL rendering of the function above, generated from its body.
                #[allow(dead_code)]
                pub const #constant: ::maph::ir::MetalFn = ::maph::ir::MetalFn {
                    name: ::core::stringify!(#name),
                    definition: #text,
                    template: #template_text,
                    params: &[ #( #param_names ),* ],
                    defaults: &[ #( #default_rows ),* ],
                    dependencies: &[ #( & #dependencies ),* ],
                };

                /// The node-side METAL row.
                #[allow(dead_code)]
                pub struct #marker;

                impl ::maph::ir::ToMetalNode for #marker {
                    const NODE: ::maph::ir::MetalNode = ::maph::ir::MetalNode {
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
                ::maph::ir::inventory::submit! { <#marker as ::maph::ir::ToMetalNode>::NODE }
            }
            .into()
        }
        syn::Item::Const(item_const) => {
            let name = item_const.ident.clone();
            let ty = match metal_ty(&item_const.ty) {
                Ok(ty) => ty,
                Err(error) => return error.to_compile_error().into(),
            };
            let syn::Expr::Lit(lit) = &*item_const.expr else {
                return syn::Error::new_spanned(
                    &item_const.expr,
                    "a METAL constant must be a literal",
                )
                .to_compile_error()
                .into();
            };
            let value = match metal_literal(&lit.lit) {
                Ok(value) => value,
                Err(error) => return error.to_compile_error().into(),
            };
            let constant = format_ident!("METAL_{}", name.to_string().to_uppercase());
            let node_name = arguments.node.clone().unwrap_or_else(|| name.to_string());
            let name_lit = syn::LitStr::new(&node_name, name.span());
            let node_field = option_lit(arguments.node.clone(), name.span());
            let domain_field = option_lit(arguments.domain.clone(), name.span());
            let error_field = option_lit(arguments.error.clone(), name.span());
            let marker = format_ident!("{}MetalShader", pascal_case(&name.to_string()));
            let text = syn::LitStr::new(&format!("const {name}: {ty} = {value};"), name.span());
            quote! {
                #item_const

                /// The METAL rendering of the constant above.
                #[allow(dead_code)]
                pub const #constant: ::maph::ir::MetalFn = ::maph::ir::MetalFn {
                    name: ::core::stringify!(#name),
                    definition: #text,
                    template: #text,
                    params: &[],
                    defaults: &[],
                    dependencies: &[],
                };

                /// The node-side METAL row.
                #[allow(dead_code)]
                pub struct #marker;

                impl ::maph::ir::ToMetalNode for #marker {
                    const NODE: ::maph::ir::MetalNode = ::maph::ir::MetalNode {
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
                ::maph::ir::inventory::submit! { <#marker as ::maph::ir::ToMetalNode>::NODE }
            }
            .into()
        }
        other => syn::Error::new_spanned(
            other,
            "`#[metal]` belongs on a function or a literal constant",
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
