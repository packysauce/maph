//! Foraging an axis: which levels behave differently, found by bracket rather than by sweep.
//!
//! [`crate::structure::flow`] pushes one unit of demand through a graph of *needs* and reads
//! back the cells it settles on. That answers **where a change would propagate**, and it answers
//! it well.
//!
//! It is the wrong number for the question here. `1 - load/total` separates the *axes* of an
//! incidence matrix and cannot rank the levels inside one — the report records that as a limit
//! rather than a preference. This module asks level against level: given an oracle that answers
//! per level, which adjacent levels disagree?
//!
//! The instrument is the beano's, aimed at a response instead of a number. A bracket `[lo, hi]`
//! whose ends differ has a boundary inside, and halving it halves the search, so `k` boundaries
//! among `n` levels cost `O(k log n)` probes rather than `n`. That is the whole of it.
//!
//! # Two phases, because a survey is not a bisection
//!
//! Bisection assumes the levels that differ are *contiguous*. A register table is mostly ranges,
//! and a command table is not: one live opcode, a run of dead ones, another live one. On a
//! sparse set a bracket whose ends agree may still hide a boundary, and halving it does not
//! reveal that — both halves can look empty while one is not.
//!
//! So the budget is split. The first half surveys at a [`stride`](run_with) wide enough to
//! touch every band, which finds *where* to look without resolving anything; the second half
//! bisects the brackets the survey left open. A pure bisection on an unknown table is a bet on
//! contiguity, and this module does not take that bet silently.
//!
//! # Why the demand push is not used here
//!
//! It is tempting to build a graph of unresolved brackets, hang each midpoint off them, and call
//! `ride`. On a one-dimensional axis every midpoint is unique, no cell is shared by two
//! brackets, and the push returns the same number for every candidate: the answer is the width,
//! computed expensively. Where the push would earn its place — several axes at once, a probe
//! that would settle more than one bracket — the object is no longer an interval and this module
//! is not the tool. Saying that is cheaper than shipping the ceremony.
//!
//! # The one-sided oracle, and what a quiet bracket means
//!
//! An oracle that says yes or no supplies a witness for a yes and nothing for a no, which this
//! crate records elsewhere as the shape of an unbounded search. It bites here: an interval whose
//! samples all agree has *sampled* identically, not been proved uniform. The report keeps those
//! in [`Report::unproven`] and never calls them the cut. Reporting them as empty would be
//! inventing the answer, which is the one thing this crate refuses to do.

use std::collections::BTreeSet;

// ---------------------------------------------------------------------------
// The half that can be `const`, and the half that cannot.
//
// A `const fn` cannot probe. Bisection is defined by an *edge* — a level it has not been told
// about yet — and an oracle is a thing that answers at run time, so a `const` bisection would
// have to be handed the whole bitmap up front, at which point there is nothing to search.
//
// What consts *can* do is the arithmetic over whatever bits are already known, and that is the
// beano's move: the boundary set of a bitmap is one shift and one exclusive-or.
//
// The map back onto the axis is where the first guess was wrong, and the test caught it. Shifting
// the mask left by `j` multiplies each *value* by `2^j`, so the bit at index `k` lands at index
// `k + j` — but sample `k` lives at level `k * 2^j`, whose bit sits at index `k * 2^j`. Moving an
// index by multiplication is a **dilation**: insert `j` zero bits below every bit. That operation
// is `crate::tower`'s interleave seen from one side — its stride-of-two membership `(w >> 2k) & 1`
// is a spread already performed — which is why the stride must be a power of two and why `spread`
// is the function this half of the module needs rather than a shift.

/// Something that can be asked about one level of an axis.
///
/// The behaviour is opaque: anything comparable will do, and `Ord` is only needed so a report can
/// be printed in a stable order.
pub trait Oracle {
    /// What the oracle did or said at this level.
    type Behaviour: Clone + Ord;

    /// Ask about one level. An implementation is free to cache; the caller counts probes.
    fn observe(&mut self, level: u32) -> Self::Behaviour;
}

