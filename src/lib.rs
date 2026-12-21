use bevy::prelude::*;


#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource)]
pub enum SkinQuality {
    Low,
    Medium,
    High,
}

impl Default for SkinQuality {
    fn default() -> Self {
        SkinQuality::Low
    }
}


#[derive(Resource, Debug, Clone)]
pub struct MetaskinSettings {
    pub quality: SkinQuality,
    pub auto_detect: bool,
}

impl Default for MetaskinSettings {
    fn default() -> Self {
        Self {
            quality: SkinQuality::default(),
            auto_detect: true,
        }
    }
}


pub struct MetaskinPlugin;

impl Plugin for MetaskinPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MetaskinSettings>();
    }
}