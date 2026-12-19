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

/// 3D logarithmic penny-funnel terrain of `ζ(s)`: `y = log|ζ(s)|` with orthogonal Smith-chart gridlines.
pub const ZETA_DOMAIN: Scene = Scene {
    name: "zeta-domain",
    tag: "zeta 3D",
    title: "ζ(s) 3D funnel",
    subtitle: "3D surface y = log|ζ(s)| · orthogonal Smith-chart grid (|ζ| rings + arg ζ meridians) · gl::zeta",
    stage_title: "1. 3D Logarithmic Funnel · y = log|ζ(σ + it)|",
    plot_title: "2. |ζ(½ + it)| Slice",
    plot_meta: "gold = t · rose = zeros",
    footer_note: "Holomorphic maps are conformal like a Smith chart: log|ζ| rings and arg ζ phase rays stay perpendicular as they plunge down each zero's penny-machine throat.",
    panel: r#"<b>3D ζ(s) Penny-Funnel</b> · drag to orbit · wheel to zoom<br>
  <span class="hint">
    zeros on <code>σ = ½</code> plunge down into logarithmic throats while <code>arg ζ</code> winds a full 2π around the neck (quantized circulation); the simple pole at <code>s = 1</code> erupts as a spire.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "t0",
            uniform: "u_t0",
            label: "height t",
            min: -2.0,
            max: 32.0,
            step: 0.05,
            default: 14.13,
        },
        SliderSocket {
            id: "yaw",
            uniform: "u_yaw",
            label: "orbit yaw",
            min: -core::f32::consts::PI,
            max: core::f32::consts::PI,
            step: 0.01,
            default: 0.62,
        },
        SliderSocket {
            id: "pitch",
            uniform: "u_pitch",
            label: "orbit pitch",
            min: 0.16,
            max: 1.50,
            step: 0.01,
            default: 0.78,
        },
        SliderSocket {
            id: "dist",
            uniform: "u_dist",
            label: "cam dist",
            min: 3.0,
            max: 14.0,
            step: 0.05,
            default: 7.4,
        },
        SliderSocket {
            id: "relief",
            uniform: "u_relief",
            label: "funnel depth",
            min: 0.25,
            max: 2.0,
            step: 0.02,
            default: 1.05,
        },
        SliderSocket {
            id: "rings",
            uniform: "u_rings",
            label: "smith grid",
            min: 0.0,
            max: 1.0,
            step: 0.01,
            default: 0.65,
        },
    ],
    presets: &[
        Preset {
            label: "γ₁ penny funnel",
            values: &[
                ("t0", 14.13),
                ("yaw", 0.62),
                ("pitch", 0.78),
                ("dist", 7.4),
                ("relief", 1.1),
            ],
            accent: true,
        },
        Preset {
            label: "down the throat",
            values: &[
                ("t0", 14.13),
                ("yaw", 0.08),
                ("pitch", 1.38),
                ("dist", 5.6),
                ("relief", 1.35),
            ],
            accent: false,
        },
        Preset {
            label: "pole spire s=1",
            values: &[
                ("t0", 0.0),
                ("yaw", 0.72),
                ("pitch", 0.62),
                ("dist", 8.2),
                ("relief", 0.95),
            ],
            accent: false,
        },
        Preset {
            label: "canyon γ₁–γ₂",
            values: &[
                ("t0", 17.6),
                ("yaw", 1.24),
                ("pitch", 0.50),
                ("dist", 9.6),
                ("relief", 1.15),
            ],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
float zeta_funnel_h(vec2 s) {
  vec2 z = zeta(s);
  float l = clamp(log(length(z) + 1e-5), -3.6, 2.2);
  return u_relief * l * 0.55;
}

vec3 funnel_normal(vec2 s, float eps) {
  float h0 = zeta_funnel_h(s);
  float hx = zeta_funnel_h(s + vec2(eps, 0.0));
  float hz = zeta_funnel_h(s + vec2(0.0, eps));
  return normalize(vec3(h0 - hx, eps, h0 - hz));
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.y;
  vec3 target = vec3(CRITICAL_LINE, -0.35 * u_relief, u_t0);
  vec3 eye = target + u_dist * vec3(
    cos(u_pitch) * sin(u_yaw),
    sin(u_pitch),
    cos(u_pitch) * cos(u_yaw)
  );

  vec3 fwd = normalize(target - eye);
  vec3 right = normalize(cross(fwd, vec3(0.0, 1.0, 0.0)));
  vec3 up = cross(right, fwd);
  vec3 rd = normalize(fwd + uv.x * right * 1.15 + uv.y * up * 1.15);

  vec3 sky = mix(vec3(0.014, 0.020, 0.040), vec3(0.032, 0.056, 0.105), clamp(rd.y * 1.6 + 0.35, 0.0, 1.0));
  vec3 col = sky;

  float y_hi = 1.25 * u_relief;
  float y_lo = -2.05 * u_relief;
  float t_near = 0.2;
  float t_far = 26.0;
  if (abs(rd.y) > 1e-4) {
    float t1 = (y_hi - eye.y) / rd.y;
    float t2 = (y_lo - eye.y) / rd.y;
    t_near = max(0.2, min(t1, t2));
    t_far = min(26.0, max(t1, t2));
  }

  bool hit = false;
  float t_hit = t_far;
  if (t_far > t_near) {
    float dt = (t_far - t_near) / 24.0;
    float t_prev = t_near;
    vec3 p0 = eye + rd * t_prev;
    float d_prev = p0.y - zeta_funnel_h(p0.xz);
    for (int i = 1; i <= 24; i++) {
      float t_cur = t_near + dt * float(i);
      vec3 p = eye + rd * t_cur;
      float d = p.y - zeta_funnel_h(p.xz);
      if (d <= 0.0) {
        float lo = t_prev;
        float hi = t_cur;
        for (int j = 0; j < 4; j++) {
          float mid = 0.5 * (lo + hi);
          vec3 pm = eye + rd * mid;
          if (pm.y - zeta_funnel_h(pm.xz) > 0.0) {
            lo = mid;
          } else {
            hi = mid;
          }
        }
        t_hit = 0.5 * (lo + hi);
        hit = true;
        break;
      }
      t_prev = t_cur;
      d_prev = d;
    }
  }

  if (hit) {
    vec3 pos = eye + rd * t_hit;
    vec2 s = pos.xz;
    vec2 z = zeta(s);
    float mag = length(z);
    float l = log(mag + 1e-6);
    float phase = atan(z.y, z.x);
    float hue = fract(phase / TAU + 0.5);

    vec3 n = funnel_normal(s, 0.045);
    vec3 light = normalize(vec3(0.55, 0.78, 0.35));
    float diff = 0.28 + 0.72 * max(dot(n, light), 0.0);
    vec3 hvec = normalize(light - rd);
    float spec = pow(max(dot(n, hvec), 0.0), 36.0);
    float fres = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);

    // Orthogonal Smith-chart grid: log|zeta| halving rings and phase spokes
    float log_grid = 1.0 - smoothstep(0.0, 0.14, abs(sin(PI * l * 1.45)));
    float ang_grid = 1.0 - smoothstep(0.0, 0.12, abs(sin(phase * 6.0)));
    float swirl = pow(0.5 + 0.5 * cos(phase * 3.0 - l * 2.2 - u_time * 1.1), 5.0);

    vec3 base = hsv(hue, 0.84, 0.96);
    float throat_ao = smoothstep(-3.8, -0.4, l);
    base *= (0.30 + 0.70 * throat_ao);
    base = mix(base, vec3(0.05, 0.08, 0.14), log_grid * 0.55 * u_rings);
    base = mix(base, vec3(0.92, 0.97, 1.0), ang_grid * 0.28 * u_rings);
    base += vec3(0.55, 0.92, 1.0) * swirl * 0.16 * u_rings;

    // Gold critical-line ribbon draped down the 3D canyon
    float crit = 1.0 - smoothstep(0.0, 0.042, abs(s.x - CRITICAL_LINE));
    base = mix(base, vec3(1.0, 0.86, 0.45), crit * 0.75);

    // Warm glow deep in the zero throat
    float pit_glow = exp(-max(l + 3.2, 0.0) * 1.35);
    col = base * diff + vec3(0.75, 0.90, 1.0) * spec * 0.48 + vec3(0.32, 0.72, 1.0) * fres * 0.22;
    col += vec3(1.0, 0.82, 0.48) * pit_glow * 0.28;

    float fog = 1.0 - exp(-max(t_hit - 3.0, 0.0) * 0.075);
    col = mix(col, sky, clamp(fog, 0.0, 1.0));
  }

  col = vec3(1.0) - exp(-col * 1.25);
  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"##,
    frame: r#"
const ZEROS = [14.1347, 21.0220, 25.0109, 30.4249];
function approxZetaMag(sig, t) {
  let re = 0, im = 0;
  for (let n = 1; n <= 36; n++) {
    const sgn = (n & 1) ? 1 : -1;
    const ln = Math.log(n);
    const m = sgn * Math.exp(-sig * ln);
    re += m * Math.cos(-t * ln);
    im += m * Math.sin(-t * ln);
  }
  const dRe = 1 - Math.exp((1 - sig) * Math.LN2) * Math.cos(-t * Math.LN2);
  const dIm = -Math.exp((1 - sig) * Math.LN2) * Math.sin(-t * Math.LN2);
  const den = dRe * dRe + dIm * dIm + 1e-9;
  return Math.hypot((re * dRe + im * dIm) / den, (im * dRe - re * dIm) / den);
}

return {
  drag(view, dx, dy, state) {
    view.setSocket('yaw', state.yaw - dx * 3.6);
    view.setSocket('pitch', state.pitch + dy * 2.2);
  },
  zoom(view, deltaY, state) {
    view.setSocket('dist', state.dist * Math.exp(deltaY * 0.001));
  },
  hover(view, mx, my, state) {
    return `3D orbit · target s = 0.50 + ${state.t0.toFixed(2)}i  ·  yaw ${state.yaw.toFixed(2)}  ·  pitch ${state.pitch.toFixed(2)}`;
  },
  expr(view, state) {
    return `y = <b class="gold">${state.relief.toFixed(2)}</b>·ln|ζ(s)| · target <b class="cyan">½ + ${state.t0.toFixed(2)}i</b> · <b class="mint">3D CONFORMAL</b>`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 26 * dpr, padR = 10 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;
    const tMin = Math.max(0.5, state.t0 - 5.5);
    const tMax = tMin + 11.0;
    const xOf = (t) => padL + ((t - tMin) / (tMax - tMin)) * pw;
    const yOf = (m) => padT + ph - Math.min(1, m / 3.0) * ph;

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
    const cx = xOf(state.t0);
    ctx.strokeStyle = 'rgba(255,212,121,0.8)';
    ctx.setLineDash([3 * dpr, 3 * dpr]);
    ctx.beginPath(); ctx.moveTo(cx, padT); ctx.lineTo(cx, padT + ph); ctx.stroke();
    ctx.setLineDash([]);

    ctx.strokeStyle = '#62e3ff';
    ctx.lineWidth = 1.8 * dpr;
    ctx.beginPath();
    for (let i = 0; i <= 110; i++) {
      const t = tMin + (i / 110) * (tMax - tMin);
      const x = xOf(t), y = yOf(approxZetaMag(0.5, t));
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText(`|ζ(½ + it)| · t ∈ [${tMin.toFixed(1)}, ${tMax.toFixed(1)}]`, padL, 12 * dpr);
    ctx.fillText(tMin.toFixed(1), padL, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText(tMax.toFixed(1), w - padR, h - 6 * dpr);
    ctx.textAlign = 'left';
  },
};
"#,
};

/// 3D pleated phase bonnet: physical 3D ruffles sculpted by `frill(arg ζ)` and lit by `energy_density`.
pub const ZETA_BONNET: Scene = Scene {
    name: "zeta-bonnet",
    tag: "zeta 3D",
    title: "ζ 3D phase bonnet",
    subtitle: "3D sculpted crochet pleats from frill(arg ζ) + glowing lamplight |ζ′/ζ|² · gl::bonnet",
    stage_title: "1. 3D Sculpted Phase Bonnet · frill + energy_density",
    plot_title: "2. Pleat Profile",
    plot_meta: "gold = frill(φ) · Δφ",
    footer_note: "Each 3D ridge is a solid isophase pleat along newton_flow(s) = −ζ/ζ′ — orbiting reveals the pleated crown around each zero without flat rolling-shutter distortion.",
    panel: r#"<b>3D ζ Phase Bonnet</b> · drag to orbit · wheel to zoom<br>
  <span class="hint">
    <code>frill(phase, Δφ, w)</code> physically sculpts 3D crochet pleats out of the ζ manifold while <code>energy_density(s)</code> lights every zero crater like a warm lamp underneath.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "t0",
            uniform: "u_t0",
            label: "height t",
            min: 6.0,
            max: 32.0,
            step: 0.05,
            default: 14.13,
        },
        SliderSocket {
            id: "yaw",
            uniform: "u_yaw",
            label: "orbit yaw",
            min: -core::f32::consts::PI,
            max: core::f32::consts::PI,
            step: 0.01,
            default: -0.58,
        },
        SliderSocket {
            id: "pitch",
            uniform: "u_pitch",
            label: "orbit pitch",
            min: 0.18,
            max: 1.48,
            step: 0.01,
            default: 0.72,
        },
        SliderSocket {
            id: "spacing",
            uniform: "u_spacing",
            label: "pleat step",
            min: 0.35,
            max: core::f32::consts::PI,
            step: 0.01,
            default: 0.88,
        },
        SliderSocket {
            id: "ruffle",
            uniform: "u_ruffle",
            label: "pleat height",
            min: 0.0,
            max: 1.2,
            step: 0.01,
            default: 0.55,
        },
        SliderSocket {
            id: "charge",
            uniform: "u_charge",
            label: "lamplight",
            min: 0.0,
            max: 1.5,
            step: 0.01,
            default: 0.85,
        },
    ],
    presets: &[
        Preset {
            label: "γ₁ pleated crown",
            values: &[
                ("t0", 14.13),
                ("yaw", -0.58),
                ("pitch", 0.72),
                ("spacing", 0.88),
                ("ruffle", 0.55),
            ],
            accent: true,
        },
        Preset {
            label: "pair γ₂–γ₃",
            values: &[
                ("t0", 23.0),
                ("yaw", -0.92),
                ("pitch", 0.58),
                ("spacing", 0.75),
                ("ruffle", 0.62),
            ],
            accent: false,
        },
        Preset {
            label: "deep crochet",
            values: &[("spacing", 0.52), ("ruffle", 0.92), ("charge", 1.15)],
            accent: false,
        },
        Preset {
            label: "low skim",
            values: &[("yaw", 1.18), ("pitch", 0.28), ("ruffle", 0.68)],
            accent: false,
        },
    ],
    autoplay: false,
    main: r##"
vec3 bonnet_palette(float phase) {
  return 0.54 + 0.46 * cos(phase * 1.4 + vec3(0.0, 2.094, 4.188));
}

float bonnet_height(vec2 s) {
  vec2 z = zeta(s);
  float l = clamp(log(length(z) + 1e-5), -3.2, 2.0);
  float phase = atan(z.y, z.x);
  float pleat = frill(phase, u_spacing, 0.38);
  return 0.36 * l + 0.42 * u_ruffle * pleat;
}

vec3 bonnet_normal(vec2 s, float eps) {
  float h0 = bonnet_height(s);
  float hx = bonnet_height(s + vec2(eps, 0.0));
  float hz = bonnet_height(s + vec2(0.0, eps));
  return normalize(vec3(h0 - hx, eps, h0 - hz));
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.y;
  float cam_dist = 7.2;
  vec3 target = vec3(CRITICAL_LINE, -0.15, u_t0);
  float yaw = u_yaw + u_time * 0.14;
  vec3 eye = target + cam_dist * vec3(
    cos(u_pitch) * sin(yaw),
    sin(u_pitch),
    cos(u_pitch) * cos(yaw)
  );

  vec3 fwd = normalize(target - eye);
  vec3 right = normalize(cross(fwd, vec3(0.0, 1.0, 0.0)));
  vec3 up = cross(right, fwd);
  vec3 rd = normalize(fwd + uv.x * right * 1.12 + uv.y * up * 1.12);

  vec3 sky = mix(vec3(0.014, 0.020, 0.042), vec3(0.036, 0.052, 0.095), clamp(rd.y * 1.5 + 0.35, 0.0, 1.0));
  vec3 col = sky;

  float y_hi = 0.85 + 0.48 * u_ruffle;
  float y_lo = -1.25;
  float t_near = 0.2;
  float t_far = 22.0;
  if (abs(rd.y) > 1e-4) {
    float t1 = (y_hi - eye.y) / rd.y;
    float t2 = (y_lo - eye.y) / rd.y;
    t_near = max(0.2, min(t1, t2));
    t_far = min(22.0, max(t1, t2));
  }

  bool hit = false;
  float t_hit = t_far;
  if (t_far > t_near) {
    float dt = (t_far - t_near) / 48.0;
    float t_prev = t_near;
    for (int i = 1; i <= 48; i++) {
      float t_cur = t_near + dt * float(i);
      vec3 p = eye + rd * t_cur;
      float d = p.y - bonnet_height(p.xz);
      if (d <= 0.0) {
        float lo = t_prev;
        float hi = t_cur;
        for (int j = 0; j < 5; j++) {
          float mid = 0.5 * (lo + hi);
          vec3 pm = eye + rd * mid;
          if (pm.y - bonnet_height(pm.xz) > 0.0) {
            lo = mid;
          } else {
            hi = mid;
          }
        }
        t_hit = 0.5 * (lo + hi);
        hit = true;
        break;
      }
      t_prev = t_cur;
    }
  }

  if (hit) {
    vec3 pos = eye + rd * t_hit;
    vec2 s = pos.xz;
    vec2 z = zeta(s);
    float phase = atan(z.y, z.x);
    float pleat = frill(phase, u_spacing, 0.38);
    float energy = energy_density(s);
    vec3 n = bonnet_normal(s, 0.04);

    vec3 key = normalize(vec3(0.62, 0.74, 0.32));
    vec3 fill = normalize(vec3(-0.70, 0.35, -0.55));
    float diff = 0.22 + 0.72 * max(dot(n, key), 0.0) + 0.18 * max(dot(n, fill), 0.0);
    float spec = pow(max(dot(n, normalize(key - rd)), 0.0), 42.0);
    float rim = pow(1.0 - max(dot(n, -rd), 0.0), 2.6);

    vec3 tint = bonnet_palette(phase);
    vec3 fabric = mix(tint * 0.42, tint * 1.15, pleat);
    float lamp = u_charge * (1.0 - exp(-energy * 0.10));

    float crit = 1.0 - smoothstep(0.0, 0.036, abs(s.x - CRITICAL_LINE));
    fabric = mix(fabric, vec3(1.0, 0.90, 0.55), crit * 0.45);

    col = fabric * diff + vec3(0.88, 0.94, 1.0) * spec * 0.55 + tint * rim * 0.28;
    col += vec3(1.0, 0.80, 0.42) * lamp * (0.65 + 0.35 * pleat);

    float fog = 1.0 - exp(-max(t_hit - 3.5, 0.0) * 0.08);
    col = mix(col, sky, clamp(fog, 0.0, 1.0));
  }

  col = vec3(1.0) - exp(-col * 1.25);
  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"##,
    frame: r#"
return {
  drag(view, dx, dy, state) {
    view.setSocket('yaw', state.yaw - dx * 3.6);
    view.setSocket('pitch', state.pitch + dy * 2.2);
  },
  hover(view, mx, my, state) {
    return `3D bonnet · t = ${state.t0.toFixed(2)}  ·  pleats/zero ≈ ${(2 * Math.PI / state.spacing).toFixed(1)}  ·  height ${state.ruffle.toFixed(2)}`;
  },
  expr(view, state) {
    const spokes = (2 * Math.PI / Math.max(state.spacing, 0.05)).toFixed(1);
    return `3D pleats/zero ≈ <b class="gold">${spokes}</b> · height <b class="cyan">${state.ruffle.toFixed(2)}</b> · lamp <b class="mint">${state.charge.toFixed(2)}</b>`;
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
      const d = Math.abs(Math.sin(Math.PI * phi / state.spacing));
      const t = Math.min(1, d / 0.38);
      const val = 1 - t * t * (3 - 2 * t);
      const x = padL + (i / N) * pw;
      const y = padT + ph - val * state.ruffle * ph * 0.78;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText(`3D pleat relief: ${state.ruffle.toFixed(2)}·frill(φ, Δφ=${state.spacing.toFixed(2)})`, padL, 12 * dpr);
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

/// 3D Critical-Line Laser: look straight down `Re(s) = 1/2` into a white beam shooting to `±i∞`, or orbit sideways.
pub const ZETA_EMISSION: Scene = Scene {
    name: "zeta-emission",
    tag: "zeta 3D",
    title: "3D critical-line laser",
    subtitle: "3D ray-cylinder emission along Re(s) = ½ over the complex plane · gl::zeta::emission",
    stage_title: "1. 3D Critical-Line Beam · ray_cylinder + emission(|ζ|, δ)",
    plot_title: "2. Optical Depth",
    plot_meta: "gold = beam glow · rose = δ",
    footer_note: "Sight straight down σ = ½ and the ray integrates the full length of the critical-line tube into a blazing white laser shooting to +i∞; step sideways (Δσ) to resolve the individual zeros.",
    panel: r#"<b>3D Critical-Line Laser</b> · drag to look around · wheel changes eye height<br>
  <span class="hint">
    the beam runs along <code>σ = ½</code> just above the complex plane. shrink <code>δ</code> or set <code>Δσ = 0, yaw = 0</code> to stare straight down the white laser into space.
  </span>"#,
    uniforms: &[],
    sockets: &[
        SliderSocket {
            id: "yaw",
            uniform: "u_yaw",
            label: "look yaw",
            min: -1.6,
            max: 1.6,
            step: 0.01,
            default: 0.0,
        },
        SliderSocket {
            id: "pitch",
            uniform: "u_pitch",
            label: "look pitch",
            min: -0.85,
            max: 0.25,
            step: 0.01,
            default: -0.07,
        },
        SliderSocket {
            id: "height",
            uniform: "u_height",
            label: "eye height",
            min: 0.08,
            max: 5.5,
            step: 0.02,
            default: 0.42,
        },
        SliderSocket {
            id: "sigma",
            uniform: "u_sigma",
            label: "off-line Δσ",
            min: -3.5,
            max: 3.5,
            step: 0.02,
            default: 0.0,
        },
        SliderSocket {
            id: "delta",
            uniform: "u_delta",
            label: "beam δ",
            min: 0.01,
            max: 0.50,
            step: 0.01,
            default: 0.11,
        },
        SliderSocket {
            id: "exposure",
            uniform: "u_exposure",
            label: "exposure",
            min: 0.4,
            max: 3.0,
            step: 0.05,
            default: 1.55,
        },
    ],
    presets: &[
        Preset {
            label: "laser down +i∞",
            values: &[
                ("yaw", 0.0),
                ("pitch", -0.05),
                ("height", 0.26),
                ("sigma", 0.0),
                ("delta", 0.10),
                ("exposure", 1.75),
            ],
            accent: true,
        },
        Preset {
            label: "razor δ = 0.02",
            values: &[
                ("yaw", 0.0),
                ("pitch", -0.03),
                ("height", 0.20),
                ("sigma", 0.0),
                ("delta", 0.02),
                ("exposure", 2.35),
            ],
            accent: false,
        },
        Preset {
            label: "side flyover",
            values: &[
                ("yaw", -0.48),
                ("pitch", -0.28),
                ("height", 2.10),
                ("sigma", 2.05),
                ("delta", 0.14),
                ("exposure", 1.35),
            ],
            accent: false,
        },
        Preset {
            label: "high aerial",
            values: &[
                ("yaw", -0.28),
                ("pitch", -0.62),
                ("height", 4.60),
                ("sigma", 1.50),
                ("delta", 0.18),
                ("exposure", 1.20),
            ],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
float ray_beam_depth(vec3 ro, vec3 rd, float radius, float beam_y) {
  vec2 o = vec2(ro.x, ro.y - beam_y);
  vec2 d = vec2(rd.x, rd.y);
  float a = dot(d, d);
  if (a < 1e-6) {
    return (dot(o, o) <= radius * radius) ? 60.0 : 0.0;
  }
  float b = 2.0 * dot(o, d);
  float c = dot(o, o) - radius * radius;
  float disc = b * b - 4.0 * a * c;
  if (disc <= 0.0) return 0.0;
  float r = sqrt(disc);
  float t0 = max((-b - r) / (2.0 * a), 0.0);
  float t1 = min((-b + r) / (2.0 * a), 85.0);
  return max(0.0, t1 - t0);
}

float closest_beam_t(vec3 ro, vec3 rd, float beam_y) {
  vec2 o = vec2(ro.x, ro.y - beam_y);
  vec2 d = vec2(rd.x, rd.y);
  float a = dot(d, d);
  if (a < 1e-6) return ro.z + 10.0;
  float s = max(-dot(o, d) / a, 0.0);
  return ro.z + s * rd.z;
}

float ray_line_dist(vec3 ro, vec3 rd, float beam_y) {
  // Perpendicular distance from the 3D ray to the 3D beam axis (0, beam_y, t) for t >= ro.z
  vec2 o = vec2(ro.x, ro.y - beam_y);
  vec2 d = vec2(rd.x, rd.y);
  float a = dot(d, d);
  if (a < 1e-6) return length(o);
  float s = max(-dot(o, d) / a, 0.0);
  vec3 closest_on_ray = ro + rd * s;
  vec3 closest_on_beam = vec3(0.0, beam_y, max(closest_on_ray.z, ro.z));
  return length(closest_on_ray - closest_on_beam);
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.y;
  float beam_y = 0.28;
  vec3 eye = vec3(u_sigma, u_height, 8.0 + mod(u_time * 0.45, 22.0));

  vec3 fwd = vec3(sin(u_yaw) * cos(u_pitch), sin(u_pitch), cos(u_yaw) * cos(u_pitch));
  vec3 right = normalize(cross(vec3(0.0, 1.0, 0.0), fwd));
  vec3 up = cross(fwd, right);
  vec3 rd = normalize(fwd + uv.x * right * 1.15 + uv.y * up * 1.15);

  // Pitch-dark deep space sky with a crisp cold horizon band
  vec3 sky = mix(vec3(0.006, 0.010, 0.022), vec3(0.018, 0.036, 0.075), exp(-abs(rd.y) * 14.0));
  vec3 col = sky;

  // Ground plane y = 0: the complex plane s = (0.5 + x) + i z
  if (rd.y < -0.0005) {
    float ground_t = -eye.y / rd.y;
    if (ground_t > 0.0 && ground_t < 90.0) {
      vec2 p = eye.xz + rd.xz * ground_t;
      vec2 s = vec2(CRITICAL_LINE + p.x, p.y);
      // Stay cleanly inside the float Lanczos reflection budget (REFLECTION_REACH = 30.0)
      // so far-horizon pixels never hit 0/0 NaN in cgamma_lanczos!
      float reach = length(s - vec2(CRITICAL_LINE, 0.0));
      float valid = 1.0 - smoothstep(REFLECTION_REACH - 4.0, REFLECTION_REACH - 0.5, reach);
      vec3 gcol = vec3(0.012, 0.018, 0.036);
      if (valid > 0.001) {
        vec2 z = zeta(s);
        float mag = length(z);
        vec3 dom = domain_colour(s, p.y) * 0.34;
        dom *= smoothstep(-8.5, -4.5, log(mag + 1e-12));
        gcol = mix(gcol, dom, valid);
      }

      // Crisp dark-observatory grid on the complex plane
      vec2 gf = abs(fract(p) - 0.5);
      float glines = smoothstep(0.475, 0.5, max(gf.x, gf.y));
      gcol = gcol * 0.80 + vec3(0.08, 0.20, 0.36) * glines * 0.32;

      // Ground glow under the critical line x = 0
      float line_glow = emission(abs(p.x), max(u_delta * 1.1, 0.025));
      gcol += vec3(0.42, 0.78, 1.0) * line_glow * 0.45;

      float fog = 1.0 - exp(-ground_t * 0.065);
      col = mix(gcol, sky, fog);
    }
  }

  // 3D Critical-Line Laser Beam along (x = 0, y = beam_y, z -> +infinity)
  // Compute angular separation from the beam line at each ray's closest point
  float r_core = max(u_delta * 0.42, 0.008);
  float depth = ray_beam_depth(eye, rd, r_core, beam_y);
  vec2 o = vec2(eye.x, eye.y - beam_y);
  vec2 d = vec2(rd.x, rd.y);
  float a = dot(d, d);
  float s_min = (a > 1e-6) ? max(-dot(o, d) / a, 0.0) : 10.0;
  float dist_to_axis = length(o + d * s_min);
  float t_beam = clamp(eye.z + s_min * rd.z, 0.0, REFLECTION_REACH - 1.5);

  // Angular thickness falls off cleanly with distance along the ray
  float ang_dist = dist_to_axis / max(s_min + 0.6, 0.6);
  vec3 sheath_tint = mix(domain_colour(vec2(CRITICAL_LINE, t_beam), t_beam), vec3(0.48, 0.84, 1.0), 0.55);

  float forward_mask = smoothstep(0.0, 0.35, rd.z);
  float outer_halo = exp(-ang_dist / max(u_delta * 0.65, 0.014)) * forward_mask;
  float inner_core = exp(-(ang_dist * ang_dist) / max(r_core * r_core * 0.35, 0.00004)) * forward_mask;

  vec3 laser = sheath_tint * (depth * 0.09 + outer_halo * 0.55);
  laser += vec3(1.0, 0.99, 0.97) * (depth * 0.24 + inner_core * 3.4);

  // Pinpoint vanishing star flare straight at +i infinity when aligned down the line
  vec3 inf_dir = vec3(0.0, 0.0, 1.0);
  float align_eye = exp(-dot(o, o) * 2.2);
  float align_ray = pow(max(dot(rd, inf_dir), 0.0), 420.0);
  laser += vec3(1.0, 0.98, 0.92) * align_eye * align_ray * 8.0;

  col += laser;
  col = vec3(1.0) - exp(-col * u_exposure);
  gl_FragColor = vec4(pow(col, vec3(0.95)), 1.0);
}
"##,
    frame: r#"
return {
  drag(view, dx, dy, state) {
    view.setSocket('yaw', state.yaw + dx * 2.4);
    view.setSocket('pitch', state.pitch + dy * 1.6);
  },
  zoom(view, deltaY, state) {
    view.setSocket('height', state.height * Math.exp(deltaY * 0.001));
  },
  hover(view, mx, my, state) {
    const aligned = Math.abs(state.sigma) < 0.08 && Math.abs(state.yaw) < 0.08;
    return `eye (σ=${(0.5 + state.sigma).toFixed(2)}, y=${state.height.toFixed(2)})  ·  δ=${state.delta.toFixed(2)}  ·  ${aligned ? 'AXIAL LASER LOCKED' : 'oblique view'}`;
  },
  expr(view, state) {
    const aligned = Math.abs(state.sigma) < 0.12 && Math.abs(state.yaw) < 0.12;
    const mode = aligned ? '<b class="gold">WHITE LASER LOCK</b>' : '<b class="cyan">OBLIQUE FILAMENT</b>';
    return `Δσ = <b class="gold">${state.sigma.toFixed(2)}</b> · δ = <b class="rose">${state.delta.toFixed(2)}</b> · ${mode}`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 18 * dpr, padR = 12 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;

    // Cross-section optical depth vs viewing angle away from critical line
    ctx.strokeStyle = '#ffd479';
    ctx.lineWidth = 2 * dpr;
    ctx.beginPath();
    for (let i = 0; i <= 120; i++) {
      const ang = -1.2 + (i / 120) * 2.4;
      const sinA = Math.abs(Math.sin(ang));
      const pathLen = Math.min(20, (2 * state.delta) / Math.max(sinA, state.delta / 10));
      const intensity = 1 - Math.exp(-pathLen * 0.25 * state.exposure);
      const x = padL + (i / 120) * pw;
      const y = padT + ph - intensity * ph * 0.90;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    }
    ctx.stroke();

    // Current yaw marker
    const curX = padL + ((Math.max(-1.2, Math.min(1.2, state.yaw)) + 1.2) / 2.4) * pw;
    ctx.strokeStyle = 'rgba(255,107,139,0.8)';
    ctx.setLineDash([3 * dpr, 3 * dpr]);
    ctx.beginPath(); ctx.moveTo(curX, padT); ctx.lineTo(curX, padT + ph); ctx.stroke();
    ctx.setLineDash([]);

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText(`beam optical depth vs yaw (δ = ${state.delta.toFixed(2)})`, padL, 12 * dpr);
    ctx.fillText('−70°', padL, h - 6 * dpr);
    ctx.textAlign = 'center';
    ctx.fillText('0° (laser!)', padL + pw * 0.5, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText('+70°', w - padR, h - 6 * dpr);
    ctx.textAlign = 'left';
  },
};
"#,
};

/// 3D Quaternion Rotor: a physical tangent arrow riding on S² + piercing rotation axis + twisted Dirac spinor belt.
pub const QUATERNION_ROTOR: Scene = Scene {
    name: "quaternion-rotor",
    tag: "geometry 3D",
    title: "SU(2) tangent arrow & belt",
    subtitle: "UT(S²) ≅ SO(3): a tangent arrow on the sphere rotated by qrot(q, v) + 3D Dirac spinor belt · gl::quaternion",
    stage_title: "1. Tangent Arrow on S² + Dirac Spinor Belt · qrot(q, v)",
    plot_title: "2. Spinor cos(θ/2)",
    plot_meta: "mint = +1 · rose = −1",
    footer_note: "Every 3D rotation is a point + unit tangent arrow on S² (UT(S²) ≅ SO(3)). At 2π the gold tangent arrow returns home, but the 3D Dirac belt still has a 180° twist (rose, q = −1); 4π untwists it back to mint (q = +1).",
    panel: r#"<b>Tangent Arrow on S² + Dirac Belt</b> · drag to orbit 3D camera<br>
  <span class="hint">
    <b>gold arrow</b> = tangent vector riding on S² · <b>white rod</b> = rotation axis û · <b>ribbon</b> = Dirac spinor belt twisting by θ/2 (mint = +1 sheet, rose = −1 sheet).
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
            min: -1.35,
            max: 1.35,
            step: 0.01,
            default: 0.42,
        },
        SliderSocket {
            id: "yaw",
            uniform: "u_yaw",
            label: "cam yaw",
            min: -core::f32::consts::PI,
            max: core::f32::consts::PI,
            step: 0.01,
            default: 0.62,
        },
        SliderSocket {
            id: "pitch",
            uniform: "u_pitch",
            label: "cam pitch",
            min: -1.1,
            max: 1.1,
            step: 0.01,
            default: 0.36,
        },
        SliderSocket {
            id: "speed",
            uniform: "u_speed",
            label: "spin rate",
            min: 0.0,
            max: 2.0,
            step: 0.02,
            default: 0.55,
        },
    ],
    presets: &[
        Preset {
            label: "π/2 turn",
            values: &[("theta", core::f32::consts::FRAC_PI_2), ("speed", 0.0)],
            accent: true,
        },
        Preset {
            label: "2π (belt twisted!)",
            values: &[("theta", core::f32::consts::TAU), ("speed", 0.0)],
            accent: false,
        },
        Preset {
            label: "4π (belt flat!)",
            values: &[("theta", 2.0 * core::f32::consts::TAU), ("speed", 0.0)],
            accent: false,
        },
        Preset {
            label: "live spin",
            values: &[("speed", 0.65)],
            accent: false,
        },
    ],
    autoplay: true,
    main: r##"
float sd_capsule(vec3 p, vec3 a, vec3 b, float r) {
  vec3 pa = p - a;
  vec3 ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h) - r;
}

float sd_cone_tip(vec3 p, vec3 base, vec3 tip, float r0) {
  vec3 ba = tip - base;
  float len = length(ba);
  vec3 pa = p - base;
  float h = clamp(dot(pa, ba) / max(len * len, 1e-6), 0.0, 1.0);
  float rad = r0 * (1.0 - h);
  return length(pa - ba * h) - rad;
}

vec2 scene_sdf(vec3 p, vec4 q, vec3 axis, float angle) {
  // Base point on S^2 and tangent arrow basis, rotated live by generated qrot
  vec3 p0 = normalize(vec3(0.0, 0.18, 0.98));
  vec3 t0 = normalize(vec3(1.0, 0.0, 0.0));
  vec3 b0 = normalize(cross(p0, t0));

  vec3 bp = qrot(q, p0);
  vec3 bt = qrot(q, t0);
  vec3 bb = qrot(q, b0);

  // 1. Rotation axis rod + north arrowhead
  float d_axis = min(
    sd_capsule(p, -axis * 1.48, axis * 1.48, 0.022),
    sd_cone_tip(p, axis * 1.42, axis * 1.66, 0.068)
  );
  vec2 res = vec2(d_axis, 1.0);

  // 2. Gold tangent arrow pinned to S^2 at bp
  vec3 a_start = bp * 1.015;
  vec3 a_neck = a_start + bt * 0.56;
  vec3 a_tip = a_start + bt * 0.78;
  float d_gold = min(length(p - a_start) - 0.068, sd_capsule(p, a_start, a_neck, 0.032));
  d_gold = min(d_gold, sd_cone_tip(p, a_neck, a_tip, 0.088));
  if (d_gold < res.x) res = vec2(d_gold, 2.0);

  // 3. Cyan bitangent companion arrow in the tangent plane
  vec3 c_neck = a_start + bb * 0.34;
  vec3 c_tip = a_start + bb * 0.48;
  float d_cyan = min(sd_capsule(p, a_start, c_neck, 0.020), sd_cone_tip(p, c_neck, c_tip, 0.056));
  if (d_cyan < res.x) res = vec2(d_cyan, 3.0);

  // 4. Ghost start arrow at theta = 0 for reference
  float d_ghost = sd_capsule(p, p0 * 1.015, p0 * 1.015 + t0 * 0.55, 0.013);
  if (d_ghost < res.x) res = vec2(d_ghost, 4.0);

  // 5. 3D Dirac Spinor Belt: ribbon extending straight out to the right (+x) from the sphere equator,
  // twisting cleanly by theta/2 along its length so 2pi = 180 deg twist (rose) and 4pi = flat (mint)!
  vec3 belt_dir = normalize(vec3(1.0, 0.0, 0.12) - axis * dot(vec3(1.0, 0.0, 0.12), axis));
  vec3 belt_side = normalize(cross(axis, belt_dir));
  float s_along = dot(p, belt_dir);
  float s_perp = dot(p, belt_side);
  float s_up = dot(p, axis);
  if (s_along > 0.96 && s_along < 2.28) {
    float frac = clamp((s_along - 1.04) / 1.16, 0.0, 1.0);
    float twist = 0.5 * angle * frac;
    float ct = cos(twist);
    float st = sin(twist);
    float lx = s_perp * ct + s_up * st;
    float ly = -s_perp * st + s_up * ct;
    vec2 q2 = abs(vec2(lx, ly)) - vec2(0.20, 0.022);
    float d_ribbon = (length(max(q2, 0.0)) + min(max(q2.x, q2.y), 0.0)) * 0.65;
    float end_clip = max(1.04 - s_along, s_along - 2.20);
    d_ribbon = max(d_ribbon, end_clip);
    if (d_ribbon < res.x) res = vec2(d_ribbon, 5.0);
  }

  return res;
}

vec3 calc_normal(vec3 p, vec4 q, vec3 axis, float angle) {
  float e = 0.0025;
  return normalize(vec3(
    scene_sdf(p + vec3(e, 0.0, 0.0), q, axis, angle).x - scene_sdf(p - vec3(e, 0.0, 0.0), q, axis, angle).x,
    scene_sdf(p + vec3(0.0, e, 0.0), q, axis, angle).x - scene_sdf(p - vec3(0.0, e, 0.0), q, axis, angle).x,
    scene_sdf(p + vec3(0.0, 0.0, e), q, axis, angle).x - scene_sdf(p - vec3(0.0, 0.0, e), q, axis, angle).x
  ));
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / u_res.y;
  float angle = mod(u_theta + u_time * u_speed, 2.0 * TAU);
  float half_a = 0.5 * angle;
  vec3 axis = normalize(vec3(sin(u_tilt), cos(u_tilt), 0.22));
  vec4 q = vec4(cos(half_a), axis * sin(half_a));
  vec3 sheet_col = q.x >= 0.0 ? vec3(0.42, 0.94, 0.72) : vec3(1.0, 0.42, 0.56);

  vec3 eye = 4.25 * vec3(cos(u_pitch) * sin(u_yaw), sin(u_pitch), cos(u_pitch) * cos(u_yaw));
  vec3 fwd = normalize(-eye);
  vec3 right = normalize(cross(fwd, vec3(0.0, 1.0, 0.0)));
  vec3 up = cross(right, fwd);
  vec3 rd = normalize(fwd + uv.x * right * 0.95 + uv.y * up * 0.95);

  vec3 bg = vec3(0.015, 0.022, 0.044) + vec3(0.022, 0.040, 0.082) * exp(-dot(uv, uv) * 1.8);
  vec3 col = bg;

  // Analytical translucent glass sphere S^2 (radius 1.0)
  float b = dot(eye, rd);
  float c = dot(eye, eye) - 1.0;
  float disc = b * b - c;
  float sphere_t = 1e6;
  vec3 sphere_tint = vec3(0.0);
  float sphere_alpha = 0.0;
  if (disc > 0.0) {
    float t0 = -b - sqrt(disc);
    if (t0 > 0.0) {
      sphere_t = t0;
      vec3 sp = eye + rd * t0;
      vec3 sn = normalize(sp);
      // Faint rotated longitude/latitude grid on S^2
      vec3 sr = qrot(qconj(q), sn);
      float lon = atan(sr.z, sr.x);
      float lat = asin(clamp(sr.y, -1.0, 1.0));
      float wire = max(
        smoothstep(0.92, 0.985, abs(cos(lon * 6.0))),
        smoothstep(0.92, 0.985, abs(cos(lat * 6.0)))
      );
      float eq = 1.0 - smoothstep(0.012, 0.032, abs(dot(sn, axis)));
      float rim = pow(1.0 - max(dot(sn, -rd), 0.0), 2.4);
      sphere_tint = mix(vec3(0.08, 0.16, 0.30), vec3(0.38, 0.85, 1.0), wire * 0.45);
      sphere_tint = mix(sphere_tint, vec3(1.0, 0.84, 0.45), eq * 0.55);
      sphere_tint += sheet_col * rim * 0.55;
      sphere_alpha = clamp(0.28 + 0.32 * wire + 0.38 * rim + 0.35 * eq, 0.0, 0.82);
    }
  }

  // Raymarch solid 3D SDFs (axis rod, tangent arrows, Dirac spinor belt)
  float t = 0.2;
  float hit_mat = 0.0;
  for (int i = 0; i < 84; i++) {
    vec3 p = eye + rd * t;
    vec2 h = scene_sdf(p, q, axis, angle);
    if (h.x < 0.0022) {
      hit_mat = h.y;
      break;
    }
    t += min(h.x * 0.72, 0.24);
    if (t > 9.5) break;
  }

  // Composite sphere and solid objects in depth order
  if (hit_mat > 0.0) {
    vec3 p = eye + rd * t;
    vec3 n = calc_normal(p, q, axis, angle);
    vec3 light = normalize(vec3(0.6, 0.78, 0.45));
    float diff = 0.28 + 0.72 * max(dot(n, light), 0.0);
    float spec = pow(max(dot(n, normalize(light - rd)), 0.0), 36.0);

    vec3 base = vec3(0.85, 0.92, 1.0);
    if (hit_mat < 1.5) base = vec3(0.86, 0.93, 1.0);          // axis rod
    else if (hit_mat < 2.5) base = vec3(1.0, 0.82, 0.34);     // gold tangent arrow
    else if (hit_mat < 3.5) base = vec3(0.36, 0.88, 1.0);     // cyan bitangent arrow
    else if (hit_mat < 4.5) base = vec3(0.35, 0.45, 0.62);    // ghost start reference
    else {
      // Dirac spinor belt: top face vs underside stripe makes the 180-deg twist unmistakable!
      float stripe = smoothstep(0.0, 0.04, abs(dot(n, axis)));
      base = mix(vec3(0.95, 0.97, 1.0), sheet_col, 0.68 + 0.22 * stripe);
    }

    vec3 obj_col = base * diff + vec3(1.0) * spec * 0.45;
    if (sphere_t < t) {
      col = mix(obj_col, sphere_tint, sphere_alpha * 0.78);
    } else {
      col = obj_col;
    }
  } else if (sphere_t < 1e5) {
    col = mix(bg, sphere_tint, sphere_alpha);
  }

  col = vec3(1.0) - exp(-col * 1.25);
  gl_FragColor = vec4(pow(col, vec3(0.92)), 1.0);
}
"##,
    frame: r#"
return {
  sidePlotLive: true,
  drag(view, dx, dy, state) {
    view.setSocket('yaw', state.yaw - dx * 3.8);
    view.setSocket('pitch', state.pitch + dy * 2.4);
  },
  hover(view, mx, my, state) {
    const ang = (state.theta + view.time * state.speed) % (4 * Math.PI);
    const c = Math.cos(0.5 * ang);
    return `θ = ${ang.toFixed(2)} rad (${(ang / Math.PI).toFixed(2)}π)  ·  belt twist = ${(ang * 90 / Math.PI).toFixed(0)}°  ·  q₀ = ${c.toFixed(3)}`;
  },
  expr(view, state) {
    const ang = (state.theta + view.time * state.speed) % (4 * Math.PI);
    const c = Math.cos(0.5 * ang);
    const sheet = c >= 0 ? '<b class="mint">+1 SHEET (UNTWISTED)</b>' : '<b class="rose">−1 SHEET (TWISTED)</b>';
    return `θ = <b class="gold">${(ang / Math.PI).toFixed(2)}π</b> · cos(θ/2) = ${c.toFixed(2)} · ${sheet}`;
  },
  sidePlot(ctx, w, h, dpr, view, state) {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#04070e';
    ctx.fillRect(0, 0, w, h);
    const padL = 16 * dpr, padR = 12 * dpr, padT = 18 * dpr, padB = 20 * dpr;
    const pw = w - padL - padR, ph = h - padT - padB;
    const midY = padT + ph * 0.5;
    const FOUR_PI = 4 * Math.PI;

    ctx.strokeStyle = 'rgba(131,148,178,0.28)';
    ctx.lineWidth = 1 * dpr;
    ctx.beginPath(); ctx.moveTo(padL, midY); ctx.lineTo(w - padR, midY); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(padL + pw * 0.5, padT); ctx.lineTo(padL + pw * 0.5, padT + ph); ctx.stroke();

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

    const cur = ((state.theta + view.time * state.speed) % FOUR_PI + FOUR_PI) % FOUR_PI;
    const cx = padL + (cur / FOUR_PI) * pw;
    const cy = midY - Math.cos(0.5 * cur) * ph * 0.42;
    ctx.fillStyle = '#ffd479';
    ctx.beginPath(); ctx.arc(cx, cy, 3.8 * dpr, 0, Math.PI * 2); ctx.fill();

    ctx.fillStyle = '#8394b2';
    ctx.font = `${9 * dpr}px ui-monospace, monospace`;
    ctx.fillText('spinor q₀ = cos(θ/2) · belt twist = θ/2', padL, 12 * dpr);
    ctx.fillText('0', padL, h - 6 * dpr);
    ctx.textAlign = 'center';
    ctx.fillText('2π (180° twist)', padL + pw * 0.5, h - 6 * dpr);
    ctx.textAlign = 'right';
    ctx.fillText('4π (flat)', w - padR, h - 6 * dpr);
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
