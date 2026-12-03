//! A proof made of Rust types and values, with two walks over the same steps.
//!
//! `ProofView` derives a type walk and a value walk. The type walk requires no
//! value; the value walk visits actual fields. `Evaluate` gives the steps their
//! meaning and uses Rust's type checker to connect their inputs and outputs.
//! A value walk describes the complete program, not a trace of a single run.
//!
//! A case split cannot produce different types in its two branches:
//!
//! ```compile_fail
//! use proofcarry::claims::{And, Or, True};
//! use proofcarry::typed::*;
//! let proof = Cases {
//!     choice: Given { name: "choice" },
//!     left_name: "left",
//!     left: Local { name: "left" },
//!     right_name: "right",
//!     right: Local { name: "right" },
//! };
//! let _: True = proof.evaluate(Or::<True, And<True, True>>::Left(True));
//! ```
//!
//! A projection cannot take apart something that is not a pair:
//!
//! ```compile_fail
//! use proofcarry::claims::True;
//! use proofcarry::typed::{Evaluate, Given, TakeFirst};
//! let proof = TakeFirst { step: Given { name: "h" } };
//! let _ = proof.evaluate(True);
//! ```

use std::marker::PhantomData;

use crate::binary::{Shape, Twice, TwicePlusOne, Zero};
use crate::claims::{And, Or};
pub use proofcarry_macros::ProofView;

/// One picture node.
#[derive(Debug, PartialEq, Eq)]
pub struct View {
    pub name: &'static str,
    pub detail: String,
    pub children: Vec<View>,
}

impl View {
    pub fn new(name: &'static str, detail: impl Into<String>, children: Vec<View>) -> Self {
        Self {
            name,
            detail: detail.into(),
            children,
        }
    }

    pub fn tree(&self) -> String {
        fn draw(node: &View, out: &mut String, prefix: &str, branch: &str) {
            out.push_str(&format!(
                "{prefix}{branch}{} ⊢ {}\n",
                node.name, node.detail
            ));
            let next = format!(
                "{prefix}{}",
                if branch.is_empty() {
                    ""
                } else if branch == "└─ " {
                    "   "
                } else {
                    "│  "
                }
            );
            for (i, child) in node.children.iter().enumerate() {
                draw(
                    child,
                    out,
                    &next,
                    if i + 1 == node.children.len() {
                        "└─ "
                    } else {
                        "├─ "
                    },
                );
            }
        }
        let mut out = String::new();
        draw(self, &mut out, "", "");
        out
    }
}

/// Two ways to inspect a step. `type_view` does not use a value.
pub trait ProofView {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output;
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output;
}

/// A destination for either walk.
pub trait Renderer {
    type Output;
    fn node(
        &mut self,
        name: &'static str,
        detail: String,
        children: Vec<Self::Output>,
    ) -> Self::Output;
}

/// Collect a walk as a tree for the text and graph renderers.
pub struct Tree;

impl Renderer for Tree {
    type Output = View;

    fn node(&mut self, name: &'static str, detail: String, children: Vec<View>) -> View {
        View::new(name, detail, children)
    }
}

/// Evaluate a proof step with an explicit input.
pub trait Evaluate<Input> {
    type Output;
    fn evaluate(&self, input: Input) -> Self::Output;
}

/// Write the step as a Lean term.
pub trait Lean {
    fn lean(&self) -> String;
}

/// The given input.
#[derive(Debug, ProofView)]
pub struct Given {
    #[detail]
    pub name: &'static str,
}

impl<Input: Copy> Evaluate<Input> for Given {
    type Output = Input;
    fn evaluate(&self, input: Input) -> Input {
        input
    }
}
impl Lean for Given {
    fn lean(&self) -> String {
        self.name.to_owned()
    }
}

/// The assumption supplied to a case branch.
#[derive(Debug, ProofView)]
pub struct Local {
    #[detail]
    pub name: &'static str,
}

impl<Input, Case> Evaluate<(Input, Case)> for Local {
    type Output = Case;
    fn evaluate(&self, (_, case): (Input, Case)) -> Case {
        case
    }
}
impl Lean for Local {
    fn lean(&self) -> String {
        self.name.to_owned()
    }
}

/// Use a step from the enclosing context inside a case.
#[derive(Debug, ProofView)]
pub struct Outer<T> {
    #[step]
    pub step: T,
}

impl<Input, Case, T: Evaluate<Input>> Evaluate<(Input, Case)> for Outer<T> {
    type Output = T::Output;
    fn evaluate(&self, (input, _): (Input, Case)) -> Self::Output {
        self.step.evaluate(input)
    }
}
impl<T: Lean> Lean for Outer<T> {
    fn lean(&self) -> String {
        self.step.lean()
    }
}

/// A pair that can be taken apart.
pub trait Parts {
    type First;
    type Second;
    fn parts(self) -> (Self::First, Self::Second);
}
impl<P, Q> Parts for And<P, Q> {
    type First = P;
    type Second = Q;
    fn parts(self) -> (P, Q) {
        (self.left, self.right)
    }
}

#[derive(Debug, ProofView)]
pub struct TakeFirst<T> {
    #[step]
    pub step: T,
}
impl<I, T: Evaluate<I>> Evaluate<I> for TakeFirst<T>
where
    T::Output: Parts,
{
    type Output = <T::Output as Parts>::First;
    fn evaluate(&self, input: I) -> Self::Output {
        self.step.evaluate(input).parts().0
    }
}
impl<T: Lean> Lean for TakeFirst<T> {
    fn lean(&self) -> String {
        format!("({}).1", self.step.lean())
    }
}

