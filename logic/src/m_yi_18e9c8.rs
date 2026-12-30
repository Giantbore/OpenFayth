//! Atel native script commands (0x8058-0x806a): field sticks, palettes, render parameters, sea wave and map part animation.
use crate::prelude::*;

pub fn native_8058_fp_set_stick_chr(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let bind = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let handle = call::<u32>(c, F_AtelGetCharHandleFromBindPC, &[bind.into()]);
    call::<()>(c, F_pppFpSetStickChr, &[x.into(), handle.into(), y.into()]);
    1
}

pub fn native_8059_fp_set_stick_map(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let object = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppFpSetStickMap, &[x.into(), object.into()]);
    1
}

pub fn native_805a_fp_reset_stick(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppFpResetStick, &[id.into()]);
    1
}

pub fn native_805b_fp_set_stick_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let mut v = [0f32; 3];
    v[0] = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    v[1] = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    v[2] = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    with_stack(c, 12, |c, p| {
        c.set_float(p, v[0]);
        c.set_float(p + 4, v[1]);
        c.set_float(p + 8, v[2]);
        call::<()>(c, F_pppFpSetStickPos, &[id.into(), p.into()]);
    });
    1
}

pub fn native_805c_video_at_end_set(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    if call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0 {
        call::<()>(c, F_Yn_SeaWaveOn, &[]);
    } else {
        call::<()>(c, F_Yn_SeaWaveOff, &[]);
    }
    1
}

pub fn native_805d_map_part_anime_reset_all(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let mut i: i32 = 0;
    call::<()>(c, F_pppFpRestartAll, &[]);
    while i < call::<i32>(c, F_Yn_MapPartCount, &[]) {
        call::<()>(c, F_Yn_MapPartAnimeSetFrame, &[i.into(), 0i32.into()]);
        i += 1;
    }
    1
}

pub fn native_805e_guide_set_map_no(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_GuideMapSetMapNo, &[v.into()]);
    1
}

pub fn native_805f_fp_free(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppFpIDfree, &[(id as u16).into()]);
    1
}

pub fn native_8060_fp_group_force_off(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppFpGrpForceOff, &[(id as u16).into()]);
    1
}

pub fn native_8061_render_set_param(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_yiSetRenderParam, &[v.into()]);
    1
}

pub fn native_8062_render_param_off(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<()>(c, F_YiRenderStatus_clearBit8, &[]);
    1
}

pub fn native_8063_set_field_vec4(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_yiSetPaletteHsv, &[f0.into(), f1.into(), f2.into(), f3.into()]);
    1
}

pub fn native_8064_set_field_vec6(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let f5 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_yiSetPaletteMulAdd, &[f0.into(), f1.into(), f2.into(), f3.into(), f4.into(), f5.into()]);
    1
}

pub fn native_8065_check_dobj(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_yiCheckDObj, &[v.into()])
}

pub fn native_8066_fp_stop_status(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppSetUpdatePaused, &[v.into()]);
    1
}

pub fn native_8067_f_pm173_start(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let n3 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_FPm173Start, &[n0.into(), n1.into(), n2.into(), n3.into()]);
    1
}

pub fn native_8068_fp_m173_end(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<()>(c, F_Yn_FPm173End, &[]);
    1
}

pub fn native_8069_fp_set_stick_dobj(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let object = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppFpSetStickMapDObj, &[x.into(), object.into()]);
    1
}

pub fn native_806a_bg_set_chadist_enable(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_SetChadistEnable, &[v.into()]);
    1
}

game! {
    F_Native_8058_FpSetStickChr => native_8058_fp_set_stick_chr(u32, u32, u32) -> i32;
    F_Native_8059_FpSetStickMap => native_8059_fp_set_stick_map(u32, u32, u32) -> i32;
    F_Native_805a_FpResetStick => native_805a_fp_reset_stick(u32, u32, u32) -> i32;
    F_Native_805b_FpSetStickPos => native_805b_fp_set_stick_pos(u32, u32, u32) -> i32;
    F_Native_805c_VideoAtEndSet => native_805c_video_at_end_set(u32, u32, u32) -> i32;
    F_Native_805d_MapPartAnimeResetAll => native_805d_map_part_anime_reset_all(u32, u32, u32) -> i32;
    F_Native_805e_GuideSetMapNo => native_805e_guide_set_map_no(u32, u32, u32) -> i32;
    F_Native_805f_FpFree => native_805f_fp_free(u32, u32, u32) -> i32;
    F_Native_8060_FpGroupForceOff => native_8060_fp_group_force_off(u32, u32, u32) -> i32;
    F_Native_8061_RenderSetParam => native_8061_render_set_param(u32, u32, u32) -> i32;
    F_Native_8062_RenderParamOff => native_8062_render_param_off(u32, u32, u32) -> i32;
    F_Native_8063_SetFieldVec4 => native_8063_set_field_vec4(u32, u32, u32) -> i32;
    F_Native_8064_SetFieldVec6 => native_8064_set_field_vec6(u32, u32, u32) -> i32;
    F_Native_8065_CheckDobj => native_8065_check_dobj(u32, u32, u32) -> i32;
    F_Native_8066_FpStopStatus => native_8066_fp_stop_status(u32, u32, u32) -> i32;
    F_Native_8067_FPm173Start => native_8067_f_pm173_start(u32, u32, u32) -> i32;
    F_Native_8068_FpM173End => native_8068_fp_m173_end(u32, u32, u32) -> i32;
    F_Native_8069_FpSetStickDobj => native_8069_fp_set_stick_dobj(u32, u32, u32) -> i32;
    F_Native_806a_BgSetChadistEnable => native_806a_bg_set_chadist_enable(u32, u32, u32) -> i32;
}
