//! Config helpers bridging Tk to Ms settings and message speed.
use crate::prelude::*;

mod message_speed {
    pub const STRIDE: u32 = 4;
}

pub fn tk_get_asia_mode(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_MsGetAsiaMode, &[])
}

pub fn tk_get_save_config_english(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_MsGetSaveConfigEnglish, &[])
}

pub fn tk_init_message_speed(c: &mut Ctx) {
    let mut i = 1;
    while i >= 0 {
        let addr = g_TkMessageSpeed.wrapping_add((i as u32).wrapping_mul(message_speed::STRIDE));
        c.set_float(addr, 2.0f32);
        i -= 1;
    }
}

pub fn tk_get_message_speed(c: &mut Ctx, i: i32) -> f32 {
    let i = i != 0;
    let addr = g_TkMessageSpeed.wrapping_add((i as u32).wrapping_mul(message_speed::STRIDE));
    c.float(addr)
}

pub fn tk_set_message_speed(c: &mut Ctx, i: i32, v: f32) {
    let i = i != 0;
    let addr = g_TkMessageSpeed.wrapping_add((i as u32).wrapping_mul(message_speed::STRIDE));
    c.set_float(addr, v);
}

game! {
    F_TkGetAsiaMode => tk_get_asia_mode() -> i32;
    F_TkGetSaveConfigEnglish => tk_get_save_config_english() -> i32;
    F_TkInitMessageSpeed => tk_init_message_speed();
    F_TkGetMessageSpeed => tk_get_message_speed(i32) -> f32;
    F_TkSetMessageSpeed => tk_set_message_speed(i32, f32);
}
