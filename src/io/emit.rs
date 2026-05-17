use crate::{
    io::output::VirtualOutputDevice,
    types::{
        RuntimeKeyCombo, RuntimeModifierMask, ALT_KEY_CODE, ALT_MASK_VALUE, CTRL_KEY_CODE,
        CTRL_MASK_VALUE, META_KEY_CODE, META_MASK_VALUE, SHIFT_KEY_CODE, SHIFT_MASK_VALUE,
    },
};
use anyhow::Result;
use evdev::{EventType, InputEvent};

fn emit_key(output: &mut VirtualOutputDevice, code: usize, value: i32) -> Result<()> {
    output.emit(&[InputEvent::new(EventType::KEY, code as u16, value)])?;
    Ok(())
}

pub fn emit_combo(
    output: &mut VirtualOutputDevice,
    combo: &RuntimeKeyCombo,
    value: i32,
    held_modifier_mask: RuntimeModifierMask,
) -> Result<()> {
    let missing_modifier_mask = (combo.modifier_mask | held_modifier_mask) ^ held_modifier_mask;
    if value != 0 {
        if (missing_modifier_mask & SHIFT_MASK_VALUE) == SHIFT_MASK_VALUE {
            let _ = emit_key(output, SHIFT_KEY_CODE, 1);
        }
        if (missing_modifier_mask & CTRL_MASK_VALUE) == CTRL_MASK_VALUE {
            let _ = emit_key(output, CTRL_KEY_CODE, 1);
        }
        if (missing_modifier_mask & ALT_MASK_VALUE) == ALT_MASK_VALUE {
            let _ = emit_key(output, ALT_KEY_CODE, 1);
        }
        if (missing_modifier_mask & META_MASK_VALUE) == META_MASK_VALUE {
            let _ = emit_key(output, META_KEY_CODE, 1);
        }
        let _ = emit_key(output, combo.key_code, value)?;
    } else {
        // reverse the execution sequence
        let _ = emit_key(output, combo.key_code, 0)?;
        if (missing_modifier_mask & META_MASK_VALUE) == META_MASK_VALUE {
            let _ = emit_key(output, META_KEY_CODE, 0);
        }
        if (missing_modifier_mask & ALT_MASK_VALUE) == ALT_MASK_VALUE {
            let _ = emit_key(output, ALT_KEY_CODE, 0);
        }
        if (missing_modifier_mask & CTRL_MASK_VALUE) == CTRL_MASK_VALUE {
            let _ = emit_key(output, CTRL_KEY_CODE, 0);
        }

        if (missing_modifier_mask & SHIFT_MASK_VALUE) == SHIFT_MASK_VALUE {
            let _ = emit_key(output, SHIFT_KEY_CODE, 0);
        }
    }
    Ok(())
}
