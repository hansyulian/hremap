use evdev::{EventType, InputEvent, RelativeAxisType};

use crate::{
    types::InputActionPath,
    types::{
        RuntimeKeyCode, RuntimeLayer, MODIFIER_MASK_LOOKUP_TABLE, WHEEL_DOWN_CODE, WHEEL_UP_CODE,
    },
};

pub fn calculate_action_path(
    runtime_layer: &RuntimeLayer,
    input_event: &InputEvent,
) -> (InputActionPath, RuntimeKeyCode, i32) {
    match input_event.event_type() {
        EventType::SYNCHRONIZATION => (InputActionPath::Drop, 0, 0),
        EventType::MISC => (InputActionPath::Drop, 0, 0),
        EventType::RELATIVE => {
            let code = input_event.code();
            if code == RelativeAxisType::REL_WHEEL.0 || code == RelativeAxisType::REL_WHEEL_HI_RES.0
            {
                let value = input_event.value();
                let wheel_code = if value > 0 {
                    WHEEL_UP_CODE
                } else {
                    WHEEL_DOWN_CODE
                };
                if runtime_layer.mappings[wheel_code].is_some() {
                    return (InputActionPath::RemapCheck, wheel_code, 1);
                } else {
                    return (InputActionPath::Passthrough, 0, 0);
                }
            }
            (InputActionPath::Passthrough, 0, 0)
        }
        EventType::KEY => {
            let code = input_event.code() as usize;
            if MODIFIER_MASK_LOOKUP_TABLE[code] != 0 {
                return (InputActionPath::Modifier, code, input_event.value());
            }
            if runtime_layer.mappings[code].is_some() {
                return (InputActionPath::RemapCheck, code, input_event.value());
            } else {
                return (InputActionPath::Passthrough, 0, 0);
            }
        }
        EventType::ABSOLUTE => (InputActionPath::Passthrough, 0, 0),
        _ => (InputActionPath::Passthrough, 0, 0),
    }
}
