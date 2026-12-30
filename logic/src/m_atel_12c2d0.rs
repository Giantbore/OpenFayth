//! Field-script opcode handlers (turn/movement/entrance helpers).

use crate::prelude::*;

const ATEL_ROT_MODE: u16 = 0x001F;
const ATEL_MOVE_MODE: u16 = 0x007F;

mod actor {
    pub const SLOT_IDX: u32 = 0x32;
    pub const MOVEMENTS: u32 = 0x5B8;
    pub const ROTATIONS: u32 = 0x864;
    pub const SCRIPT_VALUES_ARGS: u32 = 0xAE0;
}

mod actor_movement {
    pub const SIZE: u32 = 76;
    pub const FLAGS: u32 = 0x2;
}

mod actor_rotation {
    pub const SIZE: u32 = 68;
    pub const FLAGS: u32 = 0x2;
    pub const TARGET_YAW: u32 = 0x20;
    pub const DELTA_YAW: u32 = 0x2C;
}

mod actor_state {
    pub const POSE_ROTATION_YAW: u32 = 0x34;
}

mod actor_bind {
    pub const ROTATION: u32 = 0x48;
}

mod cam_info {
    pub const H06: u32 = 0x6;
}

pub fn native_00c3_turn_is_active(c: &mut Ctx, a: u32) -> i32 {
    let slot_idx = c.u8(a + actor::SLOT_IDX) as i32;
    let bind = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot_idx.into()]);
    let rotation = c.word(bind + actor_bind::ROTATION);
    let flags = c.u16(rotation + actor_rotation::FLAGS);
    if (flags & ATEL_ROT_MODE) != 0 {
        1
    } else {
        0
    }
}

pub fn native_00c4_move_is_active(c: &mut Ctx, a: u32) -> i32 {
    let slot_idx = c.u8(a + actor::SLOT_IDX) as u32;
    let movement = a + actor::MOVEMENTS + slot_idx.wrapping_mul(actor_movement::SIZE);
    let flags = c.u16(movement + actor_movement::FLAGS);
    if (flags & ATEL_MOVE_MODE) != 0 {
        1
    } else {
        0
    }
}

pub fn native_00c5_set_turn_motions(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let d = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let c_val = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let b = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let arg0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    let args_base = a + actor::SCRIPT_VALUES_ARGS;
    c.set_int(args_base + 0, arg0);
    c.set_int(args_base + 4, b);
    c.set_int(args_base + 8, c_val);
    c.set_int(args_base + 12, d);
    0
}

pub fn native_00c6_get_turn_kind(c: &mut Ctx, a: u32) -> i32 {
    let slot_idx = c.u8(a + actor::SLOT_IDX) as u32;
    let rotation = a + actor::ROTATIONS + slot_idx.wrapping_mul(actor_rotation::SIZE);
    let mut f = c.float(rotation + actor_rotation::DELTA_YAW);
    let mut r: i32 = 0;

    if flt(0.0, f) {
        r = 1;
    }
    if flt(f, 0.0) {
        f = f32::from_bits(f.to_bits() ^ 0x8000_0000);
    }
    let half = call::<f32>(c, F_AtelGetHalfTurnAngle, &[]);
    let threshold = fdiv(fmul(half, 3.1415927f32), 180.0f32);
    if fle(threshold, f) {
        r |= 2;
    }
    r
}

pub fn native_00c7_get_turn_motion(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let index = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let args_base = a + actor::SCRIPT_VALUES_ARGS;
    c.int(args_base + (index as u32).wrapping_mul(4))
}

pub fn native_00c8_get_turn_frames(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let s = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let slot_idx = c.u8(a + actor::SLOT_IDX) as u32;
    let slot = a + actor::ROTATIONS + slot_idx.wrapping_mul(actor_rotation::SIZE);
    let p1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let flags = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    let target_yaw = c.float(slot + actor_rotation::TARGET_YAW);
    let pose_yaw = c.float(s + actor_state::POSE_ROTATION_YAW);
    let diff = fsub(target_yaw, pose_yaw);
    let wrapped = call::<f32>(c, F_Math_WrapAngle, &[diff.into()]);
    let ang = call::<f32>(c, F_fabsf, &[wrapped.into()]);

    if (flags & 2) != 0 {
        let f = fsub(1.0f32, fmul(fsub(1.0f32, fdiv(ang, 3.1415927f32)), 1.2f32));
        let t = if flt(f, 0.0f32) {
            0.0f32
        } else if flt(1.0f32, f) {
            1.0f32
        } else {
            f
        };
        ftoi(fmul(p1 as f32, t))
    } else {
        let f = fsub(1.0f32, fsub(1.0f32, fdiv(ang, 1.5707964f32)));
        let t = if flt(f, 0.0f32) {
            0.0f32
        } else if flt(1.0f32, f) {
            1.0f32
        } else {
            f
        };
        ftoi(fmul(p2 as f32, t))
    }
}

pub fn native_0228_turn_target_distance(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let slot_idx = c.u8(a + actor::SLOT_IDX) as u32;
    let s = a + actor::ROTATIONS + slot_idx.wrapping_mul(actor_rotation::SIZE);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    let target_yaw = c.float(s + actor_rotation::TARGET_YAW);
    let pose_yaw = c.float(st + actor_state::POSE_ROTATION_YAW);
    let diff_angle = fsub(target_yaw, pose_yaw);
    let wrapped = call::<f32>(c, F_Math_WrapAngle, &[diff_angle.into()]);
    let mut diff = call::<f32>(c, F_fabsf, &[wrapped.into()]);

    let res = if (v3 & 2) != 0 {
        diff = fdiv(diff, 3.1415927f32);
        if !flt(diff, 1.0f32) {
            diff = 1.0f32;
        }
        fmul(v1 as f32, diff)
    } else {
        diff = fdiv(diff, 1.5707964f32);
        if !flt(diff, 1.0f32) {
            diff = 1.0f32;
        }
        fmul(v2 as f32, diff)
    };
    ftoi(res)
}

pub fn native_00c9_get_entrance_at_camera_entry(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let cam = call::<u32>(c, F_AtelGetCameraInfo, &[a.into(), id.into()]);
    c.i16(cam + cam_info::H06) as f32
}

game! {
    F_Native_00c3_TurnIsActive => native_00c3_turn_is_active(u32) -> i32;
    F_Native_00c4_MoveIsActive => native_00c4_move_is_active(u32) -> i32;
    F_Native_00c5_SetTurnMotions => native_00c5_set_turn_motions(u32, u32, u32) -> i32;
    F_Native_00c6_GetTurnKind => native_00c6_get_turn_kind(u32) -> i32;
    F_Native_00c7_GetTurnMotion => native_00c7_get_turn_motion(u32, u32, u32) -> i32;
    F_Native_00c8_GetTurnFrames => native_00c8_get_turn_frames(u32, u32, u32) -> i32;
    F_Native_00c9_GetEntranceAtCameraEntry => native_00c9_get_entrance_at_camera_entry(u32, u32, u32) -> f32;
    F_Native_0228_TurnTargetDistance => native_0228_turn_target_distance(u32, u32, u32) -> i32;
}
