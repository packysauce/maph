//! The error terms, as a page that is generated rather than maintained.
//!
//! Two kinds of row live here and they are different on purpose:
//!
//! * **cited** -- Backlund, Littlewood, Selberg, Farmer-Gonek-Hughes, von Koch, and the rest. These are analytic
//!   bounds somebody else proved; the crate cannot check them, and the honest thing to print beside each is its
//!   author and year rather than a tick.
//! * **computed** -- what this crate actually contributes: the ladder of wobble sizes, and the skirt's shortfall.
//!   Every number in those rows is read out of the functions that decide it, and a row is printed only when the
//!   claim that owns it agrees.
//!
//! The page is spliced between markers the way the shader pages are, so `maph report` writes it and `maph report
//! --check` fails when it is stale. There is no separate gate: the report already is one.

use std::fmt::Write as _;

/// The page this block belongs in, relative to the repository root.
pub const PAGE: &str = "docs/error-terms.md";

/// The repository root, so the verb works from any directory and the tests work from the crate's -- a `#[cfg(test)]`
/// run starts in `crates/maph`, and a relative path there writes somewhere else entirely.
fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
/// The chart that draws the prime-count ceilings.
pub const CHART: &str = "web/error-bound.html";

/// The markers the block is spliced between.
pub const BEGIN: &str = "<!-- BEGIN GENERATED errors -->";
pub const END: &str = "<!-- END GENERATED errors -->";

/// The bounds that are somebody else's. `(object, size, who)`.
const CITED: &[(&str, &str, &str)] = &[
    (
        "the wobble, known for every height",
        "O(log T)",
        "Backlund, 1918",
    ),
    (
        "the wobble, equivalent to the hypothesis",
        "O(log T / log log T)",
        "Littlewood, 1924",
    ),
    (
        "the wobble's mean square",
        "sqrt(log log T)",
        "Selberg, 1946",
    ),
    (
        "the wobble's conjectured maximum",
        "about sqrt(log T log log T)",
        "Farmer-Gonek-Hughes, 2007",
    ),
    (
        "the prime count, classical",
        "x exp(-c sqrt(log x))",
        "de la Vallée Poussin, 1899",
    ),
    (
        "the prime count, best known",
        "x exp(-c (log x)^(3/5) / (log log x)^(1/5))",
        "Vinogradov and Korobov, 1958",
    ),
    (
        "the prime count, equivalent to the hypothesis",
        "O(sqrt(x) log^2 x)",
        "von Koch, 1901; explicit in Schoenfeld, 1976",
    ),
];

/// The heights the computed tables are printed at, in bits. Inside the claim's own domain.
const HEIGHTS: &[usize] = &[8, 12, 16, 20, 24, 28, 32];

/// The block, as markdown.
pub fn block() -> String {
    let mut out = String::with_capacity(4 * 1024);
    out.push_str(BEGIN);
    out.push('\n');

    out.push_str("\n### 📜 the bounds somebody else proved\n\n");
    out.push_str("| object | size | who |\n|---|---|---|\n");
    for (object, size, who) in CITED {
        let _ = writeln!(out, "| {object} | `{size}` | {who} |");
    }
    out.push_str(
        "\nNone of these is checked here. They are the analytic inputs, and the crate's habit is to name\n\
         them where they are used rather than to restate them.\n",
    );

    out.push_str("\n### 🪜 the ladder, read out of the crate\n\n");
    out.push_str("| height | typical | if the hypothesis holds | known | order holds |\n|---:|---:|---:|---:|:---:|\n");
    for levels in HEIGHTS {
        let typical = maph::error::wobble_typical(*levels);
        let if_hypothesis = maph::error::wobble_if_hypothesis(*levels);
        let known = maph::error::wobble_known(*levels);
        let ordered = typical <= if_hypothesis && if_hypothesis <= known;
        let _ = writeln!(
            out,
            "| {levels} levels | {typical} | {if_hypothesis} | {known} | {} |",
            if ordered { "yes" } else { "**no**" }
        );
    }
    out.push_str(
        "\nOne level is a doubling. The numbers are `error::wobble_typical`, `wobble_if_hypothesis`\n\
         and `wobble_known`, and `error::WobbleLadder` is the claim that the order holds.\n",
    );

    out.push_str("\n### 🩰 the skirt, which is ours\n\n");
    out.push_str(
        "A chart gives a point at height `t` a room of `log t`. The zeros up to `t` number `N(t) ~ t log t`,\n\
         so they need `log(t log t) = log t + log log t`. The difference is the shortfall, in levels:\n\n",
    );
    let rows = skirt_rows();
    let mut printed = 0usize;
    for (bits, room, needed, factor) in &rows {
        if printed == 0 {
            out.push_str(
                "| height, bits | room, levels | needed, levels | short by | the picture is short by |\n\
                 |---:|---:|---:|---:|---:|\n",
            );
        }
        let _ = writeln!(
            out,
            "| {bits} | {room} | {needed} | {} | ×{factor} |",
            needed - room
        );
        printed += 1;
    }
    if printed == rows.len() {
        let _ = writeln!(out, "\nAll {printed} heights were accepted by the claim.\n");
    } else {
        let _ = writeln!(
            out,
            "\n{printed} of {} heights printed; the rest were refused by the claim.\n",
            HEIGHTS.len()
        );
    }
    out.push_str(
        "The shortfall is `levels_of(levels_of(height))` -- the bit length of the bit length -- so it grows\n\
         with the height and no bigger skirt closes it. In the page's currency that same number is a *factor*:\n\
         a column of `r` levels tells `2^r` heights apart, so being short by `s` levels means the picture must\n\
         be `2^s` times taller (the last column). That is\n\
         [`sphere::the_skirt_is_short_by_the_levels_of_the_levels`](../crates/maph/src/geometry/sphere.rs),\n\
         a verdict with the damaged sibling `the_shortfall_never_grows`. `N(t) ~ t log t` stays cited;\n\
         what is checked is that `log t` cannot cover `log(t log t)`.\n",
    );

    // no trailing newline: the page already has one after the marker, and adding another here made every run
    // append one more -- six newlines after three splices, and `--check` never agreeing with `--write`
    out.push_str(END);
    out
}

