//! Native script functions 0x8034-0x803d: FP group display and restart, and the fog parameters (get and set).
use crate::prelude::*;

pub fn native_8034_fp_disp_debug(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> i32 {
    call::<()>(c, F_pppFpDispDebug_thunk, &[]);
    1
}

pub fn native_8035_fp_run_group(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if on != 0 {
        call::<()>(c, F_Fp_RestartGroup, &[(id as u16).into()]);
    } else {
        call::<()>(c, F_Fp_EndGroup, &[(id as u16).into()]);
    }
    on
}

pub fn native_8036_fp_show_group(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if on != 0 {
        call::<()>(c, F_pppFpGroupDispOn, &[(id as u16).into()]);
    } else {
        call::<()>(c, F_pppFpGroupDispOff, &[(id as u16).into()]);
    }
    on
}

pub fn native_8037_fog_set_params(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_yiSetFogParam, &[f0.into(), f1.into(), f2.into()]);
    1
}

pub fn native_8038_fog_set_param0(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_yiGetFogParam, &[p.into(), (p + 4).into(), (p + 8).into()]);
        let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
        let y = c.float(p + 4);
        let z = c.float(p + 8);
        call::<()>(c, F_yiSetFogParam, &[x.into(), y.into(), z.into()]);
        1
    })
}

pub fn native_8039_fog_get_param0(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> f32 {
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_yiGetFogParam, &[p.into(), (p + 4).into(), (p + 8).into()]);
        c.float(p)
    })
}

pub fn native_803a_fog_set_param1(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_yiGetFogParam, &[p.into(), (p + 4).into(), (p + 8).into()]);
        let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
        let x = c.float(p);
        let z = c.float(p + 8);
        call::<()>(c, F_yiSetFogParam, &[x.into(), y.into(), z.into()]);
        1
    })
}

pub fn native_803b_fog_get_param1(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> f32 {
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_yiGetFogParam, &[p.into(), (p + 4).into(), (p + 8).into()]);
        c.float(p + 4)
    })
}

pub fn native_803c_fog_set_param2(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_yiGetFogParam, &[p.into(), (p + 4).into(), (p + 8).into()]);
        let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
        let x = c.float(p);
        let y = c.float(p + 4);
        call::<()>(c, F_yiSetFogParam, &[x.into(), y.into(), z.into()]);
        1
    })
}

pub fn native_803d_fog_get_param2(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> f32 {
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_yiGetFogParam, &[p.into(), (p + 4).into(), (p + 8).into()]);
        c.float(p + 8)
    })
}

game! {
    F_Native_8034_FpDispDebug => native_8034_fp_disp_debug(u32, u32, u32) -> i32;
    F_Native_8035_FpRunGroup => native_8035_fp_run_group(u32, u32, u32) -> i32;
    F_Native_8036_FpShowGroup => native_8036_fp_show_group(u32, u32, u32) -> i32;
    F_Native_8037_FogSetParams => native_8037_fog_set_params(u32, u32, u32) -> i32;
    F_Native_8038_FogSetParam0 => native_8038_fog_set_param0(u32, u32, u32) -> i32;
    F_Native_8039_FogGetParam0 => native_8039_fog_get_param0(u32, u32, u32) -> f32;
    F_Native_803a_FogSetParam1 => native_803a_fog_set_param1(u32, u32, u32) -> i32;
    F_Native_803b_FogGetParam1 => native_803b_fog_get_param1(u32, u32, u32) -> f32;
    F_Native_803c_FogSetParam2 => native_803c_fog_set_param2(u32, u32, u32) -> i32;
    F_Native_803d_FogGetParam2 => native_803d_fog_get_param2(u32, u32, u32) -> f32;
}
