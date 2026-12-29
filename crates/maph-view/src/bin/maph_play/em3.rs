//! The 3D field, rendered from the CPU: a mid-slice and a projection.
//!
//! `maph::pipeline::em3` is the oracle — the same node the kernel will run, stepped in Rust — so this is what the
//! simulation is doing before a shader is involved. Colour is emission over black, the same rule the plane's plot
//! uses.

use std::path::PathBuf;

use maph::pipeline::em3::{COURANT, Field};

/// One channel, clamped, encoded from linear light to sRGB.
fn encode(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let srgb = if value <= 0.003_130_8 {
        12.92 * value
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0 + 0.5) as u8
}

/// Emission for one signed value: warm outward, cool inward, black at rest.
fn colour(value: f32, scale: f32) -> [u8; 4] {
    let level = (value / scale).clamp(-1.0, 1.0);
    let weight = level.abs().powf(0.55);
    let ink = if level >= 0.0 {
        [1.0, 0.52, 0.18]
    } else {
        [0.30, 0.72, 1.0]
    };
    let ground = [0.004, 0.005, 0.007];
    let mut out = [255u8; 4];
    for channel in 0..3 {
        out[channel] = encode(ground[channel] + ink[channel] * weight * 2.6);
    }
    out
}

/// Blow each pixel up to `factor × factor`, so a lattice cell is visible.
fn enlarge(size: u32, factor: u32, pixels: &[u8]) -> (u32, u32, Vec<u8>) {
    let factor = factor.max(1);
    let mut out = Vec::with_capacity((size * size * factor * factor * 4) as usize);
    for row in 0..size {
        let mut line = Vec::with_capacity((size * factor * 4) as usize);
        for column in 0..size {
            let at = ((row * size + column) * 4) as usize;
            for _ in 0..factor {
                line.extend_from_slice(&pixels[at..at + 4]);
            }
        }
        for _ in 0..factor {
            out.extend_from_slice(&line);
        }
    }
    (size * factor, size * factor, out)
}

/// `em3` — step the field, then draw two views of it.
pub fn command(arguments: Vec<String>) -> Result<(), String> {
    let mut steps = 24usize;
    let mut cells = 48usize;
    let mut out = PathBuf::from("out");
    // Each lattice cell is a flat colour, so the picture is nearest-neighbour and enlarged: at 56 cells a 1:1 image
    // is a thumbnail, and the ring is the point.
    let mut scale_up = 8u32;
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--steps" => {
                steps = arguments
                    .next()
                    .ok_or("`--steps` needs a number")?
                    .parse()
                    .map_err(|_| "`--steps` is not a number")?;
            }
            "--cells" => {
                cells = arguments
                    .next()
                    .ok_or("`--cells` needs a number")?
                    .parse()
                    .map_err(|_| "`--cells` is not a number")?;
            }
            "--scale" => {
                scale_up = arguments
                    .next()
                    .ok_or("`--scale` needs a number")?
                    .parse()
                    .map_err(|_| "`--scale` is not a number")?;
            }
            "--out" => out = PathBuf::from(arguments.next().ok_or("`--out` needs a directory")?),
            other => {
                return Err(format!(
                    "unknown option `{other}`; try `--steps`, `--cells`, `--out`"
                ));
            }
        }
    }

    let mut field = Field::new(cells);
    field.seed(6.0);
    for _ in 0..steps {
        field.step();
    }

    let ez = field.ez();
    let at = |i: usize, j: usize, k: usize| ez[i + cells * (j + cells * k)];
    let scale = ez
        .iter()
        .fold(0.0f32, |most, value| most.max(value.abs()))
        .max(1e-6);
    let size = cells as u32;

    // A slice through the middle: the xy plane at k = n/2, read top row first.
    let mut slice = Vec::with_capacity((size * size * 4) as usize);
    for j in (0..cells).rev() {
        for i in 0..cells {
            slice.extend_from_slice(&colour(at(i, j, cells / 2), scale));
        }
    }
    let slice_path = out.join("em3-slice.png");
    let (wide, tall, slice) = enlarge(size, scale_up, &slice);
    crate::render::write_png(wide, tall, &slice, &slice_path)?;

    // A projection: the largest |Ez| along z, which is the shell seen from outside.
    let mut projection = Vec::with_capacity((size * size * 4) as usize);
    for j in (0..cells).rev() {
        for i in 0..cells {
            let mut peak = 0.0f32;
            for k in 0..cells {
                let value = at(i, j, k);
                if value.abs() > peak.abs() {
                    peak = value;
                }
            }
            projection.extend_from_slice(&colour(peak, scale));
        }
    }
    let projection_path = out.join("em3-projection.png");
    let (wide, tall, projection) = enlarge(size, scale_up, &projection);
    crate::render::write_png(wide, tall, &projection, &projection_path)?;

    println!("3d field, {cells}³ cells, {steps} steps, Courant {COURANT:.4}");
    println!("  slice        {}", slice_path.display());
    println!("  projection   {}", projection_path.display());
    Ok(())
}
