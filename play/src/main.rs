//! The playground: render a `Work` now, emit the fragment Bevy will run later.

mod render;
mod shader;
mod works;

use std::path::PathBuf;

fn main() {
    if let Err(why) = run() {
        eprintln!("play: {why}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().unwrap_or_else(|| "render".to_string());
    let mut filter = String::new();
    let mut size = 1024u32;
    let mut out = PathBuf::from("out");
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--size" => {
                size = arguments
                    .next()
                    .ok_or_else(|| "`--size` needs a number".to_string())?
                    .parse()
                    .map_err(|_| "`--size` is not a number".to_string())?;
            }
            "--out" => {
                out = PathBuf::from(
                    arguments
                        .next()
                        .ok_or_else(|| "`--out` needs a directory".to_string())?,
                );
            }
            other if other.starts_with('-') => {
                return Err(format!(
                    "unknown option `{other}`; try `list`, `render`, `check`"
                ));
            }
            other => filter = other.to_string(),
        }
    }
    let pieces = works::matching(&filter);
    if pieces.is_empty() {
        let names = works::PIECES
            .iter()
            .map(|piece| piece.work.name)
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!("no piece matches `{filter}`; available: {names}"));
    }
    match command.as_str() {
        "list" => {
            for piece in pieces {
                let work = &piece.work;
                println!(
                    "{:<18} field={:<16} plot={:?} window={:?}..{:?}  {}",
                    work.name, work.field, work.plot, work.window.min, work.window.max, piece.about
                );
            }
            Ok(())
        }
        "render" => {
            for piece in pieces {
                let path = out.join(format!("{}.png", works::slug(piece.work.name)));
                render::render(&piece.work, size, &path)?;
                println!("{} ({size}×{size})", path.display());
            }
            Ok(())
        }
        "check" => {
            for piece in pieces {
                let source = piece.work.fragment()?;
                shader::validate(&source)?;
                println!(
                    "ok  {:<18} {} byte(s) of WGSL, {} node(s) of dependencies",
                    piece.work.name,
                    source.len(),
                    source.matches("\nfn ").count()
                );
            }
            Ok(())
        }
        "shader" => {
            for piece in pieces {
                println!("// {}\n{}\n", piece.work.name, piece.work.fragment()?);
            }
            Ok(())
        }
        "probe" => {
            for piece in pieces {
                let node = maph::gl::wgsl_nodes()
                    .find(|node| node.name == piece.work.field)
                    .ok_or_else(|| format!("no WGSL node `{}`", piece.work.field))?;
                let field = node
                    .field
                    .ok_or_else(|| format!("`{}` has no CPU field", piece.work.field))?;
                let outputs = node
                    .signature
                    .ok_or_else(|| format!("`{}` has no signature", piece.work.field))?
                    .slots as usize;
                print!("{:<18}", piece.work.name);
                for (x, y) in [(0.1, 0.5), (0.3, 0.5), (0.5, 0.5), (0.7, 0.5), (0.9, 0.5)] {
                    let s = [
                        piece.work.window.min[0]
                            + (piece.work.window.max[0] - piece.work.window.min[0]) * x,
                        piece.work.window.min[1]
                            + (piece.work.window.max[1] - piece.work.window.min[1]) * y,
                    ];
                    let value = (field.at)(&s);
                    print!(" [{x:.1}]={:?}", &value[..outputs]);
                }
                println!();
            }
            Ok(())
        }
        "bevy-shader" => {
            let piece = pieces
                .first()
                .ok_or_else(|| "no piece to emit".to_string())?;
            let source = piece.work.bevy_fragment()?;
            std::fs::create_dir_all("assets").map_err(|why| format!("assets/: {why}"))?;
            std::fs::write("assets/play.wesl", &source)
                .map_err(|why| format!("assets/play.wesl: {why}"))?;
            println!(
                "assets/play.wesl <- {} ({} byte(s))",
                piece.work.name,
                source.len()
            );
            Ok(())
        }
        other => Err(format!(
            "unknown command `{other}`; try `list`, `render`, `check`, `shader`, `probe` or `bevy-shader`"
        )),
    }
}
