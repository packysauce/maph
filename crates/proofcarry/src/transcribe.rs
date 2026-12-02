//! Written form in, example crates out.
//!
//! One claim becomes one example crate: a small runnable program whose
//! compilation is the proof. A claim carried by more than one route gets one
//! module per route, so the same claim is checked by more than one checker side
//! by side.
//!
//! Every receipt is a `const fn`, so it can be used while compiling. Every receipt
//! is accompanied by broken variants that must *not* build, and by a control that
//! must build — without the control, a broken kit makes every broken variant look
//! killed.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::sheet::{Claim, Nat, Proof, Refusal, Shape, Sheet};

/// One way of carrying a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Route {
    /// A claim about structure, handed to the typechecker as a value of a type.
    Typing,
    /// A claim about numbers, handed to the compiler's own arithmetic.
    Numbers,
}

impl Route {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "typing" => Some(Route::Typing),
            "numbers" => Some(Route::Numbers),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Route::Typing => "typing",
            Route::Numbers => "numbers",
        }
    }
}

fn explain(route: Route) -> &'static str {
    match route {
        Route::Typing => "the typechecker, as a value of a type",
        Route::Numbers => "the compiler's own arithmetic, at compile time",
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
    /// What the claim says, hashed. Identity by content, not by name.
    pub fingerprint: u128,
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

/// What one route managed to write.
struct Rendered {
    items: String,
    goal: String,
    /// True when the receipt takes no arguments, so it can be called in a constant.
    callable: bool,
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

        let mut carried: Vec<(Route, Rendered)> = Vec::new();

        for &route in chosen {
            if claim.is_value_quantified() {
                // The transcriber reaches for the general receipt anyway, and the
                // compiler refusing it is the useful part.
                if let Ok(rendered) = render(claim, route, true) {
                    out.cases.push(Case {
                        name: format!("{}__unproved", claim.name),
                        owner: format!("{}(not carried)", claim.name),
                        source: case_source(&rendered.items),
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
                Ok(rendered) => {
                    // The control: the shipped receipt itself.
                    out.cases.push(Case {
                        name: format!("{owner}__control"),
                        owner: owner.clone(),
                        source: case_source(&rendered.items),
                        expect: Expect::Build,
                    });

                    for (suffix, broken) in mutants(claim) {
                        if let Ok(broken) = render(&broken, route, false) {
                            out.cases.push(Case {
                                name: format!("{owner}__{suffix}"),
                                owner: owner.clone(),
                                source: case_source(&broken.items),
                                expect: Expect::Fail,
                            });
                        }
                    }

                    if !claim.type_params.is_empty() {
                        let mut source = case_source(&rendered.items);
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
                    carried.push((route, rendered));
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

fn example(claim: &Claim, carried: &[(Route, Rendered)]) -> Example {
    let name = claim.name.clone();

    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\
         [dependencies]\nproofcarry = {{ path = \"../../crates/proofcarry\" }}\n"
    );

    let mut main = String::new();
    let _ = writeln!(main, "// @generated by carry. Do not edit.");
    let _ = writeln!(main, "// Lean: {}", claim.statement.replace('\n', " "));
    main.push_str("\n//! One proof, checked by every route that will carry it.\n\n");
    main.push_str("#![allow(dead_code)]\n\nuse proofcarry::claims::*;\n\n");

    for (route, rendered) in carried {
        let _ = writeln!(main, "/// Route: {}.", explain(*route));
        let _ = writeln!(main, "pub mod {} {{", route.name());
        main.push_str("    use proofcarry::claims::*;\n\n");
        for line in rendered.items.lines() {
            if line.is_empty() {
                main.push('\n');
            } else {
                let _ = writeln!(main, "    {line}");
            }
        }
        if rendered.callable {
            // Calling it in a constant is what makes the receipt compile-time in
            // practice rather than only in principle.
            let _ = writeln!(main);
            let _ = writeln!(main, "    /// The receipt, evaluated while compiling.");
            let _ = writeln!(
                main,
                "    pub const RECEIPT: {} = {}();",
                rendered.goal, claim.name
            );
        }
        main.push_str("}\n\n");
    }

    let message = format!("{name} — {}", claim.statement.replace('\n', " "));
    let _ = writeln!(main, "fn main() {{");
    let _ = writeln!(main, "    println!(\"{{}}\", \"{}\");", rust_str(&message));
    if carried.iter().any(|(route, _)| *route == Route::Numbers) {
        let claim_type = camel(&claim.name);
        let _ = writeln!(
            main,
            "    println!(\"  {{:?}} = {{:?}}\", numbers::{claim_type}::LEFT, numbers::{claim_type}::RIGHT);"
        );
    }
    let _ = writeln!(main, "}}");

    Example {
        name,
        fingerprint: fingerprint(&canonical(&claim.goal)),
        manifest,
        main,
        routes: carried.iter().map(|(r, _)| *r).collect(),
    }
}

// --- identity -------------------------------------------------------------

/// The claim as text, the same whichever route carries it. This is what gets
/// hashed: a statement that changes shape changes its fingerprint, even if it keeps
/// its name.
fn canonical(shape: &Shape) -> String {
    match shape {
        Shape::Var(v) => format!("var({v})"),
        Shape::Nat(n) => canonical_nat(n),
        Shape::And(a, b) => format!("and({}, {})", canonical(a), canonical(b)),
        Shape::Or(a, b) => format!("or({}, {})", canonical(a), canonical(b)),
        Shape::Refutes(a) => format!("not({})", canonical(a)),
        Shape::Same(l, r) => format!("same({}, {})", canonical_nat(l), canonical_nat(r)),
    }
}

fn canonical_nat(n: &Nat) -> String {
    match n {
        Nat::Lit(k) => format!("lit({k})"),
        Nat::Var(v) => format!("var({v})"),
        Nat::Succ(x) => format!("succ({})", canonical_nat(x)),
        Nat::Add(a, b) => format!("add({}, {})", canonical_nat(a), canonical_nat(b)),
    }
}

/// FNV-1a over the canonical text. Not a security hash: this is identity, so that
/// the same claim is the same claim across runs, and a changed claim says so.
/// The width and the algorithm are the ones the record store already uses.
fn fingerprint(text: &str) -> u128 {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

    let mut hash = OFFSET;
    for byte in text.as_bytes() {
        hash ^= *byte as u128;
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

fn stamped(items: String, claim: &Claim) -> String {
    let stamp = fingerprint(&canonical(&claim.goal));
    format!(
        "/// Identifies this claim by what it says, not by what it is called.\n\
         pub const FINGERPRINT: u128 = 0x{stamp:032x};\n\n{items}"
    )
}

// --- rendering ------------------------------------------------------------

/// The receipt, with no wrapper. The wrapper differs by container — an example
/// crate module or a break-it test — so it is not the receipt's business.
fn render(claim: &Claim, route: Route, attempt: bool) -> Result<Rendered, Refusal> {
    if attempt {
        return attempt_receipt(claim, route);
    }

    match route {
        Route::Numbers => {
            let Shape::Same(left, right) = &claim.goal else {
                return Err(Refusal::RouteUnsupported(
                    "a `numbers` claim must be about numbers".into(),
                ));
            };
            let goal = shape(&claim.goal, route)?;
            let claim_type = camel(&claim.name);

            let mut items = String::new();
            let _ = writeln!(
                items,
                "/// The claim, as a type: declared once, never instantiated."
            );
            let _ = writeln!(items, "pub struct {claim_type};");
            let _ = writeln!(items);
            let _ = writeln!(items, "impl Sheet for {claim_type} {{");
            let _ = writeln!(items, "    /// The left side, as a node.");
            let _ = writeln!(items, "    const LEFT: Node = {};", node(left)?);
            let _ = writeln!(items);
            let _ = writeln!(items, "    /// The right side, as a node.");
            let _ = writeln!(items, "    const RIGHT: Node = {};", node(right)?);
            let _ = writeln!(items, "}}");
            let _ = writeln!(items);
            let _ = writeln!(items, "/// Both sides come to the same number.");
            let _ = writeln!(
                items,
                "pub const RECEIPT: SameNumber<{{ {claim_type}::LEFT_VALUE }}, {{ {claim_type}::RIGHT_VALUE }}> = SameNumber::refl();"
            );

            Ok(Rendered {
                items: stamped(items, claim),
                goal,
                callable: false,
            })
        }
        Route::Typing => {
            let goal = shape(&claim.goal, route)?;

            let generics: Vec<String> = claim.type_params.iter().map(|v| camel(v)).collect();
            let mut args = Vec::new();
            for p in &claim.params {
                args.push(format!("{}: {}", p.name, shape(&p.ty, route)?));
            }

            let bare = if generics.is_empty() {
                String::new()
            } else {
                format!("<{}>", generics.join(", "))
            };

            let where_tail = if claim.type_params.is_empty() {
                String::new()
            } else {
                let mut clause = String::from("\nwhere\n");
                for v in &claim.type_params {
                    let _ = writeln!(clause, "    {}: Claim,", camel(v));
                }
                clause
            };

            let body = proof(&claim.proof)?;
            let items = format!(
                "pub const fn {}{bare}({}) -> {goal}{where_tail} {{\n    {body}\n}}\n",
                claim.name,
                args.join(", "),
            );

            Ok(Rendered {
                items: stamped(items, claim),
                goal,
                callable: claim.params.is_empty(),
            })
        }
    }
}

/// What the transcriber would have reached for if the claim were finished: a
/// receipt as general as the claim, which is exactly where the compiler runs out
/// of road.
fn attempt_receipt(claim: &Claim, route: Route) -> Result<Rendered, Refusal> {
    let goal = shape(&claim.goal, route)?;

    let mut generics: Vec<String> = claim.type_params.iter().map(|v| camel(v)).collect();
    for p in &claim.params {
        if matches!(p.ty, Shape::Nat(_)) {
            generics.push(format!("const {}: usize", camel(&p.name)));
        }
    }

    let mut bounds: Vec<String> = claim
        .type_params
        .iter()
        .map(|v| format!("{}: Claim", camel(v)))
        .collect();

    let bare = if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    };

    let where_tail = if bounds.is_empty() {
        String::new()
    } else {
        let mut clause = String::from("\nwhere\n");
        for bound in &bounds {
            let _ = writeln!(clause, "    {bound},");
        }
        bounds.clear();
        clause
    };

    let items = format!(
        "pub const fn {}{bare}() -> {goal}{where_tail} {{\n    SameNumber::refl()\n}}\n",
        claim.name,
    );

    Ok(Rendered {
        items: stamped(items, claim),
        goal,
        callable: false,
    })
}

fn shape(s: &Shape, route: Route) -> Result<String, Refusal> {
    match s {
        Shape::Var(v) => {
            if route != Route::Typing {
                return Err(Refusal::RouteUnsupported(
                    "a claim about structure has no `numbers` route; use `typing`".into(),
                ));
            }
            Ok(camel(v))
        }
        Shape::Nat(_) => Err(Refusal::RouteUnsupported(
            "a bare number is a value, not a claim".into(),
        )),
        Shape::Same(l, r) => {
            if route != Route::Numbers {
                return Err(Refusal::RouteUnsupported(
                    "a claim about numbers has no `typing` route; use `numbers`".into(),
                ));
            }
            Ok(format!("SameNumber<{}, {}>", number(l), number(r)))
        }
        Shape::And(a, b) => {
            if route != Route::Typing {
                return Err(Refusal::RouteUnsupported(
                    "a claim about structure has no `numbers` route; use `typing`".into(),
                ));
            }
            Ok(format!("And<{}, {}>", shape(a, route)?, shape(b, route)?))
        }
        Shape::Or(a, b) => {
            if route != Route::Typing {
                return Err(Refusal::RouteUnsupported(
                    "a claim about structure has no `numbers` route; use `typing`".into(),
                ));
            }
            Ok(format!("Or<{}, {}>", shape(a, route)?, shape(b, route)?))
        }
        Shape::Refutes(_) => Err(Refusal::RouteUnsupported(
            "negation has no receipt shape yet; a proof of ¬P needs a type, not a trait".into(),
        )),
    }
}

fn proof(p: &Proof) -> Result<String, Refusal> {
    match p {
        Proof::Refl => Ok("SameNumber::refl()".into()),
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

/// A number in a const generic position. Bare literals need no braces; anything
/// larger is an expression and does.
fn number(n: &Nat) -> String {
    match n {
        Nat::Lit(k) => k.to_string(),
        other => format!("{{ {} }}", number_expr(other)),
    }
}

fn number_expr(n: &Nat) -> String {
    match n {
        Nat::Lit(k) => k.to_string(),
        Nat::Var(v) => camel(v),
        Nat::Succ(x) => format!("{} + 1", number_expr(x)),
        Nat::Add(a, b) => format!("{} + {}", number_expr(a), number_expr(b)),
    }
}

/// A number, as a tree of sums.
fn node(n: &Nat) -> Result<String, Refusal> {
    match n {
        Nat::Lit(k) => Ok(format!("Node::Number({k})")),
        Nat::Succ(x) => Ok(format!("Node::Sum(&{}, &Node::Number(1))", node(x)?)),
        Nat::Add(a, b) => Ok(format!("Node::Sum(&{}, &{})", node(a)?, node(b)?)),
        Nat::Var(_) => Err(Refusal::RouteUnsupported(
            "a node cannot be built from a name that is not a number yet".into(),
        )),
    }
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
