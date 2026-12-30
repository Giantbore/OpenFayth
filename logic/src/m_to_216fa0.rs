//! Battle and menu message windows, damage digits and the limit gauge (TO functions, 0x216fa0-0x2180a0).
use crate::prelude::*;

mod caption {
    pub const VISIBLE: u32 = 0x0;
    pub const FONT: u32 = 0x4;
    pub const TEXT: u32 = 0x8;
    pub const WIDTH: u32 = 0xc;
    pub const HEIGHT: u32 = 0xe;
    pub const SIZE: u32 = 0x10;
}

mod damage_glyph {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const W4: u32 = 0x4;
    pub const CODE: u32 = 0x8;
    pub const COLOR: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod text_item {
    pub const COL: u32 = 0x0;
    pub const X0: u32 = 0x4;
    pub const Y0: u32 = 0x6;
    pub const F13: u32 = 0x13;
    pub const SIZE: u32 = 0x14;
}

mod glyph_info {
    pub const SIZE: u32 = 0x20;
}

mod action {
    /// name.parts[0].offset (u16)
    pub const NAME_PART0_OFFSET: u32 = 0x0;
    pub const FLAGS: u32 = 0x1c;
}

pub fn to_btl_init_simple_help_mes(c: &mut Ctx, i: i32) {
    let e = g_TOBtlSimpleHelpMes.wrapping_add((i as u32).wrapping_mul(caption::SIZE));
    c.set_int(e + caption::VISIBLE, 0);
    c.set_int(e + caption::FONT, 7);
    c.set_word(e + caption::TEXT, 0);
    c.set_u16(e + caption::WIDTH, 0);
    c.set_u16(e + caption::HEIGHT, 0);
}

pub fn to_btl_ctrl_simple_help_mes_nop(_c: &mut Ctx, _a: i32) {}

pub fn to_btl_draw_simple_help_mes(c: &mut Ctx, i: i32) {
    let e = g_TOBtlSimpleHelpMes.wrapping_add((i as u32).wrapping_mul(caption::SIZE));
    if c.int(e + caption::VISIBLE) != 0 {
        let win_x = c.i16(g_TOHelpWinX) as i32;
        let win_y = c.i16(g_TOHelpWinY) as i32;
        let win_w = c.i16(g_TOHelpWinW) as i32;
        let win_c0 = c.word(g_TOHelpWinColor0);
        let win_c1 = c.word(g_TOHelpWinColor1);
        call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[0x45i32.into(), 0x46i32.into(), win_x.into(), win_y.into(), win_w.into(), win_c0.into(), win_c1.into()]);
        let plate_x = c.i16(g_TOHelpPlateX) as i32;
        let plate_y = c.i16(g_TOHelpPlateY) as i32;
        let plate_w = c.i16(g_TOHelpPlateW) as i32;
        call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[6i32.into(), 7i32.into(), plate_x.into(), plate_y.into(), plate_w.into(), 0x40000000u32.into(), 0x40000000u32.into()]);
        let shape_x = win_x.wrapping_add(0x50);
        call::<()>(c, F_TOMkpShapeXY, &[0x3Ei32.into(), shape_x.into(), win_y.into()]);
        let font = c.int(e + caption::FONT);
        let text = c.word(e + caption::TEXT);
        let width = c.i16(e + caption::WIDTH) as i32;
        let x = (0x200i32.wrapping_sub(width)) / 2;
        call::<()>(c, F_TOMkpBaseMesFontLClutTypeRGBA, &[font.into(), text.into(), x.into(), 0xCi32.into(), 0i32.into(), 1i32.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into()]);
    }
}

pub fn to_btl_open_simple_help_mes(c: &mut Ctx, i: i32, text: u32) -> i32 {
    to_btl_init_simple_help_mes(c, i);
    let e = g_TOBtlSimpleHelpMes.wrapping_add((i as u32).wrapping_mul(caption::SIZE));
    c.set_int(e + caption::VISIBLE, 1);
    c.set_int(e + caption::FONT, 7);
    c.set_word(e + caption::TEXT, text);
    let w = e + caption::WIDTH;
    let h = e + caption::HEIGHT;
    call::<u32>(c, F__TOGetMessageWH, &[7i32.into(), text.into(), w.into(), h.into(), 1i32.into(), 0i32.into()]);
    1
}

