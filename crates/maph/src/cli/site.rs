//! The site: `web/` and the report, gathered into one directory GitHub Pages can serve.
//!
//! The pages are the picture and they run in a browser with no build step, so the site is a **copy plus an index**
//! rather than a renderer. The index is generated from the files themselves — the title of each page is read out of
//! its own `<title>`, never restated here — so a page that is added, renamed or retitled cannot leave the front door
//! pointing at something that is not there. `--check` compares the index instead of writing it, which is what the
//! `site` gate runs.
//!
//! The one thing that *is* written by hand is the blurb table below, because a one-sentence "what am I looking at"
//! is not derivable from the file. A page with no blurb still appears; it is the absence that is visible.

use std::fmt::Write as _;
use std::path::PathBuf;

/// Where the pages live, and where the site is gathered.
pub const WEB: &str = "web";
pub const OUTPUT: &str = "public";
pub const REPORT: &str = "docs/report.html";

/// The repository root, so the verb works from any directory and the test works from the crate's.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One sentence per page, keyed by file name. A page that is not here still gets a card.
const BLURBS: &[(&str, &str)] = &[
    (
        "zeta-hologram.html",
        "the surface is (arg ζ, log|ζ|) over the argument: every zero is a funnel, the pole is a spike.",
    ),
    (
        "zeta-sphere.html",
        "the plane rolled up, with a skirt where the far field comes off the sphere.",
    ),
    (
        "zeta-meridian.html",
        "the strip's sheet rolled into a sphere: the height is Im s, the ribbon winds, and the paint is Z(t).",
    ),
    (
        "zeta-volume.html",
        "the domain colouring raymarched as a volume, from the same generated ζ.",
    ),
    (
        "zeta-flow.html",
        "ζ baked once onto a grid, then particles advected along the field it holds.",
    ),
    (
        "zeta-emission.html",
        "the critical line as light, with the certified margin as its width.",
    ),
    (
        "domain-coloring.html",
        "the plane, hue is the argument, halving rings for |ζ|, the line marked.",
    ),
    (
        "portfolio.html",
        "the analytic Desmos workbench: 9 live scenes (volumetric zeta borealis cylinder/torus wrap, 3D funnels, laser, Fourier mace, nested prime torus, SDR).",
    ),
    (
        "error-bound.html",
        "the error bound as a slope you can see, against the height it holds at.",
    ),
];

/// The docs worth linking to, in reading order. `(path, what it is)`.
const BOOK: &[(&str, &str)] = &[
    (
        "about.md",
        "what this is, and the SRE analogy for why a claim is a type",
    ),
    (
        "style.md",
        "the house style: what a claim, a verdict and an assertion each owe",
    ),
    (
        "the-language.md",
        "the noun/verb/reason grammar, and what it refuses",
    ),
    ("running.md", "how to build it, and what the gates are"),
    (
        "analytic-toolbox.md",
        "the map of the tools, and what each one buys",
    ),
    (
        "not-yet.md",
        "the work list, with the reason each item is still open",
    ),
];

pub struct Page {
    pub file: String,
    pub title: String,
    pub blurb: String,
    /// A still of the page itself, when one has been captured. `web/thumbs/<stem>.<ext>`.
    pub thumb: Option<String>,
}

/// Where the captured stills live, and the extensions a still may have.
const THUMBS: &str = "thumbs";
const THUMB_EXTENSIONS: [&str; 2] = ["jpg", "png"];

/// The still for a page, if one was captured.
///
/// The population is the directory again: capture `web/thumbs/zeta-foo.jpg` and the card gets a picture, with no
/// table to edit. A page with no still still gets a card, because a missing thumbnail is not a missing page.
fn thumb_for(web: &std::path::Path, file: &str) -> Option<String> {
    let stem = file.strip_suffix(".html")?;
    THUMB_EXTENSIONS.iter().find_map(|extension| {
        let name = format!("{stem}.{extension}");
        web.join(THUMBS).join(&name).is_file().then_some(name)
    })
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

/// The title a page gives itself: the text of its first `<title>`, or its file name when it has none.
fn title_of(text: &str, file: &str) -> String {
    let Some(open) = text.find("<title>") else {
        return file.to_string();
    };
    let after = &text[open + "<title>".len()..];
    let Some(close) = after.find("</title>") else {
        return file.to_string();
    };
    let title = after[..close].trim();
    if title.is_empty() {
        file.to_string()
    } else {
        title.to_string()
    }
}

/// Every page under `web/`, in name order. The population is the directory; there is no list to forget to edit.
pub fn pages() -> Result<Vec<Page>, String> {
    let web = root().join(WEB);
    let mut entries: Vec<String> = std::fs::read_dir(&web)
        .map_err(|why| format!("{WEB}/: {why}"))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name.ends_with(".html"))
        .collect();
    entries.sort();
    let mut pages = Vec::new();
    for file in entries {
        let path = web.join(&file);
        let text = std::fs::read_to_string(&path).map_err(|why| format!("{WEB}/{file}: {why}"))?;
        let title = title_of(&text, &file);
        let blurb = BLURBS
            .iter()
            .find(|(name, _)| *name == file)
            .map(|(_, blurb)| (*blurb).to_string())
            .unwrap_or_default();
        let thumb = thumb_for(&web, &file);
        pages.push(Page {
            file,
            title,
            blurb,
            thumb,
        });
    }
    Ok(pages)
}

