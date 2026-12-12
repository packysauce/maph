use darling::FromMeta;
use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{Data, DeriveInput, Fields, LitInt, parse_macro_input, parse_quote};

mod ast;
mod formula;
mod glsl;
mod math;
mod wgsl;

/// Render a Rust function (or a literal constant) as GLSL, and emit `GLSL_<NAME>`.
///
/// The body is the source of truth: the same statements compile as Rust, so a shader cannot say something the tested
/// function does not. The accepted subset is small -- typed `let`s, assignment, `if`, `while`, `for i in 0..n`,
/// `return`, and expressions over literals, variables, calls, fields, casts and operators -- and a construct outside it
/// is a compile error naming the construct. `deps(A, B)` names the constants the body reads, because a read is not a
/// call and the macro cannot see scope.
#[proc_macro_attribute]
pub fn glsl(arguments: TokenStream, item: TokenStream) -> TokenStream {
    glsl::expand(arguments, item)
}

/// Render a Rust function (or a literal constant) as WGSL, and emit `WGSL_<NAME>`.
///
/// The same body, the same accepted subset, and a second spelling: `fn` with typed parameters, `var` for a
/// mutable local, `vec2<f32>` for `vec2`, and `atan2` for `atan`. A construct outside the subset is a compile
/// error naming the construct, because a shader that silently mistranslates a body is a picture that lies.
/// `deps(A, B)` names the constants the body reads, because a read is not a call and the macro cannot see scope.
#[proc_macro_attribute]
pub fn wgsl(arguments: TokenStream, item: TokenStream) -> TokenStream {
    wgsl::expand(arguments, item)
}

/// A small ideal-format front end for the const formula graph.
///
/// `formula!(forall n, n + 0 = n)` lowers to a `maph::formula::Graph` expression. `and`, `or`, `not`, `implies`
/// and `forall` are words; calls are `name(args...)`; a bare name is a free variable. The output is const-usable.
#[proc_macro]
pub fn formula(input: TokenStream) -> TokenStream {
    formula::expand(input)
}

