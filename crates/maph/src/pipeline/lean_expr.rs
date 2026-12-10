//! The Lean `Expr` graph, without Lean syntax.
//!
//! Lean's kernel term language is `Lean.Expr`: `const`, `app`, `bvar`, `sort`, `lit`, `forallE`, `lam`, `letE`.
//! This module lowers the formula graph to that shape as a serializable node graph. A fixed Lean shim can read it,
//! build `Expr` values, and call `addDecl`; the theorem content never becomes Lean source.
//!
//! The serializer is deliberately explicit: `Nat.add`, `Nat.mul`, `Eq`, `And`, `Or`, `Not`, and `forallE` are
//! constants and applications, not notation. The shim is where implicit arguments and typeclass instances would be
//! synthesized, with `Lean.Meta.mkAppM` / `mkForallFVars`, if the graph is later used for elaboration.
//!
//! Lean is not installed in this checkout, so the Rust side is what is tested here: the graph is the contract, and a
//! shim can be checked with `lean --run` when the toolchain is available.

use serde::{Deserialize, Serialize};

use crate::formula::{Graph, Kind, Refusal, Ty};

/// One node of a serializable Lean expression.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tag", rename_all = "snake_case")]
pub enum LeanExprNode {
    /// `Expr.const name levels`.
    Const {
        /// The constant's name.
        name: String,
        /// Its universe levels.
        levels: Vec<u32>,
    },
    /// `Expr.app function argument`.
    App {
        /// The function node.
        function: usize,
        /// The argument node.
        argument: usize,
    },
    /// `Expr.bvar index`.
    #[serde(rename = "bvar")]
    BVar {
        /// The de Bruijn index.
        index: u32,
    },
    /// `Expr.sort level`.
    Sort {
        /// The universe level.
        level: u32,
    },
    /// `Expr.lit value`.
    Lit {
        /// The literal.
        value: i128,
        /// Its Lean type, by name.
        ty: String,
    },
    /// `Expr.forallE name ty body binderInfo`.
    ForallE {
        /// The binder name.
        name: String,
        /// The binder type.
        ty: usize,
        /// The body.
        body: usize,
        /// The binder info.
        binder_info: String,
    },
}

/// A Lean expression graph: nodes and a root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeanExprGraph {
    /// The nodes.
    pub nodes: Vec<LeanExprNode>,
    /// The root.
    pub root: usize,
}

impl LeanExprGraph {
    /// The graph as JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Lower a formula graph to a Lean `Expr` graph.
pub fn to_expr(graph: &Graph<'_>) -> Result<LeanExprGraph, Refusal> {
    let mut builder = Builder { nodes: Vec::new() };
    let root = convert(graph, graph.root, &mut builder)?;
    Ok(LeanExprGraph {
        nodes: builder.nodes,
        root,
    })
}

struct Builder {
    nodes: Vec<LeanExprNode>,
}

impl Builder {
    fn push(&mut self, node: LeanExprNode) -> usize {
        let id = self.nodes.len();
        self.nodes.push(node);
        id
    }

    fn constant(&mut self, name: &str, levels: &[u32]) -> usize {
        self.push(LeanExprNode::Const {
            name: name.to_string(),
            levels: levels.to_vec(),
        })
    }

    fn app(&mut self, function: usize, argument: usize) -> usize {
        self.push(LeanExprNode::App { function, argument })
    }

    fn apply(&mut self, function: usize, arguments: &[usize]) -> usize {
        let mut result = function;
        for argument in arguments {
            result = self.app(result, *argument);
        }
        result
    }

    fn sort(&mut self, level: u32) -> usize {
        self.push(LeanExprNode::Sort { level })
    }

    fn bvar(&mut self, index: u32) -> usize {
        self.push(LeanExprNode::BVar { index })
    }

    fn lit(&mut self, value: i128, ty: &str) -> usize {
        self.push(LeanExprNode::Lit {
            value,
            ty: ty.to_string(),
        })
    }

    fn forall_e(&mut self, name: &str, ty: usize, body: usize) -> usize {
        self.push(LeanExprNode::ForallE {
            name: name.to_string(),
            ty,
            body,
            binder_info: "default".to_string(),
        })
    }

