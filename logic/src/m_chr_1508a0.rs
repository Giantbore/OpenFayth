//! Native script commands acting on a character: motion, scale, hide, ground height, push weight, body hit, system mesh.
use crate::prelude::*;

mod chr {
    pub const ID: u32 = 0x0;
    pub const VM: u32 = 0x718;
}

mod vm {
    pub const WAIT_MOTION: u32 = 0x2a;
}

pub fn native_5004_chr_motion_active(c: &mut Ctx, a: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    (c.i8(ch + chr::VM + vm::WAIT_MOTION) != 0) as i32
}

pub fn native_5005_chr_release_motion(c: &mut Ctx, a: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ResetMotion, &[ch.into()]);
    0
}

pub fn native_5007_chr_set_scale(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r5 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetScale, &[r1.into(), r5.into(), r4.into(), r3.into(), r2.into()]);
    0
}

pub fn native_5006_chr_set_scale_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetScaleAll, &[r1.into(), r2.into()]);
    0
}

pub fn native_5008_chr_hide(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_SetHideEvent, &[ch.into(), v1.into()]);
    0
}

pub fn native_5009_chr_set_push_weight(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0.0;
    }
    call::<f32>(c, F_Ch_SetWeight, &[ch.into(), v.into()])
}

pub fn native_500b_chr_set_ground_height(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetJimen, &[r1.into(), r2.into()]);
    0
}

pub fn native_500a_chr_set_hiju(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    // Called unprototyped in C: the widened float goes in a1, and f12 still holds `v`, which the callee reads.
    let d = v as f64;
    call::<()>(c, F_Ch_SetHiju, &[ch.into(), Value::I(d.to_bits()), Value::F(v)]);
    0
}

pub fn native_500e_chr_set_ground_follow(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_DisableID, &[ch.into(), v1.into()]);
    0
}

pub fn native_500c_drop_arg(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    0
}

pub fn native_500f_chr_set_body_hit(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_DisableBodyHit, &[ch.into(), v1.into()]);
    0
}

pub fn native_500d_chr_set_hide_event(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_SetHideEvent, &[ch.into(), v1.into()]);
    0
}

pub fn native_5011_chr_dispose_system_mgrp(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    let id = c.u16(ch + chr::ID) as i32;
    call::<()>(c, F_ChN_DisposeSystemMGRP, &[id.into(), v.into()]);
    0
}

game! {
    F_Native_5004_ChrMotionActive => native_5004_chr_motion_active(u32) -> i32;
    F_Native_5005_ChrReleaseMotion => native_5005_chr_release_motion(u32) -> i32;
    F_Native_5007_ChrSetScale => native_5007_chr_set_scale(u32, u32, u32) -> i32;
    F_Native_5006_ChrSetScaleAll => native_5006_chr_set_scale_all(u32, u32, u32) -> i32;
    F_Native_5008_ChrHide => native_5008_chr_hide(u32, u32, u32) -> i32;
    F_Native_5009_ChrSetPushWeight => native_5009_chr_set_push_weight(u32, u32, u32) -> f32;
    F_Native_500a_ChrSetHiju => native_500a_chr_set_hiju(u32, u32, u32) -> i32;
    F_Native_500b_ChrSetGroundHeight => native_500b_chr_set_ground_height(u32, u32, u32) -> i32;
    F_Native_500c_DropArg => native_500c_drop_arg(u32, u32, u32) -> i32;
    F_Native_500d_ChrSetHideEvent => native_500d_chr_set_hide_event(u32, u32, u32) -> i32;
    F_Native_500e_ChrSetGroundFollow => native_500e_chr_set_ground_follow(u32, u32, u32) -> i32;
    F_Native_500f_ChrSetBodyHit => native_500f_chr_set_body_hit(u32, u32, u32) -> i32;
    F_Native_5011_ChrDisposeSystemMgrp => native_5011_chr_dispose_system_mgrp(u32, u32, u32) -> i32;
}
