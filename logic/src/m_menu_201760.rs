//! Menu sheet cells, shape bars and the window entry table (g_TOWindowEntries): slide and bar animation state.
use crate::prelude::*;

/// Slot16: one window entry of 0x10 bytes, eight s16 fields.
mod slot {
    pub const H0: u32 = 0x0; /* dirty flag */
    pub const H2: u32 = 0x2; /* x */
    pub const H4: u32 = 0x4; /* y */
    pub const H6: u32 = 0x6;
    pub const H8: u32 = 0x8;
    pub const HA: u32 = 0xA;
    pub const HC: u32 = 0xC;
    pub const HE: u32 = 0xE;
    pub const SIZE: u32 = 0x10;
}

pub fn to_adp_menu_sheet_cell(c: &mut Ctx, list: u32, idx: i32, x: i32, y: i32, col: u32) -> u32 {
    let p = list;
    c.set_long(p, 0x90AB400000008001);
    c.set_long(p + 8, 0x43431EEEE);
    c.set_long(p + 16, 0x8000000044);
    c.set_long(p + 24, 0x42);
    c.set_long(p + 32, 0x3000F);
    c.set_long(p + 40, 0x47);
    c.set_long(p + 48, 0x2005D985E5323F00);
    c.set_long(p + 56, 6);
    c.set_long(p + 64, 0x0705D985E5423F00);
    c.set_long(p + 72, 6);
    let q = call::<u32>(c, F_TOAdpWords4, &[(list + 80).into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), (col >> 24).into()]);
    let gx = idx.wrapping_div(9).wrapping_mul(0xAA);
    let gy = idx.wrapping_rem(9).wrapping_mul(0xE);
    let q = call::<u32>(c, F_TOAdpXY2, &[q.into(), gx.into(), gy.into()]);
    let q = call::<u32>(c, F_TOAdpXYZ2Offset, &[q.into(), x.into(), y.into()]);
    let q = call::<u32>(c, F_TOAdpXY2, &[q.into(), gx.wrapping_add(0xAA).into(), gy.wrapping_add(0xE).into()]);
    call::<u32>(c, F_TOAdpXYZ2Offset, &[q.into(), x.wrapping_add(0xAA).into(), y.wrapping_add(0xE).into()])
}

pub fn to_add_pkt_sheet_cell_plate(c: &mut Ctx, list: u32, a: i32, x: i32, y: i32) -> u32 {
    let list = call::<u32>(c, F_TOAdpShapePair, &[list.into(), 0xDAi32.into(), 0xDBi32.into(), x.into(), y.into(), 0xD5i32.into(), 0x80000000u32.into(), 0x80000000u32.into()]);
    to_adp_menu_sheet_cell(c, list, a, x.wrapping_add(0x15), y.wrapping_add(5), 0x80808080)
}

pub fn to_add_pkt_sheet_cell_plate_rgba(c: &mut Ctx, list: u32, a: i32, x: i32, y: i32, c0: u32, c1: u32) -> u32 {
    let list = call::<u32>(c, F_TOAdpShapePair, &[list.into(), 0xDAi32.into(), 0xDBi32.into(), x.into(), y.into(), 0xD5i32.into(), (c0 & 0xFF000000).into(), (c1 & 0xFF000000).into()]);
    to_adp_menu_sheet_cell(c, list, a, x.wrapping_add(0x15), y.wrapping_add(5), c0 & 0xFF000000)
}

pub fn to_mkp_shape_three_part_bar(c: &mut Ctx, x: i32, y: i32, w: i32) {
    let y1 = y.wrapping_sub(4);
    call::<()>(c, F_TOMkpShapeXY, &[0x1F4i32.into(), x.wrapping_sub(7).into(), y1.into()]);
    call::<()>(c, F_TOMkpShapeXY, &[0x1F6i32.into(), x.wrapping_add(w).wrapping_sub(8).into(), y1.into()]);
    call::<()>(c, F_TOMkpShapeXYWHC2, &[0x1F5i32.into(), x.into(), y1.into(), w.into(), 0i32.into(), 0x80808080u32.into(), 0x80808080u32.into()]);
}

pub fn to_ease_out_square(c: &mut Ctx, a: i32, b: i32) -> f32 {
    let r = fsub(1.0, fdiv(a as f32, b as f32));
    fsub(1.0, fmul(r, r))
}

