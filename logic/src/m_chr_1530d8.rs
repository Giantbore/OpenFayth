//! Atel script natives 5010/5001: ChrLoadSystemMgrp and ChrLoadMotionGroup request/poll/result handlers (tu_094).

use crate::prelude::*;

/// int Native_5010_ChrLoadSystemMgrp(Actor *a, int *p, ScriptCtx *ctx)
/// p[1] gets the first popped value, p[0] the second; returns p[0].
pub fn native_5010_chr_load_system_mgrp(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v0: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    c.set_int(p.wrapping_add(4), v1);
    c.set_int(p, v0);
    v0
}

pub fn native_5010_chr_load_system_mgrp_poll(c: &mut Ctx) -> i32 {
    let _ = c;
    5
}

/// int Native_5010_ChrLoadSystemMgrp_Result(Actor *a, int *p, ScriptCtx *ctx)
pub fn native_5010_chr_load_system_mgrp_result(c: &mut Ctx, _a: u32, p: u32, _ctx: u32) -> i32 {
    let p0 = c.int(p);
    let p1 = c.int(p.wrapping_add(4));
    call::<()>(c, F_ChN_ReadSystemMGRP, &[p0.into(), p1.into()]);
    0
}

/// int Native_5001_ChrLoadMotionGroup(Actor *a, int *p, ScriptCtx *ctx)
pub fn native_5001_chr_load_motion_group(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p, v);
    v
}

pub fn native_5001_chr_load_motion_group_poll(c: &mut Ctx) -> i32 {
    let _ = c;
    5
}

/// int Native_5001_ChrLoadMotionGroup_Result(Actor *a, int *p, ScriptCtx *ctx)
pub fn native_5001_chr_load_motion_group_result(c: &mut Ctx, _a: u32, p: u32, _ctx: u32) -> i32 {
    let p0 = c.int(p);
    call::<()>(c, F_Chr_LoadMotionGroup, &[p0.into()]);
    0
}

game! {
    F_Native_5010_ChrLoadSystemMgrp => native_5010_chr_load_system_mgrp(u32, u32, u32) -> i32;
    F_Native_5010_ChrLoadSystemMgrp_Poll => native_5010_chr_load_system_mgrp_poll() -> i32;
    F_Native_5010_ChrLoadSystemMgrp_Result => native_5010_chr_load_system_mgrp_result(u32, u32, u32) -> i32;
    F_Native_5001_ChrLoadMotionGroup => native_5001_chr_load_motion_group(u32, u32, u32) -> i32;
    F_Native_5001_ChrLoadMotionGroup_Poll => native_5001_chr_load_motion_group_poll() -> i32;
    F_Native_5001_ChrLoadMotionGroup_Result => native_5001_chr_load_motion_group_result(u32, u32, u32) -> i32;
}
