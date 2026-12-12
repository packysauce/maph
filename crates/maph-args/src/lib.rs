//! The `#[maph]` attribute grammar, as values.
//!
//! This crate exists for one reason: **a `proc-macro = true` crate may export macros and nothing else.** The
//! grammar of `#[maph(...)]` -- which keys exist, which are positional, which are repeated -- was therefore locked
//! inside `maph-macros`, reachable by the compiler and by nobody else. The binary that *scaffolds* items had to
//! describe the same grammar a second time, in prose, with a test that grepped the macro's source for arm names.
//!
//! Moving the darling structs here makes the grammar a value: `maph shapes --skeleton` can parse what it prints, and
//! `maph new` can refuse to write an item the macro would reject, instead of writing it and letting the build say so.
//!
//! The split is forced by the crate-type rule, not chosen: a normal crate may depend on a proc-macro crate for its
//! macros but not for its items, so the shared part has to live below both.

use quote::quote;

/// Re-exported so a caller can bring `FromMeta` into scope without its own `darling` dependency.
pub use darling;

/// The `shader(..)` group: the facts a GLSL row needs that the body does not carry.
#[derive(darling::FromMeta)]
pub struct ShaderArgs {
    /// The registry row this body belongs to. Defaults to the item's own name, which is what a merged node wants.
    #[darling(default)]
    pub node: Option<String>,
    /// The approximation bound, when the body is the numeric definition rather than a restatement of one.
    #[darling(default)]
    pub error: Option<String>,
    /// The ceiling a `while` renders as, since GLSL ES 1.00 has no `while` and every `for` needs a constant bound.
    #[darling(default)]
    pub ceil: Option<u32>,
    /// Names of `#[glsl]` constants this body uses, which the call walk cannot see. `deps = "PI"`.
    #[darling(default, multiple)]
    pub deps: Vec<String>,
}

