//! Display-list builders of the battle and pause menus: cursor and window frames, bars, icons, button shapes and name icons.
use crate::prelude::*;

/// BattleActionData (also BattleItemData, whose `action` is at offset 0).
mod battle_action {
    pub const NAME: u32 = 0x0;
    pub const ICON: u32 = 0x14;
}
/// BattleAutoAbility.
mod battle_auto_ability {
    pub const NAME: u32 = 0x0;
    pub const ICON: u32 = 0x68;
}
/// KeyItemData.
mod key_item {
    pub const NAME: u32 = 0x0;
    pub const ICON: u32 = 0x12;
}
/// SaveEquipment.
mod save_equipment {
    pub const OWNER: u32 = 0x4;
    pub const KIND: u32 = 0x5;
    pub const EQUIPPED_BY: u32 = 0x6;
}

/// GIF_CUR()->ul64[0] = lo; GIF_CUR()->ul64[1] = hi; GIF_NEXT();
fn gif(c: &mut Ctx, lo: u64, hi: u64) {
    let p = c.word(g_TOPktCursor);
    c.set_long(p, lo);
    c.set_long(p + 8, hi);
    c.set_word(g_TOPktCursor, p + 16);
}

fn gs_set_scissor(x0: u64, x1: u64, y0: u64, y1: u64) -> u64 {
    x0 | (x1 << 16) | (y0 << 32) | (y1 << 48)
}

fn tog_alpha(c: &mut Ctx, a: i32, b: i32, d: i32, e: i32, fix: i32) {
    call::<()>(c, F_TOGsALPHA, &[a.into(), b.into(), d.into(), e.into(), fix.into()]);
}

fn tog_test(c: &mut Ctx, ate: i32, atst: i32, aref: i32, afail: i32, date: i32, datm: i32, zte: i32, ztst: i32) {
    call::<()>(c, F_TOGsTEST, &[ate.into(), atst.into(), aref.into(), afail.into(), date.into(), datm.into(), zte.into(), ztst.into()]);
}

fn tog_tex0(c: &mut Ctx, tbp0: i32, tbw: i32, psm: i32, tw: i32, th: i32, tcc: i32, tfx: i32, cbp: i32, cpsm: i32, csm: i32, csa: i32, cld: i32) {
    call::<()>(c, F_TOGsTEX0, &[
        tbp0.into(), tbw.into(), psm.into(), tw.into(), th.into(), tcc.into(), tfx.into(), cbp.into(),
        cpsm.into(), csm.into(), csa.into(), cld.into(),
    ]);
}

fn tog_texflush(c: &mut Ctx) {
    call::<()>(c, F_TOGsTEXFLUSH, &[]);
}

fn tog_words4(c: &mut Ctx, a: i32, b: i32, d: i32, e: i32) {
    call::<()>(c, F_TOGsWords4, &[a.into(), b.into(), d.into(), e.into()]);
}

fn tog_xy2(c: &mut Ctx, x: i32, y: i32) {
    call::<()>(c, F_TOGsXY2, &[x.into(), y.into()]);
}

fn tog_xyz2_offset(c: &mut Ctx, x: i32, y: i32) {
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
}

fn tog_xyz_offset(c: &mut Ctx, x: i32, y: i32, z: i32) {
    call::<()>(c, F_TOGsXYZOffset, &[x.into(), y.into(), z.into()]);
}

fn mkp_shape_xyc2(c: &mut Ctx, a: i32, b: i32, k: i32, d: i32, e: i32) {
    call::<()>(c, F_TOMkpShapeXYC2, &[a.into(), b.into(), k.into(), d.into(), e.into()]);
}

/// C macro RGBA32(r, g, b, a).
fn rgba32(r: u8, g: u8, b: u8, a: u8) -> i32 {
    (r as i32) | ((g as i32) << 8) | ((b as i32) << 16) | ((a as i32) << 24)
}

