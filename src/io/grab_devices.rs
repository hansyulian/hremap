use std::path::Path;

use evdev::{enumerate, Device, EventStream, RelativeAxisType};
use tokio_stream::StreamMap;

use crate::io::input::should_grab;

pub enum DeviceKind {
    Keyboard,
    Mouse,
}

// ─── Grab all matching devices at startup ─────────────────────────────────────
pub fn grab_devices(
    device_names: &[String],
) -> (
    StreamMap<String, EventStream>,
    StreamMap<String, EventStream>,
) {
    let mut keyboards = StreamMap::new();
    let mut mice = StreamMap::new();

    for (_, raw_device) in enumerate() {
        if !should_grab(&raw_device, device_names) {
            continue;
        }

        let name = raw_device.name().unwrap_or("unknown").to_string();
        let kind = device_kind(&raw_device);

        let mut device: Device = raw_device.into();

        match device.grab() {
            Ok(_) => match device.into_event_stream() {
                Ok(stream) => {
                    tracing::debug!("Grabbed device: {}", name);
                    match kind {
                        DeviceKind::Keyboard => keyboards.insert(name, stream),
                        DeviceKind::Mouse => mice.insert(name, stream),
                    };
                }
                Err(e) => tracing::warn!("Failed to stream {}: {}", name, e),
            },
            Err(e) => tracing::warn!("Failed to grab {}: {}", name, e),
        }
    }

    (keyboards, mice)
}

// ─── Hot-plug: try to grab a newly appeared device by path ───────────────────
pub fn try_grab_device(
    path: &Path,
    device_names: &[String],
) -> Option<(String, DeviceKind, EventStream)> {
    let raw_device = Device::open(path)
        .map_err(|e| tracing::warn!("Hot-plug: failed to open {:?}: {}", path, e))
        .ok()?;

    if !should_grab(&raw_device, device_names) {
        return None;
    }

    let name = raw_device.name().unwrap_or("unknown").to_string();
    let kind = device_kind(&raw_device);
    let mut device: Device = raw_device;

    match device.grab() {
        Ok(_) => match device.into_event_stream() {
            Ok(stream) => {
                tracing::info!("Hot-plug: grabbed '{}'", name);
                Some((name, kind, stream))
            }
            Err(e) => {
                tracing::warn!("Hot-plug: failed to stream '{}': {}", name, e);
                None
            }
        },
        Err(e) => {
            tracing::warn!("Hot-plug: failed to grab '{}': {}", name, e);
            None
        }
    }
}

fn device_kind(device: &Device) -> DeviceKind {
    if let Some(rel) = device.supported_relative_axes() {
        if rel.contains(RelativeAxisType::REL_X) {
            return DeviceKind::Mouse;
        }
    }
    DeviceKind::Keyboard
}
