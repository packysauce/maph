//! The function-node marker carries its own metadata.
//!
//! The IR stores only `Kind::Call(NAME)`; the marker is where a dialect finds the docstring, the spellings, the
//! immediate callees, and the return type. This test pins the generated trait impl on a real node.

use maph::formula::{FunctionNode, Ty};

#[test]
fn a_function_node_carries_its_own_metadata() {
    type Zeta = maph::zeta::Zeta;

    assert_eq!(Zeta::NAME, "zeta");
    assert!(!Zeta::DOC.is_empty(), "zeta lost its docstring");
    assert!(Zeta::ARITY > 0, "zeta should have arguments");
    assert!(!Zeta::TEX.is_empty(), "zeta lost its TeX spelling");
    assert!(!Zeta::TYPST.is_empty(), "zeta lost its Typst spelling");
    assert_ne!(Zeta::RETURN, Ty::Prop, "zeta is not a proposition");
    assert!(!Zeta::CALLS.is_empty(), "zeta lost its immediate callees");
    assert!(!Zeta::RULES.is_empty(), "zeta lost its rules");
}