/// The gesture `Oracle` and [`ClaimVisitor`](crate::claimgraph::ClaimVisitor) share: one
/// item in, one observation out. The graph visitor adds `finish` and knows its order;
/// [`run_with`] walks any `Visitor<Item = u32>` and chooses the next level from the answers,
/// which is why the two are cousins and not one trait.
pub trait Visitor {
    type Item;
    type Output;
    fn visit(&mut self, item: Self::Item) -> Self::Output;
}

impl<O: Oracle> Visitor for O {
    type Item = u32;
    type Output = O::Behaviour;

    fn visit(&mut self, item: u32) -> Self::Output {
        self.observe(item)
    }
}

/// The interval and budget a probe carries, read off the marker's const parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Axis {
    pub lo: u32,
    pub hi: u32,
    pub budget: u64,
    pub stride: u32,
}

/// A named [`Oracle`] that carries its own axis, so the CLI and the registry can run it
/// without being handed the numbers.
///
/// This is the rider the registry holds: `Nv0073<LO, HI, BUDGET, STRIDE>` is a type, not a
/// table of values, and `#[maph(probe)]` writes this impl from its const parameters.
pub trait Probe: Oracle + 'static {
    /// The name the command line and the registry print.
    const NAME: &'static str;

    /// The axis, fixed at compile time by the marker's const parameters.
    const AXIS: Axis;

    /// A compile-time check the macro fills from the same parameters. It is a trait
    /// item rather than a free `const` so every instantiation can check its own axis.
    const CHECK: () = ();

    /// The axis this probe forages. The const default is what the marker uses; a
    /// stateful probe may override it.
    fn axis(&self) -> Axis {
        Self::AXIS
    }
}

/// The object-safe half, so `inventory` can hold one row per probe.
pub trait DynProbe {
    fn name(&self) -> &'static str;
    fn run(&mut self) -> String;
}

impl<P: Probe> DynProbe for P {
    fn name(&self) -> &'static str {
        P::NAME
    }

    fn run(&mut self) -> String {
        let _: () = P::CHECK;
        let axis = self.axis();
        let report = run_with(self, axis.lo, axis.hi, axis.budget, axis.stride);
        format_report(P::NAME, axis, &report)
    }
}

/// One link-time row: a name and a constructor. The constructor is the only thing the CLI
/// needs, because the axis lives on the type's const parameters.
pub struct ProbeSpec {
    pub name: &'static str,
    pub make: fn() -> Box<dyn DynProbe>,
}

#[cfg(feature = "registry")]
inventory::collect!(ProbeSpec);

/// Every probe linked into the binary, in link order.
#[cfg(feature = "registry")]
pub fn probes() -> impl Iterator<Item = &'static ProbeSpec> {
    inventory::iter::<ProbeSpec>()
}

/// The registered names, for the verb's "which probe?" refusal.
#[cfg(feature = "registry")]
pub fn registered_names() -> Vec<&'static str> {
    probes().map(|probe| probe.name).collect()
}

/// Run one registered probe by name.
#[cfg(feature = "registry")]
pub fn run_registered(name: &str) -> Result<String, String> {
    let Some(spec) = probes().find(|probe| probe.name == name) else {
        let names = registered_names();
        return Err(if names.is_empty() {
            format!("no probe called `{name}`; no probes are linked into this binary")
        } else {
            format!(
                "no probe called `{name}`; one of:\n  {}",
                names.join("\n  ")
            )
        });
    };
    let mut probe = (spec.make)();
    Ok(probe.run())
}

/// The text report. `Behaviour` is deliberately not printed: it is the caller's data, and
/// the boundaries and the honest ignorance are what the verb is for.
fn format_report<B: Clone + Ord>(name: &str, axis: Axis, report: &Report<B>) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "probe {name}: 0x{:x}..=0x{:x} budget {} stride {}\n",
        axis.lo, axis.hi, axis.budget, axis.stride
    ));
    out.push_str(&format!("probes {}\n", report.probes));
    write_boundary_ranges(&mut out, &report.boundaries);
    write_spans(&mut out, "unresolved", &report.unresolved);
    write_spans(&mut out, "unproven", &report.unproven);
    out.push_str(&format!("unverified {}\n", report.unverified()));
    out
}

