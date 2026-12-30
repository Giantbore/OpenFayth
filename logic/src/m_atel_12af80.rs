//! Field-script opcode handlers (module name unknown; no source-file string found). See ffx/w1.h.
use crate::prelude::*;

mod actor_state {
    pub const MOVE_YAW: u32 = 0x20;
    pub const MOVE_PITCH: u32 = 0x24;
    pub const INTERACTION_HALF_HEIGHT: u32 = 0x2c;
    pub const POSE_ROTATION_PITCH: u32 = 0x30;
    pub const POSE_ROTATION_YAW: u32 = 0x34;
    pub const POSE_ROTATION_ROLL: u32 = 0x38;
}

mod actor {
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_TYPE: u32 = 0xaa;
}

mod atel_msg_win {
    pub const STATUS: u32 = 0x14;
}

const ATEL_BIND_CHARACTER: u8 = 1;
const ATEL_BIND_GROUP: u8 = 4;
const ATEL_BIND_DOBJ: u8 = 5;

pub fn native_0204_set_interaction_half_height(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let v: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    c.set_float(st + actor_state::INTERACTION_HALF_HEIGHT, v);
    v
}

pub fn native_008f_msg_is_ready(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let win: u32 = call(c, F_AtelGetMesWinWork, &[id.into()]);
    let status = c.u16(win + atel_msg_win::STATUS);
    match status {
        0 | 3 | 4 => 1,
        2 => {
            let r: i32 = call(c, F_TOGetMessageStatus, &[id.into()]);
            if r == 3 {
                return 1;
            }
            0
        }
        _ => 0,
    }
}

pub fn native_0091_get_yaw(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + actor_state::POSE_ROTATION_YAW)
}

pub fn native_0090_get_move_yaw(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + actor_state::MOVE_YAW)
}

pub fn native_0174_get_rot_pitch(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + actor_state::POSE_ROTATION_PITCH)
}

pub fn native_0181_get_rot_roll(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + actor_state::POSE_ROTATION_ROLL)
}

pub fn native_0173_get_move_pitch(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + actor_state::MOVE_PITCH)
}

pub fn native_0093_get_worker_yaw(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let id: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let worker: u32 = call(c, F_AtelGetBasicWork, &[id.into()]);
    native_0091_get_yaw(c, worker, op, ctx)
}

pub fn native_0092_get_move_yaw_of(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let id: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let worker: u32 = call(c, F_AtelGetBasicWork, &[id.into()]);
    native_0090_get_move_yaw(c, worker, op, ctx)
}

pub fn native_0176_get_rot_pitch_of(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let id: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let worker: u32 = call(c, F_AtelGetBasicWork, &[id.into()]);
    native_0174_get_rot_pitch(c, worker, op, ctx)
}

pub fn native_0182_get_rot_roll_of(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let id: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let worker: u32 = call(c, F_AtelGetBasicWork, &[id.into()]);
    native_0181_get_rot_roll(c, worker, op, ctx)
}

pub fn native_0175_get_move_pitch_of(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let id: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let worker: u32 = call(c, F_AtelGetBasicWork, &[id.into()]);
    native_0173_get_move_pitch(c, worker, op, ctx)
}

pub fn native_0094_move_set_acceleration(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetCurMoveAcceleration, &[a.into(), v.into()]);
    v
}

pub fn native_0095_set_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    call::<i32>(c, F_Script_StopTurn, &[a.into(), (-1i32).into()]);
    let v_raw: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v: f32 = call(c, F_Math_WrapAngle, &[v_raw.into()]);
    c.set_float(st + actor_state::MOVE_YAW, v);
    c.set_float(st + actor_state::POSE_ROTATION_YAW, v);
    call::<()>(c, F_AtelSetMoveHokanMode, &[a.into(), 0i32.into()]);
    let binding_type = c.u8(a + actor::BINDING_TYPE);
    match binding_type {
        ATEL_BIND_CHARACTER => {
            let character = c.word(a + actor::CHARACTER);
            if character != 0 {
                call::<()>(c, F_Ch_SetDirF, &[character.into(), v.into()]);
                call::<()>(c, F_Ch_SetRot, &[character.into(), v.into()]);
            }
        }
        ATEL_BIND_GROUP | ATEL_BIND_DOBJ => {
            call::<()>(c, F_AtelSetBindObject, &[a.into()]);
        }
        _ => {}
    }
    v
}

