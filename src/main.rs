use bevy::prelude::*;

#[derive(Component)]
struct Position {
    x: f32,
    y: f32,
}

#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, add_gleebo);
        // app.add_systems(Update, /* Stuff goes here */);
    }
}

fn main() {
    let app_window = Some(Window {
        title: "Gleebo Run".into(),
        ..default()
    });

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: app_window,
            ..default()
        }))
        .add_plugins(MyPlugin)
        .run();
}

fn add_gleebo(mut commands: Commands) {
    commands.spawn((Position { x: -300.0, y: 20.0 }, Velocity { x: 0.0, y: 0.0 }));
}
