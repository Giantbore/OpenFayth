//! Builds the menu cursor shapes: a DaDb box (with an optional icon) at x, y, with the colours of the chosen kind group.
use crate::prelude::*;

mod menu_shape {
    pub const PARTS: u32 = 0x4;
}

mod menu_shape_part {
    pub const W: u32 = 0x4;
}

/// Width of the first part of window layout 0x12 (the left cap of the box).
fn cap_width(c: &mut Ctx) -> i32 {
    let layout = call::<u32>(c, F_TOGetWindowLayoutBank0, &[0x12u32.into()]);
    c.u16(layout + menu_shape::PARTS + menu_shape_part::W) as i32
}

pub fn toadp_shape_da_db(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, col_a: i32, col_b: i32) -> u32 {
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDAi32.into(), x.into(), y.into(), 0i32.into(), 0i32.into(), col_a.into(), col_a.into()]);
    let tw = cap_width(c);
    call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDBi32.into(), x.wrapping_add(tw).into(), y.into(), w.wrapping_sub(tw).into(), 0i32.into(), col_a.into(), col_b.into()])
}

pub fn toadp_shape_da_db_icon_d7(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, col0: i32, col1: i32) -> u32 {
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDAi32.into(), x.into(), y.into(), 0i32.into(), 0i32.into(), col0.into(), col0.into()]);
    let tw = cap_width(c);
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDBi32.into(), x.wrapping_add(tw).into(), y.into(), w.wrapping_sub(tw).into(), 0i32.into(), col0.into(), col1.into()]);
    let none = i32::MIN;
    call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xD7i32.into(), x.wrapping_add(0x61).into(), y.into(), 0i32.into(), 0i32.into(), none.into(), none.into()])
}

pub fn toadp_shape_da_db_icon10b(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, col0: i32, col1: i32) -> u32 {
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDAi32.into(), x.into(), y.into(), 0i32.into(), 0i32.into(), col0.into(), col0.into()]);
    let tw = cap_width(c);
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDBi32.into(), x.wrapping_add(tw).into(), y.into(), w.wrapping_sub(tw).into(), 0i32.into(), col0.into(), col1.into()]);
    let none = i32::MIN;
    call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0x10Bi32.into(), x.wrapping_add(0x61).into(), y.into(), 0i32.into(), 0i32.into(), none.into(), none.into()])
}

pub fn toadp_shape_da_db_icon10a(c: &mut Ctx, list: u32, x: i32, y: i32, w: i32, col0: i32, col1: i32) -> u32 {
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDAi32.into(), x.into(), y.into(), 0i32.into(), 0i32.into(), col0.into(), col0.into()]);
    let tw = cap_width(c);
    let list = call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0xDBi32.into(), x.wrapping_add(tw).into(), y.into(), w.wrapping_sub(tw).into(), 0i32.into(), col0.into(), col1.into()]);
    let none = i32::MIN;
    call::<u32>(c, F_TOAdpEasyShapeXYWHC2, &[list.into(), 0x10Ai32.into(), x.wrapping_add(0x61).into(), y.into(), 0i32.into(), 0i32.into(), none.into(), none.into()])
}

