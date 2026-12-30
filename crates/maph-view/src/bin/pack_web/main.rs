//! Pack a trunk web dist into ONE self-contained HTML file.
//!
//! The trunk output's loader imports the wasm-bindgen glue module and fetches
//! the `.wasm` by relative path — both CORS-block from `file://` (origin
//! 'null'), which is the only reason a static server was ever needed. This
//! turns the glue import into a `data:text/javascript` module import and the
//! wasm into a `data:application/wasm` fetch target: both data: forms work
//! from `file://` in Chromium, so the whole app becomes one file any webview
//! opens directly. `import.meta.url` inside the glue is harmless because the
//! wasm path is a full data URL and no relative resolution happens.
//!
//! Usage: pack_web.rs <dist_dir> <out.html> [--probe]
//!   --probe injects a never-hiding status corner (console/error capture +
//!   adapter probe) for diagnosing a black frame inside an embedded webview.
//!
//! Build: rustc -O play/tools/pack_web.rs -o /tmp/pack_web
//! Lane:  trunk build --release -C Trunk-donut.toml --features bevy3d
//!        /tmp/pack_web play/dist-donut /tmp/web/donut.html
use std::fs;
use std::path::Path;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            B64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Extract the value inside the first `'…'` (or `"…"`) that follows `marker`.
fn quoted_after<'a>(hay: &'a str, marker: &str) -> Option<&'a str> {
    let i = hay.find(marker)?;
    let rest = &hay[i + marker.len()..];
    let q = rest.find(['\'', '"'])?;
    let open = &rest[q..=q];
    let end = rest[q + 1..].find(open)?;
    Some(&rest[q + 1..q + 1 + end])
}

/// Drop every `<link …>` tag whose text contains `needle`.
fn strip_link_tags(html: &str, needle: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<link") {
        let after = &rest[start..];
        let Some(end_rel) = after.find('>') else {
            break;
        };
        let tag = &after[..=end_rel];
        if tag.contains(needle) {
            out.push_str(&rest[..start]);
            rest = &after[end_rel + 1..]; // also eat one trailing newline/space
            rest = rest.trim_start_matches(['\n', ' ']);
        } else {
            out.push_str(&rest[..start + tag.len()]);
            rest = &after[end_rel + 1..];
        }
    }
    out.push_str(rest);
    out
}

const PROBE: &str = r#"<div id="st" style="position:fixed;left:8px;bottom:8px;z-index:99999;background:rgba(0,0,0,.85);color:#8f8;font:12px monospace;padding:4px 8px;max-width:92vw;white-space:pre-wrap"></div>
<script>
(function () {
  var st = document.getElementById('st');
  var say = function (t) { st.textContent = t; };
  var nLog = 0, lastLog = '';
  var fmt = function (a) { try { return Array.prototype.map.call(a, function (x) {
    return (typeof x === 'object' && x) ? JSON.stringify(x) : String(x); }).join(' '); } catch (e) { return '(fmt)'; } };
  ['error','warn','log','info'].forEach(function (k) {
    var orig = console[k] ? console[k].bind(console) : function () {};
    console[k] = function () {
      var line = k.toUpperCase() + ' ' + fmt(arguments);
      if (k === 'error') { say(line); } else { nLog++; lastLog = line; if (st.textContent.indexOf('ERROR') !== 0) { st.textContent = 'log#' + nLog + ' ' + lastLog; } }
      return orig.apply(null, arguments);
    };
  });
  window.addEventListener('error', function (e) { say('ERROR ' + (e.message || e.filename)); });
  window.addEventListener('unhandledrejection', function (e) { say('REJECT ' + ((e.reason && e.reason.message) || e.reason)); });
  window.addEventListener('TrunkApplicationStartupFailed', function (e) {
    var d = e.detail && e.detail.error; say('TRUNK FAIL ' + (d && (d.message || d)));
  });
  if (navigator.gpu && navigator.gpu.requestAdapter) {
    navigator.gpu.requestAdapter().then(function (a) {
      say(a ? ('boot: adapter ok') : 'boot: ADAPTER NULL');
    }).catch(function (e) { say('ADAPTER ERR ' + (e.message || e)); });
  } else { say('boot: NO navigator.gpu'); }
})();
</script>
"#;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: pack_web <dist_dir> <out.html> [--probe]");
        std::process::exit(2);
    }
    let dist = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    let probe = args.iter().any(|a| a == "--probe");

    let mut html = fs::read_to_string(dist.join("index.html"))
        .unwrap_or_else(|e| panic!("read dist index.html: {e}"));
    let js_name = {
        // the import reads  import init, * as bindings from './NAME.js';
        let i = html
            .find("import init")
            .expect("no import init in boot script");
        let seg = &html[i..];
        let fi = seg
            .find("from '")
            .or_else(|| seg.find("from \""))
            .expect("no from after import init");
        let open = seg.as_bytes()[fi + 5] as char;
        let rest = &seg[fi + 6..];
        let end = rest.find(open).expect("unterminated import path");
        rest[..end].trim_start_matches(['/', '.', '/']).to_string()
    };
    let wasm_name = quoted_after(&html, "module_or_path:")
        .map(|s| s.trim_start_matches(['/', '.', '/']).to_string())
        .unwrap_or_else(|| panic!("wasm name not found"));

    let glue = fs::read(dist.join(&js_name)).unwrap_or_else(|e| panic!("read {js_name}: {e}"));
    let wasm = fs::read(dist.join(&wasm_name)).unwrap_or_else(|e| panic!("read {wasm_name}: {e}"));
    let glue_url = format!("data:text/javascript;base64,{}", b64(&glue));
    let wasm_url = format!("data:application/wasm;base64,{}", b64(&wasm));

    html = strip_link_tags(&html, "preload");
    for (name, url) in [
        (&js_name, glue_url.as_str()),
        (&wasm_name, wasm_url.as_str()),
    ] {
        let quoted = format!("'./{name}'");
        let quoted_abs = format!("'/{name}'");
        let bare = format!("'{name}'");
        let dbl = format!("\"./{name}\"");
        let dbl_abs = format!("\"/{name}\"");
        let dblr = format!("\"{name}\"");
        let hit = [quoted, quoted_abs, bare, dbl, dbl_abs, dblr]
            .iter()
            .find(|p| html.contains(&p[..]))
            .map(|p| p.to_string())
            .unwrap_or_else(|| panic!("{name} reference not found in index.html"));
        // keep the surrounding quote characters, swap the whole path
        let q = &hit[..1];
        let repl = format!("{q}{url}{q}");
        html = html.replacen(hit.as_str(), &repl, 1);
    }

    if probe {
        let at = html.find("</head>").expect("</head>");
        html.insert_str(at, PROBE);
    }

    fs::write(out, &html).unwrap_or_else(|e| panic!("write {}: {e}", out.display()));
    let mb = fs::metadata(out).unwrap().len() as f64 / 1e6;
    println!(
        "packed {} ({mb:.1} MB) [{} {}]",
        out.display(),
        js_name,
        wasm_name
    );
}
