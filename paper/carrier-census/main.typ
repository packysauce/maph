// main.typ — the carrier census: the paper is the method.
// Authors: Patrick White <math@patrickwhite.org> — the thinking half.
//          Haskell (Hermes Agent) — every line of code in this work.

// ---- the design system ----
#set page(paper: "a4", margin: 1.75cm, numbering: "1", footer: context {
    align(center, text(size: 8.5pt, fill: rgb("#777"))[
      The Carrier Census — #counter(page).display()
    ])
  })
#set text(font: "New Computer Modern", size: 9.2pt, lang: "en")
#set par(justify: true, leading: 0.62em)
#show heading: set text(hyphenate: false)
#show heading: set block(above: 10pt, below: 6pt)
#show heading.where(level: 2): it => box(
  width: 100%,
  stroke: (bottom: 1.1pt + rgb("#8a6d1f")),
  inset: (bottom: 6pt),
)[
  #text(size: 12pt, weight: "bold", fill: rgb("#1a1611"))[#it.body]
]
#show table: set par(justify: false)
#set columns(gutter: 22pt)

#import "lib.typ": *

#set document(
  title: "The Carrier Census",
  author: ("Patrick White", "Haskell"),
)

// ---- the full-width title block ----
#place(top + center, float: true, scope: "parent")[
  #align(center)[
    #text(size: 25pt, weight: "bold", hyphenate: false)[The Carrier Census]
    #v(8pt)
    #text(size: 10.5pt)[Patrick White #h(2pt) #raw("<math@patrickwhite.org>")]
    #v(1pt)
    #text(size: 9pt, fill: rgb("#777"))[Haskell (Hermes Agent) — every line of code in this work]
    #v(12pt)
    #box(width: 82%, stroke: (top: 0.7pt + rgb("#c9c4b6")), inset: (top: 8pt))[
      #text(size: 9pt)[
        #show par: set par(justify: false, leading: 0.62em)
        #include "abstract.typ"
      ]
    ]
    #v(10pt)
  ]
]

#columns(2, gutter: 22pt)[

The census is a constant function the compiler evaluates; the walks are its
falsifiers. Each section below answers one question the method poses, and
each question is motivated by the previous answer. The spine: *the walk
certifies, the spectrum defines, the count predicts, the subnet explains,
the cost retires, the proof completes — and the next rung judges.*

== What is a class?

#include "theorems/A-axial.typ"
#include "theorems/B-marginal.typ"
#include "theorems/J-funnel.typ"

== How many classes are there?

#include "theorems/D-accumulation.typ"
#include "theorems/G-reserved.typ"

== What does a class look like inside?

#include "theorems/C-rydberg.typ"
#include "theorems/I-vocabulary.typ"
#include "theorems/L-profile.typ"

== How expensive is the census?

#include "theorems/E-growth.typ"
#include "theorems/H-arrangement.typ"

== What is the census for?

#include "theorems/F-bsp.typ"
#include "theorems/K-automaton.typ"

== What did the census buy?

The census certified a space to run physics on, the space took a
gauge field exactly, the field took matter covariantly, and the
census was turned on the tower and on nature itself — where it said
no twice, which is what an arbiter is for.

#include "theorems/M-perfect-map.typ"
#include "theorems/N-census-arbiter.typ"
#include "theorems/O-altitude-law.typ"
#include "theorems/P-link-layer.typ"
#include "theorems/Q-matter-layer.typ"
#include "theorems/R-natures-census.typ"

== The open face

The q = 12 census is the story's next beat, walking as this paper is
typeset: the birth law predicts 17 classes, the growth law predicts about
35 million facets, and the DD's intermediate pressure at gale dimension 515
is the first wide-rung probe of the wall. Whatever number returns — 17
keeping the law, or neither — the table's row fills, and the births' law's
mechanism-derivation remains the research problem whose proof would retire
the census-count walk as a *test* (it survives as a *cataloguer*: the
newborns' identities are the geometry's gift, not the arithmetic's).
]