pub fn tomkp_shape_da_db(c: &mut Ctx, a: i32, b: i32, col_a: i32, col_b: i32) {
    let list = c.word(g_TOPktCursor);
    let list = toadp_shape_da_db(c, list, a, b, 0xd1, col_a, col_b);
    c.set_word(g_TOPktCursor, list);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn tomkp_shape_da_db_icon_d7(c: &mut Ctx, a: i32, b: i32, col0: i32, col1: i32) {
    let list = c.word(g_TOPktCursor);
    let list = toadp_shape_da_db_icon_d7(c, list, a, b, 0xd1, col0, col1);
    c.set_word(g_TOPktCursor, list);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn tomkp_shape_da_db_icon10b(c: &mut Ctx, a: i32, b: i32, col0: i32, col1: i32) {
    let list = c.word(g_TOPktCursor);
    let list = toadp_shape_da_db_icon10b(c, list, a, b, 0xd1, col0, col1);
    c.set_word(g_TOPktCursor, list);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

pub fn tomkp_shape_da_db_icon10a(c: &mut Ctx, a: i32, b: i32, col0: i32, col1: i32) {
    let list = c.word(g_TOPktCursor);
    let list = toadp_shape_da_db_icon10a(c, list, a, b, 0xd1, col0, col1);
    c.set_word(g_TOPktCursor, list);
    call::<()>(c, F_TOCtrlPkt, &[]);
}

/// Colours of kind group 0 to 3.
fn group_colors(c: &mut Ctx, group: i32) -> (i32, i32) {
    match group {
        0 => (c.int(g_TOSeqShapeKindGroup0ColorA), c.int(g_TOSeqShapeKindGroup0ColorB)),
        1 => (c.int(g_TOSeqShapeKindGroup1ColorA), c.int(g_TOSeqShapeKindGroup1ColorB)),
        2 => (c.int(g_TOSeqShapeKindGroup2ColorA), c.int(g_TOSeqShapeKindGroup2ColorB)),
        _ => (c.int(g_TOSeqShapeKindGroup3ColorA), c.int(g_TOSeqShapeKindGroup3ColorB)),
    }
}

/// Splits a selector (0-3, 8-11, 16-19, 24-27) into its group and its shape variant.
fn split_selector(sel: i32) -> Option<(i32, i32)> {
    match sel {
        0..=3 => Some((0, sel)),
        8..=11 => Some((1, sel - 8)),
        16..=19 => Some((2, sel - 16)),
        24..=27 => Some((3, sel - 24)),
        _ => None,
    }
}

pub fn toadp_shape_by_kind(c: &mut Ctx, list: u32, a: i32, b: i32, sel: i32) -> u32 {
    let Some((group, kind)) = split_selector(sel) else { return list };
    let (col0, col1) = group_colors(c, group);
    match kind {
        0 => toadp_shape_da_db(c, list, a, b, 0xD1, col0, col1),
        1 => toadp_shape_da_db_icon_d7(c, list, a, b, 0xD1, col0, col1),
        2 => toadp_shape_da_db_icon10b(c, list, a, b, 0xD1, col0, col1),
        3 => toadp_shape_da_db_icon10a(c, list, a, b, 0xD1, col0, col1),
        _ => list,
    }
}

pub fn tomkp_shape_by_kind(c: &mut Ctx, a: i32, b: i32, sel: i32) {
    let Some((group, kind)) = split_selector(sel) else { return };
    let (col0, col1) = group_colors(c, group);
    match kind {
        0 => tomkp_shape_da_db(c, a, b, col0, col1),
        1 => tomkp_shape_da_db_icon_d7(c, a, b, col0, col1),
        2 => tomkp_shape_da_db_icon10b(c, a, b, col0, col1),
        3 => tomkp_shape_da_db_icon10a(c, a, b, col0, col1),
        _ => {}
    }
}

game! {
    F_TOAdpShapeDaDb => toadp_shape_da_db(u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAdpShapeDaDbIconD7 => toadp_shape_da_db_icon_d7(u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAdpShapeDaDbIcon10b => toadp_shape_da_db_icon10b(u32, i32, i32, i32, i32, i32) -> u32;
    F_TOAdpShapeDaDbIcon10a => toadp_shape_da_db_icon10a(u32, i32, i32, i32, i32, i32) -> u32;
    F_TOMkpShapeDaDb => tomkp_shape_da_db(i32, i32, i32, i32);
    F_TOMkpShapeDaDbIconD7 => tomkp_shape_da_db_icon_d7(i32, i32, i32, i32);
    F_TOMkpShapeDaDbIcon10b => tomkp_shape_da_db_icon10b(i32, i32, i32, i32);
    F_TOMkpShapeDaDbIcon10a => tomkp_shape_da_db_icon10a(i32, i32, i32, i32);
    F_TOAdpShapeByKind => toadp_shape_by_kind(u32, i32, i32, i32) -> u32;
    F_TOMkpShapeByKind => tomkp_shape_by_kind(i32, i32, i32);
}
