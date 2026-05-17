use crate::{
    io::{emit::emit_combo, output::VirtualOutputDevice},
    types::{LayerMode, MacroMode, RuntimeAction, RuntimeExecutionContext},
};
pub fn cancel_remap_action(
    action: &RuntimeAction,
    runtime_execution_context: &mut RuntimeExecutionContext,
    virtual_output: &mut VirtualOutputDevice,
) {
    match action {
        RuntimeAction::Keys { keys } => {
            emit_combo(
                virtual_output,
                &keys,
                0,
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
                MacroMode::Hold => macro_controller.stop(),
                _ => {}
            }
        }
        RuntimeAction::SwitchLayer {
            mode,
            layer_index: _,
        } => {
            if *mode != LayerMode::Shift {
                return;
            }
            tracing::debug!("Shift layer release");
            runtime_execution_context.shift_layer = None;
        }
        _ => {}
    }
}
