//! The physics ladder: rate of change as a typing rule, and the rung the UI cannot draw.

use proofcarry::physics::{
    Acceleration, Jerk, Kinematic, TheLadderIsTheMultiplicationTable,
    TheUiVocabularyStopsAtAcceleration, TheUnitRoundTripsAndTheValueDoesNot, Velocity,
};
use proofcarry::units::{Metres, Multiply, PerSecond, SECONDS_ONE, Seconds, Unit, multiply, same};

const LADDER: TheLadderIsTheMultiplicationTable = TheLadderIsTheMultiplicationTable::witness();
const ROUND_TRIP: TheUnitRoundTripsAndTheValueDoesNot =
    TheUnitRoundTripsAndTheValueDoesNot::witness();
const VOCABULARY: TheUiVocabularyStopsAtAcceleration =
    TheUiVocabularyStopsAtAcceleration::witness();

fn times<A, B>(a: A, b: B) -> <A as Multiply<B>>::Output
where
    A: Multiply<B>,
    B: Unit,
{
    let _ = (a, b);
    <<A as Multiply<B>>::Output as Unit>::ONE
}

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (LADDER, ROUND_TRIP, VOCABULARY);
}

#[test]
fn rate_of_change_is_one_multiplication_per_rung() {
    // position -> velocity -> acceleration -> jerk, all by multiplying by a frequency
    let step_one: Velocity = times(Metres, PerSecond);
    let step_two: Acceleration = times(step_one, PerSecond);
    let step_three: Jerk = times(step_two, PerSecond);
    let _ = (step_one, step_two, step_three);
}

#[test]
fn integrating_walks_back_down_the_ladder() {
    let back_one: Velocity = times(Acceleration, Seconds);
    let back_two: Metres = times(back_one, Seconds);
    let back_three: Acceleration = times(Jerk, Seconds);
    let _ = (back_one, back_two, back_three);
}

#[test]
fn the_three_drawable_rungs_have_distinct_socket_names() {
    let names = [Metres::SOCKET, Velocity::SOCKET, Acceleration::SOCKET];
    for (index, name) in names.iter().enumerate() {
        assert!(name.is_some(), "rung {index} lost its socket");
        for other in names.iter().skip(index + 1) {
            assert_ne!(name, other, "two rungs shared a socket name");
        }
    }
    assert_eq!(
        Acceleration::SOCKET,
        Some("SocketVectorAcceleration"),
        "the top drawn rung is not the acceleration socket"
    );
}

#[test]
fn the_fourth_rung_exists_as_a_unit_and_has_no_socket() {
    assert!(Jerk::SOCKET.is_none());
    assert_eq!(Jerk::DIM.time, -3);
    assert_eq!(Jerk::DIM.length, 1);
    // and it is genuinely a different unit from acceleration, or having no socket means nothing
    assert!(!same(Jerk::DIM, Acceleration::DIM));
}

#[test]
fn every_rung_is_one_power_of_time_below_the_last() {
    let rungs = [Metres::DIM, Velocity::DIM, Acceleration::DIM, Jerk::DIM];
    for pair in rungs.windows(2) {
        assert_eq!(pair[0].length, pair[1].length, "the length changed");
        assert_eq!(
            pair[0].time - 1,
            pair[1].time,
            "the time power did not drop by one"
        );
        assert_eq!(pair[0].mass, pair[1].mass, "the mass changed");
    }
    // and the same walk made with the group operation lands on the same rungs
    let walked = [
        Metres::DIM,
        multiply(Metres::DIM, PerSecond::DIM),
        multiply(multiply(Metres::DIM, PerSecond::DIM), PerSecond::DIM),
    ];
    for (index, expected) in rungs.iter().take(3).enumerate() {
        assert!(
            same(walked[index], *expected),
            "rung {index} disagreed with the walk"
        );
    }
    let _ = SECONDS_ONE;
}

#[test]
fn the_ladder_emits_a_real_blender_graph() {
    let (graph, dim) = proofcarry::physics::ladder::<proofcarry::units::Metres>(3);
    assert_eq!(graph.nodes().len(), 3, "three differentiating nodes");
    // an input each, and the declared sockets come with the operation
    assert_eq!(graph.links(), 3, "one input per differentiating node");
    for node in graph.nodes() {
        assert_eq!(
            node.inputs.len(),
            1,
            "a differentiate node accepts one value"
        );
        assert_eq!(node.inputs[0].name, "Value");
    }
    // every node is the same operator, so the graph is the ladder and nothing else
    for node in graph.nodes() {
        assert_eq!(node.kind, "FunctionNodeDifferentiate");
    }
    // and the unit that came out is the third rung
    assert!(same(dim, Jerk::DIM), "three steps did not reach jerk");
}

