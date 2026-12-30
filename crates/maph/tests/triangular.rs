use maph::structure::triangular::*;

const CLOSES_255: bool = Triangular::<255>::colour_closes();
const CLOSES_256: bool = Triangular::<256>::colour_closes();
const TWIST_256: u8 = Triangular::<256>::twist();
const TRIANGULAR_11: bool = Coil::<256, 1, 1>::triangular();
const TRIANGLES_11: bool = Coil::<256, 1, 1>::has_triangles();
const TRIANGLES_21: bool = Coil::<256, 2, 1>::has_triangles();
const ORDER_11: usize = Triangular::<256>::coil_order(1, 1);
const ORDER_64_128: usize = Triangular::<256>::coil_order(64, 128);

#[test]
fn the_colour_is_proper_on_every_triangle() {
    assert!(CLOSES_255);
    assert!(!CLOSES_256);
    assert_eq!(TWIST_256, 1);
    assert!(TRIANGULAR_11);
    assert!(TRIANGLES_11);
    assert!(!TRIANGLES_21);
    assert_eq!(ORDER_11, 256);
    assert_eq!(ORDER_64_128, 4);
    for x in -4i32..5 {
        for y in -4i32..5 {
            let c = colour(x, y);
            for (dx, dy) in NEIGHBOURS {
                let cn = colour(x + dx, y + dy);
                assert_ne!(cn, c, "a neighbour of ({x},{y}) kept colour {c}");
            }
            // the triangle (x,y), (x+1,y), (x+1,y-1) carries all three
            let t = [colour(x, y), colour(x + 1, y), colour(x + 1, y - 1)];
            for k in 0..3u8 {
                assert!(
                    t.contains(&k),
                    "the triangle at ({x},{y}) misses colour {k}: {t:?}"
                );
            }
        }
    }
}

#[test]
fn the_turn_cycles_the_directions_and_the_third_turn_fixes_the_colour() {
    for d in 0..6 {
        let (x, y) = NEIGHBOURS[d];
        assert_eq!(
            turn(x, y),
            NEIGHBOURS[(d + 1) % 6],
            "turn did not advance direction {d}"
        );
    }
    for x in -6i32..7 {
        for y in -6i32..7 {
            let (tx, ty) = turn(x, y);
            assert_eq!(
                colour(tx, ty),
                mod3(-(colour(x, y) as i32)),
                "the 60° turn did not negate the colour"
            );
            let (ux, uy) = turn_third(x, y);
            assert_eq!(
                colour(ux, uy),
                colour(x, y),
                "the 120° turn moved the colour"
            );
            let (vx, vy) = turn(tx, ty);
            assert_eq!((vx, vy), turn_third(x, y), "turn twice was not turn_third");
            let t = |p: (i32, i32)| turn(p.0, p.1);
            let (a, b) = t(t(t((x, y))));
            assert_eq!((a, b), (-x, -y), "three turns were not negation");
            let (a, b) = t(t(t(t(t(t((x, y)))))));
            assert_eq!((a, b), (x, y), "six turns were not the identity");
        }
    }
}

#[test]
fn the_torus_turn_is_a_graph_automorphism() {
    for x in [0usize, 1, 37, 128, 255] {
        for y in [0usize, 1, 42, 200, 255] {
            let (x1, y1) = Triangular::<256>::turn_at(x, y);
            for d in 0..6 {
                let n = Triangular::<256>::neighbour(x, y, d);
                let t = Triangular::<256>::turn_at(n.0, n.1);
                let expect = Triangular::<256>::neighbour(x1, y1, (d + 1) % 6);
                assert_eq!(t, expect, "turn broke adjacency at ({x},{y}) dir {d}");
            }
            let (x2, y2) = Triangular::<256>::turn_at(x1, y1);
            let (x3, y3) = Triangular::<256>::turn_at(x2, y2);
            assert_eq!(
                (x3, y3),
                (
                    Triangular::<256>::wrap(-(x as i32)),
                    Triangular::<256>::wrap(-(y as i32))
                ),
                "three turns on the torus were not negation"
            );
        }
    }
    // the 120° turn on the 255 torus (where the colour closes) preserves it
    for x in 0..255usize {
        for y in 0..255usize {
            let (u, v) = Triangular::<255>::turn_third_at(x, y);
            assert_eq!(
                Triangular::<255>::colour_at(u, v),
                Triangular::<255>::colour_at(x, y),
                "the 120° turn moved the colour at ({x},{y})"
            );
        }
    }
}

#[test]
fn the_colouring_descends_exactly_when_three_divides_the_side() {
    assert!(Triangular::<252>::colour_closes());
    assert!(Triangular::<255>::colour_closes());
    assert!(Triangular::<258>::colour_closes());
    assert!(!Triangular::<256>::colour_closes());
    assert_eq!(Triangular::<256>::twist(), 1);
    assert_eq!(Triangular::<257>::twist(), 2);
    assert_eq!(Triangular::<255>::twist(), 0);
    for x in [0i32, 1, 7, 250] {
        for y in [0i32, 2, 9, 251] {
            let c = colour(x, y);
            assert_eq!(colour(x + 256, y), (c + 1) % 3, "the +x holonomy");
            assert_eq!(colour(x, y + 256), (c + 2) % 3, "the +y holonomy");
            assert_eq!(colour(x + 255, y), c, "the 255 torus colour moved");
            assert_eq!(colour(x, y + 255), c, "the 255 torus colour moved");
        }
    }
}

