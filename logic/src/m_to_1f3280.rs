//! Text packet builders for the battle and menu windows: they write draw packets at the cursor g_TOPktCursor and draw the weapon ability window.
use crate::prelude::*;

mod weapon {
    pub const SLOTS: u32 = 0xb;
    pub const ABILITIES: u32 = 0xe;
}

mod rom_ability {
    pub const NAME: u32 = 0x0;
    pub const ICON: u32 = 0x68;
}

mod text_item {
    pub const COL: u32 = 0x0;
    pub const X0: u32 = 0x4;
    pub const Y0: u32 = 0x6;
    pub const F12: u32 = 0x12;
    pub const F13: u32 = 0x13;
}

mod text_glyph {
    pub const WIDTH: u32 = 0x10;
}

/// The Nth argument passed on the stack (after the eight in registers): 8 bytes each, low word first.
fn stack_int(c: &Ctx, n: u32) -> i32 {
    c.int(c.u32(29) + 8 * n)
}

/// The text moved left by its width: 12 per character in English, 9 otherwise.
fn text_left(c: &mut Ctx, buf: u32, x: i32) -> i32 {
    let lang = call::<i32>(c, F_TOGetFFXLang, &[]);
    let per_char = if lang == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 { 12 } else { 9 };
    let len = call::<i32>(c, F_strlen, &[buf.into()]);
    x.wrapping_sub(len.wrapping_mul(per_char))
}

pub fn to_btl_draw_weapon_ability_window(c: &mut Ctx, id: i32, x: i32, mut y: i32) {
    with_stack(c, 8, |c, s| {
        let (base, w_val, h_val) = (s, s + 4, s + 6);
        let w = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), base.into()]);
        if c.u8(w + weapon::SLOTS) == 0 {
            return;
        }
        let mut max_w: i32 = 0;
        let mut i: i32 = 0;
        while i < c.u8(w + weapon::SLOTS) as i32 {
            let index = c.u16(w + weapon::ABILITIES + (i as u32) * 2);
            if index != 0xFF {
                let ab = call::<u32>(c, F_MsGetRomAbility, &[index.into(), base.into()]);
                let name_off = c.u16(ab + rom_ability::NAME) as u32;
                let text = c.word(base).wrapping_add(name_off);
                call::<u32>(c, F__TOGetMessageWH, &[0i32.into(), text.into(), w_val.into(), h_val.into(), 0i32.into(), 0i32.into()]);
                let width = c.i16(w_val) as i32;
                if max_w < width {
                    max_w = width;
                }
            }
            i += 1;
        }
        if max_w <= 0x69 {
            max_w = 0x6A;
        }
        y = y.wrapping_sub(3);
        let slots = c.u8(w + weapon::SLOTS) as i32;
        y = y.wrapping_sub(slots.wrapping_mul(10));
        call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
        let frame_h = slots.wrapping_mul(20).wrapping_add(6);
        call::<()>(c, F_TOMkpBtlWindowFrame, &[x.into(), y.into(), max_w.wrapping_add(0x2A).into(), frame_h.into()]);
        let mut i: i32 = 0;
        while i < c.u8(w + weapon::SLOTS) as i32 {
            let index = c.u16(w + weapon::ABILITIES + (i as u32) * 2);
            if index == 0xFF {
                let text = call::<u32>(c, F_MsMenuGetText, &[1i32.into(), 0x1005i32.into(), 0i32.into()]);
                to_mkp_base_mes_font_plain(c, text, x.wrapping_add(0xD), i.wrapping_mul(20).wrapping_add(y).wrapping_add(7));
            } else {
                let ab = call::<u32>(c, F_MsGetRomAbility, &[index.into(), base.into()]);
                let name_off = c.u16(ab + rom_ability::NAME) as u32;
                let text = c.word(base).wrapping_add(name_off);
                let icon = c.u8(ab + rom_ability::ICON);
                let cursor = c.word(g_TOPktCursor);
                let next = call::<u32>(c, F_TOAddPktMenuIcon, &[cursor.into(), x.wrapping_add(0xD).into(), i.wrapping_mul(20).wrapping_add(y).wrapping_add(5).into(), icon.into()]);
                c.set_word(g_TOPktCursor, next);
                let cursor = c.word(g_TOPktCursor);
                let next = to_add_pkt_base_mes_font(c, cursor, text, x.wrapping_add(0x20), i.wrapping_mul(20).wrapping_add(y).wrapping_add(4), 0);
                c.set_word(g_TOPktCursor, next);
            }
            i += 1;
        }
    });
}