pub fn ratio_squared(c: &mut Ctx, a: i32, b: i32) -> f32 {
    let r = fdiv(a as f32, b as f32);
    fmul(r, r)
}

pub fn to_ease_cosine(c: &mut Ctx, arg0: i32, arg1: i32) -> f32 {
    let mut angle = fdiv(arg0 as f32, arg1 as f32);
    angle = fsub(1.0, angle);
    angle = fmul(angle, 3.1415927);
    if flt(3.1415927, angle) {
        angle = 3.1415927;
    }
    if flt(angle, 0.0) {
        angle = 0.0;
    }
    angle = call::<f32>(c, F_cosf, &[angle.into()]);
    angle = fadd(angle, 1.0);
    fmul(angle, 0.5)
}

pub fn to_clear_all_entries(c: &mut Ctx) {
    for i in 0..16i32 {
        let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        call::<u32>(c, F_memset, &[e.into(), 0i32.into(), 0x10i32.into()]);
    }
}

pub fn to_menu_set(c: &mut Ctx, i: i32, v: i32) {
    if i < 0x10 {
        let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        c.set_u16(e + slot::HE, v as u16);
    }
}

pub fn to_move_entry(c: &mut Ctx, i: i32, x: i32, y: i32, v: i32) {
    if i < 16 {
        let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        if x == c.i16(e + slot::H2) as i32 && y == c.i16(e + slot::H4) as i32 {
            return;
        }
        c.set_u16(e + slot::H0, 1);
        c.set_u16(e + slot::H2, x as u16);
        c.set_u16(e + slot::H4, y as u16);
        if c.i16(e + slot::HE) as i32 != 1 {
            c.set_u16(e + slot::H6, v as u16);
            c.set_u16(e + slot::H8, 0);
            c.set_u16(e + slot::HC, v.wrapping_div(14).wrapping_add(2) as u16);
            c.set_u16(e + slot::HA, 0);
        }
    }
}

pub fn to_move_window_entry(c: &mut Ctx, i: i32, x: i32, y: i32, v: i32) {
    if i < 16 {
        let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        if x == c.i16(e + slot::H2) as i32 && y == c.i16(e + slot::H4) as i32 {
            return;
        }
        c.set_u16(e + slot::H0, 1);
        c.set_u16(e + slot::H2, x as u16);
        c.set_u16(e + slot::H4, y as u16);
        if c.i16(e + slot::HE) as i32 != 1 {
            c.set_u16(e + slot::H6, v as u16);
            c.set_u16(e + slot::H8, v as u16);
            c.set_u16(e + slot::HC, 10);
            c.set_u16(e + slot::HA, 10);
        }
    }
}

pub fn to_start_window_entry(c: &mut Ctx, i: i32, x: i32, y: i32, v: i32) {
    if i < 16 {
        let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        if x == c.i16(e + slot::H2) as i32 && y == c.i16(e + slot::H4) as i32 {
            return;
        }
        c.set_u16(e + slot::H0, 1);
        c.set_u16(e + slot::H2, x as u16);
        c.set_u16(e + slot::H4, y as u16);
        if c.i16(e + slot::HE) as i32 == 0 {
            c.set_u16(e + slot::H6, v as u16);
            c.set_u16(e + slot::H8, 0);
            c.set_u16(e + slot::HC, v.wrapping_div(14).wrapping_add(2) as u16);
            c.set_u16(e + slot::HA, 0);
            c.set_u16(e + slot::HE, 1);
        }
    }
}

pub fn to_clear_entry(c: &mut Ctx, i: i32) {
    if i < 16 {
        let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        call::<u32>(c, F_memset, &[e.into(), 0i32.into(), 0x10i32.into()]);
    }
}

