//! Atel script natives 504a-504d: Chr motion active/reset/speed and all set thickness (tu_092).

use crate::prelude::*;

mod chr {
    pub const VM: u32 = 0x718;
}

mod chr_vm {
    pub const WAIT_MOTION: u32 = 0x2a;
}

/// int Native_504a_ChrMotionActiveOf(Actor *a, AtelOpState *op, ScriptCtx *ctx)
pub fn native_504a_chr_motion_active_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let popped: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let work: u32 = call(c, F_AtelGetBasicWork, &[popped.into()]);
    let chr_handle: u32 = call(c, F_AtelGetCharHandle, &[work.into()]);

    if chr_handle == 0 {
        return 0;
    }
    (c.i8(chr_handle + chr::VM + chr_vm::WAIT_MOTION) != 0) as i32
}

/// int Native_504b_ChrResetMotionOf(Actor *a, AtelOpState *op, ScriptCtx *ctx)
pub fn native_504b_chr_reset_motion_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let popped: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let work: u32 = call(c, F_AtelGetBasicWork, &[popped.into()]);
    let chr_handle: u32 = call(c, F_AtelGetCharHandle, &[work.into()]);

    if chr_handle == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ResetMotion, &[chr_handle.into()]);
    0
}

/// int Native_504c_ChrMotionSpeedOf(Actor *a, AtelOpState *op, ScriptCtx *ctx)
pub fn native_504c_chr_motion_speed_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r3: u32 = call(c, F_AtelGetBasicWork, &[r2.into()]);
    let r4: u32 = call(c, F_AtelGetCharHandle, &[r3.into()]);

    if r4 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetMotionSpeed, &[r4.into(), r1.into()]);
    0
}

/// float Native_504d_ChrAllSetThickness(Actor *a, AtelOpState *op, ScriptCtx *ctx)
pub fn native_504d_chr_all_set_thickness(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Ch_AllSetThicknessEvent, &[v.into()]);
    0.0
}

game! {
    F_Native_504a_ChrMotionActiveOf => native_504a_chr_motion_active_of(u32, u32, u32) -> i32;
    F_Native_504b_ChrResetMotionOf => native_504b_chr_reset_motion_of(u32, u32, u32) -> i32;
    F_Native_504c_ChrMotionSpeedOf => native_504c_chr_motion_speed_of(u32, u32, u32) -> i32;
    F_Native_504d_ChrAllSetThickness => native_504d_chr_all_set_thickness(u32, u32, u32) -> f32;
}