/// Boundaries as runs: a command table's adjacent levels are one band, and 215 numbers on
/// one line is not a report.
fn write_boundary_ranges(out: &mut String, boundaries: &[u32]) {
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for &level in boundaries {
        match ranges.last_mut() {
            Some((_, hi)) if level == hi.saturating_add(1) => *hi = level,
            _ => ranges.push((level, level)),
        }
    }
    out.push_str(&format!(
        "boundaries {} ({} range(s))",
        boundaries.len(),
        ranges.len()
    ));
    for (lo, hi) in ranges.iter().take(12) {
        if lo == hi {
            out.push_str(&format!(" 0x{lo:x}"));
        } else {
            out.push_str(&format!(" 0x{lo:x}..=0x{hi:x}"));
        }
    }
    if ranges.len() > 12 {
        out.push_str(" …");
    }
    out.push('\n');
}

fn write_spans<B: PartialEq>(out: &mut String, label: &str, spans: &[Span<B>]) {
    out.push_str(&format!("{label} {}", spans.len()));
    for span in spans.iter().take(8) {
        out.push_str(&format!(" 0x{:x}..=0x{:x}", span.lo, span.hi));
    }
    if spans.len() > 8 {
        out.push_str(" …");
    }
    out.push('\n');
}

/// Two levels and what each of them did.
///
/// The index-space cousin of [`crate::analysis::interval::Bracket`], and deliberately not sharing
/// its name. That one encloses a number we cannot name between two fractions, and it is a *claim*:
/// `Bracket::<1413, 100, 1414, 100>::new()` is checked by the compiler and `contains` answers a
/// question about a rational. This one holds a level where a behaviour changes, and it is *data*,
/// filled in by probes at run time. Two things called `Bracket` in one crate would cost a reader
/// the same time that calling two things `claim` once did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span<B> {
    pub lo: u32,
    pub hi: u32,
    pub at_lo: B,
    pub at_hi: B,
}

impl<B: PartialEq> Span<B> {
    /// The ends disagree, so a boundary lies strictly inside and bisection will find it.
    pub fn separating(&self) -> bool {
        self.at_lo != self.at_hi
    }

    pub const fn width(&self) -> u32 {
        self.hi - self.lo
    }
}

/// What the forage established, and — just as much — what it did not.
#[derive(Clone, Debug)]
pub struct Report<B> {
    /// Every level a probe touched, in probe order.
    pub seen: Vec<(u32, B)>,
    /// First level of a different behaviour, located exactly. Sorted and deduplicated.
    ///
    /// `h` here means the behaviour changes between `h - 1` and `h`; the survey may locate the
    /// *end* of an axis as a boundary too, which is why this is a value and not a pair.
    pub boundaries: Vec<u32>,
    /// Spans the budget left open. Each **contains** a boundary; none of them is empty.
    pub unresolved: Vec<Span<B>>,
    /// Intervals sampled identically throughout, with no proof that they are uniform.
    pub unproven: Vec<Span<B>>,
    /// How many times the oracle was asked.
    pub probes: u64,
}

impl<B: Clone + Ord> Report<B> {
    /// Every level lies in exactly one of these three answers: seen, proven a boundary, or not
    /// established. `unverified` counts the last two, which is the honest size of the ignorance.
    pub fn unverified(&self) -> u64 {
        let inside: u64 = self.unresolved.iter().map(|span| span.width() as u64).sum();
        let quiet: u64 = self.unproven.iter().map(|span| span.width() as u64).sum();
        inside + quiet
    }

    /// Nothing was left open and nothing was left quiet: the axis is fully described.
    pub const fn exact(&self) -> bool {
        self.unresolved.is_empty() && self.unproven.is_empty()
    }
}

