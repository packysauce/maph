#import "../template.typ": facts, grid

// Appendix A — Reproducing every number
//
// Job: a reader should be able to rebuild the paper from the tree.

= Reproducing every number

Every measurement in this report is produced by one of four commands. Three of
them run offline. The fourth, `carry verify`, runs the Lean gate, and on a fresh
checkout that gate needs one networked step: `cd lean && lake update` fetches
the pinned toolchain and Mathlib.

#figure(
  grid(
    columns: (auto, 1fr),
    head: ([command], [what it produces]),
    rows: (
      ([`carry report`], [the registries, rendered to `docs/report.html`]),
      ([`carry claims`], [the claim registry, walked through the linker]),
      ([`carry fuzz`], [every mirror, compared with `fuzz/report.json`]),
      ([`carry verify`], [all eleven gates, with a table at the end]),
    ),
  ),
  caption: [The four verbs whose output this report reads.],
) <tab:verbs>

The Lean gate is the exception inside `carry verify`: `carry lean` writes
`lean/sources/Generated.lean` and asks `lake` to accept it against Mathlib.
Mathlib is not vendored, so the first run needs `cd lean && lake update`, which
fetches the pinned toolchain and Mathlib into the gitignored `lean/.lake/`.
After that the gate is offline.

The paper itself is three steps:

```sh
cd paper
make data      # read the artefacts, write facts.json, excerpts and figures
make           # compile out/paper.pdf
make check     # re-read, re-render, and fail on any difference
```

`make check` is the important one. It regenerates every derived file into a
temporary directory and compares bytes; a number that moved without the paper
moving is a failure. The PDF is the one artefact that is not byte-stable, because
Typst stamps a document id, so the check verifies the inputs and the page count
instead.

#figure(
  grid(
    columns: (1.2fr, 1fr),
    head: ([derived file], [source]),
    rows: (
      ([`data/facts.json`], [`docs/report.html`, `fuzz/report.json`, `docs/toolbox-graph.mmd`, `sources/claims.txt`]),
      ([`data/listings/*.txt`], [exact line ranges of `crates/` and `examples/`]),
      ([`figures/*.svg`], [`data/facts.json`]),
      ([`data/manifest.json`], [the tool, source and sha256 of every derived file]),
    ),
  ),
  caption: [What is generated, and from what. Everything else in `paper/` is written by hand.],
) <tab:derived>

The bibliography has one check of its own: `make refs` resolves every DOI and
reports anything that no longer answers. It is the only `make` target that touches the
network, and it never runs as part of `make`.
