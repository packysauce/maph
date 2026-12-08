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
    out.push_str(
        "| height, bits | room, levels | needed, levels | short by |\n|---:|---:|---:|---:|\n",
    );
    let mut printed = 0usize;
    for bits in HEIGHTS {
        // printed only when the claim that owns it agrees
        if !maph::sphere::the_skirt_is_short_by_the_levels_of_the_levels(*bits) {
            continue;
        }
        let height = 1usize << bits;
        let count = height * *bits;
        let room = maph::binary::bit_length(height);
        let needed = maph::binary::bit_length(count);
        let _ = writeln!(out, "| {bits} | {room} | {needed} | {} |", needed - room);
        printed += 1;
    }
    if printed == HEIGHTS.len() {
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
         with the height and no bigger skirt closes it. That is\n\
         [`sphere::the_skirt_is_short_by_the_levels_of_the_levels`](../crates/maph/src/geometry/sphere.rs),\n\
         a verdict with the damaged sibling `the_shortfall_never_grows`. `N(t) ~ t log t` stays cited;\n\
         what is checked is that `log t` cannot cover `log(t log t)`.\n",
    );

    // no trailing newline: the page already has one after the marker, and adding another here made every run
    // append one more -- six newlines after three splices, and `--check` never agreeing with `--write`
    out.push_str(END);
    out
}

/// The chart's three ceilings: `(label, css variable, how it grows, the margin, what it is)`.
///
/// These are the *prime count* bounds written as slopes, which is the only form the chart can draw: the wobble's
/// bounds are about `T` and live in the markdown table instead. The **margin** is `1 - exponent`, which is the page's
/// own framing ("a margin sets an exponent"), so `x` has margin 0, `x^0.9` has `1/10`, and `sqrt(x) log^2 x` has
/// `1/2`. One number, printed in the legend and used to decide the curve, so they cannot disagree.
const CURVES: &[(&str, &str, &str, &str, &str)] = &[
    ("x", "weak", "x => x", "0", "the trivial bound"),
    ("x^0.9", "horn", "x => Math.pow(x, 0.9)", "1/10", "a horn"),
    (
        "sqrt(x) · (log x)^2",
        "grh",
        "x => Math.sqrt(x) * Math.pow(Math.log(x), 2)",
        "1/2",
        "the GRH shape",
    ),
];

/// The chart's curves as one `const curves = [...]` for the page to draw.
fn curves_block() -> String {
    let mut out = String::from("// BEGIN GENERATED curves\n");
    out.push_str("const curves = [\n");
    for (label, variable, body, margin, _) in CURVES {
        let colour = match *variable {
            "weak" => "#ffd166",
            "horn" => "#8affb0",
            _ => "#ff5fb0",
        };
        let _ = writeln!(
            out,
            "  {{ label: '{label}', colour: '{colour}', margin: '{margin}', f: {body} }},"
        );
    }
    out.push_str("];\n// END GENERATED curves");
    out
}

/// The legend for the same three, so the swatches and the curves are one list.
fn legend_block() -> String {
    let mut out = String::from("<!-- BEGIN GENERATED legend -->\n");
    for (label, variable, _, margin, what) in CURVES {
        let _ = writeln!(
            out,
            "  <span><i class=\"sw\" style=\"background:var(--{variable})\"></i><b>{label}</b> margin {margin} — {what}</span>"
        );
    }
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

    /// The skirt table must print something, and the shortfall must grow down the column.
    #[test]
    fn the_skirt_rows_grow() {
        let text = block();
        assert!(text.contains("the skirt, which is ours"));
        let shortfalls: Vec<usize> = HEIGHTS
            .iter()
            .filter(|bits| maph::sphere::the_skirt_is_short_by_the_levels_of_the_levels(**bits))
            .map(|bits| {
                let height = 1usize << bits;
                maph::binary::bit_length(height * *bits) - maph::binary::bit_length(height)
            })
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
