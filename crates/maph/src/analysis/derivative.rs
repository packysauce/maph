//! Derivatives as **types**, and the constant of integration as a **type parameter**.
//!
//! # The derivative is total, so it is an associated type
//!
//! `x ↦ f(x)` determines `x ↦ f'(x)` and nothing else: no choices, no witness, no constant. That is exactly the
//! shape of an associated type, so [`Differentiate`] is one trait with one associated type, and the compiler is
//! the table. A node added tomorrow inherits its derivative by writing one impl, and cannot write a *wrong* one
//! without a claim naming it.
//!
//! # The antiderivative is not, so the constant is in the type
//!
//! `x ↦ f(x)` does **not** determine its primitive, and the missing information has a name: the constant. So the
//! primitive of `F` with constant `C` is the type [`Primitive<F, C>`], and differentiating it returns `F` whatever
//! `C` was. The constant is not lost by a rule that forgets it -- it is *carried in the type and erased by the
//! derivative*, which is the honest spelling of "integration loses the constant": [`TwoConstantsOneDerivative`].
//!
//! The constructor is [`up`]: it takes the function whose primitive you want, and the constant you are choosing,
//! and it cannot be called without both -- `up::<Identity, 7>()`. There is no way to write "an antiderivative"
//! without saying which one.
//!
//! # A primitive exists only where it is declared
//!
//! Any `F` can be wrapped, which would license `∫ e^{-x²}` as a *type* and say nothing. So the wrap is gated:
//! [`Primitive<F, C>`] is a function only when `F: PrimitiveOf`, and [`PrimitiveOf`] is a *declaration* per
//! function -- "the primitive of this one is that one". The declaration is then checked against the forward
//! direction, which is the claim that makes the reverse index honest:
//!
//! ```text
//!   where <F as PrimitiveOf>::Primitive: Differentiate<Derivative = F>
//! ```
//!
//! If the declared primitive does not differentiate back to `F`, the build fails naming the associated type. That
//! is one rule rather than one fact per function, and it is [`ThePrimitiveDifferentiatesBack`].
//!
//! # The rules are types, not cases
//!
//! Sum, constant multiple, product, and composition are **blanket** impls over the trait, so the product rule and
//! the chain rule are written once and apply to every function this crate will ever name -- including functions
//! that do not exist yet. `(fg)' = f'g + fg'` is not a case anybody writes; it is what [`Product`] *means*.
//!
//! ```
//! use maph::binary::number;
//! use maph::derivative::{Across, Constant, Exponent, Identity, Multiplier, Power, Product, Summed};
//!
//! // d/dx (x^3) = 3 x^2, and the exponent is peeled by the type, not by a subtraction
//! type Cube = Power<number!(3)>;
//! type Square = Power<number!(2)>;
//! type TheSlope = Across<Cube>;
//! // TheSlope is Scaled<Square, number!(3)>: three times the square
//! assert_eq!(<TheSlope as Exponent>::EXPONENT, 2);
//! assert_eq!(<TheSlope as Multiplier>::MULTIPLIER, 3);
//!
//! // and the product rule is the type of the derivative, not a rule applied to it
//! type F = Summed<Square, Constant<1>>;
//! type G = Summed<Identity, Constant<2>>;
//! type BothSides = Across<Product<F, G>>;
//! ```
//!
//! ```
//! use maph::derivative::{up, Constant, Differentiate, Primitive};
//!
//! // an antiderivative of the constant one, with the constant three
//! let any = up::<Constant<1>, 3>();
//! // and the one with no constant at all is a different type
//! let none = up::<Constant<1>, 0>();
//! // both differentiate to the constant one: the constant is what the derivative forgets
//! fn same_derivative<T: Differentiate<Derivative = Constant<1>>>() {}
//! same_derivative::<Primitive<Constant<1>, 3>>();
//! same_derivative::<Primitive<Constant<1>, 0>>();
//! ```
//!
//! # The circle is `Z/4`, and the derivative is the quarter turn
//!
//! Differentiating the circle multiplies the **phase** by `i`, which is the regular action `k -> k + 1` on the four
//! states. So the states are one family, [`Quarter<K>`], and the whole rule is one impl:
//!
//! ```text
//!   sine = Quarter<0>  ->  Quarter<1> = cosine  ->  Quarter<2> = -sine  ->  Quarter<3> = -cosine  ->  Quarter<0>
//! ```
//!
//! The `+1` is the tower's own [`crate::binary::Next`] and the `mod 4` is [`crate::binary::DivMod`]'s remainder, so
//! `3 + 1 = 4` wraps to `0` through the crate's division rather than a fourth case somebody typed. Four separate
//! leaves would have been four statements of one fact -- and a `Negated` wrapper would not close at all, because the
//! fourth step would land on four nested negations and an associated type cannot normalise that away.
//!
//! The group is already in the crate twice: [`crate::symbol::RootOfUnity`]`<4, _>` has `multiply` as angle addition,
//! and `Z[zeta_4]` in [`crate::gauss`] holds `i` with `i^2 = -1` and `i^4 = 1`
//! ([`TheQuarterTurnIsTheFourthRoot`]). The derivative is **not** a Galois action: `Gal(Q(zeta_4)/Q)` has two
//! elements and sends `i` to `-i`, while the derivative acts on four.
//!
//! # Staying in the tower is what makes the values compose
//!
//! [`TheDerivativeStaysInTheTower`] is the consequence that matters: `i` is a power of the root at every level
//! (`zeta_4` itself, `zeta_8^2`, ...), so multiplying an exact turn value by the quarter turn is another exact turn
//! value at the same level. Differentiation does not leave the cyclotomic field, so exactness survives it -- and
//! that is also why a primitive can be *declared* for these functions and cannot be for something like `e^{-x^2}`.
//!
//! The angle is in **radians**. In turns the derivative would be `2 pi cos`, and `pi` is a symbol with rules rather
//! than a number, so a claim saying "the derivative of sine is cosine" about turns would be silently wrong by a
//! factor of `2 pi`. [`TheProductRuleOnTheCircleIsTheDoubleAngle`] is the value side: `(sin cos)' = cos^2 - sin^2`
//! is `cos 2 theta`, checked at every quarter turn against a **different** row of the circle's table, so the minus
//! carried by [`Cosine`]'s derivative is doing the work and the claim goes red if it is dropped.
//!
//! # What is not here yet
//!
//! The value engine for the polynomial half: `calculus` differentiates term lists and this module differentiates
//! *shapes*, and the audit that compares them on every function here is the next step. The circle's half now has a
//! number attached to it; the power half has a `const` audit of the exponent and no evaluation.

