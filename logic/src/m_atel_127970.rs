//! Field-script opcode handlers: move and turn commands of actors (angles, speeds, steps, start and wait).
use crate::prelude::*;

const ATEL_MOVE_OPTIONS: i32 = 0xFF80;
const ATEL_MOVE_MODE: i32 = 0x007F;
const ATEL_MOVE_LINEAR: i32 = 7;
const ATEL_MOVE_SPLINE: i32 = 5;
const ATEL_MOVE_SPLINE_ALT: i32 = 6;
const ATEL_MOVE_ARC: i32 = 9;
const ATEL_MOVE_SNAP_POSITION: i32 = 0x0800;
const ATEL_ROT_OPTIONS: i32 = 0xFFE0;
const ATEL_ROT_MODE: i32 = 0x001F;
const ATEL_ROT_NEGATIVE: i32 = 0x0400;
const ATEL_ROT_POSITIVE: i32 = 0x0800;

mod actor {
    pub const SLOT_IDX: u32 = 0x32;
    pub const MOVEMENTS: u32 = 0x5b8;
    pub const ROTATIONS: u32 = 0x864;
}
mod bind {
    pub const ROTATION: u32 = 0x48;
}
mod state {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const MOVE_YAW: u32 = 0x20;
    pub const MOVE_PITCH: u32 = 0x24;
    pub const POSE_PITCH: u32 = 0x30;
    pub const POSE_YAW: u32 = 0x34;
    pub const POSE_ROLL: u32 = 0x38;
}
mod movement {
    pub const SIZE: u32 = 0x4c;
    pub const FLAGS: u32 = 0x2;
    pub const PROGRESS: u32 = 0x8;
    pub const DURATION_OR_STEP: u32 = 0xc;
    pub const F18: u32 = 0x18;
    pub const START_X: u32 = 0x1c;
    pub const TARGET_X: u32 = 0x28;
    pub const TARGET_Y: u32 = 0x2c;
    pub const ACCELERATION: u32 = 0x34;
    pub const ARRIVAL_RADIUS: u32 = 0x38;
    pub const F44: u32 = 0x44;
    pub const F48: u32 = 0x48;
}
mod rotation {
    pub const SIZE: u32 = 0x44;
    pub const FLAGS: u32 = 0x2;
    pub const PROGRESS: u32 = 0x8;
    pub const DURATION_OR_STEP: u32 = 0xc;
    pub const SPEED: u32 = 0x10;
    pub const TARGET_YAW: u32 = 0x20;
    pub const TARGET_PITCH: u32 = 0x24;
    pub const TARGET_ROLL: u32 = 0x28;
    pub const DELTA_YAW: u32 = 0x2c;
    pub const DELTA_PITCH: u32 = 0x30;
    pub const DELTA_ROLL: u32 = 0x34;
}

/// `&a->movements[a->slotIdx]`
fn cur_movement(c: &Ctx, a: u32) -> u32 {
    a + actor::MOVEMENTS + c.u8(a + actor::SLOT_IDX) as u32 * movement::SIZE
}

/// `&a->rotations[a->slotIdx]`
fn cur_rotation(c: &Ctx, a: u32) -> u32 {
    a + actor::ROTATIONS + c.u8(a + actor::SLOT_IDX) as u32 * rotation::SIZE
}

/// `a->slotIdx`
fn slot(c: &Ctx, a: u32) -> i32 {
    c.u8(a + actor::SLOT_IDX) as i32
}

/// `AtelGetSlotBind(a, a->slotIdx)->rotation`
fn slot_rotation(c: &mut Ctx, a: u32) -> u32 {
    let s = slot(c, a);
    let bind: u32 = call(c, F_AtelGetSlotBind, &[a.into(), s.into()]);
    c.word(bind + bind::ROTATION)
}

fn pos_work(c: &mut Ctx, a: u32) -> u32 {
    call(c, F_AtelGetPosWorkAdrs, &[a.into()])
}

