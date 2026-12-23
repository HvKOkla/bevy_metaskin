// Copyright 2026 HvKOkla
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use bevy::prelude::*;
use bevy_metaskin::{MetaskinPlugin, MetaskinSettings};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MetaskinPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, settings: Res<MetaskinSettings>) {
    println!("Metaskin quality: {:?}", settings.quality);
    println!("Demo skeleton: no SkinMaterial yet.");

    commands.spawn(Camera3d::default());
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}