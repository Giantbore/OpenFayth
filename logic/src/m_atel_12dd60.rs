//! Field-script opcode handlers: sound 3D, music wait, party, control flags, sprites, pad, gil, love parameters,
//! event flags and number-input messages.
use crate::prelude::*;

const ATEL_SOUND_ACTOR: u16 = 2;

mod actor {
    pub const CYCLE_FLAGS: u32 = 0x37; // flags34 byte: queuedCycles bits 1-2, propagateCycle bit 4
    pub const BOUND_PC_ID: u32 = 0x40;
}

mod actor_state {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const CONTACT_RADIUS: u32 = 0x48;
}

mod snd3d {
    pub const SEP: u32 = 0x0;
    pub const PARAM: u32 = 0x4;
    pub const ACTOR_ID: u32 = 0x8;
    pub const START: u32 = 0x8;
    pub const END: u32 = 0x14;
}

mod snd3d_param {
    pub const FLAGS: u32 = 0x0;
}

mod ctrl {
    pub const FLAGS_W: u32 = 0x0;
    pub const FLAGS_BYTE2: u32 = 0x2; // b17 bit 1, b18 bit 2
    pub const H4: u32 = 0x4;
    pub const H6: u32 = 0x6;
}

mod op_state {
    pub const MESSAGE_WINDOW: u32 = 0x0;
}

mod mes {
    pub const INITIAL_DIGIT: u32 = 0x22;
    pub const CANCEL_DIGIT: u32 = 0x23;
    pub const INITIAL_VALUE: u32 = 0x24;
}

mod save {
    pub const LOVE_PARAMS: u32 = 0x2c;
    pub const LOVE_EVENT_BITS: u32 = 0x4c;
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

fn push_int(c: &mut Ctx, a: u32, ctx: u32, v: i32) {
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), v.into()]);
}

fn push_float(c: &mut Ctx, a: u32, ctx: u32, f: f32) {
    call::<()>(c, F_AtelPushStackFloat, &[a.into(), ctx.into(), f.into()]);
}

fn real_var(c: &mut Ctx, a: u32, operand: i32) -> u32 {
    call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), operand.into()])
}

fn snd3d_work(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetSnd3dWork, &[id.into()])
}

fn get_basic(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetBasicWork, &[id.into()])
}

fn get_pos(c: &mut Ctx, a: u32) -> u32 {
    call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()])
}

fn ctrl_work(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_AtelGetCurCtrlWork, &[])
}

fn save_data(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_TkGetSaveEventAddress, &[])
}

/// Sets the queuedCycles bits (1-2) of an actor.
fn set_queued_cycles(c: &mut Ctx, actor: u32, queued: u8) {
    let b = c.u8(actor + actor::CYCLE_FLAGS);
    c.set_u8(actor + actor::CYCLE_FLAGS, (b & !0x06) | (queued << 1));
}

/// C `Clamp8`: index in 0..=7.
fn clamp8(i: i32) -> i32 {
    if i >= 0 {
        if i > 7 { 7 } else { i }
    } else {
        0
    }
}

fn love_param_addr(p: u32, k: i32) -> u32 {
    p + save::LOVE_PARAMS + (k as u32) * 4
}

fn event_word_addr(p: u32, i: u32) -> u32 {
    p + save::LOVE_EVENT_BITS + i * 4
}

pub fn native_0105_music_wait_loaded(_c: &mut Ctx) {}

pub fn native_0105_music_wait_loaded_poll(c: &mut Ctx) -> i32 {
    let a = call::<i32>(c, F_SndSyncMusicStandby, &[0i32.into()]);
    let r = a | call::<i32>(c, F_SndIsReadStatus_thunk, &[]);
    if r != 0 { 0 } else { 5 }
}

pub fn native_0105_music_wait_loaded_result(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_SndSyncMusicStandby, &[0i32.into()])
}

pub fn native_0106_snd3d_set_var(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let o = pop_int(c, a, ctx);
    let v = pop_int(c, a, ctx);
    let k = pop_int(c, a, ctx);
    let o = real_var(c, a, o) as i32;
    let r = snd3d_work(c, k);
    c.set_int(r + snd3d::SEP, v);
    c.set_word(r + snd3d::PARAM, o as u32);
    1
}