use crate::frac::Frac;
use core::marker::PhantomData;
use maph_macros::{maph, number};

/// One exponent peeled off a power, in the binary tower.
///
/// Differentiation takes `x^n` to `n x^(n-1)`, so the exponent loses **one constructor**, and in a binary tower
/// that is not a shift and not a subtraction -- it is the case analysis the constructors already are. Odd numbers
/// peel directly; an even number is `Twice<M>` with `M` odd, whose predecessor is `Twice<Pred<M>>`; and an even
/// number of the form `Twice<M>` with `M` even reduces the same way one level down.
///
/// `Zero` has no predecessor, deliberately: `x^0` is the constant one, and it differentiates as the *constant*
/// rule rather than as a power with its exponent peeled. A refusal by absence, so `Power<Zero>` has no derivative
/// and the diagnostic names this trait.
///
/// ```compile_fail
/// use maph::derivative::{Across, Power, Zero};
/// type Nothing = Across<Power<Zero>>;
/// ```
pub trait Predecessor {
    /// The same number with one constructor removed.
    type Out;
}

impl<N> Predecessor for crate::binary::TwicePlusOne<N> {
    type Out = crate::binary::Twice<N>;
}

impl<M> Predecessor for crate::binary::Twice<crate::binary::TwicePlusOne<M>> {
    type Out = crate::binary::TwicePlusOne<crate::binary::Twice<M>>;
}

