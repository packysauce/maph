//! Draw derivations at compile time or runtime.
//!
//! Lines are in preorder: the root has depth zero, followed by its children.
//! Labels are presentation data, not evidence that a proof is valid.

use crate::derive::Derivation;
use crate::proof::{Checked, Rule, Statement, Step};

pub(crate) const GIVEN: &str = "given ";
pub(crate) const TAKE_FIRST: &str = "take first";
pub(crate) const TAKE_SECOND: &str = "take second";
pub(crate) const PAIR: &str = "pair";
pub(crate) const CHOOSE_LEFT: &str = "choose left";
pub(crate) const CHOOSE_RIGHT: &str = "choose right";
pub(crate) const CASES: &str = "consider cases (";

/// One line of a tree. `last` says whether it is the last child of its parent.
#[derive(Clone, Copy)]
pub struct Line<'a> {
    pub depth: usize,
    pub last: bool,
    pub rule: &'a str,
    pub conclusion: &'a str,
}

/// A compile-time rendering, backed by a fixed-size byte buffer.
pub struct Rendered<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> Rendered<N> {
    /// The rendered UTF-8 text, without unused buffer space.
    pub const fn as_str(&self) -> &str {
        let (used, _) = self.bytes.split_at(self.len);
        match std::str::from_utf8(used) {
            Ok(text) => text,
            Err(_) => panic!("tree rendering is not UTF-8"),
        }
    }
}

const fn append(out: &mut [u8], len: &mut usize, text: &str, write: bool) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if write {
            assert!(*len < out.len(), "tree rendering buffer is too small");
            out[*len] = bytes[i];
        }
        *len += 1;
        i += 1;
    }
}

const fn write_lines(lines: &[Line<'_>], out: &mut [u8], write: bool) -> usize {
    let mut len = 0;
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        if i == 0 {
            assert!(line.depth == 0, "tree must start at depth zero");
        } else {
            assert!(line.depth > 0, "tree has more than one root");
            assert!(line.depth <= lines[i - 1].depth + 1, "tree skips a depth");
        }
        let mut depth = 1;
        while depth < line.depth {
            let mut ancestor = i - 1;
            while lines[ancestor].depth != depth {
                assert!(ancestor > 0, "tree is missing an ancestor");
                ancestor -= 1;
            }
            append(
                out,
                &mut len,
                if lines[ancestor].last { "   " } else { "│  " },
                write,
            );
            depth += 1;
        }
        if line.depth > 0 {
            append(out, &mut len, if line.last { "└─ " } else { "├─ " }, write);
        }
        append(out, &mut len, line.rule, write);
        append(out, &mut len, " ⊢ ", write);
        append(out, &mut len, line.conclusion, write);
        append(out, &mut len, "\n", write);
        i += 1;
    }
    len
}