#[derive(Debug, ProofView)]
pub struct TakeSecond<T> {
    #[step]
    pub step: T,
}
impl<I, T: Evaluate<I>> Evaluate<I> for TakeSecond<T>
where
    T::Output: Parts,
{
    type Output = <T::Output as Parts>::Second;
    fn evaluate(&self, input: I) -> Self::Output {
        self.step.evaluate(input).parts().1
    }
}
impl<T: Lean> Lean for TakeSecond<T> {
    fn lean(&self) -> String {
        format!("({}).2", self.step.lean())
    }
}

#[derive(Debug, ProofView)]
pub struct Pair<L, R> {
    #[step]
    pub left: L,
    #[step]
    pub right: R,
}
impl<I: Copy, L: Evaluate<I>, R: Evaluate<I>> Evaluate<I> for Pair<L, R> {
    type Output = And<L::Output, R::Output>;
    fn evaluate(&self, input: I) -> Self::Output {
        And {
            left: self.left.evaluate(input),
            right: self.right.evaluate(input),
        }
    }
}
impl<L: Lean, R: Lean> Lean for Pair<L, R> {
    fn lean(&self) -> String {
        format!("⟨{}, {}⟩", self.left.lean(), self.right.lean())
    }
}

#[derive(ProofView)]
pub struct ChooseLeft<T, Other> {
    #[step]
    pub step: T,
    #[type_detail]
    pub other: PhantomData<Other>,
}
impl<T: std::fmt::Debug, Other> std::fmt::Debug for ChooseLeft<T, Other> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChooseLeft")
            .field("step", &self.step)
            .field("other", &std::any::type_name::<Other>())
            .finish()
    }
}
impl<I, T: Evaluate<I>, Other> Evaluate<I> for ChooseLeft<T, Other> {
    type Output = Or<T::Output, Other>;
    fn evaluate(&self, input: I) -> Self::Output {
        Or::Left(self.step.evaluate(input))
    }
}
impl<T: Lean, Other> Lean for ChooseLeft<T, Other> {
    fn lean(&self) -> String {
        format!("Or.inl ({})", self.step.lean())
    }
}

#[derive(ProofView)]
pub struct ChooseRight<T, Other> {
    #[step]
    pub step: T,
    #[type_detail]
    pub other: PhantomData<Other>,
}
impl<T: std::fmt::Debug, Other> std::fmt::Debug for ChooseRight<T, Other> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChooseRight")
            .field("step", &self.step)
            .field("other", &std::any::type_name::<Other>())
            .finish()
    }
}
impl<I, T: Evaluate<I>, Other> Evaluate<I> for ChooseRight<T, Other> {
    type Output = Or<Other, T::Output>;
    fn evaluate(&self, input: I) -> Self::Output {
        Or::Right(self.step.evaluate(input))
    }
}
impl<T: Lean, Other> Lean for ChooseRight<T, Other> {
    fn lean(&self) -> String {
        format!("Or.inr ({})", self.step.lean())
    }
}

/// A choice that can be split into two cases.
pub trait Choice {
    type Left;
    type Right;
    fn choice(self) -> Or<Self::Left, Self::Right>;
}
impl<P, Q> Choice for Or<P, Q> {
    type Left = P;
    type Right = Q;
    fn choice(self) -> Self {
        self
    }
}

#[derive(Debug, ProofView)]
pub struct Cases<C, L, R> {
    #[step]
    pub choice: C,
    #[detail]
    pub left_name: &'static str,
    #[step]
    pub left: L,
    #[detail]
    pub right_name: &'static str,
    #[step]
    pub right: R,
}
impl<I: Copy, C: Evaluate<I>, L, R> Evaluate<I> for Cases<C, L, R>
where
    C::Output: Choice,
    L: Evaluate<(I, <C::Output as Choice>::Left)>,
    R: Evaluate<(I, <C::Output as Choice>::Right), Output = L::Output>,
{
    type Output = L::Output;
    fn evaluate(&self, input: I) -> Self::Output {
        match self.choice.evaluate(input).choice() {
            Or::Left(value) => self.left.evaluate((input, value)),
            Or::Right(value) => self.right.evaluate((input, value)),
        }
    }
}
impl<C: Lean, L: Lean, R: Lean> Lean for Cases<C, L, R> {
    fn lean(&self) -> String {
        format!(
            "Or.elim ({}) (fun {} => {}) (fun {} => {})",
            self.choice.lean(),
            self.left_name,
            self.left.lean(),
            self.right_name,
            self.right.lean()
        )
    }
}

// The number types know how to draw themselves. Kept here, not in `binary`, so
// the core can build without an allocator.
impl ProofView for Zero {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        renderer.node("Zero", "0".to_owned(), Vec::new())
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        renderer.node("Zero", "0".to_owned(), Vec::new())
    }
}

impl<N: ProofView + Shape> ProofView for Twice<N> {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        let child = N::type_view(renderer);
        renderer.node("Twice", format!("{}", 2 * N::COUNT), vec![child])
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        let child = self.0.value_view(renderer);
        renderer.node("Twice", format!("{}", 2 * N::COUNT), vec![child])
    }
}

impl<N: ProofView + Shape> ProofView for TwicePlusOne<N> {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        let child = N::type_view(renderer);
        renderer.node("TwicePlusOne", format!("{}", 2 * N::COUNT + 1), vec![child])
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        let child = self.0.value_view(renderer);
        renderer.node("TwicePlusOne", format!("{}", 2 * N::COUNT + 1), vec![child])
    }
}
