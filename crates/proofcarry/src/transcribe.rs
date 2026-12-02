//! Written form in, example crates out.
//!
//! One claim becomes one example crate: a small runnable program whose
//! compilation is the proof. A claim carried by more than one route gets one
//! module per route, so the same claim is checked by more than one checker side
//! by side.
//!
//! Every receipt is accompanied by broken variants that must *not* build, and by
//! a control that must build — without the control, a broken kit makes every
//! broken variant look killed.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::sheet::{Claim, Nat, Proof, Refusal, Shape, Sheet};

/// One way of carrying a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Route {
    /// Hand it to the typechecker as a value of a type.
    Typing,
    /// Hand it to trait search, using numbers built out of makers.
    Makers,
    /// Hand it to compile-time evaluation, using numbers carried in the type.
    Count,
}

impl Route {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "typing" => Some(Route::Typing),
            "makers" => Some(Route::Makers),
            "count" => Some(Route::Count),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Route::Typing => "typing",
            Route::Makers => "makers",
            Route::Count => "count",
        }
    }
}

fn explain(route: Route) -> &'static str {
    match route {
        Route::Typing => "the typechecker, as a value of a type",
        Route::Makers => "trait search, with numbers built out of makers",
        Route::Count => "compile-time running, with numbers carried in the type",
    }
}

/// What a variant is supposed to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    Build,
    Fail,
}

/// One compilation attempt: a receipt that should build, or a broken variant that
/// should not.
#[derive(Debug, Clone)]
pub struct Case {
    pub name: String,
    /// The claim and route this attempt belongs to.
    pub owner: String,
    pub source: String,
    pub expect: Expect,
}

/// One proof, as a crate of its own.
#[derive(Debug, Clone)]
pub struct Example {
    pub name: String,
    pub manifest: String,
    pub main: String,
    pub routes: Vec<Route>,
}

/// Everything the transcriber produced.
#[derive(Debug, Default)]
pub struct Products {
    pub examples: Vec<Example>,
    pub cases: Vec<Case>,
    /// Claim and route -> what it stands on.
    pub ledger: Vec<(String, Vec<String>)>,
    /// Claims that were not carried, and why.
    pub refused: Vec<(String, Refusal)>,
}

/// Turn a written form into example crates.
pub fn transcribe(sheet: &Sheet, routes: &BTreeMap<String, Vec<Route>>) -> Products {
    let mut out = Products::default();

    for claim in &sheet.claims {
        let Some(chosen) = routes.get(&claim.name) else {
            out.refused.push((
                claim.name.clone(),
                Refusal::RouteUnsupported("no route given in sources/claims.txt".into()),
            ));
            continue;
        };

        let mut carried: Vec<(Route, String)> = Vec::new();

        for &route in chosen {
            if claim.is_value_quantified() {
                // The transcriber reaches for the general receipt anyway, and the
                // compiler refusing it is the useful part.
                if matches!(route, Route::Makers | Route::Typing)
                    && let Ok(items) = render(claim, route, true)
                {
                    out.cases.push(Case {
                        name: format!("{}__unproved", claim.name),
                        owner: format!("{}(not carried)", claim.name),
                        source: case_source(&items),
                        expect: Expect::Fail,
                    });
                }
                let why = if claim.has_hole() {
                    Refusal::Hole
                } else {
                    Refusal::ValueQuantified
                };
                out.refused.push((claim.name.clone(), why));
                continue;
            }

            if claim.has_hole() {
                out.refused.push((claim.name.clone(), Refusal::Hole));
                continue;
            }

            let owner = format!("{}_{}", claim.name, route.name());

            match render(claim, route, false) {
                Ok(items) => {
                    // The control: the shipped receipt itself.
                    out.cases.push(Case {
                        name: format!("{owner}__control"),
                        owner: owner.clone(),
                        source: case_source(&items),
                        expect: Expect::Build,
                    });

                    for (suffix, broken) in mutants(claim) {
                        if let Ok(items) = render(&broken, route, false) {
                            out.cases.push(Case {
                                name: format!("{owner}__{suffix}"),
                                owner: owner.clone(),
                                source: case_source(&items),
                                expect: Expect::Fail,
                            });
                        }
                    }

                    if !claim.type_params.is_empty() {
                        let mut source = case_source(&items);
                        let data_types = vec!["u32"; claim.type_params.len()].join(", ");
                        let _ = write!(
                            source,
                            "\n/// Not what was proved: these are data, not claims.\n\
                             fn misuse() {{\n    let _ = {}::<{data_types}>;\n}}\n",
                            claim.name
                        );
                        out.cases.push(Case {
                            name: format!("{owner}__not_a_claim"),
                            owner: owner.clone(),
                            source,
                            expect: Expect::Fail,
                        });
                    }

                    out.ledger.push((owner, claim.assumptions.clone()));
                    carried.push((route, items));
                }
                Err(why) => out.refused.push((claim.name.clone(), why)),
            }
        }

        if !carried.is_empty() {
            out.examples.push(example(claim, &carried));
        }
    }

    out
}

