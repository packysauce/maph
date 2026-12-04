//! The one-sitting core.
//!
//! Everything a receipt is allowed to trust lives here, and it is meant to be read
//! in one pass. Nothing here carries data at run time: a type is fillable exactly
//! when the claim it names is provable.
//!
//! Nothing here reaches outside the standard library, and the whole crate forbids
//! unsafe code.

/// The bare name of a type: `And`, from `proofcarry::claims::And<..>`.
///
/// The written form has to name a Rust type in a string, and a string typed by hand can
/// drift from the type it names. This reads the name out of the compiler instead, so
/// there is nothing to drift: the caller passes a *type*, and the name comes back.
///
/// # Why not a constant on the type
///
/// A `const NAME` is attached to its type, but its value is still typed by hand — a
/// rename that forgets the constant compiles and lies. This cannot: a rename changes
/// the answer, because the answer is the compiler's own spelling.
///
/// # The one thing it costs
///
/// `type_name` documents that its *format* is not guaranteed stable across compiler
/// versions, and this reads that format. Only the shape matters here — path segments
/// separated by `::`, generic arguments after a `<` — and the tests pin the reading for
/// every type the writer names.
pub fn bare_name_of<T>() -> &'static str {
    let spelling = core::any::type_name::<T>();
    let without_arguments = spelling.split('<').next().unwrap_or(spelling);
    without_arguments
        .rsplit("::")
        .next()
        .unwrap_or(without_arguments)
}

/// The claim with no makers. Nothing can be built, so nothing can prove it.
#[derive(Clone, Copy)]
pub enum False {}

/// The claim with one maker and no parts. Always provable.
#[derive(Clone, Copy)]
pub struct True;

/// Both claims at once. Fillable exactly when both sides are.
pub struct And<P, Q> {
    pub left: P,
    pub right: Q,
}

impl<P: Copy, Q: Copy> Clone for And<P, Q> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<P: Copy, Q: Copy> Copy for And<P, Q> {}

/// At least one of the two. Fillable exactly when either side is.
pub enum Or<P, Q> {
    Left(P),
    Right(Q),
}

impl<P: Copy, Q: Copy> Clone for Or<P, Q> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<P: Copy, Q: Copy> Copy for Or<P, Q> {}

/// The seal on [`Claim`], and why it is no longer `pub(crate)`.
///
/// It used to be private, which meant `#[math]` -- the attribute that emits the two impls -- could only ever work
/// **inside this crate**: its expansion says `::proofcarry::claims::sealed::Sealed`, and a proc macro's output is
/// resolved as if it were written at the caller's site, so privacy applies. The first downstream crate to write
/// `#[math]` got `module `sealed` is private` and nothing else, which is the whole interface failing on line one.
///
/// So the seal is a **convention** now, documented rather than enforced: writing `Claim` by hand is possible and
/// always was (this crate had sixty-three of them), and what actually keeps the population honest is the registry,
/// which prints its count and refuses a claim that cannot say what it is. A private module was never the guard --
/// it only looked like one from the inside.
#[doc(hidden)]
pub mod sealed {
    /// Implemented only by [`Claim`]'s own types and by what `#[math]` emits.
    pub trait Sealed {}
}

/// A type that means a claim, not data.
///
/// Without this, a receipt for `P ∧ Q → Q ∧ P` would also accept `u32` and
/// `String` as the "claims" — true of the swap, but not what was proved. The seal
/// is `#[doc(hidden)] pub` so that `#[math]` can emit it from another crate; see
/// [`sealed`] for why privacy stopped being the guard.
///
/// `Copy` is part of the bargain: a proof is a value with no runtime content, so a
/// receipt can be a `const fn` and be evaluated while compiling.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is data, not a claim",
    label = "a receipt only applies to claims",
    note = "a claim is `False`, `True`, `And<P, Q>`, `Or<P, Q>` or `SameNumber<A, B>`"
)]
pub trait Claim: Copy + sealed::Sealed {}

impl sealed::Sealed for False {}
impl Claim for False {}

impl sealed::Sealed for True {}
impl Claim for True {}

impl<P: Claim, Q: Claim> sealed::Sealed for And<P, Q> {}
impl<P: Claim, Q: Claim> Claim for And<P, Q> {}

impl<P: Claim, Q: Claim> sealed::Sealed for Or<P, Q> {}
impl<P: Claim, Q: Claim> Claim for Or<P, Q> {}

/// A proof that `P` gives `Q`.
///
/// This cannot be a plain function type: a closure would hide whether it ever
/// actually produced a `Q`. An implementation has to do the work.
pub trait Implies<P, Q> {
    fn give(claim: P) -> Q;
}

/// A proof that `P` is impossible.
pub trait Refutes<P> {
    fn refute(claim: P) -> False;
}

