//! Field-script opcode handlers: message windows, frame limits, line and trigger state, entrance and event-jump queries.
use crate::prelude::*;

/// AtelMessageWindow.
mod win {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x02;
    pub const WIDTH: u32 = 0x04;
    pub const HEIGHT: u32 = 0x06;
    pub const MESSAGE: u32 = 0x08;
    pub const ALTERNATE_MESSAGE: u32 = 0x0c;
    /// Union: w at COL, c[i] at COL + i.
    pub const COL: u32 = 0x10;
    pub const STATUS: u32 = 0x14;
    pub const MESSAGE_TYPE: u32 = 0x18;
    pub const ALIGNMENT: u32 = 0x1c;
    pub const FLAGS: u32 = 0x1d;
    pub const INITIAL_CHOICE: u32 = 0x1e;
    pub const CANCEL_CHOICE: u32 = 0x1f;
    pub const MODE: u32 = 0x20;
    pub const REQUIRED_CHOICES: u32 = 0x21;
    pub const INITIAL_DIGIT: u32 = 0x22;
    pub const CANCEL_DIGIT: u32 = 0x23;
    pub const INITIAL_VALUE: u32 = 0x24;
    pub const EXTRA_TYPE_FLAGS: u32 = 0x28;
}

/// AtelOpState.message (AtelMessageState), at the start of the opcode state.
mod msg {
    pub const WINDOW: u32 = 0x00;
    pub const SELECTION: u32 = 0x04;
    pub const COUNT: u32 = 0x06;
    pub const SAVED: u32 = 0x08;
}

/// AtelOpState.args.
mod op_args {
    pub const V0: u32 = 0x00;
    pub const V1: u32 = 0x04;
}

/// ScriptCtx.
mod script_ctx {
    pub const ARGC: u32 = 0x00;
}

/// Actor.
mod actor {
    pub const HDR: u32 = 0x00;
    pub const SLOT_IDX: u32 = 0x32;
    pub const FLAGS: u32 = 0x34;
}

/// ActorHdr.
mod actor_hdr {
    pub const TYPE: u32 = 0x00;
}

/// ActorState.
mod state {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x04;
    pub const Z: u32 = 0x08;
    pub const HALF_HEIGHT: u32 = 0x1c;
    pub const TARGET_ACTOR: u32 = 0x28;
    pub const LINE_END_X: u32 = 0x30;
    pub const LINE_END_Y: u32 = 0x34;
    pub const LINE_END_Z: u32 = 0x38;
}

/// CamInfo.
mod cam {
    pub const F08: u32 = 0x08;
    pub const F0C: u32 = 0x0c;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

/// EvGameState.
mod ctrl {
    pub const FLAGS: u32 = 0x00;
    pub const ACTIVE_FRAMES: u32 = 0x1f4;
}

/// Bit fields of Actor.flags34 (one 32-bit word).
const TRIGGER_MODE_SHIFT: u32 = 13;
const CROSSING_SIDE_SHIFT: u32 = 17;
const ATEL_TRIGGER_DIRTY: u32 = 1 << 16;
const ATEL_CROSSING_UNSET: i32 = 3;

fn field_get(word: u32, shift: u32) -> u32 {
    (word >> shift) & 3
}

fn field_set(word: u32, shift: u32, value: u32) -> u32 {
    (word & !(3 << shift)) | ((value & 3) << shift)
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

fn mes_win_work(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetMesWinWork, &[id.into()])
}

fn close_mes_win(c: &mut Ctx, id: i32) {
    call::<()>(c, F_AtelCloseMesWinWork, &[id.into()]);
}

pub fn native_0068_msg_set_size(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop_int(c, a, ctx);
    let q = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);

    c.set_u16(e + win::WIDTH, q as u16);
    c.set_u16(e + win::HEIGHT, p as u16);
    0
}

pub fn native_0067_msg_set_size_packed(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);

    push_int(c, a, ctx, v & 0xFFFF);
    push_int(c, a, ctx, ((v as u32) >> 16) as i32);
    native_0068_msg_set_size(c, a, op, ctx)
}

pub fn native_0069_msg_set_initial_cancel_choice(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop_int(c, a, ctx);
    let q = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);

    c.set_u8(e + win::INITIAL_CHOICE, q as u8);
    c.set_u8(e + win::CANCEL_CHOICE, p as u8);
    id
}

