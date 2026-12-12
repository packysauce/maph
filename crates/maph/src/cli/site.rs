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
        "the pictures, in one page: entries generated from `cli::portfolio::SCENES`, one float each.",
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

/// The front page, as one string.
pub fn index(pages: &[Page]) -> String {
    let mut out = String::with_capacity(8 * 1024);
    out.push_str(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>maph</title>\n<style>\n\
         :root { color-scheme: dark; }\n\
         body { margin: 0; padding: 3rem 1.5rem 6rem; background: #07080d; color: #cfd6e4;\n\
                font: 16px/1.6 ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif; }\n\
         main { max-width: 62rem; margin: 0 auto; }\n\
         h1 { font-size: 2.4rem; margin: 0 0 .4rem; color: #fff; letter-spacing: -.02em; }\n\
         .pitch { color: #9fb0cc; margin: 0 0 .5rem; max-width: 46rem; }\n\
         .sub { color: #6f7d97; font-family: ui-monospace, Menlo, monospace; font-size: 13px; }\n\
         h2 { font-size: .8rem; letter-spacing: .14em; text-transform: uppercase; color: #7f8aa3;\n\
              margin: 3rem 0 1rem; font-weight: 600; }\n\
         .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr)); gap: .9rem; }\n\
         a.card { display: block; padding: 0 0 .9rem; border: 1px solid #1e2536; border-radius: 10px; overflow: hidden;\n\
                  background: linear-gradient(160deg, #0d1120, #0a0d17); text-decoration: none; color: inherit; }\n\
         a.card:hover { border-color: #3c4a6b; background: linear-gradient(160deg, #131a2e, #0c1120); }\n\
         a.card img, a.card .no-still { display: block; width: 100%; aspect-ratio: 16 / 9; object-fit: cover;\n\
                      background: #05060a; border-bottom: 1px solid #1e2536; }\n\
         /* a page with no still keeps the grid even instead of collapsing into a hole */\n\
         a.card .no-still { background-image: repeating-linear-gradient(135deg,\n\
                      #0a0e18 0 8px, #0c1120 8px 16px); }\n\
         a.card .text { padding: .8rem 1rem 0; }\n\
         a.card b { color: #fff; font-weight: 600; display: block; margin-bottom: .25rem; }\n\
         a.card span { color: #8d9bb5; font-size: 14px; }\n\
         ul.book { list-style: none; padding: 0; margin: 0; }\n\
         ul.book li { padding: .5rem 0; border-bottom: 1px solid #141a29; }\n\
         ul.book a { color: #ffe873; text-decoration: none; font-family: ui-monospace, Menlo, monospace; }\n\
         ul.book span { color: #8d9bb5; margin-left: .6rem; }\n\
         footer { margin-top: 4rem; color: #5b6780; font-size: 13px;\n\
                  font-family: ui-monospace, Menlo, monospace; }\n\
         code { color: #b9c6de; }\n\
         </style>\n</head>\n<body>\n<main>\n",
    );
    out.push_str("<h1>maph</h1>\n");
    out.push_str(
        "<p class=\"pitch\">Proofs you can read, in every format the crate knows. One <code>#[maph]</code> item is a\n\
         test, a registry row, a graph edge, a Lean theorem, a shader and a page — and a build that succeeds has run\n\
         the proof.</p>\n",
    );
    out.push_str(&format!(
        "<p class=\"sub\">{} pictures · {} documents</p>\n",
        pages.len(),
        BOOK.len()
    ));

    out.push_str("\n<h2>the pictures</h2>\n<div class=\"grid\">\n");
    for page in pages {
        let still = match &page.thumb {
            Some(thumb) => format!(
                "<img src=\"{THUMBS}/{}\" loading=\"lazy\" alt=\"\">",
                escape(thumb)
            ),
            None => "<div class=\"no-still\"></div>".to_string(),
        };
        let _ = writeln!(
            out,
            "<a class=\"card\" href=\"{}\">{}<span class=\"text\"><b>{}</b><span>{}</span></span></a>",
            escape(&page.file),
            still,
            escape(&page.title),
            escape(&page.blurb)
        );
    }
    out.push_str("</div>\n");

    out.push_str("\n<h2>the report</h2>\n<div class=\"grid\">\n");
    out.push_str(
        "<a class=\"card\" href=\"report.html\"><b>the status page</b><span>Every number generated from the\n\
         registries by <code>maph report</code>, so the page cannot claim progress the crate has not made.</span></a>\n",
    );
    out.push_str("</div>\n");

    out.push_str("\n<h2>the book</h2>\n<ul class=\"book\">\n");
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
        "\n<footer>generated by <code>maph site</code>; do not edit. the pictures are\n\
         <code>web/*.html</code> and their ζ is <code>crates/maph/src/gl/zeta.rs</code>.</footer>\n\
         </main>\n</body>\n</html>\n",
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