pub fn native_0107_snd3d_set_actor_source(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = snd3d_work(c, id);
    let param = c.word(e + snd3d::PARAM);
    if param != 0 {
        let flags = c.u16(param + snd3d_param::FLAGS);
        c.set_u16(param + snd3d_param::FLAGS, flags | ATEL_SOUND_ACTOR);
        c.set_u16(e + snd3d::ACTOR_ID, n as u16);
    }
    1
}

pub fn native_0108_snd3d_set_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = pop_float(c, a, ctx);
    let y = pop_float(c, a, ctx);
    let x = pop_float(c, a, ctx);
    let k = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let r = snd3d_work(c, id);
    let param = c.word(r + snd3d::PARAM);
    if param != 0 {
        let flags = c.u16(param + snd3d_param::FLAGS);
        c.set_u16(param + snd3d_param::FLAGS, flags & !ATEL_SOUND_ACTOR);
        let base = if k != 0 { r + snd3d::END } else { r + snd3d::START };
        c.set_float(base, x);
        c.set_float(base + 4, y);
        c.set_float(base + 8, z);
    }
    1
}

pub fn native_010a_snd3d_stop(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let e = snd3d_work(c, n);
    let sep = c.int(e + snd3d::SEP);
    if sep != 0 {
        call::<()>(c, F_SndSepStop, &[sep.into()]);
        call::<()>(c, F_AtelClearSnd3dWork, &[n.into()]);
    }
    1
}

pub fn native_0109_snd3d_calc(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let p = snd3d_work(c, id);
    if c.int(p + snd3d::SEP) != 0 {
        call::<()>(c, F_AtelCalcSound, &[p.into(), 1i32.into()]);
    }
    1
}

pub fn native_010d_important_set_indexed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx) as u32;
    if v < 0xFF {
        call::<()>(c, F_TkMsImportantSet, &[v.wrapping_add(0xA004).into()]);
        return 1;
    }
    0
}

pub fn native_010e_get_albhed_flg(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TOGetAlbhedFlg, &[])
}

pub fn native_010f_msg_set_number_input(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let w = pop_int(c, a, ctx);
    let cancel_digit = pop_int(c, a, ctx);
    let initial_digit = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = call::<u32>(c, F_AtelGetMesWinWork, &[id.into()]);
    c.set_u8(e + mes::INITIAL_DIGIT, initial_digit as u8);
    c.set_u8(e + mes::CANCEL_DIGIT, cancel_digit as u8);
    c.set_int(e + mes::INITIAL_VALUE, w);
    id
}

pub fn native_0110_msg_get_input_value(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_TOGetMessageInputValue, &[v.into()])
}

pub fn native_0111_party_push_members(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelPushMember, &[])
}

pub fn native_0112_party_pop_members(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelPopMember, &[])
}

pub fn native_0113_party_has_backup(c: &mut Ctx) -> i32 {
    call::<u8>(c, F_AtelIsPartyBackupValid, &[]) as i32
}

pub fn native_0114_ctrl_set_byte2_bits(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let g = ctrl_work(c);
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    let t = (x != 0) as u8;
    let b = c.u8(g + ctrl::FLAGS_BYTE2);
    c.set_u8(g + ctrl::FLAGS_BYTE2, (b & !0x02) | (t << 1));
    let r = (y != 0) as u8;
    let b = c.u8(g + ctrl::FLAGS_BYTE2);
    c.set_u8(g + ctrl::FLAGS_BYTE2, (b & !0x04) | (r << 2));
    r as i32
}

pub fn native_0115_bg_sep_set_water_kick_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let w = ctrl_work(c) + ctrl::FLAGS_W;
    let on = (pop_int(c, a, ctx) != 0) as i32;
    let v = c.int(w);
    c.set_int(w, (v & !0x0008_0000) | (on << 19));
    on
}

pub fn native_0116_worker_queue_one_cycle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let e = get_basic(c, v);
    set_queued_cycles(c, e, 1);
    v
}

pub fn native_0118_worker_queue_two_cycles(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let e = get_basic(c, v);
    set_queued_cycles(c, e, 2);
    v
}

pub fn native_0117_worker_queue_cycle_propagate(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let e = get_basic(c, v);
    let b = c.u8(e + actor::CYCLE_FLAGS);
    c.set_u8(e + actor::CYCLE_FLAGS, (b & !0x10) | 0x10);
    set_queued_cycles(c, e, 1);
    v
}

