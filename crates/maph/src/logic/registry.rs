//! Every claim, tool and type registers itself at link time, so there is no list to keep.
//!
//! # Why a link-time registry
//!
//! A hand-maintained list is the one thing this crate keeps deleting: it drifts the moment something is added and
//! nobody remembers the file. [`inventory`] solves that properly -- each `#[maph]` or `#[derive(Refs)]` contributes a
//! static, the linker collects them, and nothing has to be edited when a claim, a tool or a type appears.
//!
//! ```text
//!   #[maph]              a claim, or a tool: the four impls and a ClaimSpec, or a ToolSpec
//!   #[maph(fault(..))]   plus a FuzzSpec, because a claim written as a function has a callable mirror
//!   #[derive(Refs)]      a data type: a TypeSpec whose refs are read off its own fields
//! ```
//!
//! # Three populations, deliberately separate
//!
//! A **claim** is a proposition with a witness; a **tool** is a technique on the map; a **type** is what something is
//! made of. They overlap but they are not the same set, and conflating them is how `maph style` came to count things
//! that were not claims. The counts are printed rather than assumed, because presence is a `submit!` and absence is
//! silence.
//!
//! # What the registry does not buy, said plainly
//!
//! It is complete **for the program that was linked**. A claim behind a switched-off feature is absent, and nothing
//! reports the absence.

pub use inventory;

