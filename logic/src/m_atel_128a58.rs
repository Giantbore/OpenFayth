//! Field-script opcode handlers: workers, triggers, pad input, party sound and message windows.
use crate::prelude::*;

const ATEL_ACTOR_SLOTS: i32 = 9;
const ATEL_BIND_CHARACTER: u8 = 1;
const ATEL_TRIGGER_ENABLED: i32 = 1 << 7;
const ATEL_TRIGGER_DIRTY: i32 = 1 << 16;

mod actor {
    pub const HDR: u32 = 0x00;
    pub const CHARACTER: u32 = 0x9c;
    pub const SLOT_IDX: u32 = 0x32;
    pub const ID: u32 = 0x2e;
    pub const FLAGS: u32 = 0x34;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const SYSTEM_EVENT_MASK: u32 = 0xab;
    pub const SOUND_ID: u32 = 0xaf;
}
mod hdr {
    pub const TYPE: u32 = 0x00;
}
mod ctrl {
    pub const CONTROLLER_ID: u32 = 0x1a;
}
mod bind {
    pub const ROTATION: u32 = 0x48;
}
mod rot {
    pub const SAVED_YAW: u32 = 0x38;
    pub const SAVED_PITCH: u32 = 0x3c;
    pub const SAVED_ROLL: u32 = 0x40;
}
mod state {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x04;
    pub const Z: u32 = 0x08;
    pub const HALF_HEIGHT: u32 = 0x1c;
    pub const BOX_HALF_WIDTH: u32 = 0x30;
    pub const BOX_YAW: u32 = 0x34;
    pub const BOX_HALF_DEPTH: u32 = 0x38;
    pub const FACING_ANGLE: u32 = 0x3c;
    pub const INTERACTION_RADIUS: u32 = 0x40;
    pub const F44: u32 = 0x44;
    pub const CONTACT_RADIUS: u32 = 0x48;
    pub const F4C: u32 = 0x4c;
}
mod msg {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x02;
    pub const MESSAGE: u32 = 0x08;
    pub const ALTERNATE: u32 = 0x0c;
    pub const OPTIONS: u32 = 0x16;
    pub const MESSAGE_TYPE: u32 = 0x18;
    pub const ALIGNMENT: u32 = 0x1c;
    pub const MODE: u32 = 0x20;
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

fn push_float(c: &mut Ctx, a: u32, ctx: u32, v: f32) {
    call::<()>(c, F_AtelPushStackFloat, &[a.into(), ctx.into(), v.into()]);
}

fn basic_work(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetBasicWork, &[id.into()])
}

fn pos_work(c: &mut Ctx, a: u32) -> u32 {
    call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()])
}

fn cur_ctrl_work(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_AtelGetCurCtrlWork, &[])
}

fn mes_win_work(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetMesWinWork, &[id.into()])
}

fn slot_bind(c: &mut Ctx, a: u32) -> u32 {
    let slot = c.u8(a + actor::SLOT_IDX) as i32;
    call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot.into()])
}

fn turn_saved(c: &mut Ctx, a: u32, off: u32) -> f32 {
    let b = slot_bind(c, a);
    let r = c.word(b + bind::ROTATION);
    c.float(r + off)
}

fn actor_type(c: &Ctx, a: u32) -> u8 {
    let h = c.word(a + actor::HDR);
    c.u8(h + hdr::TYPE)
}

fn set_trigger_dirty(c: &mut Ctx, a: u32) {
    let w = c.int(a + actor::FLAGS);
    c.set_int(a + actor::FLAGS, w | ATEL_TRIGGER_DIRTY);
}

fn controller_bind(c: &mut Ctx, mask: i32) -> i32 {
    call::<i32>(c, F_TkGetControlerBind, &[0i32.into(), 0i32.into(), mask.into()])
}

fn save_config_english(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetSaveConfigEnglish, &[])
}

fn bit_of(v: i32, bit: i32) -> i32 {
    v.wrapping_shr(bit as u32) & 1
}