/// The ideal-format declaration front end.
///
/// `math! { def helper() : Nat; theorem main() : Prop uses helper; }` emits `DeclSpec` rows. A theorem or lemma is
/// a root; a def is not. The declaration graph then reports dangling edges, orphans and disconnected components.
#[proc_macro]
pub fn math(input: TokenStream) -> TokenStream {
    math::expand(input)
}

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
    let mut tokens = quote!(::maph::binary::Zero);
    if value > 0 {
        let highest = u64::BITS - 1 - value.leading_zeros();
        for bit in (0..=highest).rev() {
            tokens = if value >> bit & 1 == 1 {
                quote!(::maph::binary::TwicePlusOne<#tokens>)
            } else {
                quote!(::maph::binary::Twice<#tokens>)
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
                .push(parse_quote!(#ty: ::maph::typed::ProofView));
            types.push(quote!(<#ty as ::maph::typed::ProofView>::type_view(renderer)));
            values.push(quote!(::maph::typed::ProofView::value_view(&self.#name, renderer)));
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
        impl #impl_generics ::maph::typed::ProofView for #name #ty_generics #where_clause {
            fn type_view<__ProofRenderer: ::maph::typed::Renderer>(renderer: &mut __ProofRenderer) -> __ProofRenderer::Output {
                let details: Vec<String> = vec![#(#type_details),*];
                let detail = if details.is_empty() { "type".to_owned() } else { details.join(", ") };
                let children = vec![#(#types),*];
                renderer.node(stringify!(#name), detail, children)
            }
            fn value_view<__ProofRenderer: ::maph::typed::Renderer>(&self, renderer: &mut __ProofRenderer) -> __ProofRenderer::Output {
                let details: Vec<String> = vec![#(#details),*];
                let detail = if details.is_empty() { "value".to_owned() } else { details.join(", ") };
                let children = vec![#(#values),*];
                renderer.node(stringify!(#name), detail, children)
            }
        }
    }.into()
}

/// Derive `Lean` for a struct whose fields are all `Lean`: the node renders its children and
/// hands them to the visitor.
///
/// No statement is written here. The shape of the tree comes from the struct, and each field
/// is a leaf that already knows its own statement and proof — so the only hand-written text
/// in the whole file is the mathematics itself.
///
/// ```ignore
/// use maph::leaf;
/// use maph_macros::Lean;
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
                .map(|f| quote::quote! { self.#f.render(visitor)? })
                .collect(),
            _ => fields
                .iter()
                .map(|f| quote::quote! { self.#f.render(visitor)? })
                .collect(),
        },
        _ => unreachable!(),
    };

    let field_names: Vec<proc_macro2::TokenStream> = fields
        .iter()
        .map(|field| {
            let spelling = field.to_string();
            quote::quote! { #spelling }
        })
        .collect();

    let expanded = quote::quote! {
        impl ::maph::lean::Lean for #name {
            fn render<V: ::maph::lean::LeanVisitor>(
                &self,
                visitor: &mut V,
            ) -> Result<V::Output, V::Error> {
                let children = ::std::vec![#(#accessors),*];
                let full = ::core::any::type_name::<Self>();
                let bare = full.rsplit("::").next().unwrap_or(full);
                // The field names travel with the children: a node that says only "I have
                // thirteen steps" cannot be compared against the struct it was derived from.
                visitor.node(bare, &[#(#field_names),*], children)
            }
        }
    };

    expanded.into()
}

/// `#[maph]` on an `impl Multiply<Rhs> for Left { type Output = Out; }`: **the edge is the impl**.
///
/// `DECLARED` used to be a hand-typed table of `(left, right, output)` strings, and it drifted the only way a table
/// can: twenty-nine of its rows named products no impl provided, while `holes()` read that same table and concluded
/// there were no missing edges. The table was both the claim and the evidence.
///
/// A proc macro cannot enumerate impls, but it can see each one as it is written, so the one place that knows the
/// answer is the impl itself. This emits the spec and leaves the impl alone: the registry is then a compile-time
/// census of what the crate *actually multiplies*, and `holes()` compares the arithmetic against that.
fn product_edge(args: &MathArgs, item: syn::ItemImpl) -> TokenStream {
    let Some((path, _)) = &item.trait_ else {
        return syn::Error::new_spanned(
            &item,
            "`#[maph]` on an impl is for `Multiply<Rhs>`: an inherent impl has no edge to record",
        )
        .to_compile_error()
        .into();
    };
    let Some(segment) = path.segments.last() else {
        return syn::Error::new_spanned(path, "the trait path has no segment")
            .to_compile_error()
            .into();
    };
    // `impl Unit for X` is a **marker**: it says this crate names the unit and what its dimension is. Filing it here
    // is what lets `MARKERS` stop being a table -- every unit that exists is one that wrote this impl.
    if segment.ident == "Unit" {
        let name = bare_name(&item.self_ty);
        let self_ty = &item.self_ty;
        return quote! {
            #item

            ::maph::__marker_spec!(#name, <#self_ty as ::maph::units::Unit>::DIM);
        }
        .into();
    }

    if segment.ident != "Multiply" {
        return syn::Error::new_spanned(
            path,
            "`#[maph]` on an impl is for `Multiply<Rhs>`; this impl is some other trait",
        )
        .to_compile_error()
        .into();
    }
    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return syn::Error::new_spanned(path, "`Multiply` needs its right-hand side")
            .to_compile_error()
            .into();
    };
    let Some(syn::GenericArgument::Type(right)) = arguments.args.first() else {
        return syn::Error::new_spanned(path, "`Multiply` needs a type on the right")
            .to_compile_error()
            .into();
    };

    // `type Output = ...;` is where the product is named; without it the impl is not an edge this can record.
    let mut output = None;
    for entry in &item.items {
        if let syn::ImplItem::Type(associated) = entry
            && associated.ident == "Output"
        {
            output = Some(associated.ty.clone());
        }
    }
    let Some(output) = output else {
        return syn::Error::new_spanned(&item, "the `Multiply` impl has no `type Output`")
            .to_compile_error()
            .into();
    };

    // `args` is deliberately unused: the edge has nothing to configure, and taking it keeps one entry point.
    let _ = args;

    let left = bare_name(&item.self_ty);
    let right = bare_name(right);
    let output = bare_name(&output);
    let refused = args.refused;

    quote! {
        #item

        ::maph::__product_spec!(#left, #right, #output, #refused);
    }
    .into()
}

/// The **bare** name of a type, for a table that compares names.
///
/// `stringify!` records the spelling, so `impl Multiply<Watts> for crate::units::Dimensionless` would file a unit
/// called `crate :: units :: Dimensionless`, and every name comparison in `holes()` would miss it. A path names the
/// same type as its last segment, so that is what gets recorded.
///
/// An *alias* is not the same thing: `Metres as Length` really does spell a different name, which is why the crate
/// stopped aliasing a unit -- the registry caught that one already.
fn bare_name(ty: &syn::Type) -> proc_macro2::TokenStream {
    if let syn::Type::Path(path) = ty
        && let Some(segment) = path.path.segments.last()
    {
        let ident = &segment.ident;
        return quote!(::core::stringify!(#ident));
    }
    quote!(::core::stringify!(#ty))
}

/// A claim written as a **function**: the statement as values, plus the damaged siblings that should be caught.
///
/// Emits the function unchanged, a holder type named from it, the variant table, the tactic crate's `Mirror` and
/// `Mutation`, and a fuzz-registry entry. **Not** the claim impls: a function is the shape a claim is *fuzzed
/// through*, not the claim itself. This is `fuzzable`'s whole capability, which is why that attribute is gone: two
/// attributes with one job is how a reader learns the wrong one.
fn function_claim(args: &MathArgs, function: syn::ItemFn) -> TokenStream {
    let name = &function.sig.ident;
    let holder = syn::Ident::new(
        &name
            .to_string()
            .split('_')
            .map(|word| {
                let mut letters = word.chars();
                match letters.next() {
                    Some(first) => first.to_uppercase().chain(letters).collect::<String>(),
                    None => String::new(),
                }
            })
            .collect::<String>(),
        name.span(),
    );

    let types: Vec<syn::Type> = function
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Typed(typed) => Some((*typed.ty).clone()),
            _ => None,
        })
        .collect();
    let patterns: Vec<syn::Pat> = function
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Typed(typed) => Some((*typed.pat).clone()),
            _ => None,
        })
        .collect();
    let pulls: Vec<proc_macro2::TokenStream> = patterns
        .iter()
        .map(|pat| quote!({ let #pat = case.at(next); next += 1; #pat }))
        .collect();

    // A verdict can carry a Lean statement of its own, and the statement may be about the very function this body
    // is: `lean(body = "def f …", prop = "∀ n, f n = true", by = "decide")`. Dropping the slot here is what kept a
    // `-> bool` node from ever reaching the kernel with a body.
    let lean = match &args.lean {
        Some(lean) => {
            let proc_macro2_lean = lean;
            let (prop, by, body) = (
                &proc_macro2_lean.prop,
                &proc_macro2_lean.by,
                &proc_macro2_lean.body,
            );
            quote!(::core::option::Option::Some((#prop, #by, #body)))
        }
        None => quote!(::core::option::Option::None),
    };
    let labels: Vec<&String> = args.faults.iter().map(|fault| &fault.label).collect();
    let mut paths: Vec<syn::Path> = Vec::new();
    for fault in &args.faults {
        match syn::parse_str::<syn::Path>(&fault.path) {
            Ok(path) => paths.push(path),
            Err(error) => return error.to_compile_error().into(),
        }
    }
    let paths: Vec<&syn::Path> = paths.iter().collect();
    // `maph claims` counts a verdict by its damaged siblings, and that row has to exist without the fuzzer too:
    // `FuzzSpec` is behind the `fuzz` feature, `FaultSpec` is not. A boolean claim with no faults registers no row
    // here, so it is not counted as a verdict.
    let fault_spec = if args.faults.is_empty() {
        quote!()
    } else {
        quote!(::maph::__fault_spec!(<#holder>::MATH_NAME);)
    };
    let claimed = match &args.name {
        Some(name) => quote!(#name),
        // The **function's** name, not the holder's: the holder is the implementation detail that carries `VARIANTS`,
        // and `maph claims <the name you wrote>` is the question this answers.
        None => quote!(::core::stringify!(#name)),
    };
    let says = match (&args.says, sentence_of(&function.attrs)) {
        (Some(says), _) => quote!(::core::option::Option::Some(#says)),
        (None, Some(sentence)) => quote!(::core::option::Option::Some(#sentence)),
        (None, None) => quote!(::core::option::Option::None),
    };
    // The two slots a claim type has and a verdict used to drop: the subject and the citation. A verdict is a check, so
    // it belongs in the same tables, and `every_claim_has_a_subject` asks it for the mark exactly as it does a type.
    let subject = match &args.subject {
        Some(marker) => quote!(::core::option::Option::Some(
            <#marker as ::maph::subject::Subject>::NAME
        )),
        None => quote!(::core::option::Option::None),
    };
    let citation = match &args.cite {
        Some(cite) => {
            let (authors, year, title) = (&cite.authors, &cite.year, &cite.title);
            let venue = cite.venue.clone().unwrap_or_default();
            quote!(::core::option::Option::Some(
                &::maph::citation::Citation::new(#authors, #year, #title, #venue)
            ))
        }
        None => quote!(::core::option::Option::None),
    };
    // What the function graph needs: the signature as written, the argument names, the two renderings (the sentence,
    // because a verdict prints as the claim it states), and the calls the body makes.
    let signature = tidy(&function.sig.to_token_stream().to_string());
    let argument_names: Vec<String> = patterns
        .iter()
        .map(|pat| match pat {
            syn::Pat::Ident(ident) => ident.ident.to_string(),
            _ => "_".to_string(),
        })
        .collect();
    let spelled = name.to_string();
    let joined = argument_names.join(", ");
    let tex = args
        .tex
        .clone()
        .unwrap_or_else(|| format!(r"\operatorname{{{spelled}}}({joined})"));
    let typst = args
        .typst
        .clone()
        .unwrap_or_else(|| format!("op(\"{spelled}\")({joined})"));
    let sentence_text = args
        .says
        .clone()
        .or_else(|| sentence_of(&function.attrs))
        .unwrap_or_default();
    let calls = calls_in(&function.block);
    let refs = types_in(&function.block);

    quote! {
        #function

        /// The claim as a value: `SOUND` is the statement, the rest are its damaged siblings.
        pub struct #holder {
            variant: usize,
        }

        impl #holder {
            /// The statement, exactly as written.
            pub const SOUND: Self = Self { variant: 0 };

            /// Every variant, named. Index zero is the statement itself.
            pub const VARIANTS: &'static [(&'static str, fn(#(#types),*) -> bool)] = &[
                ("sound", #name),
                #( (#labels, #paths), )*
            ];

            /// Which variant this value is.
            pub const fn variant(&self) -> usize {
                self.variant
            }

            /// The claim's name, as the tables print it.
            pub const MATH_NAME: &'static str = #claimed;

            /// The sentence the claim says, when one was written.
            pub const MATH_SAYS: ::core::option::Option<&'static str> = #says;
        }

        // **No `Claim` impls.** A claim is a proposition, and a function is its callable twin -- the crate's own doctrine
        // is that "a claim here is a type, and a type cannot be called". Emitting the claim impls from a `fn` would have
        // made a mirror a claim, and it would also have made `#[maph]` unusable outside this crate, because
        // `claims::sealed` is `pub(crate)` on purpose.
        //
        // The **registry row** is a different matter: a verdict is a check, and `maph claims`, `maph index` and the
        // report are where checks are found. `is_claim: false` is what says "twin, not proposition", and
        // `ClaimGraph::from_registry` filters on it, so the graph keeps its propositions and the tables see the twin.
        ::maph::__claim_spec!(
            <#holder>::MATH_NAME,
            <#holder>::MATH_SAYS,
            ::core::module_path!(),
            #lean,
            #subject,
            #citation,
            &[],
            false,
            ::core::option::Option::None
        );

        #fault_spec

        // The **function-graph** half. A verdict is a check, and the derived edges are made of checks: two checks that
        // call the same vocabulary meet at it. `returns = "bool"` is honest -- a verdict hands back a value, not one of
        // this crate's `At` nodes -- so `every_node_reports_a_shape` exempts it the way it exempts a statement.
        ::maph::__function_spec!(
            ::core::stringify!(#name),
            ::core::module_path!(),
            #signature,
            &[ #( #argument_names ),* ],
            "bool",
            #tex,
            #typst,
            #sentence_text,
            #sentence_text,
            #subject,
            &[ #( #calls ),* ],
            &[],
            &[],
            &[],
            &[ #( #refs ),* ]
        );

        // The fuzz registry: what the generated target walks. The runner builds a case from the tape, runs the
        // statement, and panics on a violation -- a panic IS the finding, which is what a fuzz target wants.
        //
        // No `#[cfg]` here: this attribute is expanded in the *caller's* crate, so a cfg would test the caller's
        // features. `__fuzz_spec` carries the gate instead, and expands to nothing when `fuzz` is off.
        ::maph::__fuzz_spec!(
            <#holder>::MATH_NAME,
            &[ #( #labels ),* ],
            {
            fn run(tape: &[u8]) {
                let case = ::maph_tactic::from_bytes(tape);
                let (_, sound) = <#holder>::VARIANTS[0];
                let mut next = 0usize;
                if !sound(#(#pulls),*) {
                    ::std::panic!("`{}` did not hold on case {:?}", <#holder>::MATH_NAME, case.0);
                }
                let _ = next;
            }
                run
            }
        );

        // The tactic impls ride in a passthrough macro for the same reason the fuzz spec does: a `#[cfg]` written here
        // is evaluated in the *caller's* crate. With `fuzz` off they expand to nothing, so a verdict is a plain
        // function with its `VARIANTS` and no `maph-tactic` dependency; with `fuzz` on it gains `Mirror` and `Mutation`.
        ::maph::__if_fuzz! {
            impl ::maph_tactic::Mirror for #holder {
                fn answer(&self, case: &::maph_tactic::Case) -> ::maph_tactic::Answer {
                    let (_, variant) = Self::VARIANTS[self.variant];
                    let mut next = 0usize;
                    ::maph_tactic::answer_of(variant(#(#pulls),*))
                }
            }

            impl ::maph_tactic::Mutation for #holder {
                fn siblings(&self) -> ::std::vec::Vec<::maph_tactic::Sibling<Self>> {
                    (1..Self::VARIANTS.len())
                        .map(|index| {
                            ::maph_tactic::Sibling::new(
                                Self::VARIANTS[index].0,
                                Self { variant: index },
                            )
                        })
                        .collect()
                }
            }
        }
    }
    .into()
}

/// A statement written as a **test**: no arguments, no return, the body is the proof.
///
/// This is the shape a proof starts in. You write the test you wish you could write, with the types the mathematics
/// wants, and the compiler answers with the nodes that are missing -- the same loop [`crate::zeta`] documents, where
/// the signature and the rules are written first and the body is `todo!()` until there is something honest to put
/// there. `maph function <name>` then prints what the node rests on, read from the body's calls and the `where`
/// clause's bounds, so the graph is visible from the CLI as well as from the error list.
///
/// The macro writes **both halves** from that one body:
///
/// - `const _: () = { body };` runs it while the crate compiles, so a false statement fails the **build**;
/// - `#[test] fn name() { body }` is the same body under the sentence's name, so `cargo test name` finds it.
///
/// One body, two renderings -- the same shape as `maph flow`'s text/JSON/HTML, applied to the language itself.
fn statement_test(args: &MathArgs, function: syn::ItemFn) -> proc_macro2::TokenStream {
    let name = &function.sig.ident;
    let body = &function.block;
    // A statement is `const _: () = name();`, so an empty body is a build success and a registered check that
    // checked nothing. Only a body that *cannot* fail is refused: `let _ = the_claim::witness();` is allowed,
    // because the witness may assert.
    if block_cannot_fail(body) {
        return syn::Error::new_spanned(
            body,
            "a `#[maph] fn` statement must have a body that can fail: nothing in this one can -- it is empty, a \
             literal, `let _ = 1;`, `assert!(true)`, a return with nothing to return, or a branch behind `if \
             false`/`while false`/`for _ in 0..0`. Write the arithmetic, or call the claim it rests on -- `let _ = \
             TheClaim::witness();` is a body, because the witness may assert.",
        )
        .to_compile_error()
        .into();
    }
    // Everything except `#[maph]` itself: an attribute macro still sees its own attribute on the item, and emitting it
    // again would expand this macro on its own output.
    let attributes: Vec<&syn::Attribute> = function
        .attrs
        .iter()
        .filter(|attribute| !attribute.path().is_ident("math"))
        .collect();
    let claimed = match &args.name {
        Some(name) => quote!(#name),
        None => quote!(::core::stringify!(#name)),
    };
    let says = match (&args.says, sentence_of(&function.attrs)) {
        (Some(says), _) => quote!(::core::option::Option::Some(#says)),
        (None, Some(sentence)) => quote!(::core::option::Option::Some(#sentence)),
        (None, None) => quote!(::core::option::Option::None),
    };
    // The same four fields a claim type carries. Statements are the form the crate is moving to, so this slot has to
    // exist here too -- without it a `cite(...)` on a statement parses, compiles, and is silently discarded.
    let citation = match &args.cite {
        Some(cite) => {
            let (authors, year, title) = (&cite.authors, &cite.year, &cite.title);
            let venue = cite.venue.clone().unwrap_or_default();
            quote!(::core::option::Option::Some(
                &::maph::citation::Citation::new(#authors, #year, #title, #venue)
            ))
        }
        None => quote!(::core::option::Option::None),
    };
    // A statement is also a **node**: the function graph is the one place a check and the functions it exercises can
    // be seen together, and a check that only exists in the claim graph is invisible in `maph function --mermaid`.
    // Registering it costs no source edit, which is the point -- the alternative is rewriting every `fn the_` by hand.
    //
    // It is held to different facts than a symbol: it takes nothing and returns `()`, so the node has no application
    // and prints as its sentence rather than as an equation. The sentence is already the `says` slot, so it is reused
    // as the definition; a check that wrote no sentence has none, and `every_node_reports_a_shape` treats that as the
    // statement it is rather than the name-instead-of-a-function failure that test guards for real nodes.
    let sentence_text = args
        .says
        .clone()
        .or_else(|| sentence_of(&function.attrs))
        .unwrap_or_default();
    let spelled = name.to_string();
    let signature = format!("const fn {spelled}()");
    let tex = format!(r"\operatorname{{{spelled}}}()");
    let typst = format!("op(\"{spelled}\")()");
    let calls = calls_in(body);
    let refs = types_in(body);
    let subject = match &args.subject {
        Some(marker) => quote!(::core::option::Option::Some(
            <#marker as ::maph::subject::Subject>::NAME
        )),
        None => quote!(::core::option::Option::None),
    };
    // A statement is a proposition like any other, so it carries the mirror the same way. Dropping this slot is what
    // kept `maph lean` from ever seeing a sentence's own theorem, even though the attribute accepted one.
    let lean = match &args.lean {
        Some(lean) => {
            let (prop, by, body) = (&lean.prop, &lean.by, &lean.body);
            quote!(::core::option::Option::Some((#prop, #by, #body)))
        }
        None => quote!(::core::option::Option::None),
    };

    quote! {
        // The author's own function, as a `const fn`: the body IS the statement, and `const` is what lets it be
        // evaluated during the build. Its doc comment stays on it, so the prose a reader sees is the prose written.
        #(#attributes)*
        pub const fn #name() #body

        // The compile-time half: `E0080` with the author's own message, not a red test at the end of the run.
        const _: () = #name();

        // One module holds both registers: the test and the table name. A module lives in the type namespace and
        // the function in the value namespace, so the two can share the sentence's own identifier.
        mod #name {
            #[allow(unused_imports)]
            use super::*;

            /// The runtime half: the same body, under the sentence's name.
            #[cfg(test)]
            #[test]
            fn sentence() {
                super::#name()
            }

            /// The statement's name, as the tables print it.
            #[cfg(feature = "registry")]
            pub const MATH_NAME: &'static str = #claimed;

            /// The sentence it says, when one was written.
            #[cfg(feature = "registry")]
            pub const MATH_SAYS: ::core::option::Option<&'static str> = #says;
        }

        // The registry entry, so a rule can name this statement and `maph deps` can walk it. A sentence declares no
        // dependencies of its own: its premises are the types its body mentions, which the compiler already enforces.
        #[cfg(feature = "registry")]
        ::maph::registry::inventory::submit! {
            ::maph::registry::SentenceSpec {
                name: ::core::stringify!(#name),
                module: ::core::module_path!(),
                needs: &[],
                citation: #citation,
                lean: #lean,
            }
        }

        // The node half: the same item in the function graph, so `maph function` shows the check beside the
        // functions it exercises. `returns = "()"` is honest -- a statement hands back nothing.
        ::maph::__function_spec!(
            ::core::stringify!(#name),
            ::core::module_path!(),
            #signature,
            &[],
            "()",
            #tex,
            #typst,
            #sentence_text,
            #sentence_text,
            #subject,
            &[ #( #calls ),* ],
            &[],
            &[],
            &[],
            &[ #( #refs ),* ]
        );
    }
    .into()
}

/// `#[maph]` on a **trait**: a law, registered so a rule can name it and a `where` bound can be an edge.
///
/// The shape has two items and the macro sees one at a time. The **trait** is the law; the **impl** is the declaration
/// that a particular type satisfies it; and the arithmetic lives in the impl's associated consts, computed by `const
/// fn`s. So this registers the law and nothing else — it cannot invent a `witness`, because a trait has no single
/// instance to check.
///
/// A trait with no associated item is a **marker**: it names a property and carries no number, and its impls are the
/// arithmetic. That is allowed but it has to say `marker = true`, because a bodiless trait on its own asserts nothing.
/// The bound is still worth having — `where GammaAtWhole<N>: WholeGammaAt` is `E0277` when the impl is missing, which
/// no string in a `needs` list can give you — but the proof is in the impl and the source should say so.
fn trait_law(args: &MathArgs, item: syn::ItemTrait) -> proc_macro2::TokenStream {
    let name = item.ident.clone();
    let carries_arithmetic = !item.items.is_empty();
    if !carries_arithmetic && !args.marker {
        return syn::Error::new_spanned(
            &item,
            "a trait with no associated item is a **marker** and asserts nothing on its own: write \
             `#[maph(marker = true)]` to declare that the impls carry the arithmetic, or give the trait the const \
             that is the law",
        )
        .to_compile_error()
        .into();
    }
    if carries_arithmetic && args.marker {
        return syn::Error::new_spanned(
            &item,
            "`marker = true` on a trait that carries associated items: a marker names a property and holds no number, \
             so this one is a law and the flag would hide its arithmetic from every reader",
        )
        .to_compile_error()
        .into();
    }
    // a law declares no premise list, for the same reason a claim does not: the premise is a call or a bound
    let needs: Vec<String> = Vec::new();
    let citation = match &args.cite {
        Some(cite) => {
            let (authors, year, title) = (&cite.authors, &cite.year, &cite.title);
            let venue = cite.venue.clone().unwrap_or_default();
            quote!(::core::option::Option::Some(
                &::maph::citation::Citation::new(#authors, #year, #title, #venue)
            ))
        }
        None => quote!(::core::option::Option::None),
    };
    let lean = match &args.lean {
        Some(lean) => {
            let (prop, by, body) = (&lean.prop, &lean.by, &lean.body);
            quote!(::core::option::Option::Some((#prop, #by, #body)))
        }
        None => quote!(::core::option::Option::None),
    };
    quote! {
        #item

        // The law's row. Registered as a sentence: it has a name, a module and the premises it stands on, and no
        // witness of its own -- which is exactly what a sentence is.
        #[cfg(feature = "registry")]
        ::maph::registry::inventory::submit! {
            ::maph::registry::SentenceSpec {
                name: ::core::stringify!(#name),
                module: ::core::module_path!(),
                needs: &[ #( #needs ),* ],
                citation: #citation,
                lean: #lean,
            }
        }
    }
    .into()
}

/// Is this the statement shape: `fn name()`, no arguments, no return?
fn takes_nothing_and_returns_nothing(function: &syn::ItemFn) -> bool {
    function.sig.inputs.is_empty()
        && matches!(function.sig.output, syn::ReturnType::Default)
        && function.sig.generics.params.is_empty()
}

/// Is this block a body that cannot fail?
///
/// The question is structural, not semantic: it asks whether the block **contains anything that could refuse**. A
/// call may assert, and a witness is exactly a call that either answers or panics; an `assert!` family macro may
/// assert; a loop or an `if` may contain either. What is inert is a block with no such statement -- empty, one
/// literal, `let _ = 1;`, an `assert!(true)`, a bare `return`, or a body behind a guard that is constant-false
/// (`if false`, `while false`, `for _ in 0..0`). `let _ = foo();` is **not** inert, because `foo` may assert, which
/// is exactly the shape a statement borrowing a claim's witness takes.
fn block_cannot_fail(block: &syn::Block) -> bool {
    !block_has_check(block)
}

/// Does any statement in this block contain a check, at any depth?
fn block_has_check(block: &syn::Block) -> bool {
    block.stmts.iter().any(statement_has_check)
}

/// One statement: a binding is checked through its initializer, a macro through [`macro_has_check`], an expression
/// through [`expression_has_check`], and an item (`type`/`use`) is not a check by itself.
fn statement_has_check(statement: &syn::Stmt) -> bool {
    match statement {
        syn::Stmt::Local(local) => local
            .init
            .as_ref()
            .is_some_and(|init| expression_has_check(&init.expr)),
        syn::Stmt::Expr(expression, _) => expression_has_check(expression),
        syn::Stmt::Macro(mac) => macro_has_check(&mac.mac),
        _ => false,
    }
}

/// The expression half: does this expression *contain* a call, a check macro, or a control-flow construct that holds
/// one? Comparisons and literals do not count -- a bare `1 + 1 == 3` is computed and discarded, so it checks nothing.
fn expression_has_check(expression: &syn::Expr) -> bool {
    match expression {
        // The call is the shape a statement borrows: a callee may assert, and a `const fn witness` is exactly a call
        // that either answers or panics.
        syn::Expr::Call(_) | syn::Expr::MethodCall(_) => true,
        syn::Expr::Macro(mac) => macro_has_check(&mac.mac),
        syn::Expr::If(choice) => {
            // `if false { assert!(...) }` never runs its branch, so the assertion inside it cannot fire.
            if is_literal_bool(&choice.cond, false) {
                false
            } else {
                expression_has_check(&choice.cond)
                    || block_has_check(&choice.then_branch)
                    || choice
                        .else_branch
                        .as_ref()
                        .is_some_and(|(_, otherwise)| expression_has_check(otherwise))
            }
        }
        syn::Expr::Match(choice) => {
            expression_has_check(&choice.expr)
                || choice
                    .arms
                    .iter()
                    .any(|arm| expression_has_check(&arm.body))
        }
        syn::Expr::While(loop_) => {
            // `while false { ... }` is the same dead body as `if false { ... }`.
            if is_literal_bool(&loop_.cond, false) {
                false
            } else {
                expression_has_check(&loop_.cond) || block_has_check(&loop_.body)
            }
        }
        syn::Expr::ForLoop(loop_) => {
            // `for _ in 0..0 { ... }` iterates zero times by construction.
            if is_empty_iteration(&loop_.expr) {
                false
            } else {
                expression_has_check(&loop_.expr) || block_has_check(&loop_.body)
            }
        }
        syn::Expr::Loop(loop_) => block_has_check(&loop_.body),
        syn::Expr::Block(block) => block_has_check(&block.block),
        syn::Expr::Unsafe(block) => block_has_check(&block.block),
        syn::Expr::Const(block) => block_has_check(&block.block),
        syn::Expr::Async(block) => block_has_check(&block.block),
        syn::Expr::TryBlock(block) => block_has_check(&block.block),
        syn::Expr::Paren(inner) => expression_has_check(&inner.expr),
        syn::Expr::Group(inner) => expression_has_check(&inner.expr),
        syn::Expr::Unary(inner) => expression_has_check(&inner.expr),
        syn::Expr::Binary(inner) => {
            expression_has_check(&inner.left) || expression_has_check(&inner.right)
        }
        syn::Expr::Cast(inner) => expression_has_check(&inner.expr),
        syn::Expr::Reference(inner) => expression_has_check(&inner.expr),
        syn::Expr::Field(inner) => expression_has_check(&inner.base),
        syn::Expr::Index(inner) => {
            expression_has_check(&inner.expr) || expression_has_check(&inner.index)
        }
        syn::Expr::Assign(inner) => {
            expression_has_check(&inner.left) || expression_has_check(&inner.right)
        }
        syn::Expr::Return(inner) => inner
            .expr
            .as_ref()
            .is_some_and(|value| expression_has_check(value)),
        syn::Expr::Break(inner) => inner
            .expr
            .as_ref()
            .is_some_and(|value| expression_has_check(value)),
        syn::Expr::Tuple(tuple) => tuple.elems.iter().any(expression_has_check),
        syn::Expr::Array(array) => array.elems.iter().any(expression_has_check),
        syn::Expr::Repeat(repeat) => expression_has_check(&repeat.expr),
        syn::Expr::Struct(structure) => structure
            .fields
            .iter()
            .any(|field| expression_has_check(&field.expr)),
        syn::Expr::Closure(closure) => expression_has_check(&closure.body),
        syn::Expr::Let(binding) => expression_has_check(&binding.expr),
        _ => false,
    }
}

/// A macro in a body is a check unless it is an `assert!` family call on a literal, which cannot fail.
///
/// Every other macro is assumed to be able to refuse: `parity_receipts!` in this crate expands to assertions, and a
/// structural read cannot see through it. The assert family is read because it is the one shape whose vacuous form
/// (`assert!(true)`) is common enough to be worth naming.
fn macro_has_check(mac: &syn::Macro) -> bool {
    let name = mac
        .path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_default();
    let comparison = matches!(
        name.as_str(),
        "assert_eq"
            | "assert_ne"
            | "debug_assert"
            | "debug_assert_eq"
            | "debug_assert_ne"
            | "assert"
    );
    if !comparison {
        return true;
    }
    let Ok(arguments) = mac.parse_body_with(
        syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
    ) else {
        // unreadable is not the same as vacuous
        return true;
    };
    let mut arguments = arguments.iter();
    let Some(first) = arguments.next() else {
        return true;
    };
    match name.as_str() {
        "assert" | "debug_assert" => !is_literal_bool(first, true),
        // `assert_eq!(1, 1)` compares one constant with itself -- but `assert_eq!(2 + 2, 4)` is arithmetic, so only
        // a raw literal on both sides is the vacuous form.
        _ => !(is_literal(first) && arguments.next().is_some_and(is_literal)),
    }
}

/// Is this expression the literal `wanted`?
fn is_literal_bool(expression: &syn::Expr, wanted: bool) -> bool {
    matches!(
        expression,
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Bool(syn::LitBool { value, .. }),
            ..
        }) if *value == wanted
    )
}

/// Does this `for` expression iterate zero times by construction?
///
/// Two shapes are cheap to read and unambiguous: an empty array literal, and an exclusive range whose two endpoints
/// are the same integer (`0..0`). `0..=0` runs once and is **not** empty.
fn is_empty_iteration(expression: &syn::Expr) -> bool {
    match unparenthesised(expression) {
        syn::Expr::Array(array) => array.elems.is_empty(),
        syn::Expr::Range(range) => {
            let (Some(start), Some(end)) = (&range.start, &range.end) else {
                return false;
            };
            matches!(range.limits, syn::RangeLimits::HalfOpen(_)) && same_integer(start, end)
        }
        _ => false,
    }
}

/// Are these two expressions the same integer literal, spelled the same way?
fn same_integer(left: &syn::Expr, right: &syn::Expr) -> bool {
    match (unparenthesised(left), unparenthesised(right)) {
        (
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(left),
                ..
            }),
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(right),
                ..
            }),
        ) => left.base10_digits() == right.base10_digits(),
        _ => false,
    }
}

/// The expression with redundant parentheses and invisible groups removed.
fn unparenthesised(expression: &syn::Expr) -> &syn::Expr {
    match expression {
        syn::Expr::Paren(inner) => unparenthesised(&inner.expr),
        syn::Expr::Group(inner) => unparenthesised(&inner.expr),
        other => other,
    }
}

/// Is this expression a literal, modulo parentheses and a sign?
fn is_literal(expression: &syn::Expr) -> bool {
    match expression {
        syn::Expr::Lit(_) => true,
        syn::Expr::Paren(inner) => is_literal(&inner.expr),
        syn::Expr::Group(inner) => is_literal(&inner.expr),
        syn::Expr::Unary(inner) => matches!(inner.op, syn::UnOp::Neg(_)) && is_literal(&inner.expr),
        _ => false,
    }
}

/// Is this the **claim** shape: `fn name(args) -> bool`, a sweep with damaged siblings?
///
/// The other `fn` with arguments is a **node** — shape in, shape out — and the return type is what tells them apart.
/// A node returns its own application (`ZetaAt`), a claim returns the verdict.
fn returns_a_verdict(function: &syn::ItemFn) -> bool {
    // a path named `bool`, not the string "bool": the token form would also have matched `fn bool()`, a type named
    // `bool` in some other namespace, and `&mut bool` written with spaces that `to_string` happened to normalise
    matches!(
        &function.sig.output,
        syn::ReturnType::Type(_, ty)
            if matches!(&**ty, syn::Type::Path(path) if path.path.is_ident("bool"))
    )
}

/// The `shader(..)` group: the facts a GLSL row needs that the body does not carry.
#[derive(darling::FromMeta)]
struct ShaderArgs {
    /// The registry row this body belongs to. Defaults to the item's own name, which is what a merged node wants.
    #[darling(default)]
    node: Option<String>,
    /// The approximation bound, when the body is the numeric definition rather than a restatement of one.
    #[darling(default)]
    error: Option<String>,
    /// The ceiling a `while` renders as, since GLSL ES 1.00 has no `while` and every `for` needs a constant bound.
    #[darling(default)]
    ceil: Option<u32>,
    /// Names of `#[glsl]` constants this body uses, which the call walk cannot see. `deps = "PI"`.
    #[darling(default, multiple)]
    deps: Vec<String>,
}

/// The arguments of `#[maph]`.
///
/// Parsed with `darling`'s `FromMeta`, which is the **attribute** entry point. `FromDeriveInput` would be
/// derive-only, and `#[maph]` has to sit on items that are not derives.
///
/// Unknown keys are an error on purpose: an argument that arrives before the stage that reads it should fail
/// loudly rather than be silently ignored.
#[derive(darling::FromMeta)]
struct MathArgs {
    /// A **plain function** gets a registry row and no shape of its own: `#[maph(plain = true)]` on an ordinary
    /// `const fn` puts it in the function graph, so calls to it are edges, without inventing an `At` type it does not
    /// return.
    #[darling(default)]
    plain: Option<bool>,
    /// A **conservation law** stated by this claim: `conserved(quantity = "...", over = "...", equals = "...")`.
    #[darling(default)]
    conserved: Option<ConservedArgs>,
    /// The sentence the claim says, for the generated tables.
    #[darling(default)]
    says: Option<String>,
    /// The claim's name, when it differs from the type's.
    #[darling(default)]
    name: Option<String>,
    /// Damaged siblings of a function-shaped claim, each of which should be caught.
    #[darling(default, multiple, rename = "fault")]
    faults: Vec<FaultArgs>,
    /// Declares the type as a **tool** rather than a claim.
    ///
    /// The presence of `tool(..)` switches the emission: a tool is a marker type, not a proposition, so it gets a
    /// registry entry instead of the four claim impls. One macro, two modes, decided by what the caller wrote.
    #[darling(default)]
    tool: Option<ToolArgs>,
    /// Declares the item as a **node kind** rather than a claim.
    ///
    /// On a function definition the parameters and the return **are** the sockets; on a unit struct the sockets are
    /// written out, for a kind with no body. The macro emits `ToNodeKind` and a compile-time check of the row, so a
    /// kind that produces nothing fails the build rather than a drag.
    #[darling(default)]
    node: Option<NodeArgs>,
    /// Emit this function's **shader rows** as well: `shader(node = "…", error = "…", ceil = 1024, deps = "PI")`.
    ///
    /// The same rendering `#[glsl]` does, from the same [`crate::glsl::fn_rows`], so a body that carries both does not
    /// get two implementations. `node` defaults to the function's own name -- the row already knows which item it
    /// belongs to -- and `domain` is gone: a numeric range is a **bound**, and Rust cannot put one on a value
    /// parameter, so a range that matters is pinned by a claim instead of claimed by a string.
    #[darling(default)]
    shader: Option<ShaderArgs>,
    /// Declares the type as a **forage rider** rather than a claim.
    ///
    /// The axis is read from the marker's const parameters, not from this attribute:
    /// `struct Nv0073<const LO: u32 = 0x730000, const HI: u32 = 0x7317ff, const BUDGET: u64 = 4096, const STRIDE: u32 = 32>;`
    /// emits `impl Probe` and one `ProbeSpec` row so `maph forage nv0073` can construct and run it.
    #[darling(default)]
    probe: darling::util::Flag,
    /// The claim's **Lean statement**, and the proof term that discharges it.
    #[darling(default)]
    lean: Option<LeanArgs>,
    /// The source this claim rests on, when it has one.
    #[darling(default)]
    cite: Option<CiteArgs>,
    /// Evaluate the claim **while the crate compiles**, so a false claim fails the build rather than a test.
    ///
    /// Only possible for a claim with no generic parameters: `X::witness()` needs a concrete `X`. A generic claim is
    /// evaluated wherever it is instantiated, which is what the `const` items in its doctests do.
    ///
    /// **The struct form only.** A `#[maph] fn` statement emits `const _: () = name();` under every body without asking,
    /// so this flag is a no-op there and is deleted as each claim moves (`docs/style.md`, "the retired form"). A
    /// generic claim carrying it is an error, not a silent no-op: there is no `X` for the `const` item to name.
    ///
    /// Why the default is not `true`: the check needs a `const fn witness`, and four claims evaluate runtime
    /// arithmetic (a convolution in `lseries`, a matrix product in `su3`). Refusing them would be an unrelated edit
    /// to a claim's arithmetic, so the flag stays the author's statement and `maph claims` reports the population
    /// it covers.
    #[darling(default)]
    const_check: bool,
    /// This is **vocabulary**, not a claim: it has operations and a name but no `witness()` to check.
    ///
    /// A registered type with no witness looks exactly like a checked claim in the registry, and that is a lie of
    /// presentation. Marking it a model makes `maph claims` able to count the difference.
    #[darling(default)]
    model: bool,
    /// This trait is a **marker**: it names a property and carries no associated item, so its impls are the arithmetic.
    ///
    /// Required on a bodiless trait and refused on one with items, because the two are different objects and the crate's
    /// rule is that a check which cannot fail is decoration. A marker bound is still worth having — `where
    /// GammaAtWhole<N>: WholeGammaAt` is `E0277` when the impl is missing, which no string can give you — but it must
    /// say out loud that the proof is in the impl.
    #[darling(default)]
    marker: bool,
    /// What the claim is about, as a **marker type** (`subject = Physics`).
    ///
    /// A type rather than a string, so a wrong subject is a compile error and `Metadata<Domain = Physics>` is a bound
    /// somebody can actually write. The default is the module's subject, supplied by the report; the mark is for the
    /// claims that disagree with their neighbours.
    #[darling(default)]
    subject: Option<syn::Path>,
    /// An implemented product that the crate deliberately does **not** name.
    ///
    /// A refusal is a judgement, but it belongs on the impl it is about rather than in a table elsewhere: the product
    /// exists, the crate declines to give it a second name, and one attribute says both.
    #[darling(default)]
    refused: bool,
    // --- the function node's arguments, folded in from the retired `#[maph]` ---
    //
    // One attribute, and the **item's shape** decides which half of these it may use: a `fn` with arguments and a
    // return is a node and reads all five, a struct is a claim and reads none of them. `tex` on a struct is an error,
    // not a field nobody reads.
    /// The function as LaTeX. Defaults to `\operatorname{name}(args)`.
    #[darling(default)]
    tex: Option<String>,
    /// The function as Typst. Defaults to `op("name")(args)`.
    #[darling(default)]
    typst: Option<String>,
    /// The equation that defines it, as LaTeX. Empty means the node prints as its application.
    #[darling(default)]
    definition: Option<String>,
    /// The same equation as Typst.
    #[darling(default)]
    definition_typst: Option<String>,
    /// The rules that define a function node.
    #[darling(default, multiple, rename = "rule")]
    rules: Vec<RuleArgs>,
}

impl MathArgs {
    /// Did the caller write an argument only a **node** understands?
    ///
    /// The shape of the item decides most of the dispatch, but these five are unambiguous: a claim has no rendering
    /// and no rules, so seeing one is the author telling us which reading they meant.
    fn declares_a_node(&self) -> bool {
        self.tex.is_some()
            || self.typst.is_some()
            || self.definition.is_some()
            || self.definition_typst.is_some()
            || !self.rules.is_empty()
    }

    /// And the reverse, so a struct carrying `tex` is refused rather than silently ignored.
    fn node_arguments(&self) -> Option<&'static str> {
        if self.tex.is_some() {
            Some("tex")
        } else if self.typst.is_some() {
            Some("typst")
        } else if self.definition.is_some() {
            Some("definition")
        } else if self.definition_typst.is_some() {
            Some("definition_typst")
        } else if !self.rules.is_empty() {
            Some("rule")
        } else {
            None
        }
    }
}

/// A `cite(authors = "...", year = "...", title = "...", venue = "...")` declaration.
#[derive(darling::FromMeta)]
struct CiteArgs {
    authors: String,
    year: String,
    title: String,
    #[darling(default)]
    venue: Option<String>,
}

/// A `node(kind = "…", …)` declaration: a node kind's **protocol** row and the target that spells it.
///
/// Two shapes, and the definition is the better one:
///
/// ```text
/// #[maph(node(kind = "add", sockets = "A; B; Value", blender = "ShaderNodeMath"))]
/// pub fn add(a: f32, b: f32) -> f32 { a + b }        // types derived from the signature
///
/// #[maph(node(kind = "differentiate", inputs = "Value:Float", outputs = "Value:Float",
///             blender = "FunctionNodeDifferentiate"))]
/// pub struct Differentiate;                          // no body exists, so the row is written out
/// ```
///
/// Either way the attribute emits `ToNodeKind`, the row, and the compile-time check, and nothing that claims
/// anything.
#[derive(darling::FromMeta)]
struct NodeArgs {
    /// The protocol name a graph stores.
    kind: String,
    /// The sockets a drop can land on: `Name:Connector`, separated by `;` — the same shape `tool(needs = "a;b")`
    /// uses, because an attribute is meta and not a Rust expression. **The struct form only**: a definition derives
    /// its types from the signature.
    #[darling(default)]
    inputs: Option<String>,
    /// The sockets a drag can leave from, `Name:Connector` separated by `;`. The struct form only.
    #[darling(default)]
    outputs: Option<String>,
    /// The target's socket **names**, in order — inputs first, the output last. **The definition form only**: the
    /// types come from the signature, and a name is the one thing a body cannot say (`a + b` does not know that
    /// Blender's math node calls its sockets `A`, `B` and `Value`).
    #[darling(default)]
    sockets: Option<String>,
    /// The native Blender idname, when the target is a node.
    #[darling(default)]
    blender: Option<String>,
    /// The Blender node group this crate builds, when the target is a group rather than a node.
    #[darling(default)]
    blender_group: Option<String>,
}

/// A `lean(prop = "...", by = "...", body = "...")` declaration: a proposition in Lean syntax, the tactic that
/// closes it, and — when the proposition names a function the crate defines — the Lean `def` itself.
///
/// `body` is not the `definition` slot: that one holds the TeX a page prints, and 34 nodes use it. A statement about
/// a computation needs the computation *in the file the kernel reads*, which is this.
#[derive(darling::FromMeta)]
struct LeanArgs {
    prop: String,
    by: String,
    #[darling(default)]
    body: String,
}

/// A `conserved(quantity = "...", over = "...", equals = "...")` declaration.
#[derive(darling::FromMeta)]
struct ConservedArgs {
    quantity: String,
    over: String,
    equals: String,
}

/// A `tool(name = "...", have = "...", needs = [..])` declaration.
#[derive(darling::FromMeta)]
struct ToolArgs {
    name: String,
    have: String,
    /// `needs = ["a", "b"]`. Darling has no `FromMeta` for a `Vec`, so the list is read as a single string and
    /// split here -- one place, and it refuses a name containing the separator rather than guessing.
    #[darling(default)]
    needs: Option<String>,
    /// This tool has **no name yet**: the result it needs is not known, only that it is needed.
    ///
    /// "Theorems A and B" is not a title, it is a placeholder for a result nobody has named. Saying so is
    /// information: the map is then reporting that the mathematics is missing, not that the work is unstarted.
    #[darling(default)]
    unnamed: bool,
}
/// One `fault("label", path)` entry: a sibling that should fail where the statement holds.
///
/// Parsed by hand rather than derived, because the form is **positional** -- a label then a path -- and `darling`'s
/// derive reads named fields. Both halves are held as text: the label as written, and the path as its token
/// spelling, which is parsed once where the token stream is built. Making `syn::Path` a `darling` type for one
/// position would be a dependency the rest of this file does not need.
struct FaultArgs {
    label: String,
    path: String,
}

impl darling::FromMeta for FaultArgs {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        let [label, path] = items else {
            return Err(darling::Error::custom(
                "a fault takes exactly two arguments: a label and a path",
            ));
        };
        let label = match label {
            darling::ast::NestedMeta::Lit(syn::Lit::Str(text)) => text.value(),
            other => {
                return Err(darling::Error::custom(
                    "the first argument of a fault is its label, as a string",
                )
                .with_span(other));
            }
        };
        let path = match path {
            darling::ast::NestedMeta::Meta(syn::Meta::Path(path)) => quote!(#path).to_string(),
            other => {
                return Err(darling::Error::custom(
                    "the second argument of a fault is the sibling's path",
                )
                .with_span(other));
            }
        };
        Ok(Self { label, path })
    }
}

/// One attribute, on every top-level item kind: the claim plumbing, and the records the tables read.
///
/// ```ignore
/// #[maph(says = "the lift doubles then stops")]
/// pub struct TheLiftDoublesThenStops;
/// ```
///
/// A claim is a **type**, and the type system needs four impls before it counts as one: `Copy`, `Clone`, the
/// private `Sealed` marker, and `Claim` itself. Those four are the same for all 155 claims in this crate, so they
/// are the macro's job rather than a reader's.
///
/// The item kinds are dispatched rather than assumed, because the crate writes claims four ways: as a `struct`,
/// as an `enum` with carriers, as an `impl` block holding the `witness`, and as a plain `fn`.
/// What a doc comment carries: the sentence, the citation, and the names it points at.
///
/// The doc comment is the one place a field's *meaning* is written, so the registry reads it instead of asking for
/// the same thing twice. Three things come out, and they are deliberately different kinds of fact:
///
/// - `says` -- the first sentence, in the author's words. Prose, for a human.
/// - `source` -- whatever follows a `# Source` heading. The citation, which has no other home in a Rust file.
/// - `links` -- the `[`Target`]` intra-doc links, which are the prose's own edges. `rustdoc` can resolve them, so a
///   link that names nothing is a lint failure rather than a dead anchor.
struct Doc {
    says: String,
    source: String,
    links: Vec<String>,
}

/// Read one doc comment into [`Doc`].
fn doc_of(attrs: &[syn::Attribute]) -> Doc {
    let mut lines: Vec<String> = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        let syn::Meta::NameValue(pair) = &attr.meta else {
            continue;
        };
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = &pair.value
        else {
            continue;
        };
        lines.push(text.value().trim().to_string());
    }

    // The paragraph the sentence comes from: skip headings and fences, stop at the first blank line after prose.
    let mut paragraph: Vec<&str> = Vec::new();
    for line in &lines {
        if line.starts_with('#') || line.starts_with("```") {
            continue;
        }
        if line.is_empty() {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        paragraph.push(line);
    }
    let joined = paragraph.join(" ");

    // The links: `[`Target`]` in the prose, the only cross-reference syntax rustdoc resolves and therefore the only
    // one whose target can be checked. Recording the span as well, because the brackets are the *edge* and not the
    // prose -- `[`Ratio`]` should read as "Ratio" once the edge has somewhere else to live.
    let mut links: Vec<String> = Vec::new();
    let mut bracket_spans: Vec<(usize, usize)> = Vec::new();
    let bytes = joined.as_bytes();
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        if bytes[cursor] != b'[' {
            cursor += 1;
            continue;
        }
        let Some(offset) = joined[cursor..].find(']') else {
            break;
        };
        let close = cursor + offset;
        let inside = joined[cursor + 1..close].trim();
        if let Some(target) = inside
            .strip_prefix('`')
            .and_then(|text| text.strip_suffix('`'))
        {
            // `crate::a::Name` and `Name` both name a type; the registry speaks in bare names.
            let bare = target.rsplit("::").next().unwrap_or(target).trim();
            if !bare.is_empty() && !links.iter().any(|existing| existing == bare) {
                links.push(bare.to_string());
            }
            bracket_spans.push((cursor, close));
        }
        cursor = close + 1;
    }

    // One sentence, not the whole paragraph: the first `. ` ends it and the rest is the author's argument.
    let sentence = match joined.find(". ") {
        Some(end) => &joined[..=end],
        None => &joined[..],
    };
    let unwrapped: String = {
        let mut out = String::with_capacity(sentence.len());
        let mut index = 0usize;
        while index < sentence.len() {
            match bracket_spans.iter().find(|(open, _)| *open == index) {
                // only links we parsed are unwrapped, so a `[0, 1]` in prose survives. The *text* stays; the
                // brackets go, because the target now lives in `links`.
                Some((_, close)) => {
                    out.push_str(&sentence[index + 1..*close].replace('`', ""));
                    index = close + 1;
                }
                None => {
                    let ch = sentence[index..].chars().next().unwrap();
                    out.push(ch);
                    index += ch.len_utf8();
                }
            }
        }
        out
    };
    let says = unwrapped
        .replace("**", "")
        .replace('`', "")
        .trim()
        .to_string();

    // The citation: the body of a `# Source` section, which is where a Rust file has to put one.
    let mut source = String::new();
    let mut inside = false;
    for line in &lines {
        if line.starts_with('#') {
            inside = line
                .trim_start_matches('#')
                .trim()
                .eq_ignore_ascii_case("source");
            continue;
        }
        if inside && !line.is_empty() {
            if !source.is_empty() {
                source.push(' ');
            }
            source.push_str(line);
        }
    }

    Doc {
        says,
        source,
        links,
    }
}

/// The claim's sentence: the first line of its doc comment.
///
/// Every claim in the crate already says what it is in the first line of its doc comment, and the registry was
/// reporting **0 with a sentence** -- because `says` was optional and nobody typed the sentence a second time. The
/// sentence is authored once; the attribute's job is to carry it across, not to ask for it again.
///
/// A heading (`# Why`) and a code fence are skipped, so a claim whose doc opens with a section still gets its
/// summary line rather than `#`.
fn sentence_of(attrs: &[syn::Attribute]) -> Option<String> {
    let mut paragraph: Vec<String> = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        let syn::Meta::NameValue(pair) = &attr.meta else {
            continue;
        };
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = &pair.value
        else {
            continue;
        };
        let line = text.value();
        let line = line.trim();
        // A heading or a fence means this doc opened with structure rather than a sentence; skip to the prose.
        if line.starts_with('#') || line.starts_with("```") {
            continue;
        }
        if line.is_empty() {
            // The first paragraph is over. Anything after it is the long version, which stays in the doc comment.
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        paragraph.push(line.to_string());
    }
    if paragraph.is_empty() {
        return None;
    }

    let joined = paragraph.join(" ");
    // One sentence, not the whole paragraph: the first `. ` ends it, and the rest is the author's argument.
    let sentence = match joined.find(". ") {
        Some(end) => &joined[..=end],
        None => &joined[..],
    };
    // Markup is for a doc comment; a table cell wants the words.
    let plain = sentence.replace("**", "").replace('`', "");
    Some(plain.trim().to_string())
}

/// A node kind: the protocol row, emitted from the declaration, and the compile-time check that reads it.
///
/// The row is the whole of the protocol — a name, the sockets a drop lands on, the sockets a drag leaves from — and
/// `blender`/`blender_group` is the target column, the same shape `OpSpec` carries. The `const _` under the impl is
/// what makes a kind with an empty side fail the build: a card with nothing to drag from is not a kind.
fn node_kind(item: syn::ItemStruct, args: &NodeArgs) -> proc_macro2::TokenStream {
    if args.sockets.is_some() {
        return syn::Error::new_spanned(
            &item,
            "`sockets` belongs on a **definition**, which derives the types from its signature. A struct has no \
             signature, so write `inputs = \"A:Float; B:Float\"` and `outputs = \"Value:Float\"`",
        )
        .to_compile_error()
        .into();
    }
    let name = &item.ident;
    let span = name.span();
    let kind = &args.kind;
    let inputs = match node_sockets(args.inputs.as_deref(), span, "input") {
        Ok(sockets) => sockets,
        Err(error) => return error.to_compile_error().into(),
    };
    let outputs = match node_sockets(args.outputs.as_deref(), span, "output") {
        Ok(sockets) => sockets,
        Err(error) => return error.to_compile_error().into(),
    };
    let blender = match blender_target(args) {
        Ok(blender) => blender,
        Err(error) => return error.to_compile_error().into(),
    };
    quote! {
        #item

        impl ::maph::nodegraph::ToNodeKind for #name {
            const KIND: ::maph::nodegraph::NodeKind = ::maph::nodegraph::NodeKind {
                name: #kind,
                inputs: &[ #( #inputs ),* ],
                outputs: &[ #( #outputs ),* ],
                blender: #blender,
            };
        }

        // The row is checked while the crate compiles: an empty side has nothing to drag from or drop on.
        const _: () = ::maph::nodegraph::check_kind(
            <#name as ::maph::nodegraph::ToNodeKind>::KIND
        );
    }
    .into()
}

/// A node kind **derived from a definition**: the parameters are the input sockets, the return is the output, and
/// `sockets` supplies the target's names in order.
///
/// This is the form the crate's other rows already use. `#[glsl]`/`#[wgsl]` read a body and derive the function
/// rows, and `signature_row` derives a shader's ports from its parameters; a node kind is the same reading one level
/// up. `fn add(a: f32, b: f32) -> f32` **is** "two floats in, one out", so the only thing left to write down is the
/// target's spelling and its socket names — which no body can say.
fn node_definition(function: syn::ItemFn, args: &NodeArgs) -> proc_macro2::TokenStream {
    if args.inputs.is_some() || args.outputs.is_some() {
        return syn::Error::new_spanned(
            &function,
            "a definition derives its socket **types** from the signature: write `sockets = \"A; B; Value\"` for \
             the target's names instead of `inputs`/`outputs`",
        )
        .to_compile_error()
        .into();
    }
    let name = &function.sig.ident;
    let span = name.span();
    let kind = &args.kind;
    let names: Vec<&str> = args
        .sockets
        .as_deref()
        .map(|list| {
            list.split(';')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let mut connectors = Vec::new();
    let mut parameters = Vec::new();
    for argument in &function.sig.inputs {
        let syn::FnArg::Typed(argument) = argument else {
            return syn::Error::new_spanned(
                &function,
                "a node kind's definition takes plain parameters: there is no `self` to name a socket after",
            )
            .to_compile_error()
            .into();
        };
        let syn::Pat::Ident(pattern) = &*argument.pat else {
            return syn::Error::new_spanned(
                &argument.pat,
                "a node kind's definition names its parameters, because each name is a socket's default name",
            )
            .to_compile_error()
            .into();
        };
        let Some(connector) = connector_of(&argument.ty) else {
            return connector_error(&argument.ty);
        };
        parameters.push(pattern.ident.to_string());
        connectors.push(connector);
    }
    let output = match &function.sig.output {
        syn::ReturnType::Type(_, ty) => match connector_of(ty) {
            Some(connector) => connector,
            None => return connector_error(ty),
        },
        syn::ReturnType::Default => {
            return syn::Error::new_spanned(
                &function,
                "a node kind's definition returns the value its output socket carries, so it cannot return `()`",
            )
            .to_compile_error()
            .into();
        }
    };
    if !names.is_empty() && names.len() != connectors.len() + 1 {
        return syn::Error::new_spanned(
            &function,
            format!(
                "`sockets` names {} sockets, but the definition has {} input(s) and one output",
                names.len(),
                connectors.len()
            ),
        )
        .to_compile_error()
        .into();
    }
    let socket = |index: usize, fallback: &str, connector: &proc_macro2::TokenStream| {
        let spelled = names.get(index).copied().unwrap_or(fallback);
        let spelled = syn::LitStr::new(spelled, span);
        quote!(::maph::nodegraph::Socket::new(#spelled, #connector))
    };
    let inputs: Vec<proc_macro2::TokenStream> = connectors
        .iter()
        .enumerate()
        .map(|(index, connector)| socket(index, &parameters[index], connector))
        .collect();
    let output = socket(connectors.len(), "Value", &output);
    let blender = match blender_target(args) {
        Ok(blender) => blender,
        Err(error) => return error.to_compile_error().into(),
    };
    let marker = syn::Ident::new(&pascal_case(&name.to_string()), span);
    quote! {
        #function

        /// The kind marker, named after the definition it was derived from.
        #[allow(dead_code)]
        pub struct #marker;

        impl ::maph::nodegraph::ToNodeKind for #marker {
            const KIND: ::maph::nodegraph::NodeKind = ::maph::nodegraph::NodeKind {
                name: #kind,
                inputs: &[ #( #inputs ),* ],
                outputs: &[ #output ],
                blender: #blender,
            };
        }

        const _: () = ::maph::nodegraph::check_kind(
            <#marker as ::maph::nodegraph::ToNodeKind>::KIND
        );
    }
    .into()
}

/// The target column: a native idname or a group, and never both.
fn blender_target(args: &NodeArgs) -> Result<proc_macro2::TokenStream, syn::Error> {
    Ok(match (&args.blender, &args.blender_group) {
        (Some(idname), None) => {
            quote!(::core::option::Option::Some(::maph::ir::BlenderNode::Native(#idname)))
        }
        (None, Some(group)) => {
            quote!(::core::option::Option::Some(::maph::ir::BlenderNode::Group(#group)))
        }
        (None, None) => quote!(::core::option::Option::None),
        (Some(_), Some(_)) => {
            return Err(syn::Error::new(
                proc_macro2::Span::call_site(),
                "a kind has one Blender target: write `blender` or `blender_group`, not both",
            ));
        }
    })
}

/// The connector a Rust shape carries, when this crate can name it.
fn connector_of(ty: &syn::Type) -> Option<proc_macro2::TokenStream> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    let name = path.path.segments.last()?.ident.to_string();
    Some(match name.as_str() {
        "f32" | "f64" => quote!(::maph::nodegraph::Connector::Float),
        "i32" | "i64" | "u32" | "usize" => quote!(::maph::nodegraph::Connector::Int),
        "V2" | "V3" | "V4" => quote!(::maph::nodegraph::Connector::Vector),
        _ => return None,
    })
}

/// A shape outside the connector set is refused with the set named, rather than defaulted to a number.
fn connector_error(ty: &syn::Type) -> proc_macro2::TokenStream {
    syn::Error::new_spanned(
        ty,
        "this shape is not a connector: the closed set is `f32`/`f64` (Float), `i32`/`i64`/`u32`/`usize` (Int) and \
         `V2`/`V3`/`V4` (Vector)",
    )
    .to_compile_error()
}

/// `"A:Float"` becomes `Socket::new("A", Connector::Float)`, or an error naming the vocabulary.
fn node_sockets(
    list: Option<&str>,
    span: proc_macro2::Span,
    side: &str,
) -> Result<Vec<proc_macro2::TokenStream>, syn::Error> {
    let mut sockets = Vec::new();
    for entry in list.unwrap_or_default().split(';') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((socket, family)) = entry.split_once(':') else {
            return Err(syn::Error::new(
                span,
                format!(
                    "`{entry}` is not a {side} socket: write `Name:Connector`, as in `Value:Float`"
                ),
            ));
        };
        let connector = match family.trim() {
            "Float" => quote!(::maph::nodegraph::Connector::Float),
            "Int" => quote!(::maph::nodegraph::Connector::Int),
            "Vector" => quote!(::maph::nodegraph::Connector::Vector),
            "Geometry" => quote!(::maph::nodegraph::Connector::Geometry),
            "Closure" => quote!(::maph::nodegraph::Connector::Closure),
            "Bundle" => quote!(::maph::nodegraph::Connector::Bundle),
            other => {
                return Err(syn::Error::new(
                    span,
                    format!(
                        "`{other}` is not a connector: the closed set is Float, Int, Vector, Geometry, Closure, \
                         Bundle"
                    ),
                ));
            }
        };
        let socket = socket.trim();
        sockets.push(quote!(::maph::nodegraph::Socket::new(
            #socket, #connector
        )));
    }
    Ok(sockets)
}

/// A forage rider: a unit marker whose const parameters are the axis.
///
/// The four names are the contract, and the compiler checks them: `LO`, `HI`, `BUDGET`,
/// `STRIDE`. Keeping them const parameters rather than attribute arguments means the
/// values are part of the type, printable by `maph function`, and one row can be
/// registered without a second transcription.
fn probe_marker(item: syn::ItemStruct) -> TokenStream {
    let name = &item.ident;
    if !matches!(item.fields, syn::Fields::Unit) {
        return syn::Error::new_spanned(
            &item.fields,
            "a probe marker is a unit struct: its axis is its const parameters, not its fields",
        )
        .to_compile_error()
        .into();
    }

    let mut lo = None;
    let mut hi = None;
    let mut budget = None;
    let mut stride = None;
    for param in &item.generics.params {
        let syn::GenericParam::Const(konst) = param else {
            continue;
        };
        match konst.ident.to_string().as_str() {
            "LO" => lo = konst.default.clone().map(|(_, value)| value),
            "HI" => hi = konst.default.clone().map(|(_, value)| value),
            "BUDGET" => budget = konst.default.clone().map(|(_, value)| value),
            "STRIDE" => stride = konst.default.clone().map(|(_, value)| value),
            _ => {}
        }
    }
    let (Some(lo), Some(hi), Some(budget), Some(stride)) = (lo, hi, budget, stride) else {
        return syn::Error::new_spanned(
            &item.generics,
            "a probe needs `const LO: u32`, `const HI: u32`, `const BUDGET: u64` and \
             `const STRIDE: u32`, each with a default so the registry can construct it",
        )
        .to_compile_error()
        .into();
    };

    let mut generics = item.generics.clone();
    let (_, ty_generics, _) = item.generics.split_for_impl();
    generics
        .make_where_clause()
        .predicates
        .push(parse_quote!(#name #ty_generics: ::maph::structure::forage::Oracle));
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let lo_ident = syn::Ident::new("LO", name.span());
    let hi_ident = syn::Ident::new("HI", name.span());
    let budget_ident = syn::Ident::new("BUDGET", name.span());
    let stride_ident = syn::Ident::new("STRIDE", name.span());

    quote! {
        #item

        impl #impl_generics ::maph::structure::forage::Probe for #name #ty_generics #where_clause {
            const NAME: &'static str = ::core::stringify!(#name);
            const AXIS: ::maph::structure::forage::Axis = ::maph::structure::forage::Axis {
                lo: #lo_ident,
                hi: #hi_ident,
                budget: #budget_ident,
                stride: #stride_ident,
            };

            const CHECK: () = {
                assert!(#lo_ident <= #hi_ident, "a probe axis ends before it starts");
                assert!(#budget_ident > 0, "a probe needs at least one probe");
                assert!(#stride_ident > 0, "a probe stride must be positive");
            };
        }

        #[cfg(feature = "registry")]
        ::maph::registry::inventory::submit! {
            ::maph::structure::forage::ProbeSpec {
                name: ::core::stringify!(#name),
                make: || {
                    <#name<#lo, #hi, #budget, #stride> as ::maph::structure::forage::Probe>::CHECK;
                    ::std::boxed::Box::new(#name::<#lo, #hi, #budget, #stride>)
                },
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn maph(attributes: TokenStream, item: TokenStream) -> TokenStream {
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

    if args.probe.is_present() {
        return match parsed {
            syn::Item::Struct(item) => probe_marker(item),
            other => syn::Error::new_spanned(
                other,
                "`probe` belongs on a unit struct whose const parameters are LO, HI, BUDGET, STRIDE",
            )
            .to_compile_error()
            .into(),
        };
    }

    if let Some(node) = &args.node {
        return match parsed {
            syn::Item::Struct(item) if matches!(item.fields, syn::Fields::Unit) => {
                node_kind(item, node).into()
            }
            // A **definition** is the better form: the parameters are the input sockets and the return is the
            // output, so only the target's names have to be written down.
            syn::Item::Fn(function) => node_definition(function, node).into(),
            other => syn::Error::new_spanned(
                other,
                "`node` belongs on a unit struct — `pub struct Add;` — or on a function definition, whose \
                 parameters and return are the sockets. A definition is preferred: `pub fn add(a: f32, b: f32) -> \
                 f32 { a + b }`",
            )
            .to_compile_error()
            .into(),
        };
    }

    let (name, generics, attrs) = match &parsed {
        syn::Item::Struct(item) => (
            item.ident.clone(),
            item.generics.clone(),
            item.attrs.clone(),
        ),
        syn::Item::Enum(item) => (
            item.ident.clone(),
            item.generics.clone(),
            item.attrs.clone(),
        ),
        syn::Item::Fn(function) if takes_nothing_and_returns_nothing(function) => {
            return statement_test(&args, function.clone()).into();
        }
        // `plain` wins over the verdict reading: a bool-returning helper is a function in the graph, not a claim with
        // a fuzzer target. Without this arm `plain = true` on `fn is_prime(..) -> bool` was silently ignored, and the
        // predicate registered as a verdict with an empty fault list.
        syn::Item::Fn(function) if args.plain.is_some_and(|plain| plain) => {
            return plain_function(&args, function.clone());
        }
        // Two shapes take arguments, and the **return type** is the discriminator: a verdict is a claim, its own
        // application is a node. Naming a rendering or a rule forces the node reading, so a mistyped `-> bool` on a
        // function with `tex` is an error instead of a claim that silently drops its LaTeX.
        syn::Item::Fn(function) if returns_a_verdict(function) && !args.declares_a_node() => {
            return function_claim(&args, function.clone());
        }
        syn::Item::Fn(function) => {
            return function_node(&args, function.clone());
        }
        syn::Item::Impl(item_impl) => return product_edge(&args, item_impl.clone()),
        syn::Item::Trait(item_trait) => return trait_law(&args, item_trait.clone()).into(),
        syn::Item::Mod(_) | syn::Item::Type(_) => {
            // staged: the witness half, the function form, the module records and the alias each land later
            return syn::Error::new_spanned(
                parsed,
                "`#[maph]` on this item kind is not wired yet: use it on a struct or an enum",
            )
            .to_compile_error()
            .into();
        }
        other => {
            return syn::Error::new_spanned(
                other,
                "`#[maph]` belongs on a claim: a struct, an enum, an impl, a fn, a module or an alias",
            )
            .to_compile_error()
            .into();
        }
    };

    // The name the tables print. `stringify!` rather than the type itself, because a claim generic over a
    // lifetime or a constant has no single instantiation to name -- and the record has to exist once, not once
    // per instantiation.
    // A tool is a marker type: the registry entry is the whole of it, and no claim impls are emitted. Registering a
    // tool as a claim would inflate the claim count with things that are not propositions.
    if let Some(tool) = &args.tool {
        let name = &tool.name;
        let have = &tool.have;
        let needs: Vec<String> = match &tool.needs {
            Some(list) => list
                .split(';')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string)
                .collect(),
            None => Vec::new(),
        };
        let needs: Vec<&String> = needs.iter().collect();
        let unnamed = tool.unnamed;
        let citation = match &args.cite {
            Some(cite) => {
                let (authors, year, title) = (&cite.authors, &cite.year, &cite.title);
                let venue = cite.venue.clone().unwrap_or_default();
                quote!(::core::option::Option::Some(
                    &::maph::citation::Citation::new(#authors, #year, #title, #venue)
                ))
            }
            None => quote!(::core::option::Option::None),
        };
        return quote! {
            #parsed

            ::maph::__tool_spec!(#name, #have, &[ #( #needs ),* ], #unnamed, #citation);
        }
        .into();
    }

    // A claim has no rendering and no rules: those describe a **function node**, which has a signature to render and
    // rules to be defined by. Seeing one here is the author having written the wrong shape, so it is an error rather
    // than an argument this path quietly ignores.
    if let Some(argument) = args.node_arguments() {
        return syn::Error::new_spanned(
            &parsed,
            format!(
                "`{argument}` belongs on a function node, not on a claim: a claim has no signature to render and no \
                 rules to be defined by. Write `const fn {}(args) -> <Node>At` instead, or drop the argument.",
                "the_name"
            ),
        )
        .to_compile_error()
        .into();
    }

    let claimed = match &args.name {
        Some(name) => quote!(#name),
        None => quote!(::core::stringify!(#name)),
    };
    let says = match (&args.says, sentence_of(&attrs)) {
        (Some(says), _) => quote!(::core::option::Option::Some(#says)),
        (None, Some(sentence)) => quote!(::core::option::Option::Some(#sentence)),
        (None, None) => quote!(::core::option::Option::None),
    };
    let lean = match &args.lean {
        Some(lean) => {
            let prop = &lean.prop;
            let by = &lean.by;
            let body = &lean.body;
            quote!(::core::option::Option::Some((#prop, #by, #body)))
        }
        None => quote!(::core::option::Option::None),
    };
    let citation = match &args.cite {
        Some(cite) => {
            let (authors, year, title) = (&cite.authors, &cite.year, &cite.title);
            let venue = cite.venue.clone().unwrap_or_default();
            quote!(::core::option::Option::Some(
                &::maph::citation::Citation::new(#authors, #year, #title, #venue)
            ))
        }
        None => quote!(::core::option::Option::None),
    };
    let subject = match &args.subject {
        Some(marker) => quote!(::core::option::Option::Some(
            <#marker as ::maph::subject::Subject>::NAME
        )),
        None => quote!(::core::option::Option::None),
    };
    let is_claim = !args.model;
    // A conservation law files a ConservedSpec beside the claim. The strings are the author's, verbatim;
    // what they equal is checked by the witness, not here -- this records the SHAPE so a host can wire it.
    let conserved = match &args.conserved {
        Some(law) => {
            let quantity = &law.quantity;
            let over = &law.over;
            let equals = &law.equals;
            quote! {
                ::maph::__conserved_spec!(#claimed, #quantity, #over, #equals);
            }
        }
        None => quote!(),
    };
    // A const item is evaluated at compile time, so a claim that is false with no generics to instantiate fails the
    // build instead of a test run. This is the difference between "it compiled" and "it was checked".
    //
    // `const_check` stays opt-in because the check is only *possible* for a `const fn witness`: four claims evaluate
    // runtime arithmetic (`lseries` walks a convolution, `su3` multiplies matrices) and cannot be evaluated in a
    // `const` item, so flipping the default on would refuse them. The registry reports the population instead; see
    // `maph claims`.
    if args.const_check && !generics.params.is_empty() {
        return syn::Error::new_spanned(
            &generics,
            "`const_check` needs a claim with no generic parameters: `X::witness()` is the only call a `const` item \
             can make, and a generic claim has no single `X` to name. Instantiate it in a doctest's `const` item \
             instead; that is where a generic claim is checked.",
        )
        .to_compile_error()
        .into();
    }
    let evaluated = if args.const_check {
        quote! {
            // The claim, evaluated while this crate compiles: if `witness` panics, the build fails here.
            const _: () = {
                let _ = <#name>::witness();
            };
        }
    } else {
        quote!()
    };
    // A claim that needs no parameters can be **called** from the registry, so the test harness is generated rather
    // than enumerated: the proofs are the tests. A generic claim cannot be, because a call needs a concrete parameter
    // and only its author knows which one.
    let evaluate = if is_claim && generics.params.is_empty() {
        quote!(::core::option::Option::Some(
            (|| {
                let _ = <#name>::witness();
            }) as fn()
        ))
    } else {
        quote!(::core::option::Option::None)
    };
    // A claim declares no premise list. A premise is a **call** in the body — a `#[maph] fn` whose body names the
    // claim it rests on — or a **`where` bound** on a law trait, both of which the compiler refuses to skip. A string
    // here used to make `maph deps` draw an edge nothing checked, which is the one thing this field must not do.
    let needs: Vec<String> = Vec::new();
    let needs: Vec<&String> = needs.iter().collect();
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    quote! {
        #parsed

        #evaluated

        // The four impls that make a type a claim. They are identical for every claim in the crate, which is
        // why a reader should not be writing them.
        impl #impl_generics ::core::marker::Copy for #name #ty_generics #where_clause {}
        impl #impl_generics ::core::clone::Clone for #name #ty_generics #where_clause {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl #impl_generics ::maph::claims::sealed::Sealed for #name #ty_generics #where_clause {}
        impl #impl_generics ::maph::claims::Claim for #name #ty_generics #where_clause {}

        impl #impl_generics #name #ty_generics #where_clause {
            /// The claim's name, as the tables print it.
            pub const MATH_NAME: &'static str = #claimed;
            /// The sentence the claim says, when one was written.
            pub const MATH_SAYS: ::core::option::Option<&'static str> = #says;
        }

        // The registry entry, so `maph all` can count claims the compiler expanded rather than the ones a grep
        // can see. The gate lives in `__claim_spec`, not here: a `cfg` in macro output tests the *caller's* features.
        ::maph::__claim_spec!(#claimed, #says, ::core::module_path!(), #lean, #subject, #citation, &[ #( #needs ),* ], #is_claim, #evaluate);

        #conserved
    }
    .into()
}

/// One emitted edge: the field's own name, one type it mentions, and what the field's doc says about it.
struct Edge {
    name: String,
    ty: String,
    doc: Doc,
}

/// One edge: the path a field is spelled with, and one type that path mentions.
///
/// The pair matters because the question is not only *"is this made of a complex number"* but *"what is that field
/// called"* -- `complex.im`, not just `Complex`. The derive is the only place the name and the type are in view at
/// the same time, so if the pair is not recorded here it is not recorded anywhere.
/// Collect the type names a `syn::Type` mentions, under the path that reached it.
fn edges_in(ty: &syn::Type, path: &str, into: &mut Vec<(String, String)>, skip: &[String]) {
    match ty {
        syn::Type::Path(type_path) => {
            if let Some(segment) = type_path.path.segments.last() {
                let name = segment.ident.to_string();
                if !skip.contains(&name) {
                    into.push((path.to_string(), name));
                }
                if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                    for argument in &args.args {
                        if let syn::GenericArgument::Type(inner) = argument {
                            edges_in(inner, path, into, skip);
                        }
                    }
                }
            }
        }
        syn::Type::Array(array) => edges_in(&array.elem, path, into, skip),
        syn::Type::Slice(slice) => edges_in(&slice.elem, path, into, skip),
        syn::Type::Reference(reference) => edges_in(&reference.elem, path, into, skip),
        syn::Type::Paren(paren) => edges_in(&paren.elem, path, into, skip),
        syn::Type::Group(group) => edges_in(&group.elem, path, into, skip),
        syn::Type::Tuple(tuple) => {
            for (index, element) in tuple.elems.iter().enumerate() {
                let dotted = format!("{path}.{index}");
                edges_in(element, &dotted, into, skip);
            }
        }
        _ => {}
    }
}

/// The fields of one variant or struct, as `(path, type)`.
fn field_edges(
    fields: &syn::Fields,
    prefix: &str,
    variant_doc: &[syn::Attribute],
    into: &mut Vec<Edge>,
    skip: &[String],
) {
    for (index, field) in fields.iter().enumerate() {
        let name = match &field.ident {
            Some(ident) => ident.to_string(),
            None => index.to_string(),
        };
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}.{name}")
        };
        // The doc belongs to the *slot*, so every type the slot mentions carries it. A field spelled `Vec<Input>`
        // has one sentence and one edge; a tuple has one sentence and two edges, which is the truth about it.
        //
        // An unnamed field has no doc of its own -- Rust puts the sentence on the **variant**, because there is
        // nothing else to hang it on -- so the variant's own doc is inherited here rather than left blank.
        let mut doc = doc_of(&field.attrs);
        if field.ident.is_none() && doc.says.is_empty() && !prefix.is_empty() {
            doc = doc_of(variant_doc);
        }
        let mut named: Vec<(String, String)> = Vec::new();
        edges_in(&field.ty, &path, &mut named, skip);
        for (path, ty) in named {
            into.push(Edge {
                name: path,
                ty,
                doc: Doc {
                    says: doc.says.clone(),
                    source: doc.source.clone(),
                    links: doc.links.clone(),
                },
            });
        }
    }
}

/// A `#[maph(...)]` declaration: a function recorded as its **shape**.
///
/// The signature is the whole contract. `syn` already holds the name, the argument count, each argument's type, the
/// return type, and whether the item is `const` and generic -- so the macro reads them out and nothing is typed twice:
///
/// ```ignore
/// #[maph(tex = r"\zeta(s)", typst = "zeta(s)")]
/// pub const fn zeta<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
///     s: Complex<RN, RD, IN, ID>,
/// ) -> zeta::At<RN, RD, IN, ID> {
///     todo!()
/// }
/// ```
///
/// # Why the body may be `todo!()`
///
/// Because the claim under test is not "this function computes" -- it is "this function *is*". `zeta` has no finite
/// expression; writing one would be writing a lie with a `return`. The node records what the function takes, what it
/// gives back, and the rules that define it, and `todo!()` is the honest body for a function whose definition is its
/// rules.
///
/// # What refuses
///
/// Three shapes are refused at compile time, each because the alternative is a node that claims more than it holds:
///
/// - a non-`const` fn -- a function node that cannot run at compile time is a table of values;
/// - an fn that takes an argument but has no generic parameter -- the shape would be one point, not a shape;
/// - a return type that mentions none of the parameters -- "shape in, shape out", or the arguments were decoration.
///
/// A function with **no** parameters is the constant case, and it is the last thing `#[symbol]` was for: `pi` takes
/// nothing, so `pi()` is a zero-ary function and `Pi` is its node. That is why the symbol model was deleted rather than
/// kept beside this one.
///
/// Each refusal is a `compile_fail` doctest on the crate's own `zeta` module, so the boundary is a claim rather than
/// an accident.
/// A **plain function** in the graph: the item is emitted unchanged, and a registry row points at it.
///
/// The node form invents an `At` type because a node is a *symbol*; a function that returns a value is not one. But
/// the graph still needs to see it, or a check that calls it has a dangling call: `every_coefficient_of_the_zeta_product_is_one`
/// called `unit`, `is_prime` and `times_local_factor`, and all three were invisible, so the claim was a leaf.
/// `#[maph(plain = true)]` registers the function as it is written -- real return type, real body, no wrapper.
fn plain_function(args: &MathArgs, function: syn::ItemFn) -> TokenStream {
    let name = &function.sig.ident;
    let spelled = name.to_string();
    let signature = tidy(&function.sig.to_token_stream().to_string());
    let argument_names: Vec<String> = function
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Typed(typed) => match &*typed.pat {
                syn::Pat::Ident(ident) => Some(ident.ident.to_string()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let declared = tidy(&function.sig.output.to_token_stream().to_string())
        .trim_start_matches("->")
        .trim()
        .to_string();
    // a `plain` function with no `->` returns `()`: the shape is a fact about the signature, and an empty string made
    // `every_node_reports_a_shape` read a check with nothing to check as a node with no shape
    let returns = if declared.is_empty() {
        "()".to_string()
    } else {
        declared
    };
    let shader = match &args.shader {
        Some(group) => {
            let glsl_args = crate::glsl::GlslArgs {
                deps: group
                    .deps
                    .iter()
                    .map(|name| syn::parse_str::<syn::Ident>(name))
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap_or_default(),
                node: group.node.clone(),
                domain: None,
                error: group.error.clone(),
                ceiling: group.ceil,
            };
            // `fn_rows` hands back a `proc_macro::TokenStream`; interpolating it into `quote!` needs the
            // `proc_macro2` one, and this crate already carries both spellings
            match crate::glsl::fn_rows(&function, &glsl_args, false) {
                Ok(tokens) => proc_macro2::TokenStream::from(tokens),
                Err(error) => return error.to_compile_error().into(),
            }
        }
        None => quote! {},
    };
    let joined = argument_names.join(", ");
    let tex = format!(r"\operatorname{{{spelled}}}({joined})");
    let typst = format!("op(\"{spelled}\")({joined})");
    let sentence = args
        .says
        .clone()
        .or_else(|| sentence_of(&function.attrs))
        .unwrap_or_default();
    let subject = match &args.subject {
        Some(marker) => quote!(::core::option::Option::Some(
            <#marker as ::maph::subject::Subject>::NAME
        )),
        None => quote!(::core::option::Option::None),
    };
    let calls = calls_in(&function.block);
    let refs = types_in(&function.block);
    let bounds = bounds_in(&function.sig);
    let laws = laws_in(&function.sig);

    quote! {
        #function

        ::maph::__function_spec!(
            ::core::stringify!(#name),
            ::core::module_path!(),
            #signature,
            &[ #( #argument_names ),* ],
            #returns,
            #tex,
            #typst,
            #sentence,
            #sentence,
            #subject,
            &[ #( #calls ),* ],
            &[ #( #bounds ),* ],
            &[ #( #laws ),* ],
            &[],
            &[ #( #refs ),* ]
        );

        #shader
    }
    .into()
}

fn function_node(args: &MathArgs, parsed: syn::ItemFn) -> TokenStream {
    let name = parsed.sig.ident.clone();
    let spelled = name.to_string();

    if parsed.sig.constness.is_none() {
        return syn::Error::new_spanned(
            &parsed.sig,
            "`#[maph]` needs a `const fn`: a function that cannot run at compile time is a table of values",
        )
        .to_compile_error()
        .into();
    }
    let parameters: Vec<String> = parsed
        .sig
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            syn::GenericParam::Type(ty) => Some(ty.ident.to_string()),
            syn::GenericParam::Const(konst) => Some(konst.ident.to_string()),
            syn::GenericParam::Lifetime(_) => None,
        })
        .collect();
    // Zero parameters is the **constant** case: a value that has to be asked for. Anything that takes an argument must
    // be generic in it, or the "shape" is one point and the node is a value wearing a signature.
    if parameters.is_empty() && !parsed.sig.inputs.is_empty() {
        return syn::Error::new_spanned(
            &parsed.sig,
            "a function with an argument needs a generic parameter: the shape would be one point, not a shape",
        )
        .to_compile_error()
        .into();
    }
    if !parameters.is_empty()
        && let syn::ReturnType::Type(_, ty) = &parsed.sig.output
        && !mentions(
            ty,
            &parameters.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    {
        return syn::Error::new_spanned(
            &parsed.sig.output,
            "the return type mentions no parameter, so the arguments are decoration: shape in, shape out",
        )
        .to_compile_error()
        .into();
    }
    // A type or lifetime parameter is allowed because the node carries a `PhantomData` for it: the node is still a
    // value, not a container, and a body may now compute one. Const parameters are part of the type on their own.
    let phantom: Vec<proc_macro2::TokenStream> = parsed
        .sig
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            syn::GenericParam::Type(ty) => {
                let ident = &ty.ident;
                Some(quote!(#ident))
            }
            syn::GenericParam::Lifetime(lt) => {
                let lifetime = &lt.lifetime;
                Some(quote!(&#lifetime ()))
            }
            syn::GenericParam::Const(_) => None,
        })
        .collect();
    let phantom = quote!((#(#phantom,)*));
    // And the function returns its own application, so the node and the value cannot drift apart.
    let node_at_name = format!("{}At", pascal_case(&spelled));
    let returned = match &parsed.sig.output {
        syn::ReturnType::Type(_, ty) => head_ident(ty),
        syn::ReturnType::Default => None,
    };
    if returned.as_deref() != Some(node_at_name.as_str()) {
        return syn::Error::new_spanned(
            &parsed.sig.output,
            format!(
                "the return type must be `{node_at_name}`: a function returns its own node, or the node is a \
                 parallel description of something else"
            ),
        )
        .to_compile_error()
        .into();
    }

    let signature = tidy(&parsed.sig.to_token_stream().to_string());
    let argument_names: Vec<String> = parsed
        .sig
        .inputs
        .iter()
        .filter_map(|input| match input {
            syn::FnArg::Typed(pat) => Some(match &*pat.pat {
                syn::Pat::Ident(ident) => ident.ident.to_string(),
                _ => "_".to_string(),
            }),
            syn::FnArg::Receiver(_) => None,
        })
        .collect();
    let returns = match &parsed.sig.output {
        syn::ReturnType::Type(_, ty) => tidy(&ty.to_token_stream().to_string()),
        syn::ReturnType::Default => "()".to_string(),
    };
    // The two things a parse tree cannot hold. Both fall back to the plain application, so a function that never
    // wrote markup still prints as itself rather than as an empty cell.
    let joined = argument_names.join(", ");
    let tex = args
        .tex
        .clone()
        .unwrap_or_else(|| format!(r"\operatorname{{{spelled}}}({joined})"));
    let typst = args
        .typst
        .clone()
        .unwrap_or_else(|| format!("op(\"{spelled}\")({joined})"));
    let definition = args.definition.clone().unwrap_or_default();
    let definition_typst = args.definition_typst.clone().unwrap_or_default();
    let doc = args
        .says
        .clone()
        .or_else(|| sentence_of(&parsed.attrs))
        .unwrap_or_default();
    let subject = match &args.subject {
        Some(marker) => quote!(::core::option::Option::Some(
            <#marker as ::maph::subject::Subject>::NAME
        )),
        None => quote!(::core::option::Option::None),
    };
    // The edges are read, not declared. A function rests on another when its **body calls it**, and on a claim when
    // one of its **rules names it** -- both are in the parse tree the macro already has, so `needs = "..."` was a
    // second transcription of the same facts.
    // Two kinds of edge, kept apart because they answer different questions: a **call** executes, a **bound** does
    // not. Both point at functions; only the calls matter when asking whether a node returns.
    let calls: Vec<String> = calls_in(&parsed.block)
        .into_iter()
        .filter(|called| called != &node_at_name && called != "PhantomData")
        .collect();
    let bounds = bounds_in(&parsed.sig);
    let laws = laws_in(&parsed.sig);
    let refs = types_in(&parsed.block);
    let says: Vec<&String> = args.rules.iter().map(|rule| &rule.says).collect();
    let status: Vec<&String> = args.rules.iter().map(|rule| &rule.status).collect();
    let claim_names: Vec<String> = args
        .rules
        .iter()
        .map(|rule| rule.claim.clone().unwrap_or_default())
        .collect();
    let claim_names: Vec<&String> = claim_names.iter().collect();

    // The typeified version: the fn lives in the value namespace, the node in the type namespace, so both are called
    // `zeta`/`Zeta` and neither shadows the other. The table lives on the type because a function has no `impl`.
    let node = syn::Ident::new(&pascal_case(&spelled), name.span());
    let node_at = syn::Ident::new(&node_at_name, name.span());
    let generics = &parsed.sig.generics;
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let visibility = &parsed.vis;
    let arity = argument_names.len();
    let arity_rules = args.rules.len();
    let documentation = format!(
        "The function `{spelled}` as a **type**: what it takes, what it gives back, and the rules that define it.\
         \n\nGenerated by `#[maph]` from the signature at the `fn`, so the two cannot disagree."
    );

    // A node with no parameters is a **constant**: nothing calls it, so without this line its body would never run.
    // A lemma written as a node would then stop being checked, which is the one thing a check may not do. Evaluating
    // it here is the same `const _: () = name();` the statement form emits, so the move between shapes costs no
    // proof. Parameterised nodes are left alone: their bodies need type arguments nothing has supplied yet.
    let checked = if parameters.is_empty() {
        quote!(const _: () = { let _ = #name(); };)
    } else {
        quote!()
    };

    quote! {
        #parsed
        #checked

        #[doc = #documentation]
        #visibility struct #node;

        #[doc = concat!("The application of `", #spelled, "`: the node at these parameters, which is what the function returns.")]
        #visibility struct #node_at #impl_generics(#visibility ::core::marker::PhantomData<#phantom>) #where_clause;

        impl #node {
            /// The name, as the `fn` is spelled.
            pub const NAME: &'static str = #spelled;
            /// The signature, verbatim from the source.
            pub const SIGNATURE: &'static str = #signature;
            /// How many arguments it takes.
            pub const ARITY: usize = #arity;
            /// The argument names, in order.
            pub const ARGS: &'static [&'static str] = &[ #( #argument_names ),* ];
            /// The return type, as written.
            pub const RETURNS: &'static str = #returns;
            /// The function as LaTeX, or the derived application when the author wrote none.
            pub const TEX: &'static str = #tex;
            /// The function as Typst, on the same terms.
            pub const TYPST: &'static str = #typst;
            /// The equation that defines it, as LaTeX, or empty when none was written.
            pub const DEFINITION: &'static str = #definition;
            /// The same equation as Typst.
            pub const DEFINITION_TYPST: &'static str = #definition_typst;
            /// The rules that define it, each naming the claim that checks it when one does.
            pub const RULES: [::maph::symbol::Rule; #arity_rules] = [
                #(
                    ::maph::symbol::Rule { says: #says, status: #status, claim: #claim_names },
                )*
            ];
        }

        impl ::maph::formula::FunctionNode for #node {
            const DATA: &'static ::maph::formula::FunctionData = &::maph::formula::FunctionData {
                name: #node::NAME,
                doc: #doc,
                tex: #node::TEX,
                typst: #node::TYPST,
                definition: #node::DEFINITION,
                definition_typst: #node::DEFINITION_TYPST,
                arity: #node::ARITY,
                return_ty: ::maph::formula::Ty::Named(
                    &::maph::formula::TypeData::new(#returns, #returns, #returns),
                ),
                calls: &[ #( #calls ),* ],
                rules: & #node::RULES,
            };
        }

        ::maph::__function_spec!(
            #node::NAME,
            ::core::module_path!(),
            #node::SIGNATURE,
            #node::ARGS,
            #node::RETURNS,
            #node::TEX,
            #node::TYPST,
            #node::DEFINITION,
            #node::DEFINITION_TYPST,
            #subject,
            &[ #( #calls ),* ],
            &[ #( #bounds ),* ],
            &[ #( #laws ),* ],
            &#node::RULES,
            &[ #( #refs ),* ]
        );
    }
    .into()
}

/// Token printing puts a space between every token; a signature does not read that way.
///
/// `const fn zeta < const RN : usize >` is the same program as `const fn zeta<const RN: usize>`, and only one of them
/// belongs in a table. The tidy pass is punctuation-only -- it removes the spaces the printer inserted where no
/// language puts one -- and it never touches the inside of a string literal, because a literal is a single token and
/// never reaches these branches.
fn tidy(printed: &str) -> String {
    // collapse every run of whitespace (token printing emits newlines as well as spaces) to one space
    let mut collapsed = String::with_capacity(printed.len());
    let mut space = false;
    for character in printed.chars() {
        if character.is_whitespace() {
            space = true;
        } else {
            if space && !collapsed.is_empty() {
                collapsed.push(' ');
            }
            space = false;
            collapsed.push(character);
        }
    }
    // and then the places where no language puts a space
    let mut out = collapsed;
    for (from, to) in [
        (" <", "<"),
        ("< ", "<"),
        (" >", ">"),
        (" : ", ": "),
        ("( ", "("),
        (" )", ")"),
        (", )", ")"),
        (",)", ")"),
        ("> (", ">("),
        (" )", ")"),
        (" ,", ","),
        (" ;", ";"),
    ] {
        out = out.replace(from, to);
    }
    out
}

/// Every identifier the body calls, in the order it calls them.
///
/// A call is an identifier followed by a parenthesised group -- `exponential(turn)`, `zero_count(t)`. The list is
/// deliberately **unfiltered**: the macro cannot know which of these are declared functions, so it records what the
/// body says and the registry keeps the ones that resolve. An edge that points at nothing is then a finding, not a
/// typo that compiles.
///
/// A **method** call is not recorded. `expr.len()`, `Rate::new(..)` and `x.mul(y)` are `len`, `new` and `mul` to a
/// token walk, and they used to fill the list: `len` had 41 callers and `new` 19, which made the raw call column
/// look like the crate's vocabulary when it was its standard-library surface.
fn calls_in(block: &syn::Block) -> Vec<String> {
    // The AST graph, not a token scan. `crates/maph-macros/src/ast.rs` proves on every shader body in the repository
    // that the two find the same names in the same order, and that proof found three holes a token scan could not
    // see: an assignment's right-hand side, a block's statements, and a call inside a macro's arguments.
    crate::ast::AstGraph::of_block(block).called()
}

/// The types a body names as a **path root**: `Rotor` in `Rotor::<1, 1>::turn()`, `Ratio` in `Ratio::<1, 1>::new()`.
///
/// Neither a call nor a bound. `turn` is a method, so it is not a call to a declared function, and `Rotor` is not in a
/// `where` clause, so it is not a bound -- but it is the type the statement is *about*, and without it the statement
/// `the_error_is_one_rotor_below_the_main_term` had no edge to `Rotor` anywhere in the graph.
///
/// An uppercase identifier followed by `::`. A lowercase root is a module (`crate`, `core`, `std`), and a type written
/// through a module path still ends in its own uppercase segment, so the rule finds it either way.
fn types_in(block: &syn::Block) -> Vec<String> {
    // The AST graph, not a token scan: the corpus test in `crates/maph-macros/src/ast.rs` compares the two on every
    // shader body in the repository, against a frozen copy of the scanner it replaced.
    crate::ast::AstGraph::of_block(block).types()
}

/// Every node type named in the signature's `where` clause.
///
/// A transcendental is defined by a **bound** rather than a call, so `where ExponentialAt<N, D>: Defined` is the edge
/// that a call used to be. The names are recorded as written; the registry matches them to declared functions.
/// The **node types** a signature's `where` clause bounds: the left-hand side of each predicate.
///
/// Read from the predicate rather than scanned for idents ending in `At`. The suffix was a heuristic that held while
/// every trait in the crate was called `Defined`: adding `WholeGammaAt` — a *law* whose name ends in `At` because it is
/// a law about `GammaAt` — made the scan record the trait and miss the type it bounds.
fn bounds_in(sig: &syn::Signature) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let parameters: Vec<String> = sig
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            syn::GenericParam::Type(typed) => Some(typed.ident.to_string()),
            syn::GenericParam::Const(constant) => Some(constant.ident.to_string()),
            syn::GenericParam::Lifetime(_) => None,
        })
        .collect();
    let Some(clause) = &sig.generics.where_clause else {
        return found;
    };
    for predicate in &clause.predicates {
        let syn::WherePredicate::Type(predicate) = predicate else {
            continue;
        };
        // the **last** segment of the path: `GammaAt<N, D>` heads at `GammaAt`, and the fully qualified
        // `crate::exp::ExponentialAt<N, D>` heads at `ExponentialAt`, not at `crate`
        let syn::Type::Path(path) = &predicate.bounded_ty else {
            continue;
        };
        let Some(segment) = path.path.segments.last() else {
            continue;
        };
        let spelled = segment.ident.to_string();
        // a bare type parameter is not a node, it is the slot a node fills
        if parameters.contains(&spelled) || found.contains(&spelled) {
            continue;
        }
        found.push(spelled);
    }
    found
}

/// The **laws** a signature demands: the trait of each `where` bound, by its last path segment.
///
/// `bounds_in` keeps the bounded node — the idents ending in `At`. This keeps the other half of the same predicate:
/// `where GammaAtWhole<N>: WholeGammaAt` names a law, and a law is the premise the compiler refuses to skip. A law
/// names a *property*, never an application, so it can never end in `At` and was collected as nothing.
///
/// `Defined` is skipped on purpose. Its blanket impl matches every node, so a bound on it says the node exists and
/// nothing about the premise -- the same "wiring, not entailment" its own documentation states, and the reason a
/// `where X: Defined` must not become a graph edge.
fn laws_in(sig: &syn::Signature) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let Some(clause) = &sig.generics.where_clause else {
        return found;
    };
    for predicate in &clause.predicates {
        let syn::WherePredicate::Type(predicate) = predicate else {
            continue;
        };
        for bound in &predicate.bounds {
            let syn::TypeParamBound::Trait(bound) = bound else {
                continue;
            };
            let Some(segment) = bound.path.segments.last() else {
                continue;
            };
            let spelled = segment.ident.to_string();
            if spelled == "Defined" || found.contains(&spelled) {
                continue;
            }
            found.push(spelled);
        }
    }
    found
}

/// `zeta` -> `Zeta`, `l_series` -> `LSeries`.///
/// The typeified name has to be derivable from the `fn`'s, because the macro's whole promise is that nothing is written
/// twice. Underscores become word breaks and each word is capitalised; anything already capitalised is left alone, so
/// `Zeta` stays `Zeta`.
fn pascal_case(spelled: &str) -> String {
    let mut out = String::with_capacity(spelled.len());
    for word in spelled.split('_').filter(|word| !word.is_empty()) {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            out.extend(first.to_uppercase());
            out.push_str(characters.as_str());
        }
    }
    out
}

/// The head of a return type: the first segment of its path.
///
/// `SineAt<N, D>` heads at `SineAt`; `Result<SineAt<N, D>, E>` heads at `Result`, which is the answer the return-type
/// check wants, because a wrapped node is not the node.
///
/// A type and not a token stream: reading the tokens meant taking the first identifier anywhere, so `&'a SineAt` or
/// `Box<dyn Fn() -> SineAt>` would have headed at whatever came first syntactically rather than at the type.
fn head_ident(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .first()
            .map(|segment| segment.ident.to_string()),
        syn::Type::Reference(reference) => head_ident(&reference.elem),
        syn::Type::Group(group) => head_ident(&group.elem),
        syn::Type::Paren(paren) => head_ident(&paren.elem),
        _ => None,
    }
}

/// Does this type hold one of these names anywhere inside?
///
/// The shape check is "the return type mentions a parameter", and the question is whether the author wrote the
/// parameter down, not whether it type-checks -- so this is a **syntax** walk, over `syn::visit::Visit`, which is the
/// AST as a visitor rather than a token stream read for identifiers.
fn mentions(ty: &syn::Type, names: &[&str]) -> bool {
    struct Found<'a> {
        names: &'a [&'a str],
        seen: bool,
    }

    impl syn::visit::Visit<'_> for Found<'_> {
        fn visit_ident(&mut self, ident: &syn::Ident) {
            if self.names.contains(&ident.to_string().as_str()) {
                self.seen = true;
            }
        }
    }

    let mut found = Found { names, seen: false };
    syn::visit::Visit::visit_type(&mut found, ty);
    found.seen
}

/// One `rule("…", "…")` or `rule("…", "…", "ClaimName")` inside a `#[maph]`.
///
/// The third argument names the **claim** that checks the formula. Two arguments means the rule is still prose, and
/// that is a fact worth being able to count.
struct RuleArgs {
    says: String,
    status: String,
    claim: Option<String>,
}

impl darling::FromMeta for RuleArgs {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        if items.len() < 2 || items.len() > 3 {
            return Err(darling::Error::custom(
                "a rule takes two or three arguments: what it says, who vouches for it, and the claim that checks it",
            ));
        }
        let text = |meta: &darling::ast::NestedMeta| match meta {
            darling::ast::NestedMeta::Lit(syn::Lit::Str(text)) => Ok(text.value()),
            other => Err(darling::Error::custom("a rule argument is a string").with_span(other)),
        };
        Ok(Self {
            says: text(&items[0])?,
            status: text(&items[1])?,
            claim: match items.get(2) {
                Some(meta) => Some(text(meta)?),
                None => None,
            },
        })
    }
}

#[proc_macro_derive(Refs)]
pub fn derive_refs(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = &input.ident;

    // Generic parameters are not types: `Answer<L: Lift, T>` refers to `Lift`, not to `L`.
    let skip: Vec<String> = input
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            syn::GenericParam::Type(ty) => Some(ty.ident.to_string()),
            syn::GenericParam::Const(c) => Some(c.ident.to_string()),
            syn::GenericParam::Lifetime(_) => None,
        })
        .collect();

    let mut edges: Vec<Edge> = Vec::new();
    match &input.data {
        syn::Data::Struct(data) => field_edges(&data.fields, "", &[], &mut edges, &skip),
        syn::Data::Enum(data) => {
            for variant in &data.variants {
                field_edges(
                    &variant.fields,
                    &variant.ident.to_string(),
                    &variant.attrs,
                    &mut edges,
                    &skip,
                );
            }
        }
        syn::Data::Union(_) => {
            return syn::Error::new_spanned(name, "Refs cannot read a union")
                .to_compile_error()
                .into();
        }
    }

    // Containers and standard vocabulary are not what a type is *made of*; the interesting graph is the crate's own
    // types referring to each other. Dropping these keeps the atom test meaningful: an atom's fields are primitives,
    // not `Vec` and `String` pretending to be structure.
    const NOT_STRUCTURE: &[&str] = &[
        "Vec",
        "String",
        "str",
        "Option",
        "Result",
        "Box",
        "PhantomData",
        "Boxed",
        "Up",
        "Self",
    ];
    edges.retain(|edge| !NOT_STRUCTURE.contains(&edge.ty.as_str()));
    edges.sort_by(|left, right| (&left.name, &left.ty).cmp(&(&right.name, &right.ty)));
    edges.dedup_by(|left, right| left.name == right.name && left.ty == right.ty);

    let mut found: Vec<String> = edges.iter().map(|edge| edge.ty.clone()).collect();
    found.sort();
    found.dedup();
    let refs = found.iter().map(|text| {
        let ident = syn::Ident::new(text, name.span());
        quote!(::core::stringify!(#ident))
    });
    let paths = edges.iter().map(|edge| {
        let ident = syn::Ident::new(&edge.ty, name.span());
        let path = &edge.name;
        let says = &edge.doc.says;
        let source = &edge.doc.source;
        let links: Vec<&String> = edge.doc.links.iter().collect();
        quote! {
            ::maph::registry::Field {
                name: #path,
                ty: ::core::stringify!(#ident),
                says: #says,
                source: #source,
                links: &[ #( #links ),* ],
            }
        }
    });

    let says = doc_of(&input.attrs).says;

    quote! {
        ::maph::__type_spec!(
            ::core::stringify!(#name),
            #says,
            &[ #( #refs ),* ],
            &[ #( #paths ),* ],
            ::core::module_path!()
        );
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doc_comment_gives_a_sentence_a_citation_and_its_links() {
        let item: syn::ItemStruct = syn::parse_quote! {
            /// The imaginary part, in units of the [`Ratio`] it cancels.
            ///
            /// This second paragraph is the argument, not the sentence.
            ///
            /// # Source
            ///
            /// Gauss (1832), *Disquisitiones Arithmeticae*.
            pub struct Im {
                pub x: i64,
            }
        };
        let doc = doc_of(&item.attrs);
        assert_eq!(
            doc.says, "The imaginary part, in units of the Ratio it cancels.",
            "the sentence is the first paragraph, with its markup stripped"
        );
        assert_eq!(
            doc.source, "Gauss (1832), *Disquisitiones Arithmeticae*.",
            "the citation is the body of the `# Source` section"
        );
        assert_eq!(
            doc.links,
            vec!["Ratio".to_string()],
            "the intra-doc link is the prose's own edge"
        );
    }

    #[test]
    fn a_doc_with_nothing_to_say_says_nothing() {
        let item: syn::ItemStruct = syn::parse_quote! {
            pub struct Bare {
                pub x: i64,
            }
        };
        let doc = doc_of(&item.attrs);
        assert!(doc.says.is_empty(), "an undocumented slot has no sentence");
        assert!(doc.source.is_empty());
        assert!(doc.links.is_empty());
    }

    /// A node kind's row is emitted from one declaration: the sockets as written and the target as its column.
    #[test]
    fn a_node_declaration_emits_its_row() {
        let args = <MathArgs as FromMeta>::from_list(
            &darling::ast::NestedMeta::parse_meta_list(quote!(node(
                kind = "add",
                inputs = "A:Float; B:Float",
                outputs = "Value:Float",
                blender = "ShaderNodeMath",
            )))
            .expect("an attribute"),
        )
        .expect("arguments");
        let item: syn::ItemStruct = syn::parse_quote! { pub struct Add; };

        let emitted = node_kind(item, args.node.as_ref().expect("a node")).to_string();

        assert!(emitted.contains("\"add\""), "{emitted}");
        assert!(emitted.contains("\"A\""), "{emitted}");
        assert!(emitted.contains("Connector :: Float"), "{emitted}");
        assert!(emitted.contains("\"ShaderNodeMath\""), "{emitted}");
        assert!(emitted.contains("check_kind"), "{emitted}");
    }

    /// A socket without a colon or a connector outside the closed set is refused with both vocabularies named.
    #[test]
    fn a_bad_socket_is_refused_by_name() {
        let span = proc_macro2::Span::call_site();
        let unterminated = node_sockets(Some("Value"), span, "input").unwrap_err();
        assert!(unterminated.to_string().contains("Name:Connector"));

        let unknown = node_sockets(Some("Value:Quaternion"), span, "input").unwrap_err();
        assert!(unknown.to_string().contains("not a connector"), "{unknown}");
    }

    /// The definition form derives the connector **types** from the signature; only the target's names are written.
    #[test]
    fn a_node_definition_derives_its_sockets() {
        let args = <MathArgs as FromMeta>::from_list(
            &darling::ast::NestedMeta::parse_meta_list(quote!(node(
                kind = "add",
                sockets = "A; B; Value",
                blender = "ShaderNodeMath",
            )))
            .expect("an attribute"),
        )
        .expect("arguments");
        let function: syn::ItemFn = syn::parse_quote! {
            pub fn add(a: f32, b: f32) -> f32 { a + b }
        };

        let emitted = node_definition(function, args.node.as_ref().expect("a node")).to_string();

        assert!(emitted.contains("\"A\""), "{emitted}");
        assert!(emitted.contains("\"B\""), "{emitted}");
        assert!(emitted.contains("\"Value\""), "{emitted}");
        assert!(emitted.contains("Connector :: Float"), "{emitted}");
        assert!(
            emitted.contains("pub struct Add"),
            "the marker is named after the definition: {emitted}"
        );
        assert!(emitted.contains("check_kind"), "{emitted}");
    }

    /// A name list that does not match the signature is refused instead of producing a row with a stray socket.
    #[test]
    fn a_definition_whose_sockets_do_not_fit_is_refused() {
        let args = <MathArgs as FromMeta>::from_list(
            &darling::ast::NestedMeta::parse_meta_list(quote!(node(
                kind = "add",
                sockets = "A; Value",
                blender = "ShaderNodeMath",
            )))
            .expect("an attribute"),
        )
        .expect("arguments");
        let function: syn::ItemFn = syn::parse_quote! {
            pub fn add(a: f32, b: f32) -> f32 { a + b }
        };

        let refused = node_definition(function, args.node.as_ref().expect("a node")).to_string();

        assert!(refused.contains("names 2 sockets"), "{refused}");
    }

    fn statement_args(meta: Option<&str>) -> MathArgs {
        let list = match meta {
            Some(meta) => vec![darling::ast::NestedMeta::Meta(
                syn::parse_str::<syn::Meta>(meta).expect("an argument list"),
            )],
            None => Vec::new(),
        };
        <MathArgs as FromMeta>::from_list(&list).expect("arguments")
    }

    /// A `#[maph] fn` is a proposition, so `lean(...)` on one has to reach the registry row. It used to parse,
    /// compile, and vanish: `statement_test` never read the slot, and `SentenceSpec` had nowhere to put it.
    #[test]
    fn a_statement_carries_its_lean_mirror() {
        let function: syn::ItemFn = syn::parse_quote! {
            fn a_statement() {
                assert!(1 + 1 == 2);
            }
        };
        let mirrored = statement_test(
            &statement_args(Some(r#"lean(prop = "True", by = "trivial")"#)),
            function.clone(),
        )
        .to_string();
        assert!(
            mirrored.contains("\"True\""),
            "the proposition was dropped: {mirrored}"
        );
        assert!(
            mirrored.contains("\"trivial\""),
            "the tactic was dropped: {mirrored}"
        );

        let bare = statement_test(&statement_args(None), function).to_string();
        assert!(
            !bare.contains("\"True\""),
            "a statement with no mirror emitted one: {bare}"
        );
    }

    /// The trait law registers a `SentenceSpec` too, so it reads the same slot.
    #[test]
    fn a_trait_law_carries_its_lean_mirror() {
        let item: syn::ItemTrait = syn::parse_quote! {
            trait GammaAtHalf {
                const VALUE: f32;
            }
        };
        let mirrored = trait_law(
            &statement_args(Some(r#"lean(prop = "True", by = "trivial")"#)),
            item.clone(),
        )
        .to_string();
        assert!(
            mirrored.contains("\"True\"") && mirrored.contains("\"trivial\""),
            "the law's Lean slot was dropped: {mirrored}"
        );

        let bare = trait_law(&statement_args(None), item).to_string();
        assert!(
            !bare.contains("\"True\""),
            "a law with no mirror emitted one: {bare}"
        );
    }

    fn block(source: &str) -> syn::Block {
        *syn::parse_str::<syn::ItemFn>(source)
            .expect("a function")
            .block
    }

    #[test]
    fn a_bound_is_not_a_call() {
        let sig = |source: &str| {
            syn::parse_str::<syn::ItemFn>(source)
                .expect("a function")
                .sig
        };
        let bounded = sig("fn f<const N: usize>() -> X where YAt<N>: Defined { }");
        assert_eq!(bounds_in(&bounded), vec!["YAt".to_string()]);
        // and a **law** is the other half of the same predicate: the trait, not the type it bounds
        let lawful = sig("fn f<const N: usize>() -> X where YAt<N>: SomeLaw, ZAt: Defined { }");
        assert_eq!(
            bounds_in(&lawful),
            vec!["YAt".to_string(), "ZAt".to_string()]
        );
        assert_eq!(laws_in(&lawful), vec!["SomeLaw".to_string()]);
        // `Defined` is wiring -- its blanket impl matches every node -- so a bound on it is not a law
        let wired = sig("fn f() -> X where YAt: Defined { }");
        assert!(laws_in(&wired).is_empty());
        // a fully qualified bounded type heads at its last segment, not at `crate`
        let qualified = sig("fn f() -> X where crate::exp::YAt<N, D>: crate::defined::Defined { }");
        assert_eq!(bounds_in(&qualified), vec!["YAt".to_string()]);
        // and a bare type parameter is the slot a node fills, not a node
        let generic = sig("fn f<T>() -> X where T: SomeLaw { }");
        assert!(bounds_in(&generic).is_empty());
        assert_eq!(laws_in(&generic), vec!["SomeLaw".to_string()]);
        assert!(calls_in(&block("fn f() -> u8 { 1 }")).is_empty());
        // a call in the body is collected, and the callee's name is what is recorded
        assert!(calls_in(&block("fn f() -> u8 { g() }")).contains(&"g".to_string()));
    }

    /// A guard that is constant-false never runs its body, so the body behind it is not a check.
    #[test]
    fn a_dead_guard_is_not_a_check() {
        let dead_if: syn::Expr = syn::parse_quote!(if false {
            assert!(1 == 2);
        });
        let live_if: syn::Expr = syn::parse_quote!(if limit < 4 {
            assert!(limit == 3);
        });
        let dead_while: syn::Expr = syn::parse_quote!(while false {
            assert!(1 == 2);
        });
        assert!(!expression_has_check(&dead_if));
        assert!(expression_has_check(&live_if));
        assert!(!expression_has_check(&dead_while));

        let empty_range: syn::Expr = syn::parse_quote!(0..0);
        let inclusive_range: syn::Expr = syn::parse_quote!(0..=0);
        let empty_array: syn::Expr = syn::parse_quote!([]);
        assert!(is_empty_iteration(&empty_range));
        assert!(!is_empty_iteration(&inclusive_range));
        assert!(is_empty_iteration(&empty_array));
    }

    /// The two ends of the structural rule: a call is a check, and a literal, a vacuous assertion, or a dead guard
    /// is not.
    #[test]
    fn a_call_is_a_check_and_a_literal_is_not() {
        let called: syn::Expr = syn::parse_quote!(foo());
        let bound: syn::Expr = syn::parse_quote!(let _ = foo());
        let literal: syn::Expr = syn::parse_quote!(1);
        let unit: syn::Expr = syn::parse_quote!(());
        let vacuous: syn::Expr = syn::parse_quote!(assert!(true));
        let real: syn::Expr = syn::parse_quote!(assert!(1 == 2));
        assert!(expression_has_check(&called));
        assert!(expression_has_check(&bound));
        assert!(!expression_has_check(&literal));
        assert!(!expression_has_check(&unit));
        assert!(!expression_has_check(&vacuous));
        assert!(expression_has_check(&real));
    }
}
