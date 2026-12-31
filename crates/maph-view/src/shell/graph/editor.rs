//! A node graph editor over [`maph::nodegraph::Graph`], built from Bevy 0.20 UI and Feathers widgets.
//!
//! # What is a component here
//!
//! The graph is the model and stays one type (`Doc`), because `maph::nodegraph::Graph` carries rules —
//! backwards links, append-only order — that a scatter of components would let a caller break. The
//! *view* is where components do their work:
//!
//! | component | what it says | where it comes from |
//! | --- | --- | --- |
//! | `NodeCard` | this entity draws node `index` | `#[require(Pickable, Hovered)]`, so picking and hover arrive with the card |
//! | `Port` | this dot is a socket, and whether it is an input | attached at spawn beside the card |
//! | `WireSegment` | this rectangle is one sample of a link | one per Bézier step |
//! | `Selected` | the card the inspector describes | `SparseSet`: added and removed often, never iterated in bulk |
//!
//! # What is an observer here
//!
//! Every interaction is an `On<Pointer…>` observer attached to the entity it is about, and every
//! one of them stops propagation once it has handled the event — a drag on a card must not also pan
//! the canvas underneath. The two exceptions are the toolbar buttons, whose `On<Activate>` observers
//! are global and look the operation up on the button entity.
//!
//! # The rule the editor is built around
//!
//! `maph::nodegraph::Graph::feed` refuses a link whose source is not **before** its target, so the
//! canvas cannot draw a cycle. Dragging from an output to an input of a later node lands; dropping on
//! an earlier one is refused, and the status line says why.

mod doc;
mod inspector;
mod interact;
mod view;

use bevy::feathers::{
    constants::{fonts, size},
    display::{caption, label_dim},
    font_styles::InheritableFont,
    theme::{ThemeBackgroundColor, ThemeBorderColor},
    tokens,
};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontWeight;

pub use doc::Doc;

use inspector::panel as inspector_panel;
use view::{Canvas, CanvasContent};

/// The editor: the document, the view, the interaction, and the panel.
pub struct GraphEditorPlugin;

impl Plugin for GraphEditorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Doc::demo())
            .add_systems(OnEnter(crate::scene::Scene::Graph), shell.spawn())
            .add_plugins((view::plugin, interact::plugin, inspector::plugin));
    }
}

fn shell() -> impl SceneList {
    bsn_list! {
        Camera2d
        --
        @root()
    }
}

fn root() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Row,
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [
            @stage()
            --
            @inspector_panel()
        ]
    }
}

fn stage() -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            min_width: px(0),
            flex_direction: FlexDirection::Column,
        }
        Children [
            @topbar()
            --
            @canvas()
        ]
    }
}

fn topbar() -> impl Scene {
    bsn! {
        Node {
            height: px(38),
            padding: UiRect::horizontal(px(14)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::bottom(px(1)),
        }
        ThemeBackgroundColor(tokens::PANE_HEADER_BG)
        ThemeBorderColor(tokens::PANE_HEADER_BORDER)
        InheritableFont {
            font: fonts::REGULAR,
            font_size: size::MEDIUM_FONT,
            weight: FontWeight::NORMAL,
        }
        Children [
            @caption("maph / node graph")
            --
            @label_dim("F frame · E export · esc deselect · scroll zoom · drag a card · drag a dot to wire")
        ]
    }
}

fn canvas() -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            position_type: PositionType::Relative,
            overflow: Overflow::clip(),
        }
        BackgroundColor(view::CANVAS_BG)
        Canvas
        Pickable::default()
        Hovered::default()
        on(interact::press_canvas)
        on(interact::start_pan)
        on(interact::drag_pan)
        on(interact::end_pan)
        on(interact::scroll_zoom)
        Children [
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
            }
            CanvasContent
            UiTransform::default()
            Pickable::default()
            Hovered::default()
        ]
    }
}