/// Sound of a party member: its voice id, and the sound event attached to its feet.
fn set_sound(c: &mut Ctx, o: u32, sound: i32) {
    if c.u8(o + actor::BINDING_TYPE) == ATEL_BIND_CHARACTER {
        let chr = c.word(o + actor::CHARACTER);
        if chr != 0 {
            call::<()>(c, F_Ch_SoundSetId, &[chr.into(), sound.into()]);
        }
    }
    c.set_u8(o + actor::SOUND_ID, sound as u8);
    let id = c.u16(o + actor::ID) as i32;
    call::<()>(c, F_SndEventSetPcToActorFoot, &[sound.into(), id.into()]);
}

pub fn native_0036_worker_stop_move_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    for i in 0..ATEL_ACTOR_SLOTS {
        call::<i32>(c, F_Script_StopMove, &[t.into(), i.into()]);
    }
    0
}

pub fn native_0077_worker_stop_move(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    call::<i32>(c, F_Script_StopMove, &[t.into(), (-1i32).into()]);
    0
}

pub fn native_0037_worker_stop_turn_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    for i in 0..ATEL_ACTOR_SLOTS {
        call::<i32>(c, F_Script_StopTurn, &[t.into(), i.into()]);
    }
    0
}

pub fn native_0078_worker_stop_turn(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    call::<i32>(c, F_Script_StopTurn, &[t.into(), (-1i32).into()]);
    0
}

pub fn native_0033_get_worker_id(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let t = if id < 0 { a } else { basic_work(c, id) };
    c.u16(t + actor::ID) as i32
}

pub fn native_0038_get_worker_x(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    let p = pos_work(c, t);
    c.float(p + state::X)
}

pub fn native_0039_get_worker_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    let p = pos_work(c, t);
    c.float(p + state::Y)
}

pub fn native_003a_get_worker_z(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = pop_int(c, a, ctx);
    let t = basic_work(c, id);
    let p = pos_work(c, t);
    c.float(p + state::Z)
}

pub fn native_0034_enable_trigger(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let m = c.u8(a + actor::SYSTEM_EVENT_MASK) as i32 | 1i32.wrapping_shl(n as u32);
    c.set_u8(a + actor::SYSTEM_EVENT_MASK, m as u8);
    n
}

pub fn native_0035_disable_trigger(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let m = c.u8(a + actor::SYSTEM_EVENT_MASK) as i32 & !1i32.wrapping_shl(n as u32);
    c.set_u8(a + actor::SYSTEM_EVENT_MASK, m as u8);
    0
}

pub fn native_003d_copy_turn_angles_all(c: &mut Ctx, a: u32) -> i32 {
    call::<()>(c, F_Atel_CopyTurnAngles, &[a.into(), 0xFFi32.into()]);
    0
}

pub fn native_003e_copy_turn_angles(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_CopyTurnAngles, &[a.into(), v.into()]);
    0
}

pub fn native_003f_turn_get_saved_yaw(c: &mut Ctx, a: u32) -> f32 {
    turn_saved(c, a, rot::SAVED_YAW)
}

pub fn native_0040_turn_get_saved_pitch(c: &mut Ctx, a: u32) -> f32 {
    turn_saved(c, a, rot::SAVED_PITCH)
}

pub fn native_0041_turn_get_saved_roll(c: &mut Ctx, a: u32) -> f32 {
    turn_saved(c, a, rot::SAVED_ROLL)
}

pub fn native_0043_set_player(c: &mut Ctx, a: u32) -> i32 {
    let id = c.u16(a + actor::ID) as i32;
    call::<()>(c, F_Event_SetPlayer, &[id.into()]);
    id
}