pub fn to_mkp_menu_weapon_name_icon(c: &mut Ctx, a: i32, b: i32, c_arg: i32, d: i32) {
    let list = c.word(g_TOPktCursor);
    let next = call::<u32>(c, F_TOAddPktMenuWeaponNameIcon, &[list.into(), a.into(), b.into(), c_arg.into(), d.into()]);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_mes_value(c: &mut Ctx, a: i32, b: i32, c_arg: i32, d: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_mes_value(c, list, a, b, c_arg, d);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_value_font_lclut_right(c: &mut Ctx, a: i32, b: i32, c_arg: i32, d: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_adp_value_font_lclut_right(c, list, a, b, c_arg, d);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_mes_value_type(c: &mut Ctx, a: i32, b: i32, c_arg: i32, d: i32, e: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_mes_value_type(c, list, a, b, c_arg, d, e);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_value_font_lclut_right_type(c: &mut Ctx, a: i32, b: i32, c_arg: i32, d: i32, e: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_adp_value_font_lclut_right_type(c, list, a, b, c_arg, d, e);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_easy_mes_font_l_center(c: &mut Ctx, a: u32, b: i32, c_arg: i32) {
    with_stack(c, 4, |c, v| {
        call::<u32>(c, F__TOGetMessageWH, &[0i32.into(), a.into(), v.into(), v.wrapping_add(2).into(), 0i32.into(), 0i32.into()]);
        let w0 = c.i16(v) as i32;
        let list = c.word(g_TOPktCursor);
        let next = to_add_pkt_base_mes_font_plain(c, list, a, b.wrapping_sub(w0 / 2), c_arg);
        c.set_word(g_TOPktCursor, next);
        call::<()>(c, F_TOCtrlPkt, &[]);
    });
}

pub fn to_mkp_base_mes_font_plain_right(c: &mut Ctx, a: u32, b: i32, c_arg: i32) {
    with_stack(c, 4, |c, v| {
        call::<u32>(c, F__TOGetMessageWH, &[0i32.into(), a.into(), v.into(), v.wrapping_add(2).into(), 0i32.into(), 0i32.into()]);
        let w0 = c.i16(v) as i32;
        let list = c.word(g_TOPktCursor);
        let next = to_add_pkt_base_mes_font_plain(c, list, a, b.wrapping_sub(w0), c_arg);
        c.set_word(g_TOPktCursor, next);
        call::<()>(c, F_TOCtrlPkt, &[]);
    });
}

pub fn to_mkp_base_mes_font_right(c: &mut Ctx, a: u32, b: i32, c_arg: i32, d: i32) {
    with_stack(c, 4, |c, v| {
        call::<u32>(c, F__TOGetMessageWH, &[0i32.into(), a.into(), v.into(), v.wrapping_add(2).into(), 0i32.into(), 0i32.into()]);
        let w0 = c.i16(v) as i32;
        let list = c.word(g_TOPktCursor);
        let next = to_add_pkt_base_mes_font(c, list, a, b.wrapping_sub(w0), c_arg, d);
        c.set_word(g_TOPktCursor, next);
        call::<()>(c, F_TOCtrlPkt, &[]);
    });
}

pub fn to_mkp_base_mes_font_plain(c: &mut Ctx, a: u32, b: i32, c_arg: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_plain(c, list, a, b, c_arg);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font(c: &mut Ctx, a: u32, b: i32, c_arg: i32, d: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font(c, list, a, b, c_arg, d);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font_alpha(c: &mut Ctx, a: u32, b: i32, c_arg: i32, d: i32, e: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_alpha(c, list, a, b, c_arg, d, e);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font_rgba(c: &mut Ctx, a: u32, b: i32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_rgba(c, list, a, b, c_arg, d, e, f, g, h);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font_l(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_l(c, list, a, b, c_arg, d);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font_lclut(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32, e: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_lclut(c, list, a, b, c_arg, d, e);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font_lclut_alpha(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_lclut_alpha(c, list, a, b, c_arg, d, e, f);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_mkp_base_mes_font_lclut_rgba(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_lclut_rgba(c, list, a, b, c_arg, d, e, f, g, h, i);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

/// Entry from translated code: the ninth argument is on the stack.
fn to_mkp_base_mes_font_lclut_rgba_entry(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32) {
    let i = stack_int(c, 0);
    to_mkp_base_mes_font_lclut_rgba(c, a, b, c_arg, d, e, f, g, h, i)
}

pub fn to_mkp_base_mes_font_lclut_type_rgba(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32, j: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_base_mes_font_lclut_type_rgba(c, list, a, b, c_arg, d, e, f, g, h, i, j);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

/// Entry from translated code: the ninth and tenth arguments are on the stack.
fn to_mkp_base_mes_font_lclut_type_rgba_entry(c: &mut Ctx, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32) {
    let i = stack_int(c, 0);
    let j = stack_int(c, 1);
    to_mkp_base_mes_font_lclut_type_rgba(c, a, b, c_arg, d, e, f, g, h, i, j)
}

pub fn to_mkp_mes_font_1612_grey(c: &mut Ctx, a: u32, b: i32, c_arg: i32, d: i32, e: i32) {
    let list = c.word(g_TOPktCursor);
    let next = to_add_pkt_mes_font_1612_grey(c, list, a, b, c_arg, d, e);
    c.set_word(g_TOPktCursor, next);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn to_adp_value_font_lclut_right_rgba(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), 0i32.into()]);
        let x = text_left(c, buf, x);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, e, f, g, h)
    })
}

/// Entry from translated code: the ninth argument is on the stack.
fn to_adp_value_font_lclut_right_rgba_entry(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32, g: i32) -> u32 {
    let h = stack_int(c, 0);
    to_adp_value_font_lclut_right_rgba(c, list, id, x, y, d, e, f, g, h)
}

pub fn to_adp_value_font_lclut_right(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), 0i32.into()]);
        let x = text_left(c, buf, x);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, 0x80, 0x80, 0x80, 0x80)
    })
}

pub fn to_add_pkt_mes_value_rgba(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), 0i32.into()]);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, e, f, g, h)
    })
}

