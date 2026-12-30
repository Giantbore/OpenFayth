//! Text drawing for the menus: plain text, macro messages with their expansions, and the names of items, commands, abilities and weapons.
use crate::prelude::*;

mod text_item {
    pub const COL: u32 = 0x0;
    pub const BOX_X0: u32 = 0x4;
    pub const BOX_Y0: u32 = 0x6;
    pub const F12: u32 = 0x12;
    pub const F13: u32 = 0x13;
}

mod battle_item {
    pub const ACTION: u32 = 0x0;
}

mod battle_action {
    pub const NAME: u32 = 0x0;
}

mod battle_auto_ability {
    pub const NAME: u32 = 0x0;
}

mod battle_text_offset {
    pub const OFFSET: u32 = 0x0;
}

/// `name.parts[0].offset`, where `name` is the address of the union BattleTextPair.
fn part0_offset(c: &Ctx, name: u32) -> u32 {
    c.u16(name + battle_text_offset::OFFSET) as u32
}

pub fn to_draw_plain_text_default(c: &mut Ctx, name: u32, x: i32, y: i32) {
    to_draw_plain_text(c, name, x, y, 0, 0x80);
}

pub fn to_draw_plain_text_style(c: &mut Ctx, text: u32, x: i32, y: i32, d: u8) {
    to_draw_plain_text(c, text, x, y, d, 0x80);
}

pub fn to_draw_plain_text(c: &mut Ctx, text: u32, x: i32, y: i32, a3: u8, a4: u8) {
    let p = g_TOTextItem;
    let q = g_TOGlyphInfo;

    call::<u32>(c, F_memset, &[q.into(), 0i32.into(), 0x20i32.into()]);
    call::<u32>(c, F_memset, &[p.into(), 0i32.into(), 0x14i32.into()]);
    c.set_u16(p + text_item::BOX_X0, x as u16);
    c.set_u16(p + text_item::BOX_Y0, y as u16);
    c.set_u8(p + text_item::COL, 0x80);
    c.set_u8(p + text_item::COL + 1, 0x80);
    c.set_u8(p + text_item::COL + 2, 0x80);
    c.set_u8(p + text_item::COL + 3, a4);
    c.set_u8(p + text_item::F12, 0);
    c.set_u8(p + text_item::F13, a3);

    let mut s = text;
    while c.u8(s) != 0 {
        s = call::<u32>(c, F_TOGetFontInfo, &[s.into(), q.into()]);
        call::<()>(c, F_TOMakePktFont1612, &[p.into(), q.into()]);
    }
}

pub fn to_get_line_feed_height(_c: &mut Ctx) -> i32 {
    20
}

pub fn to_std_get_item_name(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let e = call::<u32>(c, F_MsGetRomItem, &[id.into(), base_slot.into()]);
        let base = c.word(base_slot);
        base.wrapping_add(part0_offset(c, e + battle_item::ACTION + battle_action::NAME))
    })
}

pub fn to_std_get_weapon_name(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetSaveWeaponName, &[id.into()])
}

pub fn to_get_com_name(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let e = call::<u32>(c, F_MsGetComData, &[id.into(), base_slot.into()]);
        let base = c.word(base_slot);
        base.wrapping_add(part0_offset(c, e + battle_action::NAME))
    })
}