pub fn to_adp_cursor_flip_rgba(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32, d: u8, e: u8, f: u8, g: u8) -> u32 {
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x80AF400000008001, 0x43431EEE);
    tog_alpha(c, 0, 1, 0, 1, 0x80);
    gif(c, 0xF, 0x47);
    gif(c, 0x4005D40621313E00, 6);
    tog_words4(c, d as i32, e as i32, f as i32, g as i32);
    if k == 0 {
        tog_xy2(c, 0x40, 0);
        tog_xyz2_offset(c, a - 0x24, b);
        tog_xy2(c, 0x62, 0x12);
        tog_xyz2_offset(c, a - 2, b + 0x12);
    }
    if k == 1 {
        tog_xy2(c, 0x62, 0);
        tog_xyz2_offset(c, a, b);
        tog_xy2(c, 0x40, 0x12);
        tog_xyz2_offset(c, a + 0x22, b + 0x12);
    }
    c.word(g_TOPktCursor)
}

pub fn to_adp_cursor_flip(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32) -> u32 {
    to_adp_cursor_flip_rgba(c, list, a, b, k, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_adp_bar_caps(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32, d: u8, e: u8, f: u8, g: u8) -> u32 {
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x3000000000000001, 0xEEE);
    tog_alpha(c, 0, 1, 0, 1, 0x80);
    gif(c, 0xF, 0x47);
    gif(c, 0x4005D40621313E00, 6);
    gif(c, 0x50AF400000008003, 0x43431);
    tog_words4(c, d as i32, e as i32, f as i32, g as i32);
    tog_xy2(c, 0x67, 0);
    tog_xyz2_offset(c, a - 0xE, b - 3);
    tog_xy2(c, 0x75, 0x13);
    tog_xyz2_offset(c, a, b + 0x10);
    tog_words4(c, d as i32, e as i32, f as i32, g as i32);
    tog_xy2(c, 0x75, 0);
    tog_xyz2_offset(c, a, b - 3);
    tog_xy2(c, 0x78, 0x13);
    tog_xyz2_offset(c, a + k, b + 0x10);
    tog_words4(c, d as i32, e as i32, f as i32, g as i32);
    tog_xy2(c, 0x79, 0);
    tog_xyz2_offset(c, a + k, b - 3);
    tog_xy2(c, 0x85, 0x13);
    tog_xyz2_offset(c, a + k + 0xC, b + 0x10);
    c.word(g_TOPktCursor)
}

pub fn to_adp_bar_caps_default(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32) -> u32 {
    to_adp_bar_caps(c, list, a, b, k, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_adp_icon_sprite_triple(c: &mut Ctx, list: u32, x: i32, y: i32) -> u32 {
    let list = to_adp_icon_sprite(c, list, x, y, 8);
    let list = to_adp_icon_sprite(c, list, x - 0x14, y + 3, 3);
    to_adp_icon_sprite(c, list, x - 0x10, y + 4, 2)
}

pub fn to_adp_window1612_frame(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, h: i32) -> u32 {
    let w = w - 0x16;
    let h = h - 9;
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x1000000000000001, 0xE);
    gif(c, 0x4005D40621313E00, 6);
    gif(c, 0x50AB400000008009, 0x43431);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xD8, 0x28);
    tog_xyz2_offset(c, x, y);
    tog_xy2(c, 0xE3, 0x2C);
    tog_xyz2_offset(c, x + 0xB, y + 4);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xE3, 0x28);
    tog_xyz2_offset(c, x + 0xB, y);
    tog_xy2(c, 0xE6, 0x2C);
    tog_xyz2_offset(c, x + 0xB + w, y + 4);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xE7, 0x28);
    tog_xyz2_offset(c, x + 0xB + w, y);
    tog_xy2(c, 0xF2, 0x2C);
    tog_xyz2_offset(c, x + 0xB + w + 0xB, y + 4);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xD8, 0x2C);
    tog_xyz2_offset(c, x, y + 4);
    tog_xy2(c, 0xE3, 0x2F);
    tog_xyz2_offset(c, x + 0xB, y + 4 + h);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xE3, 0x2C);
    tog_xyz2_offset(c, x + 0xB, y + 4);
    tog_xy2(c, 0xE6, 0x2F);
    tog_xyz2_offset(c, x + 0xB + w, y + 4 + h);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xE7, 0x2C);
    tog_xyz2_offset(c, x + 0xB + w, y + 4);
    tog_xy2(c, 0xF2, 0x2F);
    tog_xyz2_offset(c, x + 0xB + w + 0xB, y + 4 + h);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xD8, 0x30);
    tog_xyz2_offset(c, x, y + 4 + h);
    tog_xy2(c, 0xE2, 0x35);
    tog_xyz2_offset(c, x + 0xB, y + 4 + h + 5);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xE3, 0x30);
    tog_xyz2_offset(c, x + 0xB, y + 4 + h);
    tog_xy2(c, 0xE6, 0x35);
    tog_xyz2_offset(c, x + 0xB + w, y + 4 + h + 5);

    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xE7, 0x30);
    tog_xyz2_offset(c, x + 0xB + w, y + 4 + h);
    tog_xy2(c, 0xF2, 0x35);
    tog_xyz2_offset(c, x + 0xB + w + 0xB, y + 4 + h + 5);

    c.word(g_TOPktCursor)
}

