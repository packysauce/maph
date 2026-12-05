//! Reporting.

use super::*;

pub fn print_refusals(products: &transcribe::Products) {
    for (claim, why) in &products.refused {
        println!("refused: {claim} — {why}");
    }
    // A refusal is a claim in the sheet with no receipt, and a line nobody counts is a line nobody acts on. This is
    // the same shape as `carry rules`: the gap is a number, printed every time, so it cannot grow quietly.
    let carried = products
        .examples
        .iter()
        .flat_map(|example| example.routes.iter().map(move |_| &example.name))
        .count();
    println!(
        "\n{} of {} claim(s) in the sheet have a receipt; {} refused",
        carried,
        carried + products.refused.len(),
        products.refused.len()
    );
}

pub fn print_coverage(products: &transcribe::Products, report: &breakit::Report) {
    println!(
        "\n  {:<20} {:<16} {:<7} {:<8} fingerprint",
        "example", "routes", "built", "killed"
    );
    for example in &products.examples {
        let routes = example
            .routes
            .iter()
            .map(|r| r.name())
            .collect::<Vec<_>>()
            .join(",");

        let mut killed = 0;
        let mut expected = 0;
        let mut built = true;
        for route in &example.routes {
            let owner = format!("{}_{}", example.name, route.name());
            let (k, e) = report.killed_for(&owner);
            killed += k;
            expected += e;
            built &= report.control_ok_for(&owner);
        }

        let killed_shown = format!("{killed}/{expected}");
        println!(
            "  {:<20} {:<16} {:<7} {:<8} {:016x}",
            example.name,
            routes,
            if built { "ok" } else { "BROKEN" },
            killed_shown,
            example.fingerprint as u64
        );
    }

    let (killed, expected) = report.killed();
    let toothless = report.toothless();
    println!(
        "\n{killed}/{expected} broken variants killed; {} toothless",
        toothless.len()
    );
}

