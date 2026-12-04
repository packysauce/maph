use darling::FromMeta;
use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, LitInt, parse_macro_input, parse_quote};

/// Turn a decimal literal into the binary tower type that spells it.
///
/// `number!(6)` becomes the nested type for 110 in binary, with the least
/// significant bit outermost.
#[proc_macro]
pub fn number(input: TokenStream) -> TokenStream {
    let literal = parse_macro_input!(input as LitInt);
    let value = match literal.base10_parse::<u64>() {
        Ok(value) => value,
        Err(error) => return error.to_compile_error().into(),
    };
    let mut tokens = quote!(::proofcarry::binary::Zero);
    if value > 0 {
        let highest = u64::BITS - 1 - value.leading_zeros();
        for bit in (0..=highest).rev() {
            tokens = if value >> bit & 1 == 1 {
                quote!(::proofcarry::binary::TwicePlusOne<#tokens>)
            } else {
                quote!(::proofcarry::binary::Twice<#tokens>)
            };
        }
    }
    tokens.into()
}

/// Generate type and value walks over fields marked `#[step]`.
#[proc_macro_derive(ProofView, attributes(step, detail, type_detail))]
pub fn proof_view(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let Data::Struct(ref data) = input.data else {
        return syn::Error::new_spanned(input.ident, "ProofView requires a struct")
            .to_compile_error()
            .into();
    };
    let Fields::Named(ref fields) = data.fields else {
        return syn::Error::new_spanned(input.ident, "ProofView requires named fields")
            .to_compile_error()
            .into();
    };
    let mut generics = input.generics.clone();
    let mut types = Vec::new();
    let mut values = Vec::new();
    let mut details = Vec::new();
    let mut type_details = Vec::new();
    for field in &fields.named {
        let name = field.ident.as_ref().expect("named field");
        let ty = &field.ty;
        if field.attrs.iter().any(|a| a.path().is_ident("step")) {
            generics
                .make_where_clause()
                .predicates
                .push(parse_quote!(#ty: ::proofcarry::typed::ProofView));
            types.push(quote!(<#ty as ::proofcarry::typed::ProofView>::type_view(renderer)));
            values.push(quote!(::proofcarry::typed::ProofView::value_view(&self.#name, renderer)));
        } else if field.attrs.iter().any(|a| a.path().is_ident("detail")) {
            generics
                .make_where_clause()
                .predicates
                .push(parse_quote!(#ty: ::std::fmt::Debug));
            details.push(quote!(format!("{} = {:?}", stringify!(#name), &self.#name)));
        }
        if field.attrs.iter().any(|a| a.path().is_ident("type_detail")) {
            type_details.push(quote!(
                format!("{}: {}", stringify!(#name), ::std::any::type_name::<#ty>())
            ));
        }
    }
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    quote! {
        impl #impl_generics ::proofcarry::typed::ProofView for #name #ty_generics #where_clause {
            fn type_view<__ProofRenderer: ::proofcarry::typed::Renderer>(renderer: &mut __ProofRenderer) -> __ProofRenderer::Output {
                let details: Vec<String> = vec![#(#type_details),*];
                let detail = if details.is_empty() { "type".to_owned() } else { details.join(", ") };
                let children = vec![#(#types),*];
                renderer.node(stringify!(#name), detail, children)
            }
            fn value_view<__ProofRenderer: ::proofcarry::typed::Renderer>(&self, renderer: &mut __ProofRenderer) -> __ProofRenderer::Output {
                let details: Vec<String> = vec![#(#details),*];
                let detail = if details.is_empty() { "value".to_owned() } else { details.join(", ") };
                let children = vec![#(#values),*];
                renderer.node(stringify!(#name), detail, children)
            }
        }
    }.into()
}

/// The arguments of a `#[fault("label", path)]` attribute.
struct FaultArgs {
    label: syn::LitStr,
    path: syn::Path,
}

impl syn::parse::Parse for FaultArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let label: syn::LitStr = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let path: syn::Path = input.parse()?;
        Ok(Self { label, path })
    }
}

/// Turn a plain function into a claim the tactic can fuzz.
///
/// The function is the mirror — the statement written as values. Each
/// `#[fault("label" = path)]` names a sibling that should be caught, and the
/// sibling stays an ordinary function so it can be read on its own.
///
/// ```ignore
/// #[fuzzable]
/// #[fault("starts at n", starts_at_n)]
/// fn has_prime_between(n: usize) -> bool {
///     /* the statement */
/// }
///
/// fn starts_at_n(n: usize) -> bool {
///     /* the same, damaged */
/// }
/// ```
///
/// Renamed from `claim` because this is not what a claim *is*: it is the shape a claim
/// needs to be fuzzed — variants, a mirror, and the mutations that try to break it. The
/// statement itself, and the kernel's view of it, are elsewhere (`leaf_recorded!`).
///
/// Generates, beside the function: a unit struct of the same name in
/// `SCREAMING` form for the claim's value, a `Mirror` impl and a `Mutation` impl
/// whose siblings are the named faults in declaration order. No enum, no match,
/// no index bookkeeping.
#[proc_macro_attribute]
pub fn fuzzable(_attributes: TokenStream, item: TokenStream) -> TokenStream {
    let function = parse_macro_input!(item as syn::ItemFn);
    let mut faults: Vec<(String, syn::Path)> = Vec::new();

    for attribute in &function.attrs {
        if !attribute.path().is_ident("fault") {
            continue;
        }
        // #[fault("label", path)] — one fault per attribute, repeated as needed
        match attribute.parse_args::<FaultArgs>() {
            Ok(FaultArgs { label, path }) => faults.push((label.value(), path)),
            Err(error) => return error.to_compile_error().into(),
        }
    }

    // the fault attributes belong to this macro, not to the function
    let mut clean = function.clone();
    clean.attrs.retain(|a| !a.path().is_ident("fault"));

    let name = &clean.sig.ident;
    let holder = syn::Ident::new(&name.to_string().to_uppercase(), name.span());
    let inputs: Vec<syn::Pat> = clean
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Typed(typed) => Some((*typed.pat).clone()),
            _ => None,
        })
        .collect();
    let types: Vec<_> = clean
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Typed(typed) => Some((*typed.ty).clone()),
            _ => None,
        })
        .collect();

    // one extraction expression per argument, so the count comes from the
    // signature instead of arithmetic in macro land
    let pulls: Vec<quote::__private::TokenStream> = inputs
        .iter()
        .map(|pat| quote!({ let #pat = case.at(next); next += 1; #pat }))
        .collect();

    let labels: Vec<String> = faults.iter().map(|(label, _)| label.clone()).collect();
    let paths: Vec<syn::Path> = faults.iter().map(|(_, path)| path.clone()).collect();

    let expanded = quote! {
        #clean

        /// The claim as a value: `SOUND` is the statement, the rest are faults.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy)]
        pub struct #holder {
            variant: usize,
        }

        impl #holder {
            /// The statement, exactly as written.
            pub const SOUND: Self = Self { variant: 0 };

            /// Every variant, named. Index 0 is the statement itself.
            pub const VARIANTS: &'static [(&'static str, fn(#(#types),*) -> bool)] = &[
                ("sound", #name),
                #( (#labels, #paths), )*
            ];

            /// Which variant this value is.
            pub const fn variant(&self) -> usize {
                self.variant
            }
        }

        impl ::proofcarry_tactic::Mirror for #holder {
            fn answer(&self, case: &::proofcarry_tactic::Case) -> ::proofcarry_tactic::Answer {
                let (_, variant) = Self::VARIANTS[self.variant];
                let mut next = 0usize;
                ::proofcarry_tactic::answer_of(variant(#(#pulls),*))
            }
        }

        impl ::proofcarry_tactic::Mutation for #holder {
            fn siblings(&self) -> Vec<::proofcarry_tactic::Sibling<Self>> {
                (1..Self::VARIANTS.len())
                    .map(|i| ::proofcarry_tactic::Sibling::new(Self::VARIANTS[i].0, Self { variant: i }))
                    .collect()
            }
        }
    };

    expanded.into()
}

/// Derive `Lean` for a struct whose fields are all `Lean`: the node renders its children and
/// hands them to the visitor.
///
/// No statement is written here. The shape of the tree comes from the struct, and each field
/// is a leaf that already knows its own statement and proof — so the only hand-written text
/// in the whole file is the mathematics itself.
///
/// ```ignore
/// use proofcarry::leaf;
/// use proofcarry_macros::Lean;
///
/// #[derive(Lean)]
/// struct TwoSteps {
///     values: CharacterValues,
///     orthogonal: CharactersOrthogonal,
/// }
/// ```
#[proc_macro_derive(Lean)]
pub fn lean(input: TokenStream) -> TokenStream {
    let item = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = &item.ident;

    let fields = match &item.data {
        syn::Data::Struct(data) => match &data.fields {
            syn::Fields::Named(named) => named
                .named
                .iter()
                .map(|field| field.ident.clone().expect("named field"))
                .collect::<Vec<_>>(),
            syn::Fields::Unnamed(unnamed) => (0..unnamed.unnamed.len())
                .map(|i| syn::Ident::new(&format!("{i}"), proc_macro2::Span::call_site()))
                .collect(),
            syn::Fields::Unit => Vec::new(),
        },
        _ => {
            return syn::Error::new_spanned(
                &item.ident,
                "Lean can only be derived for a struct of leaves",
            )
            .to_compile_error()
            .into();
        }
    };

    let accessors: Vec<proc_macro2::TokenStream> = match &item.data {
        syn::Data::Struct(data) => match &data.fields {
            syn::Fields::Named(_) => fields
                .iter()
                .map(|f| quote::quote! { self.#f.render(visitor) })
                .collect(),
            _ => fields
                .iter()
                .map(|f| quote::quote! { self.#f.render(visitor) })
                .collect(),
        },
        _ => unreachable!(),
    };

    let expanded = quote::quote! {
        impl ::proofcarry::lean::Lean for #name {
            fn render<V: ::proofcarry::lean::LeanVisitor>(&self, visitor: &mut V) -> V::Output {
                let children = ::std::vec![#(#accessors),*];
                let full = ::core::any::type_name::<Self>();
                let bare = full.rsplit("::").next().unwrap_or(full);
                visitor.node(bare, children)
            }
        }
    };

    expanded.into()
}

/// Register a type as a node of the visualization suite, at link time.
///
/// Emits an `inventory::submit!` naming the type, the refs written in the attribute, and a function
/// that produces the derived schema. Nothing central has to be edited when a node appears.
///
/// ```ignore
/// #[derive(Node, JsonSchema)]
/// #[node(refs(Input))]
/// pub struct Node { .. }
/// ```
///
/// The refs are **declared**, and the CLI checks them against the schema rather than trusting them.
#[proc_macro_derive(Node, attributes(node))]
pub fn derive_node(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = &input.ident;
    let mut refs: Vec<syn::Ident> = Vec::new();
    for attr in &input.attrs {
        if !attr.path().is_ident("node") {
            continue;
        }
        let parsed = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("refs") {
                let content;
                syn::parenthesized!(content in meta.input);
                let list = content.parse_terminated(syn::Path::parse_mod_style, syn::Token![,])?;
                for path in list {
                    if let Some(ident) = path.get_ident() {
                        refs.push(ident.clone());
                    }
                }
            }
            Ok(())
        });
        if let Err(error) = parsed {
            return error.to_compile_error().into();
        }
    }
    let quoted = quote::quote! {
        ::proofcarry::registry::inventory::submit! {
            ::proofcarry::registry::NodeSpec {
                name: stringify!(#name),
                refs: &[ #( stringify!(#refs) ),* ],
                schema: <#name as ::proofcarry::registry::SchemaJson>::schema_json,
            }
        }
    };
    quoted.into()
}

/// The arguments of `#[math]`.
///
/// Parsed with `darling`'s `FromMeta`, which is the **attribute** entry point. `FromDeriveInput` would be
/// derive-only, and `#[math]` has to sit on items that are not derives.
///
/// Unknown keys are an error on purpose: an argument that arrives before the stage that reads it should fail
/// loudly rather than be silently ignored.
#[derive(Debug, darling::FromMeta)]
struct MathArgs {
    /// The sentence the claim says, for the generated tables.
    #[darling(default)]
    says: Option<String>,
    /// The claim's name, when it differs from the type's.
    #[darling(default)]
    name: Option<String>,
}

/// One attribute, on every top-level item kind: the claim plumbing, and the records the tables read.
///
/// ```ignore
/// #[math(says = "the lift doubles then stops")]
/// pub struct TheLiftDoublesThenStops;
/// ```
///
/// A claim is a **type**, and the type system needs four impls before it counts as one: `Copy`, `Clone`, the
/// private `Sealed` marker, and `Claim` itself. Those four are the same for all 155 claims in this crate, so they
/// are the macro's job rather than a reader's.
///
/// The item kinds are dispatched rather than assumed, because the crate writes claims four ways: as a `struct`,
/// as an `enum` with carriers, as an `impl` block holding the `witness`, and as a plain `fn`.
#[proc_macro_attribute]
pub fn math(attributes: TokenStream, item: TokenStream) -> TokenStream {
    let args = match darling::ast::NestedMeta::parse_meta_list(attributes.into())
        .map_err(darling::Error::from)
        .and_then(|list| <MathArgs as FromMeta>::from_list(&list))
    {
        Ok(args) => args,
        Err(error) => return error.write_errors().into(),
    };

    let parsed = match syn::parse::<syn::Item>(item.clone()) {
        Ok(parsed) => parsed,
        // not an item at all: hand the original through so the error points at the real problem
        Err(_) => return item,
    };

    let (name, generics) = match &parsed {
        syn::Item::Struct(item) => (item.ident.clone(), item.generics.clone()),
        syn::Item::Enum(item) => (item.ident.clone(), item.generics.clone()),
        syn::Item::Impl(_) | syn::Item::Fn(_) | syn::Item::Mod(_) | syn::Item::Type(_) => {
            // staged: the witness half, the function form, the module records and the alias each land later
            return syn::Error::new_spanned(
                parsed,
                "`#[math]` on this item kind is not wired yet: use it on a struct or an enum",
            )
            .to_compile_error()
            .into();
        }
        other => {
            return syn::Error::new_spanned(
                other,
                "`#[math]` belongs on a claim: a struct, an enum, an impl, a fn, a module or an alias",
            )
            .to_compile_error()
            .into();
        }
    };

    // The name the tables print. `stringify!` rather than the type itself, because a claim generic over a
    // lifetime or a constant has no single instantiation to name -- and the record has to exist once, not once
    // per instantiation.
    let claimed = match &args.name {
        Some(name) => quote!(#name),
        None => quote!(::core::stringify!(#name)),
    };
    let says = match &args.says {
        Some(says) => quote!(::core::option::Option::Some(#says)),
        None => quote!(::core::option::Option::None),
    };
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    quote! {
        #parsed

        // The four impls that make a type a claim. They are identical for every claim in the crate, which is
        // why a reader should not be writing them.
        impl #impl_generics ::core::marker::Copy for #name #ty_generics #where_clause {}
        impl #impl_generics ::core::clone::Clone for #name #ty_generics #where_clause {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl #impl_generics crate::claims::sealed::Sealed for #name #ty_generics #where_clause {}
        impl #impl_generics crate::claims::Claim for #name #ty_generics #where_clause {}

        impl #impl_generics #name #ty_generics #where_clause {
            /// The claim's name, as the tables print it.
            pub const MATH_NAME: &'static str = #claimed;
            /// The sentence the claim says, when one was written.
            pub const MATH_SAYS: ::core::option::Option<&'static str> = #says;
        }

        // The registry entry, so `carry all` can count claims the compiler expanded rather than the ones a grep
        // can see. Gated on the feature that pays for `inventory`, so the core build stays dependency-free.
        #[cfg(feature = "registry")]
        ::proofcarry::registry::inventory::submit! {
            ::proofcarry::registry::ClaimSpec {
                name: #claimed,
                says: #says,
                module: ::core::module_path!(),
            }
        }
    }
    .into()
}