/// The chart's three ceilings: `(label, css variable, how it grows, the margin, what it is, and how many levels it
/// costs at a height of `b` bits)`.
///
/// These are the *prime count* bounds written as slopes, which is the only form the chart can draw: the wobble's
/// bounds are about `T` and live in the markdown table instead. The **margin** is `1 - exponent`, which is the page's
/// own framing ("a margin sets an exponent"), so `x` has margin 0, `x^0.9` has `1/10`, and `sqrt(x) log^2 x` has
/// `1/2`. One number, printed in the legend and used to decide the curve, so they cannot disagree.
///
/// The sixth field is the same curve read in **levels** at a height of `b` bits -- `log2 f(2^b)` -- which is what
/// the skirt's panel draws. It is exact, not rounded: `log2 (2^b)^0.9` is `0.9b`, and `log2 sqrt(2^b)` is `b/2`.
const CURVES: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("x", "weak", "x => x", "0", "the trivial bound", "b => b"),
    (
        "x^0.9",
        "horn",
        "x => Math.pow(x, 0.9)",
        "1/10",
        "a horn",
        "b => 0.9 * b",
    ),
    (
        "sqrt(x) · (log x)^2",
        "grh",
        "x => Math.sqrt(x) * Math.pow(Math.log(x), 2)",
        "1/2",
        "the GRH shape",
        "b => 0.5 * b + 2 * Math.log2(Math.LN2 * b)",
    ),
];

/// The skirt's rows: `(height in bits, room in levels, needed in levels, the factor room is short by)`, for heights
/// the verdict accepts.
///
/// One function, four readers: the markdown table, the two chart panels, and the test that checks the shortfall
/// grows. The markdown table and the picture therefore cannot disagree about a number -- the second copy is the
/// failure this crate keeps paying for.
///
/// The factor is the *cost*, in the only unit the page has: `room` levels resolve `2^room` heights, so being short by
/// `s` levels means resolving `2^s` times more, or failing to tell `2^s` demanded heights apart.
fn skirt_rows() -> Vec<(usize, usize, usize, usize)> {
    let mut rows = Vec::new();
    for bits in HEIGHTS {
        if !maph::sphere::the_skirt_is_short_by_the_levels_of_the_levels(*bits) {
            continue;
        }
        let height = 1usize << bits;
        let count = height * *bits;
        let room = maph::binary::bit_length(height);
        let needed = maph::binary::bit_length(count);
        rows.push((*bits, room, needed, 1usize << (needed - room)));
    }
    rows
}

/// The skirt's series for the chart's second and third panels, as `const skirt = [...]`.
fn skirt_block() -> String {
    let mut out = String::from("// BEGIN GENERATED skirt\n");
    out.push_str("const skirt = [\n");
    for (bits, room, needed, factor) in skirt_rows() {
        let _ = writeln!(
            out,
            "  {{ bits: {bits}, room: {room}, needed: {needed}, short: {}, factor: {factor} }},",
            needed - room
        );
    }
    out.push_str("];\n// END GENERATED skirt");
    out
}

/// The chart's curves as one `const curves = [...]` for the page to draw.
fn curves_block() -> String {
    let mut out = String::from("// BEGIN GENERATED curves\n");
    out.push_str("const curves = [\n");
    for (label, variable, body, margin, _, levels) in CURVES {
        let colour = match *variable {
            "weak" => "#ffd166",
            "horn" => "#8affb0",
            _ => "#ff5fb0",
        };
        let _ = writeln!(
            out,
            "  {{ label: '{label}', colour: '{colour}', margin: '{margin}', f: {body}, levels: {levels} }},"
        );
    }
    out.push_str("];\n// END GENERATED curves");
    out
}