/// A **sentence** that is not a claim type: a check written as a `const` item plus a test.
///
/// The migration off `struct TheBlahDoesABlah` moved seventy-five checks into [`crate::sentence!`], and a rule that
/// names one of them has to be able to find it. Registering the name keeps `maph` able to say what vouches for a
/// formula without a claim type existing to be that name.
///
/// # The body is the proof
///
/// A `#[maph] fn` statement is `const _: () = name();` plus a test, so a body that cannot refuse is a check that
/// checks nothing. Each of these is refused when the item expands:
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_empty_statement() {}
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_vacuous_assertion() {
///     assert!(true);
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_literal_binding() {
///     let _ = 1;
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_dead_branch() {
///     if false {}
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_empty_return() {
///     return;
/// }
///
/// fn main() {}
/// ```
///
/// A guard that is constant-false never runs its body, so an assertion behind one is not a check either:
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_unreachable_assertion() {
///     if false {
///         assert!(1 == 2);
///     }
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_never_entered_loop() {
///     while false {
///         assert!(1 == 2);
///     }
/// }
///
/// fn main() {}
/// ```
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_empty_sweep() {
///     for _ in 0..0 {
///         assert!(1 == 2);
///     }
/// }
///
/// fn main() {}
/// ```
///
/// A `for` loop is not `const` on this toolchain at all, so the last fixture is refused twice over; the empty-range
/// rule is what keeps the detector honest if that changes.
///
/// A body whose only statement is a call is enough, because the callee may assert; so is a loop or a `match` that
/// carries one, and a guard that is a real comparison is not constant-false:
///
/// ```
/// use maph_macros::maph;
///
/// #[maph]
/// fn the_borrowed_statement() {
///     let _ = maph::symbol::GammaAtHalf::witness();
/// }
///
/// #[maph]
/// fn the_guarded_statement() {
///     let limit = 3usize;
///     if limit < 4 {
///         assert!(limit == 3);
///     }
/// }
///
/// fn main() {}
/// ```
#[cfg(feature = "registry")]
pub struct SentenceSpec {
    /// The sentence, as the `const` item's identifier.
    pub name: &'static str,
    /// Which module declares it, from `module_path!`.
    pub module: &'static str,
    /// The checks it rests on, by name. A sentence can declare these as well as a claim type can, so moving a
    /// claim into a sentence does not lose its place in the graph.
    pub needs: &'static [&'static str],
    /// The source the sentence rests on, when it named one.
    ///
    /// The same slot a claim type has, and for the same reason: the migration to statements moved the checks and left
    /// this behind once, so a `cite(...)` on a statement was parsed, accepted, and dropped on the floor. A citation
    /// that disappears without an error is worse than one that fails to compile.
    pub citation: Option<&'static crate::citation::Citation>,
    /// The sentence's **Lean statement**, when it named one.
    ///
    /// The same slot a claim type carries, and it was dropped the same way the citation was: `lean(prop, by, body)`
    /// parsed on a `#[maph] fn`, compiled, and never reached the registry — so `maph lean` could not see a statement's
    /// own theorem. A statement is a proposition like any other, and `maph lean` writes one theorem per annotated row.
    pub lean: Option<(&'static str, &'static str, &'static str)>,
}

#[cfg(feature = "registry")]
inventory::collect!(SentenceSpec);

/// Every sentence, in declaration order.
#[cfg(feature = "registry")]
pub fn sentences() -> impl Iterator<Item = &'static SentenceSpec> {
    inventory::iter::<SentenceSpec>()
}

/// What a declaration from the ideal-format front end is.
#[cfg(feature = "registry")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclKind {
    /// A theorem or lemma: a root of the reachability graph.
    Claim,
    /// A statement.
    Statement,
    /// A definition: not a root by itself.
    Function,
}

/// One declaration from the ideal-format front end.
///
/// The `math!` macro emits these; the registry's own claims, statements and functions fill the same graph from
/// their existing specs. Keeping the front end's declarations in one row means the graph does not need to know
/// which syntax produced a node.
#[cfg(feature = "registry")]
pub struct DeclSpec {
    /// The declaration's name.
    pub name: &'static str,
    /// What it is.
    pub kind: DeclKind,
    /// The declarations it names, by name.
    pub calls: &'static [&'static str],
    /// Is it a root? Theorems and lemmas are; definitions are not.
    pub root: bool,
}

#[cfg(feature = "registry")]
inventory::collect!(DeclSpec);

/// Every declaration the ideal-format front end submitted.
#[cfg(feature = "registry")]
pub fn declarations() -> impl Iterator<Item = &'static DeclSpec> {
    inventory::iter::<DeclSpec>()
}

/// Is `name` a registered claim, a registered sentence, or a registered function node?
///
/// A lemma may be written in any of the three shapes, and a rule that names it has to find it in whichever one the
/// author chose. A node is a check when its body asserts and the build evaluates it; the zero-parameter nodes emit
/// `const _: () = name();`, which is what makes that true.
#[cfg(feature = "registry")]
pub fn is_checked(name: &str) -> bool {
    inventory::iter::<ClaimSpec>().any(|claim| claim.name == name)
        || inventory::iter::<SentenceSpec>().any(|sentence| sentence.name == name)
        || inventory::iter::<FunctionSpec>().any(|function| function.name == name)
}

/// One claim, as the linker holds it.
///
/// The same idea as the type registry, one layer down. A claim used to be found by grepping the source for its
/// `impl Claim` line, which works only on code a human wrote -- and `#[maph]` expands that impl, so the scan sees
/// the attribute and never the impl. So the claim **says so** instead, and the CLI walks whatever was linked.
///
/// What that costs, plainly: presence is a `submit!` and **absence is silence**. A claim with no attribute is
/// simply not counted, where the scan would have named it -- which is why the verb prints the count rather than
/// asserting a total.
///
/// # What `is_claim` and `evaluate` mean together
///
/// A row with `is_claim` but no `evaluate` is a **generic** claim: its witness needs parameters, so no harness can
/// call it, and nothing here records whether an author ever instantiated it -- an instantiation is a call site, not
/// a submission. So `maph claims` counts `checked` as the **callable** population and prints the generic one
/// beside it, rather than counting every `is_claim` row as a check that ran.
///
/// A false non-generic claim marked `const_check` fails **the build**, not a test:
///
/// ```compile_fail
/// use maph_macros::maph;
///
/// #[maph(const_check = true)]
/// pub struct OneAndOneAreThree;
///
/// impl OneAndOneAreThree {
///     pub const fn witness() -> Self {
///         assert!(1 + 1 == 3, "deliberately false");
///         Self
///     }
/// }
/// ```
pub struct ClaimSpec {
    /// The claim's name, as `#[maph]` was told it.
    pub name: &'static str,
    /// The sentence the claim says, when one was written.
    pub says: Option<&'static str>,
    /// Which module declares it, from `module_path!`.
    pub module: &'static str,
    /// The claim's Lean statement, the tactic that closes it, and the `def` the statement is about — when one was
    /// written at the claim.
    ///
    /// At the claim rather than in an export file, because a hand-kept list is what kept coverage at four: the
    /// statement has to live beside the check it is about, or nobody updates it. The third field is empty for a
    /// statement that names only what Lean already has; it carries the **Lean** body of a function the crate
    /// defines, which is not `definition` — that one holds the TeX a page prints.
    pub lean: Option<(&'static str, &'static str, &'static str)>,
    /// What the claim is about, when it said so with `subject = Marker`.
    ///
    /// `None` means the claim did not mark itself, and the reader falls back to the module's subject. The mark is
    /// a **marker type** at the source (`<Physics as Subject>::NAME`), so a typo cannot reach this string.
    pub subject: Option<&'static str>,
    /// The source the claim rests on, when it named one.
    pub citation: Option<&'static crate::citation::Citation>,
    /// Is this a claim at all, or only vocabulary? A type with no `witness()` is a model.
    pub is_claim: bool,
    /// How to **call** the claim, when it takes no parameters.
    ///
    /// `Some` for every non-generic claim, so a test can walk the registry and evaluate the whole population without
    /// naming it: the proofs are the tests. `None` for a generic claim, because a call needs a concrete parameter and
    /// only the author knows which one.
    pub evaluate: Option<fn()>,
    /// Other claims this one rests on, by name.
    ///
    /// The claim graph: an edge exists because the author wrote it, and a name that matches no claim is a finding
    /// rather than a silently dead link -- the same contract `ToolSpec::needs` has.
    pub needs: &'static [&'static str],
}

inventory::collect!(ClaimSpec);

/// Which of the registry's facts a row falls in.
///
/// `is_claim` says whether the row is a `Claim` type; `evaluate` says whether the witness takes no parameters, which
/// is the same question as whether the generated harness can call it. A row that is not a `Claim` type is still a
/// check when it is a **verdict mirror**: `#[maph] fn name(args) -> bool` with at least one `fault(..)` registers with
/// `is_claim: false` and a [`FaultSpec`], and its damaged siblings are fuzzed.
///
/// A `bool`-returning function with **no** faults still registers as a verdict, with an empty [`FaultSpec`] — the
/// macro's arm does not consult the fault list — and an empty fault list is a check with no way to be wrong. That is
/// the reason `plain = true` exists: it is the only thing that stops a helper being read as a check. A row with
/// neither a claim nor a verdict behind it is vocabulary.
///
/// Nothing in the registry records an **instantiation** -- `X::<3>::witness()` is a call site, not a submission --
/// so a generic claim cannot be counted as checked, only as a claim whose instantiation nobody can see from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimKind {
    /// A `Claim` with a witness that takes no parameters. `evaluate` is `Some`, so `generated_harness` calls it.
    Callable,
    /// A `Claim` whose witness needs parameters: evaluated only where an author writes one, which is invisible here.
    Generic,
    /// A `fn(args) -> bool` claim with damaged siblings: a check with a fuzz target, registered as a claim row but not
    /// a `Claim` type.
    Verdict,
    /// A registered name that is not a check: a model, a symbol the crate declined to prove.
    Vocabulary,
}

/// The names of the **verdict** rows, read off the fault registry.
///
/// A verdict is a `#[maph] fn(args) -> bool` with at least one `fault(..)`: a callable check with damaged siblings
/// for the fuzzer to run. A bool-returning function with no faults is not one -- `is_prime` is a plain function, and
/// sorting it into the verdicts is what made this count say 12 where 11 mirrors exist.
///
/// The fault rows are emitted whether or not `fuzz` is on, so the two builds agree. Under the fuzzer the target
/// registry is the criterion instead, and the `the_fault_rows_match_the_fuzz_targets` test keeps the two in step.
pub fn verdict_names() -> std::collections::HashSet<&'static str> {
    #[cfg(feature = "fuzz")]
    {
        inventory::iter::<FuzzSpec>()
            .filter(|spec| !spec.faults.is_empty())
            .map(|spec| spec.name)
            .collect()
    }
    #[cfg(not(feature = "fuzz"))]
    {
        inventory::iter::<FaultSpec>()
            .map(|spec| spec.name)
            .collect()
    }
}

impl ClaimKind {
    /// The bucket one registered row falls in.
    pub fn of(spec: &ClaimSpec, verdicts: &std::collections::HashSet<&str>) -> Self {
        if spec.is_claim {
            if spec.evaluate.is_some() {
                ClaimKind::Callable
            } else {
                ClaimKind::Generic
            }
        } else if verdicts.contains(spec.name) {
            ClaimKind::Verdict
        } else {
            ClaimKind::Vocabulary
        }
    }

    /// The spelling the JSON uses.
    pub const fn key(self) -> &'static str {
        match self {
            ClaimKind::Callable => "callable",
            ClaimKind::Generic => "generic",
            ClaimKind::Verdict => "verdict",
            ClaimKind::Vocabulary => "vocabulary",
        }
    }

    /// What `maph claims <phrase>` prints beside the claim.
    pub const fn sentence(self) -> &'static str {
        match self {
            ClaimKind::Callable => "callable -- the generated harness evaluates it",
            ClaimKind::Generic => {
                "generic -- evaluated only where an author instantiates it; the linker cannot see that"
            }
            ClaimKind::Verdict => {
                "verdict -- a function-shaped check with a fuzz twin, registered as a claim row"
            }
            ClaimKind::Vocabulary => "vocabulary -- a name, not a check",
        }
    }
}

