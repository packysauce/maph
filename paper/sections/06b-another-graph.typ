#import "../template.typ": facts, todo, grid, breakable, muted

// §7 — The graph on another graph
//
// Job: the one claim in this report that is not about maph.
// Reader question: does the mechanism do anything outside its own mathematics?
//
// Numbers come from paper/inputs/fit.json, a hand transcription of one Quartus
// report with its commit and date. Nothing here is retyped.

#let cs = facts.case_study
#let neg(value) = "−" + str(calc.abs(value))

= The graph on another graph

Everything so far is maph describing maph: claims about arithmetic, refusals about
claims, counts about the tree.
A reader is entitled to ask whether the mechanism does anything that is not this.

One part of it produces a number nobody asked for.
`carry flow` pushes one unit of demand at a goal and reads where it goes: a tool
that is built absorbs what reaches it, one that is not splits it among the things
it needs, and a tube carrying zero is a dependency this goal does not use.
The output is not a count of what is missing.
It is the *distribution* of the load, which is a different question and a sharper
one: one blocked tube carrying everything is a different diagnosis from eight
tools each carrying an eighth.

== A core with bad timing

The other graph is a typestate machine @deline2004typestates @aldrich2009typestate:
the RISC-V core of a small system on a chip, written in Spade, whose state
transitions are checked by a `#[machine]` derive that exposes the machine as data.
At the fit this section reports on it closes at #cs.provenance.achieved_mhz MHz
against a #cs.provenance.target_mhz MHz target, with
#neg(cs.provenance.tns_ns) ns of total negative slack.
Quartus is the oracle here, and nothing in this section disputes it.

Two analyses ran, and they answer different questions.

The first groups the #cs.reported_paths violated paths by *shape*: the modules a
path passes through, with repeats collapsed.
Four shapes cover every path in the table.

#figure(
  grid(
    columns: (1.3fr, auto, auto, 0.9fr),
    align: (left, right, right, left),
    size: 7.2pt,
    head: ([shape], [paths], [worst slack (ns)], [what it is]),
    rows: cs.shapes.map(shape => (
      shape.shape,
      str(shape.paths),
      neg(shape.worst_ns),
      shape.what,
    )),
  ),
  caption: [
    The violated paths, grouped by shape, from `ap_core.paths.rpt` at commit
    #cs.provenance.commit. The rows sum to #cs.shape_rows against the
    #cs.reported_paths the report counted; one of the two is a slip in
    transcription, and it is left visible rather than smoothed.
  ],
) <tab:shapes>

Every path in that table is eleven or twelve logic levels and about
#cs.routing.data_ns ns of data delay against a #cs.provenance.clock_ns ns clock.
On the worst one, #cs.routing.routing_ns ns of the #cs.routing.data_ns ns is
*routing* — the cells account for #cs.routing.logic_ns ns — so the shape is the
right diagnosis and the placement is the cost.

The second analysis is the flow.
Push one unit from each failing endpoint backwards and count which cells carry it.
No splitting is needed, because each reported path is already a chain.

#figure(
  grid(
    columns: (1fr, auto, auto, 1.15fr),
    align: (left, right, right, left),
    size: 7.6pt,
    head: ([cell], [failing paths], [fanout], [what it is]),
    rows: cs.congestion.map(cell => (
      breakable(cell.cell),
      str(cell.paths),
      str(cell.fanout),
      cell.what,
    )),
  ),
  caption: [
    Cells by how many failing paths pass through them.
    #cs.distinct_cells distinct cells appear across the #cs.reported_paths paths.
  ],
) <tab:congestion>

== What the two tables say that neither says alone

The shapes say what kind of logic the cost lives in.
The flow says which shared net every failing path goes through.
Those are different facts, and the second is the one that decides what to do.
The worst cell is `Equal65~43` at fanout #cs.congestion.at(0).fanout, and it
appears in #cs.congestion.at(0).paths of #cs.reported_paths paths, so the repair
is a register or a split rather than a rewrite of the matcher.

