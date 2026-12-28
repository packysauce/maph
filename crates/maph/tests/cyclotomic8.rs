//! The Q(zeta_8) phase move: the shader twin against the exact carrier, and the lowering seams.

use maph::gauss::{Elem, Root};
use maph::gl::cyclotomic::{zeta8_conjugate, zeta8_phase};
use maph::gl::vec4;
use maph::lower::{Cuda, Emit, Glsl, Metal, Wgsl};
use maph::operators::OPS;
use maph::rewrite::{BodyGraph, Parameter, Source};

fn zeta8_element(a: [i64; 4]) -> Elem<Root<8>> {
    let mut element = Elem::<Root<8>>::one().scale(a[0]);
    for (k, coordinate) in a.iter().enumerate().skip(1) {
        element = element.add(&Elem::<Root<8>>::root(k).scale(*coordinate));
    }
    element
}

/// The shader body `zeta8_phase` is the same coordinate shift as the exact carrier's
/// multiplication by zeta_8, over every element of [-2, 2]^4.
#[test]
fn the_shader_phase_is_the_carrier_phase() {
    let zeta = Elem::<Root<8>>::root(1);
    for a0 in -2i64..=2 {
        for a1 in -2i64..=2 {
            for a2 in -2i64..=2 {
                for a3 in -2i64..=2 {
                    let x = zeta8_element([a0, a1, a2, a3]);
                    let expected = x.multiply(&zeta);
                    let moved = zeta8_phase(vec4(a0 as f32, a1 as f32, a2 as f32, a3 as f32));
                    assert_eq!(
                        [
                            moved.x as i64,
                            moved.y as i64,
                            moved.z as i64,
                            moved.w as i64
                        ],
                        [
                            expected.coefficient(0),
                            expected.coefficient(1),
                            expected.coefficient(2),
                            expected.coefficient(3)
                        ],
                        "a = [{a0}, {a1}, {a2}, {a3}]"
                    );
                }
            }
        }
    }
}

/// A graph over the `Cyclotomic8` carrier lowers in every dialect to a four-vector signature
/// calling the shared `zeta8_phase` body.
#[test]
fn the_phase_op_lowers_to_four_dialects() {
    let phase = OPS
        .iter()
        .find(|op| op.algebra == "Cyclotomic8" && op.name == "phase")
        .expect("the Cyclotomic8/phase row");
    let mut graph = BodyGraph::new();
    let x = graph.add_parameter(Parameter {
        name: "x",
        algebra: "Cyclotomic8",
    });
    graph.output = graph.add_node(phase, vec![Source::Parameter(x)]);
    for (dialect, text, signature) in [
        (
            "wgsl",
            Wgsl.emit(&graph).expect("wgsl"),
            "fn emitted(x: vec4<f32>) -> vec4<f32>",
        ),
        (
            "glsl",
            Glsl.emit(&graph).expect("glsl"),
            "vec4 emitted(vec4 x)",
        ),
        (
            "cuda",
            Cuda.emit(&graph).expect("cuda"),
            "float4 emitted(float4 x)",
        ),
        (
            "metal",
            Metal.emit(&graph).expect("metal"),
            "float4 emitted(float4 x)",
        ),
    ] {
        assert!(text.contains(signature), "{dialect}: {text}");
        assert!(text.contains("zeta8_phase(x)"), "{dialect}: {text}");
        assert!(
            text.matches("zeta8_phase(").count() >= 2,
            "{dialect} definitions: {text}"
        );
    }
}

/// The shader twin of `sigma_7` agrees with the carrier's own `galois(7)` on all 625 elements.
#[test]
fn the_shader_conjugate_is_the_carrier_conjugate() {
    for a0 in -2i64..=2 {
        for a1 in -2i64..=2 {
            for a2 in -2i64..=2 {
                for a3 in -2i64..=2 {
                    let x = zeta8_element([a0, a1, a2, a3]);
                    let expected = x.galois(7);
                    let conjugated =
                        zeta8_conjugate(vec4(a0 as f32, a1 as f32, a2 as f32, a3 as f32));
                    assert_eq!(
                        [
                            conjugated.x as i64,
                            conjugated.y as i64,
                            conjugated.z as i64,
                            conjugated.w as i64
                        ],
                        [
                            expected.coefficient(0),
                            expected.coefficient(1),
                            expected.coefficient(2),
                            expected.coefficient(3)
                        ],
                        "a = [{a0}, {a1}, {a2}, {a3}]"
                    );
                }
            }
        }
    }
}

/// The conjugate op is a second bounded vec4 row: same four-dialect signature, own body.
#[test]
fn the_conjugate_op_lowers_to_four_dialects() {
    let conjugate = OPS
        .iter()
        .find(|op| op.algebra == "Cyclotomic8" && op.name == "conjugate")
        .expect("the Cyclotomic8/conjugate row");
    let mut graph = BodyGraph::new();
    let x = graph.add_parameter(Parameter {
        name: "x",
        algebra: "Cyclotomic8",
    });
    graph.output = graph.add_node(conjugate, vec![Source::Parameter(x)]);
    for (dialect, text) in [
        ("wgsl", Wgsl.emit(&graph).expect("wgsl")),
        ("glsl", Glsl.emit(&graph).expect("glsl")),
        ("cuda", Cuda.emit(&graph).expect("cuda")),
        ("metal", Metal.emit(&graph).expect("metal")),
    ] {
        assert!(text.contains("zeta8_conjugate(x)"), "{dialect}: {text}");
        assert!(
            text.matches("zeta8_conjugate(").count() >= 2,
            "{dialect} definitions: {text}"
        );
    }
}

/// The ring-valued rule 110 over Q(zeta_8) with a single zeta seed on a 15-cell ring:
/// the same polynomial that witnessed non-linearity on bits, now on the carrier. Bit-length
/// triples once the fan collides — max coordinates per generation are pinned here through
/// generation 6 (the last one the carrier's i64 coordinates hold), together with the f32/i32
/// death at generation 6.
#[test]
fn the_ring_rule110_leaves_every_fixed_width() {
    let width = 15usize;
    let zero = Elem::<Root<8>>::zero();
    let mut row = vec![zero; width];
    row[width / 2] = Elem::<Root<8>>::root(1);
    let expected_max = [1i64, 1, 2, 3, 21, 8_640, 5_086_346_127];
    for (generation, wanted) in expected_max.iter().enumerate() {
        let max = row
            .iter()
            .flat_map(|cell| (0..4).map(move |k| cell.coefficient(k).abs()))
            .max()
            .expect("a nonempty ring");
        assert_eq!(max, *wanted, "generation {generation}");
        if generation + 1 < expected_max.len() {
            let mut next = vec![zero; width];
            for cell in 0..width {
                let left = &row[(cell + width - 1) % width];
                let center = &row[cell];
                let right = &row[(cell + 1) % width];
                let either = center.add(right).add(&center.multiply(right).scale(-1));
                next[cell] = either.add(&left.multiply(&center.multiply(right)).scale(-1));
            }
            row = next;
        }
    }
    let deaths = |limit: i64| {
        expected_max
            .iter()
            .position(|max| *max > limit)
            .expect("the width dies within the pinned window")
    };
    assert_eq!(deaths(1 << 24), 6, "f32 dies at generation 6");
    assert_eq!(deaths(1 << 31), 6, "i32 dies at generation 6");
    assert!(expected_max[6] < i64::MAX, "i64 still holds generation 6");
}
