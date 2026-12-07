# the paper

A Typst project that reads the crate and writes the report.
Every number, table, chart and code listing is derived; the prose is the only
hand-written part.

## build

```sh
cd paper
make          # collect, render, compile → out/paper.pdf
make check    # regenerate into .check/ and fail on any difference
make watch    # recompile on change
make refs     # resolve every DOI in refs.bib (networked; not part of make)
make clean    # remove out/
```

`make` needs `typst` (0.15.1) and `python3`. Nothing else.
`make check` is the one that matters: a number that moved without the paper
moving is a failure, not a warning.

## what is where

```
paper.typ          entry: metadata, show rule, includes, bibliography
template.typ       page, headings, theorem boxes, code, tables, TODO boxes
refs.bib           verified entries; `make refs` re-resolves them
sections/*.typ     one file per section, each with its job at the top
inputs/            HAND-RECORDED source (a fit report, transcribed once)
data/              GENERATED — do not edit
figures/           GENERATED — do not edit
tools/             the generators
out/               the PDF, gitignored
```

`inputs/` holds numbers a human read off a report and typed once, each with the
commit and date it came from. The collector validates them (row sums, sign of a
slack) and folds them into `facts.json`, so they are never restated by hand.

`data/facts.json` is the single source of every generated value. It is produced
by `tools/collect.py` from `docs/report.html`, `fuzz/report.json`,
`docs/toolbox-graph.mmd`, `sources/claims.txt` and the source tree.
`tools/render.py` writes `data/facts.typ`, the three SVG figures and
`data/manifest.json` (tool, source and sha256 for every derived file).

## what is generated, what is written

- ✅ generated: every count, every table row, every chart, every code excerpt.
- ✍️ written: the argument, the prose, the captions, the citations.
- 📏 a sentence in `sections/` names a gate, not a number. If it says "88
  programs must not build", the 88 comes from `facts.refusals.total`.

## the rules this project follows

- 🧾 **Never hand-edit `data/` or `figures/`.** Fix the generator, then `make`.
- 🎲 **Deterministic output.** Sorted keys, fixed decimals, no timestamps.
- 📄 **A listing is a real excerpt.** Its source path is printed under it.
- 📚 **No citation from memory.** An entry either resolves or it is not an entry.
  `make refs` resolves every DOI through the handle API and every arXiv id through
  the arXiv API, and it reports three things: entries that fail, entries with
  neither identifier, and entries that resolve but are *not cited* (Typst does not
  print those, so they are library rather than bibliography).
  `refs.bib` carries a provenance comment on any block folded in from elsewhere;
  the `ab/refs` entries were declared in JSON there and every identifier was
  re-resolved before being copied here.
- 👀 **Compile is not verify.** Render the pages and look at them.

## where to start writing

1. `sections/01-introduction.typ` — decide the opening (scale or craft).
2. `sections/06-two-arguments.typ` — the 2026 map is the most distinctive claim.
3. `sections/10-limits.typ` — the experiment this paper does not run.

Every `#todo[...]` renders as a MU/TH/UR terminal block in the PDF — deliberately impossible to skim past. `grep -n '#todo' sections/*.typ`
lists what is still open.

## adding a figure or a table

- A table: build rows in the section file from `facts`, wrap in
  `#figure(grid(...), caption: [...]) <tab:name>`, then refer to `@tab:name`.
- A chart: add a function to `tools/svg.py`, call it from `tools/render.py`,
  include it with `image("../figures/name.svg")`.
- A code listing: add an entry to `EXCERPTS` in `tools/collect.py`, run
  `make data`, then `#listing("name", caption: [...])`.

## a note on the numbers

The counts in this tree drift. `docs/what-we-refuse.md` said 75 `compile_fail`
doctests while the tree had 88 — the whole reason this project generates them.
If you find yourself typing a number into a section, stop and collect it.
