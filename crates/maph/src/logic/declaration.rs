//! The declaration graph: claims, statements, functions, and the edges the registry already knows.
//!
//! The expression IR says what a term is. This graph says what is **connected to what**. Nodes are the registry's
//! declarations; edges are the calls and `needs` the registry already carries. Roots are claims and statements.
//!
//! The graph does not check truth. It checks **reachability**:
//!
//! - `dangling` — an edge names a declaration that does not exist;
//! - `orphan` — a declaration no root reaches;
//! - `component` — a weak component with no root;
//! - `cycle` — a dependency cycle.
//!
//! A definition that is intentionally unreferenced is a library entry, not an error; the caller decides whether to
//! fail on orphans. Dangling and cycles are always findings.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub use crate::depgraph::Component;
pub use crate::depgraph::Walk;
use crate::depgraph::{DepGraph, DepNode, Text, Visitor, Walk as _};
use crate::registry::{ClaimSpec, DeclKind, DeclSpec, SentenceSpec, inventory};

/// One declaration and the declarations it needs.
#[derive(Clone, Debug)]
pub struct Decl {
    /// The name, which is also its identity.
    pub name: &'static str,
    /// What it is.
    pub kind: DeclKind,
    /// The declarations it needs, by name.
    pub needs: Vec<&'static str>,
    /// Is it a root? Claims and statements are; functions are not.
    pub root: bool,
}

/// The declaration graph.
#[derive(Clone, Debug, Default)]
pub struct DeclGraph {
    inner: DepGraph<Decl>,
}

impl DepNode for Decl {
    fn name(&self) -> &'static str {
        self.name
    }

    fn needs(&self) -> &[&'static str] {
        &self.needs
    }

    fn is_root(&self) -> bool {
        self.root
    }
}

impl DeclGraph {
    /// Build a graph from declarations.
    pub fn new(nodes: Vec<Decl>) -> Self {
        Self {
            inner: DepGraph::new(nodes),
        }
    }

    /// Build it from the linker registry.
    ///
    /// The registry already has the two halves: `ClaimSpec::needs` / `SentenceSpec::needs` for the declarations
    /// that said what they rest on, and `FunctionSpec::calls` for the calls the macro read off the body. The
    /// intersection is the graph. Calls to names outside the registry (`assert`, `Vec::push`) are ignored; an
    /// explicit `needs` that names nothing is kept, because that is a finding rather than external noise.
    #[cfg(feature = "registry")]
    pub fn from_registry() -> Self {
        let mut by_name: BTreeMap<&'static str, Decl> = BTreeMap::new();

        for claim in inventory::iter::<ClaimSpec>() {
            if !claim.is_claim {
                continue;
            }
            by_name.entry(claim.name).or_insert(Decl {
                name: claim.name,
                kind: DeclKind::Claim,
                needs: Vec::new(),
                root: true,
            });
        }
        for sentence in inventory::iter::<SentenceSpec>() {
            by_name.entry(sentence.name).or_insert(Decl {
                name: sentence.name,
                kind: DeclKind::Statement,
                needs: Vec::new(),
                root: true,
            });
        }
        for function in crate::registry::functions() {
            by_name.entry(function.name).or_insert(Decl {
                name: function.name,
                kind: DeclKind::Function,
                needs: Vec::new(),
                root: false,
            });
        }
        for declaration in inventory::iter::<DeclSpec>() {
            by_name
                .entry(declaration.name)
                .and_modify(|node| {
                    node.root |= declaration.root;
                    if matches!(declaration.kind, DeclKind::Claim | DeclKind::Statement) {
                        node.kind = declaration.kind;
                    }
                })
                .or_insert(Decl {
                    name: declaration.name,
                    kind: declaration.kind,
                    needs: Vec::new(),
                    root: declaration.root,
                });
        }

        let declared: BTreeSet<&'static str> = by_name.keys().copied().collect();

        for claim in inventory::iter::<ClaimSpec>() {
            if !claim.is_claim {
                continue;
            }
            let Some(node) = by_name.get_mut(claim.name) else {
                continue;
            };
            for need in claim.needs {
                if !node.needs.contains(need) {
                    node.needs.push(need);
                }
            }
        }
        for sentence in inventory::iter::<SentenceSpec>() {
            let Some(node) = by_name.get_mut(sentence.name) else {
                continue;
            };
            for need in sentence.needs {
                if !node.needs.contains(need) {
                    node.needs.push(need);
                }
            }
        }
        for function in crate::registry::functions() {
            let Some(node) = by_name.get_mut(function.name) else {
                continue;
            };
            for call in function.calls {
                if declared.contains(*call) && !node.needs.contains(call) {
                    node.needs.push(call);
                }
            }
            for rule in function.rules {
                if !rule.claim.is_empty()
                    && declared.contains(rule.claim)
                    && !node.needs.contains(&rule.claim)
                {
                    node.needs.push(rule.claim);
                }
            }
        }
        for declaration in inventory::iter::<DeclSpec>() {
            let Some(node) = by_name.get_mut(declaration.name) else {
                continue;
            };
            for call in declaration.calls {
                if declared.contains(*call) && !node.needs.contains(call) {
                    node.needs.push(call);
                }
            }
        }

        Self::new(by_name.into_values().collect())
    }

