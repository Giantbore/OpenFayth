//! Native ATEL script commands on characters: motion, parts, bones, lights, draw culling, and the data and event loading that the script waits on.
use crate::prelude::*;

/// Int slots of a sync state `p` (the script's wait record): p[0] and p[1] are the arguments, p[2] the wait flag, p[3] the result.
mod sync {
    pub const ARG0: u32 = 0x0;
    pub const ARG1: u32 = 0x4;
    pub const WAIT: u32 = 0x8;
    pub const RESULT: u32 = 0xc;
}

pub fn native_5050_chr_set_motion_seq_level_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r3 = call::<u32>(c, F_AtelGetBasicWork, &[r2.into()]);
    let r4 = call::<u32>(c, F_AtelGetCharHandle, &[r3.into()]);
    if r4 == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_MotionSetSeqLevel, &[r4.into(), r1.into()]);
    0
}

pub fn native_5051_chr_get_motion_frame(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_MotionGetFrame, &[chr.into()])
}

pub fn native_5052_chr_attach_direct_offset(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    if id != -1 {
        let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let target = call::<u32>(c, F_AtelGetCharHandle, &[basic.into()]);
        call::<()>(c, F_Ch_BindToElemDirectOfs, &[chr.into(), target.into(), v.into(), x.into(), y.into(), z.into()]);
    } else {
        call::<()>(c, F_Ch_BindToElemDirectOfs, &[chr.into(), 0u32.into(), 0i32.into(), x.into(), y.into(), z.into()]);
    }
    0
}

pub fn native_5053_chr_get_elem_direct(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[basic.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_ElemGetDirect, &[chr.into(), v1.into()])
}

pub fn native_5054_chr_set_part_hide(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_ModelSetHide, &[chr.into(), v2.into(), v1.into()]) as i8 as i32
}

pub fn native_5055_chr_get_part_hide(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_ModelGetHide, &[chr.into(), v1.into()]) as i8 as i32
}

pub fn native_5056_chr_set_bone_update(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_SetCalcNorm, &[chr.into(), v1.into()])
}

pub fn native_5057_chr_set_bone_update(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[basic.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_SetCalcNorm, &[chr.into(), v1.into()])
}

pub fn native_5058_chr_all_bone_update(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Ch_AllSetCalcNorm, &[v.into()]);
    0
}

pub fn native_5059_chr_set_sys_motion(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetSysMotion, &[chr.into(), v2.into(), v1.into()]);
    0
}

pub fn native_505a_chr_set_clut_base(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_TextureSetImageBase, &[chr.into(), v2.into(), v1.into()])
}

pub fn native_505b_chr_set_image_base(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_TextureSetClutBase, &[chr.into(), v2.into(), v1.into()])
}

pub fn native_505c_chr_set_next_motion_blend(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MotionSetNextHokan, &[chr.into(), v1.into()]);
    0
}

pub fn native_505d_chr_get_motion(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_MotionGetSequence, &[chr.into()])
}

pub fn native_505e_chr_get_speed(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> f32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0.0f32;
    }
    call::<f32>(c, F_Ch_GetSp, &[chr.into()])
}

pub fn native_505f_chr_set_motion_loop(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MotionSetLoop, &[r1.into(), r2.into()]);
    0
}

pub fn native_5060_chr_enable_shade(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_IdEnableShade, &[chr.into(), v1.into()]);
    0
}

pub fn native_5061_chr_read_mgrp(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let first = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_ChN_ReadSystemMGRPstart, &[first.into(), v1.into()]);
    0
}

pub fn native_5062_chr_sync_system_mgrp(c: &mut Ctx, a: u32, p: u32, ctx: u32) {
    c.set_int(p + sync::RESULT, 0);
    let wait = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::WAIT, wait);
    let arg1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG1, arg1);
    let arg0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG0, arg0);
}

pub fn native_5062_chr_sync_system_mgrp_poll(c: &mut Ctx, _a: i32, p: u32) -> i32 {
    if c.int(p + sync::WAIT) != 0 {
        let arg0 = c.int(p + sync::ARG0);
        let arg1 = c.int(p + sync::ARG1);
        let r = call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[arg0.into(), arg1.into()]);
        c.set_int(p + sync::RESULT, r);
    } else {
        let arg0 = c.int(p + sync::ARG0);
        let arg1 = c.int(p + sync::ARG1);
        if call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[arg0.into(), arg1.into()]) != 0 {
            return 0;
        }
    }
    5
}

pub fn native_5062_chr_sync_system_mgrp_result(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    c.int(b + sync::RESULT)
}

pub fn native_5063_chr_sync_system_mgrp(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    c.set_int(p + sync::RESULT, 0);
    c.set_int(p + sync::WAIT, 0);
    let arg1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG1, arg1);
    let arg0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG0, arg0);
    arg0
}