/// The legend for the same three, so the swatches and the curves are one list.
fn legend_block() -> String {
    let mut out = String::from("<!-- BEGIN GENERATED legend -->\n");
    for (label, variable, _, margin, what, _) in CURVES {
        let _ = writeln!(
            out,
            "  <span><i class=\"sw\" style=\"background:var(--{variable})\"></i><b>{label}</b> margin {margin} — {what}</span>"
        );
    }
    let short = skirt_rows();
    let (lo, hi) = (
        short.first().map(|r| r.2 - r.1).unwrap_or(0),
        short.last().map(|r| r.2 - r.1).unwrap_or(0),
    );
    let (flo, fhi) = (
        short.first().map(|r| r.3).unwrap_or(1),
        short.last().map(|r| r.3).unwrap_or(1),
    );
    let _ = writeln!(
        out,
        "  <span><i class=\"sw\" style=\"background:var(--skirt)\"></i><b>the skirt</b> \
         {lo}–{hi} levels, ×{flo}–×{fhi} — what the zeros need and the chart has not got</span>"
    );
    out.push_str("<!-- END GENERATED legend -->");
    out
}

/// One generated block in one page, written or compared.
fn splice(path: &str, begin: &str, end: &str, wanted: &str, check: bool) -> Result<(), String> {
    let file = root().join(path);
    let page = std::fs::read_to_string(&file).map_err(|why| format!("{path}: {why}"))?;
    let Some(start) = page.find(begin) else {
        return Err(format!("{path}: no `{begin}` marker"));
    };
    let Some(stop) = page.find(end) else {
        return Err(format!("{path}: no `{end}` marker"));
    };
    let spliced = format!("{}{}{}", &page[..start], wanted, &page[stop + end.len()..]);
    if check {
        if spliced != page {
            return Err(format!("{path} is stale: run `maph report`"));
        }
        return Ok(());
    }
    std::fs::write(&file, spliced).map_err(|why| format!("{path}: {why}"))?;
    Ok(())
}

/// Write the generated blocks, or compare them.
///
/// Two pages, three blocks: the markdown tables and the chart's legend and curves. Sharing the curve list is the
/// point -- a margin written in the legend and an exponent written in the code are two facts until they are one.
pub fn errors(check: bool) -> Result<(), String> {
    splice(PAGE, BEGIN, END, &block(), check)?;
    splice(
        CHART,
        "<!-- BEGIN GENERATED legend -->",
        "<!-- END GENERATED legend -->",
        &legend_block(),
        check,
    )?;
    splice(
        CHART,
        "// BEGIN GENERATED curves",
        "// END GENERATED curves",
        &curves_block(),
        check,
    )?;
    splice(
        CHART,
        "// BEGIN GENERATED skirt",
        "// END GENERATED skirt",
        &skirt_block(),
        check,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page must carry both markers, or the splice silently does nothing.
    #[test]
    fn the_page_has_somewhere_to_splice() {
        let page = std::fs::read_to_string(root().join(PAGE)).expect("the error-terms page");
        assert!(page.contains(BEGIN), "{PAGE} has lost the begin marker");
        assert!(page.contains(END), "{PAGE} has lost the end marker");
    }

    /// Every cited row must name a year. A bound with no author is the thing this page exists to stop.
    #[test]
    fn every_cited_bound_names_who_proved_it() {
        for (object, _, who) in CITED {
            assert!(
                who.chars().any(|c| c.is_ascii_digit()),
                "{object} is cited without a year"
            );
        }
    }

    /// The chart must carry all three generated markers, or the splice silently writes nothing.
    #[test]
    fn the_chart_has_somewhere_to_splice() {
        let page = std::fs::read_to_string(root().join(CHART)).expect("the chart");
        for marker in [
            "<!-- BEGIN GENERATED legend -->",
            "<!-- END GENERATED legend -->",
            "// BEGIN GENERATED curves",
            "// END GENERATED curves",
            "// BEGIN GENERATED skirt",
            "// END GENERATED skirt",
        ] {
            assert!(page.contains(marker), "{CHART} has lost `{marker}`");
        }
    }

    /// The skirt table must print something, and the shortfall must grow down the column.
    #[test]
    fn the_skirt_rows_grow() {
        let text = block();
        assert!(text.contains("the skirt, which is ours"));
        // the same rows the page's second panel draws, so a disagreement between table and chart fails here
        let shortfalls: Vec<usize> = skirt_rows()
            .iter()
            .map(|(_, room, needed, _)| needed - room)
            .collect();
        assert!(
            shortfalls.len() >= 2,
            "the skirt printed fewer than two rows"
        );
        assert!(
            shortfalls.windows(2).all(|pair| pair[1] >= pair[0]),
            "the shortfall shrank as the height grew: {shortfalls:?}"
        );
        assert!(
            shortfalls.last() > shortfalls.first(),
            "the shortfall never grew, so the skirt is not what the page says"
        );
    }
}