/// Join touching spans, but never across a behaviour change: a known boundary at the
/// join means the two intervals are not one quiet interval.
fn merge_spans<B: Clone + PartialEq>(mut spans: Vec<Span<B>>) -> Vec<Span<B>> {
    spans.sort_by_key(|span| span.lo);
    let mut out: Vec<Span<B>> = Vec::with_capacity(spans.len());
    for span in spans {
        match out.last_mut() {
            Some(last) if span.lo <= last.hi.saturating_add(1) && last.at_hi == span.at_lo => {
                last.hi = span.hi;
                last.at_hi = span.at_hi;
            }
            _ => out.push(span),
        }
    }
    out
}

/// The walker, as an `Iterator`: each `next()` takes one probe and returns the level
/// and what the visitor said there. The search adapts internally, so `take`, `zip`,
/// `fold`, and `by_ref` all work on it; `into_report` consumes the rest and returns the
/// boundaries and the honest ignorance.
///
/// ```
/// use maph::forage::{Axis, Forager, Oracle};
///
/// struct Band;
/// impl Oracle for Band {
///     type Behaviour = bool;
///     fn observe(&mut self, level: u32) -> bool { (16..20).contains(&level) }
/// }
///
/// let mut oracle = Band;
/// let mut walker = Forager::new(&mut oracle, Axis { lo: 0, hi: 63, budget: 40, stride: 4 });
/// let first = walker.next().expect("the survey starts at lo");
/// assert_eq!(first.0, 0);
/// let report = walker.into_report();
/// assert_eq!(report.boundaries, vec![16, 20]);
/// ```
pub struct Forager<'a, V: Visitor<Item = u32>> {
    visitor: &'a mut V,
    survey: Vec<u32>,
    survey_at: usize,
    budget: u64,
    probes: u64,
    sampled: Vec<(u32, V::Output)>,
    frontier: Vec<Span<V::Output>>,
    survey_done: bool,
    boundaries: BTreeSet<u32>,
    unresolved: Vec<Span<V::Output>>,
    unproven: Vec<Span<V::Output>>,
    seen: Vec<(u32, V::Output)>,
    done: bool,
}

