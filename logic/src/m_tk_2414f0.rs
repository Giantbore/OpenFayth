//! TK menu dummy controller/input helpers.

use crate::prelude::*;

pub fn tk_menu_set_dummy_controler_flag(c: &mut Ctx, v: i32) {
    c.set_u8(g_TkMenuDummyControlerFlag, v as u8);
}

pub fn tk_menu_get_dummy_controler_flag(c: &mut Ctx) -> i32 {
    c.u8(g_TkMenuDummyControlerFlag) as i32
}

pub fn tk_menu_get_dummy_controler(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuDummyControler)
}

pub fn tk_menu_get_dummy_controler_r(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuDummyControler)
}

pub fn tk_menu_get_dummy_controler_t(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuDummyControler)
}

pub fn to_menu_get_dummy_analog_controler(c: &mut Ctx, i: i32) -> i32 {
    match i {
        2 => c.u8(g_TkMenuDummyAnalogLeft) as i32,
        3 => c.u8(g_TkMenuDummyAnalogLeft + 2) as i32,
        0 => c.u8(g_TkMenuDummyAnalogRight) as i32,
        1 => c.u8(g_TkMenuDummyAnalogRight + 2) as i32,
        _ => 0x80,
    }
}

pub fn tk_menu_set_dummy_controler_pending(c: &mut Ctx, v: i32) {
    c.set_int(g_TkMenuDummyControlerPending, v);
}

pub fn to_menu_set_dummy_analog_controler(c: &mut Ctx, i: i32, v: u8) {
    match i {
        2 => c.set_u8(g_TkMenuDummyAnalogLeft + 1, v),
        3 => c.set_u8(g_TkMenuDummyAnalogLeft + 3, v),
        0 => c.set_u8(g_TkMenuDummyAnalogRight + 1, v),
        1 => c.set_u8(g_TkMenuDummyAnalogRight + 3, v),
        _ => {}
    }
}

pub fn tk_menu_snd_update(c: &mut Ctx) {
    call::<()>(c, F_TkSndUpdate, &[]);
}

pub fn tk_menu_flush_dummy_controler(c: &mut Ctx) {
    let v = c.int(g_TkMenuDummyControler + 4);
    c.set_int(g_TkMenuDummyControler, v);
    c.set_int(g_TkMenuDummyControler + 4, 0);

    let v = c.u8(g_TkMenuDummyAnalogLeft + 1);
    c.set_u8(g_TkMenuDummyAnalogLeft, v);
    c.set_u8(g_TkMenuDummyAnalogLeft + 1, 0x80);
    let v = c.u8(g_TkMenuDummyAnalogLeft + 3);
    c.set_u8(g_TkMenuDummyAnalogLeft + 2, v);
    c.set_u8(g_TkMenuDummyAnalogLeft + 3, 0x80);

    let v = c.u8(g_TkMenuDummyAnalogRight + 1);
    c.set_u8(g_TkMenuDummyAnalogRight, v);
    c.set_u8(g_TkMenuDummyAnalogRight + 1, 0x80);
    let v = c.u8(g_TkMenuDummyAnalogRight + 3);
    c.set_u8(g_TkMenuDummyAnalogRight + 2, v);
    c.set_u8(g_TkMenuDummyAnalogRight + 3, 0x80);
}

pub fn tk_menu_draw(_c: &mut Ctx) {}

pub fn tk_menu_init_dummy_controler(c: &mut Ctx) {
    c.set_int(g_TkMenuDummyControler, 0);
    c.set_int(g_TkMenuDummyControler + 4, 0);
    c.set_u8(g_TkMenuDummyControlerFlag, 0);
}

game! {
    F_TkMenuSetDummyControlerFlag => tk_menu_set_dummy_controler_flag(i32);
    F_TkMenuGetDummyControlerFlag => tk_menu_get_dummy_controler_flag() -> i32;
    F_TkMenuGetDummyControler => tk_menu_get_dummy_controler() -> i32;
    F_TkMenuGetDummyControlerR => tk_menu_get_dummy_controler_r() -> i32;
    F_TkMenuGetDummyControlerT => tk_menu_get_dummy_controler_t() -> i32;
    F_TOMenuGetDummyAnalogControler => to_menu_get_dummy_analog_controler(i32) -> i32;
    F_TkMenuSetDummyControlerPending => tk_menu_set_dummy_controler_pending(i32);
    F_TOMenuSetDummyAnalogControler => to_menu_set_dummy_analog_controler(i32, u8);
    F_TkMenuSndUpdate => tk_menu_snd_update();
    F_TkMenuFlushDummyControler => tk_menu_flush_dummy_controler();
    F_TkMenuDraw => tk_menu_draw();
    F_TkMenuInitDummyControler => tk_menu_init_dummy_controler();
}
