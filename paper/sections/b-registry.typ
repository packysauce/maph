#import "../template.typ": facts, grid, todo

// Appendix B — The registry
//
// Job: show the shape of what is claimed, without reprinting 294 lines.

= The registry, as measured

The full registry is `carry claims`; it prints #facts.stats.claims_registered
entries, each with a subject, a module and a gate. The table below is the shape
of it, and the next is the part a reader is most likely to check: which claims
name a source at all.

#figure(
  grid(
    columns: (1fr, auto, auto),
    head: ([subject], [claims], [modules]),
    rows: facts.subjects.map(entry => (
      entry.subject,
      str(entry.claims),
      str(entry.modules),
    )),
  ),
  caption: [The registry by subject. Six of the entries name a source; the rest are checked.],
) <tab:registry>

#figure(
  grid(
    columns: (auto, 1fr),
    head: ([claim], [route]),
    rows: facts.routes.map(entry => (entry.claim, entry.route)),
  ),
  caption: [The claims with a generated crate, and the route each was given. A claim with no line in `sources/claims.txt` is refused, not skipped.],
) <tab:routes-appendix>

#todo[
  Decide whether the appendix should print all 294 rows. It is honest and
  unreadable; the count and the distribution may be the better compromise.
]
