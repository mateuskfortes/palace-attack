use bevy::prelude::*;

use crate::game::GamePlugin;

pub fn run() {
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Palace Attack".into(),
            resolution: (1280, 720).into(),
            ..default()
        }),
        ..default()
    });
    #[cfg(debug_assertions)]
    let plugins = plugins.set(bevy::log::LogPlugin {
        filter: format!(
            "{},palace_attack=trace",
            bevy::log::DEFAULT_FILTER.trim_end_matches(',')
        ),
        ..default()
    });

    App::new()
        .add_plugins(plugins)
        .add_plugins(GamePlugin)
        .add_systems(Startup, || {
            info!(version = env!("CARGO_PKG_VERSION"), "Jogo iniciado")
        })
        .run();
}
