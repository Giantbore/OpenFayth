//! Point lights of the scene (Sg_PLight*): list allocation, per-light fields, and the per-character light sum (Ch_PLight*).
use crate::prelude::*;

const LIGHT_SIZE: u32 = 0x30;

/// Address of point light `idx` in the global list.
fn light_at(c: &Ctx, idx: i32) -> u32 {
    let list = c.word(g_SgPLightList);
    list.wrapping_add((idx as u32).wrapping_mul(LIGHT_SIZE))
}

pub fn sg_p_light_reset_list(c: &mut Ctx) {
    c.set_word(g_SgPLightList, 0);
    c.set_int(g_SgPLightCount, 0);
}

pub fn sg_p_light_free_all(c: &mut Ctx) {
    let list = c.word(g_SgPLightList);
    call::<()>(c, F_user_free, &[list.into(), 6i32.into()]);
    c.set_word(g_SgPLightList, 0);
    c.set_int(g_SgPLightCount, 0);
    call::<()>(c, F_Ch_MemMoveSetTrigger, &[]);
}

pub fn sg_p_light_dispose(c: &mut Ctx) {
    sg_p_light_free_all(c);
}

pub fn sg_p_light_allocate(c: &mut Ctx, n: i32) {
    sg_p_light_dispose(c);
    let size = (n as u32).wrapping_mul(LIGHT_SIZE);
    let list = call::<u32>(
        c,
        F_user_malloc,
        &[size.into(), 6i32.into(), g_SgPLightSrcFileName.into(), 0x56Fi32.into()],
    );
    c.set_word(g_SgPLightList, list);
    c.set_int(g_SgPLightCount, n);
    let mut i = 0i32;
    while i < n {
        let e = light_at(c, i);
        c.set_u8(e + 0x28, 0);
        c.set_float(e + 0xc, 1.0);
        c.set_float(e + 0x1c, 1.0);
        i += 1;
    }
}

pub fn sg_p_light_set_pos(c: &mut Ctx, idx: i32, mask: i32, x: f32, y: f32, z: f32) {
    let e = light_at(c, idx);
    if c.int(g_SgPLightCount) >= idx {
        if (mask & 1) != 0 {
            c.set_float(e, x);
        }
        if (mask & 2) != 0 {
            c.set_float(e + 0x4, y);
        }
        if (mask & 4) != 0 {
            c.set_float(e + 0x8, z);
        }
    }
}

pub fn sg_p_light_set_color(c: &mut Ctx, idx: i32, r: i32, g: i32, b: i32) {
    let e = light_at(c, idx);
    if c.int(g_SgPLightCount) >= idx {
        c.set_float(e + 0x10, fdiv(r as f32, 255.0));
        c.set_float(e + 0x14, fdiv(g as f32, 255.0));
        c.set_float(e + 0x18, fdiv(b as f32, 255.0));
    }
}

pub fn sg_p_light_get_pos(c: &mut Ctx, idx: i32, x: u32, y: u32, z: u32) {
    let e = light_at(c, idx);
    if c.int(g_SgPLightCount) >= idx {
        if x != 0 {
            let v = c.float(e);
            c.set_float(x, v);
        }
        if y != 0 {
            let v = c.float(e + 0x4);
            c.set_float(y, v);
        }
        if z != 0 {
            let v = c.float(e + 0x8);
            c.set_float(z, v);
        }
    }
}

pub fn sg_p_light_get_color(c: &mut Ctx, idx: i32, r: u32, g: u32, b: u32) {
    let e = light_at(c, idx);
    if c.int(g_SgPLightCount) >= idx {
        if r != 0 {
            let v = ftoi(fmul(c.float(e + 0x10), 255.0));
            c.set_int(r, v);
        }
        if g != 0 {
            let v = ftoi(fmul(c.float(e + 0x14), 255.0));
            c.set_int(g, v);
        }
        if b != 0 {
            let v = ftoi(fmul(c.float(e + 0x18), 255.0));
            c.set_int(b, v);
        }
    }
}

pub fn sg_p_light_set_enable(c: &mut Ctx, idx: i32, flag: i32) {
    if c.int(g_SgPLightCount) >= idx {
        let e = light_at(c, idx);
        c.set_u8(e + 0x28, flag as u8);
    }
}

pub fn sg_p_light_get_enable(c: &mut Ctx, idx: i32) -> i32 {
    if c.int(g_SgPLightCount) < idx {
        return 0;
    }
    let e = light_at(c, idx);
    c.i8(e + 0x28) as i32
}

pub fn sg_p_light_set_radius(c: &mut Ctx, idx: i32, v: f32) {
    if c.int(g_SgPLightCount) >= idx {
        let e = light_at(c, idx);
        c.set_float(e + 0x20, v);
    }
}

pub fn sg_p_light_get_radius(c: &mut Ctx, idx: i32) -> f32 {
    if c.int(g_SgPLightCount) < idx {
        return 0.0;
    }
    let e = light_at(c, idx);
    c.float(e + 0x20)
}

pub fn sg_p_light_set_attenuation(c: &mut Ctx, idx: i32, v: f32) {
    if c.int(g_SgPLightCount) >= idx {
        let e = light_at(c, idx);
        c.set_float(e + 0x24, v);
    }
}

pub fn sg_p_light_get_attenuation(c: &mut Ctx, idx: i32) -> f32 {
    if c.int(g_SgPLightCount) < idx {
        return 0.0;
    }
    let e = light_at(c, idx);
    c.float(e + 0x24)
}

pub fn sg_p_light_set_light(c: &mut Ctx, idx: i32, v: i32) {
    if c.int(g_SgPLightCount) >= idx {
        let e = light_at(c, idx);
        c.set_u8(e + 0x29, v as u8);
    }
}