/// Entry from translated code: the ninth argument is on the stack.
fn to_add_pkt_mes_value_rgba_entry(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32, g: i32) -> u32 {
    let h = stack_int(c, 0);
    to_add_pkt_mes_value_rgba(c, list, id, x, y, d, e, f, g, h)
}

pub fn to_add_pkt_mes_value(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), 0i32.into()]);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, 0x80, 0x80, 0x80, 0x80)
    })
}

pub fn to_add_pkt_mes_value_type_rgba(c: &mut Ctx, list: u32, a: i32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), a.into()]);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, e, f, g, h)
    })
}

/// Entry from translated code: the ninth and tenth arguments are on the stack.
fn to_add_pkt_mes_value_type_rgba_entry(c: &mut Ctx, list: u32, a: i32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32) -> u32 {
    let g = stack_int(c, 0);
    let h = stack_int(c, 1);
    to_add_pkt_mes_value_type_rgba(c, list, a, id, x, y, d, e, f, g, h)
}

pub fn to_add_pkt_mes_value_type(c: &mut Ctx, list: u32, a: i32, id: i32, x: i32, y: i32, d: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), a.into()]);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, 0x80, 0x80, 0x80, 0x80)
    })
}

pub fn to_adp_value_font_lclut_right_type_rgba(c: &mut Ctx, list: u32, a: i32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), a.into()]);
        let x = text_left(c, buf, x);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, e, f, g, h)
    })
}