// --- numbers --------------------------------------------------------------
//
// Numbers are Rust's own. There is no tower of successors here and nothing to
// re-derive: `usize` is the ground we stand on, just as Lean stands on its own
// arithmetic. What gets checked is whether Rust's compile-time evaluator agrees
// with the claim.
//
// Overflow is not a special case. Const evaluation treats it as an error, so a
// sum that would wrap fails to compile rather than quietly being wrong.

/// A piece of arithmetic, as something you can look at.
///
/// This is the point of the sheet surviving into the artifact: a claim about
/// numbers becomes a tree of sums rather than an opaque compiler expression, so
/// you can print it, match on it, and see what was actually claimed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Node {
    Number(usize),
    Sum(&'static Node, &'static Node),
}

impl Node {
    /// What this node comes to. Overflow is an error here, not a wrap.
    pub const fn value(&self) -> usize {
        match self {
            Node::Number(n) => *n,
            Node::Sum(left, right) => left.value() + right.value(),
        }
    }
}

/// A claim, as a type.
///
/// Never instantiated. That is what makes it a compile-time object, and it is the
/// shape a derive would generate later.
///
/// **Declared** is what the claim says; **derived** is what follows from it, worked
/// out in a const context. Nothing restates a number.
pub trait Sheet {
    /// Declared: the left side, as a node.
    const LEFT: Node;
    /// Declared: the right side, as a node.
    const RIGHT: Node;

    /// Derived: what the left side comes to.
    const LEFT_VALUE: usize = Self::LEFT.value();
    /// Derived: what the right side comes to.
    const RIGHT_VALUE: usize = Self::RIGHT.value();
}

/// A property, asked about one number at a time.
///
/// `Exists` names a witness; a bounded universal has to hold for *every* number
/// below a bound, and there is no single number to name. What there is instead
/// is a family: give it an index, get the claim that index makes.
///
/// ```ignore
/// pub struct Equals<const V: usize>;
/// impl<const V: usize> Family for Equals<V> {
///     type At<const K: usize> = SameNumber<K, V>;
/// }
/// ```
///
/// `Eq<0>::At<0>` is `SameNumber<0, 0>`, which `refl` fills. `Eq<0>::At<1>` is
/// `SameNumber<1, 0>`, which nothing fills — so a family is exactly the shape of
/// statement a universal needs.
///
/// # What a family cannot do
///
/// It cannot *compute* its claim from the index. Writing the evenness claim
/// directly is refused by the compiler:
///
/// ```compile_fail
/// use proofcarry::claims::{Family, SameNumber};
///
/// pub struct Evenness;
/// impl Family for Evenness {
///     type At<const K: usize> = SameNumber<{ K % 2 }, 0>;
/// }
/// ```
///
/// The message is `generic parameters may not be used in const operations`. So a
/// family whose property depends on the *value* of `K` has to put that check in
/// the maker instead — a `const fn` that refuses at compile time. See
/// `examples/bertrand_bounded`, where every entry is `Witnessed<True>` and the
/// per-index work lives in the search.
pub trait Family {
    /// What this property claims about `K`.
    type At<const K: usize>: Claim;
}

/// The claim that every number below `N` satisfies a family.
///
/// The proofs are held as a tuple, one per index, so the claim can only be built
/// when *all* of them exist — there is no way to fill it for some indices and
/// skip the rest. The tuple type is what pins the count: `ForAll<3, F, (_, _, _)>`
/// and `ForAll<4, F, (_, _, _, _)>` are different claims.
///
/// ```ignore
/// // "Every number below one is zero." True for the only index that exists.
/// let all: ForAll<1, Equals<0>, _> = ForAll::proofs((SameNumber::refl(),));
/// ```
///
/// Above four or five indices the tuple becomes unpleasant to write, and a macro
/// that spells the indices out is the obvious next move. That is a convenience,
/// not a limitation: the claim is already the right shape.
///
/// A family that never holds has nothing to hand over, so the universal cannot
/// be built:
///
/// ```compile_fail
/// use proofcarry::claims::{False, Family, ForAll};
///
/// struct Never;
/// impl Family for Never {
///     type At<const K: usize> = False;
/// }
///
/// // There is no value of type `False` to put in the tuple.
/// let none: ForAll<1, Never, (False,)> = ForAll::proofs(());
/// ```
pub struct ForAll<const N: usize, F: Family, P: Copy> {
    proofs: P,
    _family: core::marker::PhantomData<F>,
}

impl<const N: usize, F: Family, P: Copy> ForAll<N, F, P> {
    /// The proofs, one per number below the bound.
    pub const fn proofs(proofs: P) -> Self {
        Self {
            proofs,
            _family: core::marker::PhantomData,
        }
    }

    /// What was handed over.
    pub const fn held(&self) -> &P {
        &self.proofs
    }

    /// The bound these proofs cover.
    pub const fn bound(&self) -> usize {
        N
    }
}

impl<const N: usize, F: Family, P: Copy> sealed::Sealed for ForAll<N, F, P> {}
impl<const N: usize, F: Family, P: Copy> Copy for ForAll<N, F, P> {}
impl<const N: usize, F: Family, P: Copy> Clone for ForAll<N, F, P> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const N: usize, F: Family, P: Copy> Claim for ForAll<N, F, P> {}