pub fn native_006a_msg_open(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut flags = pop_int(c, a, ctx);
    let id = pop_int(c, a, ctx);
    let e = mes_win_work(c, id);

    c.set_u16(e + win::STATUS, 1);
    flags = call::<i32>(c, F_AtelSetUpMesWin, &[e.into(), flags.into()]);
    let w = c.word(e + win::COL);
    c.set_u8(e + win::REQUIRED_CHOICES, 1);
    c.set_u8(e + win::FLAGS, flags as u8);
    let b = c.u8(e + win::COL + 2);
    let g = c.u8(e + win::COL + 1);
    let r = w & 0xFF;
    let al = w >> 24;
    let has40 = flags & 0x40 != 0;
    let mode = c.i8(e + win::MODE) as i32;
    let message_type = c.int(e + win::MESSAGE_TYPE) | c.int(e + win::EXTRA_TYPE_FLAGS);
    call::<()>(c, F_TOInitMessageWindow, &[id.into()]);
    call::<()>(c, F_TOSetWindowRGBA, &[id.into(), b.into(), g.into(), (r as u8).into(), (al as u8).into()]);
    call::<()>(c, F_TOSetMessageWindowType, &[id.into(), mode.into(), message_type.into()]);
    if has40 {
        let digit = c.u8(e + win::INITIAL_DIGIT);
        let cancel = c.u8(e + win::CANCEL_DIGIT);
        let value = c.int(e + win::INITIAL_VALUE);
        call::<()>(c, F_TOSetInputValueMessageWindow, &[id.into(), digit.into(), cancel.into(), value.into()]);
    }
    let message = c.word(e + win::MESSAGE);
    let alternate = c.word(e + win::ALTERNATE_MESSAGE);
    call::<i32>(c, F_TOSetMessageAuto, &[id.into(), message.into(), alternate.into()]);
    let alignment = c.u8(e + win::ALIGNMENT);
    let x = c.i16(e + win::X);
    let y = c.i16(e + win::Y);
    if flags & 8 != 0 {
        let width = c.i16(e + win::WIDTH);
        let height = c.i16(e + win::HEIGHT);
        call::<()>(c, F_TOSetMessageWindowPositionRect, &[id.into(), alignment.into(), x.into(), y.into(), width.into(), height.into()]);
    } else {
        call::<()>(c, F_TOSetMessageWindowPosition, &[id.into(), alignment.into(), x.into(), y.into()]);
    }
    call::<()>(c, F_TOSetMessageWindowPriority, &[id.into(), id.into()]);
    call::<()>(c, F_TOSetMessageWindowFocus, &[id.into()]);
    if !has40 && flags & 2 != 0 {
        let initial = c.i8(e + win::INITIAL_CHOICE);
        let cancel = c.i8(e + win::CANCEL_CHOICE);
        let required = c.i8(e + win::REQUIRED_CHOICES);
        call::<()>(c, F_TOSetSelectMessageWindow, &[id.into(), initial.into(), cancel.into(), required.into()]);
    }
    call::<()>(c, F_TOOpenMessageWindow, &[id.into()]);
    id
}

pub fn native_006b_msg_close(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);

    close_mes_win(c, id);
    id
}

pub fn native_01e9_msg_close_wait(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let v1 = pop_int(c, a, ctx);

    let v0 = pop_int(c, a, ctx);
    c.set_int(op + op_args::V0, v0);
    c.set_int(op + op_args::V1, v1);
    close_mes_win(c, v0);
}

pub fn native_01e9_msg_close_wait_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let id = c.int(op + op_args::V0);
    let e = mes_win_work(c, id);
    let kind = c.u16(e + win::STATUS) as i32;
    let mut ret = 0;

    if c.int(op + op_args::V1) == 0 {
        ret = 5;
    } else {
        match kind {
            0 | 4 => ret = 5,
            3 => ret = 0,
            _ => {}
        }
    }
    ret
}

pub fn native_01e9_msg_close_wait_result(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    c.int(op + op_args::V0)
}

pub fn native_007d_msg_select(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let n0 = pop_int(c, a, ctx);
    let n = if n0 < 0 { 0 } else if n0 >= 8 { 7 } else { n0 };
    c.set_int(op + msg::WINDOW, n);
    c.set_u16(op + msg::COUNT, 0);
    let mut cnt = c.int(ctx + script_ctx::ARGC);
    if cnt != 0 {
        if cnt >= 3 {
            cnt = 2;
        }
        for i in 0..cnt {
            let v = pop_int(c, a, ctx);
            c.set_int(op + msg::SAVED + 4 * i as u32, v);
            let count = c.u16(op + msg::COUNT);
            c.set_u16(op + msg::COUNT, count.wrapping_add(1));
        }
    }
    let e = mes_win_work(c, n);
    let flags = c.u8(e + win::FLAGS);
    c.set_u8(e + win::FLAGS, flags | 0x20);
}