pub fn to_adp_three_part_bar_h14(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32) -> u32 {
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x00AF400000008001, 0x434314343143431E);
    gif(c, 0x4005D40621313E00, 6);
    let mut ww = w - 0xA;
    if ww < 0 {
        ww = 0;
    }
    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0x90, 0x28);
    tog_xyz2_offset(c, x, y);
    tog_xy2(c, 0x97, 0x36);
    tog_xyz2_offset(c, x + 7, y + 0xE);
    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0x97, 0x28);
    tog_xyz2_offset(c, x + 5, y);
    tog_xy2(c, 0xC9, 0x36);
    tog_xyz2_offset(c, x + 7 + ww, y + 0xE);
    tog_words4(c, 0x80, 0x80, 0x80, 0x80);
    tog_xy2(c, 0xCA, 0x28);
    tog_xyz2_offset(c, x + 5 + ww, y);
    tog_xy2(c, 0xD1, 0x36);
    tog_xyz2_offset(c, x + 7 + ww + 7, y + 0xE);
    c.word(g_TOPktCursor)
}

pub fn to_add_pkt_menu_action_name_icon(c: &mut Ctx, draw_list: u32, text_id: i32, x: i32, y: i32, style: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let table = call::<u32>(c, F_MsGetComData, &[text_id.into(), base_slot.into()]);
        let base = c.word(base_slot);
        let offset = c.word(table + battle_action::NAME) as u16;
        c.set_word(g_TOPktCursor, draw_list);
        let text = base + offset as u32;
        let icon = c.u8(table + battle_action::ICON);
        let list = to_add_pkt_menu_icon(c, draw_list, x + 3, y + 1, icon);
        c.set_word(g_TOPktCursor, list);
        let r = call::<u32>(c, F_TOAddPktBaseMesFont, &[list.into(), text.into(), (x + 0x16).into(), y.into(), style.into()]);
        c.set_word(g_TOPktCursor, r);
        r
    })
}

pub fn to_add_pkt_menu_item_name_icon(c: &mut Ctx, draw_list: u32, text_id: i32, x: i32, y: i32, style: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let table = call::<u32>(c, F_MsGetRomItem, &[text_id.into(), base_slot.into()]);
        let base = c.word(base_slot);
        let offset = c.word(table + battle_action::NAME) as u16;
        c.set_word(g_TOPktCursor, draw_list);
        let text = base + offset as u32;
        let icon = c.u8(table + battle_action::ICON);
        let list = to_add_pkt_menu_icon(c, draw_list, x + 3, y + 1, icon);
        c.set_word(g_TOPktCursor, list);
        let r = call::<u32>(c, F_TOAddPktBaseMesFont, &[list.into(), text.into(), (x + 0x16).into(), y.into(), style.into()]);
        c.set_word(g_TOPktCursor, r);
        r
    })
}

