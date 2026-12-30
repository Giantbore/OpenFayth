//! Chr wind and cloth settings: global and per-character wind, cloth flags and cloth globals.
use crate::prelude::*;

mod chr {
    pub const ID: u32 = 0x0;
    pub const FLAGS: u32 = 0x1a0;
    pub const VM_SEQUENCE: u32 = 0x738;
    pub const WIND_DIR_H: u32 = 0x810;
    pub const WIND_DIR_V: u32 = 0x814;
    pub const WIND_SPEED: u32 = 0x818;
    pub const CLOTH_FAST: u32 = 0x81c;
    pub const CLOTH_FAST_REPEAT: u32 = 0x81e;
    pub const FLAGS2: u32 = 0x828;
    pub const F828: u32 = 0x828;
}

/// Address of the float global D_0057F640.
const D_0057F640: u32 = 0x0057f640;

pub fn ch_cloth_reset(c: &mut Ctx, a: u32) {
    call::<()>(c, F_Ch_ReserveCalcNorm2, &[a.into()]);
    call::<()>(c, F_Ch_ClothReset2, &[a.into()]);
}

pub fn func_001148e0(c: &mut Ctx, v: f32) {
    c.set_float(D_0057F640, v);
}

pub fn sg_global_set_wind(c: &mut Ctx, x: f32, y: f32, z: f32) {
    c.set_float(g_SgWindDirH, y);
    c.set_float(g_SgWindDirV, z);
    c.set_float(g_SgWindSpeed, x);
}

pub fn sg_global_get_wind(c: &mut Ctx, x: u32, y: u32, z: u32) {
    if y != 0 {
        let v = c.float(g_SgWindDirH);
        c.set_float(y, v);
    }
    if z != 0 {
        let v = c.float(g_SgWindDirV);
        c.set_float(z, v);
    }
    if x != 0 {
        let v = c.float(g_SgWindSpeed);
        c.set_float(x, v);
    }
}

pub fn sg_global_init_wind(c: &mut Ctx) {
    c.set_float(g_SgWindDirH, 0.0);
    c.set_float(g_SgWindDirV, 0.0);
    c.set_float(g_SgWindSpeed, 0.01);
}

pub fn ch_wind_set_enable(c: &mut Ctx, chr: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS);
    let raw = (raw & !(1u64 << 33)) | (((v & 1) as u64) << 33);
    c.set_long(chr + chr::FLAGS, raw);
}

pub fn ch_wind_get_enable(c: &mut Ctx, chr: u32) -> i32 {
    ((c.long(chr + chr::FLAGS) >> 33) as i32) & 1
}

pub fn ch_wind_set(c: &mut Ctx, chr: u32, x: f32, y: f32, z: f32) {
    c.set_float(chr + chr::WIND_DIR_H, y);
    c.set_float(chr + chr::WIND_DIR_V, z);
    c.set_float(chr + chr::WIND_SPEED, x);
    ch_wind_set_enable(c, chr, 1);
}

pub fn ch_wind_get(c: &mut Ctx, chr: u32, x: u32, y: u32, z: u32) {
    if y != 0 {
        let v = c.float(chr + chr::WIND_DIR_H);
        c.set_float(y, v);
    }
    if z != 0 {
        let v = c.float(chr + chr::WIND_DIR_V);
        c.set_float(z, v);
    }
    if x != 0 {
        let v = c.float(chr + chr::WIND_SPEED);
        c.set_float(x, v);
    }
}

pub fn ch_cloth_set_fast(c: &mut Ctx, chr: u32) {
    c.set_u16(chr + chr::CLOTH_FAST, 1);
    c.set_float(chr + chr::F828, 0.0);
    let id = c.u16(chr + chr::ID);
    match id {
        7 | 107 => c.set_u16(chr + chr::CLOTH_FAST_REPEAT, 20),
        2 | 3 | 45 | 102 | 103 => {
            c.set_u16(chr + chr::CLOTH_FAST_REPEAT, 10);
            c.set_float(chr + chr::F828, 2.0);
        }
        6 | 106 => c.set_u16(chr + chr::CLOTH_FAST_REPEAT, 15),
        1 | 4 | 44 | 101 | 104 | 122 => c.set_u16(chr + chr::CLOTH_FAST_REPEAT, 10),
        _ => c.set_u16(chr + chr::CLOTH_FAST_REPEAT, 1),
    }
}

pub fn ch_cloth_set_atari_jimen_check(c: &mut Ctx, chr: u32) {
    let flags = c.long(chr + chr::FLAGS2) & !(1u64 << 35);
    c.set_long(chr + chr::FLAGS2, flags);
    let id = c.u16(chr + chr::ID);
    if id == 2 || id == 0x66 {
        let seq = c.int(chr + chr::VM_SEQUENCE);
        match seq {
            0x2113d | 0x2113e | 0x2113f | 0x6610cc => {
                let flags = c.long(chr + chr::FLAGS2) | (1u64 << 35);
                c.set_long(chr + chr::FLAGS2, flags);
            }
            _ => {}
        }
    }
}

pub fn ch_cloth_set_para_edit(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrClothParaEdit, v as u8);
}

pub fn ch_cloth_get_para_edit(c: &mut Ctx) -> i8 {
    c.i8(g_ChrClothParaEdit)
}

pub fn ch_cloth_set_y(c: &mut Ctx, v: f32) {
    c.set_float(g_ChrClothY, v);
}

pub fn ch_cloth_set_xz(c: &mut Ctx, v: f32) {
    c.set_float(g_ChrClothXZ, v);
}

pub fn ch_cloth_enable_grav(c: &mut Ctx, chr: u32, v: i32) {
    let w = c.long(chr + chr::FLAGS2);
    let w = (w & !(1u64 << 32)) | (((v & 1) as u64) << 32);
    c.set_long(chr + chr::FLAGS2, w);
}

game! {
    F_Ch_ClothReset => ch_cloth_reset(u32);
    F_func_001148E0 => func_001148e0(f32);
    F_Sg_GlobalSetWind => sg_global_set_wind(f32, f32, f32);
    F_Sg_GlobalGetWind => sg_global_get_wind(u32, u32, u32);
    F_Sg_GlobalInitWind => sg_global_init_wind();
    F_Ch_WindSetEnable => ch_wind_set_enable(u32, i32);
    F_Ch_WindGetEnable => ch_wind_get_enable(u32) -> i32;
    F_Ch_WindSet => ch_wind_set(u32, f32, f32, f32);
    F_Ch_WindGet => ch_wind_get(u32, u32, u32, u32);
    F_Ch_ClothSetFast => ch_cloth_set_fast(u32);
    F_Ch_ClothSetAtariJimenCheck => ch_cloth_set_atari_jimen_check(u32);
    F_Ch_ClothSetParaEdit => ch_cloth_set_para_edit(i8);
    F_Ch_ClothGetParaEdit => ch_cloth_get_para_edit() -> i8;
    F_Ch_ClothSetY => ch_cloth_set_y(f32);
    F_Ch_ClothSetXZ => ch_cloth_set_xz(f32);
    F_Ch_ClothEnableGrav => ch_cloth_enable_grav(u32, i32);
}
