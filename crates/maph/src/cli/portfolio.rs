//! The portfolio: every picture in one reactive workbench, generated from a table of scenes.
//!
//! # Why one page
//!
//! Nine pages meant nine generated GLSL blocks that could each go stale, nine copies of the compile/resize/drag
//! harness, and nine places a shader could be hand-copied -- which is exactly what happened, twice, and cost a night
//! to undo. One page has **one** prelude, one harness, and one place a shader exists.
//!
//! # Sockets as sliders (Blender prior art)
//!
//! In Blender (`blender/build_sheet.py::falloff_group`), a node group declares each controllable float as an
//! interface socket: `(name, default, min, max)`. [`SliderSocket`] is that exact same shape on the web side —
//! declared once in Rust, emitted as a uniform in the prelude, rendered as a live range slider with tabular
//! readout in the reactive control deck, and fed into WebGL automatically every frame. [`Preset`] buttons snap
//! sockets to mathematically interesting landmarks (the first Riemann zero, a coprime star, a quarter-turn rotor).
//!
//! # What is generated and what is not
//!
//! The mathematics is generated: a scene's shader calls [`crate::gl`] nodes, and the prelude they live in is
//! [`crate::gl::prelude`]. The *composition* is not and cannot be -- which colour, what camera, how the sliders
//! drive it is art, not a node. So a scene carries its own `main`, and the gate that keeps that honest is
//! [`scene_calls_only_known_names`]: every identifier a scene's shader calls must be a generated node or a shader
//! builtin. Hand-written composition becomes a fact the build verifies rather than a claim in a comment.
//!
//! # No escaping
//!
//! Shaders travel as `<script type="x-shader/x-fragment">` elements, panels as `<div hidden>`, socket/preset
//! metadata as `<script type="application/json">`, and per-scene JS as a [`String.raw`] template in its own
//! element. Nothing is ever embedded inside another language's string literal.

/// One controllable float socket — the web counterpart of Blender's
/// `interface.new_socket(name, in_out="INPUT", socket_type="NodeSocketFloat")` with `(default, min, max)`.
pub struct SliderSocket {
    /// Short key in JS `state[id]` and preset assignments.
    pub id: &'static str,
    /// Uniform name declared in GLSL (`u_...`).
    pub uniform: &'static str,
    /// Human label shown beside the slider.
    pub label: &'static str,
    /// Lower bound (`min_value`).
    pub min: f32,
    /// Upper bound (`max_value`).
    pub max: f32,
    /// Slider step (`1.0` for integers, `0.01` for continuous reals).
    pub step: f32,
    /// Initial value (`default_value`).
    pub default: f32,
}

/// A one-click landmark preset that snaps a subset of [`SliderSocket`]s to an interesting state.
pub struct Preset {
    /// Button label.
    pub label: &'static str,
    /// `(socket_id, value)` assignments applied when clicked.
    pub values: &'static [(&'static str, f32)],
    /// Highlight the button as a critical/featured landmark.
    pub accent: bool,
}

/// One picture in the reactive workbench.
pub struct Scene {
    /// The URL fragment and the key: `#galois-stars`.
    pub name: &'static str,
    /// Short category badge shown in the scene switcher (`algebra`, `zeta`, `geometry`).
    pub tag: &'static str,
    /// The link text, and the page title when the scene is active.
    pub title: &'static str,
    /// One-line subtitle shown in the workbench header.
    pub subtitle: &'static str,
    /// The note beside the canvas, as HTML.
    pub panel: &'static str,
    /// Extra float uniforms beyond `u_res`, `u_time`, `u_mouse`, and `sockets`.
    pub uniforms: &'static [&'static str],
    /// Declarative Blender-style float sockets rendered as live sliders and auto-bound to uniforms.
    pub sockets: &'static [SliderSocket],
    /// Landmark preset buttons.
    pub presets: &'static [Preset],
    /// Whether `u_time` advances automatically on load.
    pub autoplay: bool,
    /// The shader **after** the prelude: page-local helpers and `void main`.
    pub main: &'static str,
    /// A JavaScript body that returns optional hooks: `frame`, `drag`, `dragX`, `zoom`, `hover`, `key`.
    pub frame: &'static str,
}

/// Every scene, in the order a reader walks them.
pub const SCENES: &[Scene] = &[
    GALOIS_STARS,
    ZETA_DOMAIN,
    ZETA_BONNET,
    ZETA_EMISSION,
    QUATERNION_ROTOR,
];

