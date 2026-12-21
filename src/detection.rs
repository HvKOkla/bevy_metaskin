use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use crate::{SkinQuality, MetaskinSettings};

pub fn detect_quality(info: &RenderAdapterInfo) -> SkinQuality {
    use bevy::render::renderer::RenderAdapterInfo;

    if info.device_type == bevy::render::render_resource::DeviceType::Cpu {
        return SkinQuality::Low;
    }

    let name = info.name.to_uppercase();

    if info.device_type == bevy::render::render_resource::DeviceType::IntegratedGpu {
        if name.contains("APPLE M") {
            return SkinQuality::High;
        }
        return SkinQuality::Low;
    }

    if info.device_type == bevy::render::render_resource::DeviceType::DiscreteGpu {
        if name.contains("RTX") || name.contains("RX 6") || name.contains("RX 7") {
            return SkinQuality::High;
        }
        return SkinQuality::Medium;
    }

    SkinQuality::Low
}


pub fn auto_detect_quality(
    adapter_info: Res<RenderAdapterInfo>,
    mut settings: ResMut<MetaskinSettings>,
) {
    if settings.auto_detect {
        settings.quality = detect_quality(&adapter_info);
    }
}