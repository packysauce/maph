// lib.typ — the carrier census's own helpers. No facts.json: the numbers
// ride the generated blocks (gen.sh), the receipt is the rerun.

#let fmt(n) = if n == int(n) { str(int(n)) } else { str(n) }

#let boxnote(title, note, body) = block(
  fill: rgb("#faf8f2"),
  stroke: (left: 2pt + rgb("#8a6d1f")),
  inset: 10pt,
  radius: 2pt,
  width: 100%,
)[
  #if title != none [#text(weight: "bold")[#title] #h(4pt)]
  #if note != none [#text(size: 8pt, fill: rgb("#777"))[#note]]
  #body
]

#let theorem-box(id, name, status, receipt) = block(
  fill: rgb("#faf8f2"),
  stroke: (left: 2pt + rgb("#8a6d1f")),
  inset: 10pt,
  radius: 2pt,
  width: 100%,
)[
  #text(weight: "bold")[Theorem #id] #h(4pt) #emph(name) #h(1fr) #text(size: 8pt, fill: rgb("#777"))[status: #status] \
  #text(size: 9pt, fill: rgb("#555"))[receipt: #receipt]
]