/// `σ_a` on the `q`-gon: direct sliders for `q` and `a` (plus coprime status & orbit spin).
pub const GALOIS_STARS: Scene = Scene {
    name: "galois-stars",
    tag: "algebra",
    title: "σ_a on the q-gon",
    subtitle: "cyclotomic roots ζ_q^k and Galois automorphism σ_a(ζ) = ζ^a · compiled from gl::cyclotomic",
    panel: r#"<b>σ<sub>a</sub> on the <span class="q">q</span>-gon</b><br>
  <span class="q">q</span> = <span id="q">–</span> ·
  <span class="a">a</span> = <span id="a">–</span> ·
  gcd = <span id="g">–</span> (<span id="status">–</span>)<br>
  <span class="hint">
    the star is the orbit of ζ under σ<sub>a</sub>; pink chords are conjugation ζ ↦ ζ<sup>−1</sup>.
    when gcd(a, q) = 1 the walk visits every vertex in one closed star; when gcd &gt; 1 it collapses
    into a sub-polygon — the exact exponent <code>Elem::galois</code> refuses at compile time.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "q",
            uniform: "u_q",
            label: "order q",
            min: 3.0,
            max: 16.0,
            step: 1.0,
            default: 7.0,
        },
        SliderSocket {
            id: "a",
            uniform: "u_a",
            label: "exp a",
            min: 1.0,
            max: 15.0,
            step: 1.0,
            default: 3.0,
        },
        SliderSocket {
            id: "spin",
            uniform: "u_spin",
            label: "orbit spin",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.18,
        },
        SliderSocket {
            id: "mirror",
            uniform: "u_mirror",
            label: "mirror ζ⁻¹",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.55,
        },
    ],
    presets: &[
        Preset {
            label: "q=7, a=3 (star)",
            values: &[("q", 7.0), ("a", 3.0)],
            accent: true,
        },
        Preset {
            label: "q=12, a=5 (coprime)",
            values: &[("q", 12.0), ("a", 5.0)],
            accent: false,
        },
        Preset {
            label: "q=12, a=4 (refused!)",
            values: &[("q", 12.0), ("a", 4.0)],
            accent: false,
        },
        Preset {
            label: "q=15, a=7",
            values: &[("q", 15.0), ("a", 7.0)],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
float segment_distance(vec2 point, vec2 from, vec2 to) {
  vec2 pa = point - from;
  vec2 ba = to - from;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h);
}

vec2 rot2(vec2 v, float ang) {
  float c = cos(ang);
  float s = sin(ang);
  return vec2(c * v.x - s * v.y, s * v.x + c * v.y);
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / min(u_res.x, u_res.y);
  vec2 p = rot2(uv * 2.55, -u_time * u_spin);

  float q = floor(u_q + 0.5);
  float a = mod(floor(u_a + 0.5), q);

  vec3 colour = vec3(0.020, 0.026, 0.046);
  float rad = length(p);
  colour += vec3(0.018, 0.030, 0.055) * exp(-rad * rad * 0.9);

  float gon = 1e9;
  float star = 1e9;
  float mirror = 1e9;

  for (int k = 0; k < 16; k++) {
    float fk = float(k);
    if (fk >= q) break;
    vec2 from  = root_point(fk, q);
    vec2 next  = root_point(fk + 1.0, q);
    vec2 image = galois_point(fk, a, q);
    vec2 back  = root_point(q - fk, q);
    gon    = min(gon,    segment_distance(p, from, next));
    star   = min(star,   segment_distance(p, from, image));
    mirror = min(mirror, segment_distance(p, from, back));
  }

  float circle = abs(rad - 1.0);
  colour = mix(colour, vec3(0.14, 0.20, 0.34), 1.0 - smoothstep(0.002, 0.006, circle));
  colour = mix(colour, vec3(0.24, 0.30, 0.45), 1.0 - smoothstep(0.003, 0.009, gon));
  colour = mix(colour, vec3(1.00, 0.42, 0.62), (1.0 - smoothstep(0.0018, 0.005, mirror)) * u_mirror);
  colour += vec3(0.20, 0.46, 0.85) * exp(-star * 42.0) * 0.45;
  colour = mix(colour, vec3(0.62, 0.88, 1.00), 1.0 - smoothstep(0.0012, 0.0045, star));

  for (int k = 0; k < 16; k++) {
    float fk = float(k);
    if (fk >= q) break;
    vec2 v = root_point(fk, q);
    float d = length(p - v);
    colour += vec3(0.45, 0.72, 1.00) * exp(-d * 30.0) * 0.18;
    colour = mix(colour, vec3(0.92, 0.96, 1.00), 1.0 - smoothstep(0.012, 0.019, d));
  }
  float origin_dot = length(p - root_point(0.0, q));
  colour = mix(colour, vec3(1.00, 0.90, 0.58), 1.0 - smoothstep(0.018, 0.026, origin_dot));

  gl_FragColor = vec4(colour, 1.0);
}
"##,
    frame: r#"
const gcd = (x, y) => { x = Math.abs(x); y = Math.abs(y); while (y) { const z = x % y; x = y; y = z; } return x; };
const qEl = document.getElementById('q');
const aEl = document.getElementById('a');
const gEl = document.getElementById('g');
const sEl = document.getElementById('status');

return {
  dragX(view, dx, state) {
    const q = Math.round(state.q);
    let a = state.a + dx * 12;
    if (a < 1) a = q - 1;
    if (a >= q) a = 1;
    view.setSocket('a', Math.max(1, Math.min(q - 1, Math.round(a))));
  },
  frame(u, view, gl, state) {
    const q = Math.round(state.q);
    const a = Math.round(state.a) % q;
    const g = gcd(a, q);
    if (qEl) qEl.textContent = String(q);
    if (aEl) aEl.textContent = String(a);
    if (gEl) gEl.textContent = String(g);
    if (sEl) {
      sEl.textContent = g === 1 && a > 0 ? 'coprime · single closed star' : 'shares factor · refused by maph';
      sEl.style.color = g === 1 && a > 0 ? '#6cf0b5' : '#ff6b8b';
    }
  },
};
"#,
};

