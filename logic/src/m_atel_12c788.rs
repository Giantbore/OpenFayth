//! Field-script opcode handlers for party membership, movement delay, scalars and voice/stream playback.
use crate::prelude::*;

mod actor {
    pub const ID: u32 = 0x2e;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const SCRIPT_SCALAR: u32 = 0xaf0;
    pub const MOVEMENT_DELAY_FRAMES: u32 = 0xb16;
}

mod op_state {
    pub const V0: u32 = 0x0;
    pub const V1: u32 = 0x4;
}

mod game_state {
    pub const W214: u32 = 0x214;
}

mod sys_vt {
    pub const F8: u32 = 0x8;
}

pub fn native_00ca_party_add(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    call::<()>(c, F_MsSetSavePlyJoin, &[v.into(), 1i32.into()]);
    v
}

pub fn native_00cb_party_remove(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    call::<()>(c, F_MsSetSavePlyJoin, &[id.into(), 0i32.into()]);
    with_stack(c, 12, |c, v| {
        call::<()>(c, F_MsGetSavePartyMember, &[v.into(), (v + 4).into(), (v + 8).into()]);
        for i in 0..3u32 {
            let p = v + i * 4;
            if c.int(p) == id && id != 0xFF {
                c.set_int(p, 0xFF);
            }
        }
        let (x, y, z) = (c.int(v), c.int(v + 4), c.int(v + 8));
        call::<()>(c, F_MsSetSavePartyMember, &[x.into(), y.into(), z.into()]);
    });
    id
}

pub fn native_00cc_party_is_joined(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r = call::<i32>(c, F_MsGetSavePlyJoin, &[id.into()]);

    (r == 1) as i32
}

pub fn native_00cd_worker_in_party(c: &mut Ctx, a: u32) -> i32 {
    let id = c.int(a + actor::BOUND_PC_ID);

    with_stack(c, 12, |c, v| {
        call::<()>(c, F_MsGetSavePartyMember, &[v.into(), (v + 4).into(), (v + 8).into()]);
        for i in 0..3u32 {
            if id == c.int(v + i * 4) && id != 0xFF {
                return 1;
            }
        }
        0
    })
}

pub fn native_00e7_party_swap_in(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let w = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    if v == -1 {
        v = 0xFF;
    }
    call::<i32>(c, F_MsExchangeSaveParty, &[v.into(), w.into()]);
    v
}

pub fn native_00e6_party_is_in_slot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    with_stack(c, 12, |c, v| {
        call::<()>(c, F_MsGetSavePartyMember, &[v.into(), (v + 4).into(), (v + 8).into()]);
        for i in 0..3u32 {
            if id == c.int(v + i * 4) && id != 0xFF {
                return 1;
            }
        }
        0
    })
}

pub fn native_00ce_set_movement_delay(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    c.set_u16(a + actor::MOVEMENT_DELAY_FRAMES, v as u16);
}

pub fn native_00cf_set_scalar(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    c.set_int(a + actor::SCRIPT_SCALAR, v);
}

pub fn native_00d0_get_scalar(c: &mut Ctx, a: u32) -> i32 {
    c.int(a + actor::SCRIPT_SCALAR)
}

pub fn native_00d1_stop_move_all(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = c.u16(a + actor::ID);

    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), id.into()]);
    call::<i32>(c, F_Native_0036_WorkerStopMoveAll, &[a.into(), op.into(), ctx.into()])
}

pub fn native_00d2_stop_turn_all(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = c.u16(a + actor::ID);

    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), id.into()]);
    call::<i32>(c, F_Native_0037_WorkerStopTurnAll, &[a.into(), op.into(), ctx.into()])
}

pub fn native_00d3_stop_move(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = c.u16(a + actor::ID);

    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), id.into()]);
    call::<i32>(c, F_Native_0077_WorkerStopMove, &[a.into(), op.into(), ctx.into()])
}

pub fn native_00d4_stop_turn(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id = c.u16(a + actor::ID);

    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), id.into()]);
    call::<i32>(c, F_Native_0078_WorkerStopTurn, &[a.into(), op.into(), ctx.into()])
}

pub fn native_00d5_voice_standby(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    c.set_int(op + op_state::V0, v);
}

pub fn native_00d5_voice_standby_poll(c: &mut Ctx) -> i32 {
    let mut r = 0;
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f8 = c.word(cd + sys_vt::F8);

    if call::<i32>(c, f8, &[1i32.into()]) == 0 && call::<i32>(c, F_TkSndReportStatus, &[]) == 0 {
        if call::<i32>(c, F_MovieIsActive, &[]) == 0 {
            r = 5;
        }
    }
    if call::<u32>(c, F_AtelGetBindMaskStatus, &[]) != 0 {
        r = 0;
    }
    r
}

pub fn native_00d5_voice_standby_result(c: &mut Ctx, _a: u32, p: u32, _ctx: u32) -> i32 {
    let v = c.int(p);

    if call::<i32>(c, F_TkSndIsStandbyVoice, &[]) == 0 {
        call::<()>(c, F_SndStandbyStream, &[v.into()]);
    }
    0
}