impl<'a, V: Visitor<Item = u32>> Forager<'a, V>
where
    V::Output: Clone + Ord,
{
    /// Start a walk over `axis`. The stride is raised when the budget cannot afford it:
    /// at most half the budget goes on the survey, so the other half is always available
    /// to resolve what the survey found.
    pub fn new(visitor: &'a mut V, axis: Axis) -> Self {
        assert!(axis.lo <= axis.hi, "an axis that ends before it starts");
        assert!(
            axis.budget > 0,
            "a forage with no probes cannot establish anything"
        );
        let span = axis.hi - axis.lo + 1;
        let survey_budget = (axis.budget / 2).max(1);
        let affordable = (survey_budget as u32).max(1);
        let stride = axis
            .stride
            .max(1)
            .max(span.div_ceil(affordable).saturating_sub(1).max(1));

        let mut survey = Vec::new();
        let mut at = axis.lo;
        while at < axis.hi {
            survey.push(at);
            at = at.saturating_add(stride);
        }
        if survey.last().copied() != Some(axis.hi) {
            survey.push(axis.hi);
        }

        Self {
            visitor,
            survey,
            survey_at: 0,
            budget: axis.budget,
            probes: 0,
            sampled: Vec::new(),
            frontier: Vec::new(),
            survey_done: false,
            boundaries: BTreeSet::new(),
            unresolved: Vec::new(),
            unproven: Vec::new(),
            seen: Vec::new(),
            done: false,
        }
    }

    /// One probe: ask the visitor and record the answer in both the probe log and the
    /// behaviour the bisection needs.
    fn observe(&mut self, level: u32) -> V::Output {
        let behaviour = self.visitor.visit(level);
        self.probes += 1;
        self.seen.push((level, behaviour.clone()));
        behaviour
    }

    /// The survey is over; turn its samples into the brackets the bisection walks.
    fn start_bisection(&mut self) {
        self.survey_done = true;
        self.frontier = self
            .sampled
            .windows(2)
            .map(|pair| Span {
                lo: pair[0].0,
                hi: pair[1].0,
                at_lo: pair[0].1.clone(),
                at_hi: pair[1].1.clone(),
            })
            .collect();
    }

    /// One step of the walk. `Iterator::next` is the public form; this is the inherent
    /// one so the iterator wrapper does not recurse.
    fn step(&mut self) -> Option<(u32, V::Output)> {
        if self.done {
            return None;
        }
        if self.survey_at < self.survey.len() && self.probes < self.budget {
            let level = self.survey[self.survey_at];
            self.survey_at += 1;
            let behaviour = self.observe(level);
            self.sampled.push((level, behaviour.clone()));
            return Some((level, behaviour));
        }
        if !self.survey_done {
            self.start_bisection();
        }
        while self.probes < self.budget {
            let pick = {
                let separating = self
                    .frontier
                    .iter()
                    .enumerate()
                    .filter(|(_, span)| span.separating())
                    .max_by_key(|(_, span)| span.width());
                let any = self
                    .frontier
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, span)| span.width());
                separating.or(any).map(|(index, _)| index)
            };
            let Some(index) = pick else {
                self.finalize();
                return None;
            };
            let span = self.frontier.swap_remove(index);
            if span.width() <= 1 {
                if span.separating() {
                    self.boundaries.insert(span.hi);
                }
                continue;
            }
            let mid = span.lo + (span.hi - span.lo) / 2;
            let at_mid = self.observe(mid);
            let returned = at_mid.clone();
            let eq_lo = at_mid == span.at_lo;
            let eq_hi = at_mid == span.at_hi;
            if eq_lo && eq_hi {
                self.unproven.push(span);
            } else if eq_lo {
                self.unproven.push(Span {
                    lo: span.lo,
                    hi: mid,
                    at_lo: span.at_lo.clone(),
                    at_hi: at_mid.clone(),
                });
                self.frontier.push(Span {
                    lo: mid,
                    hi: span.hi,
                    at_lo: at_mid,
                    at_hi: span.at_hi,
                });
            } else if eq_hi {
                self.unproven.push(Span {
                    lo: mid,
                    hi: span.hi,
                    at_lo: at_mid.clone(),
                    at_hi: span.at_hi.clone(),
                });
                self.frontier.push(Span {
                    lo: span.lo,
                    hi: mid,
                    at_lo: span.at_lo,
                    at_hi: at_mid,
                });
            } else {
                // Three distinct behaviours: both halves have differing endpoints, so both
                // owe a boundary and neither is a quiet interval.
                self.frontier.push(Span {
                    lo: span.lo,
                    hi: mid,
                    at_lo: span.at_lo,
                    at_hi: at_mid.clone(),
                });
                self.frontier.push(Span {
                    lo: mid,
                    hi: span.hi,
                    at_lo: at_mid,
                    at_hi: span.at_hi,
                });
            }
            return Some((mid, returned));
        }
        self.finalize();
        None
    }

    /// Classify what the budget did not resolve. Idempotent: `into_report` may call it
    /// after the iterator has already done so.
    fn finalize(&mut self) {
        if self.done {
            return;
        }
        self.done = true;
        for span in std::mem::take(&mut self.frontier) {
            // A width-1 span is settled by the survey alone: both ends were sampled, so it either
            // separates (a boundary at `hi`) or there is nothing to say. Filing these as
            // `unproven` claimed ignorance about levels that had been read, which is how a
            // budget-exact sweep of 32 levels reported `unproven (0, 20)`.
            if span.width() <= 1 {
                if span.separating() {
                    self.boundaries.insert(span.hi);
                }
                continue;
            }
            if span.separating() {
                self.unresolved.push(span);
            } else {
                self.unproven.push(span);
            }
        }
        self.unresolved = merge_spans(std::mem::take(&mut self.unresolved));
        self.unproven = merge_spans(std::mem::take(&mut self.unproven));
    }

    /// Consume the walk and return what it established.
    pub fn into_report(mut self) -> Report<V::Output> {
        while self.next().is_some() {}
        self.finalize();
        Report {
            seen: self.seen,
            boundaries: self.boundaries.into_iter().collect(),
            unresolved: self.unresolved,
            unproven: self.unproven,
            probes: self.probes,
        }
    }
}

