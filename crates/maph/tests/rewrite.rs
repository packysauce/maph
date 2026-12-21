//! The graph-pass data boundary: graphs and rules as JSON, and a pass that is another process.

use maph::rewrite::{
    BodyGraph, Budget, GraphSpec, Outcome, PassSpec, Pattern, PatternSpec, Rule, RuleSpec, Source,
    VAR, demo, find_operation,
};

fn graph_json(graph: &maph::rewrite::BodyGraph) -> String {
    serde_json::to_string(&graph.to_spec()).expect("a graph serializes")
}

#[test]
fn a_graph_round_trips_through_json() {
    let graph = demo();
    let json = graph_json(&graph);
    let back = serde_json::from_str::<GraphSpec>(&json).expect("the JSON parses");
    assert_eq!(back, graph.to_spec());
    let rebuilt = back.to_graph().expect("the graph rebuilds");
    assert_eq!(rebuilt.to_spec(), graph.to_spec());
    assert!(rebuilt.ill_typed().is_none());
    assert_eq!(rebuilt.to_string(), "add(var, zero)");
}

#[test]
fn a_parameter_survives_the_round_trip() {
    use maph::rewrite::{Parameter, Source, VAR};
    let mut graph = maph::rewrite::BodyGraph::new();
    let index = graph.add_parameter(Parameter {
        name: "x",
        algebra: "Real",
    });
    let node = graph.add_node(&VAR, vec![Source::Parameter(index)]);
    graph.output = node;
    let json = graph_json(&graph);
    let back = serde_json::from_str::<GraphSpec>(&json)
        .expect("the JSON parses")
        .to_graph()
        .expect("the graph rebuilds");
    assert_eq!(back.parameters[0].name, "x");
    assert_eq!(back.parameters[0].algebra, "Real");
    assert_eq!(back.node(back.output).inputs, &[Source::Parameter(0)]);
    assert!(back.ill_typed().is_none());
}

#[test]
fn an_unknown_operation_is_refused_on_load() {
    let json =
        r#"{"nodes":[{"algebra":"Graph","name":"nope","output":"Real","inputs":[]}],"output":0}"#;
    let spec: GraphSpec = serde_json::from_str(json).expect("the JSON parses");
    assert!(spec.to_graph().is_err());
}

#[test]
fn an_out_of_range_source_is_refused_on_load() {
    let json = r#"{"nodes":[{"algebra":"Graph","name":"var","output":"Real","inputs":[{"Node":4}]}],"output":0}"#;
    let spec: GraphSpec = serde_json::from_str(json).expect("the JSON parses");
    assert!(spec.to_graph().is_err());
}

#[test]
fn a_pattern_matches_the_algebra_not_only_the_name() {
    // `norm` is a row in both Complex2 and Quaternion with the same name, arity and output
    let complex_norm = find_operation("Complex2", "norm", "Real").expect("Complex2's norm");
    let quaternion_norm = find_operation("Quaternion", "norm", "Real").expect("Quaternion's norm");
    assert!(find_operation("Nope", "norm", "Real").is_none());
    let mut graph = BodyGraph::new();
    let x = graph.add_node(&VAR, Vec::new());
    let root = graph.add_node(quaternion_norm, vec![Source::Node(x)]);
    graph.output = root;
    let rule = Rule {
        name: "complex_norm_is_identity",
        lhs: Pattern::Op(complex_norm, &[Pattern::Var("x")]),
        rhs: Pattern::Var("x"),
        guards: &[],
        claim: "",
        cost: 0,
        witness: || {},
    };
    let mut budget = Budget::new(4, 4);
    assert_eq!(rule.apply(&mut graph, &mut budget), Outcome::NoMatch);
    assert_eq!(graph.to_string(), "norm(var)");
}

