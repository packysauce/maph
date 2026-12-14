//! Derivatives as types, and the constant of integration as a type parameter.
//!
//! The claims are the same two the module states, reached from **outside** the crate: a public item is only public
//! if a dependent can name it, and the shapes are the part a `pub(crate)` path would hide.

use maph::binary::number;
use maph::derivative::{
    Across, Composed, Constant, Cosine, Exponent, Exponential, Identity, MinusCosine, MinusSine,
    Multiplier, Power, Primitive, PrimitiveOf, Product, Scaled, Sine, Summed,
    ThePowerRuleIsTheType, ThePrimitiveDifferentiatesBack, TwoConstantsOneDerivative, up,
};

const POWER: ThePowerRuleIsTheType = ThePowerRuleIsTheType::witness();
const LOSS: TwoConstantsOneDerivative = TwoConstantsOneDerivative::witness();

/// Two types are the same one.
fn same<A, B>()
where
    A: SameAs<B>,
{
}

/// The equality, as a trait, so a claim can demand it in a `where` clause.
trait SameAs<T> {}
impl<T> SameAs<T> for T {}

#[test]
fn the_claims_hold() {
    let _ = (POWER, LOSS);
    assert!(ThePowerRuleIsTheType::holds());
    assert!(TwoConstantsOneDerivative::the_gap_is_the_constant());
    <Constant<1> as ThePrimitiveDifferentiatesBack>::witness();
}

#[test]
fn the_power_loses_one_exponent_and_keeps_the_old_one_as_its_coefficient() {
    // d/dx x^3 = 3 x^2, and the numbers are read back off the derived type
    type Cube = Power<number!(3)>;
    type TheSlope = Across<Cube>;
    assert_eq!(<TheSlope as Exponent>::EXPONENT, 2);
    assert_eq!(<TheSlope as Multiplier>::MULTIPLIER, 3);
    same::<TheSlope, Scaled<Power<number!(2)>, number!(3)>>();

    // an even exponent has to halve before it peels: d/dx x^4 = 4 x^3
    type Fourth = Power<number!(4)>;
    type FourthSlope = Across<Fourth>;
    assert_eq!(<FourthSlope as Exponent>::EXPONENT, 3);
    assert_eq!(<FourthSlope as Multiplier>::MULTIPLIER, 4);

    // x^8 is even twice over: 8 - 1 = 7, and 7 is what the peel has to produce
    type Eighth = Power<number!(8)>;
    type EighthSlope = Across<Eighth>;
    assert_eq!(<EighthSlope as Exponent>::EXPONENT, 7);
    assert_eq!(<EighthSlope as Multiplier>::MULTIPLIER, 8);
}

#[test]
fn a_constant_multiple_keeps_both_factors_written() {
    // d/dx (3 x^2) = 3 (2 x), and zero arithmetic happens in the type: the two multipliers nest
    type Square = Power<number!(2)>;
    type ThreeSquares = Scaled<Square, number!(3)>;
    type TheSlope = Across<ThreeSquares>;
    // (n f)' = n f', so the multiple is outside the derivative as well as inside it
    same::<TheSlope, Scaled<Across<Square>, number!(3)>>();
    assert_eq!(<TheSlope as Exponent>::EXPONENT, 1);
    assert_eq!(<TheSlope as Multiplier>::MULTIPLIER, 3);
}

#[test]
fn the_product_rule_is_the_type_of_the_derivative() {
    // f = x^2 + 1, g = x + 2: (fg)' = f'g + fg', and nothing applies the rule
    type F = Summed<Power<number!(2)>, Constant<1>>;
    type G = Summed<Identity, Constant<2>>;
    // the derivative of a product IS a sum of two products, by the impl and not by a case
    same::<Across<Product<F, G>>, Summed<Product<Across<F>, G>, Product<F, Across<G>>>>();
}

#[test]
fn the_chain_rule_composes_with_itself() {
    // (o after i)' = (o' after i) * i'
    type Outer = Power<number!(2)>;
    type Inner = Summed<Identity, Constant<1>>;
    type Both = Composed<Outer, Inner>;
    same::<Across<Both>, Product<Composed<Across<Outer>, Inner>, Across<Inner>>>();
}

#[test]
fn an_antiderivative_is_a_constructor_and_the_constant_is_the_choice() {
    // the primitive of the constant one, at two constants: different types, one derivative
    let with_none = up::<Constant<1>, 0>();
    let with_seven = up::<Constant<1>, 7>();
    let _ = with_none;
    let _ = with_seven;
    same::<Across<Primitive<Constant<1>, 0>>, Constant<1>>();
    same::<Across<Primitive<Constant<1>, 7>>, Constant<1>>();
    // and the declared primitive is the one the forward direction agrees with
    same::<Across<<Constant<1> as PrimitiveOf>::Primitive>, Constant<1>>();
    assert!(TwoConstantsOneDerivative::the_gap_is_the_constant());
}

