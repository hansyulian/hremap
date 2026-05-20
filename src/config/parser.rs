use super::parse_key::parse_key;
use crate::config::macro_runner::create_macro_runner;
use crate::types::{
    RawAction, RawConfig, RawLayer, RuntimeAction, RuntimeConfig, RuntimeKeyCombo, RuntimeLayer,
    RuntimeMacroController, RuntimeMacroStep, RuntimeMappings, RuntimeSearchLayer,
    KEY_CODE_LOOKUP_SIZE, MIN_DELAY_MS, MODIFIER_MASK_LOOKUP_TABLE, MODIFIER_MASK_SIZE,
};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use tokio::sync::mpsc::Sender;

fn parse_combo(keys: &[String]) -> Result<RuntimeKeyCombo> {
    if keys.is_empty() {
        bail!("Empty trigger");
    }

    let mut modifier_mask: usize = 0;
    let mut main_key = None;

    for name in keys {
        let key = parse_key(name)?;
        let modifier_mask_value = MODIFIER_MASK_LOOKUP_TABLE[key.code() as usize];
        if modifier_mask_value == 0 {
            if main_key.is_some() {
                bail!("Multiple non-modifier keys in trigger: {:?}", keys);
            }
            main_key = Some(key);
        } else {
            modifier_mask |= modifier_mask_value;
        }
    }

    let key = match main_key {
        Some(k) => k,
        None => bail!("Modifier-only triggers are not supported: {:?}", keys),
    };
    Ok(RuntimeKeyCombo {
        key_code: key.code() as usize,
        modifier_mask,
    })
}

