//! The portfolio: maph's analytic Desmos — every picture in one multi-pane observatory,
//! generated from a declarative Rust table of scenes and `SliderSocket` controls.
//!
//! # Visual language (unified Pebble observatory)
//!
//! Instead of a lone canvas with floating corner text, the workbench uses a clean 2-column
//! observatory grid:
//! - Left primary viewport (`1.38fr`): full WebGL canvas inside a framed instrument card with
//!   live coordinate HUD, expression pill, and drag/wheel interaction.
//! - Right inspector rail (`310px`): a synchronized live 2D analytic readout plot (orbit cycle
//!   spectrum, critical-line slice, emission profile, spinor phase wave) stacked above the
//!   Blender-inspired [`SliderSocket`] deck, [`Preset`] landmark buttons, and scene note.
//!
//! # What is generated and what is not
//!
//! The mathematics is generated: a scene's shader calls [`crate::gl`] nodes, and the prelude
//! they live in is [`crate::gl::prelude`]. Every shader call is statically checked by
//! [`scene_calls_only_known_names`] at generation time so calling an ungenerated function fails
//! the build rather than breaking silently in a browser.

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

/// One picture in the reactive observatory workbench.
pub struct Scene {
    /// The URL fragment and the key: `#galois-stars`.
    pub name: &'static str,
    /// Short category badge shown in the scene switcher (`algebra`, `zeta`, `geometry`).
    pub tag: &'static str,
    /// The link text, and the page title when the scene is active.
    pub title: &'static str,
    /// One-line subtitle shown in the workbench header.
    pub subtitle: &'static str,
    /// Primary viewport card header title.
    pub stage_title: &'static str,
    /// Linked 2D analytic side-plot title.
    pub plot_title: &'static str,
    /// Linked 2D analytic side-plot subtitle / legend.
    pub plot_meta: &'static str,
    /// Footer takeaway explanation.
    pub footer_note: &'static str,
    /// The note card in the inspector, as HTML.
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
    /// A JavaScript body returning hooks: `frame`, `drag`, `dragX`, `zoom`, `hover`, `expr`, `sidePlot`.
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

/// `σ_a` on the `q`-gon: direct sliders for `q` and `a`, plus live unit-group coprime spectrum.
pub const GALOIS_STARS: Scene = Scene {
    name: "galois-stars",
    tag: "algebra",
    title: "σ_a on the q-gon",
    subtitle: "cyclotomic roots ζ_q^k and Galois automorphism σ_a(ζ) = ζ^a · compiled from gl::cyclotomic",
    stage_title: "1. Cyclotomic Orbit Canvas · root_point + galois_point",
    plot_title: "2. Unit Group (Z/qZ)×",
    plot_meta: "mint = unit · rose = refused",
    footer_note: "Why maph refuses non-coprime exponents: when gcd(a, q) > 1, σ_a collapses the q-gon into a sub-polygon instead of a field automorphism.",
    panel: r#"<b>σ<sub>a</sub> on the <span class="q">q</span>-gon</b><br>
  <span class="q">q</span> = <span id="q">–</span> ·
  <span class="a">a</span> = <span id="a">–</span> ·
  gcd = <span id="g">–</span> · <span id="status">–</span><br>
  <span class="hint">
    gold = unit 1 · cyan = σ<sub>a</sub> chords · rose = conjugate mirror ζ ↦ ζ<sup>−1</sup>.
    drag horizontally across the canvas to scrub exponent <code>a</code>.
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
            label: "q=12, a=5 (unit)",
            values: &[("q", 12.0), ("a", 5.0)],
            accent: false,
        },
        Preset {
            label: "q=12, a=4 (refused)",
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
  vec2 p = rot2(uv * 2.45, -u_time * u_spin);

  float q = floor(u_q + 0.5);
  float a = mod(floor(u_a + 0.5), q);

  vec3 colour = vec3(0.016, 0.022, 0.042);
  float rad = length(p);
  colour += vec3(0.020, 0.036, 0.068) * exp(-rad * rad * 0.85);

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
  colour = mix(colour, vec3(0.14, 0.22, 0.38), 1.0 - smoothstep(0.002, 0.006, circle));
  colour = mix(colour, vec3(0.24, 0.32, 0.48), 1.0 - smoothstep(0.003, 0.009, gon));
  colour = mix(colour, vec3(1.00, 0.42, 0.56), (1.0 - smoothstep(0.0018, 0.005, mirror)) * u_mirror);
  colour += vec3(0.22, 0.52, 0.90) * exp(-star * 42.0) * 0.48;
  colour = mix(colour, vec3(0.38, 0.89, 1.00), 1.0 - smoothstep(0.0012, 0.0045, star));

  for (int k = 0; k < 16; k++) {
    float fk = float(k);
    if (fk >= q) break;
    vec2 v = root_point(fk, q);
    float d = length(p - v);
    colour += vec3(0.42, 0.76, 1.00) * exp(-d * 30.0) * 0.20;
    colour = mix(colour, vec3(0.92, 0.96, 1.00), 1.0 - smoothstep(0.012, 0.019, d));
  }
  float origin_dot = length(p - root_point(0.0, q));
  colour = mix(colour, vec3(1.00, 0.84, 0.48), 1.0 - smoothstep(0.018, 0.026, origin_dot));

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
  expr(view, state) {
    const q = Math.round(state.q);
    const a = Math.round(state.a) % q;
    const g = gcd(a, q);
    let phi = 0;
    for (let k = 1; k < q; k++) if (gcd(k, q) === 1) phi++;
    const tag = g === 1 && a > 0 ? '<b class="mint">UNIT</b>' : '<b class="rose">REFUSED</b>';
    return `σ<sub>${a}</sub>(ζ<sub>${q}</sub>) = ζ<sub>${q}</sub><sup>${a}</sup> · φ(${q}) = <b class="gold">${phi}</b> · ${tag}`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    const q = Math.round(state.q);
    const curA = Math.round(state.a) % q;
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 14 * dpr, padR = 14 * dpr, padT = 20 * dpr, padB = 24 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;
    const step = pw / q;

    for (let k = 0; k < q; k++) {
      const g = gcd(k, q);
      const isUnit = g === 1 && k > 0;
      const isCur = k === curA;
      const x = padL + k * step + 2 * dpr;
      const bw = Math.max(4 * dpr, step - 4 * dpr);
      const barH = isUnit ? ph * 0.78 : ph * (0.28 + 0.14 * Math.min(g, 3));
      const y = padT + ph - barH;
      ctx.fillStyle = isCur ? '#ffd479' : (isUnit ? 'rgba(108,240,181,0.72)' : 'rgba(255,107,139,0.45)');
      ctx.fillRect(x, y, bw, barH);
      if (isCur) {
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = 1.5 * dpr;
        ctx.strokeRect(x, y, bw, barH);
      }
      ctx.fillStyle = isCur ? '#ffd479' : '#8394b2';
      ctx.font = `${9.5 * dpr}px ui-monospace, monospace`;
      ctx.textAlign = 'center';
      ctx.fillText(String(k), x + bw * 0.5, h - 7 * dpr);
    }
    ctx.fillStyle = '#94a8c9';
    ctx.font = `${9.5 * dpr}px ui-monospace, monospace`;
    ctx.textAlign = 'left';
    ctx.fillText(`residues k ∈ [0, ${q - 1}] · selected a = ${curA} (gcd = ${gcd(curA, q)})`, padL, 12 * dpr);
  },
  frame(u, view, gl, state) {
    const q = Math.round(state.q);
    const a = Math.round(state.a) % q;
    const g = gcd(a, q);
    if (qEl) qEl.textContent = String(q);
    if (aEl) aEl.textContent = String(a);
    if (gEl) gEl.textContent = String(g);
    if (sEl) {
      sEl.textContent = g === 1 && a > 0 ? 'coprime · single star' : 'shares factor · refused';
      sEl.style.color = g === 1 && a > 0 ? '#6cf0b5' : '#ff6b8b';
    }
  },
};
"#,
};