#[test]
fn the_derivative_turns_the_circle_by_a_quarter() {
    use maph::derivative::{MinusCosine, MinusSine, Sine, TheDerivativeTurnsByAQuarter};
    let _ = TheDerivativeTurnsByAQuarter::witness();
    same::<Across<Sine>, Cosine>();
    same::<Across<Cosine>, MinusSine>();
    same::<Across<MinusSine>, MinusCosine>();
    same::<Across<MinusCosine>, Sine>();
    // four quarters is a whole turn, and the type says so
    same::<Across<Across<Across<Across<Sine>>>>, Sine>();
}

#[test]
fn the_exponential_is_its_own_derivative() {
    use maph::derivative::{Exponential, TheDerivativeTurnsByAQuarter};
    let _ = TheDerivativeTurnsByAQuarter::witness();
    same::<Across<Exponential>, Exponential>();
    // and so is the derivative of the derivative: the eigenvector is not a first-derivative accident
    same::<Across<Across<Exponential>>, Exponential>();
}

#[test]
fn the_product_rule_on_the_circle_is_the_double_angle() {
    use maph::derivative::TheProductRuleOnTheCircleIsTheDoubleAngle;
    let _ = TheProductRuleOnTheCircleIsTheDoubleAngle::witness();
    assert!(TheProductRuleOnTheCircleIsTheDoubleAngle::holds());
}

#[test]
fn the_chain_rule_reaches_a_circle_leaf() {
    // d/dx cos(x^2 + 1) = (-sin(x^2 + 1)) * (2x)
    use maph::derivative::MinusSine;
    type Inner = Summed<Power<number!(2)>, Constant<1>>;
    type Both = Composed<Cosine, Inner>;
    same::<Across<Both>, Product<Composed<MinusSine, Inner>, Across<Inner>>>();
    // and the exponential composed with a sum differentiates without help
    type Wrapped = Composed<Exponential, Inner>;
    same::<Across<Wrapped>, Product<Composed<Exponential, Inner>, Across<Inner>>>();
}

#[test]
fn the_quarter_turn_is_the_fourth_root_of_unity() {
    use maph::derivative::{TheDerivativeStaysInTheTower, TheQuarterTurnIsTheFourthRoot};
    let _ = TheQuarterTurnIsTheFourthRoot::witness();
    let _ = TheDerivativeStaysInTheTower::witness();
    assert!(TheQuarterTurnIsTheFourthRoot::holds());
    assert!(TheDerivativeStaysInTheTower::holds());
}

#[test]
fn the_states_are_one_family_indexed_by_z_over_four() {
    use maph::derivative::Quarter;
    // the cycle is the tower's successor and then its remainder mod four: 3 + 1 = 4, and 4 mod 4 = 0
    same::<Across<Quarter<number!(0)>>, Quarter<number!(1)>>();
    same::<Across<Quarter<number!(1)>>, Quarter<number!(2)>>();
    same::<Across<Quarter<number!(2)>>, Quarter<number!(3)>>();
    same::<Across<Quarter<number!(3)>>, Quarter<number!(0)>>();
    // and the aliases name the same four types, so the family is the circle rather than a parallel one
    same::<Quarter<number!(0)>, Sine>();
    same::<Quarter<number!(1)>, Cosine>();
    same::<Quarter<number!(2)>, MinusSine>();
    same::<Quarter<number!(3)>, MinusCosine>();
}

#[test]
fn a_child_may_call_them_bert_and_ernie() {
    // The game this crate is playing: the names are yours. Nothing below uses the word "sine".
    use maph::derivative::{
        Composed, Constant, Cosine, Differentiate, Power, Product, Summed,
        TheProductRuleOnTheCircleIsTheDoubleAngle, TheSameAs,
    };
    use maph::derivative::{MinusCosine, MinusSine, Sine};

    type Bert = Sine; // the child's name for the first one
    type Ernie = Cosine; // and the second
    type NotBert = MinusSine; // the third is the first, turned over
    type NotErnie = MinusCosine; // the fourth is the second, turned over

    // the four rules, stated only in the child's names
    same::<Across<Bert>, Ernie>();
    same::<Across<Ernie>, NotBert>();
    same::<Across<NotBert>, NotErnie>();
    same::<Across<NotErnie>, Bert>();
    // four turns is where you started
    same::<Across<Across<Across<Across<Bert>>>>, Bert>();

    // and the compound one: the derivative of Bert-with-Ernie is the difference of the
    // squares, which the table still confirms at every quarter turn
    fn the_product_rule_holds<T, U>()
    where
        T: Differentiate,
        U: Differentiate,
        Across<Product<T, U>>: TheSameAs<Summed<Product<Across<T>, U>, Product<T, Across<U>>>>,
    {
    }
    the_product_rule_holds::<Bert, Ernie>();
    assert!(TheProductRuleOnTheCircleIsTheDoubleAngle::holds());

    // a composition still differentiates, in whichever names the composition was written
    type Inner = Summed<Power<number!(2)>, Constant<1>>;
    same::<Across<Composed<Bert, Inner>>, Product<Composed<Ernie, Inner>, Across<Inner>>>();
}
