// template.typ — the look, and the environments that make the paper's subject visible.
//
// Everything visual lives here; the sections only say what they mean.  The facts
// come from data/facts.json, which paper/tools/collect.py derives from the crate.

#import "data/facts.typ": facts

// The project's name, in one place. The crate is `maph` and the binary is still
// `carry`; this is the name the work goes by.
#let project = "maph"

// A registry name is one long token, so a table cell has nowhere to break it.
// A zero-width space after each separator is a break opportunity and prints as
// nothing, so the cell wraps and the identifier still reads as itself.
#let breakable(name) = name.replace("_", "_\u{200B}")

#let project = "maph"

#let thousands(value) = {
  let digits = str(value)
  let out = ""
  let index = 0
  while index < digits.len() {
    if index > 0 and calc.rem(digits.len() - index, 3) == 0 {
      out = out + ","
    }
    out = out + digits.at(index)
    index += 1
  }
  out
}

#let ink = rgb("#1d1d1d")
#let muted = rgb("#666666")
#let accent = rgb("#3b6ea5")
#let rule = rgb("#d5d5d5")

// An unfinished thought, rendered as a MU/TH/UR readout so it cannot be skimmed
// past. The frame is the signal; the body stays in sentence case so it is still
// readable when you sit down to answer it.
#let todo(body) = block(
  width: 100%,
  breakable: false,
  fill: rgb("#0a0f0a"),
  stroke: 0.8pt + rgb("#3f7f3f"),
  inset: (x: 9pt, y: 8pt),
  radius: 2pt,
  above: 11pt,
  below: 9pt,
)[
  #set text(font: "DejaVu Sans Mono", size: 7.4pt, fill: rgb("#8fce8f"))
  #set par(justify: false, leading: 0.62em, first-line-indent: 0em, spacing: 0.7em)
  MU/TH/UR 6000 \
  \> INQUIRY: HUMAN INPUT REQUIRED
  #v(5pt)
  #text(fill: rgb("#d9ffd9"))[#body]
  #v(5pt)
  \> END INQUIRY
]

// A theorem-shaped statement. Numbered sequentially; the paper is short enough
// that section-scoped numbers buy nothing.
#let thm(kind: "Theorem", body) = {
  counter("thm").step()
  block(above: 9pt, below: 9pt)[
    #text(weight: "bold")[#kind #context counter("thm").display().] #body
  ]
}

#let proof(body) = block(above: 4pt, below: 9pt)[
  #text(style: "italic")[Proof.] #body #h(1fr) #sym.qed
]

// The project's own shape: the claim as a sentence, what carries it, and how.
#let carried(statement: [], by: none, route: none, status: "checked") = block(
  width: 100%,
  fill: rgb("#f6f8fb"),
  stroke: (left: 2.5pt + accent),
  inset: (x: 9pt, y: 7pt),
  radius: (right: 2pt),
  above: 9pt,
  below: 9pt,
)[
  #text(size: 7.6pt, weight: "bold", fill: accent)[#upper(status)]
  #if route != none [
    #h(0.8em)
    #text(size: 7.6pt, fill: muted)[route: #route]
  ]
  #block(above: 4pt, width: 100%)[
    #set par(first-line-indent: 0em, justify: false)
    #statement
  ]
  #if by != none [
    #block(above: 3pt, width: 100%)[
      #set par(first-line-indent: 0em)
      #text(size: 8.2pt, fill: muted)[Carried by #by]
    ]
  ]
]

// A table with three rules: above the head, under it, and below the body.
// `head` and `rows` are flat arrays; every row must have the same width.
#let grid(columns: 2, head: (), rows: (), align: left + top, size: 8.6pt) = table(
  columns: columns,
  align: align,
  inset: (x: 5pt, y: 3.6pt),
  stroke: none,
  table.hline(stroke: 0.9pt + ink),
  ..head.map(cell => text(size: size, weight: "bold", cell)),
  table.hline(stroke: 0.5pt + rule),
  ..rows.flatten().map(cell => text(size: size, cell)),
  table.hline(stroke: 0.9pt + ink),
)

