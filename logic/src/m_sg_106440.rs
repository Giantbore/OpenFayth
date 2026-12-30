//! Light setup of the game: light colors and directions, their Vu0 matrices, and the lights of a character.
use crate::prelude::*;

/// Address of `func_20271A0` (its name gives the address; no F_ constant exists for it).
const FUNC_20271A0: u32 = 0x020271a0;

/// Offsets of the fields used of the character light structure.
mod light_chr {
    pub const B194: u32 = 0x194;
    pub const V380: u32 = 0x380;
    pub const V390: u32 = 0x390;
    pub const V3A0: u32 = 0x3a0;
    pub const V3B0: u32 = 0x3b0;
    pub const V3C0: u32 = 0x3c0;
    pub const V3D0: u32 = 0x3d0;
    pub const V3E0: u32 = 0x3e0;
}

/// Copies a ChrVector (4 floats) from `src` to `dst`.
fn copy_vec(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..4u32 {
        let w = c.word(src + k * 4);
        c.set_word(dst + k * 4, w);
    }
}

pub fn sg_light_get_color_matrix_ptr(_c: &mut Ctx) -> u32 {
    g_SgLightColorMatrix
}

pub fn sg_light_get_normal_matrix_ptr(_c: &mut Ctx) -> u32 {
    g_SgLightDirMatrix
}

pub fn sg_get_light_color_matrix(_c: &mut Ctx) -> u32 {
    g_SgLightColorMatrix
}

pub fn sg_get_light_dir_matrix(_c: &mut Ctx) -> u32 {
    g_SgLightDirMatrix
}

pub fn sg_get_light_pos(c: &mut Ctx, _unused: i32, dst: u32) -> u32 {
    if dst != 0 {
        copy_vec(c, dst, g_SgLightDir0);
    }
    g_SgLightDir0
}

pub fn sg_init_light(c: &mut Ctx) {
    call::<()>(c, F_sceVu0LightColorMatrix, &[g_SgLightColorMatrix.into(), g_SgLightColor0.into(), g_SgLightColor1.into(), g_SgLightColor2.into(), g_SgLightAmbientColor.into()]);
    call::<()>(c, F_sceVu0NormalLightMatrix, &[g_SgLightDirMatrix.into(), g_SgLightDir0.into(), g_SgLightDir1.into(), g_SgLightDir2.into()]);
}

pub fn sg_light_set_dir(c: &mut Ctx, i: i32, v: u32) {
    match i {
        0 => copy_vec(c, g_SgLightDir0, v),
        1 => copy_vec(c, g_SgLightDir1, v),
        2 => copy_vec(c, g_SgLightDir2, v),
        _ => {}
    }
    call::<()>(c, F_sceVu0NormalLightMatrix, &[g_SgLightDirMatrix.into(), g_SgLightDir0.into(), g_SgLightDir1.into(), g_SgLightDir2.into()]);
}

pub fn sg_light_get_dir(c: &mut Ctx, i: i32, v: u32) {
    match i {
        0 => copy_vec(c, v, g_SgLightDir0),
        1 => copy_vec(c, v, g_SgLightDir1),
        2 => copy_vec(c, v, g_SgLightDir2),
        _ => {}
    }
}

pub fn sg_light_set_color(c: &mut Ctx, i: i32, v: u32) {
    match i {
        0 => copy_vec(c, g_SgLightColor0, v),
        1 => copy_vec(c, g_SgLightColor1, v),
        2 => copy_vec(c, g_SgLightColor2, v),
        3 => copy_vec(c, g_SgLightAmbientColor, v),
        _ => {}
    }
    call::<()>(c, F_sceVu0LightColorMatrix, &[g_SgLightColorMatrix.into(), g_SgLightColor0.into(), g_SgLightColor1.into(), g_SgLightColor2.into(), g_SgLightAmbientColor.into()]);
}

pub fn sg_light_get_color(c: &mut Ctx, i: i32, v: u32) {
    match i {
        0 => copy_vec(c, v, g_SgLightColor0),
        1 => copy_vec(c, v, g_SgLightColor1),
        2 => copy_vec(c, v, g_SgLightColor2),
        3 => copy_vec(c, v, g_SgLightAmbientColor),
        _ => {}
    }
}

pub fn sg_light_set_color_rgb(c: &mut Ctx, a: i32, x: f32, y: f32, z: f32) {
    with_stack(c, 16, |c, v| {
        c.set_float(v, x);
        c.set_float(v + 4, y);
        c.set_float(v + 8, z);
        c.set_float(v + 12, 0.0);
        sg_light_set_color(c, a, v);
    });
}

pub fn sg_light_set_dir_xyz(c: &mut Ctx, a: i32, x: f32, y: f32, z: f32) {
    with_stack(c, 16, |c, v| {
        c.set_float(v, x);
        c.set_float(v + 4, y);
        c.set_float(v + 8, z);
        c.set_float(v + 12, 0.0);
        sg_light_set_dir(c, a, v);
    });
}