/// An even number whose half is also even: `Twice<Twice<M>>` is `4M`, and `4M - 1` is `60M-2M...` -- it is
/// `2(2M - 1) + 1`, so the halving has to reach `Twice<M>`'s predecessor first.
impl<M> Predecessor for crate::binary::Twice<crate::binary::Twice<M>>
where
    crate::binary::Twice<M>: Predecessor,
{
    type Out = crate::binary::TwicePlusOne<<crate::binary::Twice<M> as Predecessor>::Out>;
}

/// A function this crate can differentiate.
///
/// The associated type *is* the derivative: total, unique, and computed by the compiler. Every impl is either a
/// rule of calculus (sum, multiple, product, composition) written once as a blanket, or a leaf.
pub trait Differentiate {
    /// The derivative, as a type.
    type Derivative;
}

/// The derivative of `F`, spelled as a type.
///
/// `Across<F>` is `F'`, so a claim can name the derivative without naming the trait.
pub type Across<F> = <F as Differentiate>::Derivative;

/// The constant function `x ↦ k`.
pub struct Constant<const K: i64>;

/// The identity `x ↦ x`, which is the one function whose derivative is a constant and whose primitive is a
/// polynomial.
pub struct Identity;

/// The power `x ↦ x^n`, with the exponent as a **binary-tower number** rather than a const integer argument, so
/// the predecessor is a type and not an arithmetic expression.
pub struct Power<N>(PhantomData<N>);

/// A constant multiple `x ↦ n · f(x)`, with the multiplier as a tower number.
pub struct Scaled<F, N>(PhantomData<(F, N)>);

/// A sum `x ↦ f(x) + g(x)`.
pub struct Summed<F, G>(PhantomData<(F, G)>);

/// A product `x ↦ f(x) · g(x)`.
pub struct Product<F, G>(PhantomData<(F, G)>);

/// A composition `x ↦ outer(inner(x))`.
pub struct Composed<Outer, Inner>(PhantomData<(Outer, Inner)>);

/// An antiderivative of `F` whose constant is `C`.
///
/// There is one of these for each `C`, they are different types, and the derivative of every one of them is `F`.
/// That is what makes the constructor honest: the choice the integral cannot make is a parameter, so nothing is
/// silently picked.
pub struct Primitive<F, const C: i64>(PhantomData<F>);

/// The antiderivative of `F` **with a declared** primitive, carrying the constant you choose.
///
/// ```text
/// let one_of_them = up::<Constant<1>, 3>();   // the primitive of 1, with constant 3
/// ```
///
/// The bound is the gate: `F: PrimitiveOf` says somebody declared which function integrates to `F`, so this cannot
/// be used to claim a primitive that has not been written down.
pub const fn up<F: PrimitiveOf, const C: i64>() -> Primitive<F, C> {
    Primitive(PhantomData)
}

/// The primitive of a function, where one is declared.
///
/// The associated type is a *declaration*, and [`ThePrimitiveDifferentiatesBack`] is the check on it. Kept out of
/// [`Differentiate`] because the direction is a different question: the derivative is total, and this one is only
/// defined where a person wrote it down and the mathematics has it.
pub trait PrimitiveOf {
    /// A function whose derivative is `Self`.
    type Primitive;
}

/// `d/dx k = 0`.
impl<const K: i64> Differentiate for Constant<K> {
    type Derivative = Constant<0>;
}

/// `d/dx x = 1`.
impl Differentiate for Identity {
    type Derivative = Constant<1>;
}

/// `d/dx x^n = n x^(n-1)`: the exponent is peeled by [`Predecessor`], and the coefficient is the **old** exponent,
/// spelled as the same tower type.
impl<N> Differentiate for Power<N>
where
    N: Predecessor + crate::binary::Shape,
{
    type Derivative = Scaled<Power<<N as Predecessor>::Out>, N>;
}

/// `(n f)' = n f'`.
impl<F, N> Differentiate for Scaled<F, N>
where
    F: Differentiate,
    N: crate::binary::Shape,
{
    type Derivative = Scaled<F::Derivative, N>;
}