/// The four populations, counted once so the verb, the report and the JSON cannot disagree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClaimCensus {
    pub callable: usize,
    pub generic: usize,
    pub verdict: usize,
    pub vocabulary: usize,
}

/// Count the registry by [`ClaimKind`].
pub fn claim_census() -> ClaimCensus {
    let verdicts = verdict_names();
    let mut census = ClaimCensus::default();
    for spec in inventory::iter::<ClaimSpec>() {
        match ClaimKind::of(spec, &verdicts) {
            ClaimKind::Callable => census.callable += 1,
            ClaimKind::Generic => census.generic += 1,
            ClaimKind::Verdict => census.verdict += 1,
            ClaimKind::Vocabulary => census.vocabulary += 1,
        }
    }
    census
}

/// One tool of the analytic toolbox, as the marker type that declares it.
///
/// The toolbox used to be a hand-written `const` array with a text file as its source, which meant *parsing text* to
/// find out what the crate contained -- the exact thing `#[maph]` exists to remove. Now a tool is a type, the registry
/// is the table, and the `const` the claims read is generated from it.
///
/// The number is **derived from the sorted name**, so nothing hands out counters and adding a tool cannot renumber
/// another one by accident. What it costs is that a rename moves a number, which is honest: the number was never a
/// fact about the tool.
#[cfg(feature = "registry")]
pub struct ToolSpec {
    /// The tool's name, which is how prerequisites refer to it.
    pub name: &'static str,
    /// How much of it is built: `whole`, `part`, `refused` or `none`.
    pub have: &'static str,
    /// What it needs, by name.
    pub needs: &'static [&'static str],
    /// This tool's name is a **placeholder**: the result it stands for has no name yet.
    pub unnamed: bool,
    /// The source the tool comes from, when it named one.
    pub citation: Option<&'static crate::citation::Citation>,
}

