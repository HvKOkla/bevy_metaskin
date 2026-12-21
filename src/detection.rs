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