//! Atel natives for point light, camera follow, wind, map alpha, and memory/debug helpers.
use crate::prelude::*;

pub fn native_402e_p_light_set_light(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_PLightSetLight, &[v2.into(), v1.into()]);
    0
}

pub fn native_402f_p_light_get_light(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Sg_PLightGetLight, &[v.into()])
}

pub fn native_4030_set_camera_follow(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_SetPlayerCameraFollowBit1, &[v.into()]);
    0
}

pub fn native_4031_get_camera_follow(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_Sg_GetPlayerCameraFollowBit1, &[])
}

pub fn native_4032_p_light_set_attenuation(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_PLightSetAttenuation, &[r2.into(), r1.into()]);
    0
}

pub fn native_4033_p_light_get_attenuation(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Sg_PLightGetAttenuation, &[v.into()])
}

pub fn native_4034_set_map_alpha_fast(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_SetMapAlphaFast, &[v.into()]);
    0.0
}

pub fn native_4035_get_map_alpha_dropped(c: &mut Ctx) -> f32 {
    call::<i32>(c, F_Sg_GetMapAlphaFast, &[]) as i8 as f32
}

pub fn native_4036_global_set_wind(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r2: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r3: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_GlobalSetWind, &[r3.into(), r2.into(), r1.into()]);
    0
}

pub fn native_4037_global_get_wind(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_GlobalGetWind, &[v3.into(), v2.into(), v1.into()]);
    0
}

pub fn native_4038_mem_dump(c: &mut Ctx) -> i32 {
    /* no argument in the original: $a0 still holds the actor, which selects heap 0 */
    call::<()>(c, F_Sg_MemDump, &[]);
    0
}

pub fn native_4039_acc_set_clear(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v4: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_AccSetClear, &[v4.into(), v3.into(), v2.into(), v1.into()]);
    0.0
}

game! {
    F_Native_402e_PLightSetLight => native_402e_p_light_set_light(u32, u32, u32) -> i32;
    F_Native_402f_PLightGetLight => native_402f_p_light_get_light(u32, u32, u32) -> i32;
    F_Native_4030_SetCameraFollow => native_4030_set_camera_follow(u32, u32, u32) -> i32;
    F_Native_4031_GetCameraFollow => native_4031_get_camera_follow() -> i32;
    F_Native_4032_PLightSetAttenuation => native_4032_p_light_set_attenuation(u32, u32, u32) -> i32;
    F_Native_4033_PLightGetAttenuation => native_4033_p_light_get_attenuation(u32, u32, u32) -> f32;
    F_Native_4034_SetMapAlphaFast => native_4034_set_map_alpha_fast(u32, u32, u32) -> f32;
    F_Native_4035_GetMapAlphaDropped => native_4035_get_map_alpha_dropped() -> f32;
    F_Native_4036_GlobalSetWind => native_4036_global_set_wind(u32, u32, u32) -> i32;
    F_Native_4037_GlobalGetWind => native_4037_global_get_wind(u32, u32, u32) -> i32;
    F_Native_4038_MemDump => native_4038_mem_dump() -> i32;
    F_Native_4039_AccSetClear => native_4039_acc_set_clear(u32, u32, u32) -> f32;
}