pub fn native_0119_chr_get_equip_model(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let k = if n >= 0 {
        if n > 1 { 1 } else { n }
    } else {
        0
    };
    let bound = c.word(a + actor::BOUND_PC_ID);
    call::<i32>(c, F_AtelGetElemId, &[bound.into(), k.into()])
}

pub fn native_01ba_chr_get_equip_model(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let k = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let o = get_basic(c, id);
    let n = if k >= 0 {
        if k > 1 { 1 } else { k }
    } else {
        0
    };
    if c.word(o + actor::BOUND_PC_ID) < 8 {
        let bound = c.word(o + actor::BOUND_PC_ID);
        return call::<i32>(c, F_AtelGetElemId, &[bound.into(), n.into()]);
    }
    0
}

pub fn native_011a_load_event_tex_list(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let texture = pop_int(c, a, ctx);
    let size = pop_int(c, a, ctx);
    let buffer = pop_int(c, a, ctx);
    let texture = real_var(c, a, texture) as i32;
    let buf = real_var(c, a, buffer);
    call::<()>(c, F_AtelSetupShape, &[buf.into(), size.into(), texture.into()]);
    1
}

pub fn native_011b_sprite_show(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let m = pop_int(c, a, ctx);
    let anim = real_var(c, a, n);
    call::<()>(c, F_AtelRegistShape, &[m.into(), anim.into()]);
    m
}

pub fn native_011c_sprite_hide(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_ClearSprite, &[v.into()]);
    v
}

pub fn native_011d_sprite_set_alpha(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let first = pop_int(c, a, ctx);
    let second = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_SetSpriteAlpha, &[second.into(), first.into()]);
    second
}

pub fn native_0129_sprite_set_color(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let d = pop_int(c, a, ctx);
    let cc = pop_int(c, a, ctx);
    let b = pop_int(c, a, ctx);
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_SetSpriteColor, &[v.into(), b.into(), d.into(), cc.into()]);
    v
}

pub fn native_012a_sprite_set_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let first = pop_int(c, a, ctx);
    let second = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_SetSpriteFlag, &[second.into(), first.into()]);
    second
}

pub fn native_011e_sprite_set_brightness(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let first = pop_int(c, a, ctx);
    let second = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetShapeBrightness, &[second.into(), first.into()]);
    second
}

pub fn native_011f_sprite_set_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let last = pop_int(c, a, ctx);
    let mid = pop_int(c, a, ctx);
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_SetSpritePos, &[v.into(), mid.into(), last.into()]);
    v
}

pub fn native_0120_sprite_set_scale(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let y = pop_float(c, a, ctx);
    let x = pop_float(c, a, ctx);
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Atel_SetSpriteScale, &[v.into(), x.into(), y.into()]);
    v
}

pub fn native_0121_pad_get_bind_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut n = pop_int(c, a, ctx);
    if n < 0 {
        n = 0;
    }
    if n > 13 {
        n = 13;
    }
    let idx = call::<i32>(c, F_TkGetControlerBindAnalogIndex, &[0i32.into(), 0i32.into(), n.into()]);
    call::<u8>(c, F_TkGetControlerAnalog, &[0i32.into(), 0i32.into(), idx.into()]) as i32
}

pub fn native_0122_pad_get_analog(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut v = pop_int(c, a, ctx);
    if v < 0 {
        v = 0;
    }
    let idx = if v < 14 { v } else { 13 };
    call::<u8>(c, F_TkGetControlerAnalog, &[0i32.into(), 0i32.into(), idx.into()]) as i32
}

pub fn native_0123_echo(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    pop_int(c, a, ctx)
}

pub fn native_0124_echo(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    pop_int(c, a, ctx)
}

pub fn native_0128_worker_in_radius(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f = pop_float(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let o = get_basic(c, id);
    let s = get_pos(c, a);
    let t = get_pos(c, o);
    let (sx, sy, sz) = (c.float(s + actor_state::X), c.float(s + actor_state::Y), c.float(s + actor_state::Z));
    let (tx, ty, tz) = (c.float(t + actor_state::X), c.float(t + actor_state::Y), c.float(t + actor_state::Z));
    let dx = fsub(sx, tx);
    let dy = fsub(sy, ty);
    let dz = fsub(sz, tz);
    call::<i32>(c, F_Math_InRadius, &[f.into(), dx.into(), dy.into(), dz.into()])
}

pub fn native_0127_worker_in_touch_range(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let s = get_pos(c, a);
    let radius = c.float(s + actor_state::CONTACT_RADIUS);
    push_float(c, a, ctx, radius);
    native_0128_worker_in_radius(c, a, op, ctx)
}

pub fn native_012b_set_interact_love_param_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let w = ctrl_work(c) + ctrl::FLAGS_W;
    let on = (pop_int(c, a, ctx) != 0) as i32;
    let v = c.int(w);
    c.set_int(w, (v & !0x0040_0000) | (on << 22));
    on
}