#[test]
fn a_wire_that_points_forwards_is_refused_by_the_graph_itself() {
    use proofcarry::nodegraph::{Graph, Source};

    let mut graph = Graph::default();
    let first = graph.push("FunctionNodeDifferentiate");
    let second = graph.push("FunctionNodeDifferentiate");
    // backwards is fine
    assert!(
        graph
            .feed(
                second,
                "Value",
                Source::Back {
                    node: first,
                    port: 0
                }
            )
            .is_ok()
    );
    // forwards, and to itself, are not
    assert!(
        graph
            .feed(
                first,
                "Value",
                Source::Back {
                    node: second,
                    port: 0
                }
            )
            .is_err()
    );
    assert!(
        graph
            .feed(
                first,
                "Value",
                Source::Back {
                    node: first,
                    port: 0
                }
            )
            .is_err()
    );
}

#[test]
fn a_cycle_would_need_a_unit_that_is_its_own_derivative_and_none_is() {
    // the graph rule and the unit rule are the same rule seen twice
    let mut rung = proofcarry::units::METRE;
    for _ in 0..4 {
        let next = multiply(rung, PerSecond::DIM);
        assert!(!same(next, rung), "a step preserved the unit");
        rung = next;
    }
}

#[test]
fn force_is_the_first_edge_to_use_the_kilogram() {
    use proofcarry::physics::{Joules, Momentum, Newtons, Watts};
    use proofcarry::units::Kilograms;

    let force: Newtons = times(Kilograms, Acceleration);
    let momentum: Momentum = times(Kilograms, Velocity);
    let work: Joules = times(force, Metres);
    let power: Watts = times(work, PerSecond);
    let back: Joules = times(power, Seconds);
    let _ = (momentum, back);
}

#[test]
fn both_routes_to_an_energy_land_on_the_same_unit() {
    use proofcarry::physics::{Joules, Momentum, Newtons};
    use proofcarry::units::Kilograms;

    // W = F s
    let force: Newtons = times(Kilograms, Acceleration);
    let by_force: Joules = times(force, Metres);
    // W = p v
    let momentum: Momentum = times(Kilograms, Velocity);
    let by_velocity: Joules = times(momentum, Velocity);
    let _ = (by_force, by_velocity);
}

#[test]
fn the_chain_is_closed_in_both_directions() {
    use proofcarry::physics::{ENERGY, Joules, POWER, Watts};
    use proofcarry::units::{Unit, multiply};

    assert!(same(multiply(ENERGY, PerSecond::DIM), POWER));
    assert!(same(multiply(POWER, Seconds::DIM), ENERGY));
    assert!(same(Joules::DIM, ENERGY));
    assert!(same(Watts::DIM, POWER));
}

#[test]
fn every_rung_yields_a_socket_spec_in_one_piece() {
    use proofcarry::physics::{Acceleration, Jerk, socket_spec};

    let position = socket_spec::<Metres>();
    let velocity = socket_spec::<Velocity>();
    let acceleration = socket_spec::<Acceleration>();
    let jerk = socket_spec::<Jerk>();

    for spec in [position, velocity, acceleration, jerk] {
        assert_eq!(
            spec.socket_type, "NodeSocketVector",
            "a rung had the wrong type"
        );
        assert!(!spec.subtype.is_empty(), "a rung had an empty subtype");
    }
    // the three drawable rungs have distinct subtypes
    assert_ne!(position.subtype, velocity.subtype);
    assert_ne!(velocity.subtype, acceleration.subtype);
    assert_ne!(position.subtype, acceleration.subtype);
    // and the fourth is the fallback, not a dimension
    assert_eq!(jerk.subtype, "NONE");
}

#[test]
fn the_subtype_strings_are_members_of_the_live_enum() {
    use proofcarry::physics::Acceleration;
    use proofcarry::physics::{VECTOR_SUBTYPES, socket_spec};

    // every subtype we emit is one the enum accepts, so no generated graph silently gets a typo
    for subtype in [
        socket_spec::<Metres>().subtype,
        socket_spec::<Velocity>().subtype,
        socket_spec::<Acceleration>().subtype,
    ] {
        assert!(
            VECTOR_SUBTYPES.contains(&subtype),
            "{subtype} is not a member of the live subtype enum"
        );
    }
}

#[test]
fn the_enum_lists_ten_vector_subtypes_and_acceleration_is_the_last_dimension() {
    use proofcarry::physics::VECTOR_SUBTYPES;

    assert_eq!(VECTOR_SUBTYPES.len(), 10, "the enum changed size");
    let acceleration_at = VECTOR_SUBTYPES
        .iter()
        .position(|name| *name == "ACCELERATION")
        .expect("acceleration missing");
    assert_eq!(acceleration_at, 7, "acceleration moved within the enum");
    for beyond in &VECTOR_SUBTYPES[acceleration_at + 1..] {
        assert!(
            *beyond == "EULER" || *beyond == "XYZ",
            "{beyond} is a dimension past acceleration, so the vocabulary does not stop"
        );
    }
}
