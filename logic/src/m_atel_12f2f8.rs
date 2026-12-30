//! ATEL message/select helpers and sound transfer opcode.

use crate::prelude::*;

mod atel_op_state_sound {
    pub const PHASE: u32 = 0x0;
    pub const GROUP: u32 = 0x4;
    pub const DELAY: u32 = 0x8;
}

mod ev_game_state {
    pub const SCRIPT: u32 = 72;
    pub const SEP_HEADER: u32 = 516;
}

mod sys_vt {
    pub const F8: u32 = 8;
}

pub fn atel_msg_select_start(c: &mut Ctx, a: u32, b: u32, ctx: u32, d: i32) {
    let saved0 = d;
    let value2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let value1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let value0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let saved1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let value5 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let value3 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let value4 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value0.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value1.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value2.into()]);
    call::<i32>(c, F_Native_0065_MsgSetPos, &[a.into(), b.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), 0i32.into()]);
    call::<i32>(c, F_Native_0066_MsgSetStyle, &[a.into(), b.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value3.into()]);
    call::<i32>(c, F_Native_0064_MsgSetText, &[a.into(), b.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), 0i32.into()]);
    call::<i32>(c, F_Native_009d_MsgSetFlags, &[a.into(), b.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value5.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), saved1.into()]);
    call::<i32>(c, F_Native_0069_MsgSetInitialCancelChoice, &[a.into(), b.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), (saved0 | 2).into()]);
    call::<i32>(c, F_Native_006a_MsgOpen, &[a.into(), b.into(), ctx.into()]);

    call::<i32>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), value4.into()]);
    call::<()>(c, F_Native_007d_MsgSelect, &[a.into(), b.into(), ctx.into()]);
}

pub fn native_013b_msg_choice(c: &mut Ctx, a: u32, b: u32, ctx: u32) {
    atel_msg_select_start(c, a, b, ctx, 0);
}

pub fn native_013b_msg_choice_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Poll, &[a.into(), op.into()])
}

pub fn native_013b_msg_choice_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Result, &[a.into(), op.into(), ctx.into()])
}

pub fn native_013c_msg_choice_ex(c: &mut Ctx, a: u32, b: u32, ctx: u32) {
    atel_msg_select_start(c, a, b, ctx, 8);
}

pub fn native_013c_msg_choice_ex_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Poll, &[a.into(), op.into()])
}

pub fn native_013c_msg_choice_ex_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_Native_007d_MsgSelect_Result, &[a.into(), op.into(), ctx.into()])
}

pub fn native_013d_snd_trans_sep_group(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let group = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(op + atel_op_state_sound::GROUP, group);
    c.set_int(op + atel_op_state_sound::DELAY, 2);
    c.set_int(op + atel_op_state_sound::PHASE, 0);
}

pub fn native_013d_snd_trans_sep_group_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut ret: i32 = 0;
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let mut state = c.int(op + atel_op_state_sound::PHASE);
    let val = c.int(op + atel_op_state_sound::GROUP);

    match state {
        0 => {
            let cd = call::<u32>(c, F_GetCD, &[]);
            if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0 {
                let f8 = c.word(cd + sys_vt::F8);
                if call::<i32>(c, f8, &[1i32.into()]) == 0 {
                    let script = c.word(ctrl + ev_game_state::SCRIPT);
                    let sep_header = c.word(ctrl + ev_game_state::SEP_HEADER);
                    call::<i32>(
                        c,
                        F_AtelSndTransSepSPKDataGroup,
                        &[script.into(), sep_header.into(), val.into()],
                    );
                    state = 1;
                }
            }
        }
        1 => {
            if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0 {
                call::<()>(c, F_SndStandbySepWave, &[]);
                state = 2;
            }
        }
        2 => {
            if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0 {
                state = 3;
            }
        }
        3 => {
            let delay = c.int(op + atel_op_state_sound::DELAY).wrapping_sub(1);
            c.set_int(op + atel_op_state_sound::DELAY, delay);
            if delay <= -1 {
                ret = 1;
            }
        }
        _ => {}
    }

    c.set_int(op + atel_op_state_sound::PHASE, state);
    ret
}

game! {
    F_Atel_MsgSelectStart => atel_msg_select_start(u32, u32, u32, i32);
    F_Native_013b_MsgChoice => native_013b_msg_choice(u32, u32, u32);
    F_Native_013b_MsgChoice_Poll => native_013b_msg_choice_poll(u32, u32) -> i32;
    F_Native_013b_MsgChoice_Result => native_013b_msg_choice_result(u32, u32, u32) -> i32;
    F_Native_013c_MsgChoiceEx => native_013c_msg_choice_ex(u32, u32, u32);
    F_Native_013c_MsgChoiceEx_Poll => native_013c_msg_choice_ex_poll(u32, u32) -> i32;
    F_Native_013c_MsgChoiceEx_Result => native_013c_msg_choice_ex_result(u32, u32, u32) -> i32;
    F_Native_013d_SndTransSepGroup => native_013d_snd_trans_sep_group(u32, u32, u32);
    F_Native_013d_SndTransSepGroup_Poll => native_013d_snd_trans_sep_group_poll(u32, u32) -> i32;
}