pub fn sg_light_set_dir_xyz2(c: &mut Ctx, a: i32, x: f32, y: f32, z: f32) {
    with_stack(c, 16, |c, v| {
        c.set_float(v, x);
        c.set_float(v + 4, y);
        c.set_float(v + 8, z);
        c.set_float(v + 12, 0.0);
        sg_light_set_dir(c, a, v);
    });
}

pub fn sg_light_set_chr(c: &mut Ctx, p: u32) {
    let f = c.i8(p + light_chr::B194) as i32;
    with_stack(c, 64, |c, v| {
        let (v0, v1, v2, v3) = (v, v + 16, v + 32, v + 48);
        copy_vec(c, v0, if f & 1 != 0 { p + light_chr::V3C0 } else { g_SgLightDir0 });
        copy_vec(c, v1, if f & 2 != 0 { p + light_chr::V3D0 } else { g_SgLightDir1 });
        copy_vec(c, v2, if f & 4 != 0 { p + light_chr::V3E0 } else { g_SgLightDir2 });
        call::<()>(c, F_sceVu0NormalLightMatrix, &[g_SgLightDirMatrix.into(), v0.into(), v1.into(), v2.into()]);
        copy_vec(c, v0, if f & 1 != 0 { p + light_chr::V380 } else { g_SgLightColor0 });
        copy_vec(c, v1, if f & 2 != 0 { p + light_chr::V390 } else { g_SgLightColor1 });
        copy_vec(c, v2, if f & 4 != 0 { p + light_chr::V3A0 } else { g_SgLightColor2 });
        copy_vec(c, v3, if f & 8 != 0 { p + light_chr::V3B0 } else { g_SgLightAmbientColor });
        call::<()>(c, F_sceVu0LightColorMatrix, &[g_SgLightColorMatrix.into(), v0.into(), v1.into(), v2.into(), v3.into()]);
    });
}

/// Degrees to radians, wrapped into [-pi, pi], in single precision.
fn sg_106440_deg2rad(deg: f32) -> f32 {
    let mut rad = fdiv(fmul(deg, 3.141592), 180.0);
    while flt(3.141592, rad) {
        rad = fsub(rad, fmul(3.141592, 2.0));
    }
    while flt(rad, -3.141592) {
        rad = fadd(rad, fmul(3.141592, 2.0));
    }
    rad
}

pub fn light_set(c: &mut Ctx, idx: i32, r: i32, g: i32, b: i32, a: i32, e: i32) {
    with_stack(c, 16, |c, v| {
        c.set_float(v, fdiv(r as f32, 255.0));
        c.set_float(v + 4, fdiv(g as f32, 255.0));
        c.set_float(v + 8, fdiv(b as f32, 255.0));
        sg_light_set_color(c, idx, v);
        let fe = e as f32;
        let fa = a as f32;
        let s_e = call::<f32>(c, F_sinf, &[sg_106440_deg2rad(fe).into()]);
        c.set_float(v + 4, s_e);
        let s_a = call::<f32>(c, F_sinf, &[sg_106440_deg2rad(fa).into()]);
        let c_e = call::<f32>(c, F_cosf, &[sg_106440_deg2rad(fe).into()]);
        c.set_float(v, fmul(s_a, c_e));
        let c_a = call::<f32>(c, F_cosf, &[sg_106440_deg2rad(fa).into()]);
        let c_e2 = call::<f32>(c, F_cosf, &[sg_106440_deg2rad(fe).into()]);
        c.set_float(v + 8, fmul(c_a, c_e2));
        sg_light_set_dir(c, idx, v);
        if c.i8(ffx_debugmode) != 0 {
            call::<()>(c, FUNC_20271A0, &[idx.into(), r.into(), g.into(), b.into(), a.into(), e.into()]);
        }
    });
}

game! {
    F_Sg_LightGetColorMatrixPtr => sg_light_get_color_matrix_ptr() -> u32;
    F_Sg_LightGetNormalMatrixPtr => sg_light_get_normal_matrix_ptr() -> u32;
    F_Sg_GetLightColorMatrix => sg_get_light_color_matrix() -> u32;
    F_Sg_GetLightDirMatrix => sg_get_light_dir_matrix() -> u32;
    F_Sg_GetLightPos => sg_get_light_pos(i32, u32) -> u32;
    F_Sg_InitLight => sg_init_light();
    F_Sg_LightSetDir => sg_light_set_dir(i32, u32);
    F_Sg_LightGetDir => sg_light_get_dir(i32, u32);
    F_Sg_LightSetColor => sg_light_set_color(i32, u32);
    F_Sg_LightGetColor => sg_light_get_color(i32, u32);
    F_Sg_LightSetColorRGB => sg_light_set_color_rgb(i32, f32, f32, f32);
    F_Sg_LightSetDirXYZ => sg_light_set_dir_xyz(i32, f32, f32, f32);
    F_Sg_LightSetDirXYZ2 => sg_light_set_dir_xyz2(i32, f32, f32, f32);
    F_Sg_LightSetChr => sg_light_set_chr(u32);
    F_Light_Set => light_set(i32, i32, i32, i32, i32, i32);
}
