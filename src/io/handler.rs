use crate::io::calculate_action_path::calculate_action_path;
use crate::io::emit::emit_combo;
use crate::io::grab_devices::{grab_devices, try_grab_device, DeviceKind};
use crate::io::on_active_window_change::on_active_window_change;
use crate::io::output::VirtualOutputDevice;
use crate::io::process_remap_action::process_remap_action;
use crate::types::{InputActionPath, RuntimeExecutionContext};
use anyhow::Result;
use evdev::InputEvent;
use futures_util::StreamExt;
use tokio::sync::mpsc::Receiver;
use tokio::sync::watch;
use tokio_udev::{AsyncMonitorSocket, EventType, MonitorBuilder};

use crate::types::{RuntimeConfig, RuntimeMacroStep, MODIFIER_MASK_LOOKUP_TABLE};
use crate::watcher::WindowInfo;

// ─── Main event loop ──────────────────────────────────────────────────────────
pub async fn run(
    mut window_change_receiver: watch::Receiver<Option<WindowInfo>>,
    runtime_config: RuntimeConfig,
    macro_receiver: &mut Receiver<RuntimeMacroStep>,
) -> Result<()> {
    let mut virtual_output = VirtualOutputDevice::new()?;

    let (mut keyboard_input_streams, mut mouse_input_streams) =
        grab_devices(&runtime_config.device_names);

    if keyboard_input_streams.is_empty() && mouse_input_streams.is_empty() {
        anyhow::bail!("No keyboard or mouse devices found");
    }

    let mut udev_monitor = AsyncMonitorSocket::new(
        MonitorBuilder::new()?.match_subsystem("input")?.listen()?,
    )?;

    let mut runtime_execution_context = RuntimeExecutionContext::new(&runtime_config);

    loop {
        tokio::select! {
            // ─── Macro events ─────────────────────────────────────────────
            Some(macro_step) = macro_receiver.recv() => {
                let combo = macro_step.combo.clone();
                let up = macro_step.up;
                let key_value = if up { 0 } else { 1 };
                tracing::debug!("Macro event: {} {} {}", combo.key_code, combo.modifier_mask, key_value);
                emit_combo(&mut virtual_output, &combo, key_value, runtime_execution_context.held_modifier_mask).unwrap();
            }

            // ─── Window change ────────────────────────────────────────────
            _ = window_change_receiver.changed() => {
                let active_window = window_change_receiver.borrow_and_update().clone();
                on_active_window_change(&mut runtime_execution_context, &active_window, &mut virtual_output);
            }

            // ─── Hot-plug ─────────────────────────────────────────────────
            Some(event) = udev_monitor.next() => {
                match event {
                    Ok(ev) if ev.event_type() == EventType::Add => {
                        if let Some(path) = ev.devnode() {
                            tracing::info!("Hot-plug: device node appeared: {:?}", path);
                            if let Some((name, kind, stream)) =
                                try_grab_device(path, &runtime_config.device_names)
                            {
                                match kind {
                                    DeviceKind::Keyboard => {
                                        keyboard_input_streams.insert(name, stream);
                                    }
                                    DeviceKind::Mouse => {
                                        mouse_input_streams.insert(name, stream);
                                    }
                                }
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => tracing::warn!("Hot-plug: udev monitor error: {}", e),
                }
            }

            // ─── Input Streams (Keyboard/Mouse) ───────────────────────────
            Some((key, event)) = keyboard_input_streams.next() => {
                match event {
                    Ok(ev) => process_input_event(&ev, &mut runtime_execution_context, &mut virtual_output),
                    Err(e) => {
                        tracing::error!("Keyboard stream error on '{}': {} — removing to prevent spin loop", key, e);
                        keyboard_input_streams.remove(&key);
                    }
                }
            }
            Some((key, event)) = mouse_input_streams.next() => {
                match event {
                    Ok(ev) => process_input_event(&ev, &mut runtime_execution_context, &mut virtual_output),
                    Err(e) => {
                        tracing::error!("Mouse stream error on '{}': {} — removing to prevent spin loop", key, e);
                        mouse_input_streams.remove(&key);
                    }
                }
            }
        }
    }
}

fn process_input_event(
    input_event: &InputEvent,
    runtime_execution_context: &mut RuntimeExecutionContext<'_>,
    virtual_output: &mut VirtualOutputDevice,
) {
    let (action_path, runtime_key_code, runtime_key_value) =
        calculate_action_path(runtime_execution_context.get_current_layer(), input_event);
    match action_path {
        InputActionPath::Passthrough => {
            virtual_output.emit(&[input_event.clone()]).unwrap();
        }
        InputActionPath::RemapCheck => {
            process_remap_action(
                runtime_key_code,
                runtime_key_value,
                input_event,
                runtime_execution_context,
                virtual_output,
            );
        }
        InputActionPath::Modifier => {
            match runtime_key_value {
                1 => {
                    runtime_execution_context.held_modifier_mask |=
                        MODIFIER_MASK_LOOKUP_TABLE[runtime_key_code];
                }
                0 => {
                    runtime_execution_context.held_modifier_mask &=
                        !MODIFIER_MASK_LOOKUP_TABLE[runtime_key_code];
                }
                _ => {}
            }
            virtual_output.emit(&[input_event.clone()]).unwrap();
        }
        InputActionPath::Drop => {}
    }
}