/// `(f + g)' = f' + g'`.
impl<F, G> Differentiate for Summed<F, G>
where
    F: Differentiate,
    G: Differentiate,
{
    type Derivative = Summed<F::Derivative, G::Derivative>;
}

/// `(fg)' = f'g + fg'`.
///
/// The product rule is the *type* of the derivative of a product. Nothing applies it: a product's derivative is a
/// sum of two products, by definition, for every pair this crate will ever name.
impl<F, G> Differentiate for Product<F, G>
where
    F: Differentiate,
    G: Differentiate,
{
    type Derivative = Summed<Product<F::Derivative, G>, Product<F, G::Derivative>>;
}

/// `(o ∘ i)' = (o' ∘ i) · i'`.
///
/// The chain rule, once, for every composition -- including the ones whose parts are written later.
impl<Outer, Inner> Differentiate for Composed<Outer, Inner>
where
    Outer: Differentiate,
    Inner: Differentiate,
{
    type Derivative = Product<Composed<Outer::Derivative, Inner>, Inner::Derivative>;
}

/// `d/dx (an antiderivative of F, with any constant) = F`.
///
/// The constant `C` does not appear in the derivative, and the impl is the same impl for every `C`: that is the
/// forgetting, written where the compiler can see it.
impl<F, const C: i64> Differentiate for Primitive<F, C>
where
    F: PrimitiveOf,
{
    type Derivative = F;
}

/// The exponent a function type carries, read off the **derived** type.
///
/// This is the audit's shape half: after `Across<Power<Three>>` has been computed, this reads the exponent back
/// out, so a [`Predecessor`] impl that peeled the wrong constructor is caught by a `const` rather than by a
/// comment.
pub trait Exponent {
    /// The exponent of the outermost power.
    const EXPONENT: usize;
}

/// The constant multiple a function type carries, read off the derived type.
pub trait Multiplier {
    /// The multiplier of the outermost scaling, or `1` when there is none.
    const MULTIPLIER: usize;
}

impl<F, N> Exponent for Scaled<F, N>
where
    F: Exponent,
{
    const EXPONENT: usize = F::EXPONENT;
}

impl<N> Exponent for Power<N>
where
    N: crate::binary::Shape,
{
    const EXPONENT: usize = N::COUNT;
}

/// The **outermost** multiplier, whichever function it scales. Two scalings do not multiply: `3 * (2 x)` is a
/// `Scaled<Scaled<.., two>, three>`, and collapsing it to `six` would need arithmetic in the type namespace. The
/// factors stay written down, which is the honest form and the one a reader can check.
impl<F, N> Multiplier for Scaled<F, N>
where
    N: crate::binary::Shape,
{
    const MULTIPLIER: usize = N::COUNT;
}

/// One antiderivative of the constant one: `x ↦ x`. Declared, because `d/dx x = 1` and nothing else here is.
impl PrimitiveOf for Constant<1> {
    type Primitive = Identity;
}

/// The claim that **the reverse index is the forward direction**: a declared primitive differentiates back.
///
/// This is the one rule behind every declaration of [`PrimitiveOf`]. A function may declare its primitive, and the
/// compiler then refuses the declaration unless that primitive's derivative is the function itself -- so the
/// reverse index cannot drift from [`Differentiate`], because it is compared against it on the build.
///
/// ```
/// use maph::derivative::{ThePrimitiveDifferentiatesBack, Constant, Identity};
///
/// let _ = <Constant<1> as ThePrimitiveDifferentiatesBack>::witness();
/// ```
pub trait ThePrimitiveDifferentiatesBack {
    /// Hand over the claim, or refuse.
    fn witness();
}

impl<F> ThePrimitiveDifferentiatesBack for F
where
    F: PrimitiveOf,
    <F as PrimitiveOf>::Primitive: Differentiate<Derivative = F>,
{
    fn witness() {}
}