    fn type_expr(&mut self, ty: Ty) -> Result<usize, Refusal> {
        Ok(match ty {
            Ty::Nat => self.constant("Nat", &[]),
            Ty::Int => self.constant("Int", &[]),
            Ty::Bool => self.constant("Bool", &[]),
            Ty::Prop => self.sort(0),
            Ty::Rat => self.constant("Rat", &[]),
            Ty::Real => self.constant("Real", &[]),
            Ty::Complex => self.constant("Complex", &[]),
            Ty::Type => self.sort(1),
            Ty::Named(data) => self.constant(data.name, &[]),
            Ty::Fun(_) => {
                return Err(Refusal::new(
                    "a function type",
                    "the Lean Expr serializer does not build arrow types yet",
                ));
            }
        })
    }
}

fn convert(graph: &Graph<'_>, id: u32, builder: &mut Builder) -> Result<usize, Refusal> {
    let node = &graph.nodes[id as usize];
    match &node.kind {
        Kind::Lit(value) => Ok(builder.lit(*value, "Nat")),
        Kind::Free(name) => Ok(builder.constant(name, &[])),
        Kind::Bound(index) => Ok(builder.bvar(*index)),
        Kind::Succ => {
            let child = convert(graph, node.inputs[0], builder)?;
            let succ = builder.constant("Nat.succ", &[]);
            Ok(builder.app(succ, child))
        }
        Kind::Add => binary_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.add"),
        Kind::Mul => binary_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.mul"),
        Kind::Sub => binary_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.sub"),
        Kind::Mod => binary_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.mod"),
        Kind::Pow => binary_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.pow"),
        Kind::Call(data) => {
            let function = builder.constant(data.name, &[]);
            let arguments: Vec<usize> = (0..node.arity as usize)
                .map(|index| convert(graph, node.inputs[index], builder))
                .collect::<Result<_, _>>()?;
            Ok(builder.apply(function, &arguments))
        }
        Kind::Eq => {
            let operand_ty = graph.nodes[node.inputs[0] as usize].ty;
            let left = convert(graph, node.inputs[0], builder)?;
            let right = convert(graph, node.inputs[1], builder)?;
            let ty = builder.type_expr(operand_ty)?;
            // `Eq` is universe-polymorphic. A proposition lives in `Sort 0`; a type like `Nat` lives in `Sort 1`.
            let level = if operand_ty == Ty::Prop { 0 } else { 1 };
            let eq = builder.constant("Eq", &[level]);
            Ok(builder.apply(eq, &[ty, left, right]))
        }
        Kind::Lt => relation_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.lt"),
        Kind::Le => relation_nat(graph, node.inputs[0], node.inputs[1], builder, "Nat.le"),
        Kind::Gt => {
            // `a > b` is `Nat.lt b a`.
            relation_nat(graph, node.inputs[1], node.inputs[0], builder, "Nat.lt")
        }
        Kind::And => proposition_binary(graph, node.inputs[0], node.inputs[1], builder, "And"),
        Kind::Or => proposition_binary(graph, node.inputs[0], node.inputs[1], builder, "Or"),
        Kind::Not => {
            let inner = convert(graph, node.inputs[0], builder)?;
            let not = builder.constant("Not", &[]);
            Ok(builder.app(not, inner))
        }
        Kind::Implies => {
            let antecedent = convert(graph, node.inputs[0], builder)?;
            let consequent = convert(graph, node.inputs[1], builder)?;
            Ok(builder.forall_e("_", antecedent, consequent))
        }
        Kind::Forall { name, domain } => {
            let body = convert(graph, node.inputs[0], builder)?;
            let ty = builder.type_expr(domain.ty())?;
            // A bounded domain's premise is the statement's own guard, so the Expr path refuses rather than
            // serialising a `Fin` it does not build. The Lean-source path writes the guard.
            if let Some(guard) = domain.guard(name) {
                return Err(Refusal::new(
                    format!("a binder with the premise `{guard}`"),
                    "the Lean Expr serializer does not build the guard of a bounded domain yet",
                ));
            }
            Ok(builder.forall_e(name, ty, body))
        }
        Kind::True => Ok(builder.constant("True", &[])),
        Kind::Div => Err(Refusal::new(
            "a quotient",
            "the Lean Expr serializer does not build division yet",
        )),
        Kind::Named(name) => Err(Refusal::new(
            format!("the definition `{name}`"),
            "the Lean Expr serializer resolves constants by name only for markers the crate declares",
        )),
        Kind::Nodup(_) | Kind::Residues { .. } => Err(Refusal::new(
            "a finite list claim",
            "the Lean Expr serializer does not build list expressions yet",
        )),
    }
}

fn binary_nat(
    graph: &Graph<'_>,
    left: u32,
    right: u32,
    builder: &mut Builder,
    constant: &str,
) -> Result<usize, Refusal> {
    let left = convert(graph, left, builder)?;
    let right = convert(graph, right, builder)?;
    let function = builder.constant(constant, &[]);
    Ok(builder.apply(function, &[left, right]))
}

fn relation_nat(
    graph: &Graph<'_>,
    left: u32,
    right: u32,
    builder: &mut Builder,
    constant: &str,
) -> Result<usize, Refusal> {
    binary_nat(graph, left, right, builder, constant)
}

fn proposition_binary(
    graph: &Graph<'_>,
    left: u32,
    right: u32,
    builder: &mut Builder,
    constant: &str,
) -> Result<usize, Refusal> {
    let left = convert(graph, left, builder)?;
    let right = convert(graph, right, builder)?;
    let function = builder.constant(constant, &[]);
    Ok(builder.apply(function, &[left, right]))
}
