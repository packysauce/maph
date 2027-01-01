//! Shared paint for the workbench's flat-field views: the card palette, the
//! heat ramp over scalars, and the RGBA image builders the atlas and the
//! standard-model app hand to `Assets<Image>`.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A card's background (dark indigo).
pub const CARD: Color = Color::srgb(0.051, 0.043, 0.133);
/// A card's one-pixel edge.
pub const EDGE: Color = Color::srgb(0.227, 0.165, 0.416);
/// A card's title (hot pink).
pub const TITLE: Color = Color::srgb(1.0, 55.0 / 100.0, 94.0 / 100.0);
/// Secondary text (muted lavender).
pub const DIM: Color = Color::srgb(0.545, 0.569, 0.788);
/// Body text (pale ink).
pub const INK: Color = Color::srgb(0.847, 0.863, 1.0);

/// App accents: the rim of a portal card, the colour of a workbench chip.
pub const GOLD: Color = Color::srgb(1.0, 0.80, 0.36);
pub const NEON: Color = Color::srgb(0.32, 0.94, 1.0);
pub const HOT: Color = Color::srgb(1.0, 0.36, 0.78);
pub const LILAC: Color = Color::srgb(0.72, 0.66, 1.0);
pub const TEAL: Color = Color::srgb(0.42, 0.90, 0.80);
pub const SKY: Color = Color::srgb(0.48, 0.66, 1.0);
pub const ORCHID: Color = Color::srgb(0.80, 0.62, 1.0);

/// The heat ramp: void -> violet -> magenta -> gold -> white.
const HEAT: [[f32; 3]; 5] = [
    [10.0, 8.0, 28.0],
    [58.0, 26.0, 128.0],
    [192.0, 32.0, 160.0],
    [255.0, 212.0, 121.0],
    [255.0, 255.0, 255.0],
];

/// `t` in `0..=1` along the heat ramp.
pub fn heat(t: f32) -> [u8; 3] {
    let p = t.clamp(0.0, 1.0) * 4.0;
    let i = (p.floor() as usize).min(3);
    let f = p - i as f32;
    let (a, b) = (HEAT[i], HEAT[i + 1]);
    [
        (a[0] + (b[0] - a[0]) * f) as u8,
        (a[1] + (b[1] - a[1]) * f) as u8,
        (a[2] + (b[2] - a[2]) * f) as u8,
    ]
}

/// RGBA bytes from RGB bytes.
pub fn rgba_bytes(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    let mut data = Vec::with_capacity(w * h * 4);
    for p in rgb.chunks_exact(3) {
        data.extend_from_slice(&[p[0], p[1], p[2], 255]);
    }
    data
}

/// An RGBA image built from RGB bytes.
pub fn rgba(w: usize, h: usize, rgb: &[u8]) -> Image {
    new_image(w, h, rgba_bytes(w, h, rgb))
}

/// An RGBA image from raw RGBA bytes (the live views overwrite `data`).
pub fn new_image(w: usize, h: usize, data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Expand a `w x h` scalar field (rows top to bottom) into RGBA bytes, each
/// cell drawn as a `block x block` square along the heat ramp.
pub fn sheet(values: &[f32], w: usize, h: usize, block: usize) -> Vec<u8> {
    let (iw, ih) = (w * block, h * block);
    let mut out = vec![255u8; iw * ih * 4];
    for y in 0..h {
        for x in 0..w {
            let c = heat(values[y * w + x]);
            for dy in 0..block {
                for dx in 0..block {
                    let i = ((y * block + dy) * iw + x * block + dx) * 4;
                    out[i] = c[0];
                    out[i + 1] = c[1];
                    out[i + 2] = c[2];
                }
            }
        }
    }
    out
}

/// A text label in the workbench's card voice: the font, a pixel size, a colour.
pub fn label(font: &Handle<Font>, size: f32, color: Color, s: &str) -> (Text, TextFont, TextColor) {
    (
        Text::new(s.to_string()),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

/// A card: the indigo box every panel sits in.
pub fn card_bg() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(CARD),
        BorderColor::all(EDGE),
    )
}

/// A stretched picture node over an image handle.
pub fn img(handle: &Handle<Image>, w: f32, h: f32) -> (ImageNode, Node) {
    (
        ImageNode::new(handle.clone()),
        Node {
            width: px(w),
            height: px(h),
            ..default()
        },
    )
}
