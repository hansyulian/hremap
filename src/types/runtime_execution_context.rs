use crate::types::{
    RuntimeAction, RuntimeConfig, RuntimeLayer, RuntimeModifierMask, KEY_CODE_LOOKUP_SIZE,
};

pub struct RuntimeExecutionContext<'a> {
    pub config: &'a RuntimeConfig,
    pub active_layer: &'a RuntimeLayer,
    pub held_modifier_mask: RuntimeModifierMask,
    pub shift_layer: Option<&'a RuntimeLayer>,
    pub active_actions: [Option<&'a RuntimeAction>; KEY_CODE_LOOKUP_SIZE],
}

impl<'a> RuntimeExecutionContext<'a> {
    pub fn new(config: &'a RuntimeConfig) -> Self {
        Self {
            config,
            active_layer: &config.layers[config.default_layer_index],
            held_modifier_mask: 0,
            shift_layer: None,
            active_actions: [None; KEY_CODE_LOOKUP_SIZE],
        }
    }

    pub fn get_current_layer(&self) -> &'a RuntimeLayer {
        if let Some(shift_layer) = self.shift_layer {
            shift_layer
        } else {
            self.active_layer
        }
    }

    /// Called on every window change. Clears transient per-layer state so stale
    /// actions from the previous window don't bleed into the new one.
    pub fn reset_layer_state(&mut self) {
        self.shift_layer = None;
        self.active_actions = [None; KEY_CODE_LOOKUP_SIZE];
    }
}