The repair the flow points at was already predicted in the source.
`pmp_match.spade` carries a comment saying that the match bits are the half whose
answer can be a register.
Nothing acted on it, because a comment in a file is not a number with a shape
attached.
The flow turned it into one.

== The same number, read backwards

A third graph is a pair of glasses.
The display-mode register takes one byte and an optional payload, so the probe
sends each value with each payload length and records what the device did:
thirty-nine observations, seven distinct behaviours, twelve acknowledgements,
twenty-seven refusals and *zero* silences, with nine of the thirteen byte values
never acknowledged at all.
That voice in the code is worth quoting: *silence is not a refusal*, and a probe
that conflates them reports fiction.

Two of its cells are what matters here.
The payload length changed no behaviour, for any fixed byte: the axis is dead, and
`dead_axes` says so as a universal statement rather than a statistic.
The byte axis carried everything.
So the flow's own measure, applied to an incidence matrix of behaviour against
cell, ranks the two axes by how many behaviours each cell is *on* — and that rank
is exactly backwards for the job.

The cell on every path is the cell that separates nothing.
A length of payload is present in every observation, so it sits on every behaviour,
so a congestion measure scores it highest and a diagnostician wants it last.
The inverted reading is `1 - behaviours seen / total`, and it puts the dead axis at
zero and the informative one at its maximum.
That is a real duality rather than a sign convention: `load` answers *where would a
change propagate*, and its complement answers *what tells these cases apart*.
They are the same incidence data, and neither is the right number for the other's
question.

The finding the inversion produced is small and specific.
One byte is acknowledged by the device, sets a 3840-pixel mode at 60 Hz, reports
back as its own value — and the driver's own name for it is "unknown display mode".
The hardware accepts a mode the software cannot name.

The honest limit, and it is in the measure rather than the data: `1 - seen/total`
separates *axes* and not the levels inside one.
Every byte scored the same number on this probe, because a byte value is constant
across the payload lengths, so the measure can prove an axis is dead and cannot
rank two live cells within it.
Ranking those needs a measure of variation over the axis's levels, and this probe
does not compute one.

== Where the algebra does not transfer

The flow's two laws are conservation and absorption, and conservation is
*addition*.
Timing is not addition. A gate waits for its slowest input, so delay is `max`, and
the required time at a net is the `min` over its consumers.
The flow of a timing graph is max-plus, and running `load_for` on a netlist
therefore computes an average path share rather than a slack.
That is why the number reported above is a membership count and not a
criticality: the count is something a conservation law genuinely delivers.

There is a second mismatch, and it is the more interesting one.
A `needs` edge is `AND` and the graph it forms is acyclic by construction, which
is what lets the flow assert termination.
The typestate machine is the opposite: Fetch to Act and back, plus the Check,
Issue, Waited and Drain loop returning to Fetch, is one strongly connected
component, so demand circulates and the flow never settles: it proves that by
iteration, and it gives up after a fixed number of rounds rather than detecting the
cycle.

So the flow has to run on the *combinational* graph, with the typestate edges as
the demand sources and the latches as the absorbers.
That is the right layering rather than a workaround: the typestate says *when* the
demand exists, and the netlist says *where* it goes.

== What this does and does not establish

It establishes that the analysis is not about the mathematics.
The load propagation is arithmetic over a graph, the graph can be a state machine,
and the finding transferred across a domain boundary that is not a metaphor.

It does not establish that maph can time a design.
Quartus decides that, the tokenizer reads Quartus's own cell names and can drift
with a version bump, and the tables above were transcribed by hand from one report
at one commit.
The walk itself is generic now — a bitmask implementation for the `const` side and
a trait one for a graph read at run time, compared against each other over every
goal by a test rather than by inspection — but the two commands that would produce
the tables above from the report are still being written, so the numbers here are
the finding and not yet the tooling.

And it does not turn one author into a user study.
Two artifacts and one author is still one author, and the readability experiment
in §11 is still the experiment this paper does not run.

#todo[
  Replace this box once the `soc` commands land, with one paragraph naming them
  and the commit that first printed both tables without a human reading the
  report. Until then the provenance above is the strongest claim available, and
  the transcription slip in @tab:shapes is the reason it should not be stronger.
]