/// Interactive complex domain colouring of `ζ(s)` with live zero landmarks and pan/zoom.
pub const ZETA_DOMAIN: Scene = Scene {
    name: "zeta-domain",
    tag: "zeta",
    title: "ζ(s) domain colouring",
    subtitle: "hue = arg ζ(s) · halving rings = log|ζ(s)| · compiled from gl::zeta",
    panel: r#"<b>Riemann ζ(s)</b> · drag to pan · wheel to zoom<br>
  <span class="hint">
    every zero on the critical line Re(s) = ½ is a full rainbow pinwheel descending into a dark pit;
    the simple pole at s = 1 blooms white with reversed hue winding. hover anywhere to read s = σ + it.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "sigma",
            uniform: "u_sigma",
            label: "center σ",
            min: -4.0,
            max: 4.0,
            step: 0.01,
            default: 0.5,
        },
        SliderSocket {
            id: "t0",
            uniform: "u_t0",
            label: "height t",
            min: -2.0,
            max: 42.0,
            step: 0.05,
            default: 14.13,
        },
        SliderSocket {
            id: "span",
            uniform: "u_span",
            label: "span",
            min: 0.5,
            max: 24.0,
            step: 0.05,
            default: 7.5,
        },
        SliderSocket {
            id: "rings",
            uniform: "u_rings",
            label: "rings",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.28,
        },
    ],
    presets: &[
        Preset {
            label: "γ₁ = 14.1347",
            values: &[("sigma", 0.5), ("t0", 14.13), ("span", 5.5)],
            accent: true,
        },
        Preset {
            label: "γ₂ = 21.0220",
            values: &[("sigma", 0.5), ("t0", 21.02), ("span", 5.5)],
            accent: false,
        },
        Preset {
            label: "γ₃ = 25.0109",
            values: &[("sigma", 0.5), ("t0", 25.01), ("span", 5.5)],
            accent: false,
        },
        Preset {
            label: "pole s = 1",
            values: &[("sigma", 0.5), ("t0", 0.0), ("span", 6.0)],
            accent: false,
        },
    ],
    autoplay: false,
    main: r##"
void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.x;
  vec2 s = vec2(u_sigma, u_t0) + uv * u_span;

  vec2 z = zeta(s);
  float mag = length(z);
  float phase = atan(z.y, z.x);
  float hue = fract(phase / TAU + 0.5);
  float l = log(mag + 1e-12);
  float rings = (1.0 - u_rings) + u_rings * (0.5 + 0.5 * cos(TAU * l * 2.0));
  vec3 col = hsv(hue, 0.88, 1.0) * rings;
  col *= smoothstep(-8.5, -4.5, l);

  float px = u_span / u_res.x;
  col = mix(col, vec3(0.55, 0.64, 0.82), (1.0 - smoothstep(0.0, px * 1.4, abs(s.y))) * 0.55);
  col = mix(col, vec3(0.55, 0.64, 0.82), (1.0 - smoothstep(0.0, px * 1.4, abs(s.x))) * 0.55);

  float crit = 1.0 - smoothstep(0.0, px * 1.8, abs(s.x - CRITICAL_LINE));
  col = mix(col, vec3(1.0, 0.94, 0.72), crit * 0.50);

  float pole = 1.0 - smoothstep(0.0, px * 6.0, length(s - vec2(1.0, 0.0)));
  col = mix(col, vec3(1.0), pole);

  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"##,
    frame: r#"
return {
  drag(view, dx, dy, state) {
    const aspect = view.height / Math.max(view.width, 1);
    view.setSocket('sigma', state.sigma - dx * state.span);
    view.setSocket('t0', state.t0 + dy * state.span * aspect);
  },
  zoom(view, deltaY, state) {
    const factor = Math.exp(deltaY * 0.0012);
    view.setSocket('span', state.span * factor);
  },
  hover(view, mx, my, state) {
    const aspect = view.height / Math.max(view.width, 1);
    const sig = state.sigma + (mx - 0.5) * state.span;
    const t = state.t0 + (my - 0.5) * state.span * aspect;
    return `s = ${sig.toFixed(3)} + ${t.toFixed(3)}i  ·  |σ - ½| = ${Math.abs(sig - 0.5).toFixed(3)}`;
  },
};
"#,
};

