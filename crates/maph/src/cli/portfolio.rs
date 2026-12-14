//! The portfolio: every picture in one page, generated from a table of scenes.
//!
//! # Why one page
//!
//! Nine pages meant nine generated GLSL blocks that could each go stale, nine copies of the compile/resize/drag
//! harness, and nine places a shader could be hand-copied -- which is exactly what happened, twice, and cost a night
//! to undo. One page has **one** prelude, one harness, and one place a shader exists.
//!
//! # What is generated and what is not
//!
//! The mathematics is generated: a scene's shader calls [`crate::gl`] nodes, and the prelude they live in is
//! [`crate::gl::prelude`]. The *composition* is not and cannot be -- which colour, what camera, how the one float
//! drives it is art, not a node. So a scene carries its own `main`, and the gate that keeps that honest is
//! [`scene_calls_only_known_names`]: every identifier a scene's shader calls must be a generated node or a shader
//! builtin. Hand-written composition becomes a fact the build verifies rather than a claim in a comment.
//!
//! # No escaping
//!
//! Shaders travel as `<script type="x-shader/x-fragment">` elements, panels as `<div hidden>`, and the per-scene
//! JavaScript as a [`String.raw`] template in its own element. Nothing is ever embedded inside another language's
//! literal -- the rule this repository kept relearning, six times in one night, is dodged by not having the literal.
//!
//! # The harness moved in
//!
//! `view.js` used to be an asset the pages fetched. It is inlined with `include_str!`, because `public/` is a *copy*
//! and an asset a page names is a file that can fail to travel. Its source lives beside this file, not in `web/`,
//! which is now only pages.

/// One picture.
pub struct Scene {
    /// The URL fragment and the key: `#galois-stars`.
    pub name: &'static str,
    /// The link text, and the page title when the scene is alone.
    pub title: &'static str,
    /// The note beside the canvas, as HTML.
    pub panel: &'static str,
    /// The uniforms this scene sets. `u_res` and `u_time` come from the harness and are not listed.
    pub uniforms: &'static [&'static str],
    /// The shader **after** the prelude: page-local helpers and `void main`.
    pub main: &'static str,
    /// A JavaScript body that returns the scene's hooks: `frame`, and optionally `dragX`, `zoom`, `key`.
    pub frame: &'static str,
}

/// Every scene, in the order a reader walks them.
pub const SCENES: &[Scene] = &[GALOIS_STARS];

/// `σ_a` on the `q`-gon: one float chooses the order and the automorphism, and the star is the orbit.
pub const GALOIS_STARS: Scene = Scene {
    name: "galois-stars",
    title: "σ_a on the q-gon",
    panel: r#"<b>σ<sub>a</sub> on the <span class="q">q</span>-gon</b> · drag to scrub <span class="t">t</span><br>
  <span class="q">q</span> = <span id="q">–</span> ·
  <span class="a">a</span> = <span id="a">–</span> ·
  <span class="t">t</span> = <span id="t">–</span><br>
  <span class="hint">
    the star is the orbit of ζ under σ<sub>a</sub>. the pale polygon is the q-gon; the pink edges
    are the mirror ζ ↦ ζ<sup>−1</sup>. a must be coprime to q or the walk never closes — the crate
    refuses that exponent, and this is why.
  </span>"#,
    uniforms: &["u_q", "u_a"],
    main: r##"
// distance from a point to the segment from "from" to "to"
float segment_distance(vec2 point, vec2 from, vec2 to) {
  vec2 pa = point - from;
  vec2 ba = to - from;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h);
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_res) / min(u_res.x, u_res.y);
  vec2 p = uv * 2.6;

  float q = u_q;
  float a = u_a;

  vec3 colour = vec3(0.024, 0.027, 0.043);

  float gon = 1e9;
  float star = 1e9;
  float mirror = 1e9;

  for (int k = 0; k < 12; k++) {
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

  float circle = abs(length(p) - 1.0);

  colour = mix(colour, vec3(0.16, 0.19, 0.30), 1.0 - smoothstep(0.004, 0.010, gon));
  colour = mix(colour, vec3(1.00, 0.42, 0.62), 1.0 - smoothstep(0.0015, 0.004, mirror) * 0.55);
  colour = mix(colour, vec3(0.62, 0.82, 1.00), 1.0 - smoothstep(0.0010, 0.0035, star));
  colour = mix(colour, vec3(0.10, 0.12, 0.20), 1.0 - smoothstep(0.0015, 0.004, circle));

  for (int k = 0; k < 12; k++) {
    float fk = float(k);
    if (fk >= q) break;
    vec2 v = root_point(fk, q);
    float d = length(p - v);
    colour = mix(colour, vec3(0.90, 0.93, 1.00), 1.0 - smoothstep(0.010, 0.016, d));
  }
  float origin_dot = length(p - root_point(0.0, q));
  colour = mix(colour, vec3(1.00, 0.94, 0.72), 1.0 - smoothstep(0.016, 0.024, origin_dot));

  gl_FragColor = vec4(colour, 1.0);
}
"##,
    frame: r#"
let t = 0.0;
let lastTime = 0.0;

