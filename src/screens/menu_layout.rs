use bevy::{input_focus::tab_navigation::TabGroup, prelude::*};

use super::{ScreenRoot, palette};

pub(super) fn root() -> impl Bundle {
    (
        ScreenRoot,
        TabGroup::default(),
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(palette::BASE),
    )
}

pub(super) fn column() -> Node {
    Node {
        width: px(456),
        max_width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        padding: UiRect::horizontal(vmin(7)),
        ..default()
    }
}

pub(super) fn title(label: &str, size: f32, assets: &AssetServer) -> impl Bundle {
    let font: Handle<Font> = assets.load("fonts/DejaVuSerif.ttf");
    (
        Text::new(label),
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(palette::TEXT),
        Node {
            margin: UiRect::bottom(vmin(4)),
            ..default()
        },
    )
}

pub(super) fn illustration(assets: &AssetServer) -> impl Bundle {
    (
        Node {
            width: px(0),
            min_width: px(0),
            flex_grow: 1.0,
            overflow: Overflow::clip(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(palette::SURFACE),
        children![(
            ImageNode::new(assets.load("ui/menu-workshop.png")),
            Node {
                width: percent(100),
                max_width: vh(100),
                aspect_ratio: Some(1.0),
                ..default()
            },
        )],
    )
}
