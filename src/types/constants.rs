use std::sync::atomic::Ordering;

use evdev::Key;

pub type RuntimeKeyCode = usize;
pub type RuntimeModifierMask = usize;

pub const MODIFIER_MASK_SIZE: usize = 16;
pub const WHEEL_UP: Key = Key::new(254);
pub const WHEEL_DOWN: Key = Key::new(255);
pub const KEY_CODE_LOOKUP_SIZE: RuntimeKeyCode = 300; // highest is 276 for the mouse extra

pub const SHIFT_MASK_VALUE: RuntimeModifierMask = 1;
pub const CTRL_MASK_VALUE: RuntimeModifierMask = 2;
pub const ALT_MASK_VALUE: RuntimeModifierMask = 4;
pub const META_MASK_VALUE: RuntimeModifierMask = 8;

pub const SHIFT_KEY_CODE: usize = Key::KEY_RIGHTSHIFT.code() as usize;
pub const CTRL_KEY_CODE: usize = Key::KEY_RIGHTCTRL.code() as usize;
pub const ALT_KEY_CODE: usize = Key::KEY_RIGHTALT.code() as usize;
pub const META_KEY_CODE: usize = Key::KEY_RIGHTMETA.code() as usize;

pub const MODIFIER_MASK_LOOKUP_TABLE: [usize; KEY_CODE_LOOKUP_SIZE] = const {
    let mut table = [0usize; KEY_CODE_LOOKUP_SIZE];
    table[Key::KEY_LEFTSHIFT.code() as usize] = SHIFT_MASK_VALUE;
    table[Key::KEY_RIGHTSHIFT.code() as usize] = SHIFT_MASK_VALUE;
    table[Key::KEY_LEFTCTRL.code() as usize] = CTRL_MASK_VALUE;
    table[Key::KEY_RIGHTCTRL.code() as usize] = CTRL_MASK_VALUE;
    table[Key::KEY_LEFTALT.code() as usize] = ALT_MASK_VALUE;
    table[Key::KEY_RIGHTALT.code() as usize] = ALT_MASK_VALUE;
    table[Key::KEY_LEFTMETA.code() as usize] = META_MASK_VALUE;
    table[Key::KEY_RIGHTMETA.code() as usize] = META_MASK_VALUE;
    table
};

pub const MIN_DELAY_MS: u64 = 5;

pub const WHEEL_UP_CODE: usize = WHEEL_UP.code() as usize;
pub const WHEEL_DOWN_CODE: usize = WHEEL_DOWN.code() as usize;
pub const MACRO_ACTION_ORDERING: Ordering = Ordering::Relaxed;
