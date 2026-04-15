use bevy::prelude::*;

mod camera;
mod player;
mod renderer;
mod streaming;

use camera::IsoCameraPlugin;
use renderer::RendererPlugin;
use streaming::ChunkStreamingPlugin;

use crate::player::PlayerPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Isometric World".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(IsoCameraPlugin)
        .add_plugins(ChunkStreamingPlugin)
        .add_plugins(RendererPlugin)
        .add_plugins(PlayerPlugin)
        .run();
}