/// Render in a constant expression. Panics if `N` cannot hold the UTF-8 output.
///
/// ```compile_fail
/// use proofcarry::render::{const_tree, Line, Rendered};
///
/// const LINES: &[Line<'_>] = &[Line {
///     depth: 0, last: true, rule: "assume h", conclusion: "P",
/// }];
/// const TOO_SMALL: Rendered<1> = const_tree(LINES);
/// ```
pub const fn const_tree<const N: usize>(lines: &[Line<'_>]) -> Rendered<N> {
    let mut bytes = [0; N];
    let len = write_lines(lines, &mut bytes, true);
    Rendered { bytes, len }
}

/// Render the same line representation at runtime, with no fixed buffer limit.
pub fn tree(lines: &[Line<'_>]) -> String {
    let len = write_lines(lines, &mut [], false);
    let mut bytes = vec![0; len];
    write_lines(lines, &mut bytes, true);
    String::from_utf8(bytes).expect("tree rendering is UTF-8")
}

const fn proposition(
    p: &Statement<'_>,
    out: &mut [u8],
    len: &mut usize,
    write: bool,
    nested: bool,
) {
    let compound = !matches!(p, Statement::Atom(_));
    if nested && compound {
        append(out, len, "(", write);
    }
    match p {
        Statement::Atom(name) => append(out, len, name, write),
        Statement::And(a, b) | Statement::Or(a, b) => {
            proposition(a, out, len, write, true);
            append(
                out,
                len,
                if matches!(p, Statement::And(..)) {
                    " ∧ "
                } else {
                    " ∨ "
                },
                write,
            );
            proposition(b, out, len, write, true);
        }
    }
    if nested && compound {
        append(out, len, ")", write);
    }
}

const fn draw_node(
    node: &Step<'_>,
    out: &mut [u8],
    len: &mut usize,
    ancestors: &mut [bool],
    depth: usize,
    last: bool,
    write: bool,
) {
    let mut i = 1;
    while i < depth {
        append(out, len, if ancestors[i] { "   " } else { "│  " }, write);
        i += 1;
    }
    if depth > 0 {
        append(out, len, if last { "└─ " } else { "├─ " }, write);
    }
    match &node.rule {
        Rule::Given(name) => {
            append(out, len, GIVEN, write);
            append(out, len, name, write);
        }
        Rule::TakeFirst(_) => append(out, len, TAKE_FIRST, write),
        Rule::TakeSecond(_) => append(out, len, TAKE_SECOND, write),
        Rule::Pair(..) => append(out, len, PAIR, write),
        Rule::ChooseLeft(_) => append(out, len, CHOOSE_LEFT, write),
        Rule::ChooseRight(_) => append(out, len, CHOOSE_RIGHT, write),
        Rule::Cases {
            left_name,
            right_name,
            ..
        } => {
            append(out, len, CASES, write);
            append(out, len, left_name, write);
            append(out, len, " | ", write);
            append(out, len, right_name, write);
            append(out, len, ")", write);
        }
    }
    append(out, len, " ⊢ ", write);
    proposition(node.conclusion, out, len, write, false);
    append(out, len, "\n", write);
    assert!(
        depth < ancestors.len(),
        "tree rendering buffer is too small"
    );
    ancestors[depth] = last;
    match &node.rule {
        Rule::Given(_) => {}
        Rule::TakeFirst(a) | Rule::TakeSecond(a) | Rule::ChooseLeft(a) | Rule::ChooseRight(a) => {
            draw_node(a, out, len, ancestors, depth + 1, true, write);
        }
        Rule::Pair(a, b) => {
            draw_node(a, out, len, ancestors, depth + 1, false, write);
            draw_node(b, out, len, ancestors, depth + 1, true, write);
        }
        Rule::Cases {
            of, left, right, ..
        } => {
            draw_node(of, out, len, ancestors, depth + 1, false, write);
            draw_node(left, out, len, ancestors, depth + 1, false, write);
            draw_node(right, out, len, ancestors, depth + 1, true, write);
        }
    }
}

/// Render a checked symbolic proof in a constant expression.
pub const fn const_proof<const N: usize>(proof: &Checked<'_>) -> Rendered<N> {
    let mut bytes = [0; N];
    let mut ancestors = [false; N];
    let mut len = 0;
    draw_node(
        proof.root(),
        &mut bytes,
        &mut len,
        &mut ancestors,
        0,
        true,
        true,
    );
    Rendered { bytes, len }
}

fn node_count(node: &Step<'_>) -> usize {
    1 + match &node.rule {
        Rule::Given(_) => 0,
        Rule::TakeFirst(a) | Rule::TakeSecond(a) | Rule::ChooseLeft(a) | Rule::ChooseRight(a) => {
            node_count(a)
        }
        Rule::Pair(a, b) => node_count(a) + node_count(b),
        Rule::Cases {
            of, left, right, ..
        } => node_count(of) + node_count(left) + node_count(right),
    }
}

/// Render a checked symbolic proof on the host using the same drawing routine.
pub fn proof(proof: &Checked<'_>) -> String {
    let mut ancestors = vec![false; node_count(proof.root())];
    let mut len = 0;
    draw_node(
        proof.root(),
        &mut [],
        &mut len,
        &mut ancestors,
        0,
        true,
        false,
    );
    let mut bytes = vec![0; len];
    len = 0;
    draw_node(
        proof.root(),
        &mut bytes,
        &mut len,
        &mut ancestors,
        0,
        true,
        true,
    );
    String::from_utf8(bytes).expect("tree rendering is UTF-8")
}

struct OwnedLine {
    depth: usize,
    last: bool,
    rule: String,
    conclusion: String,
}

fn collect(node: &Derivation, depth: usize, last: bool, out: &mut Vec<OwnedLine>) {
    out.push(OwnedLine {
        depth,
        last,
        rule: node.rule.label(),
        conclusion: node.concludes.to_string(),
    });
    for (i, child) in node.from.iter().enumerate() {
        collect(child, depth + 1, i + 1 == node.from.len(), out);
    }
}

/// Render a runtime derivation with the same layout as [`const_tree`].
pub fn derivation(node: &Derivation) -> String {
    let mut owned = Vec::new();
    collect(node, 0, true, &mut owned);
    let lines: Vec<_> = owned
        .iter()
        .map(|line| Line {
            depth: line.depth,
            last: line.last,
            rule: &line.rule,
            conclusion: &line.conclusion,
        })
        .collect();
    tree(&lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINES: &[Line<'_>] = &[
        Line {
            depth: 0,
            last: true,
            rule: "root",
            conclusion: "P ∨ Q",
        },
        Line {
            depth: 1,
            last: false,
            rule: "left",
            conclusion: "P",
        },
        Line {
            depth: 2,
            last: true,
            rule: "leaf",
            conclusion: "lambda",
        },
        Line {
            depth: 1,
            last: true,
            rule: "right",
            conclusion: "Q",
        },
    ];
    const DRAWN: Rendered<128> = const_tree(LINES);
    const TEXT: &str = DRAWN.as_str();

    #[test]
    fn const_and_runtime_match() {
        let expected = "root ⊢ P ∨ Q\n├─ left ⊢ P\n│  └─ leaf ⊢ lambda\n└─ right ⊢ Q\n";
        assert_eq!(TEXT, expected);
        assert_eq!(tree(LINES), expected);
        assert_eq!(tree(&[]), "");
    }

    #[test]
    #[should_panic(expected = "tree rendering buffer is too small")]
    fn insufficient_buffer_is_an_error() {
        let _ = const_tree::<1>(LINES);
    }

    #[test]
    #[should_panic(expected = "tree skips a depth")]
    fn skipped_depth_is_an_error() {
        let lines = [
            Line {
                depth: 0,
                last: true,
                rule: "root",
                conclusion: "P",
            },
            Line {
                depth: 2,
                last: true,
                rule: "child",
                conclusion: "P",
            },
        ];
        tree(&lines);
    }
}