#[test]
fn a_rule_carried_as_data_rewrites_the_demo_graph() {
    let json = r#"{
        "name": "add_zero",
        "lhs": {"Op": {
            "algebra": "Graph",
            "name": "add",
            "output": "Real",
            "args": [
                {"Var": "x"},
                {"Op": {"algebra": "Graph", "name": "zero", "output": "Real", "args": []}}
            ]
        }},
        "rhs": {"Var": "x"}
    }"#;
    let rule: RuleSpec = serde_json::from_str(json).expect("the rule parses");
    rule.check().expect("every operation exists");
    let program = PassSpec::RuleSpec(rule);
    let program_round_trip: PassSpec =
        serde_json::from_str(&serde_json::to_string(&program).unwrap()).unwrap();
    assert_eq!(program_round_trip, program);
    let mut budget = Budget::new(8, 8);
    let (graph, outcome) = program.run(demo(), &mut budget);
    assert_eq!(outcome, Outcome::Changed(1));
    assert_eq!(graph.to_string(), "var");
}

#[test]
fn a_rule_whose_pattern_names_a_missing_operation_is_reported() {
    let json = r#"{
        "name": "bogus",
        "lhs": {"Op": {"algebra": "Graph", "name": "nope", "output": "Real", "args": []}},
        "rhs": {"Var": "x"}
    }"#;
    let rule: RuleSpec = serde_json::from_str(json).expect("the rule parses");
    assert!(rule.check().is_err());
}

#[test]
fn the_external_pass_identity_is_a_no_match() {
    let program = PassSpec::External {
        program: "cat".to_string(),
        args: Vec::new(),
    };
    let mut budget = Budget::new(8, 8);
    let (graph, outcome) = program.run(demo(), &mut budget);
    assert_eq!(outcome, Outcome::NoMatch);
    assert_eq!(graph.to_string(), "add(var, zero)");
}

#[test]
fn an_external_pass_can_rewrite_the_graph() {
    // `sed` is a pass in another language: it renames the root operation from add to mul.
    let program = PassSpec::External {
        program: "sh".to_string(),
        args: vec![
            "-c".to_string(),
            "sed 's/\"name\":\"add\"/\"name\":\"mul\"/'".to_string(),
        ],
    };
    let mut budget = Budget::new(8, 8);
    let (graph, outcome) = program.run(demo(), &mut budget);
    assert_eq!(outcome, Outcome::Changed(1));
    assert_eq!(graph.to_string(), "mul(var, zero)");
    assert!(graph.ill_typed().is_none());
}

#[test]
fn an_external_pass_returning_an_ill_typed_graph_is_refused() {
    // `compose` takes Complex2 values and is fed the Real output of `var`
    let ill = r#"{"nodes":[{"algebra":"Graph","name":"var","output":"Real","inputs":[]},{"algebra":"Complex2","name":"compose","output":"Complex2","inputs":[{"Node":0},{"Node":0}]}],"output":1}"#;
    let program = PassSpec::External {
        program: "sh".to_string(),
        args: vec!["-c".to_string(), format!("printf '%s' '{ill}'")],
    };
    let mut budget = Budget::new(8, 8);
    let (graph, outcome) = program.run(demo(), &mut budget);
    assert_eq!(
        outcome,
        Outcome::Refused("the external pass returned an ill-typed graph")
    );
    // the input graph is kept when the pass is refused
    assert_eq!(graph.to_string(), "add(var, zero)");
}

#[test]
fn an_external_pass_that_exits_nonzero_is_refused() {
    let program = PassSpec::External {
        program: "sh".to_string(),
        args: vec!["-c".to_string(), "exit 3".to_string()],
    };
    let mut budget = Budget::new(8, 8);
    let (_, outcome) = program.run(demo(), &mut budget);
    assert_eq!(
        outcome,
        Outcome::Refused("the external pass exited non-zero")
    );
}

#[test]
fn a_pattern_spec_checks_its_operations() {
    let pattern: PatternSpec = serde_json::from_str(
        r#"{"Op":{"algebra":"Graph","name":"add","output":"Real","args":[]}}"#,
    )
    .expect("the pattern parses");
    assert!(pattern.check().is_ok());
}