pub fn to_add_pkt_window_entry_bar(c: &mut Ctx, i: i32, list: u32) -> u32 {
    let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
    if c.i16(e + slot::H0) == 0 {
        return list;
    }
    let mut list = list;
    if c.i16(e + slot::HA) < c.i16(e + slot::HC) {
        let a = c.i16(e + slot::HA).wrapping_add(1);
        c.set_u16(e + slot::HA, a as u16);
    }
    let ha = c.i16(e + slot::HA) as i32;
    let hc = c.i16(e + slot::HC) as i32;
    let r = ratio_squared(c, ha, hc);
    let h6 = c.i16(e + slot::H6) as i32;
    let h8 = ftoi(fmul(h6 as f32, r));
    c.set_u16(e + slot::H8, h8 as u16);

    let h2 = c.i16(e + slot::H2) as i32;
    let h4 = c.i16(e + slot::H4) as i32;
    list = call::<u32>(c, F_TOAddPktShapeXY, &[list.into(), 0xE2i32.into(), h2.wrapping_sub(5).into(), h4.into()]);
    let h2 = c.i16(e + slot::H2) as i32;
    let h4 = c.i16(e + slot::H4) as i32;
    let h8 = c.i16(e + slot::H8) as i32;
    list = call::<u32>(c, F_TOAddPktShapeXYWHC2, &[list.into(), 0xE3i32.into(), h2.wrapping_add(11).into(), h4.into(), h8.wrapping_sub(11).into(), 0i32.into(), 0x80808080u32.into(), 0x80808080u32.into()]);
    let h2 = c.i16(e + slot::H2) as i32;
    let h4 = c.i16(e + slot::H4) as i32;
    let h8 = c.i16(e + slot::H8) as i32;
    call::<u32>(c, F_TOAddPktShapeXY, &[list.into(), 0xE4i32.into(), h2.wrapping_add(h8).into(), h4.into()])
}

pub fn to_mkp_window_entry_bar(c: &mut Ctx, i: i32) {
    let e = g_TOWindowEntries.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
    if c.i16(e + slot::H0) != 0 {
        if c.i16(e + slot::HA) < c.i16(e + slot::HC) {
            let a = c.i16(e + slot::HA).wrapping_add(1);
            c.set_u16(e + slot::HA, a as u16);
        }
        let ha = c.i16(e + slot::HA) as i32;
        let hc = c.i16(e + slot::HC) as i32;
        let r = ratio_squared(c, ha, hc);
        let h6 = c.i16(e + slot::H6) as i32;
        let h8 = ftoi(fmul(h6 as f32, r));
        c.set_u16(e + slot::H8, h8 as u16);

        let h2 = c.i16(e + slot::H2) as i32;
        let h4 = c.i16(e + slot::H4) as i32;
        call::<()>(c, F_TOMkpShapeXY, &[0xE2i32.into(), h2.wrapping_sub(5).into(), h4.into()]);
        let h2 = c.i16(e + slot::H2) as i32;
        let h4 = c.i16(e + slot::H4) as i32;
        let h8 = c.i16(e + slot::H8) as i32;
        call::<()>(c, F_TOMkpShapeXYWHC2, &[0xE3i32.into(), h2.wrapping_add(11).into(), h4.into(), h8.wrapping_sub(11).into(), 0i32.into(), 0x80808080u32.into(), 0x80808080u32.into()]);
        let h2 = c.i16(e + slot::H2) as i32;
        let h4 = c.i16(e + slot::H4) as i32;
        let h8 = c.i16(e + slot::H8) as i32;
        call::<()>(c, F_TOMkpShapeXY, &[0xE4i32.into(), h2.wrapping_add(h8).into(), h4.into()]);
    }
}

game! {
    F_TOAdpMenuSheetCell => to_adp_menu_sheet_cell(u32, i32, i32, i32, u32) -> u32;
    F_TOAddPktSheetCellPlate => to_add_pkt_sheet_cell_plate(u32, i32, i32, i32) -> u32;
    F_TOAddPktSheetCellPlateRGBA => to_add_pkt_sheet_cell_plate_rgba(u32, i32, i32, i32, u32, u32) -> u32;
    F_TOMkpShapeThreePartBar => to_mkp_shape_three_part_bar(i32, i32, i32);
    F_TOEaseOutSquare => to_ease_out_square(i32, i32) -> f32;
    F_RatioSquared => ratio_squared(i32, i32) -> f32;
    F_TOEaseCosine => to_ease_cosine(i32, i32) -> f32;
    F_TOClearAllEntries => to_clear_all_entries();
    F_TOMenuSet => to_menu_set(i32, i32);
    F_TOMoveEntry => to_move_entry(i32, i32, i32, i32);
    F_TOMoveWindowEntry => to_move_window_entry(i32, i32, i32, i32);
    F_TOStartWindowEntry => to_start_window_entry(i32, i32, i32, i32);
    F_TOClearEntry => to_clear_entry(i32);
    F_TOAddPktWindowEntryBar => to_add_pkt_window_entry_bar(i32, u32) -> u32;
    F_TOMkpWindowEntryBar => to_mkp_window_entry_bar(i32);
}