/// The same items, wrapped so the break-it kit can compile them on their own.
fn case_source(items: &str) -> String {
    format!("#![allow(dead_code)]\n\nuse proofcarry::claims::*;\n\n{items}")
}

fn example(claim: &Claim, carried: &[(Route, String)]) -> Example {
    let name = claim.name.clone();

    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\
         [dependencies]\nproofcarry = {{ path = \"../../crates/proofcarry\" }}\n"
    );

    let mut main = String::new();
    let _ = writeln!(main, "// @generated by carry. Do not edit.");
    let _ = writeln!(main, "// Lean: {}", claim.statement.replace('\n', " "));
    main.push_str("\n//! One proof, checked by every route that will carry it.\n\n");
    main.push_str("#![allow(dead_code)]\n\n");

    for (route, items) in carried {
        let _ = writeln!(main, "/// Route: {}.", explain(*route));
        let _ = writeln!(main, "pub mod {} {{", route.name());
        main.push_str("    use proofcarry::claims::*;\n\n");
        for line in items.lines() {
            if line.is_empty() {
                main.push('\n');
            } else {
                let _ = writeln!(main, "    {line}");
            }
        }
        main.push_str("}\n\n");
    }

    let message = format!("{name} — {}", claim.statement.replace('\n', " "));
    let _ = writeln!(main, "fn main() {{");
    let _ = writeln!(main, "    println!(\"{{}}\", \"{}\");", rust_str(&message));
    let _ = writeln!(main, "}}");

    Example {
        name,
        manifest,
        main,
        routes: carried.iter().map(|(r, _)| *r).collect(),
    }
}

// --- rendering ------------------------------------------------------------

/// The receipt items, with no wrapper. The wrapper differs by container — an
/// example crate module or a break-it test — so it is not the receipt's business.
fn render(claim: &Claim, route: Route, attempt: bool) -> Result<String, Refusal> {
    let goal = shape(&claim.goal, route, attempt)?;

    let mut generics: Vec<String> = claim.type_params.iter().map(|v| camel(v)).collect();
    if attempt {
        for p in &claim.params {
            if matches!(p.ty, Shape::Nat(_)) {
                generics.push(camel(&p.name));
            }
        }
    }

    let mut items = String::new();

    if claim.params.is_empty() {
        let body = if attempt {
            "Same::refl()".to_string()
        } else {
            proof(&claim.proof)?
        };
        let _ = write!(items, "pub const RECEIPT: {goal} = {body};\n");
        return Ok(items);
    }

    let mut args = Vec::new();
    for p in &claim.params {
        args.push(format!("{}: {}", p.name, shape(&p.ty, route, attempt)?));
    }

    // Every claim is about claims, never about data: `P` and `Q` come from
    // `P Q : Prop` on the Lean side, so the receipt refuses to be instantiated at
    // anything that is not a claim.
    let mut bounds: Vec<String> = claim
        .type_params
        .iter()
        .map(|v| format!("{}: Claim", camel(v)))
        .collect();
    if attempt {
        // The unproved attempt needs the solver bounds it would have needed.
        for (a, b) in sum_bounds(&claim.goal) {
            bounds.push(format!("{a}: Sum<{b}>"));
        }
    }

    let where_tail = if bounds.is_empty() {
        String::new()
    } else {
        let mut clause = String::from("\nwhere\n");
        for bound in &bounds {
            let _ = writeln!(clause, "    {bound},");
        }
        clause
    };

    let bare = if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    };

    // The unproved attempt is what the transcriber would have reached for, which
    // is reflexivity — and the compiler refusing it is the useful part.
    let body = if attempt {
        "Same::refl()".to_string()
    } else {
        proof(&claim.proof)?
    };

    let _ = write!(
        items,
        "pub fn {}{bare}({}) -> {goal}{where_tail} {{\n    {body}\n}}\n",
        claim.name,
        args.join(", "),
    );

    Ok(items)
}

