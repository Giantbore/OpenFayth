//! TOD (debug on-screen display) APS buffer formatting and packet output.

use crate::prelude::*;

mod todaps {
    // No struct fields used; globals are accessed by address.
}

pub fn todaps_init(c: &mut Ctx) {
    call::<u32>(c, F_memset, &[g_TODapsBuf.into(), 0i32.into(), 0x800i32.into()]);
    c.set_u16(g_TODapsBufPos, 0);
    c.set_u16(g_TODapsPosX, 10);
    c.set_u16(g_TODapsPosY, 10);
}

pub fn todaps_set_pos(c: &mut Ctx, x: i32, y: i32) {
    let mut pos = c.i16(g_TODapsBufPos) as i32;
    if pos < 0x7C0 {
        c.set_u8(g_TODapsBuf + pos as u32, 8);
        pos += 1;
        c.set_u16(g_TODapsBufPos, pos as u16);

        c.set_u8(g_TODapsBuf + pos as u32, (x / 100) as u8);
        pos += 1;
        c.set_u16(g_TODapsBufPos, pos as u16);

        c.set_u8(g_TODapsBuf + pos as u32, (x % 100) as u8);
        pos += 1;
        c.set_u16(g_TODapsBufPos, pos as u16);

        c.set_u8(g_TODapsBuf + pos as u32, (y / 100) as u8);
        pos += 1;
        c.set_u16(g_TODapsBufPos, pos as u16);

        c.set_u8(g_TODapsBuf + pos as u32, (y % 100) as u8);
        pos += 1;
        c.set_u16(g_TODapsBufPos, pos as u16);
    }
}

pub fn todaps_string(c: &mut Ctx, s: u32) {
    let n: i32 = call(c, F_strlen, &[s.into()]);
    let pos = c.i16(g_TODapsBufPos) as i32;
    if n != 0 && pos + n < 0x7C0 {
        call::<u32>(
            c,
            F_strcpy,
            &[(g_TODapsBuf + pos as u32).into(), s.into()],
        );
        c.set_u16(g_TODapsBufPos, (pos + n) as u16);
    }
}

pub fn todaps_integer(c: &mut Ctx, a: i32) {
    with_stack(c, 0x20, |c, buf| {
        call::<i32>(c, F_sprintf, &[buf.into(), g_TODapsIntegerFmt.into(), a.into()]);
        todaps_string(c, buf);
    });
}

pub fn todaps_make_pkt(c: &mut Ctx) {
    with_stack(c, 0x10, |c, ch_addr| {
        let mut x: i32 = c.i16(g_TODapsPosX) as i32;
        let mut y: i32 = c.i16(g_TODapsPosY) as i32;
        let mut col: i16 = 0;

        call::<()>(c, F_TOMkpSetEnvSubFont, &[]);
        let disp: i8 = call::<i32>(c, F_Sg_GetDispMode, &[]) as i8;
        if disp != 4 {
            call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
        } else {
            call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x27Fi32.into(), 0x19Fi32.into()]);
        }

        let mut p: u32 = g_TODapsBuf;
        loop {
            let chv = c.u8(p);
            if chv == 0 {
                break;
            }
            match chv {
                8 => {
                    p = p.wrapping_add(1);
                    let b = c.u8(p) as i32;
                    p = p.wrapping_add(1);
                    c.set_u16(g_TODapsPosX, (b * 100) as u16);
                    let b2 = c.u8(p) as i32;
                    p = p.wrapping_add(1);
                    let cur_x = c.i16(g_TODapsPosX) as i32;
                    let new_x = cur_x + b2;
                    c.set_u16(g_TODapsPosX, new_x as u16);
                    x = c.i16(g_TODapsPosX) as i32;
                    col = 0;

                    let b3 = c.u8(p) as i32;
                    p = p.wrapping_add(1);
                    c.set_u16(g_TODapsPosY, (b3 * 100) as u16);
                    let b4 = c.u8(p) as i32;
                    p = p.wrapping_add(1);
                    let cur_y = c.i16(g_TODapsPosY) as i32;
                    let new_y = cur_y + b4;
                    c.set_u16(g_TODapsPosY, new_y as u16);
                    y = c.i16(g_TODapsPosY) as i32;
                }
                9 => {
                    col = (((col as i32) + 4) / 4 * 4) as i16;
                    x = c.i16(g_TODapsPosX) as i32 + (col as i32) * 12;
                    p = p.wrapping_add(1);
                }
                10 => {
                    x = c.i16(g_TODapsPosX) as i32;
                    y += 14;
                    col = 0;
                    p = p.wrapping_add(1);
                }
                _ => {
                    let v = chv as u8;
                    let in_range = v.wrapping_sub(0x20) < 0x5F;
                    if in_range {
                        let is_lower = v.wrapping_sub(0x61) < 0x1A;
                        let out_ch: u8 = if is_lower { v.wrapping_sub(0x20) } else { v };
                        c.set_u8(ch_addr, out_ch);
                        call::<()>(c, F_TOMkpFontM_ASCII, &[ch_addr.into(), x.into(), y.into()]);
                        x += 12;
                    }
                    col = (col as i32 + 1) as i16;
                    p = p.wrapping_add(1);
                }
            }
        }
    });
}

pub fn todaps_draw(c: &mut Ctx) {
    todaps_init(c);
}

game! {
    F_TODapsInit => todaps_init();
    F_TODapsSetPos => todaps_set_pos(i32, i32);
    F_TODapsString => todaps_string(u32);
    F_TODapsInteger => todaps_integer(i32);
    F_TODapsMakePkt => todaps_make_pkt();
    F_TODapsDraw => todaps_draw();
}
