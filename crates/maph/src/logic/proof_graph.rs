//! Proof terms as a graph, with one Lean renderer.
//!
//! The written form's `Proof` is already a tree: `Refl`, `Lemma`, `Decide`, `Hole`, `Var`, `Maker`, `Take`. This
//! module makes the tree explicit as a runtime node graph and gives it one dialect. The proof is evidence, not a
//! formula, so it stays a separate graph from `formula::Graph`; the statement and the proof meet at the theorem,
//! not in the same node enum.
//!
//! The graph does not check the proof. It spells it. A `Hole` is refused by name, never printed as `sorry`.

use crate::formula::Refusal;
use crate::sheet::Proof;

/// One proof operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofKind<'a> {
    /// A reflexive proof.
    Refl,
    /// A named lemma.
    Lemma(&'a str),
    /// A decision procedure.
    Decide,
    /// An unfilled proof.
    Hole,
    /// A hypothesis, by name.
    Var(&'a str),
    /// A maker applied to its parts.
    Maker(&'a str),
    /// One part of a value, by field name.
    Take(&'a str),
}

/// One node in a proof graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofNode<'a> {
    /// The operation.
    pub kind: ProofKind<'a>,
    /// The children, in source order.
    pub inputs: Vec<u32>,
}

/// A proof graph, borrowing the names it was lowered from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofBuf<'a> {
    /// The nodes.
    pub nodes: Vec<ProofNode<'a>>,
    /// The root.
    pub root: u32,
}

impl<'a> ProofBuf<'a> {
    /// An empty graph.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            root: 0,
        }
    }

    /// Add a node and return its id.
    pub fn push(&mut self, kind: ProofKind<'a>, inputs: Vec<u32>) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(ProofNode { kind, inputs });
        id
    }

    /// Set the root.
    pub fn finish(mut self, root: u32) -> Self {
        self.root = root;
        self
    }

    /// Render the proof with a dialect.
    pub fn render<R: ProofRenderer>(&self, renderer: &mut R) -> Result<R::Output, R::Error> {
        render(self, self.root, renderer)
    }
}

impl Default for ProofBuf<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// A destination for a proof graph.
pub trait ProofRenderer {
    /// What one rendered proof is.
    type Output;
    /// How the dialect refuses a proof.
    type Error;

    /// One node, with its children already rendered.
    fn node(
        &mut self,
        kind: &ProofKind<'_>,
        children: &[Self::Output],
    ) -> Result<Self::Output, Self::Error>;
}

/// The Lean dialect.
pub struct Lean;

impl ProofRenderer for Lean {
    type Output = String;
    type Error = Refusal;

    fn node(&mut self, kind: &ProofKind<'_>, children: &[String]) -> Result<String, Self::Error> {
        Ok(match kind {
            ProofKind::Refl => "rfl".to_string(),
            ProofKind::Lemma(name) => (*name).to_string(),
            ProofKind::Decide => "by decide".to_string(),
            ProofKind::Hole => {
                return Err(Refusal::new(
                    "an unfilled proof",
                    "a hole has no term, and `sorry` would compile without meaning it",
                ));
            }
            ProofKind::Var(name) => (*name).to_string(),
            ProofKind::Maker(name) => format!("({name} {})", children.join(" ")),
            ProofKind::Take(part) => {
                let field = match *part {
                    "left" => "1",
                    "right" => "2",
                    other => {
                        return Err(Refusal::new(
                            format!("the field `{other}`"),
                            "only `left` and `right` have a Lean projection",
                        ));
                    }
                };
                let inner = &children[0];
                let atomic = inner
                    .chars()
                    .all(|character| character.is_alphanumeric() || character == '_');
                if atomic {
                    format!("{inner}.{field}")
                } else {
                    format!("({inner}).{field}")
                }
            }
        })
    }
}

fn render<'a, R: ProofRenderer>(
    graph: &ProofBuf<'a>,
    id: u32,
    renderer: &mut R,
) -> Result<R::Output, R::Error> {
    let node = &graph.nodes[id as usize];
    let mut children = Vec::new();
    for input in &node.inputs {
        children.push(render(graph, *input, renderer)?);
    }
    renderer.node(&node.kind, &children)
}

impl Proof {
    /// Lower the written-form proof to a proof graph.
    pub fn to_proof_graph(&self) -> ProofBuf<'_> {
        let mut builder = ProofBuf::new();
        let root = lower(self, &mut builder);
        builder.finish(root)
    }
}

fn lower<'a>(proof: &'a Proof, builder: &mut ProofBuf<'a>) -> u32 {
    match proof {
        Proof::Refl => builder.push(ProofKind::Refl, Vec::new()),
        Proof::Lemma(name) => builder.push(ProofKind::Lemma(name), Vec::new()),
        Proof::Decide => builder.push(ProofKind::Decide, Vec::new()),
        Proof::Hole => builder.push(ProofKind::Hole, Vec::new()),
        Proof::Var(name) => builder.push(ProofKind::Var(name), Vec::new()),
        Proof::Maker { name, parts } => {
            let inputs: Vec<u32> = parts.iter().map(|part| lower(part, builder)).collect();
            builder.push(ProofKind::Maker(name), inputs)
        }
        Proof::Take { part, of } => {
            let input = lower(of, builder);
            builder.push(ProofKind::Take(part), vec![input])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_maker_is_one_node_with_its_parts() {
        let proof = Proof::Maker {
            name: "And.intro".to_string(),
            parts: vec![Proof::Var("h".to_string()), Proof::Var("h".to_string())],
        };
        assert_eq!(
            proof.to_proof_graph().render(&mut Lean).unwrap(),
            "(And.intro h h)"
        );
    }

    #[test]
    fn a_hole_is_refused_not_rendered() {
        let proof = Proof::Hole;
        assert!(proof.to_proof_graph().render(&mut Lean).is_err());
    }

    #[test]
    fn a_take_projects_the_part() {
        let proof = Proof::Take {
            part: "left".to_string(),
            of: Box::new(Proof::Var("h".to_string())),
        };
        assert_eq!(proof.to_proof_graph().render(&mut Lean).unwrap(), "h.1");
    }
}
