use bevy::{color::palettes::css::SILVER, prelude::*};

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
        .add_systems(Startup, demo)
        .run();
}

fn demo(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((PointLight::default(), Transform::from_xyz(0.0, 4.0, 0.0)));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::new(0.0, 1.0, 0.0), Vec2::new(2.0, 4.0)))),
        MeshMaterial3d(materials.add(Color::from(SILVER))),
    ));
}
