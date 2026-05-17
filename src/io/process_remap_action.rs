use evdev::InputEvent;

use crate::{
    io::{
        cancel_remap_action::cancel_remap_action, handle_remap_action::handle_remap_action,
        output::VirtualOutputDevice,
    },
    types::{RuntimeExecutionContext, RuntimeKeyCode},
};

pub fn process_remap_action(
    key_code: RuntimeKeyCode,
    input_event: &InputEvent,
    runtime_execution_context: &mut RuntimeExecutionContext,
    virtual_output: &mut VirtualOutputDevice,
) {
    // ignoring shift trigger key's 1 (down) and 2 (held)
    let value = input_event.value();
    // tracing::debug!(
    //     "Executing remap action for key code {} value {}",
    //     key_code,
    //     value
    // );

    // cancel previous actions
    if value == 0 {
        if let Some(action) = runtime_execution_context.active_actions[key_code] {
            cancel_remap_action(action, runtime_execution_context, virtual_output);
        } else {
            // no remapped action, passthrough 0
            virtual_output.emit(&[input_event.clone()]).unwrap();
            return;
        }
        runtime_execution_context.active_actions[key_code] = None;
    }

    let layer = runtime_execution_context.get_current_layer();
    let action = match layer.lookup(key_code, runtime_execution_context.held_modifier_mask) {
        Some(action) => action,
        None => {
            // if no action ,passthrough
            // tracing::debug!("No action for key code {}", key_code);
            virtual_output.emit(&[input_event.clone()]).unwrap();
            return;
        }
    };
    // set for cancellation action later
    runtime_execution_context.active_actions[key_code] = Some(action);
    handle_remap_action(value, action, runtime_execution_context, virtual_output);
}