/// `ζ` as a phase-frilled bonnet: `frill`, `energy_density`, and `log_gradient` from `gl::bonnet`.
pub const ZETA_BONNET: Scene = Scene {
    name: "zeta-bonnet",
    tag: "zeta",
    title: "ζ phase bonnet",
    subtitle: "isophase frills of newton_flow + lamplight |ζ′/ζ|² · compiled from gl::bonnet",
    panel: r#"<b>ζ as a phase bonnet</b> · drag to pan · wheel to zoom<br>
  <span class="hint">
    every frill is an isophase curve (a streamline of <code>newton_flow</code>); each zero on σ = ½ is
    a full 2π phase turn radiating lamplight <code>energy_density(s) = |ζ′/ζ|²</code>.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "sigma",
            uniform: "u_sigma",
            label: "center σ",
            min: -2.0,
            max: 3.0,
            step: 0.01,
            default: 0.5,
        },
        SliderSocket {
            id: "t0",
            uniform: "u_t0",
            label: "height t",
            min: 6.0,
            max: 38.0,
            step: 0.05,
            default: 14.13,
        },
        SliderSocket {
            id: "span",
            uniform: "u_span",
            label: "span",
            min: 1.5,
            max: 16.0,
            step: 0.05,
            default: 7.5,
        },
        SliderSocket {
            id: "spacing",
            uniform: "u_spacing",
            label: "frill step",
            min: 0.25,
            max: core::f32::consts::PI,
            step: 0.01,
            default: 1.05,
        },
        SliderSocket {
            id: "width",
            uniform: "u_width",
            label: "frill width",
            min: 0.05,
            max: 0.75,
            step: 0.01,
            default: 0.22,
        },
        SliderSocket {
            id: "charge",
            uniform: "u_charge",
            label: "lamplight",
            min: 0.0,
            max: 1.5,
            step: 0.01,
            default: 0.65,
        },
    ],
    presets: &[
        Preset {
            label: "first zero γ₁",
            values: &[
                ("sigma", 0.5),
                ("t0", 14.13),
                ("span", 6.5),
                ("spacing", 1.05),
            ],
            accent: true,
        },
        Preset {
            label: "pair γ₂–γ₃",
            values: &[
                ("sigma", 0.5),
                ("t0", 23.0),
                ("span", 8.5),
                ("spacing", 0.78),
            ],
            accent: false,
        },
        Preset {
            label: "fine ruffles",
            values: &[("spacing", 0.45), ("width", 0.14), ("charge", 0.95)],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
vec3 bonnet_palette(float phase) {
  return 0.55 + 0.45 * cos(phase * 1.5 + vec3(0.0, 2.094, 4.188));
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.x;
  vec2 s = vec2(u_sigma, u_t0) + uv * u_span;

  vec2 z = zeta(s);
  float mag = length(z);
  float phase = atan(z.y, z.x);
  float energy = energy_density(s);
  float slope = length(log_gradient(s));

  float band = 0.08 + 0.92 * frill(phase + u_time * 0.25, u_spacing, u_width);
  float shade = 0.22 + 0.78 * smoothstep(0.0, 1.8, slope);
  vec3 tint = bonnet_palette(phase);

  float height_glow = exp(-abs(log(max(mag, 1e-6))) * 1.15);
  float lamp = u_charge * (1.0 - exp(-energy * 0.09));

  vec3 col = tint * band * shade * (0.35 + 0.85 * height_glow);
  col += vec3(1.0, 0.85, 0.48) * lamp * 0.85;

  float px = u_span / u_res.x;
  float crit = 1.0 - smoothstep(0.0, px * 1.5, abs(s.x - CRITICAL_LINE));
  col = mix(col, vec3(1.0, 0.92, 0.65), crit * 0.35);

  col = vec3(1.0) - exp(-col * 1.35);
  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"##,
    frame: r#"
return {
  drag(view, dx, dy, state) {
    const aspect = view.height / Math.max(view.width, 1);
    view.setSocket('sigma', state.sigma - dx * state.span);
    view.setSocket('t0', state.t0 + dy * state.span * aspect);
  },
  zoom(view, deltaY, state) {
    view.setSocket('span', state.span * Math.exp(deltaY * 0.0012));
  },
  hover(view, mx, my, state) {
    const aspect = view.height / Math.max(view.width, 1);
    const sig = state.sigma + (mx - 0.5) * state.span;
    const t = state.t0 + (my - 0.5) * state.span * aspect;
    return `s = ${sig.toFixed(3)} + ${t.toFixed(3)}i  ·  frill Δφ = ${state.spacing.toFixed(2)} rad`;
  },
};
"#,
};

/// Certified emission glow along the critical line using `emission(distance, delta)` from `gl::zeta`.
pub const ZETA_EMISSION: Scene = Scene {
    name: "zeta-emission",
    tag: "zeta",
    title: "critical-line emission",
    subtitle: "certified margin δ as luminous glow width · compiled from gl::zeta::emission",
    panel: r#"<b>Critical-line emission</b> · δ is the certified error margin<br>
  <span class="hint">
    <code>emission(length(zeta(s)), δ)</code> turns the numerical uncertainty bracket into physical
    glow width: tightening δ sharpens the zero-beacons on Re(s) = ½ until only true zeros survive.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "t0",
            uniform: "u_t0",
            label: "height t",
            min: 8.0,
            max: 42.0,
            step: 0.05,
            default: 18.0,
        },
        SliderSocket {
            id: "span",
            uniform: "u_span",
            label: "span",
            min: 2.0,
            max: 24.0,
            step: 0.1,
            default: 12.0,
        },
        SliderSocket {
            id: "delta",
            uniform: "u_delta",
            label: "margin δ",
            min: 0.01,
            max: 0.60,
            step: 0.01,
            default: 0.12,
        },
        SliderSocket {
            id: "exposure",
            uniform: "u_exposure",
            label: "exposure",
            min: 0.3,
            max: 3.0,
            step: 0.05,
            default: 1.35,
        },
    ],
    presets: &[
        Preset {
            label: "first 3 zeros",
            values: &[("t0", 19.5), ("span", 14.0), ("delta", 0.12)],
            accent: true,
        },
        Preset {
            label: "razor δ = 0.02",
            values: &[("delta", 0.02), ("exposure", 2.2)],
            accent: false,
        },
        Preset {
            label: "wide δ = 0.45",
            values: &[("delta", 0.45), ("exposure", 0.9)],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.y;
  vec2 s = vec2(CRITICAL_LINE + uv.x * u_span * 0.55, u_t0 + uv.y * u_span);

  vec2 z = zeta(s);
  float dist = length(z);
  float glow = emission(dist, u_delta);
  vec3 tint = domain_colour(s, u_time * 0.04);

  vec3 col = vec3(0.018, 0.024, 0.042);
  col += mix(tint, vec3(1.0, 0.88, 0.56), 0.55) * glow * u_exposure;
  col += tint * 0.14 * exp(-dist * 0.65);

  float px = u_span / u_res.y;
  float crit = 1.0 - smoothstep(0.0, px * 1.4, abs(s.x - CRITICAL_LINE));
  col += vec3(0.38, 0.78, 1.0) * crit * 0.25;

  col = vec3(1.0) - exp(-col);
  gl_FragColor = vec4(col, 1.0);
}
"##,
    frame: r#"
return {
  drag(view, dx, dy, state) {
    view.setSocket('t0', state.t0 + dy * state.span);
  },
  zoom(view, deltaY, state) {
    view.setSocket('span', state.span * Math.exp(deltaY * 0.0012));
  },
  hover(view, mx, my, state) {
    const aspect = view.width / Math.max(view.height, 1);
    const sig = 0.5 + (mx - 0.5) * state.span * 0.55 * aspect;
    const t = state.t0 + (my - 0.5) * state.span;
    return `s = ${sig.toFixed(3)} + ${t.toFixed(3)}i  ·  certified margin δ = ${state.delta.toFixed(2)}`;
  },
};
"#,
};

/// 3D Quaternion rotor sphere rendered with `qmul` and `qrot` from `gl::quaternion`.
pub const QUATERNION_ROTOR: Scene = Scene {
    name: "quaternion-rotor",
    tag: "geometry",
    title: "SU(2) quaternion rotor",
    subtitle: "3D sandwich q·v·q⁻¹ and double-cover spinor phase · compiled from gl::quaternion",
    panel: r#"<b>SU(2) Quaternion Rotor</b> · drag to orbit · sliders control the spinor angle<br>
  <span class="hint">
    every point on the sphere is rotated by the generated sandwich <code>qrot(q, p)</code>.
    sweep θ from 0 to 2π: the sphere returns home while the spinor ring turns half a cycle — the
    double cover <code>SU(2) → SO(3)</code> made visible.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "theta",
            uniform: "u_theta",
            label: "angle θ",
            min: 0.0,
            max: 2.0 * core::f32::consts::TAU,
            step: 0.01,
            default: core::f32::consts::FRAC_PI_2,
        },
        SliderSocket {
            id: "tilt",
            uniform: "u_tilt",
            label: "axis tilt",
            min: -core::f32::consts::FRAC_PI_2,
            max: core::f32::consts::FRAC_PI_2,
            step: 0.01,
            default: 0.55,
        },
        SliderSocket {
            id: "bands",
            uniform: "u_bands",
            label: "meridians",
            min: 4.0,
            max: 24.0,
            step: 1.0,
            default: 12.0,
        },
        SliderSocket {
            id: "speed",
            uniform: "u_speed",
            label: "spin rate",
            min: 0.0,
            max: 2.0,
            step: 0.02,
            default: 0.45,
        },
    ],
    presets: &[
        Preset {
            label: "quarter turn π/2",
            values: &[("theta", core::f32::consts::FRAC_PI_2), ("speed", 0.0)],
            accent: true,
        },
        Preset {
            label: "full 2π (q = −1!)",
            values: &[("theta", core::f32::consts::TAU), ("speed", 0.0)],
            accent: false,
        },
        Preset {
            label: "4π (q = +1)",
            values: &[("theta", 2.0 * core::f32::consts::TAU), ("speed", 0.0)],
            accent: false,
        },
        Preset {
            label: "free spin",
            values: &[("speed", 0.65)],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / min(u_res.x, u_res.y);
  vec2 p = uv * 2.45;
  float r2 = dot(p, p);

  vec3 bg = vec3(0.020, 0.026, 0.048) + vec3(0.025, 0.045, 0.085) * exp(-r2 * 0.65);

  float angle = u_theta + u_time * u_speed;
  float half_a = 0.5 * angle;
  vec3 axis = normalize(vec3(sin(u_tilt), cos(u_tilt), 0.35));
  vec4 q = vec4(cos(half_a), axis * sin(half_a));

  float ring_r = abs(length(p) - 1.12);
  float ring = 1.0 - smoothstep(0.008, 0.022, ring_r);
  vec3 spinor_col = q.x >= 0.0 ? vec3(0.42, 0.94, 0.72) : vec3(1.0, 0.42, 0.58);
  vec3 col = mix(bg, spinor_col, ring * 0.78);

  if (r2 <= 1.0) {
    vec3 n = vec3(p.x, p.y, sqrt(max(0.0, 1.0 - r2)));
    vec3 rn = qrot(q, n);

    float lon = atan(rn.z, rn.x);
    float lat = asin(clamp(rn.y, -1.0, 1.0));
    float m_line = smoothstep(0.86, 0.97, abs(cos(lon * u_bands * 0.5)));
    float p_line = smoothstep(0.86, 0.97, abs(cos(lat * u_bands * 0.5)));
    float eq = 1.0 - smoothstep(0.015, 0.045, abs(rn.y));

    vec3 base = mix(vec3(0.07, 0.14, 0.28), vec3(0.16, 0.48, 0.74), 0.5 + 0.5 * rn.y);
    base = mix(base, vec3(0.62, 0.88, 1.0), max(m_line, p_line) * 0.55);
    base = mix(base, vec3(1.0, 0.84, 0.45), eq * 0.85);

    float pole_d = length(rn - axis);
    base = mix(base, vec3(1.0, 0.96, 0.75), 1.0 - smoothstep(0.05, 0.11, pole_d));

    vec3 light = normalize(vec3(0.55, 0.65, 0.85));
    float diff = 0.25 + 0.75 * max(dot(n, light), 0.0);
    float spec = pow(max(dot(reflect(-light, n), vec3(0.0, 0.0, 1.0)), 0.0), 28.0);
    float rim = pow(1.0 - n.z, 2.8);

    col = base * diff + vec3(0.85, 0.94, 1.0) * spec * 0.45 + spinor_col * rim * 0.42;
  }

  gl_FragColor = vec4(col, 1.0);
}
"##,
    frame: r#"
return {
  drag(view, dx, dy, state) {
    view.setSocket('theta', (state.theta + dx * 6.28 + 12.57) % 12.57);
    view.setSocket('tilt', state.tilt + dy * 2.0);
  },
  hover(view, mx, my, state) {
    const half = 0.5 * (state.theta + view.time * state.speed);
    const sign = Math.cos(half) >= 0 ? '+1 (upper sheet)' : '−1 (lower sheet)';
    return `θ = ${((state.theta + view.time * state.speed) % 12.566).toFixed(2)} rad  ·  cos(θ/2) = ${Math.cos(half).toFixed(3)} · ${sign}`;
  },
};
"#,
};