pub fn native_5063_chr_sync_system_mgrp_poll(c: &mut Ctx, _a: i32, p: u32) -> i32 {
    if c.int(p + sync::WAIT) != 0 {
        let arg0 = c.int(p + sync::ARG0);
        let arg1 = c.int(p + sync::ARG1);
        let r = call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[arg0.into(), arg1.into()]);
        c.set_int(p + sync::RESULT, r);
        return 5;
    }
    let arg0 = c.int(p + sync::ARG0);
    let arg1 = c.int(p + sync::ARG1);
    (call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[arg0.into(), arg1.into()]) == 0) as i32
}

pub fn native_5063_chr_sync_system_mgrp_result(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    c.int(b + sync::RESULT)
}

pub fn atel_chr_data_read_sync_poll(c: &mut Ctx, p: u32) -> i32 {
    if c.int(p + sync::WAIT) != 0 {
        let arg0 = c.int(p + sync::ARG0);
        let r = call::<i32>(c, F_Ch_DataReadSync, &[arg0.into()]);
        c.set_int(p + sync::RESULT, r);
        return 5;
    }
    let arg0 = c.int(p + sync::ARG0);
    (call::<i32>(c, F_Ch_DataReadSync, &[arg0.into()]) == 0) as i32
}

pub fn native_5064_chr_data_read_sync(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    c.set_int(p + sync::RESULT, 0);
    let wait = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::WAIT, wait);
    let arg0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG0, arg0);
    arg0
}

pub fn native_5064_chr_data_read_sync_poll(c: &mut Ctx, _a: i32, p: u32) -> i32 {
    atel_chr_data_read_sync_poll(c, p)
}

pub fn native_5064_chr_data_read_sync_result(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    c.int(b + sync::RESULT)
}

pub fn native_504f_chr_data_read_sync(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    c.set_int(p + sync::RESULT, 0);
    c.set_int(p + sync::WAIT, 0);
    let arg0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG0, arg0);
    arg0
}

pub fn native_504f_chr_data_read_sync_poll(c: &mut Ctx, _a: i32, p: u32) -> i32 {
    atel_chr_data_read_sync_poll(c, p)
}

pub fn native_504f_chr_data_read_sync_result(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    c.int(b + sync::RESULT)
}

pub fn native_5065_chr_read_event_mgrp(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Ch_ReadEventMgrpAsync, &[v.into()]);
    0
}

pub fn native_5066_chr_sync_event_mgrp(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    c.set_int(p + sync::RESULT, 0);
    let arg0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(p + sync::ARG0, arg0);
    arg0
}

pub fn native_5066_chr_sync_event_mgrp_poll(c: &mut Ctx, _a: u32, p: u32, _ctx: u32) -> i32 {
    let arg0 = c.int(p + sync::ARG0);
    (call::<i32>(c, F_Ch_ReadEventMgrp, &[arg0.into()]) == 0) as i32
}

pub fn native_5066_chr_sync_event_mgrp_result(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    c.int(b + sync::RESULT)
}

pub fn native_5067_chr_set_draw_cull(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_DrawSetCull, &[chr.into(), v1.into()]);
    0
}

pub fn native_5068_wait_cd_idle(c: &mut Ctx) -> i32 {
    (call::<i32>(c, F_Ch_ReadSync, &[1i32.into()]) == 0) as i32
}

pub fn native_5069_chr_set_keep_fps(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_SetKeepFps, &[chr.into(), v1.into()])
}

pub fn native_506a_chr_set_plight_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_PLightSetEnable, &[r1.into(), r2.into()]);
    0
}

pub fn native_506b_chr_get_plight_enable(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_PLightGetEnable, &[chr.into()]) as i8 as i32
}

pub fn native_506c_chr_set_plight_mask(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_PLightSetEnableMask, &[chr.into(), v2.into(), v1.into()]);
    0
}

pub fn native_504e_chr_load(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Ch_DataRead, &[v.into()])
}