fn cur_move_block(c: &mut Ctx, a: u32) -> u32 {
    call(c, F_AtelGetCurMoveBlock, &[a.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn wrap_angle(c: &mut Ctx, v: f32) -> f32 {
    call(c, F_Math_WrapAngle, &[v.into()])
}

fn read_vec3(c: &Ctx, p: u32) -> [f32; 3] {
    [c.float(p), c.float(p + 4), c.float(p + 8)]
}

fn write_vec3(c: &mut Ctx, p: u32, v: [f32; 3]) {
    c.set_float(p, v[0]);
    c.set_float(p + 4, v[1]);
    c.set_float(p + 8, v[2]);
}

/// Math_YawPitchTo through two float outputs on the stack; returns the second one (pitch).
fn yaw_pitch_to(c: &mut Ctx, from: [f32; 3], to: [f32; 3]) -> f32 {
    with_stack(c, 8, |c, out| {
        call::<()>(
            c,
            F_Math_YawPitchTo,
            &[
                out.into(),
                (out + 4).into(),
                from[0].into(),
                from[1].into(),
                from[2].into(),
                to[0].into(),
                to[1].into(),
                to[2].into(),
            ],
        );
        c.float(out + 4)
    })
}

/// Pops one float and passes it with the slot index to a setter that returns the float.
fn set_step_slot(c: &mut Ctx, a: u32, ctx: u32, setter: u32) -> f32 {
    let v = pop_float(c, a, ctx);
    let s = slot(c, a);
    call(c, setter, &[a.into(), s.into(), v.into()])
}

/// Pops one float and passes it to a setter for all slots; returns that float.
fn set_all_void(c: &mut Ctx, a: u32, ctx: u32, setter: u32) -> f32 {
    let v = pop_float(c, a, ctx);
    call::<()>(c, setter, &[a.into(), v.into()]);
    v
}

pub fn native_001c_move_set_frames(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let s = cur_movement(c, a);
    let x = pop_float(c, a, ctx);
    let y = pop_float(c, a, ctx);
    c.set_float(s + movement::DURATION_OR_STEP, x);
    c.set_float(s + movement::PROGRESS, y);
}

pub fn native_001d_turn_set_frames(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let info = slot_rotation(c, a);
    let scale = pop_float(c, a, ctx);
    let offset = pop_float(c, a, ctx);
    if flt(0.0, scale) {
        c.set_float(info + rotation::DURATION_OR_STEP, scale);
    } else {
        c.set_float(info + rotation::DURATION_OR_STEP, 1.0);
    }
    c.set_float(info + rotation::PROGRESS, offset);
    offset
}

pub fn native_001e_float_drop_top(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    pop_float(c, a, ctx);
    pop_float(c, a, ctx)
}

pub fn native_000d_get_last_event_jump_id(c: &mut Ctx) -> i32 {
    call(c, F_AtelGetLastEventJumpId, &[])
}

pub fn native_000e_get_last_event_jump_index(c: &mut Ctx) -> i32 {
    call(c, F_AtelGetLastEventJumpIndex, &[])
}

pub fn native_000f_get_now_event_jump_id(c: &mut Ctx) -> i32 {
    call(c, F_AtelGetNowEventJumpId, &[])
}

pub fn native_0010_get_now_event_jump_index(c: &mut Ctx) -> i32 {
    call(c, F_AtelGetNowEventJumpIndex, &[])
}

pub fn native_00b1_move_set_arc_start_speed_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let s = cur_movement(c, a);
    let v = pop_float(c, a, ctx);
    c.set_float(s + movement::F18, v);
    v
}

pub fn native_0018_move_start(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p3 = pop_int(c, a, ctx);
    let mut p2 = pop_int(c, a, ctx);
    let p1 = pop_int(c, a, ctx);
    let w = cur_move_block(c, a);

    call::<()>(c, F_AtelSetMoveHokanMode, &[a.into(), 0i32.into()]);
    match p2 & !ATEL_MOVE_OPTIONS {
        ATEL_MOVE_LINEAR => {
            let st = pos_work(c, a);
            let from = read_vec3(c, st);
            write_vec3(c, w + movement::START_X, from);
            c.set_float(w + movement::F18, 0.0);
            c.set_float(w + movement::PROGRESS, 0.0);
        }
        ATEL_MOVE_SPLINE | ATEL_MOVE_SPLINE_ALT => {
            c.set_float(w + movement::PROGRESS, 0.0);
        }
        ATEL_MOVE_ARC => {
            pos_work(c, a);
            let dy = fsub(c.float(w + movement::TARGET_Y), c.float(w + movement::START_X + 4));
            let mut h = if flt(0.0, dy) { -c.float(w + movement::F18) } else { c.float(w + movement::F18) };
            let mut t = fmul(fsub(dy, h), 2.0);
            if flt(t, 0.0) {
                t = -t;
                h = fsub(dy, fmul(t, 0.5));
            }
            c.set_float(w + movement::ACCELERATION, t);
            c.set_float(w + movement::F18, h);
            c.set_float(w + movement::PROGRESS, 0.0);
        }
        _ => {
            let d = c.float(w + movement::DURATION_OR_STEP);
            if !feq(d, 0.0) {
                c.set_float(w + movement::DURATION_OR_STEP, fdiv(1.0, d));
            }
        }
    }
    if feq(c.float(w + movement::ARRIVAL_RADIUS), 0.0) {
        p2 |= ATEL_MOVE_SNAP_POSITION;
    }
    call::<()>(c, F_Atel_StartMoveBlock, &[a.into(), p1.into(), p2.into(), p3.into()]);
    0
}

pub fn native_0019_turn_start(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p3 = pop_int(c, a, ctx);
    let mut p2 = pop_int(c, a, ctx);
    let p1 = pop_int(c, a, ctx);
    let info = slot_rotation(c, a);

    call::<()>(c, F_AtelSetMoveHokanMode, &[a.into(), 0i32.into()]);
    match p2 & !ATEL_ROT_OPTIONS {
        2 => {
            let mut v = ftoi(c.float(info + rotation::DELTA_YAW));
            if (p2 & ATEL_ROT_POSITIVE) != 0 && flt(0.0, v as f32) {
                v = ftoi(fsub(v as f32, 6.2831854820251465_f32));
            }
            if (p2 & ATEL_ROT_NEGATIVE) != 0 && flt(v as f32, 0.0) {
                v = ftoi(fadd(v as f32, 6.2831854820251465_f32));
            }
            c.set_float(info + rotation::PROGRESS, 0.0);
            let speed = c.float(info + rotation::SPEED);
            let q = fdiv(fmul(speed, 0.8333333134651184_f32), v as f32);
            c.set_float(info + rotation::DURATION_OR_STEP, q.abs());
        }
        3 | 4 => {}
        _ => {
            let d = c.float(info + rotation::DURATION_OR_STEP);
            if !feq(d, 0.0) {
                c.set_float(info + rotation::DURATION_OR_STEP, fdiv(1.0, d));
            }
        }
    }
    call::<()>(c, F_AtelStartTurnBlock, &[a.into(), p1.into(), p2.into(), p3.into()]);
    0
}

pub fn native_001a_move_wait(c: &mut Ctx, a: u32) -> i32 {
    let m = cur_movement(c, a);
    if (c.u16(m + movement::FLAGS) as i32 & ATEL_MOVE_MODE) != 0 { 0 } else { 5 }
}

pub fn native_001b_turn_wait(c: &mut Ctx, a: u32) -> i32 {
    let r = slot_rotation(c, a);
    if (c.u16(r + rotation::FLAGS) as i32 & ATEL_ROT_MODE) != 0 { 0 } else { 5 }
}

pub fn native_0016_move_set_speed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = pop_float(c, a, ctx);
    call::<()>(c, F_AtelSetCurMoveSpeed, &[a.into(), v.into()]);
    v
}

pub fn native_006c_move_set_speed_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetMoveSpeedAll)
}

