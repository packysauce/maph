//! The `maph gale` verb: exact Gale-Dual DD, No-Signaling outer-box vertex enumeration,
//! stabiliser/orbit census, Gale matrix dump, and full pairwise incidence conservation audits.
//!
//! Collapses Pebble's `--mace stab | gale-dump | audit-matrix` and NS outer-box vertex
//! enumeration into one native `maph` CLI tool backed by `maph::structure::pow2_mask::Pow2Mask`
//! and `maph::search::gale`.

use std::path::Path;

use maph::search::adm::close_facet_by_recursive_adm;
use maph::search::census;
use maph::search::gale_dd::{
    HoloPolicy, audit_checkpoint, checkpoint_classes, dump_gale_matrix,
    enumerate_ns_vertices_with_holo, gale_dual_dd_with_holo, parse_checkpoint_file,
    stabiliser_census, walk_classes,
};
use maph::search::pivot::canonical_mask_hybrid;

use super::envelope;

fn parse_holo_policy(spec: &str) -> Result<HoloPolicy, String> {
    match spec.trim().to_ascii_lowercase().as_str() {
        "auto" => Ok(HoloPolicy::Auto),
        "force" | "on" => Ok(HoloPolicy::Force),
        "off" | "none" => Ok(HoloPolicy::Off),
        other => Err(format!(
            "--holo expects `auto`, `force`, or `off`, got `{other}`"
        )),
    }
}