#[cfg(feature = "registry")]
inventory::collect!(ToolSpec);

/// Every declared tool, in the order the table numbers them: by name.
#[cfg(feature = "registry")]
pub fn tools() -> Vec<&'static ToolSpec> {
    let mut found: Vec<&'static ToolSpec> = inventory::iter::<ToolSpec>().collect();
    found.sort_by_key(|spec| spec.name);
    found
}

/// One **data type**, as the type graph holds it: what it is made of, read off its own fields.
///
/// This is the registry that answers *"what is a real number made of"* rather than *"what can I do"*. A type whose
/// refs are all primitives is an **atom**, and the atoms are the honest answer to where `Real`, `Frac` and `Period`
/// actually live in this crate.
///
/// The refs are **derived**, not declared: `#[derive(Refs)]` reads the field types, so the graph cannot claim an edge
/// a field does not have. The retired `NodeSpec` did it the other way -- refs declared, then checked against a schema --
/// and both arrangements work, but the derived one is possible here because a Rust field type is already the answer.
#[cfg(feature = "registry")]
pub struct TypeSpec {
    /// The Rust type's own name.
    pub name: &'static str,
    /// The first sentence of its doc comment: what the type is, in the author's words.
    pub says: &'static str,
    /// The type names its fields mention, deduplicated and sorted.
    pub refs: &'static [&'static str],
    /// The same edges, spelled the way the source spells them and carrying what the field's doc says.
    ///
    /// `refs` answers *what is this made of*; this answers *where* -- so the reverse question has an address to give
    /// back rather than a name. Only the derive ever has the field, its type and its doc comment in view at once,
    /// which is why all three are recorded there and nowhere else.
    pub fields: &'static [Field],
    /// Which module declares it, from `module_path!`.
    pub module: &'static str,
}

/// One edge of the type graph: a field, the type it holds, and what its doc comment says.
///
/// The doc comment is the only place a field's meaning is written, and a Rust file has nowhere else to put a
/// citation, so both are read out of it rather than asked for a second time:
///
/// - `says` -- the first sentence, in the author's words. A tool prints this instead of inventing a label.
/// - `source` -- the body of a `# Source` section. The citation.
/// - `links` -- the `[`Target`]` intra-doc links, which are the prose's own edges. `rustdoc` resolves them, so one
///   that names nothing is a lint failure rather than a dead anchor in a generated page.
pub struct Field {
    /// The Rust name the field is spelled with: `im`, `source`, `Fixed.0`.
    pub name: &'static str,
    /// The type it holds.
    pub ty: &'static str,
    /// The first sentence of its doc comment, or `""` when it has none.
    pub says: &'static str,
    /// The citation, from a `# Source` section.
    pub source: &'static str,
    /// The names its doc comment points at.
    pub links: &'static [&'static str],
}

