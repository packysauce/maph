//! SVG-sourced skinning: an SVG sheet is the source of truth for the outline
//! of interface visuals.
//!
//! - **SDF + `UiMaterial`** (`sdf.rs`, `material.rs`, `skin.wgsl`): the sheet
//!   (`assets/skin/shell.svg`) is parsed with `usvg` at startup, and every
//!   path that carries an `id` becomes a cell in a distance atlas — the exact
//!   signed distance of the outline per texel, never a bitmap. Any `Node`
//!   wearing [`SkinNode`] gets a [`SkinMaterial`] painted inside its layout
//!   rect: fill, rim and halo anti-aliased in the shader at whatever size the
//!   node is, lit by a rim wave and heated by picking's `Hovered` and the
//!   widget `Pressed` state. The classic sheet's shapes (`tab`, `row`,
//!   `button`) dress the scene bar and the Back to Classic login card.
//! - **Vello** (`bevy_vello`, enabled in `main.rs`): the Back to Classic
//!   window (`assets/classic/main_window.svg`, exported from the Figma
//!   community kit) is drawn as a `UiVelloSvg` node in UI space —
//!   rasterised per frame at the window's own pixel grid (`shell/classic/`).

pub mod material;
pub mod sdf;

pub use material::{SkinMaterial, SkinNode};
pub use sdf::Atlas;

use bevy::asset::RenderAssetUsages;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::Pressed;
use bevy::ui_render::prelude::{MaterialNode, UiMaterialPlugin};

/// The SVG document the atlas is built from, compiled in so the atlas never
/// depends on an asset load having finished.
const SHEET_SOURCE: &str = include_str!("../../../assets/skin/shell.svg");

/// The parsed distance atlas and its GPU texture.
#[derive(Resource)]
pub struct SkinAtlas {
    pub handle: Handle<Image>,
    pub atlas: Atlas,
}

impl SkinAtlas {
    /// The atlas UV rect of a shape, or `None` if the sheet has no such id.
    pub fn uv(&self, shape: &str) -> Option<[f32; 4]> {
        self.atlas.uv(shape)
    }
}

/// The node rect that shows a `visible` silhouette `(x, y, width, height)` of
/// the sheet shape `shape` (its SVG bounding-box size): the atlas cell scales
/// the shape's long side to [`sdf::TARGET`] texels and pads it by
/// [`sdf::SPREAD`] on every side, so the silhouette sits inset and centred
/// inside the node, not on its edges.
pub fn node_rect(shape: (f32, f32), visible: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let scale = sdf::TARGET / shape.0.max(shape.1);
    let cell_w = (shape.0 * scale).ceil() + 2.0 * sdf::SPREAD as f32;
    let cell_h = (shape.1 * scale).ceil() + 2.0 * sdf::SPREAD as f32;
    let fx = shape.0 * scale / cell_w;
    let fy = shape.1 * scale / cell_h;
    let width = visible.2 / fx;
    let height = visible.3 / fy;
    (
        visible.0 - (width - visible.2) / 2.0,
        visible.1 - (height - visible.3) / 2.0,
        width,
        height,
    )
}

/// The SVG-sourced skin: builds the atlas at startup, attaches a material to
/// every [`SkinNode`], animates it.
pub struct SkinPlugin;

impl Plugin for SkinPlugin {
    fn build(&self, app: &mut App) {
        // Registered for the live bridge (BRP): `world.query` can find the
        // button (Button) and flip its `Hovered`/`Pressed` without a mouse.
        app.register_type::<Hovered>()
            .register_type::<Pressed>()
            .register_type::<bevy::ui_widgets::Button>();
        app.add_plugins(UiMaterialPlugin::<SkinMaterial>::default())
            .add_systems(Startup, build_atlas)
            .add_systems(
                Update,
                (attach, material::animate).run_if(resource_exists::<SkinAtlas>),
            );
    }
}

/// Parse the sheet and upload the atlas (once).
fn build_atlas(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    existing: Option<Res<SkinAtlas>>,
) {
    if existing.is_some() {
        return;
    }
    let atlas = sdf::atlas(SHEET_SOURCE).expect("the skin sheet parses");
    let image = Image::new(
        Extent3d {
            width: atlas.width,
            height: atlas.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        atlas.pixels.clone(),
        // One distance per texel in red: 0.5 + 0.5·d/SPREAD, clamped to ±1.
        TextureFormat::R8Unorm,
        RenderAssetUsages::default(),
    );
    let handle = images.add(image);
    info!(
        "skin atlas: {}×{}, {} shape(s)",
        atlas.width,
        atlas.height,
        atlas.cells.len()
    );
    commands.insert_resource(SkinAtlas { handle, atlas });
}

/// Attach a [`SkinMaterial`] to every node that is (or becomes) a [`SkinNode`].
fn attach(
    mut commands: Commands,
    atlas: Res<SkinAtlas>,
    mut materials: ResMut<Assets<SkinMaterial>>,
    nodes: Query<(Entity, &SkinNode), Or<(Added<SkinNode>, Changed<SkinNode>)>>,
) {
    for (entity, node) in &nodes {
        let Some(rect) = atlas.uv(node.shape) else {
            warn!("skin: `{}` is not a shape in the sheet", node.shape);
            continue;
        };
        let handle = materials.add(node.material(rect, atlas.handle.clone(), sdf::SPREAD as f32));
        commands.entity(entity).insert(MaterialNode(handle));
    }
}
