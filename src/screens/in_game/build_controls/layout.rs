use bevy::{
    camera::visibility::VisibilitySystems,
    ecs::hierarchy::ChildSpawnerCommands,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    controls::PromptDevice,
    gameplay::{
        factory::storage::chest::{StorageChest, aimed_entity},
        player::{BuildToolState, LocalSession, PlayerAim, ToolId, Toolbelt},
        world::grid::WorldGrid,
    },
    screens::{
        InGameOverlay, Screen,
        menu_button::{MenuButton, menu_button},
        palette,
    },
};

use super::{ToolAction, ToolOnly, build, tool_hotkeys};

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct ToolPreview;

#[derive(Component)]
struct ToolHud;

#[derive(Component)]
struct GeneralShortcuts;

#[derive(Component)]
struct ToolShortcuts;

#[derive(Component)]
pub(super) struct BuildFeedback;

#[derive(Component)]
pub(super) struct TerrainFeedback;

pub(super) fn register(app: &mut App) {
    app.add_systems(OnEnter(Screen::InGame), spawn)
        .add_systems(
            Update,
            (refresh_selectors, refresh_shortcuts)
                .after(tool_hotkeys)
                .run_if(in_state(Screen::InGame))
                .run_if(in_state(InGameOverlay::Playing)),
        )
        .add_systems(
            PostUpdate,
            (
                sync_hud_visibility,
                sync_feedback_visibility.after(ToolPreview),
            )
                .before(VisibilitySystems::VisibilityPropagate)
                .run_if(in_state(Screen::InGame)),
        );
}

fn spawn(mut commands: Commands, assets: Res<AssetServer>) {
    let font: Handle<Font> = assets.load("fonts/DejaVuSans.ttf");
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            ToolHud,
            Pickable::IGNORE,
            DespawnOnExit(Screen::InGame),
        ))
        .with_children(|root| {
            spawn_shortcuts(root, font.clone(), GeneralShortcuts, false);
            spawn_shortcuts(root, font.clone(), ToolShortcuts, true);
            spawn_feedback(root, font.clone(), BuildFeedback);
            spawn_feedback(root, font.clone(), TerrainFeedback);
            spawn_selectors(root, font);
        });
}

fn spawn_shortcuts(
    root: &mut ChildSpawnerCommands,
    font: Handle<Font>,
    marker: impl Component,
    right: bool,
) {
    root.spawn((
        marker,
        Text::default(),
        TextLayout::justify(if right { Justify::Right } else { Justify::Left }),
        text_style(font),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            right: if right { px(16) } else { Val::Auto },
            left: if right { Val::Auto } else { px(16) },
            max_width: percent(45),
            padding: UiRect::axes(px(12), px(8)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(palette::SURFACE.with_alpha(0.96)),
        Pickable::IGNORE,
    ));
}

fn spawn_feedback(root: &mut ChildSpawnerCommands, font: Handle<Font>, marker: impl Component) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: percent(50),
            margin: UiRect::top(px(24)),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_child((
        marker,
        Text::default(),
        text_style(font),
        Node {
            padding: UiRect::axes(px(10), px(5)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        Visibility::Hidden,
        BackgroundColor(palette::SURFACE.with_alpha(0.96)),
        Pickable::IGNORE,
    ));
}

fn text_style(font: Handle<Font>) -> impl Bundle {
    (
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(palette::TEXT),
    )
}

fn spawn_selectors(root: &mut ChildSpawnerCommands, font: Handle<Font>) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            right: px(16),
            bottom: px(16),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|bar| {
        bar.spawn(selector_row()).with_children(|row| {
            for (index, tool) in ToolId::ORDER.into_iter().enumerate() {
                let label = match tool {
                    ToolId::Build => "Construção",
                    ToolId::EmptyHand => "Mão vazia",
                    ToolId::Terrain => "Terreno",
                };
                row.spawn((
                    menu_button(label, font.clone(), MenuButton::Secondary),
                    ToolAction::Select(tool),
                    TabIndex(index as i32),
                    observe(select_tool_button),
                ))
                .insert(selector_style());
            }
        });
        bar.spawn((selector_row(), ToolOnly(ToolId::Build)))
            .with_children(|row| build::spawn_controls(row, font, ToolId::ORDER.len() as i32));
    });
}

fn selector_row() -> impl Bundle {
    (
        Node {
            max_width: percent(100),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(5)),
            column_gap: px(4),
            row_gap: px(4),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(palette::SURFACE.with_alpha(0.96)),
    )
}