pub fn native_002d_set_arrive_radius_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetMoveArrivalRadiusAll)
}

pub fn native_0011_map_change(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetEventJump2, &[y.into(), x.into(), 1i32.into()]);
    0
}

pub fn native_00ab_map_change(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetEventJump2, &[y.into(), x.into(), 1i32.into()]);
    0
}

pub fn native_010b_map_jump(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetEventJump2, &[y.into(), x.into(), 0i32.into()]);
    0
}

pub fn native_010c_map_change_default(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetEventJump2, &[y.into(), x.into(), 0i32.into()]);
    0
}

pub fn native_001f_get_yaw_to_move_target(c: &mut Ctx, a: u32) -> f32 {
    let st = pos_work(c, a);
    let m = cur_movement(c, a);
    let from = read_vec3(c, st);
    let to = read_vec3(c, m + movement::TARGET_X);
    call(c, F_Math_Atan2XZ, &[from[0].into(), from[2].into(), to[0].into(), to[2].into()])
}

pub fn native_00f4_angle_to_point(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let x = pop_float(c, a, ctx);
    pop_float(c, a, ctx); /* skipped operand */
    let z = pop_float(c, a, ctx);
    let from = read_vec3(c, st);
    call(c, F_Math_Atan2XZ, &[from[0].into(), from[2].into(), z.into(), x.into()])
}

pub fn native_0020_get_pitch_to_move_target(c: &mut Ctx, a: u32) -> f32 {
    let st = pos_work(c, a);
    let m = cur_movement(c, a);
    let from = read_vec3(c, st);
    let to = read_vec3(c, m + movement::TARGET_X);
    yaw_pitch_to(c, from, to)
}