/// The arguments of `#[maph]`.
///
/// Parsed with `darling`'s `FromMeta`, which is the **attribute** entry point. `FromDeriveInput` would be
/// derive-only, and `#[maph]` has to sit on items that are not derives.
///
/// Unknown keys are an error on purpose: an argument that arrives before the stage that reads it should fail
/// loudly rather than be silently ignored.
#[derive(darling::FromMeta)]
pub struct MathArgs {
    /// A **plain function** gets a registry row and no shape of its own: `#[maph(plain = true)]` on an ordinary
    /// `const fn` puts it in the function graph, so calls to it are edges, without inventing an `At` type it does not
    /// return.
    #[darling(default)]
    pub plain: Option<bool>,
    /// A **conservation law** stated by this claim: `conserved(quantity = "...", over = "...", equals = "...")`.
    #[darling(default)]
    pub conserved: Option<ConservedArgs>,
    /// The sentence the claim says, for the generated tables.
    #[darling(default)]
    pub says: Option<String>,
    /// The claim's name, when it differs from the type's.
    #[darling(default)]
    pub name: Option<String>,
    /// Damaged siblings of a function-shaped claim, each of which should be caught.
    #[darling(default, multiple, rename = "fault")]
    pub faults: Vec<FaultArgs>,
    /// Declares the type as a **tool** rather than a claim.
    ///
    /// The presence of `tool(..)` switches the emission: a tool is a marker type, not a proposition, so it gets a
    /// registry entry instead of the four claim impls. One macro, two modes, decided by what the caller wrote.
    #[darling(default)]
    pub tool: Option<ToolArgs>,
    /// A unit struct's input sockets, `Name:Connector` separated by `;`.
    ///
    /// Writing them **is** the declaration: a claim has no sockets, so a unit struct carrying `inputs`/`outputs` is
    /// a node kind with no body to derive from. A function definition needs neither -- its parameters and return are
    /// the sockets -- so it is a node kind by its shape alone.
    #[darling(default)]
    pub inputs: Option<String>,
    /// A unit struct's output sockets, `Name:Connector` separated by `;`.
    ///
    /// Writing them **is** the declaration: a claim has no sockets, so a unit struct carrying `inputs`/`outputs` is
    /// a node kind with no body to derive from. A function definition needs neither -- its parameters and return are
    /// the sockets -- so it is a node kind by its shape alone.
    #[darling(default)]
    pub outputs: Option<String>,
    /// Emit this function's **shader rows** as well: `shader(node = "…", error = "…", ceil = 1024, deps = "PI")`.
    ///
    /// The same rendering `#[glsl]` does, from the same [`crate::glsl::fn_rows`], so a body that carries both does not
    /// get two implementations. `node` defaults to the function's own name -- the row already knows which item it
    /// belongs to -- and `domain` is gone: a numeric range is a **bound**, and Rust cannot put one on a value
    /// parameter, so a range that matters is pinned by a claim instead of claimed by a string.
    #[darling(default)]
    pub shader: Option<ShaderArgs>,
    /// Declares the type as a **forage rider** rather than a claim.
    ///
    /// The axis is read from the marker's const parameters, not from this attribute:
    /// `struct Nv0073<const LO: u32 = 0x730000, const HI: u32 = 0x7317ff, const BUDGET: u64 = 4096, const STRIDE: u32 = 32>;`
    /// emits `impl Probe` and one `ProbeSpec` row so `maph forage nv0073` can construct and run it.
    #[darling(default)]
    pub probe: darling::util::Flag,
    /// The claim's **Lean statement**, and the proof term that discharges it.
    #[darling(default)]
    pub lean: Option<LeanArgs>,
    /// The source this claim rests on, when it has one.
    #[darling(default)]
    pub cite: Option<CiteArgs>,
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
    pub const_check: bool,
    /// This is **vocabulary**, not a claim: it has operations and a name but no `witness()` to check.
    ///
    /// A registered type with no witness looks exactly like a checked claim in the registry, and that is a lie of
    /// presentation. Marking it a model makes `maph claims` able to count the difference.
    #[darling(default)]
    pub model: bool,
    /// This trait is a **marker**: it names a property and carries no associated item, so its impls are the arithmetic.
    ///
    /// Required on a bodiless trait and refused on one with items, because the two are different objects and the crate's
    /// rule is that a check which cannot fail is decoration. A marker bound is still worth having — `where
    /// GammaAtWhole<N>: WholeGammaAt` is `E0277` when the impl is missing, which no string can give you — but it must
    /// say out loud that the proof is in the impl.
    #[darling(default)]
    pub marker: bool,
    /// What the claim is about, as a **marker type** (`subject = Physics`).
    ///
    /// A type rather than a string, so a wrong subject is a compile error and `Metadata<Domain = Physics>` is a bound
    /// somebody can actually write. The default is the module's subject, supplied by the report; the mark is for the
    /// claims that disagree with their neighbours.
    #[darling(default)]
    pub subject: Option<syn::Path>,
    /// An implemented product that the crate deliberately does **not** name.
    ///
    /// A refusal is a judgement, but it belongs on the impl it is about rather than in a table elsewhere: the product
    /// exists, the crate declines to give it a second name, and one attribute says both.
    #[darling(default)]
    pub refused: bool,
    // --- the function node's arguments, folded in from the retired `#[maph]` ---
    //
    // One attribute, and the **item's shape** decides which half of these it may use: a `fn` with arguments and a
    // return is a node and reads all five, a struct is a claim and reads none of them. `tex` on a struct is an error,
    // not a field nobody reads.
    /// The function as LaTeX. Defaults to `\operatorname{name}(args)`.
    #[darling(default)]
    pub tex: Option<String>,
    /// The function as Typst. Defaults to `op("name")(args)`.
    #[darling(default)]
    pub typst: Option<String>,
    /// The equation that defines it, as LaTeX. Empty means the node prints as its application.
    #[darling(default)]
    pub definition: Option<String>,
    /// The same equation as Typst.
    #[darling(default)]
    pub definition_typst: Option<String>,
    /// The rules that define a function node.
    #[darling(default, multiple, rename = "rule")]
    pub rules: Vec<RuleArgs>,
}

impl MathArgs {
    /// Did the caller write an argument only a **node** understands?
    ///
    /// The shape of the item decides most of the dispatch, but these five are unambiguous: a claim has no rendering
    /// and no rules, so seeing one is the author telling us which reading they meant.
    pub fn declares_a_node(&self) -> bool {
        self.tex.is_some()
            || self.typst.is_some()
            || self.definition.is_some()
            || self.definition_typst.is_some()
            || !self.rules.is_empty()
    }

