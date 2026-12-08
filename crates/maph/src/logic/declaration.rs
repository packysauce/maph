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

/// A weak component of the declaration graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// The names in the component, sorted.
    pub names: Vec<&'static str>,
    /// Does the component contain at least one root?
    pub has_root: bool,
}

/// The declaration graph.
#[derive(Clone, Debug, Default)]
pub struct DeclGraph {
    nodes: Vec<Decl>,
    index: BTreeMap<&'static str, usize>,
}

impl DeclGraph {
    /// Build a graph from declarations.
    pub fn new(nodes: Vec<Decl>) -> Self {
        let mut index = BTreeMap::new();
        for (position, node) in nodes.iter().enumerate() {
            index.insert(node.name, position);
        }
        Self { nodes, index }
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

    /// The declarations, in name order.
    pub fn nodes(&self) -> &[Decl] {
        &self.nodes
    }

    /// How many edges the graph has.
    pub fn edges(&self) -> usize {
        self.nodes.iter().map(|node| node.needs.len()).sum()
    }

    /// How many roots the graph has.
    pub fn roots(&self) -> usize {
        self.nodes.iter().filter(|node| node.root).count()
    }

    /// The edges that name a declaration which does not exist.
    pub fn dangling(&self) -> Vec<(&'static str, &'static str)> {
        let mut found = Vec::new();
        for node in &self.nodes {
            for need in &node.needs {
                if !self.index.contains_key(need) {
                    found.push((node.name, *need));
                }
            }
        }
        found
    }

    /// The declarations reachable from any root.
    pub fn reachable(&self) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let mut queue: VecDeque<usize> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.root)
            .map(|(position, _)| position)
            .collect();
        while let Some(position) = queue.pop_front() {
            if seen[position] {
                continue;
            }
            seen[position] = true;
            for need in &self.nodes[position].needs {
                if let Some(target) = self.index.get(need) {
                    if !seen[*target] {
                        queue.push_back(*target);
                    }
                }
            }
        }
        seen
    }

    /// The declarations no root reaches, in name order.
    pub fn orphans(&self) -> Vec<&'static str> {
        let seen = self.reachable();
        let mut names: Vec<&'static str> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(position, _)| !seen[*position])
            .map(|(_, node)| node.name)
            .collect();
        names.sort_unstable();
        names
    }

    /// Every weak component, with whether it contains a root.
    pub fn components(&self) -> Vec<Component> {
        let mut adjacent: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        for (position, node) in self.nodes.iter().enumerate() {
            for need in &node.needs {
                if let Some(target) = self.index.get(need) {
                    adjacent[position].push(*target);
                    adjacent[*target].push(position);
                }
            }
        }

        let mut seen = vec![false; self.nodes.len()];
        let mut components = Vec::new();
        for start in 0..self.nodes.len() {
            if seen[start] {
                continue;
            }
            let mut queue = VecDeque::from([start]);
            let mut names = Vec::new();
            let mut has_root = false;
            while let Some(position) = queue.pop_front() {
                if seen[position] {
                    continue;
                }
                seen[position] = true;
                has_root |= self.nodes[position].root;
                names.push(self.nodes[position].name);
                for next in &adjacent[position] {
                    if !seen[*next] {
                        queue.push_back(*next);
                    }
                }
            }
            names.sort_unstable();
            components.push(Component { names, has_root });
        }
        components.sort_by(|left, right| left.names.cmp(&right.names));
        components
    }

    /// The components with no root.
    pub fn disconnected(&self) -> Vec<Component> {
        self.components()
            .into_iter()
            .filter(|component| !component.has_root)
            .collect()
    }

    /// A topological order, or the nodes left when a cycle prevents one.
    pub fn order(&self) -> Result<Vec<&'static str>, Vec<&'static str>> {
        let mut remaining: BTreeSet<&'static str> =
            self.nodes.iter().map(|node| node.name).collect();
        let mut ordered = Vec::new();
        loop {
            let ready: Vec<&'static str> = remaining
                .iter()
                .copied()
                .filter(|name| {
                    self.index
                        .get(name)
                        .map(|position| {
                            self.nodes[*position].needs.iter().all(|need| {
                                !remaining.contains(need) || !self.index.contains_key(need)
                            })
                        })
                        .unwrap_or(true)
                })
                .collect();
            if ready.is_empty() {
                break;
            }
            ordered.extend(ready.iter().copied());
            remaining.retain(|name| !ready.contains(name));
        }
        if remaining.is_empty() {
            Ok(ordered)
        } else {
            Err(remaining.into_iter().collect())
        }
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
            .nodes
            .iter()
            .filter(|node| node.kind != DeclKind::Function)
            .map(|node| node.name)
            .collect();
        loop {
            let ready: Vec<&'static str> = remaining
                .iter()
                .copied()
                .filter(|name| {
                    self.index
                        .get(name)
                        .map(|position| {
                            self.nodes[*position].needs.iter().all(|need| {
                                match self.index.get(need) {
                                    Some(target)
                                        if self.nodes[*target].kind != DeclKind::Function =>
                                    {
                                        !remaining.contains(need)
                                    }
                                    _ => true,
                                }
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