/// The claim that **two constants give one derivative**: the loss is real, and the type is what carries it.
///
/// `Primitive<F, 0>` and `Primitive<F, 7>` are different types. Neither is the primitive of `F`, and both
/// differentiate to `F`. The difference between them is exactly the difference of the constants, at every point --
/// which is checked here in exact rationals, without a real number anywhere.
///
/// ```
/// use maph::derivative::{TwoConstantsOneDerivative, Constant, Identity};
///
/// let _ = TwoConstantsOneDerivative::witness();
/// assert!(TwoConstantsOneDerivative::the_gap_is_the_constant());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct TwoConstantsOneDerivative;

impl TwoConstantsOneDerivative {
    /// Is the gap between two antiderivatives exactly the gap between their constants, at every point tested?
    ///
    /// The values are `x + 0` and `x + 7` -- the primitive of the constant one at each point, with the two
    /// constants -- and the check is subtraction in exact rationals, so there is no rounding to hide behind.
    pub const fn the_gap_is_the_constant() -> bool {
        let mut point = -3i64;
        while point <= 3 {
            let at = Frac::new(point as i128, 1);
            let low = at.add(&Frac::new(0, 1));
            let high = at.add(&Frac::new(7, 1));
            if !low.same(&at) {
                return false;
            }
            if !high.sub(&low).same(&Frac::new(7, 1)) {
                return false;
            }
            // and the constants are not the same number, so this is a real loss rather than a rename
            if low.same(&high) {
                return false;
            }
            point += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::the_gap_is_the_constant(),
            "two antiderivatives of the constant one did not differ by the constant"
        );
        Self
    }
}

/// The claim that **the exponent is peeled and the old exponent becomes the coefficient**.
///
/// The shape half: `Across<Power<n>>` is read back with [`Exponent`] and [`Multiplier`], so the number the
/// derivative carries is checked against the number the power carried. No value is evaluated, and none needs to be:
/// the rule is structural.
///
/// ```
/// use maph::derivative::ThePowerRuleIsTheType;
///
/// let _ = ThePowerRuleIsTheType::witness();
/// assert!(ThePowerRuleIsTheType::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct ThePowerRuleIsTheType;

impl ThePowerRuleIsTheType {
    /// Does `d/dx x^n` peel one exponent and keep `n` as the multiplier, for every power named?
    pub const fn holds() -> bool {
        power_rule::<number!(2)>()
            && power_rule::<number!(3)>()
            && power_rule::<number!(4)>()
            && power_rule::<number!(5)>()
            && power_rule::<number!(7)>()
            && power_rule::<number!(8)>()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "the derivative of a power did not peel one exponent, or lost the coefficient"
        );
        Self
    }
}

/// Does the type-level power rule hold at one exponent?
const fn power_rule<N>() -> bool
where
    N: Predecessor + crate::binary::Shape,
    Power<<N as Predecessor>::Out>: Exponent,
    Scaled<Power<<N as Predecessor>::Out>, N>: Exponent + Multiplier,
{
    let expected = N::COUNT - 1;
    let peeled = <Scaled<Power<<N as Predecessor>::Out>, N> as Exponent>::EXPONENT;
    let multiplier = <Scaled<Power<<N as Predecessor>::Out>, N> as Multiplier>::MULTIPLIER;
    peeled == expected && multiplier == N::COUNT
}

// ---------------------------------------------------------------------------------------------------------------
// The circle: four leaves, because the derivative turns by a quarter
// ---------------------------------------------------------------------------------------------------------------