fn shape(s: &Shape, route: Route, attempt: bool) -> Result<String, Refusal> {
    match s {
        Shape::Var(v) => Ok(camel(v)),
        Shape::Nat(n) => Ok(match route {
            Route::Count if !attempt => nat_count(n),
            _ => nat_makers(n),
        }),
        Shape::Same(l, r) => {
            if route == Route::Typing {
                return Err(Refusal::RouteUnsupported(
                    "sameness has no typing route; use makers or count".into(),
                ));
            }
            let render_nat = |n: &Nat| {
                if route == Route::Count && !attempt {
                    nat_count(n)
                } else {
                    nat_makers(n)
                }
            };
            Ok(format!("Same<{}, {}>", render_nat(l), render_nat(r)))
        }
        Shape::And(a, b) => Ok(format!(
            "And<{}, {}>",
            shape(a, route, attempt)?,
            shape(b, route, attempt)?
        )),
        Shape::Or(a, b) => Ok(format!(
            "Or<{}, {}>",
            shape(a, route, attempt)?,
            shape(b, route, attempt)?
        )),
        Shape::Refutes(_) => Err(Refusal::RouteUnsupported(
            "negation has no receipt shape yet; a proof of \u{00ac}P needs a type, not a trait"
                .into(),
        )),
    }
}

fn proof(p: &Proof) -> Result<String, Refusal> {
    match p {
        Proof::Refl => Ok("Same::refl()".into()),
        Proof::Var(v) => Ok(v.clone()),
        Proof::Take { part, of } => Ok(format!("{}.{}", proof(of)?, part)),
        Proof::Maker { name, parts } => match name.as_str() {
            "And.intro" | "And.mk" => Ok(format!(
                "And {{ left: {}, right: {} }}",
                proof(parts.first().ok_or_else(|| missing("And.intro", 2))?)?,
                proof(parts.get(1).ok_or_else(|| missing("And.intro", 2))?)?
            )),
            "Or.inl" => Ok(format!("Or::Left({})", proof(one(parts, "Or.inl")?)?)),
            "Or.inr" => Ok(format!("Or::Right({})", proof(one(parts, "Or.inr")?)?)),
            other => Err(Refusal::RouteUnsupported(format!(
                "no maker rule for `{other}`"
            ))),
        },
        Proof::Hole => Err(Refusal::Hole),
    }
}

fn one<'a>(parts: &'a [Proof], maker: &str) -> Result<&'a Proof, Refusal> {
    parts
        .first()
        .ok_or_else(|| Refusal::RouteUnsupported(format!("`{maker}` has no parts")))
}

fn missing(maker: &str, want: usize) -> Refusal {
    Refusal::RouteUnsupported(format!("`{maker}` needs {want} parts"))
}

// --- numbers --------------------------------------------------------------

fn nat_makers(n: &Nat) -> String {
    match n {
        Nat::Lit(k) => numeral(*k),
        Nat::Var(v) => camel(v),
        Nat::Succ(x) => format!("Succ<{}>", nat_makers(x)),
        Nat::Add(a, b) => format!("<{} as Sum<{}>>::Out", nat_makers(a), nat_makers(b)),
    }
}

