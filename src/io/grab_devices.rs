use evdev::{enumerate, Device, EventStream, RelativeAxisType};
use tokio_stream::StreamMap;

use crate::io::input::should_grab;

// ─── Grab input devices ───────────────────────────────────────────────────────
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

// ─── Device type hint for splitting streams ───────────────────────────────────
enum DeviceKind {
    Keyboard,
    Mouse,
}

fn device_kind(device: &Device) -> DeviceKind {
    // evdev exposes supported event types; mice have REL_X/REL_Y
    use RelativeAxisType;
    if let Some(rel) = device.supported_relative_axes() {
        if rel.contains(RelativeAxisType::REL_X) {
            return DeviceKind::Mouse;
        }
    }
    DeviceKind::Keyboard
}