fn resolve_action(
    raw: &RawAction,
    layer_name_to_index_map: &HashMap<String, usize>,
    macro_controllers: &mut Vec<RuntimeMacroController>,
    macro_sender: &Sender<RuntimeMacroStep>,
) -> Result<RuntimeAction> {
    match raw {
        RawAction::Key { keys } => Ok(RuntimeAction::Keys {
            keys: parse_combo(keys)?,
        }),
        RawAction::Macro { mode, steps } => {
            let resolved_steps = steps
                .iter()
                .map(|s| {
                    Ok(RuntimeMacroStep {
                        combo: parse_combo(&s.keys)?,
                        delay_ms: match s.delay_ms {
                            Some(s) => {
                                if s < MIN_DELAY_MS {
                                    MIN_DELAY_MS
                                } else {
                                    s
                                }
                            }
                            None => MIN_DELAY_MS,
                        },
                        up: match s.up {
                            Some(s) => s,
                            None => false,
                        },
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let (is_running, notify) = create_macro_runner(resolved_steps.clone(), macro_sender);
            let controller_index = macro_controllers.len();
            macro_controllers.push(RuntimeMacroController::new(is_running, notify));
            Ok(RuntimeAction::Macro {
                mode: mode.clone(),
                controller_index,
            })
        }
        RawAction::SwitchLayer { layer, mode } => Ok(RuntimeAction::SwitchLayer {
            layer_index: layer_name_to_index_map.get(layer).cloned().unwrap(),
            mode: mode.clone(),
        }),
        RawAction::Volume { direction, amount } => Ok(RuntimeAction::Volume {
            direction: direction.clone(),
            amount: *amount,
        }),
        RawAction::Launch { command } => Ok(RuntimeAction::Launch {
            command: command.clone(),
        }),
    }
}

fn resolve_runtime_layer_mappings(
    name: &str,
    raw_layers: &HashMap<String, RawLayer>,
    layer_name_to_index_map: &HashMap<String, usize>,
    resolved_layers: &mut HashMap<String, RuntimeLayer>,
    macro_controllers: &mut Vec<RuntimeMacroController>,
    macro_sender: &Sender<RuntimeMacroStep>,
) -> Result<()> {
    // 1. if has been mapped by recursive resolve, just terminate
    if resolved_layers.contains_key(name) {
        return Ok(());
    }

    let raw_layer = match raw_layers.get(name) {
        Some(l) => l,
        None => bail!("Layer not found: {}", name),
    };
    // 2. Initialize mappings: Either start with parent's mappings or empty None
    let mut mappings: RuntimeMappings = if let Some(parent_name) = &raw_layer.parent {
        // Recursive call: MUST use '?' to propagate errors
        resolve_runtime_layer_mappings(
            parent_name,
            raw_layers,
            layer_name_to_index_map,
            resolved_layers,
            macro_controllers,
            macro_sender,
        )?;

        // After resolving parent, copy their mappings into ours
        resolved_layers.get(parent_name).unwrap().mappings.clone()
    } else {
        // No parent: Start with a fresh empty 2D array
        [const { Some([const { None }; MODIFIER_MASK_SIZE]) }; KEY_CODE_LOOKUP_SIZE]
    };

    // 3. Child mappings override parent (implementation of your loop)
    for raw_mapping in &raw_layer.mappings {
        let runtime_key_combo = parse_combo(&raw_mapping.trigger)?;
        let action = resolve_action(
            &raw_mapping.action,
            &layer_name_to_index_map,
            macro_controllers,
            macro_sender,
        )?;
        let key_code = runtime_key_combo.key_code;
        let modifier_mask_index = runtime_key_combo.modifier_mask;

        // Direct array assignment (Fastest)
        match mappings[key_code] {
            Some(ref mut actions) => {
                actions[modifier_mask_index] = Some(action);
            }
            None => {
                mappings[key_code] = Some([const { None }; MODIFIER_MASK_SIZE]);
                mappings[key_code].as_mut().unwrap()[modifier_mask_index] = Some(action);
            }
        }
    }

    // 4. Insert the finished layer into the resolved cache
    resolved_layers.insert(
        name.to_string(),
        RuntimeLayer {
            name: name.to_string(),
            mappings,
        },
    );

    Ok(())
}

pub fn load_raw_config_from_file(path: &str) -> Result<RawConfig> {
    let content = std::fs::read_to_string(path)?;
    let raw: RawConfig = serde_yaml::from_str(&content)?;
    Ok(raw)
}

pub fn parse_runtime_config_from_raw_config(
    raw_config: &RawConfig,
    macro_sender: &Sender<RuntimeMacroStep>,
) -> Result<RuntimeConfig> {
    let mut layer_name_to_index_map: HashMap<String, usize> = HashMap::new();
    let mut index_to_layer_name_map: Vec<String> = Vec::with_capacity(raw_config.layers.len());
    let mut macro_controllers: Vec<RuntimeMacroController> = Vec::new();

    // 1. Map names to indices
    for name in raw_config.layers.keys() {
        layer_name_to_index_map.insert(name.clone(), index_to_layer_name_map.len());
        index_to_layer_name_map.push(name.clone());
    }

    // 2. Resolve WM Classes
    let mut wm_class_searches: Vec<RuntimeSearchLayer> = Vec::new();
    let mut title_searches: Vec<RuntimeSearchLayer> = Vec::new();
    for profile in &raw_config.profiles {
        let layer_index = *layer_name_to_index_map
            .get(&profile.layer)
            .with_context(|| format!("Layer '{}' not found for profile", profile.layer))?;

        if let Some(wm_classes) = &profile.wm_classes {
            for wm_class in wm_classes {
                wm_class_searches.push(RuntimeSearchLayer {
                    layer_index,
                    search: wm_class.clone().to_lowercase(),
                });
            }
        }
        if let Some(titles) = &profile.titles {
            for wm_class in titles {
                title_searches.push(RuntimeSearchLayer {
                    layer_index,
                    search: wm_class.clone().to_lowercase(),
                });
            }
        }
    }

    // 3. Resolve Default Layer
    let default_layer_index = *layer_name_to_index_map
        .get(&raw_config.default_layer)
        .with_context(|| format!("Default layer '{}' not found", raw_config.default_layer))?;

    // 4. Resolve Mappings recursively
    let mut layer_name_to_runtime_layer_map: HashMap<String, RuntimeLayer> = HashMap::new();
    for name in raw_config.layers.keys() {
        resolve_runtime_layer_mappings(
            name,
            &raw_config.layers,
            &layer_name_to_index_map,
            &mut layer_name_to_runtime_layer_map,
            &mut macro_controllers,
            macro_sender,
        )?;
    }

    // 5. Final flat Vec construction
    let mut layers = Vec::with_capacity(index_to_layer_name_map.len());
    for name in &index_to_layer_name_map {
        let val = layer_name_to_runtime_layer_map
            .remove(name)
            .expect("Layer should have been resolved");
        layers.push(val);
    }

    Ok(RuntimeConfig {
        layers,
        wm_class_searches,
        title_searches,
        default_layer_index,
        device_names: raw_config.device_names.clone(),
        layer_name_to_index_map,
        macro_controllers,
    })
}