fn nat_count(n: &Nat) -> String {
    match n {
        Nat::Lit(k) => format!("Count<{k}>"),
        Nat::Var(v) => format!("Count<{}>", camel(v)),
        Nat::Succ(x) => format!("Count<{{ {} + 1 }}>", nat_expr(x)),
        Nat::Add(a, b) => format!("Count<{{ {} + {} }}>", nat_expr(a), nat_expr(b)),
    }
}

fn nat_expr(n: &Nat) -> String {
    match n {
        Nat::Lit(k) => k.to_string(),
        Nat::Var(v) => camel(v),
        Nat::Succ(x) => format!("{} + 1", nat_expr(x)),
        Nat::Add(a, b) => format!("{} + {}", nat_expr(a), nat_expr(b)),
    }
}

fn numeral(k: u64) -> String {
    match k {
        0 => "Zero".into(),
        1 => "One".into(),
        2 => "Two".into(),
        3 => "Three".into(),
        4 => "Four".into(),
        5 => "Five".into(),
        k => {
            let mut s = String::from("Zero");
            for _ in 0..k {
                s = format!("Succ<{s}>");
            }
            s
        }
    }
}

/// Pairs of value parameters that the goal adds together.
fn sum_bounds(shape: &Shape) -> Vec<(String, String)> {
    fn walk(shape: &Shape, out: &mut Vec<(String, String)>) {
        match shape {
            Shape::And(a, b) | Shape::Or(a, b) => {
                walk(a, out);
                walk(b, out);
            }
            Shape::Refutes(a) => walk(a, out),
            Shape::Same(l, r) => {
                for n in [l, r] {
                    if let Nat::Add(a, b) = n
                        && let (Nat::Var(a), Nat::Var(b)) = (&**a, &**b)
                    {
                        out.push((camel(a), camel(b)));
                    }
                }
            }
            Shape::Var(_) | Shape::Nat(_) => {}
        }
    }
    let mut out = Vec::new();
    walk(shape, &mut out);
    out.sort();
    out.dedup();
    out
}

// --- broken variants ------------------------------------------------------

/// Deliberately false versions of the same claim, each of which must fail to build.
fn mutants(claim: &Claim) -> Vec<(String, Claim)> {
    let mut out = Vec::new();

    match &claim.goal {
        Shape::Same(l, r) => {
            let mut wrong = claim.clone();
            wrong.goal = Shape::Same(l.clone(), bump(r));
            out.push(("wrong_goal".to_string(), wrong));

            if matches!(l, Nat::Add(..)) || matches!(r, Nat::Add(..)) {
                let mut forgot = claim.clone();
                forgot.goal = Shape::Same(drop_add(l), (*r).clone());
                out.push(("forgot_step".to_string(), forgot));
            }
        }
        Shape::And(a, b) | Shape::Or(a, b) => {
            let mut swapped = claim.clone();
            swapped.goal = match &claim.goal {
                Shape::Or(..) => Shape::Or(b.clone(), a.clone()),
                _ => Shape::And(b.clone(), a.clone()),
            };
            out.push(("swapped_goal".to_string(), swapped));

            if !claim.params.is_empty() {
                let mut dropped = claim.clone();
                dropped.params.clear();
                out.push(("dropped_assumption".to_string(), dropped));
            }
        }
        _ => {}
    }

    out
}

fn bump(n: &Nat) -> Nat {
    match n {
        Nat::Lit(k) => Nat::Lit(k + 1),
        other => Nat::Add(Box::new(other.clone()), Box::new(Nat::Lit(1))),
    }
}

fn drop_add(n: &Nat) -> Nat {
    match n {
        Nat::Add(a, _) => (**a).clone(),
        other => other.clone(),
    }
}

// --- names ----------------------------------------------------------------

/// `and_symm` -> `AndSymm`, `P` -> `P`, `a` -> `A`.
fn camel(s: &str) -> String {
    let mut out = String::new();
    let mut upper = true;
    for ch in s.chars() {
        if ch == '_' || ch == '.' || ch == '\'' {
            upper = true;
            continue;
        }
        if upper {
            out.extend(ch.to_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() {
        out.push('T');
    }
    out
}

/// Escape what a Rust string literal cannot take literally.
fn rust_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            other => out.push(other),
        }
    }
    out
}