pub fn to_btl_hide_simple_help_mes(c: &mut Ctx, i: i32) {
    let e = g_TOBtlSimpleHelpMes.wrapping_add((i as u32).wrapping_mul(caption::SIZE));
    c.set_int(e + caption::VISIBLE, 0);
}

pub fn to_btl_close_simple_help_mes(c: &mut Ctx) {
    to_btl_hide_simple_help_mes(c, 0);
}

pub fn to_btl_open_sign_window(c: &mut Ctx, id: u16) -> i32 {
    with_stack(c, 4, |c, slot| {
        let t = call::<u32>(c, F_MsGetComData, &[id.into(), slot.into()]);
        let base = c.word(slot);
        if (c.word(t + action::FLAGS) >> 2) & 1 == 0 {
            return 0;
        }
        let text = base.wrapping_add(c.u16(t + action::NAME_PART0_OFFSET) as u32);
        to_btl_open_simple_help_mes(c, 1, text);
        1
    })
}

pub fn to_btl_close_sign_window(c: &mut Ctx) {
    to_btl_hide_simple_help_mes(c, 1);
}

pub fn to_btl_draw_std_chr_name_message_window(c: &mut Ctx, a: i32, b: i32) -> i32 {
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 0i32.into(), 0i32.into()]);
    let name = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 0i32.into(), name.into()]);
    let text = call::<u32>(c, F_MsGetRomBtlText, &[b.into(), 0i32.into()]);
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_btl_draw_get_limit_type_message_window(c: &mut Ctx, a: i32, b: i32) -> i32 {
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 0i32.into(), 0i32.into()]);
    let name = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 0i32.into(), name.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 1i32.into(), 0i32.into()]);
    let id = b.wrapping_add(0x1033);
    let limit = call::<u32>(c, F_MsMenuGetText, &[1i32.into(), id.into(), 0i32.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 1i32.into(), limit.into()]);
    let text = call::<u32>(c, F_MsGetRomBtlText, &[0x300Fi32.into(), 0i32.into()]);
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_btl_draw_get_item_message_window(c: &mut Ctx, a: i32, n: i32) -> i32 {
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 0i32.into(), 0x33i32.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 0i32.into(), a.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 1i32.into(), 1i32.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 1i32.into(), n.into()]);
    let mut text: u32 = 0;
    if n == -1 {
        text = call::<u32>(c, F_MsGetRomBtlText, &[0x3007i32.into(), 0i32.into()]);
    }
    if n == 0 {
        text = call::<u32>(c, F_MsGetRomBtlText, &[0x3008i32.into(), 0i32.into()]);
    }
    if n == 1 {
        text = call::<u32>(c, F_MsGetRomBtlText, &[0x3005i32.into(), 0i32.into()]);
    }
    if n >= 2 {
        text = call::<u32>(c, F_MsGetRomBtlText, &[0x3006i32.into(), 0i32.into()]);
    }
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_btl_draw_get_money_message_window(c: &mut Ctx, a: i32) -> i32 {
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 0i32.into(), 1i32.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 0i32.into(), a.into()]);
    let s = if a < 0 {
        call::<u32>(c, F_MsGetRomBtlText, &[0x301Ai32.into(), 0i32.into()])
    } else if a == 0 {
        call::<u32>(c, F_MsGetRomBtlText, &[0x3019i32.into(), 0i32.into()])
    } else {
        call::<u32>(c, F_MsGetRomBtlText, &[0x3018i32.into(), 0i32.into()])
    };
    to_btl_open_simple_help_mes(c, 0, s);
    7
}