/// The front page, as one string — styled in maph's unified dark-observatory visual language.
pub fn index(pages: &[Page]) -> String {
    let mut out = String::with_capacity(12 * 1024);
    out.push_str(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>maph · analytic observatory</title>\n<style>\n\
         :root {\n\
           color-scheme: dark;\n\
           --bg: #04070e;\n\
           --hdr: #080d18;\n\
           --panel: #0b111e;\n\
           --card: #0d1424;\n\
           --border: #1c2b47;\n\
           --ink: #e3ebf9;\n\
           --dim: #8394b2;\n\
           --gold: #ffd479;\n\
           --cyan: #62e3ff;\n\
           --mint: #6cf0b5;\n\
           --rose: #ff6b8b;\n\
         }\n\
         * { box-sizing: border-box; }\n\
         body { margin: 0; background: var(--bg); color: var(--ink);\n\
                font: 14px/1.6 ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif; }\n\
         header.top { background: var(--hdr); border-bottom: 1px solid var(--border);\n\
                      padding: 18px 24px; }\n\
         .wrap { max-width: 66rem; margin: 0 auto; }\n\
         header.top .wrap { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 14px; }\n\
         h1 { margin: 0; font-size: 1.55rem; letter-spacing: 0.02em; color: #fff;\n\
              font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }\n\
         h1 span { color: var(--cyan); }\n\
         .pitch { color: var(--dim); margin: 4px 0 0; max-width: 58ch; font-size: 13px; }\n\
         .pills { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }\n\
         .pill { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px;\n\
                 border-radius: 999px; font: 600 11.5px ui-monospace, Menlo, monospace;\n\
                 text-decoration: none; border: 1px solid var(--border); background: #10182b; color: var(--ink);\n\
                 transition: border-color 0.12s, color 0.12s, background 0.12s; }\n\
         .pill:hover { border-color: var(--cyan); color: #fff; }\n\
         .pill.primary { background: rgba(98, 227, 255, 0.14); border-color: rgba(98, 227, 255, 0.55); color: var(--cyan); }\n\
         .pill.gold { background: rgba(255, 212, 121, 0.10); border-color: rgba(255, 212, 121, 0.45); color: var(--gold); }\n\
         main { padding: 24px 24px 64px; }\n\
         .sec { display: flex; justify-content: space-between; align-items: baseline; margin: 28px 0 12px;\n\
                padding-bottom: 6px; border-bottom: 1px solid #142038; }\n\
         .sec:first-child { margin-top: 4px; }\n\
         h2 { font: 700 11px ui-monospace, Menlo, monospace; letter-spacing: 0.12em;\n\
              text-transform: uppercase; color: var(--dim); margin: 0; }\n\
         .sec small { font: 11px ui-monospace, Menlo, monospace; color: var(--cyan); }\n\
         .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr)); gap: 12px; }\n\
         a.card { display: flex; flex-direction: column; border: 1px solid var(--border); border-radius: 12px;\n\
                  overflow: hidden; background: var(--card); text-decoration: none; color: inherit;\n\
                  transition: border-color 0.14s, transform 0.14s, background 0.14s; }\n\
         a.card:hover { border-color: rgba(98, 227, 255, 0.65); background: #101a2e; transform: translateY(-1px); }\n\
         a.card.featured { border-color: rgba(255, 212, 121, 0.48); }\n\
         a.card img, a.card .no-still { display: block; width: 100%; aspect-ratio: 16 / 9; object-fit: cover;\n\
                                        background: #03050a; border-bottom: 1px solid var(--border); }\n\
         a.card .no-still { display: flex; align-items: center; justify-content: center;\n\
                            font: 600 11px ui-monospace, Menlo, monospace; color: var(--gold);\n\
                            background: radial-gradient(circle at 30% 30%, rgba(98,227,255,0.16), transparent 55%),\n\
                                        radial-gradient(circle at 75% 70%, rgba(255,212,121,0.14), transparent 55%), #050914; }\n\
         a.card .text { padding: 11px 13px 13px; display: flex; flex-direction: column; gap: 4px; }\n\
         a.card .hdr { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }\n\
         a.card b { color: #fff; font: 600 13px ui-monospace, Menlo, monospace; }\n\
         a.card .badge { font: 600 9.5px ui-monospace, Menlo, monospace; text-transform: uppercase;\n\
                         letter-spacing: 0.08em; color: var(--gold); }\n\
         a.card span.desc { color: var(--dim); font-size: 12.5px; line-height: 1.45; }\n\
         ul.book { list-style: none; padding: 0; margin: 0; border: 1px solid var(--border);\n\
                   border-radius: 12px; background: var(--panel); overflow: hidden; }\n\
         ul.book li { display: flex; flex-wrap: wrap; gap: 6px 14px; padding: 9px 14px;\n\
                      border-bottom: 1px solid #142038; align-items: baseline; }\n\
         ul.book li:last-child { border-bottom: none; }\n\
         ul.book a { color: var(--gold); text-decoration: none; font: 600 12.5px ui-monospace, Menlo, monospace;\n\
                     min-width: 15ch; }\n\
         ul.book a:hover { color: var(--cyan); }\n\
         ul.book span { color: var(--dim); font-size: 13px; }\n\
         footer { margin-top: 38px; padding-top: 14px; border-top: 1px solid #142038;\n\
                  color: var(--dim); font: 11.5px ui-monospace, Menlo, monospace;\n\
                  display: flex; flex-wrap: wrap; justify-content: space-between; gap: 10px; }\n\
         code { color: var(--cyan); font-family: ui-monospace, Menlo, monospace; font-size: 0.92em; }\n\
         </style>\n</head>\n<body>\n",
    );
    out.push_str("<header class=\"top\"><div class=\"wrap\"><div>\n");
    out.push_str("<h1>maph · <span>analytic observatory</span></h1>\n");
    out.push_str(
        "<p class=\"pitch\">Proofs you can read, in every format the crate knows. One <code>#[maph]</code> item is a \
         test, a registry row, a Lean theorem, a shader, and a live picture.</p>\n",
    );
    out.push_str("</div><div class=\"pills\">\n");
    out.push_str(
        "<a class=\"pill primary\" href=\"portfolio.html\">open analytic workbench →</a>\n",
    );
    out.push_str("<a class=\"pill gold\" href=\"report.html\">status report</a>\n");
    out.push_str(&format!(
        "<span class=\"pill\">{} pages · {} docs</span>\n",
        pages.len(),
        BOOK.len()
    ));
    out.push_str("</div></div></header>\n<main><div class=\"wrap\">\n");

    out.push_str("\n<div class=\"sec\"><h2>interactive pictures</h2><small>compiled from crates/maph/src/gl/</small></div>\n<div class=\"grid\">\n");
    for page in pages {
        let featured = page.file == "portfolio.html";
        let card_cls = if featured { "card featured" } else { "card" };
        let badge = if featured { "workbench" } else { "webgl" };
        let still = match &page.thumb {
            Some(thumb) => format!(
                "<img src=\"{THUMBS}/{}\" loading=\"lazy\" alt=\"\">",
                escape(thumb)
            ),
            None => format!(
                "<div class=\"no-still\">{}</div>",
                if featured {
                    "open live analytic workbench"
                } else {
                    "open live WebGL canvas"
                }
            ),
        };
        let _ = writeln!(
            out,
            "<a class=\"{}\" href=\"{}\">{}<span class=\"text\"><span class=\"hdr\"><b>{}</b><span class=\"badge\">{}</span></span><span class=\"desc\">{}</span></span></a>",
            card_cls,
            escape(&page.file),
            still,
            escape(&page.title),
            badge,
            escape(&page.blurb)
        );
    }
    out.push_str("</div>\n");

    out.push_str("\n<div class=\"sec\"><h2>the status report</h2><small>generated by maph report</small></div>\n<div class=\"grid\">\n");
    out.push_str(
        "<a class=\"card\" href=\"report.html\"><span class=\"text\"><span class=\"hdr\"><b>the status page</b><span class=\"badge\">live gates</span></span><span class=\"desc\">Every number generated from the \
         registries by <code>maph report</code>, so the page cannot claim progress the crate has not made.</span></span></a>\n",
    );
    out.push_str("</div>\n");

    out.push_str("\n<div class=\"sec\"><h2>the book</h2><small>reading order</small></div>\n<ul class=\"book\">\n");
    for (path, what) in BOOK {
        let _ = writeln!(
            out,
            "<li><a href=\"https://github.com/packysauce/maph/blob/main/docs/{}\">{}</a><span>{}</span></li>",
            escape(path),
            escape(path),
            escape(what)
        );
    }
    out.push_str("</ul>\n");

    out.push_str(
        "\n<footer><span>generated by <code>maph site</code> · do not edit</span>\
         <span>pictures: <code>web/*.html</code> · ζ: <code>crates/maph/src/gl/zeta.rs</code></span></footer>\n\
         </div></main>\n</body>\n</html>\n",
    );
    out
}

/// Write the site, or compare the index instead.
pub fn site(check: bool) -> Result<(), String> {
    let pages = pages()?;
    let wanted = index(&pages);
    let root = root();
    let index_path = root.join(OUTPUT).join("index.html");

    if check {
        let had = std::fs::read_to_string(&index_path).unwrap_or_default();
        if had != wanted {
            return Err(format!(
                "{OUTPUT}/index.html is stale: run `maph site` ({} page(s))",
                pages.len()
            ));
        }
        println!("{OUTPUT}/index.html: current, {} page(s)", pages.len());
        return Ok(());
    }

    let out = root.join(OUTPUT);
    std::fs::create_dir_all(&out).map_err(|why| format!("{OUTPUT}/: {why}"))?;
    for page in &pages {
        let from = root.join(WEB).join(&page.file);
        let to = out.join(&page.file);
        std::fs::copy(&from, &to).map_err(|why| format!("{WEB}/{}: {why}", page.file))?;
    }
    // the stills travel with the pages: a card that points at thumbs/x.jpg needs x.jpg beside it
    let thumbs = root.join(WEB).join(THUMBS);
    if thumbs.is_dir() {
        let into = out.join(THUMBS);
        std::fs::create_dir_all(&into).map_err(|why| format!("{THUMBS}/: {why}"))?;
        let mut stills = 0usize;
        for entry in std::fs::read_dir(&thumbs).map_err(|why| format!("{WEB}/{THUMBS}/: {why}"))? {
            let entry = entry.map_err(|why| format!("{WEB}/{THUMBS}/: {why}"))?;
            let name = entry.file_name();
            std::fs::copy(entry.path(), into.join(&name))
                .map_err(|why| format!("{WEB}/{THUMBS}/{}: {why}", name.to_string_lossy()))?;
            stills += 1;
        }
        println!("{OUTPUT}/{THUMBS}/: {stills} still(s)");
    }
    // assets travel with the pages: anything in `web/` that is not a page and not a still is shared code a page
    // names, and `public/` is served from a different directory, so a page that says `src="view.js"` finds it only
    // if it was copied. The population is the directory, for the same reason `pages()` is.
    let mut assets = 0usize;
    for entry in std::fs::read_dir(&root.join(WEB)).map_err(|why| format!("{WEB}/: {why}"))? {
        let entry = entry.map_err(|why| format!("{WEB}/: {why}"))?;
        let name = entry.file_name().to_string_lossy().to_string();
        let is_page = name.ends_with(".html");
        let is_still = name == THUMBS;
        if !is_page && !is_still && entry.path().is_file() {
            std::fs::copy(entry.path(), out.join(&name))
                .map_err(|why| format!("{WEB}/{name}: {why}"))?;
            assets += 1;
        }
    }
    let report = root.join(REPORT);
    if report.exists() {
        let to = out.join("report.html");
        std::fs::copy(&report, &to).map_err(|why| format!("{REPORT}: {why}"))?;
    }
    std::fs::write(&index_path, &wanted).map_err(|why| format!("{OUTPUT}/index.html: {why}"))?;
    println!(
        "{OUTPUT}/: {} page(s), {} asset(s), the report, and index.html ({} bytes)",
        pages.len(),
        assets,
        wanted.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_read_out_of_the_page_and_never_invented() {
        assert_eq!(
            title_of("<title>ζ — the sphere</title>", "x.html"),
            "ζ — the sphere"
        );
        // no title, or an empty one, falls back to the file name rather than to a guess
        assert_eq!(title_of("<p>hello</p>", "x.html"), "x.html");
        assert_eq!(title_of("<title>  </title>", "x.html"), "x.html");
    }

    #[test]
    fn the_index_escapes_what_a_title_carries() {
        let pages = vec![Page {
            file: "a&b.html".into(),
            title: "<script>".into(),
            blurb: "\"quoted\"".into(),
            thumb: None,
        }];
        let html = index(&pages);
        assert!(html.contains("a&amp;b.html"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(
            !html.contains("<script>"),
            "a title reached the page as markup"
        );
    }

    /// Every page in `web/` must reach the index: the population is the directory, and the test is the proof that
    /// nothing filters it on the way.
    #[test]
    fn every_page_in_web_reaches_the_index() {
        let pages = pages().expect("web/");
        assert!(!pages.is_empty(), "no pages found in web/");
        let html = index(&pages);
        for page in &pages {
            assert!(
                html.contains(&escape(&page.file)),
                "{} is missing from the index",
                page.file
            );
        }
    }
}