const gcd = (x, y) => { while (y) { const z = x % y; x = y; y = z; } return x; };
const order = (t) => 3 + Math.floor(t * 7 - 1e-9);

// the coprime exponents above one: a = 1 is the identity and draws a degenerate star
function exponent(t, q) {
  const units = [];
  for (let a = 2; a < q; a++) if (gcd(a, q) === 1) units.push(a);
  if (units.length === 0) return 1;
  const phase = (t * 7) % 1;
  return units[Math.min(units.length - 1, Math.floor(phase * units.length))];
}

const qLabel = document.getElementById('q');
const aLabel = document.getElementById('a');
const tLabel = document.getElementById('t');

return {
  dragX(view, dx) { t = (t + dx * 0.4 + 1) % 1; },
  zoom(view, deltaY) { t = (t + deltaY * 0.0004 + 1) % 1; },
  frame(u, view, gl) {
    const dt = Math.min(view.time - lastTime, 0.05);
    lastTime = view.time;
    if (!view.dragging) t = (t + dt * 0.035) % 1;

    const q = order(t);
    const a = exponent(t, q);

    qLabel.textContent = String(q);
    aLabel.textContent = String(a);
    tLabel.textContent = t.toFixed(3);

    gl.uniform1f(u.u_q, q);
    gl.uniform1f(u.u_a, a);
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

/// The chrome, and the elements the shaders and panels travel in.
const HEAD: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>maph — the pictures</title>
<style>
  html, body { margin: 0; height: 100%; background: #06070b; overflow: hidden; }
  canvas { display: block; width: 100vw; height: 100vh; cursor: ew-resize; }
  canvas.dragging { cursor: grabbing; }
  .panel {
    position: fixed; left: 16px; bottom: 16px;
    font: 12px/1.6 ui-monospace, SFMono-Regular, Menlo, monospace;
    color: #cfd6e4; background: rgba(6, 7, 11, .74);
    border: 1px solid rgba(207, 214, 228, .18);
    border-radius: 8px; padding: 10px 12px; pointer-events: none;
    backdrop-filter: blur(6px); max-width: 46ch;
  }
  .panel b { color: #fff; font-weight: 600; }
  .hint { color: #7f8aa3; }
  .q { color: #9ecbff; }
  .a { color: #ffd479; }
  .t { color: #8affb0; }
  nav { position: fixed; right: 16px; bottom: 16px; text-align: right;
        font: 12px/1.7 ui-monospace, SFMono-Regular, Menlo, monospace; }
  nav a { color: #7f8aa3; text-decoration: none; display: block; }
  nav a.on, nav a:hover { color: #fff; }
</style>
</head>
<body>
<canvas id="view"></canvas>
<div class="panel" id="panel"></div>
<nav id="nav"></nav>
"#;

/// The driver: read each shader out of its element, build one view, switch when the fragment changes.
const DRIVER: &str = r#"
const nav = document.getElementById('nav');
const panel = document.getElementById('panel');
const prelude = document.getElementById('prelude').textContent;
const scenes = [];

for (const holder of document.querySelectorAll('[data-scene]')) {
  const name = holder.dataset.scene;
  scenes.push({
    name,
    title: holder.dataset.title,
    uniforms: holder.dataset.uniforms.split(' ').filter(Boolean),
    body: document.getElementById('scene-' + name).textContent,
    note: document.getElementById('panel-' + name).innerHTML,
    make: new Function(held[name]),
  });
}

if (scenes.length > 1) {
  for (const scene of scenes) {
    const a = document.createElement('a');
    a.textContent = scene.title;
    a.href = '#' + scene.name;
    a.dataset.name = scene.name;
    nav.appendChild(a);
  }
}

function show(name) {
  const scene = scenes.find((s) => s.name === name) || scenes[0];
  panel.innerHTML = scene.note;
  for (const a of nav.querySelectorAll('a')) a.classList.toggle('on', a.dataset.name === scene.name);
  document.title = 'maph — ' + scene.title;
  const hooks = scene.make();
  maphView({
    fragment: prelude + scene.body,
    uniforms: scene.uniforms,
    frame: hooks.frame,
    dragX: hooks.dragX,
    zoom: hooks.zoom,
    key: hooks.key,
  });
}

addEventListener('hashchange', () => show(location.hash.slice(1)));
show(location.hash.slice(1));
"#;

/// The whole page, as one string.
///
/// One prelude: every scene shares it, which is the point of collapsing the pages.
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
    }

    let mut out = String::from(HEAD);

    out.push_str("<script>\nconst held = {};\n</script>\n");

    out.push_str(
        "<script type=\"x-shader/x-fragment\" id=\"prelude\">\nprecision highp float;\n\n",
    );
    out.push_str("uniform vec2  u_res;\nuniform float u_time;\n");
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
            "<div hidden id=\"panel-{}\">\n{}\n</div>\n",
            scene.name, scene.panel
        ));
        out.push_str(&format!(
            "<span data-scene=\"{}\" data-title=\"{}\" data-uniforms=\"{}\"></span>\n",
            scene.name,
            scene.title,
            scene.uniforms.join(" ")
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
