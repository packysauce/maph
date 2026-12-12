//! One step of Maxwell's equations, written as a maph node graph and iterated by this host.
//!
//! # Why the loop is not in the graph
//!
//! A [`Graph`] can only point backwards, and `TheNumberingExistsExactlyWhenThereIsNoCycle` is the claim that says a
//! numbering — and therefore a picture — exists exactly when there is no cycle. An electromagnetic field is a thing
//! that evolves, so the **step** is the graph and the *repetition* is the host. That is not a limitation worked
//! around; it is the split a shader already has between its expression and its frame counter.
//!
//! # The arithmetic
//!
//! Maxwell's equations in one dimension, on a Yee grid with the Courant number at 1:
//!
//! ```text
//! B'[i] = B[i] + (E[i+1] - E[i])      then      E'[i] = E[i] + (B'[i] - B'[i-1])
//! ```
//!
//! The second line reads the **new** `B`, which is what makes the scheme a leapfrog and not a Jacobi update — the
//! simultaneous version of these same two differences is unconditionally unstable, and blowing up is how you find
//! that out. At this Courant number the pair is exact: a pulse crosses one cell per step with no dispersion.
//!
//! Each line is one graph, and both lines are the same graph:

use std::path::PathBuf;

use maph::nodegraph::{Add, Graph, Multiply, Source, ToNodeKind, blender};

/// The three nodes shared by both passes: `result = previous + (next - here)`.
///
/// ```text
/// 0 multiply  a ← here,    b ← -1   -> -here
/// 1 add       a ← next,    b ← 0    -> next - here      (the difference)
/// 2 add       a ← previous, b ← 1   -> previous + (next - here)
/// ```
///
/// Node 0's `a`, node 1's `a` and node 2's `a` are free: they are the host's registers, and which array feeds them
/// is the only thing a pass changes.
pub fn advance() -> Graph {
    let mut graph = Graph::default();
    let negate = graph.push_kind(Multiply::KIND);
    let difference = graph.push_kind(Add::KIND);
    let result = graph.push_kind(Add::KIND);
    graph
        .feed(negate, "b", Source::Fixed(-1))
        .expect("a constant is not a link");
    for (to, from) in [(difference, negate), (result, difference)] {
        graph
            .feed(
                to,
                "b",
                Source::Back {
                    node: from,
                    port: 0,
                },
            )
            .expect("a pass is a chain, so every link points backwards");
    }
    graph
}

/// The values one cell's pass reads, in the order the free sockets take them.
#[derive(Clone, Copy)]
pub struct Registers {
    /// `here`: this cell's own value.
    pub here: f32,
    /// `next`: the neighbour the difference reaches for — `E[i+1]` in the first pass, `B'[i-1]` in the second.
    pub next: f32,
    /// `previous`: the field being advanced.
    pub previous: f32,
}

/// The host's half of the interface: which register each free socket reads.
fn register(node: u32, socket: &str, registers: Registers) -> Option<f32> {
    if socket != "a" {
        return None;
    }
    Some(match node {
        0 => registers.here,
        1 => registers.next,
        2 => registers.previous,
        _ => return None,
    })
}

/// Evaluate the whole graph for one cell, in numbered order — the order a graph with a numbering always has.
pub fn evaluate(graph: &Graph, registers: Registers) -> Vec<f32> {
    let mut values: Vec<f32> = Vec::with_capacity(graph.nodes().len());
    for (index, node) in graph.nodes().iter().enumerate() {
        let index = index as u32;
        let value = {
            let operand = |socket: &str| -> f32 {
                if let Some(value) = register(index, socket, registers) {
                    return value;
                }
                match node
                    .inputs
                    .iter()
                    .find(|input| input.name == socket)
                    .map(|input| &input.source)
                {
                    Some(Source::Back { node, .. }) => values[*node as usize],
                    Some(Source::Fixed(value)) => *value as f32,
                    None => 0.0,
                }
            };
            match node.kind.as_str() {
                "add" => operand("a") + operand("b"),
                "multiply" => operand("a") * operand("b"),
                other => panic!("this host does not evaluate `{other}`"),
            }
        };
        values.push(value);
    }
    values
}

/// One pass over the grid: `previous[i] + (next[i] - here[i])`, evaluated through the graph.
fn pass(graph: &Graph, here: &[f32], next: &[f32], previous: &[f32]) -> Vec<f32> {
    (0..here.len())
        .map(|cell| {
            evaluate(
                graph,
                Registers {
                    here: here[cell],
                    next: next[cell],
                    previous: previous[cell],
                },
            )[2]
        })
        .collect()
}