pub fn to_btl_draw_first_strike_player_message_window(c: &mut Ctx) -> i32 {
    let text = call::<u32>(c, F_MsGetRomBtlText, &[0x3002i32.into(), 0i32.into()]);
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_btl_draw_first_strike_enemy_message_window(c: &mut Ctx) -> i32 {
    let text = call::<u32>(c, F_MsGetRomBtlText, &[0x3003i32.into(), 0i32.into()]);
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_btl_draw_capture_monster_message_window(c: &mut Ctx, a: i32, b: i32) -> i32 {
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 0i32.into(), 0i32.into()]);
    let name = call::<u32>(c, F_MsGetRamChrName, &[a.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 0i32.into(), name.into()]);
    let text = call::<u32>(c, F_MsGetRomBtlText, &[b.into(), 0i32.into()]);
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_btl_draw_learning_message_window(c: &mut Ctx, a: i32, b: i32) -> i32 {
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 0i32.into(), 0i32.into()]);
    let name = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 0i32.into(), name.into()]);
    let ofs = with_stack(c, 4, |c, slot| {
        let t = call::<u32>(c, F_MsGetComData, &[b.into(), slot.into()]);
        let base = c.word(slot);
        base.wrapping_add(c.u16(t + action::NAME_PART0_OFFSET) as u32)
    });
    call::<()>(c, F_TOBtlSetMacroCommandType, &[7i32.into(), 1i32.into(), 0i32.into()]);
    call::<()>(c, F_TOBtlSetMacroCommandValue, &[7i32.into(), 1i32.into(), ofs.into()]);
    let text = call::<u32>(c, F_MsGetRomBtlText, &[0x300Di32.into(), 0i32.into()]);
    to_btl_open_simple_help_mes(c, 0, text);
    7
}

pub fn to_draw_ames(c: &mut Ctx, w: i32, x: u32, px: i32, py: i32, align: i32) {
    call::<()>(c, F_TOInitMessageWindow, &[w.into()]);
    call::<()>(c, F_TOSetMessageWindowType, &[w.into(), 0i32.into(), 0i32.into()]);
    call::<i32>(c, F_TOSetMessageAuto, &[w.into(), x.into(), x.into()]);
    call::<()>(c, F_TOSetMessageWindowPosition, &[w.into(), align.into(), px.into(), py.into()]);
    call::<()>(c, F_TOSetMessageWindowPriority, &[w.into(), 4i32.into()]);
    call::<()>(c, F_TOSetMessageWindowFocus, &[w.into()]);
    call::<()>(c, F_TOOpenMessageWindow, &[w.into()]);
}

pub fn to_draw_ames_evjimaku(c: &mut Ctx, w: i32, x: u32) {
    call::<()>(c, F_TOInitMessageWindow, &[w.into()]);
    call::<()>(c, F_TOSetMessageWindowType, &[w.into(), 1i32.into(), 0x2002i32.into()]);
    call::<i32>(c, F_TOSetMessageAuto, &[w.into(), x.into(), x.into()]);
    call::<()>(c, F_TOSetMessageWindowPosition, &[w.into(), 4i32.into(), 0x100i32.into(), 0x1C0i32.into()]);
    call::<()>(c, F_TOSetMessageWindowPriority, &[w.into(), 4i32.into()]);
    call::<()>(c, F_TOSetMessageWindowFocus, &[w.into()]);
    call::<()>(c, F_TOOpenMessageWindow, &[w.into()]);
}

pub fn to_draw_ames_centermes(c: &mut Ctx, w: i32, x: u32) {
    call::<()>(c, F_TOInitMessageWindow, &[w.into()]);
    call::<()>(c, F_TOSetMessageWindowType, &[w.into(), 1i32.into(), 0x2402i32.into()]);
    call::<i32>(c, F_TOSetMessageAuto, &[w.into(), x.into(), x.into()]);
    call::<()>(c, F_TOSetMessageWindowPosition, &[w.into(), 4i32.into(), 0x100i32.into(), 0xE0i32.into()]);
    call::<()>(c, F_TOSetMessageWindowPriority, &[w.into(), 4i32.into()]);
    call::<()>(c, F_TOSetMessageWindowFocus, &[w.into()]);
    call::<()>(c, F_TOOpenMessageWindow, &[w.into()]);
}

pub fn to_draw_ames_evjimaku_albhed(c: &mut Ctx, w: i32, x: u32) {
    call::<()>(c, F_TOInitMessageWindow, &[w.into()]);
    call::<()>(c, F_TOSetMessageWindowType, &[w.into(), 1i32.into(), 0x6002i32.into()]);
    call::<i32>(c, F_TOSetMessageAuto, &[w.into(), x.into(), x.into()]);
    call::<()>(c, F_TOSetMessageWindowPosition, &[w.into(), 4i32.into(), 0x100i32.into(), 0x1C0i32.into()]);
    call::<()>(c, F_TOSetMessageWindowPriority, &[w.into(), 4i32.into()]);
    call::<()>(c, F_TOSetMessageWindowFocus, &[w.into()]);
    call::<()>(c, F_TOOpenMessageWindow, &[w.into()]);
}