game! {
    F_Native_5050_ChrSetMotionSeqLevelOf => native_5050_chr_set_motion_seq_level_of(u32, u32, u32) -> i32;
    F_Native_5051_ChrGetMotionFrame => native_5051_chr_get_motion_frame(u32, u32, u32) -> i32;
    F_Native_5052_ChrAttachDirectOffset => native_5052_chr_attach_direct_offset(u32, u32, u32) -> i32;
    F_Native_5053_ChrGetElemDirect => native_5053_chr_get_elem_direct(u32, u32, u32) -> i32;
    F_Native_5054_ChrSetPartHide => native_5054_chr_set_part_hide(u32, u32, u32) -> i32;
    F_Native_5055_ChrGetPartHide => native_5055_chr_get_part_hide(u32, u32, u32) -> i32;
    F_Native_5056_ChrSetBoneUpdate => native_5056_chr_set_bone_update(u32, u32, u32) -> i32;
    F_Native_5057_ChrSetBoneUpdate => native_5057_chr_set_bone_update(u32, u32, u32) -> i32;
    F_Native_5058_ChrAllBoneUpdate => native_5058_chr_all_bone_update(u32, u32, u32) -> i32;
    F_Native_5059_ChrSetSysMotion => native_5059_chr_set_sys_motion(u32, u32, u32) -> i32;
    F_Native_505a_ChrSetClutBase => native_505a_chr_set_clut_base(u32, u32, u32) -> i32;
    F_Native_505b_ChrSetImageBase => native_505b_chr_set_image_base(u32, u32, u32) -> i32;
    F_Native_505c_ChrSetNextMotionBlend => native_505c_chr_set_next_motion_blend(u32, u32, u32) -> i32;
    F_Native_505d_ChrGetMotion => native_505d_chr_get_motion(u32, u32, u32) -> i32;
    F_Native_505e_ChrGetSpeed => native_505e_chr_get_speed(u32, u32, u32) -> f32;
    F_Native_505f_ChrSetMotionLoop => native_505f_chr_set_motion_loop(u32, u32, u32) -> i32;
    F_Native_5060_ChrEnableShade => native_5060_chr_enable_shade(u32, u32, u32) -> i32;
    F_Native_5061_ChrReadMgrp => native_5061_chr_read_mgrp(u32, u32, u32) -> i32;
    F_Native_5062_ChrSyncSystemMgrp => native_5062_chr_sync_system_mgrp(u32, u32, u32);
    F_Native_5062_ChrSyncSystemMgrp_Poll => native_5062_chr_sync_system_mgrp_poll(i32, u32) -> i32;
    F_Native_5062_ChrSyncSystemMgrp_Result => native_5062_chr_sync_system_mgrp_result(i32, u32) -> i32;
    F_Native_5063_ChrSyncSystemMgrp => native_5063_chr_sync_system_mgrp(u32, u32, u32) -> i32;
    F_Native_5063_ChrSyncSystemMgrp_Poll => native_5063_chr_sync_system_mgrp_poll(i32, u32) -> i32;
    F_Native_5063_ChrSyncSystemMgrp_Result => native_5063_chr_sync_system_mgrp_result(i32, u32) -> i32;
    F_Atel_ChrDataReadSyncPoll => atel_chr_data_read_sync_poll(u32) -> i32;
    F_Native_5064_ChrDataReadSync => native_5064_chr_data_read_sync(u32, u32, u32) -> i32;
    F_Native_5064_ChrDataReadSync_Poll => native_5064_chr_data_read_sync_poll(i32, u32) -> i32;
    F_Native_5064_ChrDataReadSync_Result => native_5064_chr_data_read_sync_result(i32, u32) -> i32;
    F_Native_504f_ChrDataReadSync => native_504f_chr_data_read_sync(u32, u32, u32) -> i32;
    F_Native_504f_ChrDataReadSync_Poll => native_504f_chr_data_read_sync_poll(i32, u32) -> i32;
    F_Native_504f_ChrDataReadSync_Result => native_504f_chr_data_read_sync_result(i32, u32) -> i32;
    F_Native_5065_ChrReadEventMgrp => native_5065_chr_read_event_mgrp(u32, u32, u32) -> i32;
    F_Native_5066_ChrSyncEventMgrp => native_5066_chr_sync_event_mgrp(u32, u32, u32) -> i32;
    F_Native_5066_ChrSyncEventMgrp_Poll => native_5066_chr_sync_event_mgrp_poll(u32, u32, u32) -> i32;
    F_Native_5066_ChrSyncEventMgrp_Result => native_5066_chr_sync_event_mgrp_result(i32, u32) -> i32;
    F_Native_5067_ChrSetDrawCull => native_5067_chr_set_draw_cull(u32, u32, u32) -> i32;
    F_Native_5068_WaitCdIdle => native_5068_wait_cd_idle() -> i32;
    F_Native_5069_ChrSetKeepFps => native_5069_chr_set_keep_fps(u32, u32, u32) -> i32;
    F_Native_506a_ChrSetPlightEnable => native_506a_chr_set_plight_enable(u32, u32, u32) -> i32;
    F_Native_506b_ChrGetPlightEnable => native_506b_chr_get_plight_enable(u32, u32, u32) -> i32;
    F_Native_506c_ChrSetPlightMask => native_506c_chr_set_plight_mask(u32, u32, u32) -> i32;
    F_Native_504e_ChrLoad => native_504e_chr_load(u32, u32, u32) -> i32;
}