pub fn native_007d_msg_select_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut h: i32 = -1;
    let mut r = 0;
    let id = c.int(op + msg::WINDOW);
    let e = mes_win_work(c, id);
    let kind = c.u16(e + win::STATUS) as i32;

    match kind {
        2 => {
            if call::<i32>(c, F_TOGetMessageStatus, &[id.into()]) == 3
                && call::<i32>(c, F_TOGetTableKind, &[id.into()]) == kind
            {
                let p = call::<u32>(c, F_TOGetTableKind2Data, &[id.into()]);

                if call::<i32>(c, F_TOGetTableKind2Byte7, &[id.into()]) > 0 {
                    h = c.u8(p) as i32;
                }
                c.set_u16(op + msg::SELECTION, h as u16);
                r = 1;
            }
        }
        0 | 3 | 4 => {
            c.set_u16(op + msg::SELECTION, h as u16);
            r = 1;
        }
        _ => {}
    }
    r
}

pub fn native_007d_msg_select_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let window = c.int(op + msg::WINDOW);
    push_int(c, a, ctx, window);
    native_006b_msg_close(c, a, op, ctx);
    let mut i = c.u16(op + msg::COUNT) as i32;
    let r = c.i16(op + msg::SELECTION) as i32;
    while i > 0 {
        i -= 1;
        let v = c.int(op + msg::SAVED + 4 * i as u32);
        push_int(c, a, ctx, v);
    }
    r
}

pub fn native_0084_msg_wait_ex(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let x = pop_int(c, a, ctx);
    let n0 = pop_int(c, a, ctx);

    let n = if n0 < 0 { 0 } else if n0 < 8 { n0 } else { 7 };
    c.set_int(op + op_args::V0, n);
    c.set_int(op + op_args::V1, x);
    let e = mes_win_work(c, n);
    let flags = c.u8(e + win::FLAGS);
    c.set_u8(e + win::FLAGS, flags | 0x10);
}

pub fn native_0084_msg_wait_ex_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut r = 0;
    let id = c.int(op + op_args::V0);
    let e = mes_win_work(c, id);

    match c.u16(e + win::STATUS) as i32 {
        2 => {
            if call::<i32>(c, F_TOGetMessageStatus, &[id.into()]) == 3 {
                let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);

                if c.word(g + ctrl::FLAGS) & 4 != 0 {
                    close_mes_win(c, id);
                    let flags = c.word(g + ctrl::FLAGS);
                    c.set_word(g + ctrl::FLAGS, flags & !4);
                }
            }
        }
        3 => r = (c.int(op + op_args::V1) == 0) as i32,
        0 | 4 => r = 1,
        _ => {}
    }
    r
}

pub fn native_0084_msg_wait_ex_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v0 = c.int(op + op_args::V0);
    push_int(c, a, ctx, v0);
    native_006b_msg_close(c, a, op, ctx);
    0
}

pub fn native_007c_msg_wait(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    push_int(c, a, ctx, 0);
    native_0084_msg_wait_ex(c, a, op, ctx);
}

pub fn native_007c_msg_wait_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    native_0084_msg_wait_ex_poll(c, a, op)
}

pub fn native_007c_msg_wait_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    native_0084_msg_wait_ex_result(c, a, op, ctx)
}

pub fn native_0072_move_set_frame_limit(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let slot = c.u8(a + actor::SLOT_IDX) as i32;

    call::<()>(c, F_AtelSetMoveFrameLimit, &[a.into(), slot.into(), v.into()]);
    v
}

pub fn native_0073_turn_set_frame_limit(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let slot = c.u8(a + actor::SLOT_IDX) as i32;

    call::<()>(c, F_AtelSetTurnFrameLimit, &[a.into(), slot.into(), v.into()]);
    v
}

pub fn native_0074_move_set_frame_limit_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);

    call::<()>(c, F_AtelSetMoveFrameLimitAll, &[a.into(), v.into()]);
    v
}

pub fn native_0075_turn_set_frame_limit_all(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);

    call::<()>(c, F_AtelSetTurnFrameLimitAll, &[a.into(), v.into()]);
    v
}

pub fn native_0079_echo(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    pop_int(c, a, ctx)
}