pub fn to_draw_ames_area_xy(c: &mut Ctx, w: i32, a: u32, x: i32, y: i32) {
    call::<()>(c, F_TOInitMessageWindow, &[w.into()]);
    call::<()>(c, F_TOSetMessageWindowType, &[w.into(), 10i32.into(), 0x2000i32.into()]);
    call::<i32>(c, F_TOSetMessageAuto, &[w.into(), a.into(), a.into()]);
    call::<()>(c, F_TOSetMessageArea, &[w.into(), 0i32.into(), 12i32.into(), 0x200i32.into(), 12i32.into()]);
    call::<()>(c, F_TOSetMessageWindowPosition, &[w.into(), 4i32.into(), x.into(), y.into()]);
    call::<()>(c, F_TOSetMessageWindowPriority, &[w.into(), 4i32.into()]);
    call::<()>(c, F_TOSetMessageWindowFocus, &[w.into()]);
    call::<()>(c, F_TOOpenMessageWindow, &[w.into()]);
}

pub fn to_btl_draw_gradient_bar_two_part(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, col: i32) {
    with_stack(c, 0x20, |c, q| {
        // The palette is copied by value in C: read the colours it uses at entry.
        let row = |c: &mut Ctx, k: u32| -> (u8, u8, u8, u8) {
            let p = g_TOBtlBarPal.wrapping_add((col as u32).wrapping_mul(16)).wrapping_add(k * 4);
            (c.u8(p), c.u8(p.wrapping_add(1)), c.u8(p.wrapping_add(2)), c.u8(p.wrapping_add(3)))
        };
        let (r0r, r0g, r0b, r0a) = row(c, 0);
        let (r1r, r1g, r1b, r1a) = row(c, 1);
        let (r2r, r2g, r2b, r2a) = row(c, 2);

        call::<()>(c, F_TOSetPolyG4A_XYWH, &[q.into(), x.into(), y.into(), 0x3Ci32.into(), h.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 0u32.into(), r0r.into(), r0g.into(), r0b.into(), r0a.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 1u32.into(), r1r.into(), r1g.into(), r1b.into(), r1a.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 2u32.into(), r0r.into(), r0g.into(), r0b.into(), r0a.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 3u32.into(), r1r.into(), r1g.into(), r1b.into(), r1a.into()]);
        call::<()>(c, F_TODrawPolyG4A, &[q.into()]);

        let x2 = x.wrapping_add(0x3C);
        let mid = w.wrapping_sub(0x3C) as i16;
        call::<()>(c, F_TOSetPolyG4A_XYWH, &[q.into(), x2.into(), y.into(), mid.into(), h.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 0u32.into(), r1r.into(), r1g.into(), r1b.into(), r1a.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 1u32.into(), r2r.into(), r2g.into(), r2b.into(), r2a.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 2u32.into(), r1r.into(), r1g.into(), r1b.into(), r1a.into()]);
        call::<()>(c, F_TOSetPolyG4A_RGBA, &[q.into(), 3u32.into(), r2r.into(), r2g.into(), r2b.into(), r2a.into()]);
        call::<()>(c, F_TODrawPolyG4A, &[q.into()]);
    });
}

pub fn to_btl_set_damage_value(c: &mut Ctx, x: i16, y: i16, code: i32, c0: u8, c1: u8, c2: u8, c3: u8) -> i32 {
    let n = c.i16(g_TOBtlDamageGlyphCount) as i32;
    if n >= 0x3F {
        return -1;
    }
    let e = g_TOBtlDamageGlyphs.wrapping_add((n as u32).wrapping_mul(damage_glyph::SIZE));
    c.set_u8(e + damage_glyph::COLOR + 3, c3);
    c.set_u16(e + damage_glyph::X, x as u16);
    c.set_u16(e + damage_glyph::Y, y as u16);
    c.set_u8(e + damage_glyph::COLOR, c0);
    c.set_u8(e + damage_glyph::COLOR + 1, c1);
    c.set_u8(e + damage_glyph::COLOR + 2, c2);
    c.set_int(e + damage_glyph::CODE, code);
    let next = (n + 1) as i16;
    c.set_u16(g_TOBtlDamageGlyphCount, next as u16);
    next as i32
}