/// The GLSL a scene's own `main` may call: what the prelude defines, plus the shader builtins.
///
/// This is the gate. A scene calling something nobody generated is a shader that fails to compile in a browser, and a
/// browser is the one place this crate cannot check -- so the names are checked here instead.
pub fn scene_calls_only_known_names(scene: &Scene, prelude: &str) -> Result<(), String> {
    let mut defined: Vec<&str> = Vec::new();
    for source in [prelude, scene.main] {
        for line in source.lines() {
            let trimmed = line.trim_start();
            for keyword in [
                "float ", "vec2 ", "vec3 ", "vec4 ", "int ", "void ", "bool ",
            ] {
                if let Some(rest) = trimmed.strip_prefix(keyword) {
                    if let Some(paren) = rest.find('(') {
                        defined.push(rest[..paren].trim());
                    }
                }
            }
        }
    }
    const BUILTINS: &[&str] = &[
        "abs",
        "acos",
        "all",
        "any",
        "asin",
        "atan",
        "ceil",
        "clamp",
        "cos",
        "cosh",
        "cross",
        "degrees",
        "determinant",
        "distance",
        "dot",
        "equal",
        "exp",
        "exp2",
        "faceforward",
        "floor",
        "fract",
        "greaterThan",
        "inversesqrt",
        "length",
        "lessThan",
        "log",
        "log2",
        "matrixCompMult",
        "max",
        "min",
        "mix",
        "mod",
        "normalize",
        "notEqual",
        "pow",
        "radians",
        "reflect",
        "refract",
        "sign",
        "sin",
        "sinh",
        "smoothstep",
        "sqrt",
        "step",
        "tan",
        "tanh",
        "texture2D",
        "transpose",
        "vec2",
        "vec3",
        "vec4",
        "mat2",
        "mat3",
        "mat4",
        "float",
        "int",
        "bool",
        "if",
        "for",
        "while",
        "return",
        "break",
        "switch",
        "main",
    ];
    for (index, _) in scene.main.match_indices('(') {
        let before = &scene.main[..index];
        let start = before
            .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
            .map(|at| at + 1)
            .unwrap_or(0);
        let name = &before[start..];
        if !name.is_empty() && !defined.contains(&name) && !BUILTINS.contains(&name) {
            return Err(format!(
                "scene `{}` calls `{name}`, which is neither a generated node nor a shader builtin",
                scene.name
            ));
        }
    }
    Ok(())
}

