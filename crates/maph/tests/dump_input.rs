//! Dumps a rung's vertices as input for foreign polyhedral enumerators: cdd's `.ext` and lrs's `.ext`.
//!
//! cdd: `V-representation` with rows `1 x1 ... xd` (first column 1 = vertex).
//! lrs: `V-representation` with rows `0 x1 ... xd 1` (first 0 = vertex, last 1 = vertex).

use maph::Frac;
use maph::search::facets::{affine_coordinates, behaviours, vertex_generators};

fn text(f: &Frac) -> String {
    format!("{}/{}", f.numerator(), f.denominator())
}

#[test]
#[ignore]
fn dump() {
    let args: Vec<usize> = std::env::var("FACETS_SCENARIO")
        .unwrap_or_else(|_| "2,2,2,2".to_string())
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    let directory = std::env::var("FACETS_DUMP").unwrap_or_else(|_| "/tmp".to_string());
    let name = format!("rung-{}-{}-{}-{}", args[0], args[1], args[2], args[3]);
    let vertices = behaviours(args[0], args[1], args[2], args[3]);
    let (coordinates, dim) = affine_coordinates(&vertices);

    let mut cdd = format!(
        "{name}\nV-representation\nbegin\n {} {} rational\n",
        coordinates.len(),
        dim + 1
    );
    for row in &coordinates {
        cdd.push_str(" 1");
        for value in row {
            cdd.push(' ');
            cdd.push_str(&text(value));
        }
        cdd.push('\n');
    }
    cdd.push_str("end\n");

    let mut lrs = format!(
        "{name}\nV-representation\nbegin\n {} {} rational\n",
        coordinates.len(),
        dim + 2
    );
    for row in &coordinates {
        lrs.push_str(" 0");
        for value in row {
            lrs.push(' ');
            lrs.push_str(&text(value));
        }
        lrs.push_str(" 1\n");
    }
    lrs.push_str("end\n");

    std::fs::write(format!("{directory}/{name}.cdd.ext"), &cdd).unwrap();
    std::fs::write(format!("{directory}/{name}.lrs.ext"), lrs).unwrap();

    // SymPol: same V-representation (cdd layout, one row per line) plus the group's generators in cycle form.
    let generators = vertex_generators(args[0], args[1], args[2], args[3]);
    let cycles = |g: &[usize]| -> String {
        let mut seen = vec![false; g.len()];
        let mut parts: Vec<String> = Vec::new();
        for start in 0..g.len() {
            if seen[start] {
                continue;
            }
            let mut cycle = Vec::new();
            let mut here = start;
            while !seen[here] {
                seen[here] = true;
                cycle.push(here + 1);
                here = g[here];
            }
            if cycle.len() > 1 {
                parts.push(
                    cycle
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        parts.join(",")
    };
    let mut sympol = cdd.clone();
    sympol.push_str(&format!("permutation group\n{}\n", generators.len()));
    for g in &generators {
        sympol.push_str(&cycles(g));
        sympol.push('\n');
    }
    sympol.push_str("0\n");
    std::fs::write(format!("{directory}/{name}.sympol.ext"), sympol).unwrap();
    println!("dumped {name}: {} vertices, dim {dim}", coordinates.len());
}