pub fn sg_p_light_get_light(c: &mut Ctx, idx: i32) -> i32 {
    if c.int(g_SgPLightCount) < idx {
        return 0;
    }
    let e = light_at(c, idx);
    c.i8(e + 0x29) as i32
}

pub fn sg_p_light_define(c: &mut Ctx, idx: i32, x: f32, y: f32, z: f32, w: f32, r: i32, g: i32, b: i32, light: i32) {
    if c.int(g_SgPLightCount) >= idx {
        sg_p_light_set_pos(c, idx, 7, x, y, z);
        sg_p_light_set_color(c, idx, r, g, b);
        sg_p_light_set_radius(c, idx, w);
        sg_p_light_set_light(c, idx, light);
        sg_p_light_set_attenuation(c, idx, 2.0);
        sg_p_light_set_enable(c, idx, 1);
    }
}

pub fn ch_p_light_set_enable(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u8(chr + 0x194, v as u8);
}

pub fn ch_p_light_get_enable(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + 0x194)
}

pub fn ch_p_light_set_enable_mask(c: &mut Ctx, chr: u32, val: i32, mask: i32) {
    let cur = c.u8(chr + 0x194) as i32;
    c.set_u8(chr + 0x194, ((cur & !mask) | val) as u8);
}

pub fn ch_p_light_calc(c: &mut Ctx, chr: u32) {
    for i in 0..4u32 {
        let row = chr.wrapping_add(i.wrapping_mul(16));
        c.set_float(row + 0x380 + 0x8, 0.0);
        c.set_float(row + 0x380 + 0x4, 0.0);
        c.set_float(row + 0x380, 0.0);
        c.set_float(row + 0x380 + 0xc, 1.0);
        c.set_float(row + 0x3c0 + 0x8, 0.0);
        c.set_float(row + 0x3c0 + 0x4, 0.0);
        c.set_float(row + 0x3c0, 0.0);
        c.set_float(row + 0x3c0 + 0xc, 1.0);
    }
    let count = c.int(g_SgPLightCount);
    for i in 0..count {
        let pl = light_at(c, i);
        if c.i8(pl + 0x28) == 0 {
            continue;
        }
        let v = [
            fsub(c.float(chr + 0x6d0), c.float(pl)),
            fsub(c.float(chr + 0x6d4), c.float(pl + 0x4)),
            fsub(c.float(chr + 0x6d8), c.float(pl + 0x8)),
        ];
        let sum = fadd(fadd(fmul(v[0], v[0]), fmul(v[1], v[1])), fmul(v[2], v[2]));
        let d: f32 = call::<f32>(c, F_sqrtf, &[sum.into()]);
        let radius = c.float(pl + 0x20);
        let mut att = fsub(radius, d);
        if flt(att, 0.0) {
            continue;
        }
        let attenuation = c.float(pl + 0x24);
        if !feq(attenuation, 0.0) {
            let base = fsub(1.0, fdiv(att, radius)) as f64;
            att = (1.0 - base.powf(attenuation as f64)) as f32;
        } else {
            att = 1.0;
        }
        let idx = c.i8(pl + 0x29) as i32;
        let offset = (idx as u32).wrapping_mul(16);
        let cb = chr.wrapping_add(0x380).wrapping_add(offset);
        let db = chr.wrapping_add(0x3c0).wrapping_add(offset);
        for k in 0..3u32 {
            let cur = c.float(cb + k * 4);
            let add = fmul(c.float(pl + 0x10 + k * 4), att);
            c.set_float(cb + k * 4, fadd(cur, add));
        }
        for k in 0..3u32 {
            let cur = c.float(db + k * 4);
            let add = fmul(v[k as usize], att);
            c.set_float(db + k * 4, fadd(cur, add));
        }
    }
}

game! {
    F_Sg_PLightResetList => sg_p_light_reset_list();
    F_Sg_PLightFreeAll => sg_p_light_free_all();
    F_Sg_PLightDispose => sg_p_light_dispose();
    F_Sg_PLightAllocate => sg_p_light_allocate(i32);
    F_Sg_PLightSetPos => sg_p_light_set_pos(i32, i32, f32, f32, f32);
    F_Sg_PLightSetColor => sg_p_light_set_color(i32, i32, i32, i32);
    F_Sg_PLightGetPos => sg_p_light_get_pos(i32, u32, u32, u32);
    F_Sg_PLightGetColor => sg_p_light_get_color(i32, u32, u32, u32);
    F_Sg_PLightSetEnable => sg_p_light_set_enable(i32, i32);
    F_Sg_PLightGetEnable => sg_p_light_get_enable(i32) -> i32;
    F_Sg_PLightSetRadius => sg_p_light_set_radius(i32, f32);
    F_Sg_PLightGetRadius => sg_p_light_get_radius(i32) -> f32;
    F_Sg_PLightSetAttenuation => sg_p_light_set_attenuation(i32, f32);
    F_Sg_PLightGetAttenuation => sg_p_light_get_attenuation(i32) -> f32;
    F_Sg_PLightSetLight => sg_p_light_set_light(i32, i32);
    F_Sg_PLightGetLight => sg_p_light_get_light(i32) -> i32;
    F_Sg_PLightDefine => sg_p_light_define(i32, f32, f32, f32, f32, i32, i32, i32, i32);
    F_Ch_PLightSetEnable => ch_p_light_set_enable(u32, i32);
    F_Ch_PLightGetEnable => ch_p_light_get_enable(u32) -> i8;
    F_Ch_PLightSetEnableMask => ch_p_light_set_enable_mask(u32, i32, i32);
    F_Ch_PLightCalc => ch_p_light_calc(u32);
}