/// What the run produced: one row of `E` and one of `B` per step.
pub struct Run {
    /// The electric field, one row per step, `cells` wide.
    pub e: Vec<Vec<f32>>,
    /// The magnetic field, the same shape.
    pub b: Vec<Vec<f32>>,
}

/// Step a Gaussian pulse through `cells` cells for `steps` steps, on a ring.
///
/// Periodic boundaries are the interesting picture: the pulse goes round and comes back, and the illustration is the
/// diagonal it draws. An absorbing edge would need a sponge layer, which is more nodes than this demo is about.
pub fn run(steps: usize, cells: usize) -> Run {
    let graph = advance();
    let mut e = vec![0.0f32; cells];
    let mut b = vec![0.0f32; cells];
    let centre = cells as f32 * 0.25;
    for (index, slot) in e.iter_mut().enumerate() {
        let x = index as f32 - centre;
        *slot = (-x * x / 18.0).exp();
    }
    let shift_right = |values: &[f32]| -> Vec<f32> {
        (0..cells).map(|cell| values[(cell + 1) % cells]).collect()
    };
    let shift_left = |values: &[f32]| -> Vec<f32> {
        (0..cells)
            .map(|cell| values[(cell + cells - 1) % cells])
            .collect()
    };
    let mut run = Run {
        e: Vec::with_capacity(steps),
        b: Vec::with_capacity(steps),
    };
    for _ in 0..steps {
        run.e.push(e.clone());
        run.b.push(b.clone());
        // B first, from the old E: `here = E[i]`, `next = E[i+1]`, so the graph computes `B + (E[i+1] - E[i])`.
        b = pass(&graph, &e, &shift_right(&e), &b);
        // Then E from the **new** B: `here = B[i-1]`, `next = B[i]`, so the same graph computes the *same* sign of
        // the difference. Feeding it `here = B[i]` would negate the pass, and the von Neumann symbol
        // `(1 - z⁻¹)(z - 1)` is `-4 sin²(k/2)` — a trace in `[-2, 2]` — only when both differences point the same way.
        e = pass(&graph, &shift_left(&b), &b, &e);
    }
    run
}

/// The largest absolute value in a row — the amplitude the stability check watches.
pub fn peak(row: &[f32]) -> f32 {
    row.iter().map(|value| value.abs()).fold(0.0, f32::max)
}

/// Draw the run as a space-time picture: cell across, step down, `E` in red-blue and `B` in green.
///
/// Each cell-step is a 2x2 block, because a one-pixel line at this size is a thumbnail artefact rather than a
/// picture: the slope *is* the wave's speed, so it has to survive being looked at.
fn picture(run: &Run, field: &[Vec<f32>]) -> (u32, u32, Vec<u8>) {
    const SCALE: u32 = 2;
    let steps = run.e.len().max(1) as u32;
    let cells = run.e.first().map(Vec::len).unwrap_or(1).max(1) as u32;
    let amplitude = field
        .iter()
        .map(|row| peak(row))
        .fold(0.0f32, f32::max)
        .max(1e-6);
    let mut pixels = Vec::with_capacity((cells * steps * SCALE * SCALE * 4) as usize);
    for row in field {
        let mut line = Vec::with_capacity((cells * SCALE * 4) as usize);
        for value in row {
            // A pulse that has split is at half amplitude, so a linear map draws it dim; the curve lifts the middle
            // without moving the ends, and the sign is the field's direction either way.
            let level = (value / amplitude).clamp(-1.0, 1.0);
            let level = level.signum() * level.abs().powf(0.6);
            let positive = level.max(0.0);
            let negative = (-level).max(0.0);
            let pixel = [
                (32.0 + 223.0 * positive) as u8,
                (32.0 + 60.0 * positive + 140.0 * negative) as u8,
                (32.0 + 223.0 * negative) as u8,
                255,
            ];
            for _ in 0..SCALE {
                line.extend_from_slice(&pixel);
            }
        }
        for _ in 0..SCALE {
            pixels.extend_from_slice(&line);
        }
    }
    (cells * SCALE, steps * SCALE, pixels)
}

