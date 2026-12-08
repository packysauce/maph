//! The function-node marker carries its own metadata.
//!
//! The IR stores only a `FunctionData` handle; the marker is where a dialect finds the docstring, the spellings, the
//! immediate callees, and the return type.

use maph::formula::{FunctionNode, Ty};

#[test]
fn a_function_node_carries_its_own_metadata() {
    type Zeta = maph::zeta::Zeta;
    let data = Zeta::DATA;

    assert_eq!(data.name, "zeta");
    assert!(!data.doc.is_empty(), "zeta lost its docstring");
    assert!(data.arity > 0, "zeta should have arguments");
    assert!(!data.tex.is_empty(), "zeta lost its TeX spelling");
    assert!(!data.typst.is_empty(), "zeta lost its Typst spelling");
    assert_ne!(data.return_ty, Ty::Prop, "zeta is not a proposition");
    assert!(!data.calls.is_empty(), "zeta lost its immediate callees");
    assert!(!data.rules.is_empty(), "zeta lost its rules");
}
