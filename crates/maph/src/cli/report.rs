//! Report.

#[cfg(all(feature = "registry", feature = "fuzz"))]
use crate::cli::codegen::{Row, read_tools};
#[cfg(feature = "fuzz")]
use crate::cli::verbs;

//
// The status page is **generated from the registries**, not written by hand. Every number in it comes from the same
// source the gates check, so the page cannot claim progress the crate has not made -- and regenerating it is one
// command instead of a paragraph of prose.

/// Where the generated report lands.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub const REPORT: &str = maph::REPORT_PATH_IN_DOCS;

/// Escape the five characters that would otherwise end a tag or an attribute.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// One number with its label.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub struct Figure {
    value: String,
    label: &'static str,
}

/// A table: a heading row and body rows, all plain text.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub struct Table {
    title: &'static str,
    head: Vec<&'static str>,
    body: Vec<Vec<String>>,
    /// Give every row an `id` taken from its first cell, so a page can link to a single row.
    anchors: bool,
}

/// The committed fuzz report, split against the crate's own mirrors.
///
/// `fuzz/report.json` is produced by the example targets in `fuzz/`, whose names (`HasPrimeBetween`, ...) are not
/// crate claims. Reading its size beside the registered mirror count as "2 under the fuzzer, 12 registered" is a
/// coverage claim that does not exist; the two populations are disjoint, and this type says so by counting them
/// separately instead of subtracting one from the other.
#[cfg(all(feature = "registry", feature = "fuzz"))]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MirrorShare {
    /// Crate `FuzzSpec` names.
    pub registered: usize,
    /// Names in the committed report that are also crate mirrors.
    pub crate_mirrors_reported: usize,
    /// Names in the committed report that are not crate mirrors: the example targets, in name order.
    pub example_mirrors: Vec<String>,
}

/// Split the committed report into crate mirrors and example mirrors.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub fn mirrors_in_report(path: &std::path::Path) -> MirrorShare {
    let crate_names: std::collections::HashSet<&str> =
        maph::registry::inventory::iter::<maph::registry::FuzzSpec>()
            .map(|spec| spec.name)
            .collect();
    let mut share = MirrorShare {
        registered: crate_names.len(),
        ..MirrorShare::default()
    };
    let Some(report) = maph::fuzz::Report::load(path).ok().flatten() else {
        return share;
    };
    for name in report.claims.keys() {
        if crate_names.contains(name.as_str()) {
            share.crate_mirrors_reported += 1;
        } else {
            share.example_mirrors.push(name.clone());
        }
    }
    share
}