#[cfg(feature = "registry")]
inventory::collect!(TypeSpec);

/// Every registered data type.
#[cfg(feature = "registry")]
pub fn types() -> impl Iterator<Item = &'static TypeSpec> {
    inventory::iter::<TypeSpec>()
}

/// Every registered type whose fields mention `name`.
///
/// `Refs` writes **one** edge: a type names the types its fields mention. The question a reader actually asks is
/// the other one -- *"who is already made of this"* -- and it is a scan over the same table rather than a second
/// registry. That matters: a reverse table would be one more thing that can disagree with the fields, and it cannot
/// say anything the forward edges do not already imply.
#[cfg(feature = "registry")]
pub fn contained_by(name: &str) -> Vec<&'static TypeSpec> {
    let mut holders: Vec<&'static TypeSpec> =
        types().filter(|spec| spec.refs.contains(&name)).collect();
    holders.sort_by_key(|spec| spec.name);
    holders
}

/// What a type is made of, all the way down.
///
/// The forward closure to atoms. `Refs` gives one step; a reader wants the whole descent -- `Source` is `u8`, `u32`
/// and `i64` before it is anything else -- and a cycle here would be a type that contains itself, so the walk is
/// bounded by the number of types rather than left to recurse.
#[cfg(feature = "registry")]
pub fn parts_of(name: &str) -> Vec<&'static str> {
    let all: Vec<&'static TypeSpec> = types().collect();
    let mut seen: Vec<&'static str> = Vec::new();
    let mut queue: Vec<&'static str> = vec![];
    if let Some(spec) = all.iter().find(|spec| spec.name == name) {
        queue.extend(spec.refs.iter().copied());
    }
    let mut rounds = 0usize;
    while let Some(part) = queue.pop() {
        if seen.contains(&part) {
            continue;
        }
        seen.push(part);
        if let Some(spec) = all.iter().find(|spec| spec.name == part) {
            queue.extend(spec.refs.iter().copied());
        }
        rounds += 1;
        assert!(
            rounds <= all.len() * all.len(),
            "the type graph has a cycle: a type contains itself"
        );
    }
    seen.sort_unstable();
    seen
}

/// Every type that contains `name`, however deeply.
///
/// The transitive answer to [`contained_by`]: the question "if a claim needs a complex number, what is already made
/// of one" is usually about a type two or three steps up, not the struct that names it directly.
#[cfg(feature = "registry")]
pub fn reaches(name: &str) -> Vec<&'static str> {
    let all: Vec<&'static TypeSpec> = types().collect();
    let mut seen: Vec<&'static str> = Vec::new();
    // The seed is a plain `&str`, not a registered name: `i64` has no `TypeSpec` and "who is made of `i64`" is a
    // perfectly good question. Only the discovered names come back `'static`, because they come from the table.
    let mut frontier: Vec<String> = vec![name.to_string()];
    let mut rounds = 0usize;
    while let Some(needle) = frontier.pop() {
        for spec in &all {
            if spec.refs.iter().any(|reference| *reference == needle) && !seen.contains(&spec.name)
            {
                seen.push(spec.name);
                frontier.push(spec.name.to_string());
            }
        }
        rounds += 1;
        assert!(
            rounds <= all.len() * all.len(),
            "the type graph has a cycle: a type contains itself"
        );
    }
    seen.sort_unstable();
    seen
}

/// One claim that can be **fuzzed**: a statement written as values, and its damaged siblings.
///
/// Separate from [`ClaimSpec`] because a claim type cannot be called. Fuzzing needs the callable twin, and only the
/// function form of `#[maph]` produces one -- so the two registries are genuinely different populations, and a claim
/// absent from this one is not a claim that failed, it is a claim nobody wrote a mirror for.
#[cfg(feature = "fuzz")]
pub struct FuzzSpec {
    /// The claim's name.
    pub name: &'static str,
    /// The damaged siblings' labels, in declaration order.
    pub faults: &'static [&'static str],
    /// Run one case. **Panics** when the statement fails on it, which is what a fuzz target wants.
    pub run: fn(&[u8]),
}

#[cfg(feature = "fuzz")]
inventory::collect!(FuzzSpec);