/// `em` — the verb the host answers to.
pub fn command(arguments: Vec<String>) -> Result<(), String> {
    let mut steps = 512usize;
    let mut cells = 512usize;
    let mut out = PathBuf::from("out");
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--steps" => {
                steps = arguments
                    .next()
                    .ok_or("`--steps` needs a number")?
                    .parse()
                    .map_err(|_| "`--steps` is not a number")?;
            }
            "--cells" => {
                cells = arguments
                    .next()
                    .ok_or("`--cells` needs a number")?
                    .parse()
                    .map_err(|_| "`--cells` is not a number")?;
            }
            "--out" => {
                out = PathBuf::from(arguments.next().ok_or("`--out` needs a directory")?);
            }
            other => {
                return Err(format!(
                    "unknown option `{other}`; try `--steps`, `--cells`, `--out`"
                ));
            }
        }
    }
    if steps == 0 || cells < 4 {
        return Err("a run needs at least one step and four cells".to_string());
    }

    let graph = advance();
    let run = run(steps, cells);
    let amplitude = run.e.iter().map(|row| peak(row)).fold(0.0f32, f32::max);

    let (width, height, pixels) = picture(&run, &run.e);
    let e_path = out.join("em_e.png");
    crate::render::write_png(width, height, &pixels, &e_path)?;
    let (width, height, pixels) = picture(&run, &run.b);
    let b_path = out.join("em_b.png");
    crate::render::write_png(width, height, &pixels, &b_path)?;

    // The same step, spelled for Blender: the canvas can open it and the extension can build it.
    let spelled = graph
        .spelled(blender::idname)
        .map_err(|why| format!("the step could not be spelled: {why}"))?;
    let json_path = out.join("em_step.json");
    let json = serde_json::to_string_pretty(&spelled)
        .map_err(|why| format!("the step did not serialise: {why}"))?;
    std::fs::write(&json_path, json).map_err(|why| format!("{}: {why}", json_path.display()))?;

    println!("electromagnetic field, one graph step per iteration");
    println!("  grid        {cells} cells, {steps} steps, periodic");
    println!(
        "  nodes       {} per pass (2 add, 1 multiply), two passes per step",
        graph.nodes().len()
    );
    println!("  amplitude   {amplitude:.4} (a bounded run is the stability check)");
    println!("  E           {}", e_path.display());
    println!("  B           {}", b_path.display());
    println!("  step        {}", json_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use maph::nodegraph::{KINDS, points_backwards};

    use super::*;

    /// The step is a chain: every link points backwards, which is the condition under which a picture exists.
    #[test]
    fn the_step_is_a_chain() {
        let graph = advance();
        let links: Vec<(u32, u32)> = graph
            .nodes()
            .iter()
            .enumerate()
            .flat_map(|(to, node)| {
                node.inputs
                    .iter()
                    .filter_map(move |input| match input.source {
                        Source::Back { node: from, .. } => Some((from, to as u32)),
                        Source::Fixed(_) => None,
                    })
            })
            .collect();
        assert_eq!(links.len(), 2, "two links: a difference, then a sum");
        assert!(points_backwards(&links), "a forward link: {links:?}");
        assert!(
            graph
                .nodes()
                .iter()
                .all(|node| KINDS.iter().any(|kind| kind.name == node.kind)),
            "every node is a kind this crate declares"
        );
    }

    /// The index of the largest magnitude, keeping the later one on a tie.
    fn peak_at(row: &[f32]) -> usize {
        row.iter()
            .enumerate()
            .max_by(|left, right| left.1.abs().total_cmp(&right.1.abs()))
            .map(|(index, _)| index)
            .unwrap_or(0)
    }

    /// At this Courant number the scheme is exact: a pulse in `E` splits into two, each moving one cell per step.
    #[test]
    fn a_pulse_moves_one_cell_per_step() {
        let cells = 128usize;
        let steps = 24usize;
        let run = run(steps, cells);

        // An `E` bump with `B = 0` splits into two equal movers; on a tie the search keeps the later index, which is
        // the right-going one, so the distance is positive and exactly one cell per step.
        let start = peak_at(&run.e[0]);
        let end = peak_at(&run.e[steps - 1]);
        assert_eq!(
            (end + cells - start) % cells,
            steps,
            "the right mover crossed from {start} to {end} in {steps} steps"
        );
    }

    /// The run is bounded: the amplitude stays at the initial peak rather than growing.
    #[test]
    fn the_field_stays_bounded() {
        let run = run(400, 256);
        let amplitude = run.e.iter().map(|row| peak(row)).fold(0.0, f32::max);
        assert!(
            amplitude <= 1.05,
            "the amplitude grew to {amplitude}, so the update is unstable"
        );
    }
}