/// The whole page, from live data.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub fn render_report(rows: &[Row]) -> String {
    use maph::physics::{collisions, holes, refusals};
    use maph::registry::{claim_count, fuzzable, types};

    let holes = holes();
    let collisions = collisions();
    let all_types: Vec<_> = types().collect();
    let registered: Vec<&str> = all_types.iter().map(|spec| spec.name).collect();
    let composed = all_types
        .iter()
        .filter(|spec| spec.refs.iter().any(|name| registered.contains(name)))
        .count();
    let lean_claims = maph::export::sheet().claims.len();
    // The other half, counted separately: a claim that carries its own statement in the registry. Zero today, and
    // keeping the two numbers apart is the point -- `lean_claims` is a hand-written export, and adding it to the
    // registry's population is what made "4 of 232" read as coverage.
    let lean_by_attribute = maph::registry::lean_claims().len();

    // --- the quick hits ---------------------------------------------------
    //
    // Four of the five are things a reader has been promised and can now check without reading a claim. They are
    // here rather than in prose because a number with a target next to it is the difference between a dashboard and
    // a decoration: each row can go red.
    let claims: Vec<&maph::registry::ClaimSpec> =
        maph::registry::inventory::iter::<maph::registry::ClaimSpec>().collect();
    // A statement carries a citation too, and the migration is moving claims into statements one at a time. Counting
    // only claim types here would make this number fall as the migration succeeds.
    let sentences: Vec<&maph::registry::SentenceSpec> = maph::registry::sentences().collect();
    let cited_count = claims.iter().filter(|spec| spec.citation.is_some()).count()
        + sentences
            .iter()
            .filter(|spec| spec.citation.is_some())
            .count();
    let speaking = claims.iter().filter(|spec| spec.says.is_some()).count();
    let documented_fields = all_types
        .iter()
        .flat_map(|spec| spec.fields.iter())
        .filter(|field| !field.says.is_empty())
        .count();
    let total_fields: usize = all_types.iter().map(|spec| spec.fields.len()).sum();
    let unnamed = rows.iter().filter(|row| row.unnamed).count();
    let whole = rows.iter().filter(|row| row.have == "whole").count();
    let refused = rows
        .iter()
        .filter(|row| row.have.starts_with("refused"))
        .count();

    let hits = vec![
        Hit {
            check: "claims say what they are",
            target: "every one",
            now: format!("{speaking}"),
            ok: speaking == claims.len(),
        },
        Hit {
            check: "fields say what they are",
            target: "all",
            now: format!("{documented_fields} of {total_fields}"),
            ok: documented_fields == total_fields,
        },
        Hit {
            check: "silent holes in the unit algebra",
            target: "0",
            now: format!("{}", holes.len()),
            ok: holes.is_empty(),
        },
        Hit {
            check: "names the arithmetic cannot separate",
            target: "declared, not discovered",
            now: format!("{}", collisions.len()),
            ok: true,
        },
        Hit {
            check: "theorems nobody has named",
            target: "0",
            now: format!("{unnamed}"),
            ok: unnamed == 0,
        },
        Hit {
            check: "claims a second kernel has seen",
            target: "all of them",
            now: format!(
                "{lean_by_attribute} by attribute, {lean_claims} by hand, of {}",
                claims.len() + sentences.len()
            ),
            ok: lean_by_attribute + lean_claims >= claims.len() + sentences.len(),
        },
        Hit {
            check: "claims and statements that name a source",
            target: "5 at least",
            now: format!("{cited_count} of {}", claims.len() + sentences.len()),
            ok: cited_count >= 5,
        },
        Hit {
            check: "claims with a damaged twin to fuzz",
            target: "more than 2",
            now: format!("{} of {}", fuzzable(), claims.len()),
            ok: fuzzable() > 2,
        },
    ];

    // --- the burndown -----------------------------------------------------
    //
    // The tool table already says what is built; this says how much of it, so the work left is a number rather than a
    // reading exercise. Refusals are excluded from the denominator: a thing this crate will not build is not work.
    let buildable = rows.len() - refused;
    let bars: Vec<(String, usize, usize)> = vec![
        ("whole".to_string(), whole, buildable),
        (
            "part".to_string(),
            rows.iter().filter(|row| row.have == "part").count(),
            buildable,
        ),
        (
            "not started".to_string(),
            rows.iter().filter(|row| row.have == "none").count(),
            buildable,
        ),
        ("refused on purpose".to_string(), refused, rows.len()),
    ];

    // The same split `maph claims` prints, from the same counter: a **callable** claim is a witness the generated
    // harness evaluates, a **generic** one is checked only where an author instantiates it, a **verdict** is a
    // function-shaped check with a fuzz target, and **vocabulary** is a name, not a check. Counting
    // `registered - vocabulary` as "checked" is what made this page say 216 where the verb said 100.
    let census = maph::registry::claim_census();
    // The committed report and the crate's mirrors are two different populations. `fuzz/report.json` was produced by
    // the example targets in `fuzz/`, whose names are not crate claims; printing its size beside the registered count
    // reads as 2-of-12 coverage that does not exist. Report the intersection and the examples separately.
    let mirrors = mirrors_in_report(std::path::Path::new("fuzz/report.json"));
    let examples = if mirrors.example_mirrors.is_empty() {
        "0".to_string()
    } else {
        format!(
            "{}: {}",
            mirrors.example_mirrors.len(),
            mirrors.example_mirrors.join(", ")
        )
    };
    let mut figures = vec![
        Figure {
            value: claim_count().to_string(),
            label: "claims registered",
        },
        Figure {
            value: census.callable.to_string(),
            label: "claims checked (callable)",
        },
        Figure {
            value: census.generic.to_string(),
            label: "generic, checked where instantiated",
        },
        Figure {
            value: census.verdict.to_string(),
            label: "verdict mirrors (function claims)",
        },
        Figure {
            value: census.vocabulary.to_string(),
            label: "vocabulary, not checks",
        },
        Figure {
            value: format!(
                "{} of {}",
                mirrors.crate_mirrors_reported, mirrors.registered
            ),
            label: "crate mirrors in the committed report",
        },
        Figure {
            value: examples,
            label: "example mirrors in the committed report",
        },
        Figure {
            value: fuzzable().to_string(),
            label: "mirrors registered",
        },
        Figure {
            value: maph::registry::products().count().to_string(),
            label: "unit products implemented",
        },
        Figure {
            value: refusals().len().to_string(),
            label: "refused on purpose",
        },
        Figure {
            value: holes.len().to_string(),
            label: "silent holes",
        },
        Figure {
            value: rows.iter().filter(|row| row.unnamed).count().to_string(),
            label: "unnamed gaps",
        },
        Figure {
            value: all_types.len().to_string(),
            label: "types in the graph",
        },
        Figure {
            value: composed.to_string(),
            label: "composed types",
        },
        Figure {
            value: lean_claims.to_string(),
            label: "claims reaching Lean",
        },
    ];
    figures.sort_by_key(|figure| figure.label);

    let mut tables = Vec::new();

    // The products come from the **impls**, which is why this table can no longer disagree with the type system.
    let mut units_body: Vec<Vec<String>> = maph::registry::products()
        .map(|product| {
            vec![
                product.left.to_string(),
                product.right.to_string(),
                product.output.to_string(),
                "implemented".to_string(),
            ]
        })
        .collect();
    for (left, right, output) in refusals() {
        units_body.push(vec![
            (*left).to_string(),
            (*right).to_string(),
            (*output).to_string(),
            "refused".to_string(),
        ]);
    }
    for hole in &holes {
        units_body.push(vec![
            hole.left.to_string(),
            hole.right.to_string(),
            hole.lands_on.to_string(),
            "SILENT HOLE".to_string(),
        ]);
    }
    units_body.sort();
    tables.push(Table {
        title: "The unit algebra",
        anchors: false,
        head: vec!["left", "right", "product", "state"],
        body: units_body,
    });

    tables.push(Table {
        title: "Names the arithmetic cannot separate",
        anchors: false,
        head: vec!["a", "b", "why"],
        body: collisions
            .iter()
            .map(|collision| {
                vec![
                    collision.left.to_string(),
                    collision.right.to_string(),
                    "same exponent vector".to_string(),
                ]
            })
            .collect(),
    });

    let mut type_body: Vec<Vec<String>> = all_types
        .iter()
        .map(|spec| {
            let internal = spec.refs.iter().any(|name| registered.contains(name));
            // The reverse edge, built from the same `(field, type)` pairs the derive wrote: whoever names this
            // type in a field, with the path they spell it by.
            let mut holders: Vec<String> = all_types
                .iter()
                .flat_map(|holder| {
                    holder
                        .fields
                        .iter()
                        .filter(|field| field.ty == spec.name)
                        .map(move |field| {
                            let mut edge = format!("{}.{}", holder.name, field.name);
                            if !field.says.is_empty() {
                                edge.push_str(" -- ");
                                edge.push_str(field.says);
                            }
                            edge
                        })
                })
                .collect();
            holders.sort();
            holders.dedup();
            vec![
                spec.name.to_string(),
                if spec.refs.is_empty() {
                    "-".to_string()
                } else {
                    spec.refs.join(", ")
                },
                if holders.is_empty() {
                    "-".to_string()
                } else {
                    holders.join(", ")
                },
                if internal { "composite" } else { "atom" }.to_string(),
            ]
        })
        .collect();
    type_body.sort();
    tables.push(Table {
        title: "The type graph",
        anchors: false,
        head: vec!["type", "made of", "held by", "kind"],
        body: type_body,
    });

    tables.push(Table {
        title: "What `maph` can do",
        anchors: false,
        head: vec!["verb", "what it does"],
        // Built from the `clap` tree, so the page cannot list a verb the binary does not have.
        body: verbs()
            .into_iter()
            .map(|(name, what)| vec![name, what])
            .collect(),
    });

    // --- who says so ------------------------------------------------------
    //
    // A citation is a type on the claim, so this is a query rather than a transcription: every row is somebody's
    // source. The claims with none are the ones whose evidence is this crate's own arithmetic.
    {
        let mut cited: Vec<(&'static str, &'static maph::citation::Citation)> =
            claims
                .iter()
                .filter_map(|claim| claim.citation.map(|citation| (claim.name, citation)))
                .chain(sentences.iter().filter_map(|sentence| {
                    sentence.citation.map(|citation| (sentence.name, citation))
                }))
                .collect();
        cited.sort_by_key(|(name, _)| *name);
        tables.push(Table {
            title: "Claims that name a source",
            anchors: false,
            head: vec!["claim", "author", "year", "title", "venue"],
            body: cited
                .iter()
                .map(|(name, citation)| {
                    vec![
                        (*name).to_string(),
                        citation.authors.to_string(),
                        citation.year.to_string(),
                        citation.title.to_string(),
                        if citation.venue.is_empty() {
                            "-".to_string()
                        } else {
                            citation.venue.to_string()
                        },
                    ]
                })
                .collect(),
        });
    }

    // --- claims by subject ------------------------------------------------
    //
    // The claim's own `subject = Marker` is the only source; there is no module default and no fallback table. A
    // claim with no subject cannot happen: `tests/subjects.rs` names every one, and `Subject::ALL` is the set.
    {
        use std::collections::{BTreeMap, BTreeSet};

        let mut buckets: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
        for claim in &claims {
            let subject = claim.subject.unwrap_or("unassigned");
            let entry = buckets.entry(subject).or_default();
            entry.0 += 1;
            entry.1.insert(claim.module);
        }

        let mut rows: Vec<(String, usize, usize)> = buckets
            .into_iter()
            .map(|(subject, (claims_here, modules))| {
                (subject.to_string(), claims_here, modules.len())
            })
            .collect();
        rows.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
        tables.push(Table {
            title: "Claims by subject",
            anchors: false,
            head: vec!["subject", "claims", "modules"],
            body: rows
                .into_iter()
                .map(|(subject, claims_here, modules)| {
                    vec![subject, claims_here.to_string(), modules.to_string()]
                })
                .collect(),
        });
    }

    let mut lean_body: Vec<Vec<String>> = maph::export::sheet()
        .claims
        .iter()
        .map(|claim| {
            let proof = match &claim.proof {
                maph::sheet::Proof::Refl => "rfl",
                maph::sheet::Proof::Decide => "by decide",
                maph::sheet::Proof::Lemma(name) => {
                    return vec![claim.name.clone(), format!("lemma {name}")];
                }
                maph::sheet::Proof::Hole => "hole",
                maph::sheet::Proof::Var(name) => {
                    return vec![claim.name.clone(), format!("hypothesis {name}")];
                }
                maph::sheet::Proof::Maker { name, .. } => {
                    return vec![claim.name.clone(), format!("maker {name}")];
                }
                maph::sheet::Proof::Take { part, .. } => {
                    return vec![claim.name.clone(), format!("take {part}")];
                }
            };
            vec![claim.name.clone(), proof.to_string()]
        })
        .collect();
    lean_body.sort();
    tables.push(Table {
        title: "Claims that reach Lean",
        anchors: false,
        head: vec!["claim", "proof"],
        body: lean_body,
    });

    let mut fuzz_body: Vec<Vec<String>> =
        maph::registry::inventory::iter::<maph::registry::FuzzSpec>()
            .map(|spec| {
                vec![
                    spec.name.to_string(),
                    spec.faults.len().to_string(),
                    spec.faults.join(", "),
                ]
            })
            .collect();
    fuzz_body.sort();
    tables.push(Table {
        title: "Claims with a callable mirror, and their damaged siblings",
        anchors: false,
        head: vec!["claim", "faults", "labels"],
        body: fuzz_body,
    });

    tables.push(Table {
        title: "The toolbox",
        anchors: false,
        head: vec!["#", "tool", "have", "needs"],
        body: rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                vec![
                    (index + 1).to_string(),
                    row.name.clone(),
                    if row.unnamed {
                        // a gap, not an unstarted tool: the mathematics has no name yet
                        format!("{} · unnamed", row.have)
                    } else {
                        row.have.clone()
                    },
                    if row.needs.is_empty() {
                        "-".to_string()
                    } else {
                        row.needs.join(", ")
                    },
                ]
            })
            .collect(),
    });

    // What to build next, **ranked by what finishing it would bring in a chain** -- the same number `maph toolbox`
    // prints. This is a table `docs/not-yet.md` used to keep by hand, and a hand-kept ranking of a computed quantity
    // is a ranking that goes stale silently: the flow that produces it moves whenever a tool is finished.
    {
        use maph::toolbox::{TOOLS, is_built, is_startable, reachable_after};
        let mut candidates: Vec<(usize, &&str, &str, usize, bool)> = Vec::new();
        for tool in TOOLS.iter() {
            if is_built(tool) {
                continue;
            }
            let brings = reachable_after(tool.number);
            if brings > 0 {
                candidates.push((
                    tool.number,
                    &tool.name,
                    state_word(tool.have),
                    brings,
                    is_startable(tool),
                ));
            }
        }
        candidates.sort_by_key(|(_, _, _, brings, _)| std::cmp::Reverse(*brings));
        tables.push(Table {
            title: "What to build next, by what finishing it brings",
            anchors: false,
            head: vec!["#", "tool", "have", "brings in a chain", "startable now"],
            body: candidates
                .iter()
                .map(|(number, name, have, brings, startable)| {
                    vec![
                        number.to_string(),
                        (*name).to_string(),
                        (*have).to_string(),
                        brings.to_string(),
                        if *startable { "yes" } else { "blocked" }.to_string(),
                    ]
                })
                .collect(),
        });
    }

    // The function nodes: what each one takes, what it gives back, and what it rests on -- the edges are derived from
    // the body and the `where` bounds, so this table cannot claim a dependency the source does not have.
    //
    // Sorted, because `functions()` is the order the **linker** collected them and that is not a fact about the
    // repository: unsorted, `maph report --check` goes red on a tree nobody edited, and the order changes with the
    // build. Every other table here sorts for the same reason.
    let declared: Vec<&maph::registry::FunctionSpec> = maph::registry::functions().collect();
    let mut function_body: Vec<Vec<String>> = declared
        .iter()
        .map(|spec| {
            vec![
                spec.name.to_string(),
                spec.args.join(", "),
                spec.returns.to_string(),
                {
                    let edges = spec.edges(&declared);
                    if edges.is_empty() {
                        "-".to_string()
                    } else {
                        edges.join(", ")
                    }
                },
                // The equation the function states, when it states one. The report is the only document that holds
                // every formula, so `#name` is a link a page can follow to the thing the name stands for.
                if spec.definition.is_empty() {
                    "-".to_string()
                } else {
                    spec.definition.to_string()
                },
            ]
        })
        .collect();
    function_body.sort();
    tables.push(Table {
        title: "The function nodes",
        anchors: true,
        head: vec!["function", "takes", "returns", "rests on", "formula"],
        body: function_body,
    });

    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str("<title>maph</title>\n<style>\n");
    out.push_str(REPORT_STYLE);
    out.push_str("</style>\n</head>\n<body>\n<main>\n");
    out.push_str("<h1>maph</h1>\n");
    out.push_str(
        "<p class=\"sub\">Generated by <code>maph report</code> from the registries. \
         Every number below is printed by the binary the gates check, so the page cannot \
         claim progress the crate has not made.</p>\n",
    );

    out.push_str("<section class=\"figures\">\n");
    for figure in &figures {
        out.push_str(&format!(
            "<div class=\"stat\"><span class=\"n\">{}</span><span class=\"l\">{}</span></div>\n",
            escaped(&figure.value),
            escaped(figure.label)
        ));
    }
    out.push_str("</section>\n");

    // Quick hits: a derived number beside a stated target, so a red cell is a real alarm.
    out.push_str("<h2>Quick hits</h2>\n<div class=\"panel\"><table>\n");
    out.push_str("<thead><tr><th scope=\"col\">check</th><th scope=\"col\">target</th>");
    out.push_str("<th scope=\"col\">now</th><th scope=\"col\">state</th></tr></thead>\n<tbody>\n");
    for hit in &hits {
        let (word, class) = if hit.ok { ("ok", "ok") } else { ("gap", "bad") };
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td class=\"{}\">{}</td></tr>\n",
            escaped(hit.check),
            escaped(hit.target),
            escaped(&hit.now),
            class,
            word
        ));
    }
    out.push_str("</tbody>\n</table></div>\n");

    // The burndown: how much of the toolbox is standing, as a width rather than a reading exercise.
    out.push_str("<h2>Burndown</h2>\n<div class=\"panel\"><table>\n");
    out.push_str("<thead><tr><th scope=\"col\">state</th><th scope=\"col\">tools</th>");
    out.push_str("<th scope=\"col\">share</th></tr></thead>\n<tbody>\n");
    for (label, count, total) in &bars {
        if *count == 0 {
            continue;
        }
        let share = if *total == 0 {
            0
        } else {
            (count * 100 / total).min(100)
        };
        out.push_str(&format!(
            "<tr><td>{}</td><td>{} of {}</td>\
             <td><span class=\"bar\"><span style=\"width:{}%\"></span></span></td></tr>\n",
            escaped(label),
            count,
            total,
            share
        ));
    }
    out.push_str("</tbody>\n</table></div>\n");

    for table in &tables {
        if table.body.is_empty() {
            continue;
        }
        out.push_str(&format!("<h2>{}</h2>\n", escaped(table.title)));
        out.push_str("<div class=\"panel\"><table>\n<thead><tr>");
        for head in &table.head {
            out.push_str(&format!("<th scope=\"col\">{}</th>", escaped(head)));
        }
        out.push_str("</tr></thead>\n<tbody>\n");
        for row in &table.body {
            // The first cell names the row, so a page can link to one: `report.html#the_reflection_formula`.
            if table.anchors {
                let id = row.first().map(|cell| escaped(cell)).unwrap_or_default();
                out.push_str(&format!("<tr id=\"{id}\">"));
            } else {
                out.push_str("<tr>");
            }
            for cell in row {
                let class = if cell == "SILENT HOLE" {
                    " class=\"bad\""
                } else if cell == "atom" {
                    " class=\"muted\""
                } else {
                    ""
                };
                out.push_str(&format!("<td{class}>{}</td>", escaped(cell)));
            }
            out.push_str("</tr>\n");
        }
        out.push_str("</tbody>\n</table></div>\n");
    }

    out.push_str("</main>\n</body>\n</html>\n");
    out
}