pub fn native_0042_set_party_index(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let g = cur_ctrl_work(c);
    let v = pop_int(c, a, ctx);
    if actor_type(c, a) == 1 {
        c.set_int(a + actor::BOUND_PC_ID, v);
        call::<()>(c, F_TkChSetBattleChrNum, &[a.into()]);
    }
    let z = if v == 0 { 1 } else { 0 };
    call::<i32>(c, F_AtelSetActorUcEnable, &[a.into(), z.into()]);
    call::<()>(c, F_Atel_UcRestore, &[]);
    let s = if v < 0 || v >= 8 { 0xF } else { v };
    if c.u16(g + ctrl::CONTROLLER_ID) == 0 {
        set_sound(c, a, s);
    }
    v
}

pub fn native_0158_party_slot_set(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let g = cur_ctrl_work(c);
    if c.u16(g + ctrl::CONTROLLER_ID) == 0 {
        set_sound(c, a, v);
    }
    v
}

pub fn native_0159_party_slot_set_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let g = cur_ctrl_work(c);
    let v = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let o = basic_work(c, id);
    if c.u16(g + ctrl::CONTROLLER_ID) == 0 {
        set_sound(c, o, v);
    }
    v
}

pub fn native_0044_pad_held(c: &mut Ctx) -> i32 {
    let m = call::<i32>(c, F_AtelGetPadHeld, &[]);
    controller_bind(c, m)
}

pub fn native_0045_pad_repeat(c: &mut Ctx) -> i32 {
    let m = call::<i32>(c, F_AtelGetControlerRept, &[]);
    controller_bind(c, m)
}

pub fn native_024f_pad_repeat2(c: &mut Ctx) -> i32 {
    let m = call::<i32>(c, F_AtelGetPadRept2, &[]);
    controller_bind(c, m)
}

pub fn native_0046_pad_pressed(c: &mut Ctx) -> i32 {
    let m = call::<i32>(c, F_AtelGetControler, &[]);
    controller_bind(c, m)
}

pub fn native_0047_pad_map_buttons(c: &mut Ctx) -> i32 {
    let m = call::<i32>(c, F_AtelGetPadTrigR, &[]);
    controller_bind(c, m)
}

pub fn native_0048_pad_held_raw(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetPadHeld, &[])
}

pub fn native_0049_pad_repeat_raw(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetControlerRept, &[])
}

pub fn native_0250_pad_repeat2_raw(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetPadRept2, &[])
}

pub fn native_004a_pad_pressed_raw(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetControler, &[])
}

pub fn native_004b_pad_get_buttons_low(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetPadTrigR, &[])
}

pub fn native_004c_pad_is_held(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetPadHeld, &[]);
    bit_of(controller_bind(c, m), bit)
}

pub fn native_004f_pad_is_repeat(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetControlerRept, &[]);
    bit_of(controller_bind(c, m), bit)
}

pub fn native_0251_pad_is_repeat2(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetPadRept2, &[]);
    bit_of(controller_bind(c, m), bit)
}

pub fn native_004d_pad_is_pressed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetControler, &[]);
    bit_of(controller_bind(c, m), bit)
}

pub fn native_004e_pad_test_map_button(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetPadTrigR, &[]);
    bit_of(controller_bind(c, m), bit)
}

pub fn native_0050_pad_is_held_raw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetPadHeld, &[]);
    bit_of(m, bit)
}

pub fn native_0053_pad_is_repeat_raw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetControlerRept, &[]);
    bit_of(m, bit)
}

pub fn native_0252_pad_is_repeat2_raw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetPadRept2, &[]);
    bit_of(m, bit)
}

pub fn native_0051_pad_is_pressed_raw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetControler, &[]);
    bit_of(m, bit)
}

pub fn native_0052_pad_test_button_bit(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let bit = pop_int(c, a, ctx);
    let m = call::<i32>(c, F_AtelGetPadTrigR, &[]);
    bit_of(m, bit)
}