/// A function-shaped claim with at least one **damaged sibling**.
///
/// `#[maph] fn name(args) -> bool` with a `fault(..)` is a verdict: a check whose mutations the fuzzer can run. The
/// row is emitted whether or not `fuzz` is on, so `maph claims` does not change its verdict count with the feature
/// set; under `fuzz` it names exactly the [`FuzzSpec`] rows whose fault list is non-empty.
pub struct FaultSpec {
    /// The claim's name, as the function is spelled.
    pub name: &'static str,
}

inventory::collect!(FaultSpec);

/// One multiplication the crate **actually implements**, emitted by `#[maph]` on the impl itself.
///
/// This is the answer to "where does `DECLARED` come from": it came from a hand-typed table, and the table drifted
/// from the impls it claimed to describe. A proc macro cannot enumerate impls, but it sees each one as it is written,
/// so the impl is the record. `holes()` compares the exponent arithmetic against **this**, which makes the detector's
/// evidence the thing it is detecting about.
pub struct ProductSpec {
    /// The left-hand unit, as spelled.
    pub left: &'static str,
    /// The right-hand unit, as spelled.
    pub right: &'static str,
    /// The `type Output` the impl names.
    pub output: &'static str,
    /// The crate implements this product and deliberately does **not** name it.
    pub refused: bool,
}

/// One **conservation law** the crate states: a quantity, what it is conserved over, and what it equals.
///
/// Filed by `#[maph(conserved(...))]`. The shape is deliberately narrow — three strings — because the point is not
/// to re-derive physics but to make "this claim is of the *sum-of-signed-things* kind" a queryable fact, so a host
/// (Blender's rigid-body constraints, say) can wire the laws instead of guessing which claims are balances.
pub struct ConservedSpec {
    /// The claim's name, which is also its identity in the graph.
    pub claim: &'static str,
    /// What is conserved: winding, demand, energy, the books.
    pub quantity: &'static str,
    /// Over what: a loop, a period, a walk down the ladder.
    pub over: &'static str,
    /// What the total equals, as spelled in the claim.
    pub equals: &'static str,
}

#[cfg(feature = "registry")]
inventory::collect!(ProductSpec);

#[cfg(feature = "registry")]
inventory::collect!(ConservedSpec);

/// Every conservation law the crate states.
#[cfg(feature = "registry")]
pub fn conserved() -> impl Iterator<Item = &'static ConservedSpec> {
    inventory::iter::<ConservedSpec>()
}

/// Every unit product the crate implements.
#[cfg(feature = "registry")]
pub fn products() -> impl Iterator<Item = &'static ProductSpec> {
    inventory::iter::<ProductSpec>()
}

/// One unit this crate **names**, filed by `#[maph]` on its `impl Unit`.
///
/// `MARKERS` was a fifteen-row table of `(name, Dim)` and `marker()` searched it. Both are gone: a unit that exists is
/// one that wrote `impl Unit for X`, so the impls are the list and the dimension is `<X as Unit>::DIM` rather than a
/// second transcription of the same exponents.
pub struct MarkerSpec {
    /// The unit's type name, as spelled.
    pub name: &'static str,
    /// The exponent vector it declares.
    pub dim: crate::units::Dim,
}

#[cfg(feature = "registry")]
inventory::collect!(MarkerSpec);

/// Every unit the crate names.
#[cfg(feature = "registry")]
pub fn markers() -> impl Iterator<Item = &'static MarkerSpec> {
    inventory::iter::<MarkerSpec>()
}