pub fn native_012c_set_interact_love_param_gain(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ev = ctrl_work(c);
    let x = pop_int(c, a, ctx);
    let h6 = pop_int(c, a, ctx);
    c.set_u16(ev + ctrl::H6, h6 as u16);
    c.set_u16(ev + ctrl::H4, x as u16);
    1
}

pub fn native_012d_get_love_param(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let r = save_data(c);
    let k = clamp8(n);
    c.int(love_param_addr(r, k))
}

pub fn native_012e_add_love_param(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let i = pop_int(c, a, ctx);
    let p = save_data(c);
    let k = clamp8(i);
    let addr = love_param_addr(p, k);
    let n = n.wrapping_add(c.int(addr));
    c.set_int(addr, n);
    n
}

pub fn native_012f_sub_love_param(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = pop_int(c, a, ctx);
    let i = pop_int(c, a, ctx);
    let p = save_data(c);
    let k = clamp8(i);
    let addr = love_param_addr(p, k);
    let mut n = c.int(addr).wrapping_sub(n);
    if n < 0 {
        n = 0;
    }
    c.set_int(addr, n);
    n
}

pub fn native_0130_set_love_param(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let i = pop_int(c, a, ctx);
    let k = clamp8(i);
    let p = save_data(c);
    let v = if v < 0 { 0 } else { v };
    c.set_int(love_param_addr(p, k), v);
    k
}

pub fn native_0131_clear_event_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = save_data(c);
    let v = pop_int(c, a, ctx) as u32;
    let bit = v & 0x1F;
    let i = v >> 5;
    if i < 20 {
        let addr = event_word_addr(p, i);
        let w = c.word(addr);
        c.set_word(addr, w & !(1u32 << bit));
    }
    1
}

pub fn native_0239_set_event_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = save_data(c);
    let v = pop_int(c, a, ctx) as u32;
    let bit = v & 0x1F;
    let i = v >> 5;
    if i < 20 {
        let addr = event_word_addr(p, i);
        let w = c.word(addr);
        c.set_word(addr, w | (1u32 << bit));
    }
    1
}

pub fn native_0238_get_event_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = save_data(c);
    let v = pop_int(c, a, ctx) as u32;
    let bit = v & 0x1F;
    let i = v >> 5;
    let mut r = 0u32;
    if i < 20 {
        r = c.word(event_word_addr(p, i)) & (1u32 << bit);
    }
    (r != 0) as i32
}

pub fn native_0135_get_gil(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_MsGetGIL, &[])
}

pub fn native_0136_give_gil(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let r = call::<i32>(c, F_MsPayGIL, &[v.wrapping_neg().into()]);
    (-1 < r) as i32
}

pub fn native_0137_pay_gil(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let r = call::<i32>(c, F_MsPayGIL, &[v.into()]);
    (-1 < r) as i32
}

pub fn native_0138_set_gil(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_MsSetGIL, &[v.into()]);
    call::<i32>(c, F_MsGetGIL, &[])
}