/// The claim that a number exists, with the number carried as data.
///
/// [`Exists`] puts the witness in the *type*, which is sharpest but needs a
/// constant nobody can compute generically. This is the other half: the witness
/// is a value, so a `const fn` may find it, and the proof is whatever was handed
/// over beside it.
///
/// ```ignore
/// // a search that refuses at compile time when it finds nothing
/// pub const fn witness() -> Witnessed<True> {
///     Witnessed::found(prime_between::<K>(), True)
/// }
/// ```
///
/// # What the compiler checks
///
/// That a witness and a proof were both handed over. Whether the witness has the
/// property is the maker’s business — a `const fn` that panics is a refusal, and
/// `E0080` is the message a reader sees.
///
/// # The hole in this type
///
/// 🧨 The witness is a **value** and the property is a **type**, so nothing ties them
/// together. `Witnessed::<True>::found(999_999, True)` is well-formed and means nothing:
/// `True` does not know which number it is supposed to be about. The type checks, and
/// that is precisely the failure mode this crate exists to catch everywhere else.
///
/// [`Exists<WITNESS, P>`] is the version without the hole — the number lives in the
/// *type*, so a property can depend on it and the compiler can disagree. `Witnessed` is
/// kept for the case where the witness is found by a search that has already panicked if
/// it found nothing, which is a weaker guarantee and should be said out loud.
///
/// `tests/claims.rs` constructs the vacuous case rather than leaving the hole to be
/// discovered by whoever trusted it.
#[derive(Clone, Copy)]
pub struct Witnessed<P: Claim> {
    witness: usize,
    proof: P,
}

impl<P: Claim> Witnessed<P> {
    /// Hand over a number and the proof that stands beside it.
    pub const fn found(witness: usize, proof: P) -> Self {
        Self { witness, proof }
    }

    /// The number this claim is about.
    pub const fn witness(&self) -> usize {
        self.witness
    }

    /// What was handed over beside it.
    pub const fn proof(&self) -> P {
        self.proof
    }
}

impl<P: Claim> sealed::Sealed for Witnessed<P> {}
impl<P: Claim> Claim for Witnessed<P> {}

/// The claim that a number exists, and here it is.
///
/// The other shapes are closed: `And` holds both halves, `Or` holds one, and
/// `SameNumber` holds an equation. None of them can say *"something is"* — there
/// is nowhere to put the something. This one carries it in the type, which is
/// what a dependent pair is: the witness, and what holds for it.
///
/// ```
/// use proofcarry::claims::{Exists, SameNumber};
///
/// // There is a number, and it is seven.
/// let there_is = Exists::<7, SameNumber<7, 7>>::witness(SameNumber::refl());
/// assert_eq!(there_is.witness_value(), 7);
/// ```
///
/// And one that cannot be handed over, because the property has no maker:
///
/// ```compile_fail
/// use proofcarry::claims::{Exists, SameNumber};
///
/// // Seven is not eight, so there is no proof to pass.
/// let nothing = Exists::<7, SameNumber<7, 8>>::witness(SameNumber::refl());
/// ```
///
/// The proof is handed over rather than invented: a maker that took no argument
/// could prove the existence of anything, which is exactly the shape of a bad
/// claim. Handing it over means the property has to be fillable *before* the
/// existence can be.
///
/// # What the compiler checks, and what it does not
///
/// It checks that some proof was supplied. It does not check that the proof is
/// *about* the witness — `P` is a claim, not a function of the witness. That is
/// the same line the rest of the crate draws: the wiring is the compiler's, the
/// entailment is the reader's.
#[derive(Clone, Copy)]
pub struct Exists<const WITNESS: usize, P: Claim> {
    proof: P,
}

impl<const WITNESS: usize, P: Claim> Exists<WITNESS, P> {
    /// Hand over the proof of the property, and name the number it is about.
    pub const fn witness(proof: P) -> Self {
        Self { proof }
    }

    /// The number this claim exists about.
    pub const fn witness_value(&self) -> usize {
        WITNESS
    }

    /// The proof that was handed over.
    pub const fn proof(&self) -> P {
        self.proof
    }
}

impl<const WITNESS: usize, P: Claim> sealed::Sealed for Exists<WITNESS, P> {}
impl<const WITNESS: usize, P: Claim> Claim for Exists<WITNESS, P> {}

/// The claim that two numbers are the same number.
///
/// The only maker is `refl`, and it exists for `SameNumber<N, N>` alone, so the
/// compiler's own arithmetic is what decides it.
#[derive(Clone, Copy)]
pub struct SameNumber<const A: usize, const B: usize>;

impl<const N: usize> SameNumber<N, N> {
    pub const fn refl() -> Self {
        SameNumber
    }
}

impl<const A: usize, const B: usize> sealed::Sealed for SameNumber<A, B> {}
impl<const A: usize, const B: usize> Claim for SameNumber<A, B> {}