pub fn to_add_pkt_menu_weapon_name_icon(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let it = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), base_slot.into()]);
        let text = call::<u32>(c, F_MsGetSaveWeaponName, &[id.into()]);
        c.set_word(g_TOPktCursor, list);
        let kind = c.u8(it + save_equipment::KIND) as i32;
        let owner = c.u8(it + save_equipment::OWNER) as i32;
        let icon = (kind + owner * 2 + 1) as u8;
        let r = to_add_pkt_menu_icon(c, list, x + 3, y + 1, icon);
        c.set_word(g_TOPktCursor, r);
        let cur = c.word(g_TOPktCursor);
        let r = call::<u32>(c, F_TOAddPktBaseMesFont, &[cur.into(), text.into(), (x + 0x16).into(), y.into(), d.into()]);
        c.set_word(g_TOPktCursor, r);
        if c.u8(it + save_equipment::OWNER) == c.u8(it + save_equipment::EQUIPPED_BY) {
            let cur = c.word(g_TOPktCursor);
            let r = to_add_pkt_menu_icon(c, cur, x + 3, y + 1, 0x31);
            c.set_word(g_TOPktCursor, r);
        }
        c.word(g_TOPktCursor)
    })
}

pub fn to_add_pkt_menu_ability_name_icon(c: &mut Ctx, draw_list: u32, text_id: i32, x: i32, y: i32, style: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let table = call::<u32>(c, F_MsGetRomAbility, &[text_id.into(), base_slot.into()]);
        let base = c.word(base_slot);
        let offset = c.word(table + battle_auto_ability::NAME) as u16;
        c.set_word(g_TOPktCursor, draw_list);
        let text = base + offset as u32;
        let icon = c.u8(table + battle_auto_ability::ICON);
        let list = to_add_pkt_menu_icon(c, draw_list, x + 3, y + 1, icon);
        c.set_word(g_TOPktCursor, list);
        let r = call::<u32>(c, F_TOAddPktMesFontLStyle, &[list.into(), text.into(), (x + 0x16).into(), y.into(), style.into()]);
        c.set_word(g_TOPktCursor, r);
        r
    })
}

pub fn to_add_pkt_menu_key_item_name_icon(c: &mut Ctx, draw_list: u32, text_id: i32, x: i32, y: i32, style: i32) -> u32 {
    with_stack(c, 4, |c, base_slot| {
        let table = call::<u32>(c, F_MsImportantPtr, &[text_id.into(), base_slot.into()]);
        let base = c.word(base_slot);
        let offset = c.word(table + key_item::NAME) as u16;
        c.set_word(g_TOPktCursor, draw_list);
        let text = base + offset as u32;
        let icon = c.u8(table + key_item::ICON);
        let list = to_add_pkt_menu_icon(c, draw_list, x + 3, y + 1, icon);
        c.set_word(g_TOPktCursor, list);
        let r = call::<u32>(c, F_TOAddPktMesFontLStyle, &[list.into(), text.into(), (x + 0x16).into(), y.into(), style.into()]);
        c.set_word(g_TOPktCursor, r);
        r
    })
}

pub fn to_add_pkt_chr_name_icon(c: &mut Ctx, list: u32, id: i32, x: i32, y: i32, d: i32) -> u32 {
    let name = call::<u32>(c, F_TOGetSaveChrName, &[id.into()]);
    c.set_word(g_TOPktCursor, list);
    let r = to_add_pkt_menu_icon(c, list, x + 3, y + 1, 0x13);
    c.set_word(g_TOPktCursor, r);
    let cur = c.word(g_TOPktCursor);
    let r = call::<u32>(c, F_TOAddPktMesFontLStyle, &[cur.into(), name.into(), (x + 0x16).into(), y.into(), d.into()]);
    c.set_word(g_TOPktCursor, r);
    c.word(g_TOPktCursor)
}

pub fn to_adp_black_bar_xyw_default(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32) -> u32 {
    to_adp_black_bar_xyw(c, list, a, b, k, 0x80, 0x80, 0x80, 0x80)
}