pub fn native_00f5_pitch_to_point(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let q = pop_float(c, a, ctx);
    let r = pop_float(c, a, ctx);
    let from = read_vec3(c, st);
    yaw_pitch_to(c, from, [r, q, p])
}

pub fn native_0023_set_move_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let v = pop_float(c, a, ctx);
    c.set_float(st + state::MOVE_YAW, v);
    v
}

pub fn native_0024_set_move_pitch(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let v = pop_float(c, a, ctx);
    c.set_float(st + state::MOVE_PITCH, v);
    v
}

pub fn native_0021_move_set_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let s = cur_movement(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    c.set_float(s + movement::F44, v);
}

pub fn native_0022_turn_set_angle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let s = cur_movement(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    c.set_float(s + movement::F48, v);
}

pub fn native_0028_turn_set_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    let s = cur_rotation(c, a);
    c.set_float(s + rotation::TARGET_YAW, v);
    let diff = fsub(c.float(st + state::POSE_YAW), v);
    let d = wrap_angle(c, diff);
    c.set_float(s + rotation::DELTA_YAW, d);
    v
}

pub fn native_0029_turn_set_pitch(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    let s = cur_rotation(c, a);
    c.set_float(s + rotation::TARGET_PITCH, v);
    let diff = fsub(c.float(st + state::POSE_PITCH), v);
    let d = wrap_angle(c, diff);
    c.set_float(s + rotation::DELTA_PITCH, d);
    v
}

pub fn native_002a_turn_set_pitch(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    let s = cur_rotation(c, a);
    c.set_float(s + rotation::TARGET_ROLL, v);
    let diff = fsub(c.float(st + state::POSE_ROLL), v);
    let d = wrap_angle(c, diff);
    c.set_float(s + rotation::DELTA_ROLL, d);
    v
}

pub fn native_0025_pos_set_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    c.set_float(st + state::POSE_YAW, v);
    v
}

pub fn native_0026_set_rot_pitch(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    c.set_float(st + state::POSE_PITCH, v);
    v
}

pub fn native_0027_set_rot_roll(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = pos_work(c, a);
    let p = pop_float(c, a, ctx);
    let v = wrap_angle(c, p);
    c.set_float(st + state::POSE_ROLL, v);
    v
}

pub fn native_002b_move_set_yaw_step(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_step_slot(c, a, ctx, F_AtelSetMoveYawStep)
}

pub fn native_002c_move_set_pitch_step(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_step_slot(c, a, ctx, F_AtelSetMovePitchStep)
}

pub fn native_002e_turn_set_speed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_step_slot(c, a, ctx, F_AtelSetTurnSpeed)
}

pub fn native_00e3_turn_set_alternate_speed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_step_slot(c, a, ctx, F_AtelSetTurnAlternateSpeed)
}

pub fn native_002f_turn_set_pitch_step(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_step_slot(c, a, ctx, F_AtelSetTurnPitchStep)
}

pub fn native_0030_turn_set_roll_step(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_step_slot(c, a, ctx, F_AtelSetTurnRollStep)
}

pub fn native_006d_move_set_yaw_step_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetMoveYawStepAll)
}

pub fn native_006e_move_set_pitch_step_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetMovePitchStepAll)
}

pub fn native_006f_turn_set_speed_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetTurnSpeedAll)
}

pub fn native_00e4_turn_set_alternate_speed_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = pop_float(c, a, ctx);
    call::<f32>(c, F_AtelSetTurnAlternateSpeedAll, &[a.into(), v.into()]);
    v
}

pub fn native_0070_turn_set_pitch_step_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetTurnPitchStepAll)
}

pub fn native_0071_turn_set_roll_step_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    set_all_void(c, a, ctx, F_AtelSetTurnRollStepAll)
}