    /// And the reverse, so a struct carrying `tex` is refused rather than silently ignored.
    pub fn node_arguments(&self) -> Option<&'static str> {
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
pub struct CiteArgs {
    pub authors: String,
    pub year: String,
    pub title: String,
    #[darling(default)]
    pub venue: Option<String>,
}

/// A `lean(prop = "...", by = "...", body = "...")` declaration: a proposition in Lean syntax, the tactic that
/// closes it, and — when the proposition names a function the crate defines — the Lean `def` itself.
///
/// `body` is not the `definition` slot: that one holds the TeX a page prints, and 34 nodes use it. A statement about
/// a computation needs the computation *in the file the kernel reads*, which is this.
#[derive(darling::FromMeta)]
pub struct LeanArgs {
    pub prop: String,
    pub by: String,
    #[darling(default)]
    pub body: String,
}

/// A `conserved(quantity = "...", over = "...", equals = "...")` declaration.
#[derive(darling::FromMeta)]
pub struct ConservedArgs {
    pub quantity: String,
    pub over: String,
    pub equals: String,
}

/// A `tool(name = "...", have = "...", needs = [..])` declaration.
#[derive(darling::FromMeta)]
pub struct ToolArgs {
    pub name: String,
    pub have: String,
    /// `needs = ["a", "b"]`. Darling has no `FromMeta` for a `Vec`, so the list is read as a single string and
    /// split here -- one place, and it refuses a name containing the separator rather than guessing.
    #[darling(default)]
    pub needs: Option<String>,
    /// This tool has **no name yet**: the result it needs is not known, only that it is needed.
    ///
    /// "Theorems A and B" is not a title, it is a placeholder for a result nobody has named. Saying so is
    /// information: the map is then reporting that the mathematics is missing, not that the work is unstarted.
    #[darling(default)]
    pub unnamed: bool,
}
/// One `fault("label", path)` entry: a sibling that should fail where the statement holds.
///
/// Parsed by hand rather than derived, because the form is **positional** -- a label then a path -- and `darling`'s
/// derive reads named fields. Both halves are held as text: the label as written, and the path as its token
/// spelling, which is parsed once where the token stream is built. Making `syn::Path` a `darling` type for one
/// position would be a dependency the rest of this file does not need.
pub struct FaultArgs {
    pub label: String,
    pub path: String,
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
/// One `rule("…", "…")` or `rule("…", "…", "ClaimName")` inside a `#[maph]`.
///
/// The third argument names the **claim** that checks the formula. Two arguments means the rule is still prose, and
/// that is a fact worth being able to count.
pub struct RuleArgs {
    pub says: String,
    pub status: String,
    pub claim: Option<String>,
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

/// Does this item's `#[maph(...)]` parse with the grammar the macro uses?
///
/// The whole check lives here because the parsers do: the binary may be built against a different `syn`, and a
/// `syn::Meta` from one instance is not a `syn::Meta` from the other. Taking text and returning a message keeps the
/// boundary at strings, which both crates spell the same way.
pub fn check_attribute(item: &str) -> Result<(), String> {
    use darling::FromMeta;

    let file: syn::File = syn::parse_str(item).map_err(|error| format!("not Rust: {error}"))?;
    let attributes = match file.items.first() {
        Some(syn::Item::Struct(item)) => &item.attrs,
        Some(syn::Item::Enum(item)) => &item.attrs,
        Some(syn::Item::Fn(item)) => &item.attrs,
        Some(syn::Item::Impl(item)) => &item.attrs,
        Some(_) => return Err("the first item is not a struct, enum, fn or impl".into()),
        None => return Err("the item list is empty".into()),
    };
    let attribute = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("maph"))
        .ok_or_else(|| "there is no #[maph] attribute".to_string())?;
    // A bare `#[maph]` is a *path*, not a list: the macro accepts it (every argument defaults), and darling's
    // `from_meta` refuses a path. Check it the way the macro does -- as an empty list.
    let check = match &attribute.meta {
        syn::Meta::Path(_) => MathArgs::from_list(&[]),
        meta => MathArgs::from_meta(meta),
    };
    check
        .map(|_| ())
        .map_err(|error| format!("the macro would refuse this attribute: {error}"))
}
