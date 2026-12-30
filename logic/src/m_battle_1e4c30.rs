//! Accessors for the battle effect camera buffer (16 float and word entries, index-checked).
use crate::prelude::*;

pub fn ms_effect_set_camera_buf_float(c: &mut Ctx, i: u32, v: f32) {
    if i < 16 {
        c.set_float(g_BtlEffectCameraFloats.wrapping_add(i.wrapping_mul(4)), v);
    }
}

pub fn ms_effect_get_camera_buf_float(c: &mut Ctx, i: u32) -> f32 {
    let mut r = 0.0f32;
    if i < 16 {
        r = c.float(g_BtlEffectCameraFloats.wrapping_add(i.wrapping_mul(4)));
    }
    r
}

pub fn ms_effect_set_camera_buf(c: &mut Ctx, i: u32, v: i32) {
    if i < 16 {
        c.set_int(g_BtlEffectCameraWords.wrapping_add(i.wrapping_mul(4)), v);
    }
}

pub fn ms_effect_get_camera_buf(c: &mut Ctx, i: u32) -> i32 {
    let mut r = 0i32;
    if i < 16 {
        r = c.int(g_BtlEffectCameraWords.wrapping_add(i.wrapping_mul(4)));
    }
    r
}

game! {
    F_MsEffectSetCameraBufFloat => ms_effect_set_camera_buf_float(u32, f32);
    F_MsEffectGetCameraBufFloat => ms_effect_get_camera_buf_float(u32) -> f32;
    F_MsEffectSetCameraBuf => ms_effect_set_camera_buf(u32, i32);
    F_MsEffectGetCameraBuf => ms_effect_get_camera_buf(u32) -> i32;
}