/// The colour arguments are unused.
pub fn to_adp_black_bar_xyw(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, r: i32, g: i32, b: i32, a: u8) -> u32 {
    let _ = (r, g, b, a);
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x1000000000000002, 0xE);
    gif(c, 0x4005D40621313E00, 6);
    gif(c, gs_set_scissor(0, 0x1FF, 0, 0x19F), 0x40);
    gif(c, 0x50A3400000008001, 0x441EE);
    tog_alpha(c, 0, 1, 0, 1, 0x80);
    tog_test(c, 1, 7, 0, 0, 0, 0, 0, 0);
    tog_words4(c, 0, 0, 0, 0x80);
    tog_xyz2_offset(c, x, y);
    tog_xyz2_offset(c, x + w, y + 0x13);
    c.word(g_TOPktCursor)
}

pub fn to_adp_three_part_bar_h18(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32) -> u32 {
    to_adp_three_part_bar_h18_rgba(c, list, a, b, k, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_adp_three_part_bar_h18_rgba(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, r: u8, g: u8, b: u8, a: u8) -> u32 {
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x00AF400000008001, 0x434314343143431E);
    gif(c, 0x4005D40621313E00, 6);
    let w = w - 0x18;
    tog_words4(c, r as i32, g as i32, b as i32, a as i32);
    tog_xy2(c, 0x70, 0x28);
    tog_xyz2_offset(c, x, y);
    tog_xy2(c, 0x7C, 0x3A);
    tog_xyz2_offset(c, x + 0xC, y + 0x12);
    tog_words4(c, r as i32, g as i32, b as i32, a as i32);
    tog_xy2(c, 0x7C, 0x28);
    tog_xyz2_offset(c, x + 0xC, y);
    tog_xy2(c, 0x7F, 0x3A);
    tog_xyz2_offset(c, x + 0xC + w, y + 0x12);
    tog_words4(c, r as i32, g as i32, b as i32, a as i32);
    tog_xy2(c, 0x80, 0x28);
    tog_xyz2_offset(c, x + 0xC + w, y);
    tog_xy2(c, 0x8C, 0x3A);
    tog_xyz2_offset(c, x + 0xC + w + 0xC, y + 0x12);
    c.word(g_TOPktCursor)
}

/// Copies n bytes from src to dst.
fn copy_bytes(c: &mut Ctx, src: u32, dst: u32, n: u32) {
    for i in 0..n {
        let v = c.u8(src + i);
        c.set_u8(dst + i, v);
    }
}

pub fn to_adp_icon_sprite(c: &mut Ctx, list: u32, x: i32, y: i32, idx: i32) -> u32 {
    // C copies the whole 13 x 4 table of s16 into a local before any drawing, then indexes the copy.
    with_stack(c, 104, |c, tbl| {
        copy_bytes(c, g_TOIconSpriteRects, tbl, 104);
        let row = tbl + (idx as u32).wrapping_mul(8);
        let (v0, v1, v2, v3) = (c.i16(row) as i32, c.i16(row + 2) as i32, c.i16(row + 4) as i32, c.i16(row + 6) as i32);
        c.set_word(g_TOPktCursor, list);
        gif(c, 0x60AF400000008001, 0x43431E);
        gif(c, 0x2005D40621313E00, 6);
        tog_words4(c, 0x80, 0x80, 0x80, 0x80);
        tog_xy2(c, v0, v1);
        tog_xyz_offset(c, x, y, 1);
        tog_xy2(c, v0 + v2, v1 + v3);
        tog_xyz2_offset(c, x + v2, y + v3);
        c.word(g_TOPktCursor)
    })
}

pub fn to_add_pkt_menu_icon(c: &mut Ctx, list: u32, a: i32, b: i32, icon: u8) -> u32 {
    call::<u32>(c, F_TOAddPktMenuIconRGBA, &[
        list.into(), a.into(), b.into(), icon.into(), 0x80u8.into(), 0x80u8.into(), 0x80u8.into(), 0x80u8.into(),
    ])
}

pub fn to_adp_btl_icon(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32) -> u32 {
    to_adp_btl_icon_rgba(c, list, a, b, k, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_adp_btl_damage_num_rgba(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32, d: u8, e: u8, f: u8, g: u8) -> u32 {
    let u = (a % 5) * 0xC + 0x70;
    let v = (a / 5) * 0x10 + 0x40;
    c.set_word(g_TOPktCursor, list);
    gif(c, 0x1000000000000006, 0xE);
    tog_texflush(c);
    gif(c, gs_set_scissor(0, 0x1FF, 0, 0x19F), 0x40);
    gif(c, 0, 8);
    gif(c, 0x8000000044, 0x42);
    gif(c, 0xF, 0x47);
    gif(c, 0x4005D48621313F00, 6);
    gif(c, 0x50AB400000008001, 0x43431);
    tog_words4(c, d as i32, e as i32, f as i32, g as i32);
    tog_xy2(c, u, v);
    tog_xyz2_offset(c, b, k);
    tog_xy2(c, u + 0xC, v + 0x10);
    tog_xyz2_offset(c, b + 0xC, k + 0x10);
    c.word(g_TOPktCursor)
}

pub fn to_adp_btl_icon_rgba(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32, d: u8, e: u8, f: u8, g: u8) -> u32 {
    with_stack(c, 32, |c, tbl| {
        c.set_word(g_TOPktCursor, list);
        gif(c, 0x80AB400000008001, 0x43431EEE);
        // C copies the 4 x 4 table of s16 into a local after the first packet words, then indexes the copy.
        copy_bytes(c, g_TOBtlIconUvRects, tbl, 32);
        let row = tbl + (a as u32).wrapping_mul(8);
        let (v0, v1, v2, v3) = (c.i16(row) as i32, c.i16(row + 2) as i32, c.i16(row + 4) as i32, c.i16(row + 6) as i32);
        tog_alpha(c, 0, 1, 0, 1, 0x80);
        tog_tex0(c, 0x3DC0, 4, 0x13, 8, 7, 1, 0, 0x2ECC, 0, 0, 0, 2);
        tog_tex0(c, 0x3DC0, 4, 0x14, 8, 7, 1, 0, 0x2ECC, 0, 0, 0xD - a, 0);
        tog_words4(c, d as i32, e as i32, f as i32, g as i32);
        tog_xy2(c, v0, v1);
        tog_xyz2_offset(c, b, k);
        tog_xy2(c, v2, v3);
        tog_xyz2_offset(c, b + v2 - v0, k + v3 - v1);
        c.word(g_TOPktCursor)
    })
}

pub fn to_adp_button_icon(c: &mut Ctx, list: u32, a: i32, b: i32, k: i32) -> u32 {
    to_adp_button_icon_rgba(c, list, a, b, k, 0x80, 0x80, 0x80, 0x80)
}

pub fn to_adp_button_icon_rgba(c: &mut Ctx, list: u32, mut a: i32, b: i32, k: i32, r: u8, g: u8, b_col: u8, a_col: u8) -> u32 {
    c.set_word(g_TOPktCursor, list);
    let col = rgba32(r, g, b_col, a_col);
    if a >= 0x40 && a < 0x50 {
        a &= 0xF;
        if a & 1 != 0 {
            mkp_shape_xyc2(c, 0x259, b, k, col, col);
        } else {
            mkp_shape_xyc2(c, 0x258, b, k, col, col);
        }
        if a & 2 != 0 {
            mkp_shape_xyc2(c, 0x25B, b, k, col, col);
        } else {
            mkp_shape_xyc2(c, 0x25A, b, k, col, col);
        }
        if a & 4 != 0 {
            mkp_shape_xyc2(c, 0x25D, b, k, col, col);
        } else {
            mkp_shape_xyc2(c, 0x25C, b, k, col, col);
        }
        if a & 8 != 0 {
            mkp_shape_xyc2(c, 0x25F, b, k, col, col);
        } else {
            mkp_shape_xyc2(c, 0x25E, b, k, col, col);
        }
    }
    if a >= 0x30 && a < 0x3A {
        if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 1 {
            if a >= 0x31 && a <= 0x32 {
                if a == 0x31 {
                    mkp_shape_xyc2(c, 0x262, b, k, col, col);
                }
                if a == 0x32 {
                    mkp_shape_xyc2(c, 0x261, b, k, col, col);
                }
            } else {
                mkp_shape_xyc2(c, a + 0x230, b, k, col, col);
            }
        } else {
            mkp_shape_xyc2(c, a + 0x230, b, k, col, col);
        }
    }
    if a == 0x60 {
        mkp_shape_xyc2(c, 0x270, b, k, col, col);
    }
    c.word(g_TOPktCursor)
}

pub fn to_mkp_icon_sprite_triple(c: &mut Ctx, a: i32, b: i32) {
    let list = c.word(g_TOPktCursor);
    let r = to_adp_icon_sprite_triple(c, list, a, b);
    c.set_word(g_TOPktCursor, r);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

game! {
    F_TOAdpCursorFlipRGBA => to_adp_cursor_flip_rgba(u32, i32, i32, i32, u8, u8, u8, u8) -> u32;
    F_TOAdpCursorFlip => to_adp_cursor_flip(u32, i32, i32, i32) -> u32;
    F_TOAdpBarCaps => to_adp_bar_caps(u32, i32, i32, i32, u8, u8, u8, u8) -> u32;
    F_TOAdpBarCapsDefault => to_adp_bar_caps_default(u32, i32, i32, i32) -> u32;
    F_TOAdpIconSpriteTriple => to_adp_icon_sprite_triple(u32, i32, i32) -> u32;
    F_TOAdpWindow1612Frame => to_adp_window1612_frame(u32, i32, i32, i32, i32) -> u32;
    F_TOAdpThreePartBarH14 => to_adp_three_part_bar_h14(u32, i32, i32, i32) -> u32;
    F_TOAddPktMenuActionNameIcon => to_add_pkt_menu_action_name_icon(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMenuItemNameIcon => to_add_pkt_menu_item_name_icon(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMenuWeaponNameIcon => to_add_pkt_menu_weapon_name_icon(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMenuAbilityNameIcon => to_add_pkt_menu_ability_name_icon(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktMenuKeyItemNameIcon => to_add_pkt_menu_key_item_name_icon(u32, i32, i32, i32, i32) -> u32;
    F_TOAddPktChrNameIcon => to_add_pkt_chr_name_icon(u32, i32, i32, i32, i32) -> u32;
    F_TOAdpBlackBarXYWDefault => to_adp_black_bar_xyw_default(u32, i32, i32, i32) -> u32;
    F_TOAdpBlackBarXYW => to_adp_black_bar_xyw(u32, i32, i32, i32, i32, i32, i32, u8) -> u32;
    F_TOAdpThreePartBarH18 => to_adp_three_part_bar_h18(u32, i32, i32, i32) -> u32;
    F_TOAdpThreePartBarH18RGBA => to_adp_three_part_bar_h18_rgba(u32, i32, i32, i32, u8, u8, u8, u8) -> u32;
    F_TOAdpIconSprite => to_adp_icon_sprite(u32, i32, i32, i32) -> u32;
    F_TOAddPktMenuIcon => to_add_pkt_menu_icon(u32, i32, i32, u8) -> u32;
    F_TOAdpBtlIcon => to_adp_btl_icon(u32, i32, i32, i32) -> u32;
    F_TOAdpBtlDamageNumRGBA => to_adp_btl_damage_num_rgba(u32, i32, i32, i32, u8, u8, u8, u8) -> u32;
    F_TOAdpBtlIconRGBA => to_adp_btl_icon_rgba(u32, i32, i32, i32, u8, u8, u8, u8) -> u32;
    F_TOAdpButtonIcon => to_adp_button_icon(u32, i32, i32, i32) -> u32;
    F_TOAdpButtonIconRGBA => to_adp_button_icon_rgba(u32, i32, i32, i32, u8, u8, u8, u8) -> u32;
    F_TOMkpIconSpriteTriple => to_mkp_icon_sprite_triple(i32, i32);
}