/// Entry from translated code: the ninth and tenth arguments are on the stack.
fn to_adp_value_font_lclut_right_type_rgba_entry(c: &mut Ctx, list: u32, a: i32, id: i32, x: i32, y: i32, d: i32, e: i32, f: i32) -> u32 {
    let g = stack_int(c, 0);
    let h = stack_int(c, 1);
    to_adp_value_font_lclut_right_type_rgba(c, list, a, id, x, y, d, e, f, g, h)
}

pub fn to_adp_value_font_lclut_right_type(c: &mut Ctx, list: u32, a: i32, id: i32, x: i32, y: i32, d: i32) -> u32 {
    with_stack(c, 32, |c, buf| {
        call::<()>(c, F_TOValueToMesFontL, &[id.into(), buf.into(), a.into()]);
        let x = text_left(c, buf, x);
        to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, buf, x, y, d, 0, 0x80, 0x80, 0x80, 0x80)
    })
}

pub fn to_add_pkt_base_mes_font_plain(c: &mut Ctx, list: u32, a: u32, b: i32, c_arg: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, 0, a, b, c_arg, 0, 0, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_add_pkt_base_mes_font(c: &mut Ctx, list: u32, a: u32, b: i32, c_arg: i32, d: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, a, b, c_arg, d, 0, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_add_pkt_base_mes_font_alpha(c: &mut Ctx, list: u32, a: u32, b: i32, c_arg: i32, d: i32, e: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, a, b, c_arg, d, 0, 0x80, 0x80, 0x80, e)
}

pub fn to_add_pkt_base_mes_font_rgba(c: &mut Ctx, list: u32, a: u32, b: i32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, -1, a, b, c_arg, d, 0, e, f, g, h)
}

/// Entry from translated code: the ninth argument is on the stack.
fn to_add_pkt_base_mes_font_rgba_entry(c: &mut Ctx, list: u32, a: u32, b: i32, c_arg: i32, d: i32, e: i32, f: i32, g: i32) -> u32 {
    let h = stack_int(c, 0);
    to_add_pkt_base_mes_font_rgba(c, list, a, b, c_arg, d, e, f, g, h)
}

pub fn to_add_pkt_base_mes_font_l(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, a, b, c_arg, d, 0, 0, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_add_pkt_base_mes_font_lclut(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32, e: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, a, b, c_arg, d, e, 0, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_add_pkt_base_mes_font_lclut_alpha(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, a, b, c_arg, d, e, 0, 0x80, 0x80, 0x80, f)
}

pub fn to_add_pkt_base_mes_font_lclut_rgba(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, a, b, c_arg, d, e, 0, f, g, h, i)
}

/// Entry from translated code: the ninth and tenth arguments are on the stack.
fn to_add_pkt_base_mes_font_lclut_rgba_entry(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32) -> u32 {
    let h = stack_int(c, 0);
    let i = stack_int(c, 1);
    to_add_pkt_base_mes_font_lclut_rgba(c, list, a, b, c_arg, d, e, f, g, h, i)
}

pub fn to_add_pkt_base_mes_font_lclut_rgba_copy(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) -> u32 {
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, a, b, c_arg, d, e, 0, f, g, h, i)
}

/// Entry from translated code: the ninth and tenth arguments are on the stack.
fn to_add_pkt_base_mes_font_lclut_rgba_copy_entry(c: &mut Ctx, list: u32, a: i32, b: u32, c_arg: i32, d: i32, e: i32, f: i32, g: i32) -> u32 {
    let h = stack_int(c, 0);
    let i = stack_int(c, 1);
    to_add_pkt_base_mes_font_lclut_rgba_copy(c, list, a, b, c_arg, d, e, f, g, h, i)
}

