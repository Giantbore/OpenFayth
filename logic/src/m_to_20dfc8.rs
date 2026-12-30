//! Menu sequence parameters: reads a named parameter of a menu (rect, RGBA color, color, point, number) into the caller's output variables.
use crate::prelude::*;

pub fn tos_seq_get_rect(c: &mut Ctx, a: i32, name: u32, x: u32, y: u32, w: u32, h: u32) {
    let idx = call::<i32>(c, F_TkMenuGetParamHandle, &[a.into(), name.into()]);
    if idx == 0 {
        c.set_u16(x, 0);
        c.set_u16(y, 0);
        c.set_u16(w, 0);
        c.set_u16(h, 0);
        return;
    }
    let v = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), idx.into(), 0i32.into()]) as i16;
    c.set_u16(x, v as u16);
    let v = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), idx.into(), 1i32.into()]) as i16;
    c.set_u16(y, v as u16);
    let v = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), idx.into(), 2i32.into()]) as i16;
    c.set_u16(w, v as u16);
    let v = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), idx.into(), 3i32.into()]) as i16;
    c.set_u16(h, v as u16);
}

pub fn tos_seq_get_color_rgba(c: &mut Ctx, a: i32, name: u32, c0: u32, c1: u32, c2: u32, c3: u32) {
    let idx = call::<i32>(c, F_TkMenuGetParamHandle, &[a.into(), name.into()]);
    if idx == 0 {
        c.set_u8(c0, 0);
        c.set_u8(c1, 0);
        c.set_u8(c2, 0);
        c.set_u8(c3, 0);
        return;
    }
    let v = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), idx.into(), 0i32.into()]) as u32;
    c.set_u8(c0, v as u8);
    c.set_u8(c1, (v >> 8) as u8);
    c.set_u8(c2, (v >> 16) as u8);
    c.set_u8(c3, (v >> 24) as u8);
}

pub fn tos_seq_get_color(c: &mut Ctx, a: i32, name: u32, out: u32) {
    let v = call::<i32>(c, F_TkMenuGetParamHandle, &[a.into(), name.into()]);
    if v == 0 {
        c.set_int(out, 0);
    } else {
        let p = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), v.into(), 0i32.into()]);
        c.set_int(out, p);
    }
}

pub fn tos_seq_get_point(c: &mut Ctx, a: i32, name: u32, out0: u32, out1: u32) {
    let v = call::<i32>(c, F_TkMenuGetParamHandle, &[a.into(), name.into()]);
    if v == 0 {
        c.set_u16(out0, 0);
        c.set_u16(out1, 0);
    } else {
        let p = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), v.into(), 0i32.into()]) as i16;
        c.set_u16(out0, p as u16);
        let p = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), v.into(), 1i32.into()]) as i16;
        c.set_u16(out1, p as u16);
    }
}

pub fn tos_seq_get_num(c: &mut Ctx, a: i32, name: u32, out: u32) {
    let v = call::<i32>(c, F_TkMenuGetParamHandle, &[a.into(), name.into()]);
    if v == 0 {
        c.set_u16(out, 0);
    } else {
        let p = call::<i32>(c, F_TkMenuGetParamOffset, &[a.into(), v.into(), 0i32.into()]) as i16;
        c.set_u16(out, p as u16);
    }
}

game! {
    F_TOSeqGetRect => tos_seq_get_rect(i32, u32, u32, u32, u32, u32);
    F_TOSeqGetColorRGBA => tos_seq_get_color_rgba(i32, u32, u32, u32, u32, u32);
    F_TOSeqGetColor => tos_seq_get_color(i32, u32, u32);
    F_TOSeqGetPoint => tos_seq_get_point(i32, u32, u32, u32);
    F_TOSeqGetNum => tos_seq_get_num(i32, u32, u32);
}