pub fn native_0096_set_pitch(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    call::<i32>(c, F_Script_StopTurn, &[a.into(), (-1i32).into()]);
    let v_raw: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v: f32 = call(c, F_Math_WrapAngle, &[v_raw.into()]);
    c.set_float(st + actor_state::MOVE_PITCH, v);
    c.set_float(st + actor_state::POSE_ROTATION_PITCH, v);
    let binding_type = c.u8(a + actor::BINDING_TYPE);
    match binding_type {
        ATEL_BIND_GROUP | ATEL_BIND_DOBJ => {
            call::<()>(c, F_AtelSetBindObject, &[a.into()]);
        }
        _ => {}
    }
    v
}

pub fn native_0183_stop_turn_set_rot_roll(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st: u32 = call(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    call::<i32>(c, F_Script_StopTurn, &[a.into(), (-1i32).into()]);
    let v_raw: f32 = call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v: f32 = call(c, F_Math_WrapAngle, &[v_raw.into()]);
    c.set_float(st + actor_state::POSE_ROTATION_ROLL, v);
    call::<()>(c, F_AtelSetMoveHokanMode, &[a.into(), 0i32.into()]);
    let binding_type = c.u8(a + actor::BINDING_TYPE);
    match binding_type {
        ATEL_BIND_CHARACTER => {}
        ATEL_BIND_GROUP | ATEL_BIND_DOBJ => {
            call::<()>(c, F_AtelSetBindObject, &[a.into()]);
        }
        _ => {}
    }
    v
}

game! {
    F_Native_0204_SetInteractionHalfHeight => native_0204_set_interaction_half_height(u32, u32, u32) -> f32;
    F_Native_008f_MsgIsReady => native_008f_msg_is_ready(u32, u32, u32) -> i32;
    F_Native_0091_GetYaw => native_0091_get_yaw(u32, u32, u32) -> f32;
    F_Native_0090_GetMoveYaw => native_0090_get_move_yaw(u32, u32, u32) -> f32;
    F_Native_0174_GetRotPitch => native_0174_get_rot_pitch(u32, u32, u32) -> f32;
    F_Native_0181_GetRotRoll => native_0181_get_rot_roll(u32, u32, u32) -> f32;
    F_Native_0173_GetMovePitch => native_0173_get_move_pitch(u32, u32, u32) -> f32;
    F_Native_0093_GetWorkerYaw => native_0093_get_worker_yaw(u32, u32, u32) -> f32;
    F_Native_0092_GetMoveYawOf => native_0092_get_move_yaw_of(u32, u32, u32) -> f32;
    F_Native_0176_GetRotPitchOf => native_0176_get_rot_pitch_of(u32, u32, u32) -> f32;
    F_Native_0182_GetRotRollOf => native_0182_get_rot_roll_of(u32, u32, u32) -> f32;
    F_Native_0175_GetMovePitchOf => native_0175_get_move_pitch_of(u32, u32, u32) -> f32;
    F_Native_0094_MoveSetAcceleration => native_0094_move_set_acceleration(u32, u32, u32) -> f32;
    F_Native_0095_SetYaw => native_0095_set_yaw(u32, u32, u32) -> f32;
    F_Native_0096_SetPitch => native_0096_set_pitch(u32, u32, u32) -> f32;
    F_Native_0183_StopTurnSetRotRoll => native_0183_stop_turn_set_rot_roll(u32, u32, u32) -> f32;
}