/// Interactive complex domain colouring of `ζ(s)` with live Hardy-slice profile along the critical line.
pub const ZETA_DOMAIN: Scene = Scene {
    name: "zeta-domain",
    tag: "zeta",
    title: "ζ(s) domain colouring",
    subtitle: "hue = arg ζ(s) · halving rings = log|ζ(s)| · compiled from gl::zeta",
    stage_title: "1. Complex Plane s = σ + it · Domain Colouring",
    plot_title: "2. |ζ(σ + it)| Slice",
    plot_meta: "gold = t · rose = zeros",
    footer_note: "Every zero on Re(s) = ½ is a full rainbow pinwheel descending into a dark pit; the simple pole at s = 1 blooms white with opposite hue winding.",
    panel: r#"<b>Riemann ζ(s)</b> · drag to pan · wheel to zoom<br>
  <span class="hint">
    colours are lowered directly from <code>gl::zeta</code> (Euler–Maclaurin + Lanczos reflection).
    the gold vertical line marks the critical line <code>σ = ½</code>.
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
  col = mix(col, vec3(1.0, 0.94, 0.72), crit * 0.55);

  float pole = 1.0 - smoothstep(0.0, px * 6.0, length(s - vec2(1.0, 0.0)));
  col = mix(col, vec3(1.0), pole);

  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"##,
    frame: r#"
const ZEROS = [14.1347, 21.0220, 25.0109, 30.4249, 32.9351, 37.5862, 40.9187];
function approxZetaMag(sig, t) {
  // Lightweight Dirichlet-eta approximation for the 2D side-plot profile
  let re = 0, im = 0;
  const N = 36;
  for (let n = 1; n <= N; n++) {
    const sgn = (n & 1) ? 1 : -1;
    const ln = Math.log(n);
    const m = sgn * Math.exp(-sig * ln);
    re += m * Math.cos(-t * ln);
    im += m * Math.sin(-t * ln);
  }
  const dRe = 1 - Math.exp((1 - sig) * Math.LN2) * Math.cos(-t * Math.LN2);
  const dIm = -Math.exp((1 - sig) * Math.LN2) * Math.sin(-t * Math.LN2);
  const den = dRe * dRe + dIm * dIm + 1e-9;
  const zr = (re * dRe + im * dIm) / den;
  const zi = (im * dRe - re * dIm) / den;
  return Math.hypot(zr, zi);
}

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
    return `s = ${sig.toFixed(3)} + ${t.toFixed(3)}i  ·  |σ − ½| = ${Math.abs(sig - 0.5).toFixed(3)}`;
  },
  expr(view, state) {
    const off = Math.abs(state.sigma - 0.5);
    const badge = off < 0.02 ? '<b class="mint">ON CRITICAL LINE</b>' : `<b class="cyan">Δσ = ${off.toFixed(2)}</b>`;
    return `s = <b class="gold">${state.sigma.toFixed(2)}</b> + <b class="gold">${state.t0.toFixed(2)}i</b> · span ${state.span.toFixed(1)} · ${badge}`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 26 * dpr, padR = 10 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;
    const tMin = Math.max(0.5, state.t0 - state.span * 0.85);
    const tMax = Math.max(tMin + 2, state.t0 + state.span * 0.85);
    const xOf = (t) => padL + ((t - tMin) / (tMax - tMin)) * pw;
    const yOf = (m) => padT + ph - Math.min(1, m / 3.2) * ph;

    // Zero ticks
    for (const g of ZEROS) {
      if (g >= tMin && g <= tMax) {
        const x = xOf(g);
        ctx.strokeStyle = 'rgba(255,107,139,0.45)';
        ctx.lineWidth = 1 * dpr;
        ctx.beginPath(); ctx.moveTo(x, padT); ctx.lineTo(x, padT + ph); ctx.stroke();
        ctx.fillStyle = '#ff6b8b';
        ctx.beginPath(); ctx.arc(x, yOf(0), 2.8 * dpr, 0, Math.PI * 2); ctx.fill();
      }
    }

    // Current t marker
    const cx = xOf(state.t0);
    ctx.strokeStyle = 'rgba(255,212,121,0.75)';
    ctx.setLineDash([3 * dpr, 3 * dpr]);
    ctx.beginPath(); ctx.moveTo(cx, padT); ctx.lineTo(cx, padT + ph); ctx.stroke();
    ctx.setLineDash([]);

    // Curve |zeta(sigma + it)|
    ctx.strokeStyle = '#62e3ff';
    ctx.lineWidth = 1.8 * dpr;
    ctx.beginPath();
    const samples = 110;
    for (let i = 0; i <= samples; i++) {
      const t = tMin + (i / samples) * (tMax - tMin);
      const m = approxZetaMag(Math.max(0.15, state.sigma), t);
      const x = xOf(t), y = yOf(m);
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText(`|ζ(${state.sigma.toFixed(2)}+it)| for t ∈ [${tMin.toFixed(1)}, ${tMax.toFixed(1)}]`, padL, 12 * dpr);
    ctx.fillText(tMin.toFixed(1), padL, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText(tMax.toFixed(1), w - padR, h - 6 * dpr);
    ctx.textAlign = 'left';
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
    stage_title: "1. Phase-Frilled Bonnet · frill + energy_density + log_gradient",
    plot_title: "2. Isophase Frill",
    plot_meta: "gold = frill(φ) · Δφ",
    footer_note: "Every frill is a streamline of newton_flow(s) = −ζ/ζ′; each zero on σ = ½ is a full 2π phase turn radiating lamplight |ζ′/ζ|².",
    panel: r#"<b>ζ as a phase bonnet</b> · drag to pan · wheel to zoom<br>
  <span class="hint">
    every shader helper (<code>frill</code>, <code>energy_density</code>, <code>log_gradient</code>)
    is lowered from <code>crates/maph/src/gl/bonnet.rs</code>.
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
  expr(view, state) {
    const spokes = (2 * Math.PI / Math.max(state.spacing, 0.05)).toFixed(1);
    return `frills/zero ≈ <b class="gold">${spokes}</b> · width <b class="cyan">${state.width.toFixed(2)}</b> · lamplight <b class="mint">${state.charge.toFixed(2)}</b>`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 16 * dpr, padR = 12 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;

    ctx.strokeStyle = '#ffd479';
    ctx.lineWidth = 1.8 * dpr;
    ctx.beginPath();
    const N = 140;
    for (let i = 0; i <= N; i++) {
      const phi = -Math.PI + (i / N) * 2 * Math.PI;
      const cell = ((phi % state.spacing) + state.spacing) % state.spacing;
      const d = Math.min(cell, state.spacing - cell) / Math.max(state.spacing * 0.5, 1e-4);
      const val = Math.max(0, 1 - d / Math.max(state.width, 0.02));
      const smooth = val * val * (3 - 2 * val);
      const x = padL + (i / N) * pw;
      const y = padT + ph - smooth * ph * 0.88;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText(`frill(φ, Δφ=${state.spacing.toFixed(2)}, w=${state.width.toFixed(2)}) on [−π, π]`, padL, 12 * dpr);
    ctx.fillText('−π', padL, h - 6 * dpr);
    ctx.textAlign = 'center';
    ctx.fillText('0', padL + pw * 0.5, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText('+π', w - padR, h - 6 * dpr);
    ctx.textAlign = 'left';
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
    stage_title: "1. Certified Zero Beacons · emission(|ζ(s)|, δ)",
    plot_title: "2. Emission Curve",
    plot_meta: "gold = glow · rose = δ",
    footer_note: "Tightening the certified error margin δ sharpens the zero-beacons on Re(s) = ½ — turning numerical uncertainty into physical optical width.",
    panel: r#"<b>Critical-line emission</b> · δ is the certified error margin<br>
  <span class="hint">
    <code>emission(length(zeta(s)), δ)</code> lights up only where |ζ(s)| falls inside the certified
    error band around zero. drag vertically to climb up the critical strip.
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

  vec3 col = vec3(0.014, 0.020, 0.038);
  col += mix(tint, vec3(1.0, 0.88, 0.56), 0.55) * glow * u_exposure;
  col += tint * 0.14 * exp(-dist * 0.65);

  float px = u_span / u_res.y;
  float crit = 1.0 - smoothstep(0.0, px * 1.4, abs(s.x - CRITICAL_LINE));
  col += vec3(0.38, 0.78, 1.0) * crit * 0.28;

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
  expr(view, state) {
    return `t = <b class="gold">${state.t0.toFixed(2)}</b> · margin δ = <b class="rose">${state.delta.toFixed(2)}</b> · exposure <b class="cyan">${state.exposure.toFixed(2)}×</b>`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 18 * dpr, padR = 12 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;
    const dMax = 1.0;

    // Shaded error band [0, delta]
    const dx = padL + Math.min(1, state.delta / dMax) * pw;
    ctx.fillStyle = 'rgba(255,107,139,0.12)';
    ctx.fillRect(padL, padT, dx - padL, ph);
    ctx.strokeStyle = 'rgba(255,107,139,0.75)';
    ctx.setLineDash([3 * dpr, 3 * dpr]);
    ctx.beginPath(); ctx.moveTo(dx, padT); ctx.lineTo(dx, padT + ph); ctx.stroke();
    ctx.setLineDash([]);

    ctx.strokeStyle = '#ffd479';
    ctx.lineWidth = 2 * dpr;
    ctx.beginPath();
    for (let i = 0; i <= 100; i++) {
      const d = (i / 100) * dMax;
      const g = Math.exp(-(d * d) / Math.max(2 * state.delta * state.delta, 1e-5));
      const x = padL + (i / 100) * pw;
      const y = padT + ph - g * ph * 0.90;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText(`emission(d, δ=${state.delta.toFixed(2)}) vs |ζ(s)|`, padL, 12 * dpr);
    ctx.fillText('d = 0', padL, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText('d = 1.0', w - padR, h - 6 * dpr);
    ctx.textAlign = 'left';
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
    stage_title: "1. 3D Rotor Sphere · qrot(q, n) + Spinor Halo",
    plot_title: "2. Spinor cos(θ/2)",
    plot_meta: "mint = +1 · rose = −1",
    footer_note: "Sweep θ from 0 to 2π: the 3D sphere returns home while cos(θ/2) flips from +1 to −1 — exhibiting TheDoubleCoverHidesTheSign directly on the canvas.",
    panel: r#"<b>SU(2) Quaternion Rotor</b> · drag to orbit · sliders control the spinor angle<br>
  <span class="hint">
    every pixel on the sphere is rotated by the generated sandwich <code>qrot(q, n)</code> from
    <code>gl::quaternion</code>. the outer halo flips mint ↔ rose across the 2π sheet boundary.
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
            label: "π/2 turn",
            values: &[("theta", core::f32::consts::FRAC_PI_2), ("speed", 0.0)],
            accent: true,
        },
        Preset {
            label: "2π (q = −1!)",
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

  vec3 bg = vec3(0.016, 0.022, 0.044) + vec3(0.024, 0.046, 0.088) * exp(-r2 * 0.65);

  float angle = u_theta + u_time * u_speed;
  float half_a = 0.5 * angle;
  vec3 axis = normalize(vec3(sin(u_tilt), cos(u_tilt), 0.35));
  vec4 q = vec4(cos(half_a), axis * sin(half_a));

  float ring_r = abs(length(p) - 1.12);
  float ring = 1.0 - smoothstep(0.008, 0.022, ring_r);
  vec3 spinor_col = q.x >= 0.0 ? vec3(0.42, 0.94, 0.72) : vec3(1.0, 0.42, 0.58);
  vec3 col = mix(bg, spinor_col, ring * 0.80);

  if (r2 <= 1.0) {
    vec3 n = vec3(p.x, p.y, sqrt(max(0.0, 1.0 - r2)));
    vec3 rn = qrot(q, n);

    float lon = atan(rn.z, rn.x);
    float lat = asin(clamp(rn.y, -1.0, 1.0));
    float m_line = smoothstep(0.86, 0.97, abs(cos(lon * u_bands * 0.5)));
    float p_line = smoothstep(0.86, 0.97, abs(cos(lat * u_bands * 0.5)));
    float eq = 1.0 - smoothstep(0.015, 0.045, abs(rn.y));

    vec3 base = mix(vec3(0.06, 0.14, 0.28), vec3(0.16, 0.48, 0.76), 0.5 + 0.5 * rn.y);
    base = mix(base, vec3(0.38, 0.89, 1.0), max(m_line, p_line) * 0.55);
    base = mix(base, vec3(1.0, 0.84, 0.45), eq * 0.85);

    float pole_d = length(rn - axis);
    base = mix(base, vec3(1.0, 0.96, 0.75), 1.0 - smoothstep(0.05, 0.11, pole_d));

    vec3 light = normalize(vec3(0.55, 0.65, 0.85));
    float diff = 0.25 + 0.75 * max(dot(n, light), 0.0);
    float spec = pow(max(dot(reflect(-light, n), vec3(0.0, 0.0, 1.0)), 0.0), 28.0);
    float rim = pow(1.0 - n.z, 2.8);

    col = base * diff + vec3(0.85, 0.94, 1.0) * spec * 0.45 + spinor_col * rim * 0.45;
  }

  gl_FragColor = vec4(col, 1.0);
}
"##,
    frame: r#"
return {
  sidePlotLive: true,
  drag(view, dx, dy, state) {
    view.setSocket('theta', (state.theta + dx * 6.283 + 12.566) % 12.566);
    view.setSocket('tilt', state.tilt + dy * 2.0);
  },
  hover(view, mx, my, state) {
    const ang = (state.theta + view.time * state.speed) % (4 * Math.PI);
    const c = Math.cos(0.5 * ang);
    return `θ = ${ang.toFixed(2)} rad (${(ang / Math.PI).toFixed(2)}π)  ·  cos(θ/2) = ${c.toFixed(3)}`;
  },
  expr(view, state) {
    const ang = (state.theta + view.time * state.speed) % (4 * Math.PI);
    const c = Math.cos(0.5 * ang);
    const sheet = c >= 0 ? '<b class="mint">+1 SHEET</b>' : '<b class="rose">−1 SHEET</b>';
    return `q = <b class="gold">${c.toFixed(2)}</b> + ${Math.sin(0.5 * ang).toFixed(2)}·û · ${sheet}`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 16 * dpr, padR = 12 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;
    const midY = padT + ph * 0.5;
    const FOUR_PI = 4 * Math.PI;

    // Zero baseline & 2pi marker
    ctx.strokeStyle = 'rgba(131,148,178,0.28)';
    ctx.lineWidth = 1 * dpr;
    ctx.beginPath(); ctx.moveTo(padL, midY); ctx.lineTo(w - padR, midY); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(padL + pw * 0.5, padT); ctx.lineTo(padL + pw * 0.5, padT + ph); ctx.stroke();

    // cos(theta/2) colored by sign
    for (let i = 1; i <= 120; i++) {
      const a0 = ((i - 1) / 120) * FOUR_PI, a1 = (i / 120) * FOUR_PI;
      const y0 = midY - Math.cos(0.5 * a0) * ph * 0.42;
      const y1 = midY - Math.cos(0.5 * a1) * ph * 0.42;
      ctx.strokeStyle = Math.cos(0.5 * a1) >= 0 ? '#6cf0b5' : '#ff6b8b';
      ctx.lineWidth = 1.9 * dpr;
      ctx.beginPath();
      ctx.moveTo(padL + ((i - 1) / 120) * pw, y0);
      ctx.lineTo(padL + (i / 120) * pw, y1);
      ctx.stroke();
    }

    // Current angle dot
    const cur = ((state.theta + view.time * state.speed) % FOUR_PI + FOUR_PI) % FOUR_PI;
    const cx = padL + (cur / FOUR_PI) * pw;
    const cy = midY - Math.cos(0.5 * cur) * ph * 0.42;
    ctx.fillStyle = '#ffd479';
    ctx.beginPath(); ctx.arc(cx, cy, 3.8 * dpr, 0, Math.PI * 2); ctx.fill();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText('spinor scalar q₀ = cos(θ/2) over [0, 4π]', padL, 12 * dpr);
    ctx.fillText('0', padL, h - 6 * dpr);
    ctx.textAlign = 'center';
    ctx.fillText('2π (−1)', padL + pw * 0.5, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText('4π (+1)', w - padR, h - 6 * dpr);
    ctx.textAlign = 'left';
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
                if let Some(rest) = trimmed.strip_prefix(keyword)
                    && let Some(paren) = rest.find('(')
                {
                    defined.push(rest[..paren].trim());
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

/// The unified Pebble-observatory workbench shell ("analytic Desmos").
const HEAD: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>maph · analytic workbench</title>
<style>
  :root {
    --bg: #04070e;
    --hdr: #080d18;
    --panel: #0b111e;
    --card: #0d1424;
    --border: #1c2b47;
    --ink: #e3ebf9;
    --dim: #8394b2;
    --gold: #ffd479;
    --cyan: #62e3ff;
    --mint: #6cf0b5;
    --rose: #ff6b8b;
    --violet: #b694ff;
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
    padding: 9px 15px; background: var(--hdr); border-bottom: 1px solid var(--border);
  }
  .brand h1 { margin: 0; font-size: 14.5px; font-weight: 700; letter-spacing: 0.03em; }
  .brand h1 span { color: var(--cyan); }
  .brand .sub { font-size: 10.5px; color: var(--dim); margin-top: 1px; }

  nav.tabs { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; }
  nav.tabs a {
    display: inline-flex; align-items: center; gap: 5px;
    padding: 4px 10px; border-radius: 999px; font-size: 11px;
    color: var(--dim); text-decoration: none;
    background: #10182b; border: 1px solid #22324f;
    transition: border-color 0.12s, color 0.12s, background 0.12s;
  }
  nav.tabs a:hover { color: #fff; border-color: var(--cyan); }
  nav.tabs a.on {
    color: var(--cyan); background: rgba(98, 227, 255, 0.14);
    border-color: rgba(98, 227, 255, 0.55); font-weight: 700;
  }
  nav.tabs .tag {
    font-size: 9px; text-transform: uppercase; letter-spacing: 0.07em;
    color: var(--gold); opacity: 0.9;
  }

  main.bench {
    flex: 1 1 auto; min-height: 0;
    display: grid; grid-template-columns: minmax(0, 1.45fr) 316px; gap: 10px; padding: 10px 12px;
  }
  body.ui-hidden main.bench { grid-template-columns: 1fr; }
  body.ui-hidden aside.rail, body.ui-hidden footer.foot { display: none; }

  .pane {
    position: relative; display: flex; flex-direction: column; min-height: 0;
    background: var(--panel); border: 1px solid var(--border); border-radius: 12px; overflow: hidden;
  }
  .phdr {
    flex: 0 0 auto; display: flex; justify-content: space-between; align-items: center; gap: 8px;
    padding: 6px 11px; background: rgba(8, 13, 24, 0.94); border-bottom: 1px solid var(--border);
  }
  .phdr .t {
    font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.07em; color: var(--dim);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .phdr .t b { color: var(--ink); }
  .phdr .m { font-size: 10px; color: var(--cyan); font-variant-numeric: tabular-nums; white-space: nowrap; }

  .cwrap { flex: 1 1 auto; position: relative; min-height: 0; background: #03050a; }
  canvas#view { position: absolute; inset: 0; width: 100%; height: 100%; display: block; cursor: grab; }
  canvas#view.dragging { cursor: grabbing; }

  .expr-pill {
    position: absolute; left: 10px; top: 10px; z-index: 5; pointer-events: none;
    padding: 5px 10px; border-radius: 8px;
    background: rgba(5, 9, 18, 0.84); border: 1px solid var(--border);
    backdrop-filter: blur(8px); font-size: 11px; color: var(--ink); font-variant-numeric: tabular-nums;
  }
  .expr-pill b.mint { color: var(--mint); }
  .expr-pill b.gold { color: var(--gold); }
  .expr-pill b.rose { color: var(--rose); }
  .expr-pill b.cyan { color: var(--cyan); }

  .readout {
    position: absolute; left: 10px; bottom: 10px; z-index: 5; pointer-events: none;
    padding: 5px 10px; border-radius: 8px;
    background: rgba(5, 9, 18, 0.84); border: 1px solid var(--border);
    backdrop-filter: blur(8px); font-size: 10.5px; color: var(--cyan); font-variant-numeric: tabular-nums;
  }

  aside.rail {
    display: flex; flex-direction: column; gap: 10px; min-height: 0; overflow-y: auto;
  }
  .pane.plot-pane { flex: 0 0 176px; }
  canvas#side-plot { width: 100%; height: 100%; display: block; background: #04070e; }

  .pane.ctrl-pane { flex: 1 1 auto; min-height: 0; overflow-y: auto; }
  .ctrl-body { padding: 10px 12px; display: flex; flex-direction: column; gap: 10px; }
  .deck-section { display: flex; flex-direction: column; gap: 6px; }
  .sec-hdr {
    display: flex; justify-content: space-between; align-items: baseline;
    font-size: 9.5px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--dim);
  }
  .sec-hdr strong { color: var(--ink); font-size: 10px; text-transform: none; letter-spacing: 0; }

  .preset-row { display: flex; flex-wrap: wrap; gap: 5px; }
  .socket-list { display: flex; flex-direction: column; gap: 6px; }
  .socket-row {
    background: #0d1527; border: 1px solid #1b2a47; border-radius: 8px; padding: 6px 9px;
    display: flex; flex-direction: column; gap: 3px;
  }
  .socket-top { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
  .socket-row label {
    color: var(--dim); font-size: 10px; text-transform: uppercase; letter-spacing: 0.06em;
  }
  .socket-row output {
    color: var(--gold); font-size: 11px; font-weight: 700; font-variant-numeric: tabular-nums;
  }
  .socket-row input[type=range] { width: 100%; margin: 0; accent-color: var(--gold); cursor: pointer; }

  .deck-actions { display: flex; gap: 6px; }
  .pill-btn {
    background: rgba(255, 212, 121, 0.07); color: var(--ink);
    border: 1px solid var(--border); border-radius: 7px;
    padding: 5px 8px; font: inherit; font-size: 10.5px; cursor: pointer;
    transition: border-color 0.12s, color 0.12s, background 0.12s;
  }
  .pill-btn:hover { border-color: var(--gold); color: var(--gold); }
  .pill-btn.crit {
    border-color: rgba(255, 107, 139, 0.55); color: #ffb3c4; background: rgba(255, 107, 139, 0.13);
  }
  .pill-btn.on {
    border-color: rgba(108, 240, 181, 0.48); color: var(--mint); background: rgba(108, 240, 181, 0.14);
  }
  .deck-actions .pill-btn { flex: 1; }

  .note-box {
    background: #080d18; border: 1px solid var(--border); border-radius: 8px;
    padding: 8px 10px; font-size: 11px; color: var(--ink); line-height: 1.5;
  }
  .note-box b { color: #fff; }
  .note-box code { color: var(--cyan); font-size: 10.5px; }
  .note-box .hint { color: var(--dim); }
  .q { color: #9ecbff; }
  .a { color: var(--gold); }

  .kbd-hint { color: var(--dim); font-size: 9.5px; text-align: center; opacity: 0.85; }
  kbd {
    display: inline-block; padding: 0 4px; border-radius: 3px;
    background: rgba(255, 255, 255, 0.08); color: var(--ink); font: inherit; font-size: 9px;
  }

  footer.foot {
    flex: 0 0 auto; display: flex; justify-content: space-between; align-items: center; gap: 12px;
    padding: 6px 15px; background: var(--hdr); border-top: 1px solid var(--border);
    font-size: 10.5px; color: var(--dim);
  }
  footer.foot b { color: var(--ink); }

  #error {
    position: fixed; left: 50%; top: 50%; transform: translate(-50%, -50%);
    max-width: 64ch; padding: 16px 20px; display: none; z-index: 30;
    color: #ffd7d7; background: rgba(60, 8, 8, 0.94); border: 1px solid #a33;
    border-radius: 10px; white-space: pre-wrap;
  }
  @media (max-width: 860px) {
    main.bench { grid-template-columns: 1fr; grid-template-rows: minmax(260px, 1fr) 260px; }
    .pane.plot-pane { display: none; }
  }
</style>
</head>
<body>
<header class="bar">
  <div class="brand">
    <h1>maph · <span id="scene-title">analytic workbench</span></h1>
    <div class="sub" id="scene-sub">compiled from Rust #[glsl] nodes + Blender-style SliderSocket controls</div>
  </div>
  <nav class="tabs" id="nav"></nav>
</header>
<main class="bench">
  <section class="pane">
    <div class="phdr">
      <div class="t" id="stage-title"><b>1. Live GPU Viewport</b></div>
      <div class="m">drag · wheel zoom · h zen mode</div>
    </div>
    <div class="cwrap">
      <canvas id="view"></canvas>
      <div class="expr-pill" id="expr-box">initializing...</div>
      <div class="readout" id="readout">hover canvas for live coordinates</div>
    </div>
  </section>
  <aside class="rail">
    <section class="pane plot-pane">
      <div class="phdr">
        <div class="t" id="plot-title"><b>2. Analytic Readout</b></div>
        <div class="m" id="plot-meta">live</div>
      </div>
      <div class="cwrap"><canvas id="side-plot"></canvas></div>
    </section>
    <section class="pane ctrl-pane">
      <div class="phdr">
        <div class="t"><b>3. SliderSocket Deck</b></div>
        <div class="m">live uniforms</div>
      </div>
      <div class="ctrl-body">
        <div id="deck"></div>
        <div class="note-box" id="panel"></div>
      </div>
    </section>
  </aside>
</main>
<footer class="foot">
  <div id="foot-note"><b>maph</b> · every shader function is compiled from verified Rust source.</div>
  <div><b>maph portfolio</b> · one verified GLSL prelude · zero build step</div>
</footer>
<div id="error"></div>
"#;

/// The driver: read each scene's shader, sockets, presets, and hooks, tearing down cleanly on switch.
const DRIVER: &str = r#"
const nav = document.getElementById('nav');
const deck = document.getElementById('deck');
const panel = document.getElementById('panel');
const readout = document.getElementById('readout');
const exprBox = document.getElementById('expr-box');
const sideCanvas = document.getElementById('side-plot');
const titleEl = document.getElementById('scene-title');
const subEl = document.getElementById('scene-sub');
const stageTitleEl = document.getElementById('stage-title');
const plotTitleEl = document.getElementById('plot-title');
const plotMetaEl = document.getElementById('plot-meta');
const footNoteEl = document.getElementById('foot-note');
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
    stageTitle: holder.dataset.stageTitle,
    plotTitle: holder.dataset.plotTitle,
    plotMeta: holder.dataset.plotMeta,
    footerNote: holder.dataset.footerNote,
    uniforms: holder.dataset.uniforms.split(' ').filter(Boolean),
    autoplay: holder.dataset.autoplay === 'true',
    sockets: meta.sockets || [],
    presets: meta.presets || [],
    body: document.getElementById('scene-' + name).textContent,
    note: document.getElementById('panel-' + name).innerHTML,
    make: new Function(document.getElementById('hook-' + name).textContent),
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
  stageTitleEl.innerHTML = '<b>' + scene.stageTitle + '</b>';
  plotTitleEl.innerHTML = '<b>' + scene.plotTitle + '</b>';
  plotMetaEl.textContent = scene.plotMeta;
  footNoteEl.innerHTML = '<b>Note:</b> ' + scene.footerNote;
  readout.textContent = 'hover canvas · drag to interact · wheel to zoom';
  exprBox.textContent = scene.title;
  for (const a of nav.querySelectorAll('a')) {
    a.classList.toggle('on', a.dataset.name === scene.name);
  }
  document.title = 'maph · ' + scene.title;
  const hooks = scene.make() || {};
  activeView = maphView({
    fragment: prelude + scene.body,
    uniforms: scene.uniforms,
    sockets: scene.sockets,
    presets: scene.presets,
    deck,
    readout,
    exprBox,
    sideCanvas,
    sidePlot: hooks.sidePlot,
    sidePlotLive: Boolean(hooks.sidePlotLive),
    expr: hooks.expr,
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
  if (e.key.toLowerCase() === 'h') {
    document.body.classList.toggle('ui-hidden');
    window.dispatchEvent(new Event('resize'));
  }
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

fn escape_attr(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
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
            "<span data-scene=\"{}\" data-tag=\"{}\" data-title=\"{}\" data-subtitle=\"{}\" data-stage-title=\"{}\" data-plot-title=\"{}\" data-plot-meta=\"{}\" data-footer-note=\"{}\" data-uniforms=\"{}\" data-autoplay=\"{}\"></span>\n",
            scene.name,
            escape_attr(scene.tag),
            escape_attr(scene.title),
            escape_attr(scene.subtitle),
            escape_attr(scene.stage_title),
            escape_attr(scene.plot_title),
            escape_attr(scene.plot_meta),
            escape_attr(scene.footer_note),
            scene.uniforms.join(" "),
            scene.autoplay
        ));
        // Store the scene's JS hook body as a plain text script tag (never parsed as a JS template literal,
        // so backticks and `${...}` inside scene hook code survive verbatim with zero escaping).
        out.push_str(&format!(
            "<script type=\"text/x-maph-js\" id=\"hook-{}\">\n{}\n</script>\n",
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
