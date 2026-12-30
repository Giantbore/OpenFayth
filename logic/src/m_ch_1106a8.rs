//! Character (Chr) flags and settings: hide bits, scale, offset, gravity, motion speed, matrix, weight, clip and moves.
use crate::prelude::*;

mod chr {
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Y: u32 = 0x64;
    pub const SCALE_Z: u32 = 0x68;
    pub const OFFSET_X: u32 = 0x70;
    pub const OFFSET_Y: u32 = 0x74;
    pub const OFFSET_Z: u32 = 0x78;
    pub const ORG_MATRIX: u32 = 0x110;
    pub const ORG_MATRIX_SCALE: u32 = 0x114;
    pub const RUN_SPEED: u32 = 0x17c;
    pub const CLIP_Z: u32 = 0x180;
    pub const HIDE_FLAGS: u32 = 0x18c;
    pub const GRAVITY_MODE: u32 = 0x18e;
    pub const SHADOW_MODE: u32 = 0x18f;
    pub const HIJU: u32 = 0x504;
    pub const WEIGHT: u32 = 0x50c;
    pub const MOTION_SPEED: u32 = 0x75c;
    pub const MOVES: u32 = 0x768;
    pub const FLAGS2: u32 = 0x828;
}

pub fn chr_set_hide_flags(c: &mut Ctx, chr: u32, on: i32, mask: i32) -> i32 {
    let hide = c.i8(chr + chr::HIDE_FLAGS) as i32;
    let old = ((hide & mask) != 0) as i32;

    if on != 0 {
        c.set_u8(chr + chr::HIDE_FLAGS, (hide | mask) as u8);
    } else {
        c.set_u8(chr + chr::HIDE_FLAGS, (hide & !mask) as u8);
        let flags2 = c.long(chr + chr::FLAGS2);
        c.set_long(chr + chr::FLAGS2, flags2 | (1u64 << 34));
    }
    old
}

pub fn ch_set_hide_event(c: &mut Ctx, a: u32, b: i32) -> i32 {
    chr_set_hide_flags(c, a, b, 1)
}

pub fn ch_set_hide_effect(c: &mut Ctx, a: u32, b: i32) -> i32 {
    chr_set_hide_flags(c, a, b, 2)
}

pub fn ch_set_hide_battle(c: &mut Ctx, a: u32, b: i32) -> i32 {
    chr_set_hide_flags(c, a, b, 0x10)
}

pub fn ch_get_hide(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::HIDE_FLAGS)
}

pub fn ch_get_hide_event(c: &mut Ctx, chr: u32) -> i32 {
    (c.u8(chr + chr::HIDE_FLAGS) & 1) as i32
}

pub fn ch_set_scale_all(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::SCALE_Z, v);
    c.set_float(chr + chr::SCALE_Y, v);
    c.set_float(chr + chr::SCALE_X, v);
}

pub fn ch_set_scale(c: &mut Ctx, chr: u32, mask: i32, x: f32, y: f32, z: f32) {
    if (mask & 1) != 0 {
        c.set_float(chr + chr::SCALE_X, x);
    }
    if (mask & 2) != 0 {
        c.set_float(chr + chr::SCALE_Y, y);
    }
    if (mask & 4) != 0 {
        c.set_float(chr + chr::SCALE_Z, z);
    }
}

pub fn ch_set_offset(c: &mut Ctx, chr: u32, x: f32, y: f32, z: f32) {
    c.set_float(chr + chr::OFFSET_X, x);
    c.set_float(chr + chr::OFFSET_Y, y);
    c.set_float(chr + chr::OFFSET_Z, z);
}

pub fn ch_get_scale_x(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::SCALE_X)
}

pub fn ch_get_scale_y(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::SCALE_Y)
}

pub fn ch_get_scale_z(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::SCALE_Z)
}

pub fn ch_get_scale(c: &mut Ctx, chr: u32, x: u32, y: u32, z: u32) {
    if x != 0 {
        let v = c.float(chr + chr::SCALE_X);
        c.set_float(x, v);
    }
    if y != 0 {
        let v = c.float(chr + chr::SCALE_Y);
        c.set_float(y, v);
    }
    if z != 0 {
        let v = c.float(chr + chr::SCALE_Z);
        c.set_float(z, v);
    }
}

pub fn ch_set_grav_mode(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u8(chr + chr::GRAVITY_MODE, v as u8);
}

pub fn ch_get_grav_mode(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::GRAVITY_MODE)
}

pub fn ch_set_motion_speed(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u16(chr + chr::MOTION_SPEED, v as u16);
}

pub fn ch_get_motion_speed(c: &mut Ctx, chr: u32) -> i16 {
    c.i16(chr + chr::MOTION_SPEED)
}

