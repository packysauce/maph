//! The search verb.
//!
//! One decision, printed as three things: what it concluded, the space that conclusion is about, and the census of
//! prunes. The order matters — a verdict read before its coverage is a guess, so the coverage prints first when the
//! verdict is `none`.
//!
//! ```text
//!   $ maph search four-cycles --n 10 --target 17
//!   four-cycles: is there a four-cycle-free graph with a target of 17 edge(s)?
//!   coverage   every labelled graph on 10 vertices, edge decisions (i, j) in lex order, one branch per subset
//!   verdict    none
//!   nodes      5879524635
//!   prunes     contains_four_cycle  2,937,652,233
//!              cannot_reach_target  2,941,849,266
//!   elapsed    23.3s on 14 threads
//! ```
//!
//! The families are listed, not discovered: this is a verb that runs one enumeration per family it knows, and the
//! list is a `match` so a new family is a compile error until it is named here too.

use std::time::Duration;

use maph::search::four_cycles::{decide, survey_h1};
use maph::search::{Report, Survey, Verdict};

/// Every family the verb knows, in the order the list prints.
const FAMILIES: &[&str] = &["four-cycles", "four-cycles-h1"];

/// The question a family answers, with the decision's own numbers in it.
fn question(family: &str, n: usize, target: usize) -> String {
    match family {
        "four-cycles" => format!(
            "is there a graph on {n} vertices with no four-cycle and at least {target} edge(s)?"
        ),
        "four-cycles-h1" => format!(
            "of the four-cycle-free graphs on {n} vertices with exactly {target} edge(s), how many carry \
             two three-paths on every nonedge?"
        ),
        other => format!("(no question written for `{other}`)"),
    }
}

/// `maph search`.
pub fn search(family: Option<&str>, n: usize, target: Option<usize>) -> Result<(), String> {
    let Some(family) = family else {
        println!("search families (the space and the census are part of every answer):");
        for name in FAMILIES {
            // The listing shows each family at the sizes it was measured on.
            let (example_n, example_target) = match *name {
                "four-cycles-h1" => (10, 16),
                _ => (10, 17),
            };
            println!("  {name:<16} {}", question(name, example_n, example_target));
        }
        println!();
        println!("run one: maph search <family> --n <vertices> --target <edges>");
        return Ok(());
    };
    if !FAMILIES.contains(&family) {
        let known: Vec<&str> = FAMILIES.to_vec();
        return Err(format!(
            "no search family `{family}`; the families are {}",
            known.join(", ")
        ));
    }
    let Some(target) = target else {
        return Err(format!(
            "{family} needs --target <edges>: a decision is about one target, and an unstated one is not a decision"
        ));
    };
    let report = match family {
        "four-cycles" => decide(n, target),
        "four-cycles-h1" => {
            print_survey(&question(family, n, target), &survey_h1(n, target));
            return Ok(());
        }
        other => unreachable!("families are checked above: {other}"),
    };
    print(&question(family, n, target), &report);
    Ok(())
}

/// The three reports, in the order a reader needs them.
fn print(question: &str, report: &Report) {
    println!("search: {question}");
    if let Verdict::None = report.verdict {
        println!("coverage   {}", report.coverage.sentence());
    }
    match &report.verdict {
        Verdict::Found(edges) => {
            let degrees = report.degrees().unwrap_or_default();
            println!(
                "verdict    found · {} edge(s) · degrees {degrees:?}",
                edges.len()
            );
            let rendered: Vec<String> = edges.iter().map(|(a, b)| format!("({a},{b})")).collect();
            println!("edges      {}", rendered.join(" "));
        }
        Verdict::None => println!("verdict    none"),
    }
    println!("nodes      {}", group(report.nodes));
    for (reason, count) in report.census.rows() {
        println!("           {reason:<24} {}", group(count));
    }
    println!(
        "leaves     {} (complete assignments reached)",
        group(report.census.leaves)
    );
    println!(
        "elapsed    {} on {} thread(s)",
        seconds(report.elapsed),
        report.threads
    );
}

/// `5879524635` → `5,879,524,635`, because a ten-digit number read in one bite is a guess.
fn group(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn seconds(elapsed: Duration) -> String {
    let total = elapsed.as_secs_f64();
    if total < 1.0 {
        format!("{:.0} ms", total * 1000.0)
    } else {
        format!("{total:.1} s")
    }
}

/// A survey: the space, the count, and the split.
fn print_survey(question: &str, survey: &Survey) {
    println!("search: {question}");
    println!("coverage   {}", survey.sentence());
    println!("graphs     {}", group(survey.graphs));
    println!(
        "violating  {} (a nonedge with fewer than two three-paths)",
        group(survey.violating)
    );
    println!("satisfying {}", group(survey.satisfying()));
    println!(
        "elapsed    {} on {} thread(s)",
        seconds(survey.elapsed),
        survey.threads
    );
}