pub fn atel_msg_number_input_start(c: &mut Ctx, a: u32, op: u32, ctx: u32, d: i32) {
    let saved0 = d;
    let value2 = pop_int(c, a, ctx);
    let value1 = pop_int(c, a, ctx);
    let value0 = pop_int(c, a, ctx);
    let saved1 = pop_int(c, a, ctx);
    let value5 = pop_int(c, a, ctx);
    let saved2 = pop_int(c, a, ctx);
    let value3 = pop_int(c, a, ctx);
    let value4 = pop_int(c, a, ctx);
    push_int(c, a, ctx, value4);
    push_int(c, a, ctx, value0);
    push_int(c, a, ctx, value1);
    push_int(c, a, ctx, value2);
    call::<i32>(c, F_Native_0065_MsgSetPos, &[a.into(), op.into(), ctx.into()]);
    push_int(c, a, ctx, value4);
    push_int(c, a, ctx, 0);
    call::<i32>(c, F_Native_0066_MsgSetStyle, &[a.into(), op.into(), ctx.into()]);
    push_int(c, a, ctx, value4);
    push_int(c, a, ctx, value3);
    call::<i32>(c, F_Native_0064_MsgSetText, &[a.into(), op.into(), ctx.into()]);
    push_int(c, a, ctx, value4);
    push_int(c, a, ctx, 0);
    call::<i32>(c, F_Native_009d_MsgSetFlags, &[a.into(), op.into(), ctx.into()]);
    push_int(c, a, ctx, value4);
    push_int(c, a, ctx, value5);
    push_int(c, a, ctx, saved1);
    push_int(c, a, ctx, saved2);
    native_010f_msg_set_number_input(c, a, op, ctx);
    push_int(c, a, ctx, value4);
    push_int(c, a, ctx, saved0 | 0x42);
    call::<i32>(c, F_Native_006a_MsgOpen, &[a.into(), op.into(), ctx.into()]);
    push_int(c, a, ctx, value4);
    call::<()>(c, F_Native_007d_MsgSelect, &[a.into(), op.into(), ctx.into()]);
}

pub fn atel_msg_number_input_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Result, &[a.into(), op.into(), ctx.into()]);
    let window = c.int(op + op_state::MESSAGE_WINDOW);
    push_int(c, a, ctx, window);
    native_0110_msg_get_input_value(c, a, op, ctx)
}

pub fn native_0139_msg_number_input(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    atel_msg_number_input_start(c, a, op, ctx, 0);
}

pub fn native_0139_msg_number_input_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Poll, &[a.into(), op.into()])
}

pub fn native_0139_msg_number_input_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    atel_msg_number_input_result(c, a, op, ctx)
}

pub fn native_013a_msg_number_input_ex(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    atel_msg_number_input_start(c, a, op, ctx, 8);
}

pub fn native_013a_msg_number_input_ex_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Poll, &[a.into(), op.into()])
}

pub fn native_013a_msg_number_input_ex_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    atel_msg_number_input_result(c, a, op, ctx)
}