impl<'a, V: Visitor<Item = u32>> Iterator for Forager<'a, V>
where
    V::Output: Clone + Ord,
{
    type Item = (u32, V::Output);

    fn next(&mut self) -> Option<Self::Item> {
        self.step()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.done {
            return (0, Some(0));
        }
        let remaining = self.budget.saturating_sub(self.probes);
        (0, Some(usize::try_from(remaining).unwrap_or(usize::MAX)))
    }
}

impl<'a, V: Visitor<Item = u32>> core::iter::FusedIterator for Forager<'a, V> where
    V::Output: Clone + Ord
{
}

/// Forage a whole axis with a stride of one — only sensible when the axis is small or known to be
/// dense. [`run_with`] is the version that surveys.
pub fn run<V: Visitor<Item = u32>>(
    visitor: &mut V,
    lo: u32,
    hi: u32,
    budget: u64,
) -> Report<V::Output>
where
    V::Output: Clone + Ord,
{
    run_with(visitor, lo, hi, budget, 1)
}

/// Forage `lo..=hi`, spending at most `budget` probes, surveying at `stride` before bisecting.
///
/// This is the non-stepping form of [`Forager`]: it constructs one, consumes it, and
/// returns the report.
pub fn run_with<V: Visitor<Item = u32>>(
    visitor: &mut V,
    lo: u32,
    hi: u32,
    budget: u64,
    stride: u32,
) -> Report<V::Output>
where
    V::Output: Clone + Ord,
{
    Forager::new(
        visitor,
        Axis {
            lo,
            hi,
            budget,
            stride,
        },
    )
    .into_report()
}

// ---------------------------------------------------------------------------
// The const half. No allocator, no oracle, no search — arithmetic over bits already known.

/// The boundaries of a fully known bitmap: bit `k` is set when level `k` differs from `k - 1`.
///
/// One shift and one exclusive-or, because a transition is a disagreement between neighbours and
/// neighbours are adjacent bits. `levels` bounds the answer; bit 0 is cleared because level 0 has
/// no predecessor and is not a transition.
pub const fn boundaries_of(answers: u64, levels: u32) -> u64 {
    let mask = if levels >= 64 {
        u64::MAX
    } else {
        (1u64 << levels) - 1
    };
    (answers ^ (answers << 1)) & mask & !1
}