/// Parse a four-integer Bell scenario `sa,oa,sb,ob` (maph ordering: Alice settings/outcomes,
/// Bob settings/outcomes — e.g. `2,4,2,4` for `(2,2,4,4)` and `2,3,3,3` for Alice 2×3, Bob 3×3).
fn parse_scenario(spec: &str) -> Result<(usize, usize, usize, usize), String> {
    let parts: Vec<usize> = spec
        .split(',')
        .map(|s| {
            s.trim()
                .parse::<usize>()
                .map_err(|e| format!("scenario integer `{s}`: {e}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if parts.len() != 4 {
        return Err(format!(
            "scenario `{spec}` must have 4 comma-separated integers: sa,oa,sb,ob (e.g. 2,4,2,4)"
        ));
    }
    Ok((parts[0], parts[1], parts[2], parts[3]))
}

/// Dispatch `maph gale <action> ...`.
#[allow(clippy::too_many_arguments)]
pub fn gale(
    action: Option<&str>,
    checkpoint: Option<&str>,
    scenario: Option<&str>,
    class: Option<usize>,
    ridges_dir: Option<&str>,
    matrix: Option<&str>,
    ray_cap: usize,
    holo: &str,
    leaf_k: Option<usize>,
    out_path: Option<&str>,
    json: bool,
) -> Result<(), String> {
    let holo_policy = parse_holo_policy(holo)?;
    let Some(action) = action else {
        let help = "maph gale actions:\n\
                    \x20 stab   --checkpoint <ckpt>                         exact |Stab|, |Orbit|, total facets\n\
                    \x20 dump   --checkpoint <ckpt> --class <1-based>       exact integer Gale matrix (m k)\n\
                    \x20 solve  --matrix <gale_matrix.txt> [--ray-cap N]    exact Pow2Mask Gale-Dual DD\n\
                    \x20 ns     --scenario <sa,oa,sb,ob> [--ray-cap N]      exact No-Signaling vertices\n\
                    \x20 audit  --checkpoint <ckpt> [--ridges-dir <dir>]    exact pairwise conservation audit\n\
                    \x20 adm    --checkpoint <ckpt> --class <1-based>       recursive ADM closure [--leaf-k N]\n\
                    \x20 census --checkpoint <ckpt>                        the structural census: containment, bands, trits\n\
                    \x20 walk   --scenario <sa,oa,sb,ob> [--out <ckpt>]    exact facet classes of the local polytope\n\
                    \x20 probe  --scenario <sa,oa,sb,ob> [--ray-cap N]     count-only feasibility probe (no ray materialisation)";
        if json {
            println!(
                "{}",
                envelope(
                    "gale",
                    true,
                    serde_json::json!({
                        "actions": ["stab", "dump", "solve", "ns", "audit", "adm"],
                    }),
                    None,
                )
            );
        } else {
            println!("{help}");
        }
        return Ok(());
    };

    match action {
        "modes" => {
            // the periodic table's data verb: walk the scenario's facet
            // classes exactly, then emit each class's lit-mode spectrum —
            // the nonzero transform indices, decoded into the mode's
            // (a0, a1, b0, b1) coordinates, with the b-plane ring
            // occupancy table. The gallery and the table read this.
            let scen = scenario
                .as_deref()
                .ok_or_else(|| "`maph gale modes` requires --scenario <sa,oa,sb,ob>".to_string())?;
            let parts: Vec<usize> = scen
                .split(',')
                .filter_map(|x| x.trim().parse().ok())
                .collect();
            let [sa, oa, sb, ob] = parts.as_slice() else {
                return Err("the scenario wants four numbers".to_string());
            };
            let report = walk_classes(*sa, *oa, *sb, *ob, 100_000, HoloPolicy::Auto)?;
            let vertices = maph::search::facets::behaviours(*sa, *oa, *sb, *ob);
            let (coords, _) = maph::search::facets::affine_coordinates(&vertices);
            let mut hom_rows: Vec<Vec<maph::number::frac::Frac>> = coords
                .iter()
                .map(|x| {
                    let mut r = x.clone();
                    r.push(maph::number::frac::Frac::one());
                    r
                })
                .collect();
            let q = *ob;
            let n = vertices.len();
            let mut classes_json: Vec<String> = Vec::new();
            for (ci, class) in report.classes.iter().enumerate() {
                let ray = &report.rays[ci];
                // f(v) = <ray, hom_row(v)> over the tower's vertices
                let lit = match q {
                    2 => lit_modes::<2>(ray, &hom_rows, n, q),
                    3 => lit_modes::<3>(ray, &hom_rows, n, q),
                    4 => lit_modes::<4>(ray, &hom_rows, n, q),
                    5 => lit_modes::<5>(ray, &hom_rows, n, q),
                    6 => lit_modes::<6>(ray, &hom_rows, n, q),
                    7 => lit_modes::<7>(ray, &hom_rows, n, q),
                    8 => lit_modes::<8>(ray, &hom_rows, n, q),
                    _ => {
                        return Err(format!(
                            "the modes verb's ladder covers q = 2..8; q = {q} wants a rung added"
                        ));
                    }
                };
                classes_json.push(format!(
                    "{{\"id\": {}, \"m\": {}, \"orbit\": {}, \"lit\": {}}}",
                    class.id, class.m, class.orbit, lit
                ));
            }
            println!(
                "{{\"scenario\": \"{},{} {},{}\", \"vertices\": {}, \"classes\": [{}]}}",
                sa,
                oa,
                sb,
                ob,
                n,
                classes_json.join(", ")
            );
            Ok(())
        }
        "stab" => {
            let ckpt = checkpoint
                .ok_or_else(|| "`maph gale stab` requires --checkpoint <path>".to_string())?;
            let (g_order, rows) = stabiliser_census(Path::new(ckpt))?;
            let total_facets: usize = rows.iter().map(|r| r.orbit_size).sum();
            if json {
                let classes: Vec<_> = rows
                    .iter()
                    .map(|r| {
                        serde_json::json!({
                            "class": r.class_id,
                            "m": r.tight_count,
                            "k": r.gale_k,
                            "stab": r.stab_order,
                            "orbit": r.orbit_size,
                            "positivity": r.is_positivity,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "stab",
                            "group_order": g_order,
                            "class_count": rows.len(),
                            "total_facets": total_facets,
                            "classes": classes,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale stab: {} class(es), |G| = {}, total facets = {}",
                    rows.len(),
                    g_order,
                    total_facets
                );
                for r in &rows {
                    let tag = if r.is_positivity { " [POSITIVITY]" } else { "" };
                    println!(
                        "  Class #{:<2}: m={:<3} k={:<3} |Stab|={:<6} |Orbit|={:<8}{tag}",
                        r.class_id, r.tight_count, r.gale_k, r.stab_order, r.orbit_size
                    );
                }
            }
            Ok(())
        }
        "dump" => {
            let ckpt = checkpoint
                .ok_or_else(|| "`maph gale dump` requires --checkpoint <path>".to_string())?;
            let cid = class
                .ok_or_else(|| "`maph gale dump` requires --class <1-based id>".to_string())?;
            let text = dump_gale_matrix(Path::new(ckpt), cid)?;
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({"action": "dump", "class": cid, "matrix": text}),
                        None,
                    )
                );
            } else {
                print!("{text}");
            }
            Ok(())
        }
        "solve" => {
            let mpath =
                matrix.ok_or_else(|| "`maph gale solve` requires --matrix <path>".to_string())?;
            let raw =
                std::fs::read_to_string(mpath).map_err(|e| format!("reading {mpath}: {e}"))?;
            let mut tokens = raw.split_whitespace();
            let m: usize = tokens
                .next()
                .ok_or_else(|| "missing m in Gale matrix".to_string())?
                .parse()
                .map_err(|e| format!("parsing m: {e}"))?;
            let k: usize = tokens
                .next()
                .ok_or_else(|| "missing k in Gale matrix".to_string())?
                .parse()
                .map_err(|e| format!("parsing k: {e}"))?;
            let mut eqs = Vec::with_capacity(k);
            for r in 0..k {
                let mut row = Vec::with_capacity(m);
                for c in 0..m {
                    let v: i128 = tokens
                        .next()
                        .ok_or_else(|| format!("truncated Gale matrix at ({r},{c})"))?
                        .parse()
                        .map_err(|e| format!("matrix entry ({r},{c}): {e}"))?;
                    row.push(v);
                }
                eqs.push(row);
            }
            let res = gale_dual_dd_with_holo(m, &eqs, ray_cap, false, holo_policy)?;
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "solve",
                            "m": res.m,
                            "k": res.k,
                            "apexes": res.apexes,
                            "m_base": res.m_base,
                            "mask_bits": res.mask_words * 64,
                            "has_holo": res.has_holo,
                            "capped": res.capped,
                            "ridges": res.masks.len(),
                            "elapsed_s": res.elapsed_s,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale solve: m={} k={} (apexes={}, mBase={}, Mask{}[{}w64], holo={}) -> {} ridges{} in {:.3}s",
                    res.m,
                    res.k,
                    res.apexes,
                    res.m_base,
                    res.mask_words * 64,
                    res.mask_words,
                    if res.has_holo { "ON" } else { "OFF" },
                    res.masks.len(),
                    if res.capped { " [CAPPED]" } else { "" },
                    res.elapsed_s
                );
            }
            Ok(())
        }
        "ns" => {
            let spec = scenario.unwrap_or("2,4,2,4");
            let (sa, oa, sb, ob) = parse_scenario(spec)?;
            let summary = enumerate_ns_vertices_with_holo(sa, oa, sb, ob, ray_cap, holo_policy)?;
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "ns",
                            "scenario": [sa, oa, sb, ob],
                            "m": summary.m,
                            "dim": summary.dim,
                            "k": summary.k,
                            "total_vertices": summary.total_vertices,
                            "support_histogram": summary.support_histogram,
                            "capped": summary.capped,
                            "elapsed_s": summary.elapsed_s,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale ns ({sa},{oa},{sb},{ob}): m={} dim={} k={} -> {} extreme points{} in {:.3}s",
                    summary.m,
                    summary.dim,
                    summary.k,
                    summary.total_vertices,
                    if summary.capped { " [CAPPED]" } else { "" },
                    summary.elapsed_s
                );
                for (pop, cnt) in &summary.support_histogram {
                    println!("  support pop={pop:<3}: {cnt}");
                }
            }
            Ok(())
        }
        "audit" => {
            let ckpt = checkpoint
                .ok_or_else(|| "`maph gale audit` requires --checkpoint <path>".to_string())?;
            let audit = audit_checkpoint(Path::new(ckpt), ridges_dir.map(Path::new), ray_cap)?;
            let pass = audit.total_bad_swings == 0
                && audit.mismatches == 0
                && audit.global_same_class % 2 == 0
                && (audit.positivity_class.is_none() || audit.pos_ridges_per_facet.is_some());
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        pass,
                        serde_json::json!({
                            "action": "audit",
                            "scenario": [audit.scenario.0, audit.scenario.1, audit.scenario.2, audit.scenario.3],
                            "group_order": audit.group_order,
                            "class_count": audit.class_count,
                            "total_facets": audit.total_facets,
                            "positivity_class": audit.positivity_class,
                            "pairs_checked": audit.pairs_checked,
                            "mismatches": audit.mismatches,
                            "total_bad_swings": audit.total_bad_swings,
                            "total_rep_ridges": audit.total_rep_ridges,
                            "total_stab_orbits": audit.total_stab_orbits,
                            "global_same_class": audit.global_same_class.to_string(),
                            "global_cross_class": audit.global_cross_class.to_string(),
                            "global_to_positivity": audit.global_to_positivity.to_string(),
                            "pos_ridges_per_facet": audit.pos_ridges_per_facet.map(|x| x.to_string()),
                            "elapsed_s": audit.elapsed_s,
                        }),
                        if pass {
                            None
                        } else {
                            Some("conservation audit failed")
                        },
                    )
                );
            } else {
                println!(
                    "gale audit {:?}: {} classes, {} facets (|G| = {}) in {:.2}s",
                    audit.scenario,
                    audit.class_count,
                    audit.total_facets,
                    audit.group_order,
                    audit.elapsed_s
                );
                for c in &audit.classes {
                    if c.is_positivity {
                        println!(
                            "  Class #{:<2} [POSITIVITY]: m={:<3} |Orbit|={}",
                            c.class_id, c.tight_count, c.orbit_size
                        );
                    } else {
                        println!(
                            "  Class #{:<2}: m={:<3} k={:<3} |Orbit|={:<8} ridges={:<7} stabOrbs={:<4} bad={}",
                            c.class_id,
                            c.tight_count,
                            c.gale_k,
                            c.orbit_size,
                            c.ridge_count,
                            c.stab_orbits,
                            c.bad_swings
                        );
                    }
                }
                println!("  pairs checked        : {}", audit.pairs_checked);
                println!(
                    "  mismatches           : {} / {}",
                    audit.mismatches, audit.pairs_checked
                );
                println!("  bad/unlisted swings  : {}", audit.total_bad_swings);
                println!(
                    "  total rep ridges     : {} ({} stab-orbits)",
                    audit.total_rep_ridges, audit.total_stab_orbits
                );
                println!(
                    "  global same-class    : {} (even={})",
                    audit.global_same_class,
                    audit.global_same_class % 2 == 0
                );
                println!("  global cross-class   : {}", audit.global_cross_class);
                if let Some(per) = audit.pos_ridges_per_facet {
                    println!(
                        "  global -> positivity : {} ({} per positivity facet)",
                        audit.global_to_positivity, per
                    );
                }
                println!(
                    "  verdict              : {}",
                    if pass {
                        "CONSERVATION_PASS"
                    } else {
                        "CONSERVATION_FAIL"
                    }
                );
            }
            if pass {
                Ok(())
            } else {
                Err(format!(
                    "conservation audit failed: {} mismatch(es), {} bad swing(s)",
                    audit.mismatches, audit.total_bad_swings
                ))
            }
        }
        "group" => {
            // finish a walk from a dumped mask file: the grouping half as
            // its own process, never sharing a heap with the DD's ray pool
            let scen = scenario
                .as_deref()
                .ok_or_else(|| "`maph gale group` requires --scenario <sa,oa,sb,ob>".to_string())?;
            let dump = out_path
                .as_deref()
                .ok_or_else(|| "`maph gale group` requires --out <masks file>".to_string())?;
            let parts: Vec<usize> = scen
                .split(',')
                .map(|x| {
                    x.trim()
                        .parse::<usize>()
                        .map_err(|e| format!("--scenario part `{x}`: {e}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if parts.len() != 4 {
                return Err(format!("--scenario expects <sa,oa,sb,ob>, got `{scen}`"));
            }
            let supports = maph::search::gale_dd::read_support_masks(Path::new(dump))?;
            let report = maph::search::gale_dd::group_classes(
                parts[0], parts[1], parts[2], parts[3], &supports,
            )?;
            if let Some(out) = checkpoint.as_deref() {
                maph::search::gale_dd::write_checkpoint(
                    Path::new(out),
                    report.scenario,
                    &report.rays,
                    &report.masks,
                )?;
            }
            if json {
                let classes: Vec<_> = report
                    .classes
                    .iter()
                    .map(|c| serde_json::json!({ "class": c.id, "m": c.m, "orbit": c.orbit }))
                    .collect();
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "group",
                            "scenario": report.scenario,
                            "group_order": report.group_order,
                            "vertices": report.vertices,
                            "affine_dim": report.affine_dim,
                            "facets": report.facets,
                            "class_count": report.classes.len(),
                            "classes": classes,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale group: scenario {},{},{},{}: {} masks grouped into {} classes, \
                     {} facets, |G| = {}, {:.1}s",
                    parts[0],
                    parts[1],
                    parts[2],
                    parts[3],
                    supports.len(),
                    report.classes.len(),
                    report.facets,
                    report.group_order,
                    report.elapsed_s,
                );
                for c in &report.classes {
                    println!("  Class #{:<2}: m={:<3} orbit={}", c.id, c.m, c.orbit);
                }
                if let Some(out) = checkpoint.as_deref() {
                    println!("  checkpoint written: {out}");
                }
            }
            Ok(())
        }
        "probe" => {
            let scen = scenario
                .as_deref()
                .ok_or_else(|| "`maph gale probe` requires --scenario <sa,oa,sb,ob>".to_string())?;
            let parts: Vec<usize> = scen
                .split(',')
                .map(|x| {
                    x.trim()
                        .parse::<usize>()
                        .map_err(|e| format!("--scenario part `{x}`: {e}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if parts.len() != 4 {
                return Err(format!("--scenario expects <sa,oa,sb,ob>, got `{scen}`"));
            }
            let cap = if ray_cap == 2_000_000 {
                10_000_000
            } else {
                ray_cap
            };
            let dump = out_path.as_deref().map(Path::new);
            let probe = maph::search::gale_dd::walk_probe(
                parts[0],
                parts[1],
                parts[2],
                parts[3],
                cap,
                holo_policy,
                dump,
            )?;
            if !json {
                if let Some(d) = dump {
                    println!("  masks dumped: {}", d.display());
                }
            }
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "probe",
                            "scenario": probe.scenario,
                            "vertices": probe.vertices,
                            "affine_dim": probe.affine_dim,
                            "gale_rows": probe.gale_rows,
                            "facets": probe.facets,
                            "capped": probe.capped,
                            "elapsed_s": probe.elapsed_s,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale probe: scenario {},{},{},{}: {} vertices, affine dim {}, gale rows k={}, \
                     {} facets{}, {:.1}s",
                    parts[0],
                    parts[1],
                    parts[2],
                    parts[3],
                    probe.vertices,
                    probe.affine_dim,
                    probe.gale_rows,
                    probe.facets,
                    if probe.capped { " (RAY CAPPED)" } else { "" },
                    probe.elapsed_s,
                );
            }
            Ok(())
        }
        "walk" => {
            let scen = scenario
                .as_deref()
                .ok_or_else(|| "`maph gale walk` requires --scenario <sa,oa,sb,ob>".to_string())?;
            let parts: Vec<usize> = scen
                .split(',')
                .map(|x| {
                    x.trim()
                        .parse::<usize>()
                        .map_err(|e| format!("--scenario part `{x}`: {e}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if parts.len() != 4 {
                return Err(format!("--scenario expects <sa,oa,sb,ob>, got `{scen}`"));
            }
            let (sa, oa, sb, ob) = (parts[0], parts[1], parts[2], parts[3]);
            let cap = if ray_cap == 2_000_000 {
                10_000_000
            } else {
                ray_cap
            };
            let report = maph::search::gale_dd::walk_classes(sa, oa, sb, ob, cap, holo_policy)?;
            // the walk's checkpoint write: `--out` is the primary, but
            // `--checkpoint` writes too when `--out` is absent — the shared
            // arg struct accepts both, and silently ignoring `--checkpoint`
            // (the flag every OTHER verb uses for the checkpoint file) is a
            // trap the two-phase rework left behind
            let write_path = out_path.as_deref().or(checkpoint);
            if let Some(out) = write_path {
                maph::search::gale_dd::write_checkpoint(
                    Path::new(out),
                    report.scenario,
                    &report.rays,
                    &report.masks,
                )?;
            }
            if json {
                let classes: Vec<_> = report
                    .classes
                    .iter()
                    .map(|c| {
                        serde_json::json!({
                            "class": c.id, "m": c.m, "orbit": c.orbit,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "walk",
                            "scenario": report.scenario,
                            "group_order": report.group_order,
                            "vertices": report.vertices,
                            "affine_dim": report.affine_dim,
                            "gale_rows": report.gale_rows,
                            "facets": report.facets,
                            "capped": report.capped,
                            "elapsed_s": report.elapsed_s,
                            "class_count": report.classes.len(),
                            "classes": classes,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale walk: scenario {},{},{},{}: {} vertices, affine dim {}, gale rows k={}, \
                     {} facets in {} classes, |G| = {}, {:.1}s",
                    sa,
                    oa,
                    sb,
                    ob,
                    report.vertices,
                    report.affine_dim,
                    report.gale_rows,
                    report.facets,
                    report.classes.len(),
                    report.group_order,
                    report.elapsed_s,
                );
                for c in &report.classes {
                    println!("  Class #{:<2}: m={:<3} orbit={}", c.id, c.m, c.orbit);
                }
                if let Some(out) = out_path.as_deref() {
                    println!("  checkpoint written: {out}");
                }
            }
            Ok(())
        }
        "census" => {
            let ckpt = checkpoint
                .ok_or_else(|| "`maph gale census` requires --checkpoint <path>".to_string())?;
            let (scenario, _rays, masks) = parse_checkpoint_file(Path::new(ckpt))?;
            if masks.is_empty() {
                return Err("the checkpoint carries no certified masks".to_string());
            }
            let report = census::census(scenario, &masks);
            // the laws, verified live against the stabiliser census
            let (g_order, rows) = stabiliser_census(Path::new(ckpt))?;
            let mut corank_law = true;
            let mut orbit_law = true;
            let mut coranks: Vec<i64> = Vec::new();
            for r in &rows {
                let row = report.classes.iter().find(|c| c.id == r.class_id);
                if let Some(c) = row {
                    if c.m != r.tight_count {
                        corank_law = false;
                    }
                    coranks.push(r.tight_count as i64 - r.gale_k as i64);
                }
                if r.stab_order * r.orbit_size != g_order {
                    orbit_law = false;
                }
            }
            coranks.sort_unstable();
            coranks.dedup();
            let corank_constant = corank_law && coranks.len() == 1;
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "census",
                            "scenario": scenario,
                            "group_order": g_order,
                            "class_count": report.classes.len(),
                            "corank_law": corank_law,
                            "orbit_stabiliser_law": orbit_law,
                            "classes": report.classes,
                            "contains": report.contains,
                            "phase_alphabet_a": report.phase_alphabet_a,
                            "phase_alphabet_b": report.phase_alphabet_b,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale census: {} classes, |G| = {}, corank law {} (m-k = {}), orbit-stabiliser law {}",
                    report.classes.len(),
                    g_order,
                    if corank_constant { "HOLDS" } else { "BROKEN" },
                    coranks.first().copied().unwrap_or(-1),
                    if orbit_law { "HOLDS" } else { "BROKEN" },
                );
                println!(
                    "  aggregates (contain other classes up to 2 bits): {}",
                    report
                        .contains
                        .iter()
                        .map(|(id, n)| format!("#{id} x{n}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                println!(
                    "  phase alphabet: {} + {} discriminating blocks (a/b coordinates)",
                    report.phase_alphabet_a.len(),
                    report.phase_alphabet_b.len(),
                );
                println!(
                    "  {:>4} {:>4} {:>6} {:>8} {:>8} {:>6}",
                    "cls", "m", "cover", "close-a", "close-b", "phase"
                );
                for c in &report.classes {
                    println!(
                        "  {:>4} {:>4} {:>6} {:>8} {:>8} {:>6}",
                        format!("#{}", c.id),
                        c.m,
                        c.cover,
                        format!("{:.2}", c.trit_a.closure()),
                        format!("{:.2}", c.trit_b.closure()),
                        c.phase_cells,
                    );
                }
            }
            Ok(())
        }
        "adm" => {
            let ckpt = checkpoint
                .ok_or_else(|| "`maph gale adm` requires --checkpoint <path>".to_string())?;
            let cid =
                class.ok_or_else(|| "`maph gale adm` requires --class <1-based id>".to_string())?;
            let leaf = leaf_k.unwrap_or(32);
            let (scenario, _coords, _hom_rows, _dim, classes) =
                checkpoint_classes(Path::new(ckpt))?;
            if cid == 0 || cid > classes.len() {
                return Err(format!("class_id {cid} out of range 1..={}", classes.len()));
            }
            let (sa, oa, sb, ob) = scenario;
            let known: Vec<(usize, Vec<u64>)> = classes
                .iter()
                .enumerate()
                .map(|(i, (_, mask))| (i + 1, canonical_mask_hybrid(sa, oa, sb, ob, mask)))
                .collect();
            let (ray, _mask) = &classes[cid - 1];
            let report = close_facet_by_recursive_adm(sa, oa, sb, ob, leaf, ray, &known);
            if json {
                println!(
                    "{}",
                    envelope(
                        "gale",
                        true,
                        serde_json::json!({
                            "action": "adm",
                            "class": cid,
                            "leaf_k": leaf,
                            "stab_order": report.stab_order,
                            "ridge_orbits": report.ridge_orbits,
                            "total_ridges": report.total_ridges,
                            "max_ridge_verts": report.max_ridge_verts,
                            "max_sub_gale_k": report.max_sub_gale_k,
                            "classes_hit": report.classes_hit,
                            "unlisted": report.unlisted.len(),
                            "truncated": report.truncated,
                        }),
                        None,
                    )
                );
            } else {
                println!(
                    "gale adm: class #{cid}, |Stab| = {}, ridge orbits = {}, total ridges = {}, max |R| = {}, leaf k = {}",
                    report.stab_order,
                    report.ridge_orbits,
                    report.total_ridges,
                    report.max_ridge_verts,
                    report.max_sub_gale_k
                );
                let hits = if report.classes_hit.is_empty() {
                    "-".to_string()
                } else {
                    report
                        .classes_hit
                        .iter()
                        .map(|c| c.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                println!("  classes hit          : {hits}");
                println!("  unlisted facets      : {}", report.unlisted.len());
                if report.truncated {
                    println!("  TRUNCATED (a leaf exceeded the cap)");
                }
            }
            Ok(())
        }
        other => Err(format!(
            "unknown `maph gale` action `{other}`; expected stab, dump, solve, ns, audit, or adm"
        )),
    }
}

/// One class ray's lit modes, decoded: the transform's nonzero indices
/// as `[index, a0, a1, b0, b1, b_radius_squared]` tuples — the JSON the
/// gallery and the periodic table read. The dot, the transform, and the
/// decode are the witnesses' own machinery, generic over the rung.
pub fn lit_modes<const Q: usize>(
    ray: &[i128],
    hom_rows: &[Vec<maph::number::frac::Frac>],
    n: usize,
    q: usize,
) -> String {
    use maph::number::frac::Frac;
    use maph::search::cyclo::{Cyclo, transform4d};
    let zeta = Cyclo::<Q>::root();
    let mut f: Vec<Cyclo<Q>> = Vec::with_capacity(n);
    for row in hom_rows {
        let mut s = 0i128;
        for (r, x) in ray.iter().zip(row.iter()) {
            s += r * x.numerator();
        }
        f.push(Cyclo::<Q>::from_frac(Frac::new(s, 1)));
    }
    let fwd = transform4d(&f, zeta);
    let mut tuples: Vec<String> = Vec::new();
    for (mi, e) in fwd.iter().enumerate() {
        if e.coeffs.iter().all(|c| c.is_zero()) {
            continue;
        }
        let a0 = (mi / (q * q)) % 2;
        let a1 = mi / (q * q * 2);
        let b0 = mi % q;
        let b1 = (mi / q) % q;
        let nb = |k: usize| k.min(q - k);
        let br2 = nb(b0) * nb(b0) + nb(b1) * nb(b1);
        tuples.push(format!("[{}, {}, {}, {}, {}, {}]", mi, a0, a1, b0, b1, br2));
    }
    format!("[{}]", tuples.join(", "))
}
