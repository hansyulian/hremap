use crate::{types::RuntimeExecutionContext, watcher::WindowInfo};

// ─── Layer helpers ────────────────────────────────────────────────────────────
pub fn on_active_window_change<'a>(
    context: &'a mut RuntimeExecutionContext,
    window: &Option<WindowInfo>,
) {
    let next_layer = if let Some(win) = window {
        tracing::info!(
            "Detected Window = pid: '{}' wm_class: '{}' title: '{}'",
            win.pid,
            win.wm_class,
            win.title,
        );
        let next_layer_index = context
            .config
            .wm_class_to_layer_index_map
            .get(&win.wm_class);
        tracing::debug!("Next layer index: {:#?}", next_layer_index);
        match next_layer_index {
            Some(i) => &context.config.layers[*i],
            None => &context.config.layers[context.config.default_layer_index],
        }
    } else {
        tracing::debug!("No active window");
        &context.config.layers[context.config.default_layer_index]
    };
    tracing::debug!("Next layer: {}", next_layer.name);
    context.active_layer = next_layer;
}
