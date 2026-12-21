use bevy::prelude::*;
use bevy_metaskin::{MetaskinPlugin, MetaskinSettings, SkinQuality};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MetaskinPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, settings: Res<MetaskinSettings>) {
    println!("Metaskin quality: {:?}", settings.quality);
    commands.spawn(Camera3d::default());
}