pub fn to_btl_set_damage_glyph(c: &mut Ctx, x: i16, y: i16, w4: i32, code: i32, c0: u8, c1: u8, c2: u8, c3: u8) -> i32 {
    let n = c.i16(g_TOBtlDamageGlyphCount) as i32;
    if n >= 0x3F {
        return -1;
    }
    let e = g_TOBtlDamageGlyphs.wrapping_add((n as u32).wrapping_mul(damage_glyph::SIZE));
    c.set_u8(e + damage_glyph::COLOR + 3, c3);
    c.set_u16(e + damage_glyph::X, x as u16);
    c.set_u16(e + damage_glyph::Y, y as u16);
    c.set_u8(e + damage_glyph::COLOR, c0);
    c.set_u8(e + damage_glyph::COLOR + 1, c1);
    c.set_u8(e + damage_glyph::COLOR + 2, c2);
    c.set_int(e + damage_glyph::CODE, code);
    c.set_int(e + damage_glyph::W4, w4);
    let next = (n + 1) as i16;
    c.set_u16(g_TOBtlDamageGlyphCount, next as u16);
    next as i32
}

pub fn to_btl_draw_damage_glyphs(c: &mut Ctx) {
    with_stack(c, 4, |c, text| {
        with_stack(c, glyph_info::SIZE, |c, glyph| {
            with_stack(c, text_item::SIZE, |c, item| {
                call::<u32>(c, F_memset, &[text.into(), 0i32.into(), 4i32.into()]);
                call::<i32>(c, F_TOMkpPlainDrawRegs, &[]);
                let mut i: i16 = 0;
                while (i as i32) < (c.i16(g_TOBtlDamageGlyphCount) as i32) {
                    let e = g_TOBtlDamageGlyphs.wrapping_add((i as i32 as u32).wrapping_mul(damage_glyph::SIZE));
                    c.set_u8(item + text_item::F13, 0);
                    let x = c.i16(e + damage_glyph::X);
                    let y = c.i16(e + damage_glyph::Y);
                    c.set_u16(item + text_item::X0, x as u16);
                    c.set_u16(item + text_item::Y0, y as u16);
                    for k in 0..4 {
                        let v = c.u8(e + damage_glyph::COLOR + k);
                        c.set_u8(item + text_item::COL + k, v);
                    }
                    let code = c.int(e + damage_glyph::CODE);
                    if (0..=9).contains(&code) {
                        c.set_u8(text, code.wrapping_add(0x30) as u8);
                    }
                    if (0x41..=0x5A).contains(&code) {
                        if code >= 0x47 {
                            c.set_u8(text, 0x23);
                            c.set_u8(text + 1, (code.wrapping_sub(0x47).wrapping_mul(2).wrapping_add(0x30)) as u8);
                            c.set_u8(text + 2, 0);
                        } else {
                            c.set_u8(text + 1, 0);
                            c.set_u8(text, (code.wrapping_sub(0x41).wrapping_mul(2).wrapping_sub(0xC)) as u8);
                        }
                    }
                    if (0x61..=0x7A).contains(&code) {
                        if code >= 0x67 {
                            c.set_u8(text + 2, 0);
                            c.set_u8(text, 0x23);
                            c.set_u8(text + 1, (code.wrapping_sub(0x67).wrapping_mul(2).wrapping_add(0x31)) as u8);
                        } else {
                            c.set_u8(text + 1, 0);
                            c.set_u8(text, (code.wrapping_sub(0x61).wrapping_mul(2).wrapping_sub(0xB)) as u8);
                        }
                    }
                    call::<u32>(c, F_TOFontGlyphSprite, &[text.into(), glyph.into()]);
                    call::<()>(c, F_TOGlyphAdvance, &[item.into(), glyph.into()]);
                    i = i.wrapping_add(1);
                }
                c.set_u16(g_TOBtlDamageGlyphCount, 0);
            });
        });
    });
}