/// The reactive workbench chrome and styling.
const HEAD: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>maph — reactive portfolio</title>
<style>
  :root {
    --bg: #050811;
    --panel: rgba(9, 14, 26, 0.84);
    --panel-solid: #0a1020;
    --border: rgba(148, 180, 232, 0.18);
    --ink: #e2eaf8;
    --dim: #8394b4;
    --gold: #ffd479;
    --cyan: #62e3ff;
    --mint: #6cf0b5;
    --rose: #ff6b8b;
  }
  * { box-sizing: border-box; }
  html, body {
    margin: 0; height: 100%; background: var(--bg); color: var(--ink);
    font: 12px/1.45 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    overflow: hidden; display: flex; flex-direction: column;
  }

  header.bar {
    flex: 0 0 auto; z-index: 10;
    display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 14px;
    padding: 8px 14px;
    background: #080d18; border-bottom: 1px solid var(--border);
  }
  .brand h1 { margin: 0; font-size: 13.5px; font-weight: 700; letter-spacing: 0.03em; }
  .brand h1 span { color: var(--cyan); }
  .brand .sub { font-size: 10.5px; color: var(--dim); margin-top: 1px; }

  nav.tabs { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; }
  nav.tabs a {
    display: inline-flex; align-items: center; gap: 5px;
    padding: 4px 9px; border-radius: 7px; font-size: 11px;
    color: var(--dim); text-decoration: none;
    background: rgba(255, 255, 255, 0.03); border: 1px solid transparent;
    transition: border-color 0.12s, color 0.12s, background 0.12s;
  }
  nav.tabs a:hover { color: var(--ink); border-color: var(--border); }
  nav.tabs a.on {
    color: var(--cyan); background: rgba(98, 227, 255, 0.12);
    border-color: rgba(98, 227, 255, 0.42); font-weight: 600;
  }
  nav.tabs .tag {
    font-size: 9px; text-transform: uppercase; letter-spacing: 0.07em;
    color: var(--gold); opacity: 0.85;
  }

  .stage {
    flex: 1 1 auto; position: relative; min-height: 0; overflow: hidden;
  }
  canvas#view {
    position: absolute; inset: 0; width: 100%; height: 100%; display: block;
    cursor: grab;
  }
  canvas#view.dragging { cursor: grabbing; }

  aside.deck {
    position: absolute; right: 14px; top: 14px; bottom: 14px; z-index: 10; width: 256px;
    max-height: calc(100% - 28px); overflow-y: auto;
    padding: 11px 13px; border-radius: 12px;
    background: var(--panel); border: 1px solid var(--border);
    backdrop-filter: blur(12px); box-shadow: 0 14px 36px rgba(0, 0, 0, 0.45);
    display: flex; flex-direction: column; gap: 8px;
    height: fit-content;
  }
  .preset-row { display: flex; flex-wrap: wrap; gap: 5px; }
  .socket-list { display: flex; flex-direction: column; gap: 6px; }
  .socket-row {
    display: grid; grid-template-columns: 74px 1fr 42px; gap: 7px; align-items: center;
  }
  .socket-row label {
    color: var(--dim); font-size: 10px; text-transform: uppercase; letter-spacing: 0.06em;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .socket-row input[type=range] { width: 100%; accent-color: var(--gold); cursor: pointer; }
  .socket-row output {
    text-align: right; color: var(--gold); font-size: 10.5px; font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .deck-actions { display: flex; gap: 6px; padding-top: 4px; border-top: 1px solid var(--border); }
  .pill-btn {
    background: rgba(255, 212, 121, 0.07); color: var(--ink);
    border: 1px solid var(--border); border-radius: 7px;
    padding: 4px 7px; font: inherit; font-size: 10px; cursor: pointer;
    transition: border-color 0.12s, color 0.12s, background 0.12s;
  }
  .pill-btn:hover { border-color: var(--gold); color: var(--gold); }
  .pill-btn.accent {
    border-color: rgba(255, 212, 121, 0.45); color: var(--gold);
    background: rgba(255, 212, 121, 0.13);
  }
  .pill-btn.active {
    border-color: rgba(108, 240, 181, 0.48); color: var(--mint);
    background: rgba(108, 240, 181, 0.14);
  }
  .deck-actions .pill-btn { flex: 1; }

  .hud-bottom {
    position: absolute; left: 14px; top: 14px; bottom: 14px; z-index: 10;
    display: flex; flex-direction: column; justify-content: flex-end; gap: 6px;
    max-width: 36ch; pointer-events: none;
  }
  .panel, .readout {
    background: var(--panel); border: 1px solid var(--border);
    border-radius: 10px; padding: 8px 11px; backdrop-filter: blur(10px);
    box-shadow: 0 10px 24px rgba(0, 0, 0, 0.36); font-size: 11px;
    pointer-events: auto;
  }
  .panel { max-height: calc(100% - 44px); overflow-y: auto; }
  .panel b { color: #fff; font-weight: 600; }
  .panel code { color: var(--cyan); font-size: 10.5px; }
  .hint { color: var(--dim); }
  .q { color: #9ecbff; }
  .a { color: var(--gold); }
  .readout {
    font-size: 10.5px; color: var(--cyan); font-variant-numeric: tabular-nums;
    padding: 5px 10px;
  }
  .kbd-hint {
    color: var(--dim); font-size: 9.5px; text-align: center;
    padding-top: 2px; opacity: 0.85;
  }
  kbd {
    display: inline-block; padding: 0 4px; border-radius: 3px;
    background: rgba(255, 255, 255, 0.08); color: var(--ink); font: inherit; font-size: 9px;
  }
  body.ui-hidden aside.deck, body.ui-hidden .hud-bottom { display: none; }
  #error {
    position: fixed; left: 50%; top: 50%; transform: translate(-50%, -50%);
    max-width: 64ch; padding: 16px 20px; display: none; z-index: 30;
    color: #ffd7d7; background: rgba(60, 8, 8, 0.94); border: 1px solid #a33;
    border-radius: 10px; white-space: pre-wrap;
  }
  @media (max-width: 780px) {
    aside.deck { width: 218px; top: 10px; right: 10px; }
    .hud-bottom { left: 10px; bottom: 10px; max-width: 30ch; }
  }
</style>
</head>
<body>
<header class="bar">
  <div class="brand">
    <h1>maph · <span id="scene-title">reactive portfolio</span></h1>
    <div class="sub" id="scene-sub">generated from Rust gl nodes + declarative SliderSocket controls</div>
  </div>
  <nav class="tabs" id="nav"></nav>
</header>
<div class="stage">
  <canvas id="view"></canvas>
  <aside class="deck" id="deck"></aside>
  <div class="hud-bottom">
    <div class="readout" id="readout">hover canvas for live coordinates · drag to interact</div>
    <div class="panel" id="panel"></div>
  </div>
</div>
<div id="error"></div>
"#;

/// The driver: read each scene's shader, sockets, presets, and hooks, tearing down cleanly on switch.
const DRIVER: &str = r#"
const nav = document.getElementById('nav');
const deck = document.getElementById('deck');
const panel = document.getElementById('panel');
const readout = document.getElementById('readout');
const titleEl = document.getElementById('scene-title');
const subEl = document.getElementById('scene-sub');
const prelude = document.getElementById('prelude').textContent;
const scenes = [];

for (const holder of document.querySelectorAll('[data-scene]')) {
  const name = holder.dataset.scene;
  const meta = JSON.parse(document.getElementById('meta-' + name).textContent);
  scenes.push({
    name,
    tag: holder.dataset.tag,
    title: holder.dataset.title,
    subtitle: holder.dataset.subtitle,
    uniforms: holder.dataset.uniforms.split(' ').filter(Boolean),
    autoplay: holder.dataset.autoplay === 'true',
    sockets: meta.sockets || [],
    presets: meta.presets || [],
    body: document.getElementById('scene-' + name).textContent,
    note: document.getElementById('panel-' + name).innerHTML,
    make: new Function(held[name]),
  });
}

for (const scene of scenes) {
  const a = document.createElement('a');
  a.href = '#' + scene.name;
  a.dataset.name = scene.name;
  const tag = document.createElement('span');
  tag.className = 'tag';
  tag.textContent = scene.tag;
  a.appendChild(tag);
  a.appendChild(document.createTextNode(scene.title));
  nav.appendChild(a);
}

let activeView = null;

function show(name) {
  if (activeView && activeView.dispose) {
    activeView.dispose();
    activeView = null;
  }
  const scene = scenes.find((s) => s.name === name) || scenes[0];
  panel.innerHTML = scene.note;
  titleEl.textContent = scene.title;
  subEl.textContent = scene.subtitle;
  readout.textContent = 'hover canvas · drag to interact · wheel to zoom';
  for (const a of nav.querySelectorAll('a')) {
    a.classList.toggle('on', a.dataset.name === scene.name);
  }
  document.title = 'maph — ' + scene.title;
  const hooks = scene.make() || {};
  activeView = maphView({
    fragment: prelude + scene.body,
    uniforms: scene.uniforms,
    sockets: scene.sockets,
    presets: scene.presets,
    deck,
    readout,
    autoplay: scene.autoplay,
    frame: hooks.frame,
    drag: hooks.drag,
    dragX: hooks.dragX,
    zoom: hooks.zoom,
    hover: hooks.hover,
    key: hooks.key,
  });
}

addEventListener('keydown', (e) => {
  if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA')) return;
  if (e.key.toLowerCase() === 'h') document.body.classList.toggle('ui-hidden');
});
addEventListener('hashchange', () => show(location.hash.slice(1)));
show(location.hash.slice(1));
"#;

/// Render one scene's socket & preset metadata as JSON (for `<script type="application/json">`).
fn scene_meta_json(scene: &Scene) -> String {
    let sockets: Vec<serde_json::Value> = scene
        .sockets
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "uniform": s.uniform,
                "label": s.label,
                "min": s.min,
                "max": s.max,
                "step": s.step,
                "value": s.default,
            })
        })
        .collect();
    let presets: Vec<serde_json::Value> = scene
        .presets
        .iter()
        .map(|p| {
            let mut vals = serde_json::Map::new();
            for &(k, v) in p.values {
                vals.insert(k.to_string(), serde_json::json!(v));
            }
            serde_json::json!({
                "label": p.label,
                "accent": p.accent,
                "values": vals,
            })
        })
        .collect();
    serde_json::json!({ "sockets": sockets, "presets": presets }).to_string()
}

