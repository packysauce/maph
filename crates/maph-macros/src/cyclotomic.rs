//! The cyclotomic attribute: a ring operation generated from the minimal polynomial.
//!
//! `#[cyclotomic(N)]` takes a one-line signature `pub fn cyclo_phase(a: V4) -> V4`
//! and fills the body from `Φ_N`, the way the exact layer's
//! [`structure::cyclotomic_integers`] table carries the same polynomial. The
//! name says the operation:
//!
//! - `phase` (name contains `phase`): multiply by `ζ_N` in the power basis
//!   `1, ζ, …, ζ^{d−1}` with `Φ_N(x) = x^d + Σ_{i<d} c_i x^i`:
//!   `out_i = (i ≥ 1 ? a_{i−1} : 0) − c_i·a_{d−1}`.
//! - `conjugate` (name contains `conjugate`): the Galois flip `ζ ↦ ζ^{N−1}`,
//!   from the reductions `x^{N−k} mod Φ_N` of the basis vectors.
//!
//! The four shader attributes are then applied to the generated literal body,
//! so the walker sees exactly the hand body it always saw — no `if (N == 8)`
//! branches, no const generic on the shader side.

use proc_macro::TokenStream;
use quote::quote;
use syn::LitInt;

/// `Φ_N` as the ascending coefficient list (monic, leading 1 last) and its
/// degree: the same rungs the exact layer tables.
fn phi(n: usize) -> Option<(&'static [i64], usize)> {
    match n {
        2 => Some((&[1, 1], 1)),
        3 => Some((&[1, 1, 1], 2)),
        4 => Some((&[1, 0, 1], 2)),
        6 => Some((&[1, -1, 1], 2)),
        8 => Some((&[1, 0, 0, 0, 1], 4)),
        12 => Some((&[1, 0, -1, 0, 1], 4)),
        _ => None,
    }
}

/// `x^e mod Φ_N` in the power basis, length `d`.
fn reduce_power(coeffs: &[i64], d: usize, e: usize) -> Vec<i64> {
    let mut p = vec![0i64; e + 1];
    p[e] = 1;
    let mut high = e;
    while high >= d {
        let lead = p[high];
        if lead != 0 {
            for i in 0..=d {
                p[high - d + i] -= lead * coeffs[i];
            }
        }
        high -= 1;
    }
    p.truncate(d);
    p.resize(d, 0);
    p
}

/// Render `Σ coef·a_i` with coordinates `a.x, a.y, a.z, a.w`.
fn expression(terms: &[(i64, usize)]) -> String {
    const NAMES: [&str; 4] = ["a.x", "a.y", "a.z", "a.w"];
    let live: Vec<(i64, &str)> = terms
        .iter()
        .filter(|(c, _)| *c != 0)
        .map(|(c, i)| (*c, NAMES[*i]))
        .collect();
    if live.is_empty() {
        return "0.0".to_string();
    }
    let mut out = String::new();
    for (position, (coef, name)) in live.iter().enumerate() {
        if position == 0 {
            match coef {
                1 => out.push_str(name),
                -1 => out.push_str(&format!("-{name}")),
                other => out.push_str(&format!("{other} * {name}")),
            }
        } else if *coef > 0 {
            if *coef == 1 {
                out.push_str(&format!(" + {name}"));
            } else {
                out.push_str(&format!(" + {coef} * {name}"));
            }
        } else if *coef == -1 {
            out.push_str(&format!(" - {name}"));
        } else {
            out.push_str(&format!(" - {} * {name}", -coef));
        }
    }
    out
}

pub fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let n = match syn::parse::<LitInt>(arguments) {
        Ok(lit) => lit.base10_parse::<usize>().unwrap_or(0),
        Err(error) => return error.to_compile_error().into(),
    };
    let function = match syn::parse::<syn::ItemFn>(item) {
        Ok(function) => function,
        Err(error) => return error.to_compile_error().into(),
    };
    let Some((coeffs, d)) = phi(n) else {
        return syn::Error::new(
            function.sig.ident.span(),
            format!("no Φ_N table for N = {n}; the rungs are 2, 3, 4, 6, 8, 12"),
        )
        .to_compile_error()
        .into();
    };
    let name = function.sig.ident.to_string();
    let is_conjugate = name.contains("conjugate");
    let is_phase = name.contains("phase");
    if is_conjugate == is_phase {
        return syn::Error::new(
            function.sig.ident.span(),
            "the function name must contain either `phase` or `conjugate` (not both)",
        )
        .to_compile_error()
        .into();
    }
    if function.sig.inputs.len() != 1 {
        return syn::Error::new_spanned(
            &function.sig,
            "#[cyclotomic] takes one V4 argument and returns V4",
        )
        .to_compile_error()
        .into();
    }
    // columns of the linear map: basis vector ζ^k for k = 0..d
    let mut columns: Vec<Vec<i64>> = Vec::new();
    for k in 0..d {
        if is_phase {
            if k + 1 < d {
                let mut col = vec![0i64; d];
                col[k + 1] = 1;
                columns.push(col);
            } else {
                columns.push((0..d).map(|i| -coeffs[i]).collect());
            }
        } else {
            let exponent = (n - k % n) % n;
            columns.push(reduce_power(coeffs, d, exponent));
        }
    }
    let exprs: Vec<String> = (0..d)
        .map(|row| {
            let terms: Vec<(i64, usize)> = (0..d).map(|k| (columns[k][row], k)).collect();
            expression(&terms)
        })
        .collect();
    let body: syn::Expr = match syn::parse_str(&format!("vec4({})", exprs.join(", "))) {
        Ok(body) => body,
        Err(error) => return error.to_compile_error().into(),
    };
    let attrs = &function.attrs;
    let vis = &function.vis;
    let sig = &function.sig;
    quote! {
        #(#attrs)*
        #[glsl]
        #[cuda]
        #[wgsl]
        #[metal]
        #vis #sig { #body }
    }
    .into()
}
