//! ATEL script natives: facing and distance tests, spline and polar helpers, variable slots, frame waits.
use crate::prelude::*;

mod ev_state {
    pub const PAIRS_1A4: u32 = 0x1a4;
}

mod pair32 {
    pub const W0: u32 = 0x0;
    pub const W4: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

fn pop_f(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

fn pop_i(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn clamp8(i: i32) -> i32 {
    if i >= 0 {
        if i > 7 { 7 } else { i }
    } else {
        0
    }
}

pub fn native_1015_facing_within(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f6 = pop_f(c, a, ctx);
    let f5 = pop_f(c, a, ctx);
    let f4 = pop_f(c, a, ctx);
    let f3 = pop_f(c, a, ctx);
    let f2 = pop_f(c, a, ctx);
    let f1 = pop_f(c, a, ctx);

    call::<i32>(c, F_Math_FacingWithin, &[f1.into(), f2.into(), f3.into(), f4.into(), f5.into(), f6.into()])
}

pub fn native_1016_in_radius(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let a0 = pop_f(c, a, ctx);
    let b0 = pop_f(c, a, ctx);
    let c0 = pop_f(c, a, ctx);
    let a1 = pop_f(c, a, ctx);
    let b1 = pop_f(c, a, ctx);
    let c1 = pop_f(c, a, ctx);

    let w = pop_f(c, a, ctx);
    call::<i32>(c, F_Math_InRadius, &[w.into(), fsub(c0, c1).into(), fsub(b0, b1).into(), fsub(a0, a1).into()])
}

pub fn native_1017_calc_spline(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let f = pop_f(c, a, ctx);
    let count = pop_i(c, a, ctx);
    let x = pop_i(c, a, ctx) as u32;
    let y = pop_i(c, a, ctx);

    let table = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), x.into()]);
    let values = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (y as u32).into()]);
    call::<()>(c, F_TkMtCalcSpline, &[values.into(), table.into(), count.into(), f.into()]);
    0.0
}

pub fn native_1018_polar_to_vector(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let z = pop_f(c, a, ctx);
    let y = pop_f(c, a, ctx);
    let x = pop_f(c, a, ctx);

    let operand = pop_i(c, a, ctx);
    let out = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (operand as u32).into()]);
    call::<()>(c, F_Math_PolarToVector, &[out.into(), x.into(), y.into(), z.into()]);
    0.0
}

pub fn native_1019_fabs(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    pop_f(c, a, ctx).abs()
}

pub fn native_101a_distance_xz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let x0 = pop_f(c, a, ctx);
    let z0 = pop_f(c, a, ctx);
    let x1 = pop_f(c, a, ctx);
    let z1 = pop_f(c, a, ctx);

    let x1 = fsub(x1, x0);
    let z1 = fsub(z1, z0);
    fsqrt(fadd(fmul(z1, z1), fmul(x1, x1)))
}

pub fn native_101b_distance_3d(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let x0 = pop_f(c, a, ctx);
    let y0 = pop_f(c, a, ctx);
    let z0 = pop_f(c, a, ctx);
    let x1 = pop_f(c, a, ctx);
    let y1 = pop_f(c, a, ctx);
    let z1 = pop_f(c, a, ctx);

    let x1 = fsub(x1, x0);
    let y1 = fsub(y1, y0);
    let z1 = fsub(z1, z0);
    fsqrt(fadd(fadd(fmul(z1, z1), fmul(y1, y1)), fmul(x1, x1)))
}

pub fn atel_set_var_slot_from_stack(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> u32 {
    let mut v = pop_i(c, a, ctx);
    let i = clamp8(pop_i(c, a, ctx));
    let state = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let p = state
        .wrapping_add(ev_state::PAIRS_1A4)
        .wrapping_add((i as u32).wrapping_mul(pair32::SIZE));

    if v != 0 {
        v = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (v as u32).into()]) as i32;
    }
    c.set_int(p.wrapping_add(pair32::W0), v);
    p
}

pub fn native_101c_set_var_slot(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let p = atel_set_var_slot_from_stack(c, a, op, ctx);
    c.set_int(p.wrapping_add(pair32::W4), 0);
    0
}

pub fn native_101d_set_var_slot(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let p = atel_set_var_slot_from_stack(c, a, op, ctx);
    c.set_int(p.wrapping_add(pair32::W4), 1);
    0
}

pub fn tk_get_build_date_string_b(_c: &mut Ctx) -> u32 {
    g_TkBuildDateStringB
}

pub fn native_005f_halt(_c: &mut Ctx) -> i32 {
    0
}

pub fn native_0000_wait_frames(c: &mut Ctx, a: u32, out: u32, ctx: u32) {
    let v = pop_i(c, a, ctx);
    c.set_int(out, v);
}

pub fn native_0000_wait_frames_poll(c: &mut Ctx, _unused: i32, p: u32) -> i32 {
    let v = c.int(p).wrapping_sub(1);
    c.set_int(p, v);
    (v < 1) as i32
}

game! {
    F_Native_1015_FacingWithin => native_1015_facing_within(u32, u32, u32) -> i32;
    F_Native_1016_InRadius => native_1016_in_radius(u32, u32, u32) -> i32;
    F_Native_1017_CalcSpline => native_1017_calc_spline(u32, u32, u32) -> f32;
    F_Native_1018_PolarToVector => native_1018_polar_to_vector(u32, u32, u32) -> f32;
    F_Native_1019_Fabs => native_1019_fabs(u32, u32, u32) -> f32;
    F_Native_101a_DistanceXZ => native_101a_distance_xz(u32, u32, u32) -> f32;
    F_Native_101b_Distance3D => native_101b_distance_3d(u32, u32, u32) -> f32;
    F_AtelSetVarSlotFromStack => atel_set_var_slot_from_stack(u32, u32, u32) -> u32;
    F_Native_101c_SetVarSlot => native_101c_set_var_slot(u32, u32, u32) -> i32;
    F_Native_101d_SetVarSlot => native_101d_set_var_slot(u32, u32, u32) -> i32;
    F_TkGetBuildDateStringB => tk_get_build_date_string_b() -> u32;
    F_Native_005f_halt => native_005f_halt() -> i32;
    F_Native_0000_WaitFrames => native_0000_wait_frames(u32, u32, u32);
    F_Native_0000_WaitFrames_Poll => native_0000_wait_frames_poll(i32, u32) -> i32;
}