pub fn native_024e_set_voice_wait(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    c.set_int(g + game_state::W214, v);
}

pub fn native_00d6_voice_start(c: &mut Ctx, _a: u32, op: u32) {
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);

    c.set_int(op + op_state::V1, 0);
    let w = c.int(g + game_state::W214);
    let v = if w < 0 {
        call::<i32>(c, F_SndCalcVoiceWait, &[])
    } else if call::<i32>(c, F_FFXGetVideoMode, &[]) != 0 {
        w
    } else {
        0
    };
    c.set_int(op + op_state::V0, v);
    c.set_int(g + game_state::W214, -1);
}

pub fn native_00d6_voice_start_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut r = 0;
    let cd = call::<u32>(c, F_GetCD, &[]);
    let v = call::<i32>(c, F_SndSqsIopSoundSystemStatus, &[]);
    let mode = c.int(op + op_state::V1);
    let mut case1 = mode == 1;

    if mode == 0 {
        let f8 = c.word(cd + sys_vt::F8);
        if (v & 0x10000) == 0
            && call::<i32>(c, f8, &[1i32.into()]) == 0
            && call::<i32>(c, F_TkSndReportStatus, &[]) == 0
            && call::<i32>(c, F_MovieIsActive, &[]) == 0
        {
            c.set_int(op + op_state::V1, 1);
            case1 = true;
        }
    }
    if case1 {
        let v0 = c.int(op + op_state::V0);
        if v0 <= 0 {
            r = 5;
        } else {
            c.set_int(op + op_state::V0, v0.wrapping_sub(1));
        }
    }
    r
}

pub fn native_00d6_voice_start_result(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> i32 {
    let v = call::<u8>(c, F_AtelGetVoicePan, &[]) as i32;

    let vol = call::<u8>(c, F_AtelGetVagStreamVolume, &[]) as i32;
    call::<()>(c, F_SndStartStream2, &[v.into(), vol.into()]);
    0
}

pub fn native_00d7_voice_stop(c: &mut Ctx) -> i32 {
    call::<()>(c, F_SndStopStream, &[]);
    0
}

pub fn native_00d8_voice_is_playing(c: &mut Ctx) -> i32 {
    (call::<i32>(c, F_SndGetStreamState, &[]) != 0) as i32
}

pub fn native_00d9_sound_wait(c: &mut Ctx) -> i32 {
    let r = call::<i32>(c, F_SndGetStreamState, &[]);

    if r == 0 {
        1
    } else {
        0
    }
}

game! {
    F_Native_00ca_PartyAdd => native_00ca_party_add(u32, u32, u32) -> i32;
    F_Native_00cb_PartyRemove => native_00cb_party_remove(u32, u32, u32) -> i32;
    F_Native_00cc_PartyIsJoined => native_00cc_party_is_joined(u32, u32, u32) -> i32;
    F_Native_00cd_WorkerInParty => native_00cd_worker_in_party(u32) -> i32;
    F_Native_00e7_PartySwapIn => native_00e7_party_swap_in(u32, u32, u32) -> i32;
    F_Native_00e6_PartyIsInSlot => native_00e6_party_is_in_slot(u32, u32, u32) -> i32;
    F_Native_00ce_SetMovementDelay => native_00ce_set_movement_delay(u32, u32, u32);
    F_Native_00cf_SetScalar => native_00cf_set_scalar(u32, u32, u32);
    F_Native_00d0_GetScalar => native_00d0_get_scalar(u32) -> i32;
    F_Native_00d1_StopMoveAll => native_00d1_stop_move_all(u32, u32, u32) -> i32;
    F_Native_00d2_StopTurnAll => native_00d2_stop_turn_all(u32, u32, u32) -> i32;
    F_Native_00d3_StopMove => native_00d3_stop_move(u32, u32, u32) -> i32;
    F_Native_00d4_StopTurn => native_00d4_stop_turn(u32, u32, u32) -> i32;
    F_Native_00d5_VoiceStandby => native_00d5_voice_standby(u32, u32, u32);
    F_Native_00d5_VoiceStandby_Poll => native_00d5_voice_standby_poll() -> i32;
    F_Native_00d5_VoiceStandby_Result => native_00d5_voice_standby_result(u32, u32, u32) -> i32;
    F_Native_024e_SetVoiceWait => native_024e_set_voice_wait(u32, u32, u32);
    F_Native_00d6_VoiceStart => native_00d6_voice_start(u32, u32);
    F_Native_00d6_VoiceStart_Poll => native_00d6_voice_start_poll(u32, u32) -> i32;
    F_Native_00d6_VoiceStart_Result => native_00d6_voice_start_result(u32, u32, u32) -> i32;
    F_Native_00d7_VoiceStop => native_00d7_voice_stop() -> i32;
    F_Native_00d8_VoiceIsPlaying => native_00d8_voice_is_playing() -> i32;
    F_Native_00d9_SoundWait => native_00d9_sound_wait() -> i32;
}