pub fn native_007a_line_extend(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let f30 = pop_float(c, a, ctx);
    let f29 = pop_float(c, a, ctx);
    let hdr = c.word(a + actor::HDR);
    let ty = c.u8(hdr + actor_hdr::TYPE) as i32;

    if ty == 2 || ty == 5 {
        let mut x0 = c.float(st + state::X);
        let mut y0 = c.float(st + state::Y);
        let mut z0 = c.float(st + state::Z);
        let mut x1 = c.float(st + state::LINE_END_X);
        let mut y1 = c.float(st + state::LINE_END_Y);
        let mut z1 = c.float(st + state::LINE_END_Z);
        let dx = fsub(x1, x0);
        let dy = fsub(y1, y0);
        let dz = fsub(z1, z0);
        let sq = call::<f32>(c, F_TkMtSquareAdd, &[dx.into(), dy.into(), dz.into()]);
        let len = call::<f32>(c, F_TkMtSquareRoot, &[sq.into()]);

        if flt(0.0, len) {
            let s1 = fdiv(f29, len);
            let s0 = fdiv(f30, len);
            x0 = fsub(x0, fmul(s1, dx));
            y0 = fsub(y0, fmul(s1, dy));
            z0 = fsub(z0, fmul(s1, dz));
            x1 = fadd(x1, fmul(s0, dx));
            y1 = fadd(y1, fmul(s0, dy));
            z1 = fadd(z1, fmul(s0, dz));
            c.set_float(st + state::X, x0);
            c.set_float(st + state::Y, y0);
            c.set_float(st + state::Z, z0);
            c.set_float(st + state::LINE_END_X, x1);
            c.set_float(st + state::LINE_END_Y, y1);
            c.set_float(st + state::LINE_END_Z, z1);
        }
        let flags = c.word(a + actor::FLAGS);
        c.set_word(a + actor::FLAGS, flags | ATEL_TRIGGER_DIRTY);
        return 1;
    }
    0
}

pub fn native_007e_get_ctrl_top_id(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetNowCtrlTopId, &[])
}

pub fn native_007f_set_trigger_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let hdr = c.word(a + actor::HDR);
    let ty = c.u8(hdr + actor_hdr::TYPE) as i32;

    if ty == 2 || ty == 3 || ty == 5 || ty == 6 {
        let flags = c.word(a + actor::FLAGS);
        c.set_word(a + actor::FLAGS, field_set(flags, TRIGGER_MODE_SHIFT, v as u32));
        return 1;
    }
    0
}

pub fn native_0080_get_entrance_x(c: &mut Ctx, a: u32) -> f32 {
    let info = call::<u32>(c, F_AtelGetActorCamInfo, &[a.into()]);
    c.float(info + cam::F0C)
}

pub fn native_0081_get_entrance_y(c: &mut Ctx, a: u32) -> f32 {
    let info = call::<u32>(c, F_AtelGetActorCamInfo, &[a.into()]);
    c.float(info + cam::F10)
}

pub fn native_0082_get_entrance_z(c: &mut Ctx, a: u32) -> f32 {
    let info = call::<u32>(c, F_AtelGetActorCamInfo, &[a.into()]);
    c.float(info + cam::F14)
}

pub fn native_0083_get_entrance_yaw(c: &mut Ctx, a: u32) -> f32 {
    let info = call::<u32>(c, F_AtelGetActorCamInfo, &[a.into()]);
    c.float(info + cam::F08)
}

pub fn native_0086_get_event_jump_map(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetNowEventJumpMapNo, &[])
}

pub fn native_0087_get_now_event_jump_id(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetNowEventJumpId, &[])
}

pub fn native_0088_get_last_event_jump_map_no(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetLastEventJumpMapNo, &[])
}

pub fn native_0089_get_last_event_jump_id(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetLastEventJumpId, &[])
}

pub fn native_008a_get_map_camera_id(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetEventMapCameraId, &[])
}

pub fn native_008b_line_get_cross_side(c: &mut Ctx, a: u32) -> i32 {
    let v = call::<i32>(c, F_Script_LineActorSide, &[a.into(), (-1i32).into()]);

    if v >= 0 {
        return v;
    }
    let flags = c.word(a + actor::FLAGS);
    let r = field_get(flags, CROSSING_SIDE_SHIFT) as i32;
    if r != ATEL_CROSSING_UNSET {
        r
    } else {
        -1
    }
}

pub fn native_00f1_line_get_actor_side(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = pop_int(c, a, ctx);
    let mut r = call::<i32>(c, F_Script_LineActorSide, &[a.into(), id.into()]);

    if r < 0 {
        let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
        let target = c.u16(st + state::TARGET_ACTOR) as i32;

        if id == target || target == 0xFFFF {
            let flags = c.word(a + actor::FLAGS);
            let f = field_get(flags, CROSSING_SIDE_SHIFT) as i32;

            r = f;
            if f == ATEL_CROSSING_UNSET {
                r = -1;
            }
        }
    }
    r
}