pub fn native_009b_trigger_set_line_vec(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let p2_operand = pop_int(c, a, ctx) as u32;
    let i1 = pop_int(c, a, ctx);
    let mut p1 = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (i1 as u32).into()]);
    let mut p2 = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), p2_operand.into()]);
    for _ in 0..3 {
        let v = c.float(p1);
        push_float(c, a, ctx, v);
        p1 += 4;
    }
    for _ in 0..3 {
        let v = c.float(p2);
        push_float(c, a, ctx, v);
        p2 += 4;
    }
    call::<i32>(c, F_Native_0054_TriggerSetLine, &[a.into(), op.into(), ctx.into()])
}

pub fn native_0055_trigger_set_radius(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let st = pos_work(c, a);
    let f = pop_float(c, a, ctx);
    let t = actor_type(c, a);
    if t == 2 || t == 5 || t == 3 || t == 6 {
        c.set_float(st + state::HALF_HEIGHT, f);
        set_trigger_dirty(c, a);
        return 1;
    }
    0
}

pub fn native_0056_trigger_set_active(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = (pop_int(c, a, ctx) != 0) as i32;
    let t = actor_type(c, a);
    if t == 2 || t == 3 || t == 5 || t == 6 {
        let w = c.int(a + actor::FLAGS);
        c.set_int(a + actor::FLAGS, (w & !ATEL_TRIGGER_ENABLED) | (v << 7) | ATEL_TRIGGER_DIRTY);
        return 1;
    }
    0
}

pub fn native_0132_worker_trigger_set_active(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut v = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let o = basic_work(c, id);
    if v != 0 {
        v = 1;
    }
    let t = c.u8(c.word(o + actor::HDR) + hdr::TYPE);
    if t == 2 || t == 3 || t == 5 || t == 6 {
        let w = c.int(o + actor::FLAGS);
        c.set_int(o + actor::FLAGS, (w & !ATEL_TRIGGER_ENABLED) | ((v & 1) << 7) | ATEL_TRIGGER_DIRTY);
        return 1;
    }
    0
}

pub fn native_005c_trigger_set_active2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    native_0056_trigger_set_active(c, a, op, ctx)
}

pub fn native_0133_worker_trigger_set_active(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    native_0132_worker_trigger_set_active(c, a, op, ctx)
}

pub fn native_0057_trigger_set_point(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let position = pos_work(c, a);
    let z = pop_float(c, a, ctx);
    let y = pop_float(c, a, ctx);
    let x = pop_float(c, a, ctx);
    let t = actor_type(c, a);
    if t == 3 || t == 6 {
        c.set_float(position + state::X, x);
        c.set_float(position + state::Y, y);
        c.set_float(position + state::Z, z);
        let w = c.int(a + actor::FLAGS);
        c.set_int(a + actor::FLAGS, w | ATEL_TRIGGER_ENABLED | ATEL_TRIGGER_DIRTY);
        return 1;
    }
    0
}

pub fn native_0059_trigger_set_point(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let position = pos_work(c, a);
    let half_height = pop_float(c, a, ctx);
    let half_depth = pop_float(c, a, ctx);
    let half_width = pop_float(c, a, ctx);
    let t = actor_type(c, a);
    if t == 3 || t == 6 {
        c.set_float(position + state::BOX_HALF_WIDTH, half_width);
        c.set_float(position + state::BOX_HALF_DEPTH, half_depth);
        c.set_float(position + state::HALF_HEIGHT, half_height);
        set_trigger_dirty(c, a);
        return 1;
    }
    0
}

pub fn native_0058_trigger_set_point_default(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    push_float(c, a, ctx, -1.0f32);
    native_0059_trigger_set_point(c, a, op, ctx)
}

pub fn native_005a_trigger_set_point_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let st = pos_work(c, a);
    let v = pop_float(c, a, ctx);
    let t = actor_type(c, a);
    if t == 3 || t == 6 {
        c.set_float(st + state::BOX_YAW, v);
        set_trigger_dirty(c, a);
        return 0;
    }
    0
}

pub fn native_0085_set_touch_range(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let st = pos_work(c, a);
    let v = pop_float(c, a, ctx);
    c.set_float(st + state::CONTACT_RADIUS, v);
    set_trigger_dirty(c, a);
    1
}