pub fn to_btl_draw_limit_gauge(c: &mut Ctx, id: i32, x: i32, y: i32) {
    let r0: [i16; 4] = [
        x as i16,
        y as i16,
        c.i16(g_TOBtlGaugeFrameW),
        c.i16(g_TOBtlGaugeFrameH),
    ];
    let r1: [i16; 4] = [
        (c.i16(g_TOBtlGaugeFillOfsX) as i32).wrapping_add(x).wrapping_sub(1) as i16,
        (c.i16(g_TOBtlGaugeFillOfsY) as i32).wrapping_add(y) as i16,
        c.i16(g_TOBtlGaugeFillW),
        c.i16(g_TOBtlGaugeFillH),
    ];
    call::<()>(c, F_TOMakePktBoxXYWHRGBA, &[r0[0].into(), r0[1].into(), r0[2].into(), r0[3].into(), 0i32.into(), 0i32.into(), 0i32.into(), 0x80i32.into()]);
    let gmax = call::<i32>(c, F_MsGetChrLimitGaugeMax, &[id.into()]) as f64;
    let gcur = call::<i32>(c, F_MsGetChrLimitGauge, &[id.into()]) as f64;
    if gmax != 0.0 && gcur != 0.0 {
        if gcur >= gmax {
            call::<()>(c, F_TOMakePktBoxXYWHRGBA, &[r1[0].into(), r1[1].into(), r1[2].into(), r1[3].into(), 0xF7i32.into(), 0x79i32.into(), 0x2Ei32.into(), 0x80i32.into()]);
        } else {
            let w = r1[2] as i32;
            let ratio = gcur * (w as f64) / gmax;
            call::<()>(c, F_TODrawBoxXYWHC2FW, &[r1[0].into(), r1[1].into(), (ratio as i32).into(), r1[3].into(), 0x808AF8FFu32.into(), 0x801777E3u32.into(), w.into()]);
        }
    }
}

game! {
    F_TOBtlInitSimpleHelpMes => to_btl_init_simple_help_mes(i32);
    F_TOBtlCtrlSimpleHelpMesNop => to_btl_ctrl_simple_help_mes_nop(i32);
    F_TOBtlDrawSimpleHelpMes => to_btl_draw_simple_help_mes(i32);
    F_TOBtlOpenSimpleHelpMes => to_btl_open_simple_help_mes(i32, u32) -> i32;
    F_TOBtlHideSimpleHelpMes => to_btl_hide_simple_help_mes(i32);
    F_TOBtlCloseSimpleHelpMes => to_btl_close_simple_help_mes();
    F_TOBtlOpenSignWindow => to_btl_open_sign_window(u16) -> i32;
    F_TOBtlCloseSignWindow => to_btl_close_sign_window();
    F_TOBtlDrawStdChrNameMessageWindow => to_btl_draw_std_chr_name_message_window(i32, i32) -> i32;
    F_TOBtlDrawGetLimitTypeMessageWindow => to_btl_draw_get_limit_type_message_window(i32, i32) -> i32;
    F_TOBtlDrawGetItemMessageWindow => to_btl_draw_get_item_message_window(i32, i32) -> i32;
    F_TOBtlDrawGetMoneyMessageWindow => to_btl_draw_get_money_message_window(i32) -> i32;
    F_TOBtlDrawFirstStrikePlayerMessageWindow => to_btl_draw_first_strike_player_message_window() -> i32;
    F_TOBtlDrawFirstStrikeEnemyMessageWindow => to_btl_draw_first_strike_enemy_message_window() -> i32;
    F_TOBtlDrawCaptureMonsterMessageWindow => to_btl_draw_capture_monster_message_window(i32, i32) -> i32;
    F_TOBtlDrawLearningMessageWindow => to_btl_draw_learning_message_window(i32, i32) -> i32;
    F_TODrawAMES => to_draw_ames(i32, u32, i32, i32, i32);
    F_TODrawAMES_EVJIMAKU => to_draw_ames_evjimaku(i32, u32);
    F_TODrawAMES_CENTERMES => to_draw_ames_centermes(i32, u32);
    F_TODrawAMES_EVJIMAKU_ALBHED => to_draw_ames_evjimaku_albhed(i32, u32);
    F_TODrawAMES_AREA_XY => to_draw_ames_area_xy(i32, u32, i32, i32);
    F_TOBtlDrawGradientBarTwoPart => to_btl_draw_gradient_bar_two_part(i32, i32, i32, i32, i32);
    F_TOBtlSetDamageValue => to_btl_set_damage_value(i16, i16, i32, u8, u8, u8, u8) -> i32;
    F_TOBtlSetDamageGlyph => to_btl_set_damage_glyph(i16, i16, i32, i32, u8, u8, u8, u8) -> i32;
    F_TOBtlDrawDamageGlyphs => to_btl_draw_damage_glyphs();
    F_TOBtlDrawLimitGauge => to_btl_draw_limit_gauge(i32, i32, i32);
}
