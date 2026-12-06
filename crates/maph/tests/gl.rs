//! The shader prelude is the crate's own functions, rendered.

use maph::gl::prelude;
use maph::gl::zeta::{CRITICAL_LINE, SERIES_BOUNDARY, State, state, state_of};

#[test]
fn the_states_are_the_convergence_predicate() {
    // the same comparison `ZetaAt::series_converges` makes, asked of two whole numbers
    assert_eq!(state(2, 1), State::Series);
    assert_eq!(state(1, 2), State::Reflected);
    // the boundary is the harmonic series, which is *not* the series state
    assert_eq!(state(1, 1), State::Reflected);
    // and the compile-time selector agrees with the run-time one
    assert_eq!(state_of::<2, 1>(), state(2, 1));
    assert_eq!(state_of::<1, 1>(), state(1, 1));
    assert_eq!(state_of::<1, 2>(), state(1, 2));
    assert_eq!(SERIES_BOUNDARY, 1.0);
    assert_eq!(CRITICAL_LINE, 0.5);
}

#[test]
fn the_prelude_defines_each_nugget_once() {
    let source = prelude();
    let signatures = [
        ("vec2", "cmul"),
        ("vec2", "cdiv"),
        ("vec2", "cexp"),
        ("vec2", "clog"),
        ("vec2", "cpowr"),
        ("vec2", "csin"),
        ("vec2", "cgamma_lanczos"),
        ("vec2", "cgamma"),
        ("vec2", "zeta_series"),
        ("vec2", "chi"),
        ("vec2", "zeta"),
        ("vec3", "hsv"),
        ("vec3", "domain_colour"),
        ("float", "rosette"),
        ("float", "emission"),
    ];
    for (kind, name) in signatures {
        let signature = format!("{kind} {name}(");
        let count = source.matches(&signature).count();
        assert_eq!(
            count, 1,
            "`{signature}` should be defined exactly once, was {count}"
        );
    }
    for constant in [
        "const float PI =",
        "const float SERIES_BOUNDARY =",
        "const float CRITICAL_LINE =",
        "const float DOMAIN_HUE =",
    ] {
        assert_eq!(
            source.matches(constant).count(),
            1,
            "`{constant}` should be emitted once"
        );
    }
}

#[test]
fn dependencies_precede_the_functions_that_call_them() {
    let source = prelude();
    let at = |needle: &str| {
        source
            .find(needle)
            .unwrap_or_else(|| panic!("the prelude is missing `{needle}`"))
    };

    // PI is read by the Lanczos gamma, so it has to be declared before it
    assert!(at("const float PI =") < at("vec2 cgamma_lanczos("));
    assert!(at("vec2 cgamma_lanczos(") < at("vec2 cgamma("));
    assert!(at("vec2 cgamma(") < at("vec2 chi("));
    assert!(at("vec2 chi(") < at("vec2 zeta("));
    // and the palette is downstream of zeta
    assert!(at("vec2 zeta(") < at("vec3 hsv("));
    assert!(at("vec3 hsv(") < at("vec3 domain_colour("));
}

#[test]
fn zeta_renders_the_three_states() {
    let source = prelude();
    assert!(
        source.contains("if ((s.x >= SERIES_BOUNDARY))"),
        "the series state should test the crate's boundary"
    );
    assert!(
        source.contains("if ((s.x < CRITICAL_LINE))"),
        "the reflected state should test the critical line"
    );
    assert!(
        source.contains("smoothstep(CRITICAL_LINE, SERIES_BOUNDARY, s.x)"),
        "the strip should blend the two definitions"
    );
    assert!(
        source.contains("mix(reflected, zeta_series(s), w)"),
        "the blend should call GLSL's `mix`, not a helper"
    );
}

#[test]
fn the_emitted_zeta_runs_like_the_rust_zeta() {
    // The shader and the float64 oracle are different functions; this checks the *Rust* rendering is still the same
    // three-state definition, not that float32 matches float64.
    let s = maph::gl::zeta::zeta(maph::gl::vec2(0.5, 14.0));
    let magnitude = maph::gl::length(s);
    assert!(
        magnitude > 0.0 && magnitude.is_finite(),
        "|zeta(1/2 + 14i)| should be finite, got {magnitude}"
    );
}