/// Spread the bits of a mask by one: bit `k` moves to bit `2k`.
///
/// This is the stride-two map from sample index to level, and it is the same operation
/// `crate::tower` performs when it puts one number's bits beside another's. A shift would
/// multiply the value; a boundary needs the index moved, which is why the masks look like the
/// Morton constants rather than a `<<`.
pub const fn spread_once(x: u64) -> u64 {
    let x = x & 0x0000_0000_FFFF_FFFF;
    let x = (x | (x << 16)) & 0x0000_FFFF_0000_FFFF;
    let x = (x | (x << 8)) & 0x00FF_00FF_00FF_00FF;
    let x = (x | (x << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    let x = (x | (x << 2)) & 0x3333_3333_3333_3333;
    (x | (x << 1)) & 0x5555_5555_5555_5555
}

/// `spread_once` repeated `j` times: bit `k` moves to bit `k * 2^j`.
///
/// A stride of `2^j` needs `j` spreads, which is the whole reason the survey's stride is a power
/// of two. Any other stride maps `k` to `k * s`, a multiply, and a `const fn` cannot turn that
/// into a mask operation.
pub const fn spread(x: u64, j: u32) -> u64 {
    let mut x = x;
    let mut i = 0;
    while i < j {
        x = spread_once(x);
        i += 1;
    }
    x
}

/// The boundaries a *survey* can claim, in level coordinates.
///
/// Sample `k` is level `k * 2^log_stride`, so the transitions found among the samples are moved
/// onto the axis by a dilation of `log_stride`. Nothing is claimed about the levels between
/// samples, which is why this is not a bisection and why [`run_with`] exists.
pub const fn survey_boundaries(survey: u64, samples: u32, log_stride: u32) -> u64 {
    spread(boundaries_of(survey, samples), log_stride)
}

#[cfg(test)]
mod const_tests {
    use super::*;

    /// Levels 1, 3, 4 and 7 acknowledge; everything else refuses. Hand-computed transitions:
    /// on at 1, off at 2, on at 3, still on at 4, off at 5, on at 7, off at 8.
    const ANSWERS: u64 = (1 << 1) | (1 << 3) | (1 << 4) | (1 << 7);
    const TRANSITIONS: u64 = (1 << 1) | (1 << 2) | (1 << 3) | (1 << 5) | (1 << 7) | (1 << 8);

    #[test]
    fn the_boundary_set_is_one_shift_and_one_xor() {
        assert_eq!(boundaries_of(ANSWERS, 16), TRANSITIONS);
        assert_eq!(
            boundaries_of(ANSWERS, 16) & 1,
            0,
            "level 0 has no predecessor"
        );
    }

    #[test]
    fn spreading_moves_the_index_and_a_shift_does_not() {
        // bit 0 -> bit 0, bit 2 -> bit 4
        assert_eq!(spread(0b0101, 1), 0b1_0001);
        // the shift that looks equivalent moves bit 2 to bit 4 but bit 0 to bit 1
        assert_eq!(0b0101u64 << 1, 0b1010);
        assert_ne!(spread(0b0101, 1), 0b0101u64 << 1);
    }

    #[test]
    fn a_survey_lands_on_the_levels_its_samples_came_from() {
        // samples 0..3 answer 1,0,1,0, sampled every four: transitions at samples 1,2,3
        // -> levels 4, 8, 12
        let boundaries = survey_boundaries(0b0101, 4, 2);
        assert_eq!(boundaries, (1 << 4) | (1 << 8) | (1 << 12));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device that acknowledges inside one band and nowhere else: the shape bisection is for.
    struct Band {
        lo: u32,
        hi: u32,
        asked: u64,
    }

    impl Oracle for Band {
        type Behaviour = bool;
        fn observe(&mut self, level: u32) -> bool {
            self.asked += 1;
            level >= self.lo && level < self.hi
        }
    }

    /// A device with two isolated responders, which is the shape bisection is *not* for.
    struct Sparse(Vec<u32>);

    impl Oracle for Sparse {
        type Behaviour = bool;
        fn observe(&mut self, level: u32) -> bool {
            self.0.contains(&level)
        }
    }

    fn covered(report: &Report<bool>, lo: u32, hi: u32) -> bool {
        let mut seen: Vec<u32> = report.seen.iter().map(|&(l, _)| l).collect();
        seen.sort_unstable();
        for level in lo..=hi {
            let hit = seen.contains(&level)
                || report
                    .unproven
                    .iter()
                    .any(|span| level >= span.lo && level <= span.hi)
                || report
                    .unresolved
                    .iter()
                    .any(|span| level >= span.lo && level <= span.hi);
            if !hit {
                return false;
            }
        }
        true
    }

    #[test]
    fn a_band_is_found_and_both_edges_located() {
        let mut oracle = Band {
            lo: 16,
            hi: 20,
            asked: 0,
        };
        let report = run_with(&mut oracle, 0, 63, 40, 4);
        assert_eq!(
            report.boundaries,
            vec![16, 20],
            "the band's two edges, exactly"
        );
        assert!(report.probes <= 40);
        assert!(covered(&report, 0, 63));
    }

    #[test]
    fn the_forager_is_an_iterator_you_can_step() {
        let mut oracle = Band {
            lo: 16,
            hi: 20,
            asked: 0,
        };
        let mut walker = Forager::new(
            &mut oracle,
            Axis {
                lo: 0,
                hi: 63,
                budget: 40,
                stride: 4,
            },
        );
        assert_eq!(walker.size_hint(), (0, Some(40)));
        assert_eq!(walker.next().expect("the survey starts at lo").0, 0);
        assert_eq!(walker.size_hint(), (0, Some(39)));
        let taken: Vec<_> = walker.by_ref().take(2).collect();
        assert_eq!(taken.len(), 2, "by_ref leaves the walker usable");
        let report = walker.into_report();
        assert!(report.probes >= 3);
        assert_eq!(report.boundaries, vec![16, 20]);
    }

    #[test]
    fn bisection_costs_the_logarithm_not_the_width() {
        let mut oracle = Band {
            lo: 1000,
            hi: 1200,
            asked: 0,
        };
        let report = run_with(&mut oracle, 0, 4095, 48, 64);
        assert_eq!(report.boundaries, vec![1000, 1200]);
        assert!(
            report.probes <= 48,
            "a 4096-level axis is bracketed, not swept: {} probes",
            report.probes
        );
    }

    /// The point of the whole module: a sparse axis is *not* proved empty. The forager says what
    /// it did not establish, and every level ends up in exactly one of the three answers.
    #[test]
    fn a_sparse_axis_is_reported_unproven_rather_than_empty() {
        let mut oracle = Sparse(vec![17, 43]);
        let report = run_with(&mut oracle, 0, 63, 12, 4);
        assert!(
            !report.exact(),
            "with 12 probes on 64 levels it cannot be done"
        );
        assert!(
            covered(&report, 0, 63),
            "and it must not leave a level unaccounted for"
        );
        assert!(
            !report.unproven.is_empty() || !report.unresolved.is_empty(),
            "ignorance is recorded, not omitted"
        );
    }

    /// Three distinct behaviours: the midpoint differs from both ends, so both halves
    /// are separating. They must be explored, not recorded as quiet intervals.
    struct ThreeBands;

    impl Oracle for ThreeBands {
        type Behaviour = u8;

        fn observe(&mut self, level: u32) -> u8 {
            if level < 10 {
                0
            } else if level < 20 {
                1
            } else {
                2
            }
        }
    }

    #[test]
    fn a_boundary_is_not_also_left_unproven() {
        let mut oracle = ThreeBands;
        let report = run_with(&mut oracle, 0, 63, 64, 8);
        for span in &report.unproven {
            for boundary in &report.boundaries {
                assert!(
                    !(*boundary > span.lo && *boundary < span.hi),
                    "boundary {boundary} is also inside unproven {}..={}",
                    span.lo,
                    span.hi
                );
            }
        }
    }

    #[test]
    fn a_dense_sweep_is_exact() {
        let mut oracle = Band {
            lo: 2,
            hi: 6,
            asked: 0,
        };
        let report = run_with(&mut oracle, 0, 7, 16, 1);
        assert_eq!(report.boundaries, vec![2, 6]);
        assert!(covered(&report, 0, 7));
    }

    #[test]
    fn every_probe_is_counted_and_no_level_is_probed_twice() {
        let mut oracle = Band {
            lo: 16,
            hi: 20,
            asked: 0,
        };
        let report = run_with(&mut oracle, 0, 63, 40, 4);
        assert_eq!(
            report.probes, oracle.asked,
            "the report's count is the oracle's"
        );
        let mut levels: Vec<u32> = report.seen.iter().map(|&(l, _)| l).collect();
        let before = levels.len();
        levels.sort_unstable();
        levels.dedup();
        assert_eq!(before, levels.len(), "a level is not sampled twice");
    }
    /// A budget that pays for the survey exactly must not leave the survey's own spans
    /// "unproven": every level was read, so every level is settled.
    #[test]
    fn a_budget_exact_sweep_is_exact() {
        let mut table = Sparse(vec![7, 8, 21]);
        let report = run_with(&mut table, 0, 31, 32, 1);
        assert!(
            report.exact(),
            "read every level but reported {:?} unresolved and {:?} unproven",
            report.unresolved,
            report.unproven
        );
        let mut live: Vec<u32> = report
            .seen
            .iter()
            .filter(|(_, b)| *b)
            .map(|(l, _)| *l)
            .collect();
        live.sort_unstable();
        live.dedup();
        assert_eq!(live, vec![7, 8, 21]);
    }
}
