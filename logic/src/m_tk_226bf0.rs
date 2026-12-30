//! Menu drawing and text helpers of the Tk menus: command list records, plates and windows, sequence lookups, scissor, item requirement windows.
use crate::prelude::*;

/// CmdRec: one 16-byte record of the draw command list.
mod cmd {
    pub const W0: u32 = 0x0;
    pub const B2: u32 = 0x2;
    pub const B3: u32 = 0x3;
    pub const W4: u32 = 0x4;
    pub const W8: u32 = 0x8;
    pub const WC: u32 = 0xc;
}

/// FlagRec: plate rectangle (s16 x4) and two colours, 0x18 bytes.
mod flag {
    pub const RECT: u32 = 0x0;
    pub const X08: u32 = 0x8;
    pub const X0C: u32 = 0xc;
    pub const X10: u32 = 0x10;
    pub const X14: u32 = 0x14;
    pub const SIZE: u32 = 0x18;
}

/// PlayerCommandData, BattleItemData, BattleAutoAbility: name and help texts at these offsets.
mod entry {
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
}

/// BattleTextOffset: 4 bytes, the text offset is its first field.
mod text_offset {
    pub const OFFSET: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
}

pub fn tk_mn2_draw_value_lr(c: &mut Ctx, a: i32, b: i32, v: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let cur = call::<u32>(c, F_TOAdpValueFontLClutRight, &[p.wrapping_add(16).into(), v.into(), a.into(), b.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_value_mr(c: &mut Ctx, a: i32, b: i32, v: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let cur = call::<u32>(c, F_TOAdpValueFontMClutRight, &[p.wrapping_add(16).into(), v.into(), a.into(), b.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_value_sr(c: &mut Ctx, a: i32, b: i32, v: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let cur = call::<u32>(c, F_TOAdpValueFont3d80, &[p.wrapping_add(16).into(), v.into(), a.into(), b.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_shape_by_kind(c: &mut Ctx, a: i32, b: i32, v: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let cur = call::<u32>(c, F_TOAdpShapeByKind, &[p.wrapping_add(16).into(), a.into(), b.into(), v.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_shape_xy(c: &mut Ctx, a: i32, b: i32, v: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let cur = call::<u32>(c, F_TOAddPktShapeXY, &[p.wrapping_add(16).into(), v.into(), a.into(), b.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_common_plate_l(c: &mut Ctx, a: u32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let x10 = c.int(a + flag::X10);
    let x14 = c.int(a + flag::X14);
    let r0 = c.i16(a + flag::RECT);
    let r1 = c.i16(a + flag::RECT + 2);
    let r2 = c.i16(a + flag::RECT + 4);
    let x08 = c.int(a + flag::X08);
    let x0c = c.int(a + flag::X0C);
    let cur = call::<u32>(c, F_TOAdpShapePair, &[p.wrapping_add(16).into(), x10.into(), x14.into(), r0.into(), r1.into(), r2.into(), x08.into(), x0c.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_common_plate_r(c: &mut Ctx, a: u32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let x10 = c.int(a + flag::X10);
    let x14 = c.int(a + flag::X14);
    let r0 = c.i16(a + flag::RECT);
    let r1 = c.i16(a + flag::RECT + 2);
    let r2 = c.i16(a + flag::RECT + 4);
    let x08 = c.int(a + flag::X08);
    let x0c = c.int(a + flag::X0C);
    let cur = call::<u32>(c, F_TOAdpShapeLeftRight, &[p.wrapping_add(16).into(), x10.into(), x14.into(), r0.into(), r1.into(), r2.into(), x08.into(), x0c.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_rect_plate(c: &mut Ctx, r: u32) {
    let r0 = c.i16(r + flag::RECT);
    let r1 = c.i16(r + flag::RECT + 2);
    let r2 = c.i16(r + flag::RECT + 4);
    let r3 = c.i16(r + flag::RECT + 6);
    let x08 = c.int(r + flag::X08);
    let x0c = c.int(r + flag::X0C);
    call::<()>(c, F_TkMn2DrawRect, &[r0.into(), r1.into(), r2.into(), r3.into(), x08.into(), x0c.into()]);
}

pub fn tk_mn2_draw_common_window(c: &mut Ctx, a: u32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let r0 = c.i16(a + flag::RECT);
    let r1 = c.i16(a + flag::RECT + 2);
    let r2 = c.i16(a + flag::RECT + 4);
    let r3 = c.i16(a + flag::RECT + 6);
    let x08 = c.int(a + flag::X08);
    let x0c = c.int(a + flag::X0C);
    let cur = call::<u32>(c, F_TOAdpWindowFrame, &[p.wrapping_add(16).into(), r0.into(), r1.into(), r2.into(), r3.into(), x08.into(), x0c.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_weapon_name(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
    let cur = call::<u32>(c, F_TOAdpMenuIconWeaponName, &[p.wrapping_add(16).into(), cc.into(), a.into(), b.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, cur);
    let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + cmd::B3, 0x10);
    c.set_u8(p + cmd::B2, 0);
    c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
    c.set_word(p + cmd::W4, 0);
    c.set_word(p + cmd::W8, 0);
    c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
}

pub fn tk_mn2_draw_hand_cursor(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    let frame = call::<i32>(c, F_TkMenuGetFrameCount, &[]);
    if (frame & 2) == 0 || cc == 0 {
        let p = c.word(g_TkMn2DrawCursor);
        c.set_word(g_TkMn2DrawCursor, p.wrapping_add(16));
        let cur = call::<u32>(c, F_TOAdpShapeCursorId45Id9, &[p.wrapping_add(16).into(), 0i32.into(), a.into(), b.into()]);
        c.set_word(g_TkMn2DrawCursor, cur);
        let n = cur.wrapping_sub(p).wrapping_add(15) >> 4;
        c.set_u8(p + cmd::B3, 0x10);
        c.set_u8(p + cmd::B2, 0);
        c.set_u16(p + cmd::W0, n.wrapping_sub(1) as u16);
        c.set_word(p + cmd::W4, 0);
        c.set_word(p + cmd::W8, 0);
        c.set_word(p + cmd::WC, 0x5000_0000 | n.wrapping_sub(1));
    }
}

pub fn tk_mn2_draw_status_plate(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, id: i32, e: i32, k: i32) {
    let s = call::<u32>(c, F_MsGetSavePlayerPtr, &[id.into()]);
    tk_mn2_draw_shape_by_kind(c, x, y, 0x10);
    tk_mn2_draw_shape_xy(c, x.wrapping_add(w).wrapping_add(0x58), y.wrapping_add(h), 0x10A);
    let text = call::<u32>(c, F_TOMenuGetStatusMes, &[e.into()]);
    call::<()>(c, F_TkMn2DrawMesL, &[x.wrapping_add(0x1D).into(), y.wrapping_add(1).into(), text.into(), 0i32.into()]);
    let v = c.u8(s.wrapping_add(k as u32));
    tk_mn2_draw_value_mr(c, x.wrapping_add(0xD3), y.wrapping_add(6), v as i32, 0);
}

pub fn tk_mn2_get_common_plate(c: &mut Ctx, o: u32, a1: u32, a2: u32, a3: u32, t0: i32, t1: i32) {
    tk_mn2_seq_get_rect(c, a1, o + flag::RECT);
    let x08 = tk_mn2_seq_get_color(c, a2);
    c.set_int(o + flag::X08, x08);
    let x0c = tk_mn2_seq_get_color(c, a3);
    c.set_int(o + flag::X0C, x0c);
    c.set_int(o + flag::X10, t0);
    c.set_int(o + flag::X14, t1);
}

pub fn tk_mn2_get_common_plate_custom(c: &mut Ctx, a0: i32, o: u32, a2: u32, a3: u32, t0: u32, t1: i32, t2: i32) {
    tk_mn2_seq_get_rect_custom(c, a0, a2, o + flag::RECT);
    let x08 = tk_mn2_seq_get_color_custom(c, a0, a3);
    c.set_int(o + flag::X08, x08);
    let x0c = tk_mn2_seq_get_color_custom(c, a0, t0);
    c.set_int(o + flag::X0C, x0c);
    c.set_int(o + flag::X10, t1);
    c.set_int(o + flag::X14, t2);
}

pub fn tk_mn2_seq_get_rect(c: &mut Ctx, name: u32, rect: u32) {
    call::<()>(c, F_TOSeqGetRect, &[1i32.into(), name.into(), rect.into(), rect.wrapping_add(2).into(), rect.wrapping_add(4).into(), rect.wrapping_add(6).into()]);
}

pub fn tk_mn2_seq_get_rect_custom(c: &mut Ctx, a0: i32, a1: u32, rect: u32) {
    call::<()>(c, F_TOSeqGetRect, &[a0.into(), a1.into(), rect.into(), rect.wrapping_add(2).into(), rect.wrapping_add(4).into(), rect.wrapping_add(6).into()]);
}

pub fn tk_mn2_seq_get_color(c: &mut Ctx, id: u32) -> i32 {
    with_stack(c, 4, |c, v| {
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), id.into(), v.into()]);
        c.int(v)
    })
}

pub fn tk_mn2_seq_get_color_custom(c: &mut Ctx, a0: i32, id: u32) -> i32 {
    with_stack(c, 4, |c, v| {
        call::<()>(c, F_TOSeqGetColor, &[a0.into(), id.into(), v.into()]);
        c.int(v)
    })
}

pub fn tk_mn2_seq_get_num(c: &mut Ctx, id: u32) -> i32 {
    with_stack(c, 2, |c, v| {
        call::<()>(c, F_TOSeqGetNum, &[1i32.into(), id.into(), v.into()]);
        c.i16(v) as i32
    })
}

pub fn tk_mn2_seq_get_num_custom(c: &mut Ctx, a0: i32, id: u32) -> i16 {
    with_stack(c, 2, |c, v| {
        call::<()>(c, F_TOSeqGetNum, &[a0.into(), id.into(), v.into()]);
        c.i16(v)
    })
}

pub fn tk_mn2_seq_get_pos(c: &mut Ctx, name: u32, out: u32) {
    call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), name.into(), out.into(), out.wrapping_add(2).into()]);
}

pub fn tk_mn2_seq_get_pos_custom(c: &mut Ctx, a0: i32, a1: u32, out: u32) {
    call::<()>(c, F_TOSeqGetPoint, &[a0.into(), a1.into(), out.into(), out.wrapping_add(2).into()]);
}

pub fn tk_mn2_seq_start_scene(c: &mut Ctx, name: u32) {
    call::<i32>(c, F_TOSeqStartScene, &[1i32.into(), name.into()]);
}

pub fn tk_mn2_seq_stop_scene(c: &mut Ctx, name: u32) {
    call::<i32>(c, F_TOSeqStopScene, &[1i32.into(), name.into()]);
}

pub fn tk_mn2_draw_scissor_wipe_y(c: &mut Ctx, y: i32, h: i32, mode: i32, ratio: i32) {
    let (y1, h1) = match mode {
        1 => {
            let dy = h.wrapping_mul(if ratio < 0 { ratio.wrapping_neg() } else { ratio }).wrapping_div(4096);
            let y1 = if ratio >= 0 { y.wrapping_add(h.wrapping_sub(dy)) } else { y };
            let h1 = dy.wrapping_sub(2);
            (y1, if h1 < 0 { 0 } else { h1 })
        }
        2 => {
            let dy = h.wrapping_mul(if ratio < 0 { ratio.wrapping_neg() } else { ratio }).wrapping_div(4096);
            let y1 = if ratio >= 0 { y } else { y.wrapping_add(dy).wrapping_add(2) };
            let h1 = h.wrapping_sub(dy);
            (y1, if h1 < 0 { 0 } else { h1 })
        }
        _ => (y, h),
    };
    call::<()>(c, F_TkMn2DrawScissorRect, &[0i32.into(), y1.into(), 0x200i32.into(), h1.wrapping_sub(1).into()]);
}

pub fn tk_mn2_dump_plate(c: &mut Ctx, a: u32) {
    let r0 = c.i16(a + flag::RECT);
    call::<i32>(c, F_printf, &[g_TkMn2DumpPlateXFmt.into(), r0.into()]);
    let r1 = c.i16(a + flag::RECT + 2);
    call::<i32>(c, F_printf, &[g_TkMn2DumpPlateYFmt.into(), r1.into()]);
    let r2 = c.i16(a + flag::RECT + 4);
    call::<i32>(c, F_printf, &[g_TkMn2DumpPlateWFmt.into(), r2.into()]);
    let r3 = c.i16(a + flag::RECT + 6);
    call::<i32>(c, F_printf, &[g_TkMn2DumpPlateHFmt.into(), r3.into()]);
    let x08 = c.int(a + flag::X08);
    call::<i32>(c, F_printf, &[g_TkMn2DumpPlateC0Fmt.into(), x08.into()]);
    let x0c = c.int(a + flag::X0C);
    call::<i32>(c, F_printf, &[g_TkMn2DumpPlateC1Fmt.into(), x0c.into()]);
}

pub fn tk_mn2_get_command_name(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_slot| {
        let sel = (call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0) as u32;
        let t = call::<u32>(c, F_MsGetRomPlyCommand, &[id.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        let off = c.u16(t + entry::NAME + sel * text_offset::SIZE + text_offset::OFFSET);
        pos.wrapping_add(off as u32)
    })
}

pub fn tk_mn2_get_command_help(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_slot| {
        let sel = (call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0) as u32;
        let t = call::<u32>(c, F_MsGetRomPlyCommand, &[id.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        let off = c.u16(t + entry::HELP + sel * text_offset::SIZE + text_offset::OFFSET);
        pos.wrapping_add(off as u32)
    })
}

pub fn tk_mn2_get_item_help(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_slot| {
        let mut sel = call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]);
        let t = call::<u32>(c, F_MsGetRomItem, &[id.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        if sel != 0 {
            sel = 1;
        }
        let off = c.u16(t + entry::HELP + (sel as u32) * text_offset::SIZE + text_offset::OFFSET);
        pos.wrapping_add(off as u32)
    })
}

pub fn tk_mn2_get_ability_help(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_slot| {
        let sel = (call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0) as u32;
        let t = call::<u32>(c, F_MsGetRomAbility, &[id.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        let off = c.u16(t + entry::HELP + sel * text_offset::SIZE + text_offset::OFFSET);
        pos.wrapping_add(off as u32)
    })
}

pub fn tk_mn2_get_ability_mes(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_slot| {
        let sel = (call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0) as u32;
        let t = call::<u32>(c, F_MsGetRomAbility, &[id.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        let off = c.u16(t + entry::NAME + sel * text_offset::SIZE + text_offset::OFFSET);
        pos.wrapping_add(off as u32)
    })
}

pub fn tk_mn2_arms_mes(c: &mut Ctx, a0: i32) -> u32 {
    let hiragana = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[5i32.into(), a0.into(), hiragana.into()])
}

#[allow(unused_variables)]
pub fn tk_mn2_item_require_window(c: &mut Ctx, x: i32, y: i32, id: i32, cost: i32, unused: i32) {
    with_stack(c, flag::SIZE, |c, plate| {
        for k in 0..flag::SIZE / 4 {
            let v = c.word(g_TkMn2SummonItemPlate + k * 4);
            c.set_word(plate + k * 4, v);
        }
        c.set_u16(plate + flag::RECT, x as u16);
        c.set_u16(plate + flag::RECT + 2, y as u16);
        tk_mn2_draw_common_window(c, plate);
        let cell0 = c.i16(g_TkMn2SummonReqCellOfs) as i32;
        let cell1 = c.i16(g_TkMn2SummonReqCellOfs + 2) as i32;
        let px = x.wrapping_add(cell0);
        let py = y.wrapping_add(cell1);
        tk_mn2_draw_shape_by_kind(c, px, py, 8);
        let wi0 = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
        let wi1 = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
        tk_mn2_draw_shape_xy(c, px.wrapping_add(wi0).wrapping_add(0x58), py.wrapping_add(wi1), 0xD7);
        let ri0 = c.i16(g_TkMn2SummonReqIconOfs) as i32;
        let ri1 = c.i16(g_TkMn2SummonReqIconOfs + 2) as i32;
        tk_mn2_draw_shape_xy(c, x.wrapping_add(ri0).wrapping_add(0x10), y.wrapping_add(ri1), 0xFF);
        let cell0 = c.i16(g_TkMn2SummonReqCellOfs) as i32;
        let cell1 = c.i16(g_TkMn2SummonReqCellOfs + 2) as i32;
        let px = x.wrapping_add(cell0);
        let py = y.wrapping_add(cell1);
        if id >= 0 {
            let mut val = call::<i32>(c, F_MsGetSaveItemNum, &[id.into()]);
            let lack: i32 = if val < cost { 1 } else { 0 };
            call::<()>(c, F_TkMn2DrawMenuItem, &[id.into(), px.into(), py.into(), lack.into()]);
            let x2 = x.wrapping_add(c.i16(g_TkMn2SummonReqIconOfs) as i32);
            let py = y.wrapping_add(c.i16(g_TkMn2SummonReqIconOfs + 2) as i32);
            let px = x2.wrapping_add(0x10);
            let vx = c.i16(g_TkMn2SummonReqValueOfs) as i32;
            let vy = c.i16(g_TkMn2SummonReqValueOfs + 2) as i32;
            tk_mn2_draw_value_mr(c, x2.wrapping_add(vx), py.wrapping_add(vy), val, lack);
            val = val.wrapping_sub(cost);
            let rx = c.i16(g_TkMn2SummonReqRemainValueOfs) as i32;
            let ry = c.i16(g_TkMn2SummonReqRemainValueOfs + 2) as i32;
            let x3 = px.wrapping_add(rx).wrapping_sub(0x10);
            let y3 = py.wrapping_add(ry);
            if lack == 1 {
                let text = call::<u32>(c, F_TkMenuMainMes, &[0x15i32.into()]);
                call::<()>(c, F_TkMn2DrawMesMR, &[x3.into(), y3.into(), text.into(), 1i32.into()]);
            } else {
                tk_mn2_draw_value_mr(c, x3, y3, val, lack);
            }
        }
    })
}

pub fn tk_mn2_item_require_window2(c: &mut Ctx, x: i32, y: i32, id: i32, cost: i32) {
    with_stack(c, flag::SIZE, |c, plate| {
        for k in 0..flag::SIZE / 4 {
            let v = c.word(g_TkMn2KaizouItemPlate + k * 4);
            c.set_word(plate + k * 4, v);
        }
        c.set_u16(plate + flag::RECT, x as u16);
        c.set_u16(plate + flag::RECT + 2, y as u16);
        tk_mn2_draw_common_window(c, plate);
        let fr0 = c.i16(g_TkMn2KaizouReqFrameOfs) as i32;
        let fr1 = c.i16(g_TkMn2KaizouReqFrameOfs + 2) as i32;
        let lx = c.i16(plate + flag::RECT) as i32;
        let ly = c.i16(plate + flag::RECT + 2) as i32;
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[lx.wrapping_sub(fr0).into(), ly.wrapping_sub(fr1).into(), 8i32.into()]);
        let mp0 = c.i16(g_TkMn2KaizouReqMojiPlate4Rect) as i32;
        let mp1 = c.i16(g_TkMn2KaizouReqMojiPlate4Rect + 2) as i32;
        let gx = c.i16(g_TkMn2KaizouItemPlate + flag::RECT) as i32;
        let gy = c.i16(g_TkMn2KaizouItemPlate + flag::RECT + 2) as i32;
        let lx = c.i16(plate + flag::RECT) as i32;
        let ly = c.i16(plate + flag::RECT + 2) as i32;
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[lx.wrapping_add(mp0).wrapping_sub(gx).into(), ly.wrapping_add(mp1).wrapping_sub(gy).into(), 9i32.into()]);
        let it0 = c.i16(g_TkMn2KaizouReqItemOfs) as i32;
        let it1 = c.i16(g_TkMn2KaizouReqItemOfs + 2) as i32;
        let mut px = x.wrapping_add(it0);
        let mut py = y.wrapping_add(it1);
        let wi0 = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
        let wi1 = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
        tk_mn2_draw_shape_xy(c, px.wrapping_add(wi0).wrapping_add(0x58), py.wrapping_add(wi1), 0x10B);
        let gx = c.i16(g_TkMn2KaizouItemPlate + flag::RECT) as i32;
        let ox = gx.wrapping_sub(0x10);
        let ri0 = c.i16(g_TkMn2KaizouReqIconOfs) as i32;
        let ri1 = c.i16(g_TkMn2KaizouReqIconOfs + 2) as i32;
        let gy = c.i16(g_TkMn2KaizouItemPlate + flag::RECT + 2) as i32;
        px = x.wrapping_add(ri0).wrapping_sub(ox);
        py = y.wrapping_add(ri1).wrapping_sub(gy);
        tk_mn2_draw_shape_xy(c, px, py, 0xFF);
        if id >= 0 {
            let mut val = call::<i32>(c, F_MsGetSaveItemNum, &[id.into()]);
            let mut lack: i32 = 0;
            let x = x.wrapping_add(c.i16(g_TkMn2KaizouReqItemOfs) as i32);
            let y = y.wrapping_add(c.i16(g_TkMn2KaizouReqItemOfs + 2) as i32);
            tk_mn2_draw_value_mr(c, x.wrapping_add(0xD3), y.wrapping_add(6), cost, 0);
            if val < cost {
                lack = 1;
            }
            call::<()>(c, F_TkMn2DrawMenuItem, &[id.into(), x.into(), y.into(), 0i32.into()]);
            let vx = c.i16(g_TkMn2KaizouReqValueOfs) as i32;
            let vy = c.i16(g_TkMn2KaizouReqValueOfs + 2) as i32;
            tk_mn2_draw_value_mr(c, px.wrapping_add(vx).wrapping_sub(0x10), py.wrapping_add(vy), val, 0);
            val = val.wrapping_sub(cost);
            let rx = c.i16(g_TkMn2KaizouReqRemainValueOfs) as i32;
            let ry = c.i16(g_TkMn2KaizouReqRemainValueOfs + 2) as i32;
            let x = px.wrapping_add(rx).wrapping_sub(0x10);
            let y = py.wrapping_add(ry);
            if lack == 1 {
                let text = call::<u32>(c, F_TkMenuMainMes, &[0x15i32.into()]);
                call::<()>(c, F_TkMn2DrawMesMR, &[x.into(), y.into(), text.into(), 0i32.into()]);
            } else {
                tk_mn2_draw_value_mr(c, x, y, val, 0);
            }
        }
    })
}

game! {
    F_TkMn2DrawValueLR => tk_mn2_draw_value_lr(i32, i32, i32, i32);
    F_TkMn2DrawValueMR => tk_mn2_draw_value_mr(i32, i32, i32, i32);
    F_TkMn2DrawValueSR => tk_mn2_draw_value_sr(i32, i32, i32, i32);
    F_TkMn2DrawShapeByKind => tk_mn2_draw_shape_by_kind(i32, i32, i32);
    F_TkMn2DrawShapeXY => tk_mn2_draw_shape_xy(i32, i32, i32);
    F_TkMn2DrawCommonPlateL => tk_mn2_draw_common_plate_l(u32);
    F_TkMn2DrawCommonPlateR => tk_mn2_draw_common_plate_r(u32);
    F_TkMn2DrawRectPlate => tk_mn2_draw_rect_plate(u32);
    F_TkMn2DrawCommonWindow => tk_mn2_draw_common_window(u32);
    F_TkMn2DrawWeaponName => tk_mn2_draw_weapon_name(i32, i32, i32, i32);
    F_TkMn2DrawHandCursor => tk_mn2_draw_hand_cursor(i32, i32, i32);
    F_TkMn2DrawStatusPlate => tk_mn2_draw_status_plate(i32, i32, i32, i32, i32, i32, i32);
    F_TkMn2GetCommonPlate => tk_mn2_get_common_plate(u32, u32, u32, u32, i32, i32);
    F_TkMn2GetCommonPlateCustom => tk_mn2_get_common_plate_custom(i32, u32, u32, u32, u32, i32, i32);
    F_TkMn2SeqGetRect => tk_mn2_seq_get_rect(u32, u32);
    F_TkMn2SeqGetRectCustom => tk_mn2_seq_get_rect_custom(i32, u32, u32);
    F_TkMn2SeqGetColor => tk_mn2_seq_get_color(u32) -> i32;
    F_TkMn2SeqGetColorCustom => tk_mn2_seq_get_color_custom(i32, u32) -> i32;
    F_TkMn2SeqGetNum => tk_mn2_seq_get_num(u32) -> i32;
    F_TkMn2SeqGetNumCustom => tk_mn2_seq_get_num_custom(i32, u32) -> i16;
    F_TkMn2SeqGetPos => tk_mn2_seq_get_pos(u32, u32);
    F_TkMn2SeqGetPosCustom => tk_mn2_seq_get_pos_custom(i32, u32, u32);
    F_TkMn2SeqStartScene => tk_mn2_seq_start_scene(u32);
    F_TkMn2SeqStopScene => tk_mn2_seq_stop_scene(u32);
    F_TkMn2DrawScissorWipeY => tk_mn2_draw_scissor_wipe_y(i32, i32, i32, i32);
    F_TkMn2DumpPlate => tk_mn2_dump_plate(u32);
    F_TkMn2GetCommandName => tk_mn2_get_command_name(i32) -> u32;
    F_TkMn2GetCommandHelp => tk_mn2_get_command_help(i32) -> u32;
    F_TkMn2GetItemHelp => tk_mn2_get_item_help(i32) -> u32;
    F_TkMn2GetAbilityHelp => tk_mn2_get_ability_help(i32) -> u32;
    F_TkMn2GetAbilityMes => tk_mn2_get_ability_mes(i32) -> u32;
    F_TkMn2ArmsMes => tk_mn2_arms_mes(i32) -> u32;
    F_TkMn2ItemRequireWindow => tk_mn2_item_require_window(i32, i32, i32, i32, i32);
    F_TkMn2ItemRequireWindow2 => tk_mn2_item_require_window2(i32, i32, i32, i32);
}
