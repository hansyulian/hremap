use crate::{
    actions,
    io::{emit::emit_combo, output::VirtualOutputDevice},
    types::{MacroMode, RuntimeAction, RuntimeExecutionContext},
};
pub fn handle_remap_action(
    value: i32,
    action: &RuntimeAction,
    runtime_execution_context: &mut RuntimeExecutionContext,
    virtual_output: &mut VirtualOutputDevice,
) {
    match action {
        RuntimeAction::Keys { keys } => {
            emit_combo(
                virtual_output,
                &keys,
                value,
                runtime_execution_context.held_modifier_mask,
            )
            .unwrap();
        }
        RuntimeAction::Macro {
            mode,
            controller_index,
        } => {
            let macro_controller =
                &runtime_execution_context.config.macro_controllers[*controller_index];
            match mode {
                MacroMode::Once => {
                    if value != 1 {
                        return;
                    }
                    if macro_controller.is_running() {
                        return;
                    }
                    macro_controller.start();
                }
                MacroMode::Hold => match value {
                    1 => macro_controller.start(),
                    0 => macro_controller.stop(),
                    _ => {}
                },
                MacroMode::Toggle => {
                    if value != 1 {
                        return;
                    }
                    if macro_controller.is_running() {
                        macro_controller.stop();
                    } else {
                        macro_controller.start();
                    }
                }
            }
        }
        RuntimeAction::SwitchLayer {
            layer_index,
            mode: _,
        } => {
            if value != 1 {
                return;
            }
            let config = runtime_execution_context.config;
            let layer_name = &runtime_execution_context.config.layers[*layer_index].name;

            if let Some(new_layer) = config.layers.get(*layer_index) {
                tracing::debug!("Shift layer on: {}", layer_name);
                runtime_execution_context.shift_layer = Some(new_layer);
            }
        }
        RuntimeAction::Launch { command } => {
            if value != 1 {
                return;
            }
            actions::launch(&command);
        }
        RuntimeAction::Volume { direction, amount } => {
            if value != 1 {
                return;
            }
            actions::system_volume(&direction, *amount);
        }
    }
}