/// One quick hit: a check, the target it is measured against, and where it stands.
///
/// Each row is a **derived** number next to a **stated** target, which is the only arrangement where a dashboard can
/// go red. A box that only prints a count cannot fail, and a box that cannot fail is decoration.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub struct Hit {
    check: &'static str,
    target: &'static str,
    now: String,
    ok: bool,
}

/// The page's styling: theme variables first, fallbacks second, so it reads in either scheme.
///
/// Three rules learned from rendering it inside the editor rather than opening it standalone:
///
/// - **`body` is left alone.** The host supplies typography, colour and outer padding; overriding `font` on `body`
///   fights the window it is drawn in, and a page that looks right standalone looks wrong in a preview.
/// - **No `position: sticky`.** A table inside `overflow-x: auto` is already a scroll container in both axes once
///   `overflow-y` computes to `auto`, so a sticky header sticks to nothing and clips instead.
/// - **An inner surface gets its own background.** The panels are meaningful surfaces, so they take the editor's
///   widget background explicitly; a transparent panel behind a translucent border reads as a misaligned box.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub const REPORT_STYLE: &str = "\
:root {
  color-scheme: dark;
  --maph-bg: var(--vscode-editor-background, #04070e);
  --maph-hdr: var(--vscode-sideBar-background, #080d18);
  --maph-panel: var(--vscode-editorWidget-background, #0b111e);
  --maph-card: var(--vscode-editorWidget-background, #0d1424);
  --maph-border: var(--vscode-widget-border, #1c2b47);
  --maph-ink: var(--vscode-editor-foreground, #e3ebf9);
  --maph-dim: var(--vscode-descriptionForeground, #8394b2);
  --maph-cyan: var(--vscode-charts-blue, #62e3ff);
  --maph-gold: var(--vscode-charts-yellow, #ffd479);
  --maph-mint: var(--vscode-charts-green, #6cf0b5);
  --maph-rose: var(--vscode-charts-red, #ff6b8b);
}
* { box-sizing: border-box; }
body { background: var(--maph-bg); color: var(--maph-ink); margin: 0;
       font-family: var(--vscode-font-family, ui-sans-serif, system-ui, -apple-system, sans-serif); }
main { max-width: 1080px; margin: 0 auto; padding: 24px 22px 56px; }
h1 { font-family: var(--vscode-editor-font-family, ui-monospace, SFMono-Regular, Menlo, monospace);
     font-size: 1.5rem; margin: 0 0 6px; letter-spacing: 0.02em; color: #fff; }
.sub { color: var(--maph-dim); margin: 0 0 22px; font-size: 0.88rem; max-width: 74ch; }
h2 { font-family: var(--vscode-editor-font-family, ui-monospace, Menlo, monospace);
     font-size: 0.74rem; text-transform: uppercase; letter-spacing: 0.11em; margin: 28px 0 10px;
     color: var(--maph-dim); font-weight: 700; padding-bottom: 6px; border-bottom: 1px solid var(--maph-border); }
.figures { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 10px; }
.stat { border: 1px solid var(--maph-border); border-radius: 11px; padding: 11px 13px; background: var(--maph-card);
        min-width: 0; overflow: hidden; }
.n { display: block; font-family: var(--vscode-editor-font-family, ui-monospace, Menlo, monospace);
     font-size: clamp(1rem, 1.35rem, 1.5rem); font-weight: 700; line-height: 1.2; color: var(--maph-gold);
     font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
.l { font-size: 0.72rem; color: var(--maph-dim); margin-top: 4px; display: block;
     font-family: var(--vscode-editor-font-family, ui-monospace, Menlo, monospace); }
.panel { overflow-x: auto; border: 1px solid var(--maph-border);
         border-radius: 12px; background: var(--maph-panel); }
table { border-collapse: collapse; width: 100%; font-size: 0.84rem; font-variant-numeric: tabular-nums; }
th, td { text-align: left; padding: 7px 11px; border-bottom: 1px solid rgba(28, 43, 71, 0.72); }
th { font-family: var(--vscode-editor-font-family, ui-monospace, Menlo, monospace);
     font-weight: 700; font-size: 0.70rem; text-transform: uppercase; letter-spacing: 0.08em;
     color: var(--maph-dim); background: var(--maph-hdr); }
tbody tr:last-child td { border-bottom: none; }
td.bad { color: var(--maph-rose); font-weight: 700; }
td.ok { color: var(--maph-mint); font-weight: 700; }
.bar { display: block; width: 100%; height: 7px; border-radius: 4px;
       background: rgba(28, 43, 71, 0.8); overflow: hidden; }
.bar span { display: block; height: 7px; border-radius: 4px;
            background: linear-gradient(90deg, var(--maph-cyan), var(--maph-gold)); }
td.muted { color: var(--maph-dim); }
code { font-family: var(--vscode-editor-font-family, ui-monospace, monospace); font-size: 0.88em;
       color: var(--maph-cyan); background: rgba(98, 227, 255, 0.08);
       padding: 1px 5px; border-radius: 4px; }
";
/// Write the report, or check it is current.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub fn report(check: bool) -> Result<(), String> {
    let rows = read_tools()?;
    let wanted = render_report(&rows);
    if check {
        let had = std::fs::read_to_string(REPORT).unwrap_or_default();
        if had != wanted {
            return Err(format!("{REPORT} is stale: run `maph report`"));
        }
        crate::cli::errors::errors(true)?;
        println!("report: {REPORT} matches the registries");
        return Ok(());
    }
    std::fs::write(REPORT, &wanted).map_err(|error| format!("writing {REPORT}: {error}"))?;
    // the error-terms page is generated by the same command, so one report writes two pages and there is no
    // thirteenth gate to keep in step with the twelve
    crate::cli::errors::errors(false)?;
    println!("report: {REPORT} written, {} byte(s)", wanted.len());
    Ok(())
}

/// Without the registries there is nothing to report, and saying so is the point.
#[cfg(not(all(feature = "registry", feature = "fuzz")))]
pub fn report(_check: bool) -> Result<(), String> {
    Err("`maph report` needs the `registry` and `fuzz` features".to_string())
}

/// The flow from one goal, **by name and with numbers on every tube**.
///
/// Written because diagnosing a claim that panicked used to mean writing a throwaway probe program and reading the
/// values by eye — the machinery knew the numbers and the person did the arithmetic. `assert!` in a `const fn` can
/// only take a `&'static str`, so the claim cannot print what it saw; this verb can.
///
/// It prints the whole graph from the goal, not just the ancestors, because the finding is usually a tube carrying
/// nothing that a reader expected to carry something, and a list of ancestors cannot show an absence.
/// How a verb that has a table to show should show it.
///
/// `Text` is for a person at a terminal; `Json` is for the agent, which parses one object instead of re-reading a
/// padded table; `Html` is the bare fragment a chat can render inline; `HtmlFile` is the same page written to disk, so
/// the bytes never have to travel through a message at all.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// the padded table, for reading
    Text,
    /// one object, for parsing
    Json,
    /// a fragment, for a chat surface to render inline
    Html,
    /// a whole page on disk, whose path is the only thing printed
    HtmlFile,
}

/// One tube in the flow, before it is rendered.
///
/// `load` is `u64` because [`DEMAND`](maph::toolbox::DEMAND) is: the share is a count of the whole ask, and
/// narrowing it to `usize` at the boundary would be a cast that can only fail on a 32-bit target.
struct Carried {
    number: usize,
    name: String,
    have: String,
    load: u64,
    needs: Vec<usize>,
}

const fn state_word(have: maph::toolbox::Have) -> &'static str {
    use maph::toolbox::Have;
    match have {
        Have::Whole => "whole",
        Have::Part => "part",
        Have::None => "none",
        Have::Refused => "refused",
    }
}

/// How far a goal's prerequisites carry, tube by tube -- or, with `--schedule`, the order to build
/// them in.
///
/// Two graphs answer to this verb: the toolbox the crate ships, and any graph handed in with
/// `--graph`. The second is what makes the demand push an instrument rather than an anecdote -- an
/// agent, or a timing pass in another repository, asks the same question about its own nodes. Both
/// settle through [`maph::structure::flow`] and print through [`show_flow`], so there is one piece
/// of arithmetic and one table. `--schedule` runs the adaptation over the same graph and prints
/// through [`show_plan`].
pub fn flow(
    goal: Option<&String>,
    graph: Option<&String>,
    schedule: bool,
    format: Format,
) -> Result<(), String> {
    if let Some(path) = graph {
        return flow_supplied(path, goal, schedule, format);
    }
    use maph::toolbox::{DEMAND, TOOLS, load_of, number_of};

    let Some(goal_name) = goal else {
        let roots: Vec<String> = TOOLS
            .iter()
            .filter(|tool| tool.needs.is_empty())
            .map(|tool| format!("{} {}", tool.number, tool.name))
            .collect();
        let why = format!("which goal? one of:\n  {}", roots.join("\n  "));
        if format == Format::Json {
            println!(
                "{}",
                super::envelope("flow", false, serde_json::Value::Null, Some(&why))
            );
        }
        return Err(why);
    };
    // a number (as `maph toolbox` uses) or a name, because both are in every reader's hands
    let number = match goal_name.parse::<usize>() {
        Ok(number) if TOOLS.iter().any(|tool| tool.number == number) => number,
        _ => match number_of(goal_name) {
            Some(number) => number,
            None => {
                let why = format!("no tool called `{goal_name}` and no tool numbered {goal_name}");
                if format == Format::Json {
                    println!(
                        "{}",
                        super::envelope("flow", false, serde_json::Value::Null, Some(&why))
                    );
                }
                return Err(why);
            }
        },
    };
    let goal_tool = &TOOLS[number - 1];

    if schedule {
        return schedule_toolbox(number, format);
    }

    let mut carrying: Vec<Carried> = Vec::new();
    let mut dead: Vec<String> = Vec::new();
    for tool in TOOLS.iter() {
        let load = load_of(number, tool.number);
        if load == 0 {
            dead.push(tool.name.to_string());
            continue;
        }
        carrying.push(Carried {
            number: tool.number,
            name: tool.name.to_string(),
            have: state_word(tool.have).to_string(),
            load,
            needs: tool.needs.to_vec(),
        });
    }
    show_flow(
        goal_tool.number,
        goal_tool.name,
        state_word(goal_tool.have),
        DEMAND,
        carrying,
        dead,
        format,
    )
}

/// One goal, one set of loads, one rendering -- whichever graph they came from.
#[allow(clippy::too_many_arguments)]
fn show_flow(
    number: usize,
    name: &str,
    have: &str,
    demand: u64,
    mut carrying: Vec<Carried>,
    dead: Vec<String>,
    format: Format,
) -> Result<(), String> {
    carrying.sort_by_key(|tube| std::cmp::Reverse(tube.load));

    match format {
        Format::Json => {
            let tubes: Vec<serde_json::Value> = carrying
                .iter()
                .map(|tube| {
                    serde_json::json!({
                        "n": tube.number,
                        "name": tube.name,
                        "have": tube.have,
                        "load": tube.load,
                        "needs": tube.needs,
                    })
                })
                .collect();
            println!(
                "{}",
                super::envelope(
                    "flow",
                    true,
                    serde_json::json!({
                        "goal": {
                            "n": number,
                            "name": name,
                            "have": have,
                        },
                        "demand": demand,
                        "carrying": tubes,
                        "dead": dead.len(),
                    }),
                    None
                )
            );
        }
        Format::Html => {
            // a fragment, not a page: the chat surface supplies the background and the outer padding
            println!(
                "{}",
                html_body(number, name, have, demand, &carrying, &dead)
            );
        }
        Format::HtmlFile => {
            let path = html_flow(number, name, have, demand, &carrying, &dead);
            // one line, so the caller learns the path and nothing else has to travel
            println!("{path}");
        }
        Format::Text => {
            println!("goal: {} {} (demand {demand})\n", number, name);
            println!(
                "{:>9}  {:<28} {:<10} {:>10}",
                "number", "node", "have", "load of ask"
            );
            for tube in &carrying {
                println!(
                    "{:>9}  {:<28} {:<10} {:>10}",
                    tube.number, tube.name, tube.have, tube.load
                );
            }
            println!(
                "\n{} tube(s) carrying, {} carrying nothing from this goal.\n\
                 `load` is the share of the ask that crosses a tube -- it is not how far along the tube is. \
                 `have` is the state; a whole tube can carry almost nothing, and the goal itself carries all of it.\n\
                 A goal's own load is the whole ask; every node that is not absorbed splits its share equally among its needs.\n\
                 A tube carrying nothing here is a dependency **this** goal does not use; another goal may rest on it.",
                carrying.len(),
                dead.len()
            );
        }
    }
    Ok(())
}

/// One build in a plan: the node, what it was carrying, and the tubes the build made unnecessary.
struct Build {
    number: usize,
    name: String,
    load: u64,
    dead: Vec<(usize, String)>,
}

/// The adaptation over the toolbox: project the table into nodes, then let the loop run.
fn schedule_toolbox(goal: usize, format: Format) -> Result<(), String> {
    use maph::toolbox::{DEMAND, TOOLS, is_built};

    let position = TOOLS
        .iter()
        .position(|tool| tool.number == goal)
        .ok_or_else(|| format!("no tool numbered {goal}"))?;
    let mut nodes: Vec<Supplied> = TOOLS
        .iter()
        .map(|tool| Supplied {
            name: tool.name.to_string(),
            built: is_built(tool),
            needs: tool
                .needs
                .iter()
                .map(|number| {
                    TOOLS
                        .iter()
                        .position(|candidate| candidate.number == *number)
                        .expect("a need names a tool")
                })
                .collect(),
            weights: Vec::new(),
        })
        .collect();

    let steps = maph::structure::flow::schedule(&mut nodes, position, DEMAND);
    let builds = steps
        .into_iter()
        .map(|step| Build {
            number: TOOLS[step.built].number,
            name: nodes[step.built].name.clone(),
            load: step.load,
            dead: step
                .dead
                .into_iter()
                .map(|at| (TOOLS[at].number, nodes[at].name.clone()))
                .collect(),
        })
        .collect();
    show_plan(goal, TOOLS[position].name, DEMAND, builds, format)
}

/// The adaptation's table: the order to build in, and what each build makes unnecessary.
fn show_plan(
    number: usize,
    name: &str,
    demand: u64,
    builds: Vec<Build>,
    format: Format,
) -> Result<(), String> {
    match format {
        Format::Json => {
            let steps: Vec<serde_json::Value> = builds
                .iter()
                .map(|build| {
                    serde_json::json!({
                        "n": build.number,
                        "name": build.name,
                        "load": build.load,
                        "dead": build
                            .dead
                            .iter()
                            .map(|(n, name)| serde_json::json!({"n": n, "name": name}))
                            .collect::<Vec<_>>(),
                    })
                })
                .collect();
            println!(
                "{}",
                super::envelope(
                    "flow",
                    true,
                    serde_json::json!({
                        "goal": { "n": number, "name": name },
                        "demand": demand,
                        "schedule": steps,
                    }),
                    None
                )
            );
        }
        Format::Html | Format::HtmlFile => {
            return Err(
                "`--schedule` has no chart yet; ask for text or `--json` instead".to_string(),
            );
        }
        Format::Text => {
            if builds.is_empty() {
                println!("{number} {name} is already whole: nothing to build.");
                return Ok(());
            }
            println!("plan: {number} {name} (demand {demand})\n");
            println!(
                "{:>5}  {:<28} {:>10}  {}",
                "step", "build", "carries", "makes unnecessary"
            );
            for (at, build) in builds.iter().enumerate() {
                let dead = if build.dead.is_empty() {
                    "--".to_string()
                } else {
                    build
                        .dead
                        .iter()
                        .map(|(n, name)| format!("{n} {name}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                println!(
                    "{:>5}  {:<28} {:>10}  {}",
                    at + 1,
                    build.name,
                    build.load,
                    dead
                );
            }
            println!(
                "\n{} step(s), and the plan leaves the goal whole. A step builds the startable node carrying \
                 the most of the ask; `makes unnecessary` is the tubes that carried before that build and \
                 carry nothing after it, **for this goal**. A node another goal rests on can still be dead \
                 here.",
                builds.len()
            );
        }
    }
    Ok(())
}

/// A graph handed in from outside: `maph flow --graph plan.json`.
///
/// The shape is the one the toolbox already has, so the same JSON writes a build plan, a timing
/// graph read off a netlist, or an agent's dependency list:
///
/// ```json
/// {"goal": 0, "nodes": [{"name": "regfile", "built": false, "needs": [1, 2], "weights": [1, 3]}, ...]}
/// ```
///
/// `goal` may be an index or a name, and the command line's own goal wins over the file's. `built`
/// is `absorbs`: a node that already satisfies the ask keeps what reaches it instead of passing it
/// on, which is the difference between a leaf of the search and a cell that has already failed.
/// `weights` is one conductance per need, in the same order; a missing entry is one, which is the
/// uniform flow.
#[derive(serde::Deserialize)]
struct Supplied {
    name: String,
    #[serde(default)]
    built: bool,
    #[serde(default)]
    needs: Vec<usize>,
    #[serde(default)]
    weights: Vec<u32>,
}

impl maph::structure::flow::Flow for Supplied {
    fn needs(&self) -> &[usize] {
        &self.needs
    }

    fn absorbs(&self) -> bool {
        self.built
    }

    fn conductance(&self, at: usize) -> u32 {
        self.weights.get(at).copied().unwrap_or(1)
    }
}

impl maph::structure::flow::Builds for Supplied {
    fn build(&mut self) {
        self.built = true;
    }
}

#[derive(serde::Deserialize)]
struct Plan {
    #[serde(default)]
    goal: Option<serde_json::Value>,
    #[serde(default)]
    demand: Option<u64>,
    nodes: Vec<Supplied>,
}

fn flow_supplied(
    path: &str,
    goal: Option<&String>,
    schedule: bool,
    format: Format,
) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|why| format!("cannot read {path}: {why}"))?;
    let plan: Plan =
        serde_json::from_str(&text).map_err(|why| format!("{path} is not a flow graph: {why}"))?;
    if plan.nodes.is_empty() {
        return Err(format!("{path} has no nodes"));
    }
    let demand = plan.demand.unwrap_or(maph::structure::flow::DEMAND);
    let index = index_of(&plan, goal)?;
    if schedule {
        let mut nodes = plan.nodes;
        let steps = maph::structure::flow::schedule(&mut nodes, index, demand);
        let builds = steps
            .into_iter()
            .map(|step| Build {
                number: step.built,
                name: nodes[step.built].name.clone(),
                load: step.load,
                dead: step
                    .dead
                    .into_iter()
                    .map(|at| (at, nodes[at].name.clone()))
                    .collect(),
            })
            .collect();
        return show_plan(index, &nodes[index].name, demand, builds, format);
    }
    let node = &plan.nodes[index];
    let loads = maph::structure::flow::ride(&plan.nodes, index, demand);

    let mut carrying: Vec<Carried> = Vec::new();
    let mut dead: Vec<String> = Vec::new();
    for (at, node) in plan.nodes.iter().enumerate() {
        if loads[at] == 0 {
            dead.push(node.name.clone());
            continue;
        }
        carrying.push(Carried {
            // the number a supplied graph reports is the index you write in `needs`, so the output
            // can be fed back in unchanged
            number: at,
            name: node.name.clone(),
            have: if node.built { "built" } else { "open" }.to_string(),
            load: loads[at],
            needs: node.needs.clone(),
        });
    }
    show_flow(
        index,
        &node.name,
        if node.built { "built" } else { "open" },
        demand,
        carrying,
        dead,
        format,
    )
}

/// The goal of a supplied graph: the command line's, then the file's, by index or by name.
fn index_of(plan: &Plan, goal: Option<&String>) -> Result<usize, String> {
    let asked = goal.map(|text| text.as_str()).or(match &plan.goal {
        Some(serde_json::Value::String(text)) => Some(text.as_str()),
        _ => None,
    });
    if let Some(text) = asked {
        if let Ok(number) = text.parse::<usize>()
            && number < plan.nodes.len()
        {
            return Ok(number);
        }
        return match plan.nodes.iter().position(|node| node.name == text) {
            Some(index) => Ok(index),
            None => Err(format!("no node called `{text}`")),
        };
    }
    match plan.goal.as_ref().and_then(serde_json::Value::as_u64) {
        Some(number) if (number as usize) < plan.nodes.len() => Ok(number as usize),
        _ => {
            let names: Vec<&str> = plan
                .nodes
                .iter()
                .filter(|node| node.needs.is_empty())
                .map(|node| node.name.as_str())
                .collect();
            Err(format!(
                "which goal? the graph names none, so one of:\n  {}",
                names.join("\n  ")
            ))
        }
    }
}

/// Write the flow as a page, and hand back the path.
///
/// Self-contained: no stylesheet, no script, no image. The bars are inline `span`s whose width is a percentage, so the
/// file opens anywhere and the numbers are the same ones the terminal printed.
fn html_flow(
    number: usize,
    name: &str,
    have: &str,
    demand: u64,
    carrying: &[Carried],
    dead: &[String],
) -> String {
    let mut rows = String::new();
    for tube in carrying {
        let percent = tube.load * 100 / demand.max(1);
        rows.push_str(&format!(
            "<tr><td class=\"n\">{}</td><td>{}</td><td class=\"s s-{}\">{}</td>\
             <td class=\"load\"><span class=\"bar\"><span style=\"width:{}%\"></span></span>{}<span class=\"pct\">{}%</span></td></tr>\n",
            tube.number,
            escape_html(&tube.name),
            tube.have,
            tube.have,
            percent,
            tube.load,
            percent
        ));
    }
    let path = maph::FLOW_PATH_IN_DOCS;
    let page = format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>maph flow — {name}</title></head><body>{}</body></html>\n",
        html_body(number, name, have, demand, carrying, dead)
    );
    if let Err(why) = std::fs::write(path, page) {
        eprintln!("maph: could not write {path}: {why}");
    }
    path.to_string()
}

/// The flow as a **fragment**, for a chat surface to render inline.
///
/// No `<html>`, no `<body>`, no background, no outer padding: the host supplies those, and a page that brought its own
/// would fight the one it was pasted into. The styles are `var(--vscode-…)` with fallbacks, so the same markup reads
/// correctly in the app and in a plain browser.
fn html_body(
    number: usize,
    name: &str,
    have: &str,
    demand: u64,
    carrying: &[Carried],
    dead: &[String],
) -> String {
    let mut rows = String::new();
    for tube in carrying {
        let percent = tube.load * 100 / demand.max(1);
        rows.push_str(&format!(
            "<tr><td class=\"n\">{}</td><td>{}</td><td class=\"s s-{}\">{}</td>\
             <td class=\"load\"><span class=\"bar\"><span style=\"width:{}%\"></span></span>{}<span class=\"pct\">{}%</span></td></tr>\n",
            tube.number,
            escape_html(&tube.name),
            tube.have,
            tube.have,
            percent,
            tube.load,
            percent
        ));
    }
    let dead_list: Vec<String> = dead.iter().map(|tool| escape_html(tool)).collect();
    format!(
        "<style>\
         .flow{{font-family:ui-sans-serif,system-ui,sans-serif;line-height:1.4;color:inherit}}\
         .flow h1{{font-size:1.05rem;margin:0 0 .25rem}}.flow p.sub{{margin:0 0 1rem;color:var(--vscode-descriptionForeground,#57606a);font-size:.85rem}}\
         .flow table{{border-collapse:collapse;width:100%;font-size:.85rem}}\
         .flow th,.flow td{{text-align:left;padding:.3rem .5rem;border-bottom:1px solid var(--vscode-widget-border,#d0d7de)}}\
         .flow th{{font-weight:600;color:var(--vscode-descriptionForeground,#57606a)}}\
         .flow td.n,.flow td.load{{text-align:right;white-space:nowrap}}\
         .flow .s{{font-variant:small-caps}}.flow .s-whole{{color:var(--vscode-charts-green,#1a7f37)}}\
         .flow .s-part{{color:var(--vscode-charts-yellow,#9a6700)}}.flow .s-none{{color:var(--vscode-descriptionForeground,#57606a)}}\
         .flow .s-refused{{color:var(--vscode-charts-red,#cf222e)}}\
         .flow .bar{{display:inline-block;width:12rem;height:.55rem;background:var(--vscode-widget-border,#d0d7de);border-radius:3px;overflow:hidden;vertical-align:middle;margin-right:.5rem}}\
         .flow .bar>span{{display:block;height:100%;background:var(--vscode-charts-blue,#0969da)}}\
         .flow .pct{{color:var(--vscode-descriptionForeground,#57606a);margin-left:.5rem;font-size:.78rem}}\
         .flow p.lg{{margin:.5rem 0 0;color:var(--vscode-descriptionForeground,#57606a);font-size:.78rem;line-height:1.35}}\
         .flow details{{margin-top:1rem;font-size:.82rem}}\
         .flow summary{{cursor:pointer;color:var(--vscode-textLink-foreground,#0969da)}}\
         </style>\n<div class=\"flow\">\
         <h1>{number} {}</h1>\n<p class=\"sub\">have <b class=\"s s-{have}\">{have}</b> · demand {demand} · {} tube(s) carrying · {} carrying nothing from this goal</p>\n\
         <table><thead><tr><th>#</th><th>tube</th><th>have</th><th>share of the ask</th></tr></thead><tbody>\n{rows}</tbody></table>\n\
         <p class=\"lg\">A bar is how much of the ask <em>crosses</em> a tube, not how far along the tube is: \
         <b>have</b> is the state, and the two are independent. A <b>whole</b> tube can carry almost nothing \
         (<i>linear algebra</i>, 1%), and the goal itself carries all of it (100%) while being <b>none</b>. \
         A tube carrying nothing here is a dependency <b>this</b> goal does not use; another goal may rest on it.</p>\n\
         <details><summary>the {} tube(s) carrying nothing toward this goal</summary><p>{}</p></details>\n</div>",
        escape_html(name),
        carrying.len(),
        dead.len(),
        dead.len(),
        dead_list.join(" · ")
    )
}

/// Escape the five characters that change meaning inside HTML text.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(all(test, feature = "fuzz"))]
mod mirrors {
    use super::*;

    /// The committed report is the example targets, not coverage of the crate's mirrors.
    ///
    /// The two figures this replaces were adjacent ("2 under the fuzzer", "12 registered"), which reads as 2 of 12
    /// coverage. The split asserts membership instead: every committed name is either a crate mirror or an example,
    /// and the examples in this file are the two `fuzz/` targets.
    #[test]
    fn the_committed_report_counts_examples_separately_from_crate_mirrors() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/report.json");
        let report = maph::fuzz::Report::load(&path)
            .expect("the committed report parses")
            .expect("the committed report exists");
        let crate_names: std::collections::HashSet<&str> =
            maph::registry::inventory::iter::<maph::registry::FuzzSpec>()
                .map(|spec| spec.name)
                .collect();
        let share = mirrors_in_report(&path);
        assert_eq!(share.registered, crate_names.len());
        assert_eq!(
            share.crate_mirrors_reported + share.example_mirrors.len(),
            report.claims.len(),
            "every committed entry is counted exactly once"
        );
        for name in &share.example_mirrors {
            assert!(
                !crate_names.contains(name.as_str()),
                "`{name}` is a crate mirror, not an example"
            );
        }
        // the specific file: two example targets, and none of them is a crate mirror
        assert_eq!(share.crate_mirrors_reported, 0);
        assert!(share.example_mirrors.iter().any(|n| n == "HasPrimeBetween"));
        assert!(
            share
                .example_mirrors
                .iter()
                .any(|n| n == "has_prime_between (attribute)")
        );
    }
}