#[test]
fn the_coil_on_the_square_torus_is_triangular_exactly_at_unit_winding() {
    assert!(Coil::<256, 1, 1>::triangular());
    assert!(Coil::<256, 1, -1>::triangular());
    assert!(Coil::<256, -1, 1>::triangular());
    assert!(!Coil::<256, 2, 1>::triangular());
    assert!(!Coil::<256, 1, 2>::triangular());
    assert!(!Coil::<256, 0, 1>::triangular());
    assert!(Coil::<256, 1, -1>::has_triangles());
    assert!(!Coil::<256, 1, 3>::has_triangles());
    assert!(!Coil::<256, 3, 0>::has_triangles());
    // the coil's colouring on the (1, 1) coil: a proper 3-colouring, the
    // coil bond is the square's diagonal, closes on 3 | N
    for x in [0usize, 1, 7, 250] {
        for y in [0usize, 1, 5, 251] {
            let c00 = Coil::<256, 1, 1>::colour_at(x, y);
            let c10 = Coil::<256, 1, 1>::colour_at(x + 1, y);
            let c01 = Coil::<256, 1, 1>::colour_at(x, y + 1);
            let c11 = Coil::<256, 1, 1>::colour_at(x + 1, y + 1);
            assert_eq!(c10, (c00 + 1) % 3);
            assert_eq!(c01, (c00 + 1) % 3);
            assert_eq!(c11, (c00 + 2) % 3);
            assert_ne!(c11, c00);
            assert_ne!(c11, c10);
            assert_ne!(c11, c01);
            assert_eq!(c10, c01);
        }
    }
    assert!(Coil::<255, 1, 1>::colour_closes());
    assert!(!Coil::<256, 1, 1>::colour_closes());
    assert_eq!(Coil::<256, 1, 1>::twist(), 1);
    // colourable fails only when both winding entries are 0 mod 3
    assert!(Coil::<256, 1, 1>::colourable());
    assert!(Coil::<256, 3, 1>::colourable());
    assert!(!Coil::<256, 3, 3>::colourable());
    assert!(!Coil::<256, 0, 6>::colourable());
    assert_eq!(Coil::<256, 1, 1>::coil_order(), 256);
    assert_eq!(Coil::<256, 2, 4>::coil_order(), 128);
}

#[test]
fn the_axial_and_square_charts_describe_the_same_triangular_torus() {
    for x in 0..12usize {
        for y in 0..12usize {
            let (cx, cy) = Triangular::<12>::coil_chart(x, y);
            assert_eq!(
                Coil::<12, 1, 1>::colour_at(cx, cy),
                Triangular::<12>::colour_at(x, y),
                "the charts disagreed on the colour at ({x},{y})"
            );
            assert!(Coil::<12, 1, 1>::colour_closes());
            for d in 0..6 {
                let (nx, ny) = Triangular::<12>::neighbour(x, y, d);
                let (ex, ey) = Triangular::<12>::coil_chart(nx, ny);
                let mut found = false;
                for k in 0..6 {
                    if Coil::<12, 1, 1>::neighbour(cx, cy, k) == (ex, ey) {
                        found = true;
                    }
                }
                assert!(found, "bond ({x},{y}) dir {d} did not land on a coil bond");
            }
        }
    }
}

#[test]
fn the_winding_order_is_the_coil_closure() {
    assert_eq!(Triangular::<256>::coil_order(1, 1), 256);
    assert_eq!(Triangular::<256>::coil_order(1, 0), 256);
    assert_eq!(Triangular::<256>::coil_order(2, 0), 128);
    assert_eq!(Triangular::<256>::coil_order(64, 128), 4);
    assert_eq!(Triangular::<256>::coil_order(0, 0), 1);
    assert_eq!(Triangular::<256>::coil_order(2, 4), 128);
    assert_eq!(Triangular::<255>::coil_order(1, 1), 255);
    assert_eq!(Triangular::<255>::coil_order(3, 0), 85);
    for (p, q) in [(1, 0), (0, 1), (1, 1), (2, 0), (64, 128), (17, 29), (-3, 5)] {
        let n = Triangular::<256>::coil_order(p, q);
        let (mut x, mut y) = (5usize, 9usize);
        for _ in 0..n {
            let (nx, ny) = Triangular::<256>::coil_step(x, y, p, q);
            x = nx;
            y = ny;
        }
        assert_eq!((x, y), (5, 9), "coil ({p},{q}) did not close in {n} steps");
        let (mut x, mut y) = (5usize, 9usize);
        for k in 1..n {
            let (nx, ny) = Triangular::<256>::coil_step(x, y, p, q);
            x = nx;
            y = ny;
            assert_ne!((x, y), (5, 9), "coil ({p},{q}) closed early at {k} < {n}");
        }
    }
}