game! {
    F_Native_0105_MusicWaitLoaded => native_0105_music_wait_loaded();
    F_Native_0105_MusicWaitLoaded_Poll => native_0105_music_wait_loaded_poll() -> i32;
    F_Native_0105_MusicWaitLoaded_Result => native_0105_music_wait_loaded_result() -> i32;
    F_Native_0106_Snd3dSetVar => native_0106_snd3d_set_var(u32, u32, u32) -> i32;
    F_Native_0107_Snd3dSetActorSource => native_0107_snd3d_set_actor_source(u32, u32, u32) -> i32;
    F_Native_0108_Snd3dSetPos => native_0108_snd3d_set_pos(u32, u32, u32) -> i32;
    F_Native_010a_Snd3dStop => native_010a_snd3d_stop(u32, u32, u32) -> i32;
    F_Native_0109_Snd3dCalc => native_0109_snd3d_calc(u32, u32, u32) -> i32;
    F_Native_010d_ImportantSetIndexed => native_010d_important_set_indexed(u32, u32, u32) -> i32;
    F_Native_010e_GetAlbhedFlg => native_010e_get_albhed_flg() -> i32;
    F_Native_010f_MsgSetNumberInput => native_010f_msg_set_number_input(u32, u32, u32) -> i32;
    F_Native_0110_MsgGetInputValue => native_0110_msg_get_input_value(u32, u32, u32) -> i32;
    F_Native_0111_PartyPushMembers => native_0111_party_push_members() -> i32;
    F_Native_0112_PartyPopMembers => native_0112_party_pop_members() -> i32;
    F_Native_0113_PartyHasBackup => native_0113_party_has_backup() -> i32;
    F_Native_0114_CtrlSetByte2Bits => native_0114_ctrl_set_byte2_bits(u32, u32, u32) -> i32;
    F_Native_0115_BgSepSetWaterKickEnable => native_0115_bg_sep_set_water_kick_enable(u32, u32, u32) -> i32;
    F_Native_0116_WorkerQueueOneCycle => native_0116_worker_queue_one_cycle(u32, u32, u32) -> i32;
    F_Native_0118_WorkerQueueTwoCycles => native_0118_worker_queue_two_cycles(u32, u32, u32) -> i32;
    F_Native_0117_WorkerQueueCyclePropagate => native_0117_worker_queue_cycle_propagate(u32, u32, u32) -> i32;
    F_Native_0119_ChrGetEquipModel => native_0119_chr_get_equip_model(u32, u32, u32) -> i32;
    F_Native_01ba_ChrGetEquipModel => native_01ba_chr_get_equip_model(u32, u32, u32) -> i32;
    F_Native_011a_LoadEventTexList => native_011a_load_event_tex_list(u32, u32, u32) -> i32;
    F_Native_011b_SpriteShow => native_011b_sprite_show(u32, u32, u32) -> i32;
    F_Native_011c_SpriteHide => native_011c_sprite_hide(u32, u32, u32) -> i32;
    F_Native_011d_SpriteSetAlpha => native_011d_sprite_set_alpha(u32, u32, u32) -> i32;
    F_Native_0129_SpriteSetColor => native_0129_sprite_set_color(u32, u32, u32) -> i32;
    F_Native_012a_SpriteSetFlag => native_012a_sprite_set_flag(u32, u32, u32) -> i32;
    F_Native_011e_SpriteSetBrightness => native_011e_sprite_set_brightness(u32, u32, u32) -> i32;
    F_Native_011f_SpriteSetPos => native_011f_sprite_set_pos(u32, u32, u32) -> i32;
    F_Native_0120_SpriteSetScale => native_0120_sprite_set_scale(u32, u32, u32) -> i32;
    F_Native_0121_PadGetBindFlag => native_0121_pad_get_bind_flag(u32, u32, u32) -> i32;
    F_Native_0122_PadGetAnalog => native_0122_pad_get_analog(u32, u32, u32) -> i32;
    F_Native_0123_Echo => native_0123_echo(u32, u32, u32) -> i32;
    F_Native_0124_Echo => native_0124_echo(u32, u32, u32) -> i32;
    F_Native_0128_WorkerInRadius => native_0128_worker_in_radius(u32, u32, u32) -> i32;
    F_Native_0127_WorkerInTouchRange => native_0127_worker_in_touch_range(u32, u32, u32) -> i32;
    F_Native_012b_SetInteractLoveParamEnable => native_012b_set_interact_love_param_enable(u32, u32, u32) -> i32;
    F_Native_012c_SetInteractLoveParamGain => native_012c_set_interact_love_param_gain(u32, u32, u32) -> i32;
    F_Native_012d_GetLoveParam => native_012d_get_love_param(u32, u32, u32) -> i32;
    F_Native_012e_AddLoveParam => native_012e_add_love_param(u32, u32, u32) -> i32;
    F_Native_012f_SubLoveParam => native_012f_sub_love_param(u32, u32, u32) -> i32;
    F_Native_0130_SetLoveParam => native_0130_set_love_param(u32, u32, u32) -> i32;
    F_Native_0131_ClearEventFlag => native_0131_clear_event_flag(u32, u32, u32) -> i32;
    F_Native_0239_SetEventFlag => native_0239_set_event_flag(u32, u32, u32) -> i32;
    F_Native_0238_GetEventFlag => native_0238_get_event_flag(u32, u32, u32) -> i32;
    F_Native_0135_GetGil => native_0135_get_gil() -> i32;
    F_Native_0136_GiveGil => native_0136_give_gil(u32, u32, u32) -> i32;
    F_Native_0137_PayGil => native_0137_pay_gil(u32, u32, u32) -> i32;
    F_Native_0138_SetGil => native_0138_set_gil(u32, u32, u32) -> i32;
    F_Atel_MsgNumberInputStart => atel_msg_number_input_start(u32, u32, u32, i32);
    F_Atel_MsgNumberInputResult => atel_msg_number_input_result(u32, u32, u32) -> i32;
    F_Native_0139_MsgNumberInput => native_0139_msg_number_input(u32, u32, u32);
    F_Native_0139_MsgNumberInput_Poll => native_0139_msg_number_input_poll(u32, u32) -> i32;
    F_Native_0139_MsgNumberInput_Result => native_0139_msg_number_input_result(u32, u32, u32) -> i32;
    F_Native_013a_MsgNumberInputEx => native_013a_msg_number_input_ex(u32, u32, u32);
    F_Native_013a_MsgNumberInputEx_Poll => native_013a_msg_number_input_ex_poll(u32, u32) -> i32;
    F_Native_013a_MsgNumberInputEx_Result => native_013a_msg_number_input_ex_result(u32, u32, u32) -> i32;
}