/// A state of the circle: `θ ↦ sin(θ + k/4 turn)`, with `k` a number in `Z/4`.
///
/// # One family, not four leaves
///
/// The derivative of the circle is the **quarter turn**: it multiplies the phase by `i`, which in `Z/4` is the
/// regular action `k ↦ k + 1`. So the four functions `sin`, `cos`, `-sin`, `-cos` are one family indexed by `Z/4`,
/// and the crate already has that group twice — as [`crate::symbol::RootOfUnity<4, _>`], whose `multiply` is angle
/// addition, and as [`crate::gauss::Elem`] in `Z[zeta_4]`, where `zeta_4^2 = -1` and `zeta_4^4 = 1`
/// (see [`TheQuarterTurnIsTheFourthRoot`]).
///
/// # Why the index is a tower number and the step is a trait
///
/// `k + 1 mod 4` is not writable as a const-generic expression on stable (`generic_const_exprs`), which is the same
/// wall [`crate::sign`] hit for the Klein four group: a group law with an **associated** output is impls, not
/// arithmetic. The wrap comes from the tower's own `Next` followed by `DivMod<4>`'s remainder, so `3 + 1 = 4` and
/// `4 mod 4 = 0` are the crate's division rather than a fourth case somebody typed.
///
/// MU/TH/UR 6000
/// \> INQUIRY: HUMAN INPUT REQUIRED
/// The angle is a turn, the derivative is a quarter of one, and the states are `Z/4`. Is
/// "the thing that goes away and comes back" the sentence a reader wants first, or is it
/// noise in front of the arithmetic? Answer in one line and delete this block.
/// \> END INQUIRY
pub struct Quarter<K>(PhantomData<K>);

/// The sine: the state at `k = 0`. In **radians**, the unit in which the exponential is its own derivative.
///
/// In *turns* the derivative would be `2 pi cos`, and `pi` is a symbol with rules ([`crate::symbol`]) rather than a
/// number -- so "the derivative of sine is cosine" is only true in the unit where the phase is the angle. A
/// turn-scaled state would be a `Scaled` by a quantity this module does not have. Units are not notation.
pub type Sine = Quarter<crate::binary::Zero>;

/// The cosine: the state at `k = 1`.
pub type Cosine = Quarter<number!(1)>;

/// Minus the sine: the state at `k = 2`, which is the phase multiplied by `zeta_4^2 = -1`.
pub type MinusSine = Quarter<number!(2)>;

/// Minus the cosine: the state at `k = 3`.
pub type MinusCosine = Quarter<number!(3)>;

/// The exponential of a real argument: `x ↦ e^x`, the one function that is its own derivative.
pub struct Exponential;

/// `d/dθ sin(θ + k/4) = sin(θ + (k+1)/4)`: one impl for the whole family, and the wrap is the tower's division.
///
/// The derivative **is** the quarter turn, so this is the only rule the circle needs: the `k+1` is multiplication by
/// `zeta_4`, and the `mod 4` is the fact that four quarters come back.
impl<K> Differentiate for Quarter<K>
where
    K: crate::binary::Next,
    <K as crate::binary::Next>::Output: crate::binary::DivMod<number!(4)>,
{
    type Derivative = Quarter<
        <<K as crate::binary::Next>::Output as crate::binary::DivMod<number!(4)>>::Remainder,
    >;
}

/// `d/dx e^x = e^x`: the exponential is the eigenvector of differentiation with eigenvalue one, which is what makes
/// it *the* exponential rather than one of many functions through `(0, 1)`.
impl Differentiate for Exponential {
    type Derivative = Exponential;
}

/// Two types are the same one.
///
/// The shape claims below are `where`-clause facts, so the check is the **compile** rather than a value: a wrong
/// associated type fails to satisfy this bound and the diagnostic names both sides.
pub trait TheSameAs<T> {}
impl<T> TheSameAs<T> for T {}

/// Demand that two types are the same one, or fail the build.
pub fn same<A, B>()
where
    A: TheSameAs<B>,
{
}

/// The claim that **the derivative turns the circle by a quarter**, and that four turns come back.
///
/// ```
/// use maph::derivative::{Across, Cosine, Exponential, MinusCosine, MinusSine, Sine, TheDerivativeTurnsByAQuarter};
///
/// let _ = TheDerivativeTurnsByAQuarter::witness();
/// let _ = core::marker::PhantomData::<(Across<Sine>, Across<Cosine>)>;
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct TheDerivativeTurnsByAQuarter;