game! {
    F_Native_001c_MoveSetFrames => native_001c_move_set_frames(u32, u32, u32);
    F_Native_001d_TurnSetFrames => native_001d_turn_set_frames(u32, u32, u32) -> f32;
    F_Native_001e_FloatDropTop => native_001e_float_drop_top(u32, u32, u32) -> f32;
    F_Native_000d_GetLastEventJumpId => native_000d_get_last_event_jump_id() -> i32;
    F_Native_000e_GetLastEventJumpIndex => native_000e_get_last_event_jump_index() -> i32;
    F_Native_000f_GetNowEventJumpId => native_000f_get_now_event_jump_id() -> i32;
    F_Native_0010_GetNowEventJumpIndex => native_0010_get_now_event_jump_index() -> i32;
    F_Native_00b1_MoveSetArcStartSpeedY => native_00b1_move_set_arc_start_speed_y(u32, u32, u32) -> f32;
    F_Native_0018_MoveStart => native_0018_move_start(u32, u32, u32) -> i32;
    F_Native_0019_TurnStart => native_0019_turn_start(u32, u32, u32) -> i32;
    F_Native_001a_MoveWait => native_001a_move_wait(u32) -> i32;
    F_Native_001b_TurnWait => native_001b_turn_wait(u32) -> i32;
    F_Native_0016_MoveSetSpeed => native_0016_move_set_speed(u32, u32, u32) -> f32;
    F_Native_006c_MoveSetSpeedAll => native_006c_move_set_speed_all(u32, u32, u32) -> f32;
    F_Native_002d_SetArriveRadiusAll => native_002d_set_arrive_radius_all(u32, u32, u32) -> f32;
    F_Native_0011_MapChange => native_0011_map_change(u32, u32, u32) -> i32;
    F_Native_00ab_MapChange => native_00ab_map_change(u32, u32, u32) -> i32;
    F_Native_010b_MapJump => native_010b_map_jump(u32, u32, u32) -> i32;
    F_Native_010c_MapChangeDefault => native_010c_map_change_default(u32, u32, u32) -> i32;
    F_Native_001f_GetYawToMoveTarget => native_001f_get_yaw_to_move_target(u32) -> f32;
    F_Native_00f4_AngleToPoint => native_00f4_angle_to_point(u32, u32, u32) -> f32;
    F_Native_0020_GetPitchToMoveTarget => native_0020_get_pitch_to_move_target(u32) -> f32;
    F_Native_00f5_PitchToPoint => native_00f5_pitch_to_point(u32, u32, u32) -> f32;
    F_Native_0023_SetMoveYaw => native_0023_set_move_yaw(u32, u32, u32) -> f32;
    F_Native_0024_SetMovePitch => native_0024_set_move_pitch(u32, u32, u32) -> f32;
    F_Native_0021_MoveSetYaw => native_0021_move_set_yaw(u32, u32, u32);
    F_Native_0022_TurnSetAngle => native_0022_turn_set_angle(u32, u32, u32);
    F_Native_0028_TurnSetYaw => native_0028_turn_set_yaw(u32, u32, u32) -> f32;
    F_Native_0029_TurnSetPitch => native_0029_turn_set_pitch(u32, u32, u32) -> f32;
    F_Native_002a_TurnSetPitch => native_002a_turn_set_pitch(u32, u32, u32) -> f32;
    F_Native_0025_PosSetYaw => native_0025_pos_set_yaw(u32, u32, u32) -> f32;
    F_Native_0026_SetRotPitch => native_0026_set_rot_pitch(u32, u32, u32) -> f32;
    F_Native_0027_SetRotRoll => native_0027_set_rot_roll(u32, u32, u32) -> f32;
    F_Native_002b_MoveSetYawStep => native_002b_move_set_yaw_step(u32, u32, u32) -> f32;
    F_Native_002c_MoveSetPitchStep => native_002c_move_set_pitch_step(u32, u32, u32) -> f32;
    F_Native_002e_TurnSetSpeed => native_002e_turn_set_speed(u32, u32, u32) -> f32;
    F_Native_00e3_TurnSetAlternateSpeed => native_00e3_turn_set_alternate_speed(u32, u32, u32) -> f32;
    F_Native_002f_TurnSetPitchStep => native_002f_turn_set_pitch_step(u32, u32, u32) -> f32;
    F_Native_0030_TurnSetRollStep => native_0030_turn_set_roll_step(u32, u32, u32) -> f32;
    F_Native_006d_MoveSetYawStepAll => native_006d_move_set_yaw_step_all(u32, u32, u32) -> f32;
    F_Native_006e_MoveSetPitchStepAll => native_006e_move_set_pitch_step_all(u32, u32, u32) -> f32;
    F_Native_006f_TurnSetSpeedAll => native_006f_turn_set_speed_all(u32, u32, u32) -> f32;
    F_Native_00e4_TurnSetAlternateSpeedAll => native_00e4_turn_set_alternate_speed_all(u32, u32, u32) -> f32;
    F_Native_0070_TurnSetPitchStepAll => native_0070_turn_set_pitch_step_all(u32, u32, u32) -> f32;
    F_Native_0071_TurnSetRollStepAll => native_0071_turn_set_roll_step_all(u32, u32, u32) -> f32;
}
