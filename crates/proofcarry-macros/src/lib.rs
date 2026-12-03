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