pub fn to_get_ability_name(c: &mut Ctx, a: i32) -> u32 {
    with_stack(c, 4, |c, pos_slot| {
        let t = call::<u32>(c, F_MsGetRomAbility, &[a.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        pos.wrapping_add(part0_offset(c, t + battle_auto_ability::NAME))
    })
}

pub fn to_draw_macro_message_text(c: &mut Ctx, a0: i32, s: u32, x: i32, y: i32, b13: i32) {
    let p = g_TOTextItem;
    let q = g_TOGlyphInfo;

    call::<u32>(c, F_memset, &[q.into(), 0i32.into(), 0x20i32.into()]);
    call::<u32>(c, F_memset, &[p.into(), 0i32.into(), 0x14i32.into()]);
    c.set_u16(p + text_item::BOX_X0, x as u16);
    c.set_u16(p + text_item::BOX_Y0, y as u16);
    c.set_u8(p + text_item::COL, 0x80);
    c.set_u8(p + text_item::COL + 1, 0x80);
    c.set_u8(p + text_item::COL + 2, 0x80);
    c.set_u8(p + text_item::COL + 3, 0x80);
    c.set_u8(p + text_item::F13, b13 as u8);
    c.set_u8(p + text_item::F12, 0);

    let mut s = s;
    while c.u8(s) != 0 {
        let ch = c.u8(s);
        let group = call::<i32>(c, F_TOGetGroup, &[ch.into()]);
        match group {
            4 => {
                call::<u32>(c, F_TOGetFontInfo, &[s.into(), q.into()]);
                call::<()>(c, F_TOMakePktFont1612, &[p.into(), q.into()]);
            }
            2 => {
                let s1 = c.u8(s + 1);
                if ch == 0x10 && s1.wrapping_sub(0x50) < 8 {
                    to_draw_macro_expansion(c, a0, s, p);
                } else if ch == 0x0B {
                    let x0 = c.i16(p + text_item::BOX_X0);
                    let y0 = c.i16(p + text_item::BOX_Y0);
                    call::<()>(c, F_TOMakePktButtonIconBox, &[s1.into(), x0.into(), y0.into()]);
                    // Read again, as the game does: the packet just built may overlap the text.
                    let id = c.u8(s + 1);
                    let w = to_get_button_icon_width(c, id as u32);
                    let x0 = c.i16(p + text_item::BOX_X0);
                    c.set_u16(p + text_item::BOX_X0, (x0 as i32).wrapping_add(w) as u16);
                }
            }
            3 => {
                to_draw_macro_expansion(c, a0, s, p);
            }
            _ => {}
        }
        s = call::<u32>(c, F_TOSkipCode, &[s.into()]);
    }
}

pub fn to_draw_macro_expansion(c: &mut Ctx, arg0: i32, arg1: u32, arg2: u32) {
    let q = g_TOGlyphInfo;

    call::<u32>(c, F_memset, &[q.into(), 0i32.into(), 0x20i32.into()]);
    let mut p = call::<u32>(c, F_TOGetChangeMacroAddress, &[arg0.into(), arg1.into()]);
    if p != 0 {
        while c.u8(p) != 0 {
            let ch = c.u8(p);
            if ch == 7 {
                let p1 = c.u8(p + 1);
                if ((p1 as u32 + 0x20) & 0xff) < 0x10 {
                    let x0 = c.i16(arg2 + text_item::BOX_X0);
                    c.set_u16(arg2 + text_item::BOX_X0, (x0 as i32).wrapping_add(p1 as i32 + 0xFF20) as u16);
                }
            } else {
                let group = call::<i32>(c, F_TOGetGroup, &[ch.into()]);
                if group == 3 {
                    to_draw_macro_expansion(c, arg0, p, arg2);
                    p = call::<u32>(c, F_TOSkipCode, &[p.into()]);
                    continue;
                }
                call::<u32>(c, F_TOGetFontInfo, &[p.into(), q.into()]);
                call::<()>(c, F_TOMakePktFont1612, &[arg2.into(), q.into()]);
            }
            p = call::<u32>(c, F_TOSkipCode, &[p.into()]);
        }
    }
}

pub fn to_get_button_icon_width(_c: &mut Ctx, id: u32) -> i32 {
    let mut r: i32 = 0;
    if id.wrapping_sub(0x40) <= 15 {
        r = 0x11;
    }
    if id.wrapping_sub(0x30) <= 3 {
        r = 0x12;
    }
    if id.wrapping_sub(0x34) <= 3 {
        r = 0x14;
    }
    if id.wrapping_sub(0x38) <= 1 {
        r = 0x2A;
    }
    if id == 0x60 {
        r = 0x37;
    }
    r + 2
}

game! {
    F_TODrawPlainTextDefault => to_draw_plain_text_default(u32, i32, i32);
    F_TODrawPlainTextStyle => to_draw_plain_text_style(u32, i32, i32, u8);
    F_TODrawPlainText => to_draw_plain_text(u32, i32, i32, u8, u8);
    F_TOGetLineFeedHeight => to_get_line_feed_height() -> i32;
    F_TOStdGetItemName => to_std_get_item_name(i32) -> u32;
    F_TOStdGetWeaponName => to_std_get_weapon_name(i32) -> u32;
    F_TOGetComName => to_get_com_name(i32) -> u32;
    F_TOGetAbilityName => to_get_ability_name(i32) -> u32;
    F_TODrawMacroMessageText => to_draw_macro_message_text(i32, u32, i32, i32, i32);
    F_TODrawMacroExpansion => to_draw_macro_expansion(i32, u32, u32);
    F_TOGetButtonIconWidth => to_get_button_icon_width(u32) -> i32;
}
