use tokio::sync::Notify;

use crate::types::{
    LayerMode, MacroMode, RuntimeKeyCode, RuntimeModifierMask, VolumeDirection,
    KEY_CODE_LOOKUP_SIZE, MACRO_ACTION_ORDERING, MODIFIER_MASK_SIZE,
};

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct RuntimeKeyCombo {
    pub key_code: RuntimeKeyCode,
    pub modifier_mask: RuntimeModifierMask,
}

#[derive(Debug, Clone)]
pub struct RuntimeMacroStep {
    pub combo: RuntimeKeyCombo,
    pub delay_ms: u64,
    pub up: bool,
}

#[derive(Clone, Debug)]
pub struct RuntimeMacroController {
    pub running_mutex: Arc<AtomicBool>,
    pub notify: Arc<Notify>,
}

impl RuntimeMacroController {
    pub fn new(running_mutex: Arc<AtomicBool>, notify: Arc<Notify>) -> Self {
        RuntimeMacroController {
            running_mutex,
            notify,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running_mutex.load(MACRO_ACTION_ORDERING)
    }

    pub fn start(&self) {
        tracing::debug!("Starting macro");
        self.running_mutex.store(true, MACRO_ACTION_ORDERING);
        self.notify.notify_one();
    }

    pub fn stop(&self) {
        tracing::debug!("Stopping macro");
        self.running_mutex.store(false, MACRO_ACTION_ORDERING);
    }
}

#[derive(Clone, Debug)]
pub enum RuntimeAction {
    Keys {
        keys: RuntimeKeyCombo,
    },
    Macro {
        mode: MacroMode,
        controller_index: usize,
    },
    SwitchLayer {
        layer_index: usize,
        mode: LayerMode,
    },
    Volume {
        direction: VolumeDirection,
        amount: f32,
    },
    Launch {
        command: String,
    },
}

// key code → [Option<Action>; 8] (indexed by modifier bitmask)

pub type RuntimeMappings =
    [Option<[Option<RuntimeAction>; MODIFIER_MASK_SIZE]>; KEY_CODE_LOOKUP_SIZE];

pub struct RuntimeLayer {
    pub name: String,
    pub mappings: RuntimeMappings,
}

impl RuntimeLayer {
    pub fn lookup(&self, runtime_key_code: usize, modifier_index: usize) -> Option<&RuntimeAction> {
        let actions_array = self.mappings.get(runtime_key_code)?.as_ref()?;

        if let Some(action) = actions_array.get(modifier_index)?.as_ref() {
            return Some(action);
        }

        actions_array.get(0)?.as_ref()
    }
}

pub struct RuntimeSearchLayer {
    pub search: String,
    pub layer_index: usize,
}

pub struct RuntimeConfig {
    pub layers: Vec<RuntimeLayer>,
    pub wm_class_searches: Vec<RuntimeSearchLayer>,
    pub title_searches: Vec<RuntimeSearchLayer>,
    pub layer_name_to_index_map: HashMap<String, usize>,
    pub default_layer_index: usize,
    pub device_names: Vec<String>,
    pub macro_controllers: Vec<RuntimeMacroController>,
}