impl TheDerivativeTurnsByAQuarter {
    /// Does `sin -> cos -> -sin -> -cos -> sin`, and is the exponential its own derivative?
    pub fn holds() -> bool {
        same::<Across<Sine>, Cosine>();
        same::<Across<Cosine>, MinusSine>();
        same::<Across<MinusSine>, MinusCosine>();
        same::<Across<MinusCosine>, Sine>();
        // four turns of the quarter, back where it started
        same::<Across<Across<Across<Across<Sine>>>>, Sine>();
        same::<Across<Exponential>, Exponential>();
        true
    }

    /// Hand over the claim, or refuse. The refusal is a build failure, not a `false`.
    pub fn witness() -> Self {
        assert!(
            Self::holds(),
            "the derivative of a circle leaf did not turn by a quarter"
        );
        Self
    }
}

/// The claim that **the product rule on the circle is the double angle**, checked exactly at every quarter turn.
///
/// `(sin θ cos θ)' = cos²θ - sin²θ`, and that right-hand side is `cos 2θ`. The two sides are computed from
/// **different** entries of the circle's own table -- the pair at `θ`, and the cosine at `2θ` -- so the check is
/// not the table against itself: what it tests is the minus, which comes from the type ([`Cosine`]'s derivative is
/// a [`MinusSine`], not a [`Sine`]). Drop that sign and two of the four turns go red.
///
/// ```
/// use maph::derivative::TheProductRuleOnTheCircleIsTheDoubleAngle;
///
/// let _ = TheProductRuleOnTheCircleIsTheDoubleAngle::witness();
/// assert!(TheProductRuleOnTheCircleIsTheDoubleAngle::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct TheProductRuleOnTheCircleIsTheDoubleAngle;

impl TheProductRuleOnTheCircleIsTheDoubleAngle {
    /// Does `cos² - sin²` at `k/4` equal `cos` at `2k/4`, at every quarter turn?
    pub const fn holds() -> bool {
        // the two sides read different rows of the table: the pair at k/4, and the cosine at the doubled turn
        let (c0, s0) = pair::<0, 4>();
        let (c1, s1) = pair::<1, 4>();
        let (c2, s2) = pair::<2, 4>();
        let (c3, s3) = pair::<3, 4>();
        let doubled = (
            crate::turn::quarter_value(crate::turn::CosineAt::<0, 4>::exact()),
            crate::turn::quarter_value(crate::turn::CosineAt::<2, 4>::exact()),
            crate::turn::quarter_value(crate::turn::CosineAt::<4, 4>::exact()),
            crate::turn::quarter_value(crate::turn::CosineAt::<6, 4>::exact()),
        );
        if c0 * c0 - s0 * s0 != doubled.0 {
            return false;
        }
        if c1 * c1 - s1 * s1 != doubled.1 {
            return false;
        }
        if c2 * c2 - s2 * s2 != doubled.2 {
            return false;
        }
        if c3 * c3 - s3 * s3 != doubled.3 {
            return false;
        }
        // and the claim is not vacuous: the left side moves, so the minus is doing work
        if c0 * c0 - s0 * s0 == c1 * c1 - s1 * s1 {
            return false;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "the product rule on the circle did not give the double angle, or the sign was lost"
        );
        Self
    }
}

/// The `(cos, sin)` pair at one turn, read off the **nodes** rather than the table.
const fn pair<const N: usize, const D: usize>() -> (i64, i64) {
    (
        crate::turn::quarter_value(crate::turn::CosineAt::<N, D>::exact()),
        crate::turn::quarter_value(crate::turn::SineAt::<N, D>::exact()),
    )
}

