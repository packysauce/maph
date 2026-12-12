//! The playground: render a piece now, emit the shader Bevy will run later.

mod em_field;
mod render;
mod shader;
mod works;

use std::path::PathBuf;

use works::Subject;

fn main() {
    if let Err(why) = run() {
        eprintln!("play: {why}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().unwrap_or_else(|| "render".to_string());
    // `em` has its own flags (`--steps`, `--cells`), so it reads the rest itself.
    if command == "em" {
        return em_field::command(arguments.collect());
    }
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
                    "unknown option `{other}`; try `list`, `render`, `check`, `em`"
                ));
            }
            other => filter = other.to_string(),
        }
    }
    let pieces = works::matching(&filter);
    if pieces.is_empty() {
        let names = works::PIECES
            .iter()
            .map(|piece| piece.name())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!("no piece matches `{filter}`; available: {names}"));
    }
    match command.as_str() {
        "list" => {
            for piece in pieces {
                match &piece.subject {
                    Subject::Plane(work) => println!(
                        "{:<18} plane  field={:<16} plot={:?} window={:?}..{:?}  {}",
                        work.name,
                        work.field,
                        work.plot,
                        work.window.min,
                        work.window.max,
                        piece.about
                    ),
                    Subject::Volume(volume) => println!(
                        "{:<18} volume field={:<16} steps={} box={:?}..{:?} range={:?}  {}",
                        volume.name,
                        volume.field,
                        volume.steps,
                        volume.bounds.min,
                        volume.bounds.max,
                        volume.range,
                        piece.about
                    ),
                }
            }
            Ok(())
        }
        "render" => {
            for piece in pieces {
                let path = out.join(format!("{}.png", works::slug(piece.name())));
                match &piece.subject {
                    Subject::Plane(work) => {
                        render::render(work, size, &path)?;
                        println!("{} ({size}×{size})", path.display());
                    }
                    Subject::Volume(volume) => {
                        let side = size.min(512);
                        render::render_volume(volume, side, &path)?;
                        println!(
                            "{} ({side}×{side}, {} step(s))",
                            path.display(),
                            volume.steps
                        );
                    }
                }
            }
            Ok(())
        }
        "check" => {
            for piece in pieces {
                let source = piece.subject.fragment()?;
                shader::validate(&source)?;
                println!(
                    "ok  {:<18} {} byte(s) of WGSL, {} node(s) of dependencies",
                    piece.name(),
                    source.len(),
                    source.matches("\nfn ").count()
                );
            }
            Ok(())
        }
        "shader" => {
            for piece in pieces {
                println!("// {}\n{}\n", piece.name(), piece.subject.fragment()?);
            }
            Ok(())
        }
        "probe" => {
            for piece in pieces {
                match &piece.subject {
                    Subject::Plane(work) => {
                        let node = maph::gl::wgsl_nodes()
                            .find(|node| node.name == work.field)
                            .ok_or_else(|| format!("no WGSL node `{}`", work.field))?;
                        let field = node
                            .field
                            .ok_or_else(|| format!("`{}` has no CPU field", work.field))?;
                        let outputs = node
                            .signature
                            .ok_or_else(|| format!("`{}` has no signature", work.field))?
                            .slots as usize;
                        print!("{:<18}", work.name);
                        for (x, y) in [(0.1, 0.5), (0.3, 0.5), (0.5, 0.5), (0.7, 0.5), (0.9, 0.5)] {
                            let s = [
                                work.window.min[0] + (work.window.max[0] - work.window.min[0]) * x,
                                work.window.min[1] + (work.window.max[1] - work.window.min[1]) * y,
                            ];
                            let value = (field.at)(&s);
                            print!(" [{x:.1}]={:?}", &value[..outputs]);
                        }
                        println!();
                    }
                    Subject::Volume(volume) => {
                        let node = maph::gl::wgsl_nodes()
                            .find(|node| node.name == volume.field)
                            .ok_or_else(|| format!("no WGSL node `{}`", volume.field))?;
                        let field = node
                            .field
                            .ok_or_else(|| format!("`{}` has no CPU field", volume.field))?;
                        print!("{:<18}", volume.name);
                        let [x0, y0, z0] = volume.bounds.min;
                        let [x1, y1, z1] = volume.bounds.max;
                        for s in [
                            [x0, y0, z0],
                            [x1, y0, z0],
                            [x0, y1, z0],
                            [x0, y0, z1],
                            [x1, y1, z1],
                            [0.0, 0.0, 0.0],
                        ] {
                            let value = (field.at)(&s);
                            print!(" {value:?}");
                        }
                        println!();
                    }
                }
            }
            Ok(())
        }
        "bevy-shader" => {
            let piece = pieces
                .first()
                .ok_or_else(|| "no piece to emit".to_string())?;
            let source = piece.subject.bevy_fragment()?;
            std::fs::create_dir_all("assets").map_err(|why| format!("assets/: {why}"))?;
            std::fs::write("assets/play.wesl", &source)
                .map_err(|why| format!("assets/play.wesl: {why}"))?;
            println!(
                "assets/play.wesl <- {} ({} byte(s))",
                piece.name(),
                source.len()
            );
            Ok(())
        }
        other => Err(format!(
            "unknown command `{other}`; try `list`, `render`, `check`, `shader`, `probe` or `bevy-shader`"
        )),
    }
}
