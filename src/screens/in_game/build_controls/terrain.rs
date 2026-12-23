use bevy::prelude::*;

use crate::{
    gameplay::{
        player::{LocalSession, PlayerAim, ToolId, Toolbelt},
        world::{
            grid::WorldGrid,
            terrain_edit::{EditTerrain, TerrainBlock, TerrainDirection, terrain_preview},
        },
    },
    screens::{InGameOverlay, Screen, palette},
};

use super::{AdjustTool, ToolOnly, UseTool};

pub(super) fn plugin(app: &mut App) {
    app.add_observer(toggle_direction)
        .add_observer(use_tool)
        .add_systems(
            PostUpdate,
            show_preview
                .run_if(in_state(Screen::InGame))
                .run_if(in_state(InGameOverlay::Playing)),
        );
}

#[derive(Component)]
struct TerrainStatus;

pub(super) fn spawn_status(root: &mut ChildSpawnerCommands, font: Handle<Font>) {
    root.spawn((
        TerrainStatus,
        ToolOnly(ToolId::Terrain),
        Text::new("Abaixar · R / B alterna"),
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(palette::TEXT),
        Node {
            display: Display::None,
            ..default()
        },
    ));
}

fn toggle_direction(
    action: On<AdjustTool>,
    mut players: Query<(&Toolbelt, &mut TerrainDirection)>,
) {
    if let Ok((tools, mut direction)) = players.get_mut(action.0)
        && tools.active == ToolId::Terrain
    {
        *direction = match *direction {
            TerrainDirection::Lower => TerrainDirection::Raise,
            TerrainDirection::Raise => TerrainDirection::Lower,
        };
    }
}

fn use_tool(
    action: On<UseTool>,
    players: Query<(&Toolbelt, &TerrainDirection)>,
    mut commands: Commands,
) {
    if let Ok((tools, &direction)) = players.get(action.0)
        && tools.active == ToolId::Terrain
    {
        commands.trigger(EditTerrain {
            player: action.0,
            direction,
        });
    }
}

fn show_preview(
    local: Res<LocalSession>,
    grid: Res<WorldGrid>,
    tools: Query<(&Toolbelt, &TerrainDirection)>,
    players: Query<(&Transform, &PlayerAim)>,
    mut status: Single<&mut Text, With<TerrainStatus>>,
    mut gizmos: Gizmos,
) {
    let Ok((tools, &direction)) = tools.get(local.player) else {
        return;
    };
    if tools.active != ToolId::Terrain {
        return;
    }
    let mode = match direction {
        TerrainDirection::Lower => "Abaixar",
        TerrainDirection::Raise => "Elevar",
    };
    let target = players.get(local.player).ok().and_then(|(body, aim)| {
        let (origin, aim) = aim.ray(body);
        terrain_preview(
            &grid,
            origin,
            aim,
            direction,
            players.iter().map(|(body, _)| body.translation),
        )
    });
    let label = if let Some(target) = target {
        let (color, reason) = match target.blocked {
            None => (Color::srgb(0.24, 0.84, 0.58), ""),
            Some(reason) => (
                Color::srgb(0.94, 0.28, 0.30),
                match reason {
                    TerrainBlock::Limit => " · Limite atingido",
                    TerrainBlock::Building => " · Construção no caminho",
                    TerrainBlock::Player => " · Jogador no caminho",
                },
            ),
        };
        let outline = [0, 1, 3, 2, 0].map(|index| target.outline[index] + Vec3::Y * 0.02);
        gizmos.linestrip(outline, color);
        format!("{mode} · Y = {}{reason} · R / B alterna", target.level)
    } else {
        format!("{mode} · Mire no solo · R / B alterna")
    };
    status.set_if_neq(Text::new(label));
}