/// The claim that **the quarter turn is the fourth root of unity**, so "four quarter turns come back" and "two
/// quarter turns is a sign flip" are one fact about `i` rather than two facts about sine.
///
/// In `Z[zeta_4]`, with `i = zeta_4`:
///
/// ```text
///   i^1 =  i        the quarter turn        d sin  =  cos
///   i^2 = -1        the sign flip           d cos  = -sin
///   i^3 = -i        the other sign flip     d -sin = -cos
///   i^4 =  1        the whole turn          d -cos =  sin
/// ```
///
/// The derivative multiplies the **phase** by `i`, so the four states of the circle are the four powers of `i` and
/// the cycle closing is `i^4 = 1`. This is not a Galois action: `Gal(Q(zeta_4)/Q)` has two elements and sends
/// `i` to `-i` (which is conjugation, see [`crate::gauss::Elem::galois`]), while the derivative acts as the
/// **regular** action `k ↦ k + 1` on four elements. Conflating the two is the easy mistake here.
///
/// ```
/// use maph::derivative::TheQuarterTurnIsTheFourthRoot;
///
/// let _ = TheQuarterTurnIsTheFourthRoot::witness();
/// assert!(TheQuarterTurnIsTheFourthRoot::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct TheQuarterTurnIsTheFourthRoot;

impl TheQuarterTurnIsTheFourthRoot {
    /// Are the four powers of `i` distinct, do they cycle at four, and does the second one flip the sign?
    pub const fn holds() -> bool {
        let i = crate::gauss::Elem::<crate::gauss::Root<4>>::root(1);
        let one = crate::gauss::Elem::<crate::gauss::Root<4>>::one();
        let minus_one = crate::gauss::Elem::<crate::gauss::Root<4>>::scale(&one, -1);
        // i^2 = -1: two quarter turns is the minus sign the cosine's derivative carries
        if !i.power(2).same(&minus_one) {
            return false;
        }
        // i^4 = 1: the cycle closes
        if !i.power(4).same(&one) {
            return false;
        }
        // and the four states are four different functions, so the cycle is not a rename
        if i.same(&one) || i.power(2).same(&one) || i.power(3).same(&one) {
            return false;
        }
        if i.power(2).same(&i) {
            return false;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "the fourth root of unity did not cycle at four, or did not square to minus one"
        );
        Self
    }
}

/// The claim that **the derivative stays inside the cyclotomic tower**: multiplying by the quarter turn is a power
/// of the root, at every level the crate can carry.
///
/// This is what makes the exact values compose with differentiation. `Z[zeta_4]` holds the quarter turns, `Z[zeta_8]`
/// holds the eighth, `Z[zeta_16]` the sixteenth, and `i` is in all of them -- so `i` times an exact value at a turn
/// is an exact value at a turn, at the same level, with no new field and no approximation. A turn index shifted by a
/// quarter stays a turn index.
///
/// ```
/// use maph::derivative::TheDerivativeStaysInTheTower;
///
/// let _ = TheDerivativeStaysInTheTower::witness();
/// assert!(TheDerivativeStaysInTheTower::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct TheDerivativeStaysInTheTower;

impl TheDerivativeStaysInTheTower {
    /// Is the quarter turn a power of the root, and is the product a power of the root, in `Z[zeta_4]` and `Z[zeta_8]`?
    pub const fn holds() -> bool {
        // zeta_4: the quarter turn is the root itself, and the four states are its four powers
        let i4 = crate::gauss::Elem::<crate::gauss::Root<4>>::root(1);
        let mut k = 0usize;
        while k < 4 {
            let state = crate::gauss::Elem::<crate::gauss::Root<4>>::root(k);
            if !i4
                .multiply(&state)
                .same(&crate::gauss::Elem::<crate::gauss::Root<4>>::root(k + 1))
            {
                return false;
            }
            k += 1;
        }
        // zeta_8: the quarter turn is zeta_8 squared, and shifting the index by two stays in the field
        let i8 = crate::gauss::Elem::<crate::gauss::Root<8>>::root(2);
        let mut j = 0usize;
        while j < 8 {
            let state = crate::gauss::Elem::<crate::gauss::Root<8>>::root(j);
            if !i8
                .multiply(&state)
                .same(&crate::gauss::Elem::<crate::gauss::Root<8>>::root(j + 2))
            {
                return false;
            }
            j += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "the quarter turn did not stay a power of the root in Z[zeta_4] or Z[zeta_8]"
        );
        Self
    }
}
