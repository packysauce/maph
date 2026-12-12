//! CPU renders: the same `Field` row the fragment calls, one pixel at a time.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use maph::pipeline::work::{Volume, Work};

/// Render one plane work at `size × size` into a PNG.
pub fn render(work: &Work, size: u32, path: &Path) -> Result<(), String> {
    render_pixels(size, path, |at| work.cpu(at))
}

/// Render one volume at `size × size` into a PNG, at `time = 0`.
pub fn render_volume(volume: &Volume, size: u32, path: &Path) -> Result<(), String> {
    render_pixels(size, path, |at| volume.cpu(at, 0.0))
}

/// Sample one pixel per position, encode to sRGB, and write the PNG.
fn render_pixels(
    size: u32,
    path: &Path,
    mut pixel: impl FnMut([f32; 2]) -> Result<[f32; 4], String>,
) -> Result<(), String> {
    if size == 0 {
        return Err("a picture has a positive size".to_string());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|why| format!("{}: {why}", parent.display()))?;
    }
    let mut pixels = Vec::with_capacity((size as usize) * (size as usize) * 4);
    let last = (size - 1).max(1) as f32;
    for y in 0..size {
        for x in 0..size {
            // Image rows run down, the plane runs up.
            let at = [x as f32 / last, 1.0 - y as f32 / last];
            let [red, green, blue, _] = pixel(at)?;
            pixels.push(encode(red));
            pixels.push(encode(green));
            pixels.push(encode(blue));
            pixels.push(255);
        }
    }
    write_png(size, size, &pixels, path)
}

/// Write an RGBA buffer as a PNG, creating the directory it lands in.
pub fn write_png(width: u32, height: u32, pixels: &[u8], path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|why| format!("{}: {why}", parent.display()))?;
    }
    let file = File::create(path).map_err(|why| format!("{}: {why}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|why| format!("{}: {why}", path.display()))?;
    writer
        .write_image_data(pixels)
        .map_err(|why| format!("{}: {why}", path.display()))?;
    Ok(())
}

/// One channel, clamped, encoded from linear light to sRGB, and rounded.
///
/// The shader writes linear values and Bevy converts on present; the PNG must do the same or the preview is a
/// different picture from the fragment.
fn encode(value: f32) -> u8 {
    let linear = value.clamp(0.0, 1.0);
    let srgb = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0 + 0.5) as u8
}