// A listing that is an exact excerpt of a real file. The source path is printed
// underneath, so a reader can check the paper against the tree.
#let listing(name, caption: none, floating: auto) = {
  let matches = facts.listings.filter(entry => entry.name == name)
  if matches.len() == 0 {
    panic("listing " + name + " was not collected")
  }
  let info = matches.first()
  let code = read("data/listings/" + name + ".txt")
  let short = code.split("\n").len() <= 8
  figure(
    kind: "listing",
    supplement: [Listing],
    placement: if floating != auto { floating } else if short { none } else { bottom },
    caption: caption,
    {
      set text(size: 7.4pt)
      set raw(tab-size: 2)
      show raw.where(block: true): set block(
        fill: rgb("#f7f7f7"),
        inset: 8pt,
        radius: 1.5pt,
        width: 100%,
      )
      raw(code, lang: "rust", block: true)
      align(left)[
        #set par(first-line-indent: 0em)
        #text(size: 7.4pt, fill: muted)[#(info.source):#(info.start)-#(info.end)]
      ]
    },
  )
}

#let paper(
  title: [],
  subtitle: none,
  author: "",
  affiliation: "",
  email: "",
  date: none,
  abstract: [],
  keywords: (),
  body,
) = {
  set document(title: title, author: author)
  set page(paper: "us-letter", margin: (x: 1in, y: 1in), numbering: "1")
  set text(font: "New Computer Modern", size: 10.5pt, fill: ink, lang: "en")
  set par(
    justify: true,
    leading: 0.68em,
    spacing: 1.02em,
    first-line-indent: (amount: 1.4em, all: false),
  )
  set heading(numbering: "1.1")
  show heading.where(level: 1): it => block(above: 19pt, below: 7pt)[
    #set text(size: 13.5pt, weight: "bold")
    #it
  ]
  show heading.where(level: 2): it => block(above: 13pt, below: 4pt)[
    #set text(size: 11pt, weight: "bold")
    #it
  ]
  show figure.caption: set text(size: 8.4pt)
  show figure.caption: set par(justify: false)
  show raw.where(block: true): set block(
    fill: rgb("#f7f7f7"),
    inset: 8pt,
    radius: 1.5pt,
    width: 100%,
  )
  show bibliography: set text(size: 8.6pt)
  show figure: set block(above: 10pt, below: 10pt)
  show link: set text(fill: accent)
  set math.equation(numbering: "(1)")

  block(above: 0pt, below: 4pt, width: 100%)[
    #align(center)[
      #text(size: 19pt, weight: "bold")[#title]
      #if subtitle != none [
        #block(above: 5pt)[#text(size: 11.5pt, style: "italic", fill: muted)[#subtitle]]
      ]
      #block(above: 14pt)[#text(size: 10.5pt)[#author]]
      #if affiliation != "" [
        #block(above: 2pt)[#text(size: 9pt, fill: muted)[#affiliation]]
      ]
      #if email != "" [
        #block(above: 1pt)[#text(size: 9pt, fill: muted)[#email]]
      ]
      #if date != none [
        #block(above: 8pt)[#text(size: 9pt, fill: muted)[#date]]
      ]
    ]
  ]

  block(above: 16pt, below: 4pt, width: 100%)[
    #text(size: 8.6pt, weight: "bold")[Abstract.]
    #h(0.5em)
    #text(size: 9.4pt)[#abstract]
  ]
  if keywords.len() > 0 [
    #block(above: 6pt, width: 100%)[
      #set par(first-line-indent: 0em)
      #text(size: 8.6pt, weight: "bold")[Keywords.]
      #h(0.5em)
      #text(size: 8.8pt, fill: muted)[#keywords.join(", ")]
    ]
  ]
  v(6pt)
  body
}
