//! The map: layers derived from the edges, shapes carrying state, and no silent node.

use proofcarry::toolbox::TOOLS;

fn map() -> String {
    // the real generated file -- a test that rendered its own copy would pass while the picture was wrong
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let path = root.join(proofcarry::TOOLBOX_MAP_IN_DOCS);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {path:?}: {error} -- run `carry codegen` first"))
}

/// Every tool appears exactly once, so the picture is the whole table and not a sample of it.
#[test]
fn every_tool_is_drawn_once() {
    let text = map();
    for tool in TOOLS {
        // the digits right after the leading `n`, and nothing looser: a prefix match would let `n3` also match
        // `n30`, which is the classic way a test like this passes for the wrong reason. Only *node* lines count,
        // not the `n30 --> n18` edges, so the shape character after the number has to be present.
        let drawn = text
            .lines()
            .filter(|line| {
                let line = line.trim_start();
                let Some(rest) = line.strip_prefix('n') else {
                    return false;
                };
                let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                if digits.parse::<usize>().ok() != Some(tool.number) {
                    return false;
                }
                // a node declaration follows the number with a shape opener; an edge follows it with a space
                matches!(
                    rest[digits.len()..].chars().next(),
                    Some('[' | '(' | '{' | '>')
                )
            })
            .count();
        assert_eq!(drawn, 1, "tool {} is drawn {drawn} times", tool.number);
    }
}

/// The layer a tool sits in is the length of its longest prerequisite chain, derived from the edges.
#[test]
fn the_layers_are_the_longest_chains() {
    let text = map();
    let mut depth = vec![0usize; TOOLS.len()];
    // the same fixpoint the generator runs, recomputed here so the picture is checked rather than trusted
    for _ in 0..=TOOLS.len() {
        for (index, tool) in TOOLS.iter().enumerate() {
            let mut want = depth[index];
            for need in tool.needs {
                want = want.max(depth[need - 1] + 1);
            }
            depth[index] = want;
        }
    }
    let deepest = depth.iter().copied().max().unwrap_or(0);
    for layer in 0..=deepest {
        assert!(
            text.contains(&format!("subgraph layer{layer}[")),
            "layer {layer} is missing from the picture"
        );
    }
    // and no layer beyond the deepest
    assert!(
        !text.contains(&format!("subgraph layer{}[", deepest + 1)),
        "the picture has a layer the arithmetic does not"
    );
}

/// The four states get four shapes, so the state survives without colour.
#[test]
fn the_shapes_carry_the_state() {
    let text = map();
    use proofcarry::toolbox::Have;

    // a stadium for whole, a hexagon for part, and a subroutine only when something is refused. The biconditional is
    // the point: asserting the refused shape unconditionally would fail on a table that has no refused tool, which is
    // the state today, and a test that cannot pass is as useless as one that cannot fail.
    assert!(text.contains("([\""), "no stadium, so 'whole' has no shape");
    assert!(text.contains("{{\""), "no hexagon, so 'part' has no shape");
    let refused_tools = TOOLS
        .iter()
        .filter(|tool| matches!(tool.have, Have::Refused))
        .count();
    assert_eq!(
        text.contains("\"]]"),
        refused_tools > 0,
        "the refused shape and the refused state disagree ({refused_tools} refused tool(s))"
    );
    assert!(text.contains(":::whole") && text.contains(":::part"));
    let untouched = TOOLS
        .iter()
        .filter(|tool| matches!(tool.have, Have::None))
        .count();
    assert_eq!(
        text.contains(":::untouched"),
        untouched > 0,
        "the untouched style and the untouched state disagree"
    );
}

/// An edge whose endpoint is not on the table would render as a phantom node, which is the one thing a picture must
/// never do.
#[test]
fn no_edge_points_at_a_node_that_is_not_drawn() {
    let text = map();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("n") {
            if let Some((from, to)) = rest.split_once(" --> n") {
                let to: usize = to.parse().unwrap_or_else(|_| panic!("bad edge: {line}"));
                assert!(
                    TOOLS.iter().any(|tool| tool.number == to),
                    "edge {from} -> {to} points at a tool that is not on the table"
                );
            }
        }
    }
}

/// The picture describes itself for a reader who cannot see it.
#[test]
fn the_map_is_described() {
    let text = map();
    assert!(text.contains("accTitle:"), "no accessible title");
    assert!(text.contains("accDescr:"), "no accessible description");
    assert!(text.starts_with("```mermaid"), "not a mermaid block");
    assert!(text.trim_end().ends_with("```"), "the block is not closed");
}