/// One function this crate **declares**, as its own shape.
///
/// A function node is not a claim: there is no witness to run, because for `zeta` there is no finite expression to run.
/// What a function node records is the *shape* -- how many arguments, of what type, returning what -- plus the rules
/// that define it. The body is allowed to be `todo!()`, and for the functions this project cares about it has to be.
///
/// # Where each field comes from
///
/// Nothing here is typed twice. `name`, `signature`, `args` and `returns` are read off the `syn` tree by `#[maph]`,
/// so a rename moves them together and a signature that disagrees with the prose is not expressible. `tex` and `typst`
/// are the two things a parse tree does not contain, so they have a derived fallback: a plain application
/// (`\operatorname{zeta}(s)`) unless the author wrote the markup.
pub struct FunctionSpec {
    /// The name, as the `fn` is spelled.
    pub name: &'static str,
    /// Which module declares it, from `module_path!`.
    pub module: &'static str,
    /// The signature, verbatim from the source.
    pub signature: &'static str,
    /// The argument names, in order.
    pub args: &'static [&'static str],
    /// The return type, as written.
    pub returns: &'static str,
    /// The function as LaTeX, or the derived application when the author wrote none.
    pub tex: &'static str,
    /// The function as Typst, on the same terms.
    pub typst: &'static str,
    /// The equation that defines it, as LaTeX, or empty when the author wrote none.
    ///
    /// The function prints as *this*, not as its name: a node that says `zeta` is a lookup key, and a node that says
    /// `zeta(s) = \\sum n^{-s}` is the function.
    pub definition: &'static str,
    /// The same equation as Typst.
    pub definition_typst: &'static str,
    /// What the function is about, when it said so with `subject = Marker`.
    pub subject: Option<&'static str>,
    /// Every identifier the function's **body calls**, in order, unfiltered.
    ///
    /// This is what an edge is made of. The macro records what the body says; [`edges`] keeps the calls that name a
    /// declared function, so a call to a function that does not exist stays visible as a call rather than silently
    /// becoming an edge to nothing.
    pub calls: &'static [&'static str],
    /// Every node type named in the signature's `where` clause.
    ///
    /// Separate from `calls` because a bound is checked, not executed: it says the node exists at these parameters,
    /// and it is an edge in the graph, but calling this function does not call that one.
    pub bounds: &'static [&'static str],
    /// Every **law** named in the signature's `where` clause: the trait half of each bound.
    ///
    /// `bounds` keeps the bounded node (`GammaAt`); this keeps the trait (`WholeGammaAt`). Both are edges, and until
    /// this field existed the trait half was recorded as nothing at all: `bounds_in` collected only idents ending in
    /// `At`, and a law names a property, never an application, so `where T: ExactTurn` vanished.
    ///
    /// `Defined` is excluded. Its blanket impl matches every node, so a bound on it says the node exists and nothing
    /// about the premise — wiring, not entailment, which is what its own documentation says.
    pub laws: &'static [&'static str],
    /// The rules that define it, in the order they were written.
    pub rules: &'static [crate::symbol::Rule],
    /// The **types** the body names, as a path root: `Rotor` in `Rotor::<1, 1>::turn()`.
    ///
    /// Neither a call nor a bound. `turn` is a method, so it is not an edge to a function, and the receiver is not in
    /// the `where` clause, so it is not a bound either — but it is the type the statement is *about*, and without it
    /// `the_error_is_one_rotor_below_the_main_term` had no edge to `Rotor` at all.
    pub refs: &'static [&'static str],
}

impl FunctionSpec {
    /// The functions this one **calls**, which execute.
    ///
    /// Separate from [`bound`](Self::bound) because the two answer different questions. A call runs, so it is an edge
    /// in the evaluation; a bound does not, so it is an edge in the *definition* and the cycle
    /// `exponential -> cosine -> exponential` is harmless precisely because only one direction is a call.
    pub fn called<'a>(&'a self, declared: &[&'a FunctionSpec]) -> Vec<&'a str> {
        resolve(self.calls, declared)
    }

    /// The functions whose **application** this one requires, as a `where` bound. Declared, not executed.
    pub fn bound<'a>(&'a self, declared: &[&'a FunctionSpec]) -> Vec<&'a str> {
        resolve(self.bounds, declared)
    }

    /// What this function rests on: the functions it calls or binds, and the claims its rules name.
    ///
    /// The union, for a graph. Two sources, both already in the source file: `calls` and `bounds` come from the item,
    /// and each rule already carries the claim that checks it. There is no `needs` list, because a list would be a third
    /// transcription of facts the parser has.
    pub fn edges<'a>(&'a self, declared: &[&'a FunctionSpec]) -> Vec<&'a str> {
        let mut edges: Vec<&str> = Vec::new();
        for name in self
            .called(declared)
            .into_iter()
            .chain(self.bound(declared))
            .chain(self.laws.iter().copied())
        {
            if !edges.contains(&name) {
                edges.push(name);
            }
        }
        for rule in self.rules {
            if !rule.claim.is_empty() && !edges.contains(&rule.claim) {
                edges.push(rule.claim);
            }
        }
        edges
    }
}

#[cfg(feature = "std")]
impl FunctionSpec {
    /// The shader body bound to this function, when the shader inventory names it.
    ///
    /// The binding is by name, not an attribute: the `#[glsl]` function in `gl/zeta.rs` and the
    /// `#[maph]` function here are the same name, and the table is the one place the two are joined.
    pub fn shader(&self) -> Option<&'static crate::gl::ShaderNode> {
        crate::gl::shader_nodes().find(|node| node.node == Some(self.name))
    }
}

/// Resolve spelled names against the declared functions: a call names the function (`exponential`), a bound names its
/// **application** (`ExponentialAt`). Anything that is not a function node resolves to nothing, which is why the
/// spelling is a pre-filter rather than a guess.
fn resolve<'a>(spelled: &[&'static str], declared: &[&'a FunctionSpec]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for called in spelled {
        let named = declared
            .iter()
            .find(|spec| spec.name == *called || application_name(spec.name) == **called);
        if let Some(spec) = named
            && !out.contains(&spec.name)
        {
            out.push(spec.name);
        }
    }
    out
}