pub(super) fn selector_style() -> impl Bundle {
    (
        Node {
            min_height: px(34),
            padding: UiRect::horizontal(px(8)),
            align_items: AlignItems::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BorderColor::all(Color::NONE),
    )
}

fn select_tool_button(event: On<Activate>, buttons: Query<&ToolAction>, mut commands: Commands) {
    if let Ok(&action) = buttons.get(event.entity) {
        commands.trigger(action);
    }
}

fn refresh_selectors(
    local: Res<LocalSession>,
    players: Query<(&Toolbelt, &BuildToolState)>,
    mut rows: Query<(&ToolOnly, &mut Node)>,
    mut buttons: Query<
        (
            &mut BorderColor,
            Option<&ToolAction>,
            Option<&build::BuildAction>,
        ),
        With<MenuButton>,
    >,
) {
    let Ok((tools, state)) = players.get(local.player) else {
        return;
    };
    for (only, node) in &mut rows {
        node.map_unchanged(|node| &mut node.display)
            .set_if_neq(if tools.active == only.0 {
                Display::Flex
            } else {
                Display::None
            });
    }
    for (mut border, tool, piece) in &mut buttons {
        let selected = match (tool, piece) {
            (Some(ToolAction::Select(tool)), _) => tools.active == *tool,
            (_, Some(build::BuildAction::Select(kind))) => state.kind == *kind,
            _ => continue,
        };
        border.set_if_neq(BorderColor::all(if selected {
            palette::PINE
        } else {
            Color::NONE
        }));
    }
}

fn refresh_shortcuts(
    local: Res<LocalSession>,
    device: Res<PromptDevice>,
    players: Query<(&Toolbelt, &Transform, &PlayerAim)>,
    grid: Res<WorldGrid>,
    chests: Query<(), With<StorageChest>>,
    mut general: Single<&mut Text, (With<GeneralShortcuts>, Without<ToolShortcuts>)>,
    mut actions: Single<&mut Text, With<ToolShortcuts>>,
) {
    let Ok((tools, body, aim)) = players.get(local.player) else {
        return;
    };
    let chest = aimed_entity(&grid, body, aim).is_some_and(|entity| chests.contains(entity));
    let (general_label, action_label, chest_label) = shortcuts(*device, tools.active);
    if general.as_str() != general_label {
        general.clear();
        general.push_str(general_label);
    }
    let extra = if chest { chest_label } else { "" };
    if actions.strip_prefix(action_label) != Some(extra) {
        actions.clear();
        actions.push_str(action_label);
        actions.push_str(extra);
    }
}

fn shortcuts(device: PromptDevice, tool: ToolId) -> (&'static str, &'static str, &'static str) {
    match device {
        PromptDevice::KeyboardMouse => (
            "[Q] Construção  [V] Mão vazia  [T] Terreno\n[I] Inventário\n[Esc] Configurações",
            match tool {
                ToolId::Build => {
                    "[Clique esq. / C] Colocar\n[Clique dir. / E] Demolir\n[R] Girar\n[Rodinha] Trocar peça"
                }
                ToolId::EmptyHand => "",
                ToolId::Terrain => {
                    "[Clique esq. / C] Editar terreno\n[R] Alternar Elevar / Abaixar"
                }
            },
            "\n[F] Abrir baú",
        ),
        PromptDevice::Xbox => (
            "[LB / RB] Trocar ferramenta\n[Y] Inventário\n[Menu] Configurações",
            match tool {
                ToolId::Build => "[LT] Colocar  [RT] Demolir\n[B] Girar\n[D-pad ← / →] Trocar peça",
                ToolId::EmptyHand => "",
                ToolId::Terrain => "[RT] Editar terreno\n[B] Alternar Elevar / Abaixar",
            },
            "\n[X] Abrir baú",
        ),
    }
}

fn sync_hud_visibility(
    overlay: Res<State<InGameOverlay>>,
    mut hud: Single<&mut Visibility, With<ToolHud>>,
) {
    hud.set_if_neq(if *overlay.get() == InGameOverlay::Playing {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

fn sync_feedback_visibility(
    local: Res<LocalSession>,
    players: Query<&Toolbelt>,
    mut feedback: Query<
        (&Text, Has<BuildFeedback>, &mut Visibility),
        Or<(With<BuildFeedback>, With<TerrainFeedback>)>,
    >,
) {
    let Ok(tools) = players.get(local.player) else {
        return;
    };
    for (text, build, mut visibility) in &mut feedback {
        let tool = if build {
            ToolId::Build
        } else {
            ToolId::Terrain
        };
        visibility.set_if_neq(if tool == tools.active && !text.is_empty() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
