#import "template.typ": *

#show: paper.with(
  title: "Proofs a compiler can refuse",
  subtitle: [An experience report on checking arithmetic with Rust's type system],
  author: "packy",
  affiliation: project,
  date: "Draft, December 2026",
  abstract: [
    A claim is a statement the compiler evaluates. Most are written as sentences:
    one block of code, checked while building and again as a test named after it.
    The structural ones are types, proved by a value of that type. This report
    describes a checker built on that pair, in which
    #facts.stats.claims_checked of #facts.stats.claims_registered registered
    claims are callable checks; the rest are generic, verdict mirrors, or
    vocabulary, while #facts.refusals.total
    programs exist for the sole purpose of not building.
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
#include "sections/06b-another-graph.typ"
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