pub fn native_005b_set_touch_range(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    native_0085_set_touch_range(c, a, op, ctx)
}

pub fn native_005d_control_enable(c: &mut Ctx) -> i32 {
    call::<()>(c, F_AtelUcOn, &[]);
    1
}

pub fn native_005e_control_disable(c: &mut Ctx) -> i32 {
    call::<()>(c, F_AtelUcOff, &[]);
    0
}

pub fn native_0060_set_own_user_control(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let r = call::<i32>(c, F_AtelSetActorUcEnable, &[a.into(), v.into()]);
    call::<()>(c, F_Atel_UcRestore, &[]);
    r
}

pub fn native_0031_enable_own_user_control(c: &mut Ctx, a: u32) -> i32 {
    call::<i32>(c, F_AtelSetActorUcEnable, &[a.into(), 1i32.into()]);
    call::<()>(c, F_Atel_UcRestore, &[]);
    1
}

pub fn native_0032_disable_own_user_control(c: &mut Ctx, a: u32) -> i32 {
    call::<i32>(c, F_AtelSetActorUcEnable, &[a.into(), 0i32.into()]);
    call::<()>(c, F_Atel_UcRestore, &[]);
    0
}

pub fn native_0061_set_talk_range(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let st = pos_work(c, a);
    let f = pop_float(c, a, ctx);
    c.set_float(st + state::INTERACTION_RADIUS, ftoi(f) as f32);
    set_trigger_dirty(c, a);
}

pub fn func_00129c38(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let st = pos_work(c, a);
    let f = pop_float(c, a, ctx);
    c.set_float(st + state::F44, ftoi(f) as f32);
    set_trigger_dirty(c, a);
}

pub fn native_0063_set_talk_angle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let st = pos_work(c, a);
    let v = pop_float(c, a, ctx);
    c.set_float(st + state::FACING_ANGLE, v);
    set_trigger_dirty(c, a);
}

pub fn func_00129d08(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let st = pos_work(c, a);
    let v = pop_float(c, a, ctx);
    c.set_float(st + state::F4C, v);
    set_trigger_dirty(c, a);
}

pub fn native_0064_msg_set_text(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let src = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);
    let message = call::<u32>(c, F_Msg_Text, &[src.into()]);
    c.set_word(e + msg::MESSAGE, message);
    let alternate = call::<u32>(c, F_Msg_Text1, &[src.into()]);
    c.set_word(e + msg::ALTERNATE, alternate);
    let eng = save_config_english(c);
    let opt = call::<i32>(c, F_AtelGetMessageOptions, &[src.into(), eng.into()]);
    c.set_u16(e + msg::OPTIONS, opt as u16);
    0
}

pub fn native_0141_msg_set_text_var(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop_int(c, a, ctx);
    let q = pop_int(c, a, ctx);
    let r = pop_int(c, a, ctx);
    let p = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (p as u32).into()]);
    let e = mes_win_work(c, r);
    c.set_word(e + msg::MESSAGE, p);
    c.set_word(e + msg::ALTERNATE, p);
    c.set_u16(e + msg::OPTIONS, q as u16);
    0
}

pub fn native_015a_msg_set_text_raw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop_int(c, a, ctx);
    let q = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);
    c.set_word(e + msg::ALTERNATE, p as u32);
    c.set_word(e + msg::MESSAGE, p as u32);
    c.set_u16(e + msg::OPTIONS, q as u16);
    0
}

pub fn native_007b_msg_get_text(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let eng = save_config_english(c);
    let v = if eng != 0 {
        call::<u32>(c, F_Msg_Text1, &[id.into()])
    } else {
        call::<u32>(c, F_Msg_Text, &[id.into()])
    };
    call::<i32>(c, F_TOGetMessageSizePackedStub, &[v.into()])
}

