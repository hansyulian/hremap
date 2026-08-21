use crate::{
    io::{cancel_remap_action::cancel_remap_action, output::VirtualOutputDevice},
    types::{RuntimeExecutionContext, RuntimeSearchLayer, KEY_CODE_LOOKUP_SIZE},
    watcher::WindowInfo,
};

// ─── Layer helpers ────────────────────────────────────────────────────────────
pub fn on_active_window_change<'a>(
    context: &'a mut RuntimeExecutionContext,
    window: &Option<WindowInfo>,
    virtual_output: &mut VirtualOutputDevice,
) {
    let next_layer = if let Some(win) = window {
        tracing::info!(
            "Detected Window = pid: '{}' wm_class: '{}' title: '{}'",
            win.pid,
            win.wm_class,
            win.title,
        );
        let wm_class_lowercase = win.wm_class.to_lowercase();
        let next_layer_index_from_wm_class =
            find_matching_search(&context.config.wm_class_searches, &wm_class_lowercase);
        tracing::debug!(
            "WM Class search index: {:#?}",
            next_layer_index_from_wm_class
        );
        match next_layer_index_from_wm_class {
            Some(i) => &context.config.layers[i],
            None => {
                let title_lowercase = win.title.to_lowercase();
                let next_layer_index_from_title =
                    find_matching_search(&context.config.title_searches, &title_lowercase);
                tracing::debug!("Title search index: {:#?}", next_layer_index_from_title);
                match next_layer_index_from_title {
                    Some(i) => &context.config.layers[i],
                    None => &context.config.layers[context.config.default_layer_index],
                }
            }
        }
    } else {
        tracing::debug!("No active window");
        &context.config.layers[context.config.default_layer_index]
    };
    // Release any virtual keys that are currently held down before switching layers.
    // Without this, the key-up event would have no active_action to cancel against
    // and the remapped key stays stuck in the down state.
    for key_code in 0..KEY_CODE_LOOKUP_SIZE {
        if let Some(action) = context.active_actions[key_code] {
            tracing::debug!("Window change: releasing held action for key_code {}", key_code);
            cancel_remap_action(action, context, virtual_output);
            context.active_actions[key_code] = None;
        }
    }

    tracing::info!("Next layer: {}", next_layer.name);
    context.active_layer = next_layer;
    context.reset_layer_state();

    for controller in &context.config.macro_controllers {
        if controller.is_running() {
            controller.stop();
        }
    }
}

fn find_matching_search<'a>(searches: &'a Vec<RuntimeSearchLayer>, value: &str) -> Option<usize> {
    for search in searches {
        if value.contains(&search.search) {
            return Some(search.layer_index);
        }
    }
    None
}