/// The whole reactive workbench page, as one self-contained HTML string.
///
/// One prelude: every scene shares it, and every [`SliderSocket`] uniform is declared once and
/// validated by [`scene_calls_only_known_names`].
pub fn page(prelude: &str) -> Result<String, String> {
    for scene in SCENES {
        scene_calls_only_known_names(scene, prelude)?;
    }

    let mut uniforms: Vec<&str> = Vec::new();
    for scene in SCENES {
        for uniform in scene.uniforms {
            if !uniforms.contains(uniform) {
                uniforms.push(uniform);
            }
        }
        for socket in scene.sockets {
            if !uniforms.contains(&socket.uniform) {
                uniforms.push(socket.uniform);
            }
        }
    }

    let mut out = String::from(HEAD);

    out.push_str("<script>\nconst held = {};\n</script>\n");

    out.push_str(
        "<script type=\"x-shader/x-fragment\" id=\"prelude\">\nprecision highp float;\n\n",
    );
    out.push_str("uniform vec2  u_res;\nuniform float u_time;\nuniform vec2  u_mouse;\n");
    for uniform in &uniforms {
        out.push_str(&format!("uniform float {uniform};\n"));
    }
    out.push('\n');
    out.push_str(prelude.trim_end());
    out.push_str("\n</script>\n");

    for scene in SCENES {
        out.push_str(&format!(
            "<script type=\"x-shader/x-fragment\" id=\"scene-{}\">\n{}\n</script>\n",
            scene.name,
            scene.main.trim()
        ));
        out.push_str(&format!(
            "<script type=\"application/json\" id=\"meta-{}\">{}</script>\n",
            scene.name,
            scene_meta_json(scene)
        ));
        out.push_str(&format!(
            "<div hidden id=\"panel-{}\">\n{}\n</div>\n",
            scene.name, scene.panel
        ));
        out.push_str(&format!(
            "<span data-scene=\"{}\" data-tag=\"{}\" data-title=\"{}\" data-subtitle=\"{}\" data-uniforms=\"{}\" data-autoplay=\"{}\"></span>\n",
            scene.name,
            scene.tag,
            scene.title,
            scene.subtitle,
            scene.uniforms.join(" "),
            scene.autoplay
        ));
        out.push_str(&format!(
            "<script>held[\"{}\"] = String.raw`\n{}\n`;</script>\n",
            scene.name,
            scene.frame.trim_end()
        ));
    }

    out.push_str("<script>\n");
    out.push_str(include_str!("view.js").trim_end());
    out.push_str("\n</script>\n");
    out.push_str("<script>");
    out.push_str(DRIVER);
    out.push_str("</script>\n</body>\n</html>\n");
    Ok(out)
}