pub fn ch_set_org_matrix(c: &mut Ctx, chr: u32, matrix: u32) {
    c.set_word(chr + chr::ORG_MATRIX, matrix);
}

pub fn ch_set_org_matrix_scale(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::ORG_MATRIX_SCALE, v);
}

pub fn ch_get_org_matrix(c: &mut Ctx, chr: u32) -> u32 {
    c.word(chr + chr::ORG_MATRIX)
}

pub fn ch_set_hiju(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::HIJU, v);
}

pub fn ch_motion_set_moves(c: &mut Ctx, chr: u32, i: i32, v: i32) {
    let index = (i as u32).wrapping_mul(4);
    let value = if v == -1 {
        c.int(g_ChrDefaultMoves.wrapping_add(index))
    } else {
        v
    };
    c.set_int(chr + chr::MOVES + index, value);
}

pub fn ch_move_set_chg_run(c: &mut Ctx, chr: u32, v: f32) -> f32 {
    let old = c.float(chr + chr::RUN_SPEED);
    if flt(0.0, v) {
        c.set_float(chr + chr::RUN_SPEED, v);
    } else {
        c.set_float(chr + chr::RUN_SPEED, 18.0);
    }
    old
}

pub fn ch_set_shadow_mode(c: &mut Ctx, chr: u32, v: i32) -> i8 {
    let old = c.i8(chr + chr::SHADOW_MODE);
    c.set_u8(chr + chr::SHADOW_MODE, v as u8);
    old
}

pub fn ch_set_weight(c: &mut Ctx, chr: u32, v: f32) -> f32 {
    let old = c.float(chr + chr::WEIGHT);
    c.set_float(chr + chr::WEIGHT, v);
    old
}

pub fn ch_set_clip_z(c: &mut Ctx, chr: u32, v: f32) -> f32 {
    let old = fdiv(c.float(chr + chr::CLIP_Z), 10.0);
    c.set_float(chr + chr::CLIP_Z, fmul(v, 10.0));
    old
}

pub fn ch_get_res_hide(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::HIDE_FLAGS)
}

pub fn ch_set_res_hide(c: &mut Ctx, chr: u32, v: i8) {
    c.set_u8(chr + chr::HIDE_FLAGS, v as u8);
}

game! {
    F_Chr_SetHideFlags => chr_set_hide_flags(u32, i32, i32) -> i32;
    F_Ch_SetHideEvent => ch_set_hide_event(u32, i32) -> i32;
    F_Ch_SetHideEffect => ch_set_hide_effect(u32, i32) -> i32;
    F_Ch_SetHideBattle => ch_set_hide_battle(u32, i32) -> i32;
    F_Ch_GetHide => ch_get_hide(u32) -> i8;
    F_Ch_GetHideEvent => ch_get_hide_event(u32) -> i32;
    F_Ch_SetScaleAll => ch_set_scale_all(u32, f32);
    F_Ch_SetScale => ch_set_scale(u32, i32, f32, f32, f32);
    F_Ch_SetOffset => ch_set_offset(u32, f32, f32, f32);
    F_Ch_GetScaleX => ch_get_scale_x(u32) -> f32;
    F_Ch_GetScaleY => ch_get_scale_y(u32) -> f32;
    F_Ch_GetScaleZ => ch_get_scale_z(u32) -> f32;
    F_Ch_GetScale => ch_get_scale(u32, u32, u32, u32);
    F_Ch_SetGravMode => ch_set_grav_mode(u32, i32);
    F_Ch_GetGravMode => ch_get_grav_mode(u32) -> i8;
    F_Ch_SetMotionSpeed => ch_set_motion_speed(u32, i32);
    F_Ch_GetMotionSpeed => ch_get_motion_speed(u32) -> i16;
    F_Ch_SetOrgMatrix => ch_set_org_matrix(u32, u32);
    F_Ch_SetOrgMatrixScale => ch_set_org_matrix_scale(u32, f32);
    F_Ch_GetOrgMatrix => ch_get_org_matrix(u32) -> u32;
    F_Ch_SetHiju => ch_set_hiju(u32, f32);
    F_Ch_MotionSetMoves => ch_motion_set_moves(u32, i32, i32);
    F_Ch_MoveSetChgRun => ch_move_set_chg_run(u32, f32) -> f32;
    F_Ch_SetShadowMode => ch_set_shadow_mode(u32, i32) -> i8;
    F_Ch_SetWeight => ch_set_weight(u32, f32) -> f32;
    F_Ch_SetClipZ => ch_set_clip_z(u32, f32) -> f32;
    F_Ch_GetResHide => ch_get_res_hide(u32) -> i8;
    F_Ch_SetResHide => ch_set_res_hide(u32, i8);
}