/// `l_series` -> `LSeriesAt`: the type a function returns, and the name a `where` bound spells.
///
/// The macro applies the same rule when it generates the node, so an edge written as a bound and an edge written as a
/// call resolve to the same function.
pub fn application_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 2);
    for word in name.split('_').filter(|word| !word.is_empty()) {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            out.extend(first.to_uppercase());
            out.push_str(characters.as_str());
        }
    }
    out.push_str("At");
    out
}

#[cfg(feature = "registry")]
inventory::collect!(FunctionSpec);

/// Every declared function, in the order the linker collected them.
#[cfg(feature = "registry")]
pub fn functions() -> impl Iterator<Item = &'static FunctionSpec> {
    inventory::iter::<FunctionSpec>()
}

/// Push one byte tape through every registered mirror, and refuse the first one that breaks.
///
/// This is the whole of the generated fuzz target's body: one call, and every claim written as a function is under
/// the fuzzer. What it does **not** do is shrink: a finding stops the target with the raw tape, and turning that into
/// a minimal witness is `proptest`'s job, run afterwards over the same mirror.
#[cfg(feature = "fuzz")]
pub fn run_all(tape: &[u8]) -> usize {
    use crate::registry::inventory;
    let mut checked = 0usize;
    for spec in inventory::iter::<FuzzSpec>() {
        (spec.run)(tape);
        checked += 1;
    }
    checked
}

/// How many claims have a mirror, which is the ceiling on what the fuzzer can reach.
///
/// Printed rather than assumed for the same reason the claim count is: a mirror behind a switched-off feature is
/// absent, and absence is silence.
#[cfg(feature = "fuzz")]
pub fn fuzzable() -> usize {
    use crate::registry::inventory;
    inventory::iter::<FuzzSpec>().count()
}

/// How many claims registered themselves. The same population `maph claims` walks.
#[cfg(feature = "registry")]
pub fn claim_count() -> usize {
    inventory::iter::<ClaimSpec>().count()
}

/// Every claim that carries a Lean statement, in a stable order.
///
/// Both forms are here: a claim type registers a `ClaimSpec`, a `#[maph] fn` registers a `SentenceSpec`, and a Lean
/// statement is a property of the proposition either way. Walking only the first population is what let a statement's
/// `lean(...)` vanish.
#[cfg(feature = "registry")]
pub fn lean_claims() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    let mut found: Vec<(&'static str, &'static str, &'static str, &'static str)> =
        inventory::iter::<ClaimSpec>()
            .filter_map(|spec| {
                spec.lean
                    .map(|(prop, by, body)| (spec.name, prop, by, body))
            })
            .chain(inventory::iter::<SentenceSpec>().filter_map(|spec| {
                spec.lean
                    .map(|(prop, by, body)| (spec.name, prop, by, body))
            }))
            .collect();
    found.sort_unstable();
    found
}

/// The registered claims, in a stable order so a generated report is byte-stable.
#[cfg(feature = "registry")]
pub fn claim_names() -> Vec<(&'static str, &'static str)> {
    let mut names: Vec<(&'static str, &'static str)> = inventory::iter::<ClaimSpec>()
        .map(|spec| (spec.name, spec.module))
        .collect();
    names.sort_unstable();
    names
}

#[cfg(all(test, feature = "fuzz"))]
mod fault_rows {
    use super::*;

    /// The feature-independent fault rows and the fuzzer's own targets name the same population.
    ///
    /// `maph claims` reads [`FaultSpec`] without the fuzzer and [`FuzzSpec`] with it, so the two must not drift; a
    /// `fault(..)` that fails to register one of them would make the verdict count depend on the feature set again.
    #[test]
    fn the_fault_rows_match_the_fuzz_targets() {
        let rows: std::collections::HashSet<&str> = inventory::iter::<FaultSpec>()
            .map(|spec| spec.name)
            .collect();
        let targets: std::collections::HashSet<&str> = inventory::iter::<FuzzSpec>()
            .filter(|spec| !spec.faults.is_empty())
            .map(|spec| spec.name)
            .collect();
        assert_eq!(rows, targets);
    }
}
