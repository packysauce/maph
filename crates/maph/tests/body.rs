//! The body builder: handles in, a typed graph out.

use maph::body::{Body, Value};
use maph::lower::{Emit, EmitError, Glsl};
use maph::operators::OPS;

/// Camera, point at, fire: the graph is the closure.
#[test]
fn a_camera_fires_a_ray_at_a_plane_as_a_graph() {
    let mut b = Body::new();
    let eye = b.parameter("eye", "PGA3:t");
    let target = b.parameter("target", "PGA3:t");
    let ray = b.join(eye, target); // dual(dual eye ∧ dual target): four nodes
    let wall = b.plane(0, 0, 1, -5); // z = 5: one node
    let hit = b.wedge(ray, wall); // line ∧ plane: one node
    let graph = b.build(hit);

    assert!(graph.ill_typed().is_none(), "{:?}", graph.ill_typed());
    assert!(graph.is_acyclic());
    assert_eq!(graph.len(), 6);
    assert_eq!(graph.output, 5);
    assert_eq!(graph.parameters.len(), 2);
    assert_eq!(graph.parameters[0].name, "eye");
    assert_eq!(graph.parameters[0].algebra, "PGA3:t");
    assert_eq!(graph.parameters[1].name, "target");
    // every node is a PGA3 row, and the root is the meet, a point
    assert!(graph.op.iter().all(|op| op.algebra == "PGA3"));
    assert_eq!(graph.node(graph.output).op.name, "wedge");
    assert_eq!(graph.node(graph.output).op.output, "PGA3:t");
    // the node's row is the table's own: same algebra, name, inputs and output
    let root = graph.node(graph.output).op;
    let table = OPS
        .iter()
        .find(|op| op.algebra == "PGA3" && op.name == "wedge" && op.output == "PGA3:t")
        .expect("the meet row");
    assert_eq!(root.algebra, table.algebra);
    assert_eq!(root.name, table.name);
    assert_eq!(root.inputs, table.inputs);
    assert_eq!(root.output, table.output);
    // the two parameters are fed as bare parameters, never through a node of their own
    assert_eq!(graph.node(0).inputs[0], maph::rewrite::Source::Parameter(0));
}

/// The same operation in two bodies lands on the same row, and the handles carry the graded type.
#[test]
fn the_same_operation_is_the_same_row_in_any_body() {
    let mut a = Body::new();
    let pa = a.plane(1, 0, 0, 0);
    let qa = a.plane(0, 1, 0, 0);
    let ma = a.wedge(pa, qa);
    let mut b = Body::new();
    let pb = b.plane(0, 0, 1, 0);
    let qb = b.plane(1, 1, 0, -1);
    let mb = b.wedge(pb, qb);

    assert_eq!(ma.ty(), "PGA3:b");
    assert_eq!(mb.ty(), "PGA3:b");
    let ia = ma.node().expect("a node") as usize;
    let ib = mb.node().expect("a node") as usize;
    let ra = a.graph().op[ia];
    let rb = b.graph().op[ib];
    assert_eq!(
        (ra.algebra, ra.name, ra.inputs, ra.output),
        (rb.algebra, rb.name, rb.inputs, rb.output)
    );

    // join of two points is a line, and join of a line with a point is a plane
    let mut c = Body::new();
    let origin = c.point(0, 0, 0, 1);
    let x = c.point(1, 0, 0, 1);
    let y = c.point(0, 1, 0, 1);
    let line = c.join(origin, x);
    assert_eq!(line.ty(), "PGA3:b");
    let face = c.join(line, y);
    assert_eq!(face.ty(), "PGA3:v");
    let graph = c.build(face);
    assert!(graph.ill_typed().is_none(), "{:?}", graph.ill_typed());
}

/// Boundaries are typed but the graph rule leaves them to the caller: a `Value` remembers it is not a node.
#[test]
fn boundaries_are_not_nodes_and_cannot_be_a_root() {
    let mut b = Body::new();
    let eye = b.parameter("eye", "PGA3:t");
    assert!(eye.node().is_none());
    assert_eq!(eye.ty(), "PGA3:t");
    assert_eq!(eye.source(), maph::rewrite::Source::Parameter(0));
    let three: Value = b.constant(3, "PGA3:s");
    assert_eq!(three.source(), maph::rewrite::Source::Fixed(3));
    assert!(three.node().is_none());
}

/// Lowering refuses a PGA3 type as unsupported by the shader dialect, naming both halves.
#[test]
fn a_pga_graph_is_refused_by_the_glsl_dialect_as_unsupported() {
    let mut b = Body::new();
    let wall = b.plane(0, 0, 1, -5);
    let at = b.point(0, 0, 0, 1);
    let side = b.wedge(wall, at);
    let graph = b.build(side);
    assert!(graph.ill_typed().is_none());
    match Glsl.emit(&graph) {
        Err(EmitError::Unsupported { algebra, target }) => {
            assert_eq!(algebra, "PGA3:v");
            assert_eq!(target, "glsl");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

/// The typecheck catches a wrong edge: a plane fed where a point is wanted.
#[test]
fn ill_typed_catches_a_swapped_edge() {
    let mut b = Body::new();
    let wall = b.plane(0, 0, 1, 0);
    let at = b.point(1, 2, 3, 1);
    let side = b.wedge(wall, at);
    let mut graph = b.build(side);
    let root = graph.output as usize;
    // replace the point operand with the plane operand: now a plane sits in the point socket
    graph.inputs[root][1] = graph.inputs[root][0];
    let why = graph.ill_typed().expect("the swapped edge must be refused");
    assert_eq!(why.at as usize, root);
    assert_eq!(why.input, 1);
    assert_eq!(why.wants, "PGA3:t");
    assert_eq!(why.gets, "PGA3:v");
}

/// The closure evaluated: the graph's eye → target → wall meet agrees with the direct call, and it is the
/// rational point `(5/2, 0, 5)` on the ray.
#[test]
fn the_camera_graph_evaluates_to_the_same_hit_as_the_direct_call() {
    let mut b = Body::new();
    let eye = b.parameter("eye", "PGA3:t");
    let target = b.parameter("target", "PGA3:t");
    let ray = b.join(eye, target);
    let wall = b.plane(0, 0, 1, -5);
    let hit = b.wedge(ray, wall);
    let graph = b.build(hit);

    let eye_value = maph::pga::point(0, 0, 0);
    let target_value = maph::pga::point(3, 0, 6);
    let out = maph::body::evaluate(&graph, &[eye_value, target_value]).expect("evaluates");
    let direct = eye_value
        .join(&target_value)
        .wedge(&maph::pga::plane(0, 0, 1, -5));
    assert!(
        out.same(&direct),
        "the evaluated closure disagreed with the direct call"
    );
    assert!(out.is_grade(3));
    assert!(out.proportional(&maph::pga::homogeneous(5, 0, 10, 2)));

    // a short reads list is an error, not a default
    assert!(maph::body::evaluate(&graph, &[eye_value]).is_err());
    // and a closed graph with no parameters is the constant case
    let mut c = Body::new();
    let at = c.point(1, 2, 3, 1);
    let wall = c.plane(1, 0, 0, -1);
    let side = c.wedge(wall, at);
    let closed = c.build(side);
    let value = maph::body::evaluate(&closed, &[]).expect("evaluates");
    assert!(value.is_grade(4));
    assert_eq!(value.coefficient(maph::pga::PSEUDOSCALAR), 0);
}
