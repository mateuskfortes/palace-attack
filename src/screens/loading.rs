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
const MAX_BATCH_IDLE: Duration = Duration::from_secs(6);
const MAX_LOADING_TIME: Duration = Duration::from_secs(30);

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
    watchdog: BatchWatchdog,
    incomplete: bool,
}

struct BatchWatchdog {
    last_progress: Duration,
    pending: usize,
}

impl BatchWatchdog {
    fn new(now: Duration, pending: usize) -> Self {
        Self {
            last_progress: now,
            pending,
        }
    }

    fn observe(&mut self, now: Duration, pending: usize, advanced: bool) -> bool {
        if pending < self.pending || advanced {
            self.last_progress = now;
        }
        self.pending = self.pending.min(pending);
        now - self.last_progress >= MAX_BATCH_IDLE
    }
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
    let now = time.elapsed();
    let watchdog = BatchWatchdog::new(now, active.len());
    commands.insert_resource(Warmup {
        stage,
        progress: BatchProgress::Loading,
        remaining,
        active,
        started: now,
        watchdog,
        incomplete: false,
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
    let now = time.elapsed();
    if now - warmup.started >= MAX_LOADING_TIME {
        warn!("Aquecimento atingiu o limite total. Abrindo a partida.");
        log_skipped_models(&warmup.active, &layout);
        for (_, model) in &warmup.remaining {
            warn!("Modelo fora do aquecimento: {:?}", model.path());
        }
        next.set(Screen::InGame);
        return;
    }

    let previous_count = warmup.active.len();
    let (readiness, pending) = poll_batch(&mut commands, &assets, &layout, &mut warmup.active);
    warmup.incomplete |= warmup.active.len() < previous_count;
    let action = warmup.progress.advance(readiness, render.pipelines_idle);

    if action != BatchAction::Complete {
        let advanced = match action {
            BatchAction::Frame => {
                let framed = layout.frame_batch(&warmup.stage, &warmup.active);
                if framed {
                    warmup.progress = BatchProgress::Confirming(0);
                }
                framed
            }
            BatchAction::Wait | BatchAction::Complete => false,
        };
        if !warmup.watchdog.observe(now, pending, advanced) {
            return;
        }
        warn!("Lote de aquecimento ficou sem progresso. Pulando o lote.");
        log_skipped_models(&warmup.active, &layout);
        warmup.incomplete = true;
    }

    for entity in warmup.active.drain(..) {
        commands.entity(entity).despawn();
    }
    if warmup.remaining.is_empty() {
        if warmup.incomplete {
            warn!("Aquecimento encerrado com modelos pendentes. Abrindo a partida.");
        } else {
            info!("Aquecimento dos modelos concluído.");
        }
        next.set(Screen::InGame);
    } else {
        warmup.progress = BatchProgress::Loading;
        let root = warmup.stage.root;
        warmup.active = stage::spawn_batch(&mut commands, root, &mut warmup.remaining);
        warmup.watchdog = BatchWatchdog::new(now, warmup.active.len());
    }
}

fn log_skipped_models(active: &[Entity], layout: &stage::StageLayout) {
    for &entity in active {
        if let Ok((model, _)) = layout.scenes.get(entity) {
            warn!("Modelo fora do aquecimento: {:?}", model.0.path());
        }
    }
}

fn poll_batch(
    commands: &mut Commands,
    assets: &AssetServer,
    layout: &stage::StageLayout,
    active: &mut Vec<Entity>,
) -> (BatchReadiness, usize) {
    let mut pending = 0;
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
                let ready = scene_ready
                    && matches!(
                        states,
                        Some((LoadState::Loaded, _, RecursiveDependencyLoadState::Loaded))
                    );
                pending += usize::from(!ready);
                true
            }
        }
    });
    let readiness = if active.is_empty() {
        BatchReadiness::Empty
    } else if pending == 0 {
        BatchReadiness::Ready
    } else {
        BatchReadiness::Pending
    };
    (readiness, pending)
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
    fn batch_timeout_counts_from_last_progress() {
        let mut watchdog = BatchWatchdog::new(Duration::ZERO, 2);
        let progress = MAX_BATCH_IDLE - Duration::from_secs(1);
        assert!(!watchdog.observe(progress, 1, false));
        assert!(!watchdog.observe(MAX_BATCH_IDLE, 1, true));
        // A previously ready scene returning to pending and recovering is not new progress.
        assert!(!watchdog.observe(MAX_BATCH_IDLE * 2 - Duration::from_secs(1), 2, false));
        assert!(watchdog.observe(MAX_BATCH_IDLE * 2, 1, false));
        let mut next = BatchWatchdog::new(MAX_BATCH_IDLE * 2, 1);
        assert!(!next.observe(MAX_BATCH_IDLE * 2, 1, false));
    }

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