pub fn to_add_pkt_base_mes_font_lclut_type_rgba(c: &mut Ctx, list: u32, win: i32, text: u32, x: i32, y: i32, clut: i32, f12: i32, r: i32, g: i32, b: i32, a: i32) -> u32 {
    let glyph = g_TOGlyphInfo;
    let it = g_TOTextItem;
    call::<u32>(c, F_memset, &[glyph.into(), 0i32.into(), 0x20i32.into()]);
    call::<u32>(c, F_memset, &[it.into(), 0i32.into(), 0x14i32.into()]);
    c.set_word(g_TOPktCursor, list);
    c.set_u16(it + text_item::X0, x as u16);
    c.set_u16(it + text_item::Y0, y as u16);
    c.set_u8(it + text_item::COL, r as u8);
    c.set_u8(it + text_item::COL + 1, g as u8);
    c.set_u8(it + text_item::COL + 2, b as u8);
    c.set_u8(it + text_item::COL + 3, a as u8);
    c.set_u8(it + text_item::F12, f12 as u8);
    c.set_u8(it + text_item::F13, clut as u8);
    let mut s = text;
    while c.u8(s) != 0 {
        let ch = c.u8(s);
        let group = call::<i32>(c, F_TOGetGroup, &[ch.into()]);
        match group {
            4 => {
                call::<u32>(c, F_TOGetFontInfo, &[s.into(), glyph.into()]);
                if c.u8(it + text_item::F12) == 1 {
                    call::<()>(c, F__TOMakePktFont1612Edge, &[it.into(), glyph.into()]);
                    call::<()>(c, F__TOMakePktFont1612Font, &[it.into(), glyph.into()]);
                    let x0 = c.i16(it + text_item::X0) as i32;
                    let nx = x0.wrapping_add(c.i16(glyph + text_glyph::WIDTH) as i32).wrapping_add(4);
                    c.set_u16(it + text_item::X0, nx as u16);
                } else {
                    call::<()>(c, F__TOMakePktFont1612Shadow, &[it.into(), glyph.into()]);
                    call::<()>(c, F__TOMakePktFont1612Font, &[it.into(), glyph.into()]);
                    let x0 = c.i16(it + text_item::X0) as i32;
                    let nx = x0.wrapping_add(c.i16(glyph + text_glyph::WIDTH) as i32).wrapping_add(2);
                    c.set_u16(it + text_item::X0, nx as u16);
                }
            }
            1 => {
                c.set_u16(it + text_item::X0, x as u16);
                let dy = if c.u8(it + text_item::F12) == 0 { 0x14 } else { 0x16 };
                let y0 = c.i16(it + text_item::Y0) as i32;
                c.set_u16(it + text_item::Y0, y0.wrapping_add(dy) as u16);
            }
            2 => {
                if ch == 7 {
                    if ((c.u8(s + 1) as i32 + 0x1F) as u8) < 0xF {
                        let x0 = c.i16(it + text_item::X0) as i32;
                        let nx = x0.wrapping_add(c.u8(s + 1) as i32).wrapping_add(0xFF20);
                        c.set_u16(it + text_item::X0, nx as u16);
                    }
                } else {
                    if ch == 0xA {
                        let s1 = c.u8(s + 1) as i32;
                        if (s1 & 0xF) != 0 {
                            let f13 = c.u8(it + text_item::F13) as i32;
                            c.set_u8(it + text_item::F13, ((f13 & 0xF0) | ((s1 & 0xF) - 1)) as u8);
                        }
                        if (s1 & 0xF0) >= 0x40 {
                            let f13 = c.u8(it + text_item::F13) as i32;
                            c.set_u8(it + text_item::F13, ((f13 & 0xF) | ((s1 & 0xF0) - 0x40)) as u8);
                        }
                    }
                    if ch == 0xB {
                        let id = c.u8(s + 1);
                        let x0 = c.i16(it + text_item::X0) as i32;
                        let y0 = c.i16(it + text_item::Y0) as i32;
                        let cursor = c.word(g_TOPktCursor);
                        let next = call::<u32>(c, F_TOAdpButtonIconRGBA, &[cursor.into(), id.into(), x0.into(), y0.into(), (r as u8).into(), (g as u8).into(), (b as u8).into(), (a as u8).into()]);
                        c.set_word(g_TOPktCursor, next);
                        let w = call::<i32>(c, F_TOGetButtonIconWidth, &[id.into()]);
                        let x0 = c.i16(it + text_item::X0) as i32;
                        c.set_u16(it + text_item::X0, x0.wrapping_add(w) as u16);
                    }
                }
            }
            3 => {
                if win != -1 {
                    call::<u32>(c, F_TOAddPktChangeMacro, &[win.into(), s.into(), it.into()]);
                }
            }
            _ => {}
        }
        s = call::<u32>(c, F_TOSkipCode, &[s.into()]);
    }
    c.word(g_TOPktCursor)
}

