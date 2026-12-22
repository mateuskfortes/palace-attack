use std::{collections::VecDeque, time::Duration};

use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    prelude::*,
    render::{ExtractSchedule, MainWorld, RenderApp, render_resource::PipelineCache},
    ui::IsDefaultUiCamera,
    world_serialization::WorldAsset,
};

use crate::gameplay::building::BuildKind;

use super::{Screen, in_game::BuildingModels, palette};

mod stage;
pub(super) use stage::WarmupConveyor;

const CONFIRMATION_FRAMES: u8 = 5;
const MAX_LOADING_TIME: Duration = Duration::from_secs(12);

pub(super) struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        let has_renderer = if let Some(renderer) = app.get_sub_app_mut(RenderApp) {
            renderer.add_systems(ExtractSchedule, read_pipeline_queue);
            true
        } else {
            false
        };

        app.insert_resource(RenderStatus {
            available: has_renderer,
            pipelines_idle: false,
        })
        .add_systems(OnEnter(Screen::Loading), start_loading)
        .add_systems(Update, advance_loading.run_if(in_state(Screen::Loading)))
        .add_systems(OnExit(Screen::Loading), |mut commands: Commands| {
            commands.remove_resource::<Warmup>();
        });
    }
}

#[derive(Resource)]
struct RenderStatus {
    available: bool,
    pipelines_idle: bool,
}

fn read_pipeline_queue(mut main: ResMut<MainWorld>, cache: Res<PipelineCache>) {
    main.resource_mut::<RenderStatus>().pipelines_idle = cache.waiting_pipelines().next().is_none();
}

#[derive(Resource)]
struct Warmup {
    stage: stage::Stage,
    progress: BatchProgress,
    remaining: VecDeque<(BuildKind, Handle<WorldAsset>)>,
    active: Vec<Entity>,
    started: Duration,
}

enum BatchProgress {
    Loading,
    Confirming(u8),
}

enum BatchReadiness {
    Empty,
    Pending,
    Ready,
}

#[derive(Debug, PartialEq, Eq)]
enum BatchAction {
    Wait,
    Frame,
    Complete,
}

impl BatchProgress {
    fn advance(&mut self, readiness: BatchReadiness, pipelines_idle: bool) -> BatchAction {
        use BatchReadiness::{Empty, Pending, Ready};

        match (self, readiness) {
            (_, Empty) => BatchAction::Complete,
            (Self::Loading, Pending) => BatchAction::Wait,
            (Self::Loading, Ready) => BatchAction::Frame,
            (Self::Confirming(frames), readiness) => {
                *frames = if matches!(readiness, Ready) && pipelines_idle {
                    *frames + 1
                } else {
                    0
                };
                if *frames >= CONFIRMATION_FRAMES {
                    BatchAction::Complete
                } else {
                    BatchAction::Wait
                }
            }
        }
    }
}

fn start_loading(
    mut commands: Commands,
    models: Res<BuildingModels>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    render: Res<RenderStatus>,
    time: Res<Time<Real>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let mut remaining: VecDeque<_> = models.scenes_for_warmup().into_iter().collect();
    if !render.available || remaining.is_empty() {
        next.set(Screen::InGame);
        return;
    }

    spawn_loading_screen(&mut commands, &assets);
    let stage = stage::spawn(&mut commands, &mut images);
    let active = stage::spawn_batch(&mut commands, stage.root, &mut remaining);
    commands.insert_resource(Warmup {
        stage,
        progress: BatchProgress::Loading,
        remaining,
        active,
        started: time.elapsed(),
    });
}

fn advance_loading(
    mut commands: Commands,
    assets: Res<AssetServer>,
    time: Res<Time<Real>>,
    render: Res<RenderStatus>,
    warmup: Option<ResMut<Warmup>>,
    mut layout: stage::StageLayout,
    mut next: ResMut<NextState<Screen>>,
) {
    let Some(mut warmup) = warmup else { return };
    if time.elapsed() - warmup.started >= MAX_LOADING_TIME {
        warn!("Aquecimento excedeu o tempo limite. Abrindo a partida.");
        next.set(Screen::InGame);
        return;
    }

    let readiness = poll_batch(&mut commands, &assets, &layout, &mut warmup.active);
    match warmup.progress.advance(readiness, render.pipelines_idle) {
        BatchAction::Wait => return,
        BatchAction::Frame => {
            if layout.frame_batch(&warmup.stage, &warmup.active) {
                warmup.progress = BatchProgress::Confirming(0);
            }
            return;
        }
        BatchAction::Complete => {}
    }

    for entity in warmup.active.drain(..) {
        commands.entity(entity).despawn();
    }
    if warmup.remaining.is_empty() {
        info!("Aquecimento dos modelos concluído.");
        next.set(Screen::InGame);
    } else {
        warmup.progress = BatchProgress::Loading;
        let root = warmup.stage.root;
        warmup.active = stage::spawn_batch(&mut commands, root, &mut warmup.remaining);
    }
}

fn poll_batch(
    commands: &mut Commands,
    assets: &AssetServer,
    layout: &stage::StageLayout,
    active: &mut Vec<Entity>,
) -> BatchReadiness {
    let mut all_ready = true;
    active.retain(|&entity| {
        let Ok((model, scene_ready)) = layout.scenes.get(entity) else {
            return false;
        };
        match assets.get_load_states(model.0.id()) {
            Some((LoadState::Failed(error), _, _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(error))) => {
                warn!("Falha no aquecimento de {:?}: {error}", model.0.path());
                commands.entity(entity).despawn();
                false
            }
            states => {
                all_ready &= scene_ready
                    && matches!(
                        states,
                        Some((LoadState::Loaded, _, RecursiveDependencyLoadState::Loaded))
                    );
                true
            }
        }
    });
    if active.is_empty() {
        BatchReadiness::Empty
    } else if all_ready {
        BatchReadiness::Ready
    } else {
        BatchReadiness::Pending
    }
}

fn spawn_loading_screen(commands: &mut Commands, assets: &AssetServer) {
    commands.spawn((Camera2d, IsDefaultUiCamera, DespawnOnExit(Screen::Loading)));
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::SURFACE),
            DespawnOnExit(Screen::Loading),
        ))
        .with_child((
            Text::new("Preparando partida..."),
            TextFont {
                font: assets.load::<Font>("fonts/DejaVuSans.ttf").into(),
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(palette::TEXT),
        ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_needs_framing_then_consecutive_ready_frames() {
        use BatchAction::{Complete, Frame, Wait};
        use BatchReadiness::{Pending, Ready};

        let mut progress = BatchProgress::Loading;
        assert_eq!(progress.advance(Pending, true), Wait);
        assert_eq!(progress.advance(Ready, false), Frame);
        assert_eq!(progress.advance(Ready, true), Frame);

        progress = BatchProgress::Confirming(0);
        assert_eq!(progress.advance(Ready, true), Wait);
        assert_eq!(progress.advance(Pending, true), Wait);
        assert_eq!(progress.advance(Ready, true), Wait);
        assert_eq!(progress.advance(Ready, false), Wait);
        for _ in 1..CONFIRMATION_FRAMES {
            assert_eq!(progress.advance(Ready, true), Wait);
        }
        assert_eq!(progress.advance(Ready, true), Complete);
    }

    #[test]
    fn batch_without_remaining_models_can_be_skipped() {
        let mut progress = BatchProgress::Loading;
        assert_eq!(
            progress.advance(BatchReadiness::Empty, false),
            BatchAction::Complete,
        );
    }
}
