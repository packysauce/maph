//! The bench's pictures: a small exact-colour software rasteriser in the house
//! palette, drawn into three RGBA images and shown as Bevy `ImageNode`s.
//!
//! No shader knowledge is needed to read these: the wheel is `μ₁₂` in fifth
//! order, the roll is twelve pitch rows by twenty-four columns (warm written
//! sheet, cool rule-110 generations), and the bars are the exact energies
//! `E(k) = |X(k)|²` from `score::analyze`.

use super::score::{Analysis, CaRule, FIFTHS, N, NOTE_NAMES, SHEET_STEPS, STEPS, bits};

/// The wheel canvas.
pub const WHEEL_W: usize = 632;
pub const WHEEL_H: usize = 220;
/// The sheet → CA roll canvas.
pub const ROLL_W: usize = 632;
pub const ROLL_H: usize = 250;
/// The energy-spectrum canvas.
pub const SPEC_W: usize = 632;
pub const SPEC_H: usize = 118;

/// The roll's grid origin and margins (used by both the painter and the
/// click hit-test).
pub const ROLL_X0: f32 = 50.0;
pub const ROLL_Y0: f32 = 24.0;
pub const ROLL_RIGHT: f32 = 8.0;
pub const ROLL_BOTTOM: f32 = 6.0;
const ROLL_CW: f32 = (ROLL_W as f32 - ROLL_X0 - ROLL_RIGHT) / STEPS as f32;
const ROLL_RH: f32 = (ROLL_H as f32 - ROLL_Y0 - ROLL_BOTTOM) / N as f32;

/// The left edge of a roll column, in canvas pixels.
pub fn roll_column_left(col: usize) -> f32 {
    ROLL_X0 + col as f32 * ROLL_CW
}

/// The width of one roll column, in canvas pixels.
pub fn roll_column_width() -> f32 {
    ROLL_CW
}

/// The top of the roll grid, in canvas pixels.
pub fn roll_grid_top() -> f32 {
    ROLL_Y0
}

/// The height of the roll grid, in canvas pixels.
pub fn roll_grid_height() -> f32 {
    N as f32 * ROLL_RH
}

// Palette: the workbench's indigo/violet ground with warm sheet and cool CA.
const BG: [f32; 3] = [0.030, 0.026, 0.072];
const INK: [f32; 3] = [0.86, 0.87, 1.00];
const DIM: [f32; 3] = [0.48, 0.50, 0.72];
const WARM: [f32; 3] = [1.00, 0.74, 0.34];
const WARM_HOT: [f32; 3] = [1.00, 0.94, 0.74];
const COOL: [f32; 3] = [0.26, 0.84, 0.92];
const COOL_HOT: [f32; 3] = [0.84, 1.00, 1.00];
const PINK: [f32; 3] = [1.00, 0.36, 0.78];

/// A click on the roll image, in canvas pixels: `(column, pitch class)` if the
/// point is inside a cell. The result is the *written* half only (`col < 12`)
/// because the CA half is generated, not editable.
pub fn roll_cell_from_pixels(px: f32, py: f32) -> Option<(usize, usize)> {
    if px < ROLL_X0
        || px >= ROLL_W as f32 - ROLL_RIGHT
        || py < ROLL_Y0
        || py >= ROLL_H as f32 - ROLL_BOTTOM
    {
        return None;
    }
    let col = ((px - ROLL_X0) / ROLL_CW).floor() as usize;
    let row = ((py - ROLL_Y0) / ROLL_RH).floor() as usize;
    if col >= STEPS || row >= N {
        return None;
    }
    let pc = N - 1 - row;
    if col < SHEET_STEPS {
        Some((col, pc))
    } else {
        None
    }
}

/// The same hit-test for Bevy's `RelativeCursorPosition`: `normalized` runs
/// from `(-0.5, -0.5)` at the top-left to `(0.5, 0.5)` at the bottom-right
/// (Bevy's UI convention, not zero-to-one).
pub fn roll_cell_from_cursor(normalized: [f32; 2]) -> Option<(usize, usize)> {
    roll_cell_from_pixels(
        (normalized[0] + 0.5) * ROLL_W as f32,
        (normalized[1] + 0.5) * ROLL_H as f32,
    )
}