/// Entry from translated code: the ninth, tenth and eleventh arguments are on the stack.
fn to_add_pkt_base_mes_font_lclut_type_rgba_entry(c: &mut Ctx, list: u32, win: i32, text: u32, x: i32, y: i32, clut: i32, f12: i32, r: i32) -> u32 {
    let g = stack_int(c, 0);
    let b = stack_int(c, 1);
    let a = stack_int(c, 2);
    to_add_pkt_base_mes_font_lclut_type_rgba(c, list, win, text, x, y, clut, f12, r, g, b, a)
}

pub fn to_add_pkt_mes_font_1612_grey(c: &mut Ctx, list: u32, a: u32, b: i32, c_arg: i32, d: i32, e: i32) -> u32 {
    to_add_pkt_mes_font_1612(c, list, a, b, c_arg, d, 0x80, 0x80, 0x80, 0x80, e)
}

pub fn to_add_pkt_mes_font_1612(c: &mut Ctx, list: u32, text: u32, x: i32, y: i32, clut: i32, r: i32, g: i32, b: i32, a: i32, inter: i32) -> u32 {
    let glyph = g_TOGlyphInfo;
    let it = g_TOTextItem;
    call::<u32>(c, F_memset, &[glyph.into(), 0i32.into(), 0x20i32.into()]);
    call::<u32>(c, F_memset, &[it.into(), 0i32.into(), 0x14i32.into()]);
    c.set_word(g_TOPktCursor, list);
    c.set_u16(it + text_item::X0, x as u16);
    c.set_u16(it + text_item::Y0, y as u16);
    c.set_u8(it + text_item::COL, r as u8);
    c.set_u8(it + text_item::COL + 1, g as u8);
    c.set_u8(it + text_item::COL + 2, b as u8);
    c.set_u8(it + text_item::COL + 3, a as u8);
    c.set_u8(it + text_item::F12, 0);
    c.set_u8(it + text_item::F13, clut as u8);
    let mut s = text;
    while c.u8(s) != 0 {
        call::<u32>(c, F_TOGetFontInfoInterMode, &[s.into(), glyph.into(), inter.into()]);
        call::<()>(c, F__TOMakePktFont1612Shadow, &[it.into(), glyph.into()]);
        call::<()>(c, F__TOMakePktFont1612Font, &[it.into(), glyph.into()]);
        let x0 = c.i16(it + text_item::X0) as i32;
        let nx = x0.wrapping_add(c.i16(glyph + text_glyph::WIDTH) as i32).wrapping_add(2);
        c.set_u16(it + text_item::X0, nx as u16);
        s = call::<u32>(c, F_TOSkipCode, &[s.into()]);
    }
    c.word(g_TOPktCursor)
}

/// Entry from translated code: the ninth and tenth arguments are on the stack.
fn to_add_pkt_mes_font_1612_entry(c: &mut Ctx, list: u32, text: u32, x: i32, y: i32, clut: i32, r: i32, g: i32, b: i32) -> u32 {
    let a = stack_int(c, 0);
    let inter = stack_int(c, 1);
    to_add_pkt_mes_font_1612(c, list, text, x, y, clut, r, g, b, a, inter)
}