/// The analytic toolbox as a graph: what is built, what is one edge away, and what an edge would unlock.
pub fn toolbox_graph(goal: Option<&str>) -> Result<(), String> {
    use maph::toolbox::{
        Have, TOOLS, frontier_size, is_blocked, is_built, is_partial, is_refused, is_startable,
        on_the_frontier, reachable_after,
    };

    // the table is for reading, so prerequisites are names rather than numbers: a column of `16, 11, 36`
    // forces a second lookup for every row, which is the whole cost the table exists to remove
    println!(
        "{:<3} {:<24} {:<8} {:<14} prereqs",
        "#", "tool", "have", "state"
    );
    let mut whole = 0usize;
    let mut part = 0usize;
    for tool in TOOLS.iter() {
        match tool.have {
            Have::Whole => whole += 1,
            Have::Part => part += 1,
            Have::Refused => {}
            Have::None => {}
        }
        // a half-built tool can still be blocked, and saying only "part" hides that -- which is how the
        // missing edges out of `limits` went unnoticed for a whole session
        // The words are the **declared** ones from the attribute, not a reporter's adjective: `have` is the author's
        // statement of how much of the tool is here, and "built" would claim a measurement nobody made.
        let state = if is_built(tool) {
            "whole"
        } else if is_refused(tool) {
            "refused"
        } else if is_partial(tool) && is_blocked(tool) {
            "part, blocked"
        } else if is_partial(tool) {
            "part, ready"
        } else if on_the_frontier(tool) {
            "none, frontier"
        } else {
            "none, blocked"
        };
        let needs = if tool.needs.is_empty() {
            "-".to_string()
        } else {
            tool.needs
                .iter()
                .map(|number| {
                    let prerequisite = TOOLS
                        .iter()
                        .find(|other| other.number == *number)
                        .map_or("<missing>", |other| other.name);
                    format!("{number} {prerequisite}")
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let have = match tool.have {
            Have::Whole => "whole",
            Have::Part => "part",
            Have::Refused => "REFUSED",
            Have::None => "none",
        };
        println!(
            "{:<3} {:<24} {:<8} {:<14} {}",
            tool.number, tool.name, have, state, needs
        );
    }

    let blocked = TOOLS.iter().filter(|tool| is_blocked(tool)).count();
    let refused = TOOLS.iter().filter(|tool| is_refused(tool)).count();
    println!();
    println!(
        "{whole} whole, {part} part, {} not started; {} on the frontier, {blocked} blocked, {refused} refused",
        TOOLS.len() - whole - part - refused,
        frontier_size()
    );
    // the leverage of everything unfinished, split by whether a session could start it today
    let mut startable: Vec<(usize, usize, &str, bool)> = Vec::new();
    let mut waiting: Vec<(usize, usize, &str, bool)> = Vec::new();
    for tool in TOOLS.iter().filter(|tool| !is_built(tool)) {
        let entry = (
            reachable_after(tool.number),
            tool.number,
            tool.name,
            is_partial(tool),
        );
        if is_startable(tool) {
            startable.push(entry);
        } else {
            waiting.push(entry);
        }
    }
    startable.sort_by(|left, right| right.cmp(left));
    waiting.sort_by(|left, right| right.cmp(left));

    println!();
    println!("startable now, by what finishing one brings in a chain:");
    for (brings, number, name, partial) in &startable {
        let note = if *partial { "  (part)" } else { "" };
        println!("  {number:>2} {name:<24} {brings}{note}");
    }
    println!();
    println!("waiting on those, by what finishing one would then bring:");
    for (brings, number, name, _) in &waiting {
        println!("  {number:>2} {name:<24} {brings}");
    }

    // the slime mold: push one unit of demand at a goal and see which tubes carry it. The goal is an
    // argument and not a constant, because the graph has no goal of its own -- see
    // toolbox::TheGraphHasNoGoalOfItsOwn.
    use maph::toolbox::{DEMAND, dead_tubes, heaviest_startable, load_for};
    // With no goal there is no answer, and the honest default is to say so and show the menu: the graph
    // has no goal of its own, so choosing one is the reader's first job, not ours.
    let goal = match goal {
        None => {
            // The advice is worth printing once per *destination*, not once per goal: when the frontier is
            // empty every goal says "finish a half-built one", and a column repeating that 29 times is noise.
            // So the map is inverted -- one row per busiest-buildable tool, with the goals that want it.
            let goals: Vec<usize> = TOOLS
                .iter()
                .filter(|tool| !is_built(tool))
                .map(|tool| tool.number)
                .collect();
            let mut groups: Vec<(usize, String, Vec<usize>)> = Vec::new();
            for number in &goals {
                let heaviest = heaviest_startable(*number).unwrap_or(0);
                let name = if heaviest == 0 {
                    "nothing buildable".to_string()
                } else {
                    TOOLS[heaviest - 1].name.to_string()
                };
                match groups.iter_mut().find(|group| group.0 == heaviest) {
                    Some(group) => group.2.push(*number),
                    None => groups.push((heaviest, name, vec![*number])),
                }
            }
            groups.sort_by_key(|group| std::cmp::Reverse(group.2.len()));
            let advice = if groups
                .iter()
                .all(|group| group.0 != 0 && is_partial(&TOOLS[group.0 - 1]))
            {
                "finish a part one"
            } else if groups.iter().any(|group| group.0 == 0) {
                "some goals have no path from what is buildable"
            } else {
                "mixed: see the state column above"
            };
            println!(
                "no goal given, so the graph has no goal of its own. For every goal that is not `whole` the next move is the same shape: {advice}."
            );
            println!(
                "{:<24} {:<6} which goals want it",
                "busiest buildable", "goals"
            );
            for (heaviest, name, goals) in &groups {
                let label = if *heaviest == 0 {
                    name.clone()
                } else {
                    format!("{heaviest} {name}")
                };
                let listed = goals
                    .iter()
                    .map(|number| number.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                println!("{label:<24} {:<6} {listed}", goals.len());
            }
            println!("\npass a number to see that goal's flow: carry toolbox 14");
            return Ok(());
        }
        Some(text) => text
            .parse::<usize>()
            .map_err(|_| format!("`{text}` is not a tool number"))?,
    };
    if goal < 1 || goal > TOOLS.len() {
        return Err(format!("tool {goal} is not on the table"));
    }
    let load = load_for(goal);
    let mut carrying: Vec<(u64, usize, &str)> = TOOLS
        .iter()
        .enumerate()
        .filter(|(_, tool)| load[tool.number - 1] > 0)
        .map(|(_, tool)| (load[tool.number - 1], tool.number, tool.name))
        .collect();
    carrying.sort_by(|left, right| right.cmp(left));
    println!();
    println!(
        "the flow toward {} ({goal}), in thousandths of the ask:",
        TOOLS[goal - 1].name
    );
    for (dropped, number, name) in &carrying {
        let thousandths = dropped * 1000 / DEMAND;
        let state = if is_built(&TOOLS[number - 1]) {
            "built, absorbs"
        } else if is_startable(&TOOLS[number - 1]) {
            "startable"
        } else {
            "blocked"
        };
        println!("  {number:>2} {name:<24} {thousandths:>4}  {state}");
    }
    println!("  {} tube(s) carry nothing and would die", dead_tubes(goal));
    match heaviest_startable(goal) {
        Some(number) => println!("  heaviest startable: {number} {}", TOOLS[number - 1].name),
        None => println!("  nothing startable carries demand toward the goal"),
    }
    Ok(())
}