    /// The nodes left over when the graph is cyclic.
    pub fn cycle(&self) -> Option<Vec<&'static str>> {
        self.order().err()
    }

    /// The claim/statement dependencies that form a cycle.
    ///
    /// Function calls are ignored here: a pair of functions may call each other without making the theorems
    /// circular. The proof graph is the subgraph of claims and statements.
    pub fn claim_cycle(&self) -> Option<Vec<&'static str>> {
        let mut remaining: BTreeSet<&'static str> = self
            .nodes()
            .iter()
            .filter(|node| node.kind != DeclKind::Function)
            .map(|node| node.name)
            .collect();
        loop {
            let ready: Vec<&'static str> = remaining
                .iter()
                .copied()
                .filter(|name| {
                    self.node(name)
                        .map(|node| {
                            node.needs.iter().all(|need| match self.node(need) {
                                Some(target) if target.kind != DeclKind::Function => {
                                    !remaining.contains(need)
                                }
                                _ => true,
                            })
                        })
                        .unwrap_or(true)
                })
                .collect();
            if ready.is_empty() {
                break;
            }
            remaining.retain(|name| !ready.contains(name));
        }
        if remaining.is_empty() {
            None
        } else {
            Some(remaining.into_iter().collect())
        }
    }
}

impl From<DeclGraph> for DepGraph<Decl> {
    fn from(graph: DeclGraph) -> Self {
        graph.inner
    }
}

impl Walk for DeclGraph {
    type Node = Decl;

    fn walk<V: Visitor<Decl>>(&self, visitor: &mut V) -> Result<V::Final, V::Error> {
        self.inner.walk(visitor)
    }
}

impl DeclGraph {
    /// The same generic text traveller as the claim graph.
    pub fn text(&self) -> Vec<String> {
        let mut visitor = Text::of(self.clone());
        let _ = self.walk(&mut visitor);
        visitor.lines
    }
}

impl core::ops::Deref for DeclGraph {
    type Target = DepGraph<Decl>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &'static str, kind: DeclKind, needs: Vec<&'static str>, root: bool) -> Decl {
        Decl {
            name,
            kind,
            needs,
            root,
        }
    }

    fn graph() -> DeclGraph {
        DeclGraph::new(vec![
            node("theorem", DeclKind::Claim, vec!["lemma", "helper"], true),
            node("lemma", DeclKind::Statement, vec!["helper"], true),
            node("helper", DeclKind::Function, vec![], false),
            node("orphan", DeclKind::Function, vec![], false),
            node(
                "missing",
                DeclKind::Function,
                vec!["nowhere", "orphan"],
                false,
            ),
        ])
    }

    #[test]
    fn reachability_separates_the_orphan() {
        let graph = graph();
        assert_eq!(graph.orphans(), vec!["missing", "orphan"]);
        assert!(
            graph.reachable()[2],
            "helper is reached through the theorem"
        );
    }

    #[test]
    fn a_dangling_edge_is_a_finding() {
        let graph = graph();
        assert_eq!(graph.dangling(), vec![("missing", "nowhere")]);
    }

    #[test]
    fn a_component_without_a_root_is_disconnected() {
        let graph = graph();
        let disconnected = graph.disconnected();
        assert_eq!(disconnected.len(), 1);
        assert_eq!(disconnected[0].names, vec!["missing", "orphan"]);
        assert!(!disconnected[0].has_root);
    }

    #[test]
    fn a_cycle_is_the_order_failure() {
        let graph = DeclGraph::new(vec![
            node("a", DeclKind::Function, vec!["b"], false),
            node("b", DeclKind::Function, vec!["a"], false),
        ]);
        assert_eq!(graph.cycle(), Some(vec!["a", "b"]));
    }

    #[test]
    fn a_dag_orders_after_its_needs() {
        let graph = DeclGraph::new(vec![
            node("a", DeclKind::Function, vec!["b"], false),
            node("b", DeclKind::Function, vec!["c"], false),
            node("c", DeclKind::Function, vec![], false),
        ]);
        assert_eq!(graph.order().unwrap(), vec!["c", "b", "a"]);
    }

    #[test]
    fn a_function_call_cycle_is_not_a_claim_cycle() {
        let graph = DeclGraph::new(vec![
            node("theorem", DeclKind::Claim, vec!["f"], true),
            node("f", DeclKind::Function, vec!["g"], false),
            node("g", DeclKind::Function, vec!["f"], false),
        ]);
        assert!(graph.claim_cycle().is_none());
        let cycle = graph.cycle().expect("the call graph is cyclic");
        assert!(cycle.contains(&"f") && cycle.contains(&"g"));
    }

    #[test]
    fn a_claim_cycle_is_a_claim_cycle() {
        let graph = DeclGraph::new(vec![
            node("a", DeclKind::Claim, vec!["b"], true),
            node("b", DeclKind::Statement, vec!["a"], true),
        ]);
        assert_eq!(graph.claim_cycle(), Some(vec!["a", "b"]));
    }
}