game! {
    F_TOBtlDrawWeaponAbilityWindow => to_btl_draw_weapon_ability_window(i32, i32, i32);
    F_TOMkpMenuWeaponNameIcon => to_mkp_menu_weapon_name_icon(i32, i32, i32, i32);
    F_TOMkpMesValue => to_mkp_mes_value(i32, i32, i32, i32);
    F_TOMkpValueFontLClutRight => to_mkp_value_font_lclut_right(i32, i32, i32, i32);
    F_TOMkpMesValueType => to_mkp_mes_value_type(i32, i32, i32, i32, i32);
    F_TOMkpValueFontLClutRightType => to_mkp_value_font_lclut_right_type(i32, i32, i32, i32, i32);
    F_TOMkpEasyMesFontLCenter => to_mkp_easy_mes_font_l_center(u32, i32, i32);
    F_TOMkpBaseMesFontPlainRight => to_mkp_base_mes_font_plain_right(u32, i32, i32);
    F_TOMkpBaseMesFontRight => to_mkp_base_mes_font_right(u32, i32, i32, i32);
    F_TOMkpBaseMesFontPlain => to_mkp_base_mes_font_plain(u32, i32, i32);
    F_TOMkpBaseMesFont => to_mkp_base_mes_font(u32, i32, i32, i32);
    F_TOMkpBaseMesFontAlpha => to_mkp_base_mes_font_alpha(u32, i32, i32, i32, i32);
    F_TOMkpBaseMesFontRGBA => to_mkp_base_mes_font_rgba(u32, i32, i32, i32, i32, i32, i32, i32);
    F_TOMkpBaseMesFontL => to_mkp_base_mes_font_l(i32, u32, i32, i32);
    F_TOMkpBaseMesFontLClut => to_mkp_base_mes_font_lclut(i32, u32, i32, i32, i32);
    F_TOMkpBaseMesFontLClutAlpha => to_mkp_base_mes_font_lclut_alpha(i32, u32, i32, i32, i32, i32);
    F_TOMkpBaseMesFontLClutRGBA => to_mkp_base_mes_font_lclut_rgba_entry(i32, u32, i32, i32, i32, i32, i32, i32);
    F_TOMkpBaseMesFontLClutTypeRGBA => to_mkp_base_mes_font_lclut_type_rgba_entry(i32, u32, i32, i32, i32, i32, i32, i32);
    F_TOMkpMesFont1612Grey => to_mkp_mes_font_1612_grey(u32, i32, i32, i32, i32);
    F_TOAdpValueFontLClutRightRGBA => to_adp_value_font_lclut_right_rgba_entry(u32, i32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TOAdpValueFontLClutRight => to_adp_value_font_lclut_right(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMesValueRGBA => to_add_pkt_mes_value_rgba_entry(u32, i32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMesValue => to_add_pkt_mes_value(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMesValueTypeRGBA => to_add_pkt_mes_value_type_rgba_entry(u32, i32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMesValueType => to_add_pkt_mes_value_type(u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAdpValueFontLClutRightTypeRGBA => to_adp_value_font_lclut_right_type_rgba_entry(u32, i32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TOAdpValueFontLClutRightType => to_adp_value_font_lclut_right_type(u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontPlain => to_add_pkt_base_mes_font_plain(u32, u32, i32, i32) -> u32;
    F_TOAddPktBaseMesFont => to_add_pkt_base_mes_font(u32, u32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontAlpha => to_add_pkt_base_mes_font_alpha(u32, u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontRGBA => to_add_pkt_base_mes_font_rgba_entry(u32, u32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontL => to_add_pkt_base_mes_font_l(u32, i32, u32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontLClut => to_add_pkt_base_mes_font_lclut(u32, i32, u32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontLClutAlpha => to_add_pkt_base_mes_font_lclut_alpha(u32, i32, u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontLClutRGBA => to_add_pkt_base_mes_font_lclut_rgba_entry(u32, i32, u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontLClutRGBA_copy => to_add_pkt_base_mes_font_lclut_rgba_copy_entry(u32, i32, u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktBaseMesFontLClutTypeRGBA => to_add_pkt_base_mes_font_lclut_type_rgba_entry(u32, i32, u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMesFont1612Grey => to_add_pkt_mes_font_1612_grey(u32, u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMesFont1612 => to_add_pkt_mes_font_1612_entry(u32, u32, i32, i32, i32, i32, i32, i32) -> u32;
}
