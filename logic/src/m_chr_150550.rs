//! Native handlers for CHR/scene actions (tu_089): accessory draw, foot material, water/suimen, memory fast, player direction/control/diving, camera yaw store, shadow direction/semi, stack drops, and CHR sequence/wait-motion.

use crate::prelude::*;

mod chr {
    pub const VM_WAIT_MOTION: u32 = 1858;
}

pub fn native_403a_acc_set_draw_chr(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_AccEnableBG, &[v.into()]);
    0
}

pub fn native_403b_foot_set_material(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_IdSetEffectTable, &[v0.into(), v1.into()]);
    0
}

pub fn native_403c_set_water_limit(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_SetWaterLimit, &[v.into()]);
    0
}

pub fn native_4001_set_suimen(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let d = call::<f32>(c, F_fptodp, &[v.into()]); /* DEBT(CAST): called unprototyped in the original (float promoted to double) */
    call::<()>(c, F_Sg_SetSuimen, &[d.into()]);
    0
}

pub fn native_403d_sg_mem_set_fast(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_MemSetFast, &[v.into()]);
    0
}

pub fn native_403e_player_set_dir_fix(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    // The float argument goes in f12; a1 is not written.
    call::<()>(c, F_Sg_PlayerSetDirFix, &[v0.into(), v1.into()]);
    0
}

pub fn native_403f_camera_get_yaw(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Sg_CameraYawStore, &[]);
    0
}

pub fn native_4040_set_control_angle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_PlayerSetControlAngle, &[v.into()]);
    0
}

pub fn native_4041_empty(c: &mut Ctx) -> i32 {
    let _ = c;
    0
}

pub fn native_4042_empty(c: &mut Ctx) -> i32 {
    let _ = c;
    0
}

pub fn native_4043_set_shadow_dir(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Ch_DrawSetShadowDir, &[v0.into(), v1.into()]);
    0
}

pub fn native_4044_drop_three(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    0
}

pub fn native_4045_player_set_diving(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_PlayerSetDiving, &[v.into()]);
    0
}

pub fn native_4046_set_shadow_semi(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_SetMovieGomiAvoid, &[v.into()]);
    0
}

pub fn native_5000_chr_set_sequence(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_Atel_ChrSetSequence, &[a.into(), ctx.into(), 0i32.into()]);
    0
}

pub fn native_5002_chr_set_sequence(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_Atel_ChrSetSequence, &[a.into(), ctx.into(), 0i32.into()]);
    0
}

pub fn native_5003_chr_wait_motion(c: &mut Ctx, a: u32) {
    call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
}

pub fn native_5003_chr_wait_motion_poll(c: &mut Ctx, a: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    if c.i8(chr + chr::VM_WAIT_MOTION) != 0 {
        0
    } else {
        5
    }
}

game! {
    F_Native_403a_AccSetDrawChr => native_403a_acc_set_draw_chr(u32, u32, u32) -> i32;
    F_Native_403b_FootSetMaterial => native_403b_foot_set_material(u32, u32, u32) -> i32;
    F_Native_403c_SetWaterLimit => native_403c_set_water_limit(u32, u32, u32) -> i32;
    F_Native_4001_SetSuimen => native_4001_set_suimen(u32, u32, u32) -> i32;
    F_Native_403d_SgMemSetFast => native_403d_sg_mem_set_fast(u32, u32, u32) -> i32;
    F_Native_403e_PlayerSetDirFix => native_403e_player_set_dir_fix(u32, u32, u32) -> i32;
    F_Native_403f_CameraGetYaw => native_403f_camera_get_yaw() -> i32;
    F_Native_4040_SetControlAngle => native_4040_set_control_angle(u32, u32, u32) -> i32;
    F_Native_4041_Empty => native_4041_empty() -> i32;
    F_Native_4042_Empty => native_4042_empty() -> i32;
    F_Native_4043_SetShadowDir => native_4043_set_shadow_dir(u32, u32, u32) -> i32;
    F_Native_4044_DropThree => native_4044_drop_three(u32, u32, u32) -> i32;
    F_Native_4045_PlayerSetDiving => native_4045_player_set_diving(u32, u32, u32) -> i32;
    F_Native_4046_SetShadowSemi => native_4046_set_shadow_semi(u32, u32, u32) -> i32;
    F_Native_5000_ChrSetSequence => native_5000_chr_set_sequence(u32, u32, u32) -> i32;
    F_Native_5002_ChrSetSequence => native_5002_chr_set_sequence(u32, u32, u32) -> i32;
    F_Native_5003_ChrWaitMotion => native_5003_chr_wait_motion(u32);
    F_Native_5003_ChrWaitMotion_Poll => native_5003_chr_wait_motion_poll(u32) -> i32;
}