/// A linear RGB canvas in zero-to-one floats, converted to sRGB bytes at the end.
pub struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Canvas {
    /// A canvas filled with one colour.
    pub fn new(w: usize, h: usize, colour: [f32; 3]) -> Self {
        Self {
            w,
            h,
            px: vec![colour; w * h],
        }
    }

    /// The dimensions (used by the painter tests).
    #[cfg(test)]
    pub fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    fn get(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            None
        } else {
            Some(y as usize * self.w + x as usize)
        }
    }

    fn blend(&mut self, x: i32, y: i32, rgb: [f32; 3], alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        if let Some(i) = self.get(x, y) {
            let a = alpha.clamp(0.0, 1.0);
            let dst = self.px[i];
            self.px[i] = [
                dst[0] + (rgb[0] - dst[0]) * a,
                dst[1] + (rgb[1] - dst[1]) * a,
                dst[2] + (rgb[2] - dst[2]) * a,
            ];
        }
    }

    fn add(&mut self, x: i32, y: i32, rgb: [f32; 3], strength: f32) {
        if strength <= 0.0 {
            return;
        }
        if let Some(i) = self.get(x, y) {
            let dst = self.px[i];
            self.px[i] = [
                dst[0] + rgb[0] * strength,
                dst[1] + rgb[1] * strength,
                dst[2] + rgb[2] * strength,
            ];
        }
    }

    /// A soft additive glow.
    pub fn glow(&mut self, cx: f32, cy: f32, radius: f32, rgb: [f32; 3], strength: f32) {
        let reach = radius * 2.2;
        let x0 = (cx - reach).floor() as i32;
        let x1 = (cx + reach).ceil() as i32;
        let y0 = (cy - reach).floor() as i32;
        let y1 = (cy + reach).ceil() as i32;
        let k = 1.0 / (radius * radius).max(0.001);
        for y in y0..=y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let d2 = dx * dx + dy * dy;
                let falloff = (-d2 * k).exp();
                if falloff > 0.002 {
                    self.add(x, y, rgb, strength * falloff);
                }
            }
        }
    }

    /// A filled, antialiased disc.
    pub fn disc(&mut self, cx: f32, cy: f32, radius: f32, rgb: [f32; 3], alpha: f32) {
        let x0 = (cx - radius - 1.0).floor() as i32;
        let x1 = (cx + radius + 1.0).ceil() as i32;
        let y0 = (cy - radius - 1.0).floor() as i32;
        let y1 = (cy + radius + 1.0).ceil() as i32;
        for y in y0..=y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let a = (radius - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
                self.blend(x, y, rgb, a * alpha);
            }
        }
    }

    /// An antialiased ring.
    pub fn ring(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        thickness: f32,
        rgb: [f32; 3],
        alpha: f32,
    ) {
        let outer = radius + thickness * 0.5 + 1.0;
        let x0 = (cx - outer).floor() as i32;
        let x1 = (cx + outer).ceil() as i32;
        let y0 = (cy - outer).floor() as i32;
        let y1 = (cy + outer).ceil() as i32;
        for y in y0..=y1 {
            let dy = y as f32 + 0.5 - cy;
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let a = (thickness * 0.5 - ((dx * dx + dy * dy).sqrt() - radius).abs() + 0.5)
                    .clamp(0.0, 1.0);
                self.blend(x, y, rgb, a * alpha);
            }
        }
    }

    /// An antialiased line segment with round caps.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, rgb: [f32; 3], alpha: f32) {
        let r = width * 0.5 + 1.0;
        let x0 = (a.0.min(b.0) - r).floor() as i32;
        let x1 = (a.0.max(b.0) + r).ceil() as i32;
        let y0 = (a.1.min(b.1) - r).floor() as i32;
        let y1 = (a.1.max(b.1) + r).ceil() as i32;
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (vx * vx + vy * vy).max(1e-6);
        for y in y0..=y1 {
            let py = y as f32 + 0.5;
            for x in x0..=x1 {
                let px = x as f32 + 0.5;
                let t = (((px - a.0) * vx + (py - a.1) * vy) / len2).clamp(0.0, 1.0);
                let dx = px - (a.0 + t * vx);
                let dy = py - (a.1 + t * vy);
                let cover = (width * 0.5 - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
                self.blend(x, y, rgb, cover * alpha);
            }
        }
    }

    /// An antialiased axis-aligned rectangle.
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rgb: [f32; 3], alpha: f32) {
        let ix0 = x0.floor() as i32;
        let ix1 = x1.ceil() as i32;
        let iy0 = y0.floor() as i32;
        let iy1 = y1.ceil() as i32;
        for y in iy0..=iy1 {
            let py = y as f32 + 0.5;
            let ay = ((y1 - py).min(py - y0) + 0.5).clamp(0.0, 1.0);
            if ay <= 0.0 {
                continue;
            }
            for x in ix0..=ix1 {
                let px = x as f32 + 0.5;
                let ax = ((x1 - px).min(px - x0) + 0.5).clamp(0.0, 1.0);
                self.blend(x, y, rgb, ax * ay * alpha);
            }
        }
    }

    /// A rectangle outline.
    #[allow(clippy::too_many_arguments)]
    pub fn outline(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        thickness: f32,
        rgb: [f32; 3],
        alpha: f32,
    ) {
        let t = thickness;
        self.rect(x0, y0, x1, y0 + t, rgb, alpha);
        self.rect(x0, y1 - t, x1, y1, rgb, alpha);
        self.rect(x0, y0, x0 + t, y1, rgb, alpha);
        self.rect(x1 - t, y0, x1, y1, rgb, alpha);
    }

    /// A string in the bench's 5×7 pixel font. Returns the drawn width.
    pub fn text(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        scale: usize,
        rgb: [f32; 3],
        alpha: f32,
    ) -> f32 {
        let mut pen = x;
        let advance = 6.0 * scale as f32;
        for ch in s.chars() {
            if let Some(rows) = glyph(ch) {
                for (row, bits) in rows.iter().enumerate() {
                    for col in 0..5 {
                        if bits & (1 << (4 - col)) != 0 {
                            let px = pen + (col * scale) as f32;
                            let py = y + (row * scale) as f32;
                            self.rect(px, py, px + scale as f32, py + scale as f32, rgb, alpha);
                        }
                    }
                }
            }
            pen += advance;
        }
        pen - x
    }

    /// The width of a string in the pixel font.
    pub fn text_width(s: &str, scale: usize) -> f32 {
        if s.is_empty() {
            0.0
        } else {
            ((s.chars().count() * 6 - 1) * scale) as f32
        }
    }

    /// Convert to RGBA8 with the sRGB bytes the image node expects.
    pub fn into_rgba(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.px.len() * 4);
        for p in self.px {
            out.push((p[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push((p[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push((p[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push(255);
        }
        out
    }
}

/// The pitch-class colour used on the spectrum: frequency species by `k`.
fn species_colour(k: usize) -> [f32; 3] {
    match k {
        0 => WARM,
        6 => PINK,
        1 | 5 | 7 | 11 => COOL,
        2 | 10 => [0.66, 0.44, 1.00],
        3 | 9 => [0.26, 0.72, 1.00],
        4 | 8 => [0.32, 0.92, 0.72],
        _ => DIM,
    }
}

/// The circle-of-fifths wheel: `μ₁₂` in fifth order, with the active chord
/// drawn as a polygon and the born notes of a CA step picked out in white.
pub fn draw_wheel(active: u16, born: u16, evolved: bool) -> Canvas {
    let mut c = Canvas::new(WHEEL_W, WHEEL_H, BG);
    let cx = WHEEL_W as f32 * 0.5;
    let cy = WHEEL_H as f32 * 0.5;
    let radius = 68.0f32;

    // The ground: a violet well, a faint 12-fold halo, and two guides.
    for y in 0..WHEEL_H {
        for x in 0..WHEEL_W {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let r2 = dx * dx + dy * dy;
            let glow = (-r2 / (170.0 * 145.0)).exp();
            c.px[y * WHEEL_W + x] = [
                BG[0] + 0.050 * glow,
                BG[1] + 0.035 * glow,
                BG[2] + 0.135 * glow,
            ];
        }
    }
    c.ring(cx, cy, radius + 22.0, 1.0, [0.36, 0.28, 0.62], 0.35);
    c.ring(cx, cy, radius - 22.0, 1.0, [0.30, 0.25, 0.52], 0.22);

    let accent = if evolved { COOL } else { WARM };
    let mut at = [(0.0f32, 0.0f32); N];
    for (i, &pc) in FIFTHS.iter().enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / N as f32;
        at[pc] = (cx + radius * angle.cos(), cy + radius * angle.sin());
    }

    // Spokes from the hub to active notes, and the polygon joining them.
    let active_bits = bits(active);
    let mut placed: Vec<(f32, f32)> = Vec::new();
    for &pc in &active_bits {
        let (x, y) = at[pc];
        c.line((cx, cy), (x, y), 1.3, accent, 0.28);
        placed.push((x, y));
    }
    if placed.len() >= 2 {
        for i in 0..placed.len() {
            let a = placed[i];
            let b = placed[(i + 1) % placed.len()];
            c.line(a, b, 1.8, accent, 0.42);
        }
    }

    // The twelve nodes and their labels.
    for (i, &pc) in FIFTHS.iter().enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / N as f32;
        let (x, y) = (cx + radius * angle.cos(), cy + radius * angle.sin());
        let is_active = (active >> pc) & 1 == 1;
        let is_born = (born >> pc) & 1 == 1;
        if is_active {
            c.glow(x, y, 17.0, accent, 0.52);
            c.disc(x, y, 17.0, accent, 0.95);
            let core = if is_born {
                if evolved { COOL_HOT } else { WARM_HOT }
            } else {
                accent
            };
            c.disc(x, y, 8.0, core, 0.9);
            c.ring(x, y, 21.0, 1.4, accent, 0.55);
        } else {
            c.disc(x, y, 13.0, [0.075, 0.065, 0.17], 1.0);
            c.ring(x, y, 14.0, 1.4, [0.37, 0.31, 0.64], 0.85);
        }
        // Label outside the ring: note names are 1 or 2 glyphs.
        let lx = cx + (radius + 34.0) * angle.cos();
        let ly = cy + (radius + 34.0) * angle.sin();
        let name = NOTE_NAMES[pc];
        let scale = 2;
        let width = Canvas::text_width(name, scale);
        let (colour, alpha) = if is_active {
            let colour = if is_born {
                if evolved { COOL_HOT } else { WARM_HOT }
            } else {
                accent
            };
            (colour, 1.0)
        } else {
            (DIM, 0.9)
        };
        c.text(
            name,
            lx - width * 0.5,
            ly - 7.0 * scale as f32 * 0.5,
            scale,
            colour,
            alpha,
        );
    }

    // The hub: a dark disc with the number of tones.
    c.disc(cx, cy, 21.0, [0.035, 0.030, 0.085], 0.96);
    c.ring(cx, cy, 22.0, 1.2, [0.48, 0.38, 0.78], 0.7);
    let hub = "12";
    c.text(
        hub,
        cx - Canvas::text_width(hub, 1) * 0.5,
        cy - 3.5,
        1,
        INK,
        0.9,
    );
    c
}

/// The sheet → CA roll: twelve pitch rows, twelve warm written columns, then
/// twelve cool generations of the rule.
pub fn draw_roll(frames: &[u16; STEPS], step: usize, ca_play: bool, rule: CaRule) -> Canvas {
    let mut c = Canvas::new(ROLL_W, ROLL_H, BG);
    let evolved = step >= SHEET_STEPS;
    let accent = if evolved { COOL } else { WARM };
    let current = frames[step.min(STEPS - 1)];
    let previous = if step > 0 { frames[step - 1] } else { 0 };
    let born = current & !previous;

    // Header labels.
    let header_y = 5.0;
    let sheet_span = (SHEET_STEPS - 1) as f32 * ROLL_CW;
    let sheet_mid = ROLL_X0 + sheet_span * 0.5;
    let label = "SHEET";
    c.text(
        label,
        sheet_mid - Canvas::text_width(label, 1) * 0.5,
        header_y,
        1,
        if !evolved { WARM } else { DIM },
        if !evolved { 0.95 } else { 0.7 },
    );
    let seed_mid = ROLL_X0 + (SHEET_STEPS as f32 - 0.5) * ROLL_CW;
    c.text(
        "SEED",
        seed_mid - Canvas::text_width("SEED", 1) * 0.5,
        header_y,
        1,
        PINK,
        0.9,
    );
    let ca_left = ROLL_X0 + SHEET_STEPS as f32 * ROLL_CW;
    let ca_mid = ca_left + (STEPS - SHEET_STEPS) as f32 * ROLL_CW * 0.5;
    let rule_label = format!("RULE {}", rule.label());
    c.text(
        &rule_label,
        ca_mid - Canvas::text_width(&rule_label, 1) * 0.5,
        header_y,
        1,
        if evolved { COOL } else { DIM },
        if evolved { 0.95 } else { 0.7 },
    );

    // The grid cells.
    for col in 0..STEPS {
        let is_sheet = col < SHEET_STEPS;
        let x = ROLL_X0 + col as f32 * ROLL_CW;
        let x0 = x + 1.6;
        let x1 = x + ROLL_CW - 1.6;
        for pc in 0..N {
            let row = N - 1 - pc;
            let y = ROLL_Y0 + row as f32 * ROLL_RH;
            let y0 = y + 1.6;
            let y1 = y + ROLL_RH - 1.6;
            let base = if is_sheet {
                [0.070, 0.060, 0.120]
            } else if ca_play {
                [0.045, 0.060, 0.100]
            } else {
                [0.034, 0.034, 0.058]
            };
            c.rect(x0, y0, x1, y1, base, 0.9);
            if (frames[col] >> pc) & 1 == 0 {
                continue;
            }
            let (colour, alpha) = if is_sheet {
                if col == SHEET_STEPS - 1 {
                    (PINK, 0.95)
                } else if col == step {
                    (WARM_HOT, 1.0)
                } else {
                    (WARM, 0.88)
                }
            } else if !ca_play {
                ([0.10, 0.15, 0.22], 0.8)
            } else if ((born >> pc) & 1 == 1) && col == step {
                (COOL_HOT, 1.0)
            } else if col == step {
                (COOL, 1.0)
            } else if (frames[col - 1] >> pc) & 1 == 0 {
                (COOL, 0.82)
            } else {
                ([0.16, 0.48, 0.58], 0.65)
            };
            // Only the current column and the seed column get a halo; the
            // rest is drawn flat so the per-step paint stays in the low
            // milliseconds (the moving playhead is a UI overlay now).
            if col == step || (col == SHEET_STEPS - 1 && is_sheet) {
                c.glow((x0 + x1) * 0.5, (y0 + y1) * 0.5, 12.0, colour, 0.18);
            }
            c.rect(x0, y0, x1, y1, colour, alpha);
        }
    }

    // The divider between the written sheet and the automaton.
    c.line(
        (ca_left, ROLL_Y0 - 6.0),
        (ca_left, ROLL_Y0 + N as f32 * ROLL_RH + 4.0),
        1.6,
        PINK,
        0.65,
    );

    // Pitch-class labels down the left.
    for (pc, name) in NOTE_NAMES.iter().enumerate() {
        let row = N - 1 - pc;
        let y = ROLL_Y0 + row as f32 * ROLL_RH + ROLL_RH * 0.5;
        let width = Canvas::text_width(name, 2);
        let active_now = (current >> pc) & 1 == 1;
        c.text(
            name,
            ROLL_X0 - width - 11.0,
            y - 7.0,
            2,
            if active_now { accent } else { DIM },
            if active_now { 1.0 } else { 0.75 },
        );
    }

    c.outline(
        ROLL_X0 - 2.0,
        ROLL_Y0 - 2.0,
        ROLL_X0 + STEPS as f32 * ROLL_CW + 2.0,
        ROLL_Y0 + N as f32 * ROLL_RH + 2.0,
        1.0,
        [0.32, 0.27, 0.58],
        0.6,
    );
    c
}

/// The twelve DFT energy bars, sqrt-scaled so the small species stay visible.
pub fn draw_spectrum(analysis: &Analysis, evolved: bool) -> Canvas {
    let mut c = Canvas::new(SPEC_W, SPEC_H, BG);
    let energies: Vec<f32> = analysis
        .energies
        .iter()
        .map(|&(a, b)| a as f32 + b as f32 * 3.0f32.sqrt())
        .collect();
    let max = energies.iter().fold(0.0f32, |m, &v| m.max(v)).max(1.0);
    let left = 28.0;
    let right = SPEC_W as f32 - 22.0;
    let top = 14.0;
    let bottom = SPEC_H as f32 - 25.0;
    let slot = (right - left) / N as f32;
    let bar_w = slot * 0.55;
    let base_y = bottom;

    // Quiet guides behind the bars.
    for i in 1..=3 {
        let y = bottom - (bottom - top) * i as f32 / 4.0;
        c.rect(left, y, right, y + 0.8, [0.30, 0.26, 0.55], 0.22);
    }
    c.rect(left, base_y, right, base_y + 1.0, [0.38, 0.32, 0.66], 0.7);

    for (k, &energy) in energies.iter().enumerate() {
        let colour = species_colour(k);
        let x = left + (k as f32 + 0.5) * slot;
        let h = (energy / max).sqrt() * (bottom - top);
        let x0 = x - bar_w * 0.5;
        let x1 = x + bar_w * 0.5;
        if h > 1.0 {
            c.glow(x, base_y - h * 0.5, 13.0, colour, 0.20);
            c.rect(x0, base_y - h, x1, base_y, colour, 0.88);
            c.rect(x0, base_y - h, x1, base_y - h + 2.0, WARM_HOT, 0.7);
        } else {
            c.rect(x0, base_y - 2.0, x1, base_y, colour, 0.55);
        }
        let label = k.to_string();
        c.text(
            &label,
            x - Canvas::text_width(&label, 1) * 0.5,
            base_y + 7.0,
            1,
            colour,
            if k == 1 || evolved { 0.95 } else { 0.7 },
        );
    }
    c
}

/// The bench's 5×7 pixel font: enough for note names, digits, and the roll
/// headers. Rows are top to bottom, five bits wide, leftmost bit first.
fn glyph(ch: char) -> Option<[u8; 7]> {
    Some(match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b01110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        '#' => [
            0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010,
        ],
        ' ' => [0; 7],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::music::score::{DEFAULT_SHEET, analyze, build_frames};

    #[test]
    fn the_roll_hit_test_lands_in_the_written_half_only() {
        // First written cell: top-left is pitch class 11, column 0.
        let x = ROLL_X0 + 0.5 * ROLL_CW;
        let y = ROLL_Y0 + 0.5 * ROLL_RH;
        assert_eq!(roll_cell_from_pixels(x, y), Some((0, 11)));
        // The CA half is not editable.
        let ca_x = ROLL_X0 + (SHEET_STEPS as f32 + 0.5) * ROLL_CW;
        assert_eq!(roll_cell_from_pixels(ca_x, y), None);
        // Outside the grid.
        assert_eq!(roll_cell_from_pixels(3.0, 3.0), None);
        // Bevy's RelativeCursorPosition is -0.5..0.5, top-left origin.
        let nx = (x / ROLL_W as f32) - 0.5;
        let ny = (y / ROLL_H as f32) - 0.5;
        assert_eq!(roll_cell_from_cursor([nx, ny]), Some((0, 11)));
        assert_eq!(roll_cell_from_cursor([-0.5, -0.5]), None);
    }

    #[test]
    fn the_canvas_converts_to_rgba_and_has_the_requested_size() {
        let c = Canvas::new(7, 5, [0.0, 0.5, 1.0]);
        assert_eq!(c.size(), (7, 5));
        let rgba = c.into_rgba();
        assert_eq!(rgba.len(), 7 * 5 * 4);
        assert_eq!(&rgba[..4], &[0, 128, 255, 255]);
    }

    #[test]
    fn all_three_painters_make_opaque_pictures() {
        let frames = build_frames(&DEFAULT_SHEET, CaRule::Rule110);
        let a = analyze(frames[12]);
        assert_eq!(
            draw_wheel(frames[12], frames[12] & !frames[11], true).size(),
            (WHEEL_W, WHEEL_H)
        );
        assert_eq!(
            draw_roll(&frames, 12, true, CaRule::Rule110).size(),
            (ROLL_W, ROLL_H)
        );
        assert_eq!(draw_spectrum(&a, true).size(), (SPEC_W, SPEC_H));
        // Every canvas is fully opaque.
        for rgba in [
            draw_wheel(0, 0, false).into_rgba(),
            draw_roll(&frames, 0, true, CaRule::Rule110).into_rgba(),
        ] {
            assert!(rgba.chunks_exact(4).all(|p| p[3] == 255));
        }
    }

    #[test]
    fn a_click_on_the_roll_toggles_the_expected_note() {
        // The click mapping and the painter share the constants above.
        let (col, pc) =
            roll_cell_from_pixels(ROLL_X0 + (0.5) * ROLL_CW, ROLL_Y0 + (11.5) * ROLL_RH)
                .expect("a cell");
        assert_eq!((col, pc), (0, 0));
        let _ = bits(0);
    }
}
