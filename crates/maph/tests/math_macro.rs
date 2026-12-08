//! The ideal-format declarations show up in the declaration graph.

use maph::declaration::DeclGraph;

maph_macros::math! {
    def math_helper_demo() : Nat;
    theorem math_main_demo() : Prop uses math_helper_demo;
    def math_orphan_demo() : Nat;
}

#[test]
fn the_ideal_declarations_land_in_the_graph() {
    let graph = DeclGraph::from_registry();
    let find = |name: &str| {
        graph
            .nodes()
            .iter()
            .find(|node| node.name == name)
            .unwrap_or_else(|| panic!("missing declaration {name}"))
    };

    assert!(find("math_main_demo").root, "a theorem is a root");
    assert!(
        find("math_main_demo").needs.contains(&"math_helper_demo"),
        "the theorem did not record its `uses` edge"
    );
    assert!(
        graph.orphans().contains(&"math_orphan_demo"),
        "the unreferenced definition was not reported as an orphan"
    );
    assert!(
        !graph.orphans().contains(&"math_helper_demo"),
        "the helper is reached from the theorem"
    );
}