pub fn native_0065_msg_set_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop_int(c, a, ctx);
    let q = pop_int(c, a, ctx);
    let r = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);
    c.set_u8(e + msg::ALIGNMENT, p as u8);
    c.set_u16(e + msg::X, r as u16);
    c.set_u16(e + msg::Y, q as u16);
    0
}

pub fn native_0066_msg_set_style(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);
    c.set_u8(e + msg::MODE, v as u8);
    id
}

pub fn native_009d_msg_set_flags(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);
    c.set_int(e + msg::MESSAGE_TYPE, v);
    id
}

game! {
    F_Native_0036_WorkerStopMoveAll => native_0036_worker_stop_move_all(u32, u32, u32) -> i32;
    F_Native_0077_WorkerStopMove => native_0077_worker_stop_move(u32, u32, u32) -> i32;
    F_Native_0037_WorkerStopTurnAll => native_0037_worker_stop_turn_all(u32, u32, u32) -> i32;
    F_Native_0078_WorkerStopTurn => native_0078_worker_stop_turn(u32, u32, u32) -> i32;
    F_Native_0033_GetWorkerId => native_0033_get_worker_id(u32, u32, u32) -> i32;
    F_Native_0038_GetWorkerX => native_0038_get_worker_x(u32, u32, u32) -> f32;
    F_Native_0039_GetWorkerY => native_0039_get_worker_y(u32, u32, u32) -> f32;
    F_Native_003a_GetWorkerZ => native_003a_get_worker_z(u32, u32, u32) -> f32;
    F_Native_0034_EnableTrigger => native_0034_enable_trigger(u32, u32, u32) -> i32;
    F_Native_0035_DisableTrigger => native_0035_disable_trigger(u32, u32, u32) -> i32;
    F_Native_003d_CopyTurnAnglesAll => native_003d_copy_turn_angles_all(u32) -> i32;
    F_Native_003e_CopyTurnAngles => native_003e_copy_turn_angles(u32, u32, u32) -> i32;
    F_Native_003f_TurnGetSavedYaw => native_003f_turn_get_saved_yaw(u32) -> f32;
    F_Native_0040_TurnGetSavedPitch => native_0040_turn_get_saved_pitch(u32) -> f32;
    F_Native_0041_TurnGetSavedRoll => native_0041_turn_get_saved_roll(u32) -> f32;
    F_Native_0043_SetPlayer => native_0043_set_player(u32) -> i32;
    F_Native_0042_SetPartyIndex => native_0042_set_party_index(u32, u32, u32) -> i32;
    F_Native_0158_PartySlotSet => native_0158_party_slot_set(u32, u32, u32) -> i32;
    F_Native_0159_PartySlotSetOf => native_0159_party_slot_set_of(u32, u32, u32) -> i32;
    F_Native_0044_PadHeld => native_0044_pad_held() -> i32;
    F_Native_0045_PadRepeat => native_0045_pad_repeat() -> i32;
    F_Native_024f_PadRepeat2 => native_024f_pad_repeat2() -> i32;
    F_Native_0046_PadPressed => native_0046_pad_pressed() -> i32;
    F_Native_0047_PadMapButtons => native_0047_pad_map_buttons() -> i32;
    F_Native_0048_PadHeldRaw => native_0048_pad_held_raw() -> i32;
    F_Native_0049_PadRepeatRaw => native_0049_pad_repeat_raw() -> i32;
    F_Native_0250_PadRepeat2Raw => native_0250_pad_repeat2_raw() -> i32;
    F_Native_004a_PadPressedRaw => native_004a_pad_pressed_raw() -> i32;
    F_Native_004b_PadGetButtonsLow => native_004b_pad_get_buttons_low() -> i32;
    F_Native_004c_PadIsHeld => native_004c_pad_is_held(u32, u32, u32) -> i32;
    F_Native_004f_PadIsRepeat => native_004f_pad_is_repeat(u32, u32, u32) -> i32;
    F_Native_0251_PadIsRepeat2 => native_0251_pad_is_repeat2(u32, u32, u32) -> i32;
    F_Native_004d_PadIsPressed => native_004d_pad_is_pressed(u32, u32, u32) -> i32;
    F_Native_004e_PadTestMapButton => native_004e_pad_test_map_button(u32, u32, u32) -> i32;
    F_Native_0050_PadIsHeldRaw => native_0050_pad_is_held_raw(u32, u32, u32) -> i32;
    F_Native_0053_PadIsRepeatRaw => native_0053_pad_is_repeat_raw(u32, u32, u32) -> i32;
    F_Native_0252_PadIsRepeat2Raw => native_0252_pad_is_repeat2_raw(u32, u32, u32) -> i32;
    F_Native_0051_PadIsPressedRaw => native_0051_pad_is_pressed_raw(u32, u32, u32) -> i32;
    F_Native_0052_PadTestButtonBit => native_0052_pad_test_button_bit(u32, u32, u32) -> i32;
    F_Native_009b_TriggerSetLineVec => native_009b_trigger_set_line_vec(u32, u32, u32) -> i32;
    F_Native_0055_TriggerSetRadius => native_0055_trigger_set_radius(u32, u32, u32) -> i32;
    F_Native_0056_TriggerSetActive => native_0056_trigger_set_active(u32, u32, u32) -> i32;
    F_Native_0132_WorkerTriggerSetActive => native_0132_worker_trigger_set_active(u32, u32, u32) -> i32;
    F_Native_005c_TriggerSetActive2 => native_005c_trigger_set_active2(u32, u32, u32) -> i32;
    F_Native_0133_WorkerTriggerSetActive => native_0133_worker_trigger_set_active(u32, u32, u32) -> i32;
    F_Native_0057_TriggerSetPoint => native_0057_trigger_set_point(u32, u32, u32) -> i32;
    F_Native_0059_TriggerSetPoint => native_0059_trigger_set_point(u32, u32, u32) -> i32;
    F_Native_0058_TriggerSetPointDefault => native_0058_trigger_set_point_default(u32, u32, u32) -> i32;
    F_Native_005a_TriggerSetPointYaw => native_005a_trigger_set_point_yaw(u32, u32, u32) -> i32;
    F_Native_0085_SetTouchRange => native_0085_set_touch_range(u32, u32, u32) -> i32;
    F_Native_005b_SetTouchRange => native_005b_set_touch_range(u32, u32, u32) -> i32;
    F_Native_005d_ControlEnable => native_005d_control_enable() -> i32;
    F_Native_005e_ControlDisable => native_005e_control_disable() -> i32;
    F_Native_0060_SetOwnUserControl => native_0060_set_own_user_control(u32, u32, u32) -> i32;
    F_Native_0031_EnableOwnUserControl => native_0031_enable_own_user_control(u32) -> i32;
    F_Native_0032_DisableOwnUserControl => native_0032_disable_own_user_control(u32) -> i32;
    F_Native_0061_SetTalkRange => native_0061_set_talk_range(u32, u32, u32);
    F_func_00129C38 => func_00129c38(u32, u32, u32);
    F_Native_0063_SetTalkAngle => native_0063_set_talk_angle(u32, u32, u32);
    F_func_00129D08 => func_00129d08(u32, u32, u32);
    F_Native_0064_MsgSetText => native_0064_msg_set_text(u32, u32, u32) -> i32;
    F_Native_0141_MsgSetTextVar => native_0141_msg_set_text_var(u32, u32, u32) -> i32;
    F_Native_015a_MsgSetTextRaw => native_015a_msg_set_text_raw(u32, u32, u32) -> i32;
    F_Native_007b_MsgGetText => native_007b_msg_get_text(u32, u32, u32) -> i32;
    F_Native_0065_MsgSetPos => native_0065_msg_set_pos(u32, u32, u32) -> i32;
    F_Native_0066_MsgSetStyle => native_0066_msg_set_style(u32, u32, u32) -> i32;
    F_Native_009d_MsgSetFlags => native_009d_msg_set_flags(u32, u32, u32) -> i32;
}
