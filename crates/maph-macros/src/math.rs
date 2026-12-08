//! The `math!` declaration front end: write the shape, let the graph complain.
//!
//! The grammar is intentionally small:
//!
//! ```text
//! def helper() : Nat;
//! theorem main() : Prop uses helper;
//! def orphan() : Nat;
//! ```
//!
//! A theorem or lemma is a root; a def is not. `uses` is the only edge the front end needs, because the graph is
//! asking reachability, not truth. The macro emits `DeclSpec` rows; `logic/declaration.rs` merges them with the
//! claims, statements and functions the rest of the registry already holds.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Ident, LitStr, Result, Token, parenthesized};

pub fn expand(input: TokenStream) -> TokenStream {
    match syn::parse::<Math>(input) {
        Ok(math) => math.expand().into(),
        Err(error) => error.to_compile_error().into(),
    }
}

struct Math {
    declarations: Vec<Declaration>,
}

impl Parse for Math {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut declarations = Vec::new();
        while !input.is_empty() {
            declarations.push(parse_declaration(input)?);
        }
        Ok(Self { declarations })
    }
}

impl Math {
    fn expand(&self) -> TokenStream2 {
        let submissions = self.declarations.iter().map(|declaration| {
            let name = LitStr::new(&declaration.name, proc_macro2::Span::call_site());
            let calls: Vec<LitStr> = declaration
                .calls
                .iter()
                .map(|call| LitStr::new(call, proc_macro2::Span::call_site()))
                .collect();
            let kind = match declaration.kind {
                Kind::Claim => quote!(::maph::registry::DeclKind::Claim),
                Kind::Function => quote!(::maph::registry::DeclKind::Function),
            };
            let root = declaration.root;
            quote! {
                #[cfg(feature = "registry")]
                ::maph::registry::inventory::submit! {
                    ::maph::registry::DeclSpec {
                        name: #name,
                        kind: #kind,
                        calls: &[#(#calls),*],
                        root: #root,
                    }
                }
            }
        });
        quote!(#(#submissions)*)
    }
}

struct Declaration {
    name: String,
    kind: Kind,
    calls: Vec<String>,
    root: bool,
}

enum Kind {
    Claim,
    Function,
}

fn parse_declaration(input: ParseStream) -> Result<Declaration> {
    let keyword: Ident = input.parse()?;
    let (kind, root) = match keyword.to_string().as_str() {
        "def" => (Kind::Function, false),
        "theorem" | "lemma" | "axiom" => (Kind::Claim, true),
        other => {
            return Err(syn::Error::new(
                keyword.span(),
                format!("expected `def`, `theorem`, `lemma`, or `axiom`, found `{other}`"),
            ));
        }
    };
    let name: Ident = input.parse()?;
    let name = name.to_string();

    if input.peek(syn::token::Paren) {
        let content;
        parenthesized!(content in input);
        let _: TokenStream2 = content.parse()?;
    }

    if input.peek(Token![:]) {
        let _: Token![:] = input.parse()?;
        // The type is not used by the reachability graph; parse it so the syntax is complete, and leave the
        // statement graph for the next layer.
        let _: syn::Type = input.parse()?;
    }

    let mut calls = Vec::new();
    if peek_keyword(input, "uses") {
        let _: Ident = input.parse()?;
        loop {
            let call: Ident = input.parse()?;
            calls.push(call.to_string());
            if input.peek(Token![,]) {
                let _: Token![,] = input.parse()?;
            } else {
                break;
            }
        }
    }

    let _: Token![;] = input.parse()?;
    Ok(Declaration {
        name,
        kind,
        calls,
        root,
    })
}

fn peek_keyword(input: ParseStream, word: &str) -> bool {
    let fork = input.fork();
    fork.parse::<Ident>()
        .map(|ident| ident.to_string() == word)
        .unwrap_or(false)
}