pub fn native_008c_ctrl_get_remove_clears(c: &mut Ctx) -> i32 {
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    c.word(g + ctrl::ACTIVE_FRAMES) as i32
}

pub fn native_008e_set_half_height(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let v = pop_float(c, a, ctx);

    c.set_float(st + state::HALF_HEIGHT, v);
    v
}

game! {
    F_Native_0068_MsgSetSize => native_0068_msg_set_size(u32, u32, u32) -> i32;
    F_Native_0067_MsgSetSizePacked => native_0067_msg_set_size_packed(u32, u32, u32) -> i32;
    F_Native_0069_MsgSetInitialCancelChoice => native_0069_msg_set_initial_cancel_choice(u32, u32, u32) -> i32;
    F_Native_006a_MsgOpen => native_006a_msg_open(u32, u32, u32) -> i32;
    F_Native_006b_MsgClose => native_006b_msg_close(u32, u32, u32) -> i32;
    F_Native_01e9_MsgCloseWait => native_01e9_msg_close_wait(u32, u32, u32);
    F_Native_01e9_MsgCloseWait_Poll => native_01e9_msg_close_wait_poll(u32, u32) -> i32;
    F_Native_01e9_MsgCloseWait_Result => native_01e9_msg_close_wait_result(u32, u32) -> i32;
    F_Native_007d_MsgSelect => native_007d_msg_select(u32, u32, u32);
    F_Native_007d_MsgSelect_Poll => native_007d_msg_select_poll(u32, u32) -> i32;
    F_Native_007d_MsgSelect_Result => native_007d_msg_select_result(u32, u32, u32) -> i32;
    F_Native_0084_MsgWaitEx => native_0084_msg_wait_ex(u32, u32, u32);
    F_Native_0084_MsgWaitEx_Poll => native_0084_msg_wait_ex_poll(u32, u32) -> i32;
    F_Native_0084_MsgWaitEx_Result => native_0084_msg_wait_ex_result(u32, u32, u32) -> i32;
    F_Native_007c_MsgWait => native_007c_msg_wait(u32, u32, u32);
    F_Native_007c_MsgWait_Poll => native_007c_msg_wait_poll(u32, u32) -> i32;
    F_Native_007c_MsgWait_Result => native_007c_msg_wait_result(u32, u32, u32) -> i32;
    F_Native_0072_MoveSetFrameLimit => native_0072_move_set_frame_limit(u32, u32, u32) -> i32;
    F_Native_0073_TurnSetFrameLimit => native_0073_turn_set_frame_limit(u32, u32, u32) -> i32;
    F_Native_0074_MoveSetFrameLimitAll => native_0074_move_set_frame_limit_all(u32, u32, u32) -> i32;
    F_Native_0075_TurnSetFrameLimitAll => native_0075_turn_set_frame_limit_all(u32, u32, u32) -> i32;
    F_Native_0079_Echo => native_0079_echo(u32, u32, u32) -> i32;
    F_Native_007a_LineExtend => native_007a_line_extend(u32, u32, u32) -> i32;
    F_Native_007e_GetCtrlTopId => native_007e_get_ctrl_top_id() -> i32;
    F_Native_007f_SetTriggerMode => native_007f_set_trigger_mode(u32, u32, u32) -> i32;
    F_Native_0080_GetEntranceX => native_0080_get_entrance_x(u32) -> f32;
    F_Native_0081_GetEntranceY => native_0081_get_entrance_y(u32) -> f32;
    F_Native_0082_GetEntranceZ => native_0082_get_entrance_z(u32) -> f32;
    F_Native_0083_GetEntranceYaw => native_0083_get_entrance_yaw(u32) -> f32;
    F_Native_0086_GetEventJumpMap => native_0086_get_event_jump_map() -> i32;
    F_Native_0087_GetNowEventJumpId => native_0087_get_now_event_jump_id() -> i32;
    F_Native_0088_GetLastEventJumpMapNo => native_0088_get_last_event_jump_map_no() -> i32;
    F_Native_0089_GetLastEventJumpId => native_0089_get_last_event_jump_id() -> i32;
    F_Native_008a_GetMapCameraId => native_008a_get_map_camera_id() -> i32;
    F_Native_008b_LineGetCrossSide => native_008b_line_get_cross_side(u32) -> i32;
    F_Native_00f1_LineGetActorSide => native_00f1_line_get_actor_side(u32, u32, u32) -> i32;
    F_Native_008c_CtrlGetRemoveClears => native_008c_ctrl_get_remove_clears() -> i32;
    F_Native_008e_SetHalfHeight => native_008e_set_half_height(u32, u32, u32) -> f32;
}
