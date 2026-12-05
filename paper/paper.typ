#import "template.typ": *

#show: paper.with(
  title: "Proofs a compiler can refuse",
  subtitle: [An experience report on checking arithmetic with Rust's type system],
  author: "packy",
  affiliation: "ProofCarry",
  date: "Draft, December 2026",
  abstract: [
    A claim is a Rust type; a receipt is a value of that type; the claim holds
    exactly when the type can be filled. This report describes a checker built on
    that sentence, in which #facts.stats.claims_registered claims across
    #facts.modules.files modules are registered and the Rust compiler evaluates
    every one that is a check, while #facts.refusals.total programs exist for the
    sole purpose of not building.
    I describe the mechanism, the discipline that keeps a green build from being
    mistaken for evidence, and the vocabulary for the parts of an argument the
    type system cannot reach: checked, cited, and blank leaves in a ledger. The
    report is explicit about what the artifact establishes and what it does not.
  ],
  keywords: (
    "proof checking",
    "Rust",
    "type-level programming",
    "falsifiability",
    "proof engineering",
  ),
)

#include "sections/01-introduction.typ"
#include "sections/02-mechanism.typ"
#include "sections/03-envelope.typ"
#include "sections/04-evidence.typ"
#include "sections/05-where-it-stops.typ"
#include "sections/06-two-arguments.typ"
#include "sections/07-lean.typ"
#include "sections/08-measurements.typ"
#include "sections/09-related-work.typ"
#include "sections/10-limits.typ"
#include "sections/11-conclusion.typ"
#counter(heading).update(0)
#set heading(numbering: "A.1")
#include "sections/a-reproduce.typ"
#include "sections/b-registry.typ"

#bibliography("refs.bib", style: "ieee")