/// The repository root, so the verb works from any directory.
fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Where the page lives.
const PORTFOLIO: &str = "web/portfolio.html";

/// Write the page, or print it, or compare it.
pub fn portfolio(write: Option<&str>, check: bool) -> Result<(), String> {
    let page = page(&maph::gl::prelude())?;
    match (write, check) {
        (Some(path), _) => {
            let root = root();
            let target = root.join(path);
            std::fs::write(&target, &page).map_err(|why| format!("{path}: {why}"))?;
            println!("portfolio: {path} written, {} byte(s)", page.len());
            Ok(())
        }
        (None, true) => {
            // The gate: the file on disk must be what the scenes say it is, or an entry edited in Rust and not
            // regenerated is a page that lies about the table.
            let path = root().join(PORTFOLIO);
            let on_disk =
                std::fs::read_to_string(&path).map_err(|why| format!("{PORTFOLIO}: {why}"))?;
            if on_disk == page {
                println!(
                    "portfolio: {PORTFOLIO} is current, {} scene(s)",
                    SCENES.len()
                );
                Ok(())
            } else {
                Err(format!(
                    "portfolio: {PORTFOLIO} is stale; run `maph portfolio --write {PORTFOLIO}`"
                ))
            }
        }
        (None, false) => {
            print!("{page}");
            Ok(())
        }
    }
}
