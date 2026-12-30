//! Field-script opcode handlers: select-lock flag, party members and slots, hyouka menu flag, minimap, wait-for-signal, debug memset, event new-game and music.
use crate::prelude::*;

mod actor {
    pub const SLOT_IDX: u32 = 0x32;
    pub const FLAGS34: u32 = 0x34;
    pub const BOUND_PC_ID: u32 = 0x40;
}

mod op_state {
    pub const V0: u32 = 0x0;
    pub const V1: u32 = 0x4;
}

mod sysvt {
    pub const F8: u32 = 0x8;
}

pub fn native_00e5_msg_set_select_locks_control(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let w = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let on = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;
    let v = (c.int(w) & !0x800) | (on << 11);
    c.set_int(w, v);
    on
}

pub fn native_00e8_party_get_members(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v3_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v1_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3 = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), v3_id.into()]);
    let v2 = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), v2_id.into()]);
    let v1 = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), v1_id.into()]);
    call::<()>(c, F_MsGetSavePartyMember, &[v1.into(), v2.into(), v3.into()]);
    if c.int(v1) == 0xFF {
        c.set_word(v1, 0xFFFF_FFFF);
    }
    if c.int(v2) == 0xFF {
        c.set_word(v2, 0xFFFF_FFFF);
    }
    if c.int(v3) == 0xFF {
        c.set_word(v3, 0xFFFF_FFFF);
    }
    1
}

pub fn native_00e9_set_hyouka_menu_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let w = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let on = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;
    let v = (c.int(w) & !0x1000) | (on << 12);
    c.set_int(w, v);
    on
}

pub fn native_00ea_get_hyouka_menu_enable(c: &mut Ctx) -> i32 {
    let w = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    ((c.u8(w + 1) >> 4) & 1) as i32
}

pub fn native_00eb_get_slot_index(c: &mut Ctx, a: u32) -> i32 {
    c.u8(a + actor::SLOT_IDX) as i32
}

pub fn native_00ec_party_get_slot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if id == -1 {
        return -1;
    }
    with_stack(c, 12, |c, v| {
        call::<()>(c, F_MsGetSavePartyMember, &[v.into(), (v + 4).into(), (v + 8).into()]);
        for i in 0..3u32 {
            if id == c.int(v + 4 * i) && id != 0xFF {
                return i as i32;
            }
        }
        -1
    })
}

pub fn native_00ed_get_bound_pc_id(c: &mut Ctx, a: u32) -> i32 {
    c.word(a + actor::BOUND_PC_ID) as i32
}

pub fn native_00ee_worker_is_user_controlled(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    ((c.u8(p + actor::FLAGS34) >> 5) & 1) as i32
}

pub fn native_00ef_minimap_set_own_visible(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;
    let p = a + actor::FLAGS34 + 3;
    let b = c.u8(p);
    c.set_u8(p, (b & !0x08) | ((on as u8) << 3));
    on
}

pub fn native_00f0_line_set_table(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), id.into()]);
    call::<()>(c, F_Atel_SetLineTable, &[a.into(), v.into()]);
    1
}

pub fn native_00f2_minimap_set_draw_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelSetGuideMapDrawBlizFlag, &[v.into()])
}

pub fn native_015e_minimap_set_force_draw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelSetGuideMapDrawFlag, &[v.into()])
}

pub fn native_015d_minimap_set_bliz_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelSetGuideMapForceDrawFlag, &[v.into()])
}

pub fn native_00f3_minimap_set_corner(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_GuideMapSetMode, &[v.into()]);
    v
}

pub fn native_00f6_wait_worker_signal(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(op + op_state::V0, x);
    c.set_int(op + op_state::V1, if y > 0 { y } else { 1 });
}

pub fn native_00f6_wait_worker_signal_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let x = c.int(op + op_state::V0);
    let y = c.int(op + op_state::V1);
    if x < 0 {
        5
    } else if call::<i32>(c, F_Atel_HasSignalFromLevel, &[x.into(), y.into()]) != 0 {
        0
    } else {
        5
    }
}

pub fn native_00f7_wait_party_signal(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let mut y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let worker = call::<i32>(c, F_AtelGetPartyWorker, &[x.into()]);
    c.set_int(op + op_state::V0, worker);
    if y <= 0 {
        y = 1;
    }
    c.set_int(op + op_state::V1, y);
}

pub fn native_00f7_wait_party_signal_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    native_00f6_wait_worker_signal_poll(c, a, op)
}

pub fn native_00f8_debug_var_memset(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let fill = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let var = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let o = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), var.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<u32>(c, F_memset, &[o.into(), fill.into(), n.into()]);
    }
    n
}

pub fn native_00f9_get_event_new_game(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        return call::<i32>(c, F_TkGetEventNewGame, &[]);
    }
    1
}

pub fn native_00fa_set_event_new_game(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_TkSetEventNewGame, &[v.into()]);
    v
}

pub fn native_00fb_msg_get_input_cursor(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<u32>(c, F_AtelGetMesWinWork, &[v.into()]);
    call::<i32>(c, F_TOGetMessageInputCursor, &[v.into()])
}

pub fn native_00fc_set_save_event_bit(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Atel_SetSaveEventBit, &[v.into()])
}

pub fn native_0102_music_load(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(op + op_state::V0, v);
}

pub fn native_0102_music_load_poll(c: &mut Ctx) -> i32 {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let mut r = 0;
    if call::<i32>(c, F_TkSndReportStatus, &[]) == 0 {
        let f8 = c.word(vt + sysvt::F8);
        if call::<i32>(c, f8, &[1i32.into()]) == 0 {
            r = 5;
        }
    }
    r
}

pub fn native_0102_music_load_result(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let v = c.int(op + op_state::V0);
    call::<()>(c, F_SndMusicRead, &[v.into()]);
    v
}

pub fn native_0103_music_clear_if_track(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_AtelGetMusicNumber, &[]) == v {
        call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
    }
    call::<()>(c, F_SndMusicClear, &[v.into()]);
    call::<()>(c, F_SndMusicClear, &[0x8Ai32.into()]);
    1
}

pub fn native_016c_music_stop_current(c: &mut Ctx) -> i32 {
    let v = call::<i32>(c, F_AtelGetMusicNumber, &[]);
    if v >= 0 {
        call::<()>(c, F_SndMusicStop, &[v.into()]);
    }
    call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
    1
}

pub fn native_016d_music_stop(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_AtelGetMusicNumber, &[]) == v {
        call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
    }
    call::<()>(c, F_SndMusicStop, &[v.into()]);
    1
}

pub fn native_0104_music_play(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndMusicReplayPointClear, &[v.into()]);
    call::<()>(c, F_SndMusicStart, &[v.into()]);
    call::<()>(c, F_AtelRegistMusicNumber, &[v.into()]);
    1
}

pub fn native_0166_music_start(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndMusicStart, &[v.into()]);
    call::<()>(c, F_AtelRegistMusicNumber, &[v.into()]);
    1
}

pub fn native_0167_music_set_replay_point(c: &mut Ctx) -> i32 {
    call::<()>(c, F_SndMusicReplayPointSet, &[]);
    1
}

game! {
    F_Native_00e5_MsgSetSelectLocksControl => native_00e5_msg_set_select_locks_control(u32, u32, u32) -> i32;
    F_Native_00e8_PartyGetMembers => native_00e8_party_get_members(u32, u32, u32) -> i32;
    F_Native_00e9_SetHyoukaMenuEnable => native_00e9_set_hyouka_menu_enable(u32, u32, u32) -> i32;
    F_Native_00ea_GetHyoukaMenuEnable => native_00ea_get_hyouka_menu_enable() -> i32;
    F_Native_00eb_GetSlotIndex => native_00eb_get_slot_index(u32) -> i32;
    F_Native_00ec_PartyGetSlot => native_00ec_party_get_slot(u32, u32, u32) -> i32;
    F_Native_00ed_GetBoundPcId => native_00ed_get_bound_pc_id(u32) -> i32;
    F_Native_00ee_WorkerIsUserControlled => native_00ee_worker_is_user_controlled(u32, u32, u32) -> i32;
    F_Native_00ef_MinimapSetOwnVisible => native_00ef_minimap_set_own_visible(u32, u32, u32) -> i32;
    F_Native_00f0_LineSetTable => native_00f0_line_set_table(u32, u32, u32) -> i32;
    F_Native_00f2_MinimapSetDrawFlag => native_00f2_minimap_set_draw_flag(u32, u32, u32) -> i32;
    F_Native_015e_MinimapSetForceDraw => native_015e_minimap_set_force_draw(u32, u32, u32) -> i32;
    F_Native_015d_MinimapSetBlizFlag => native_015d_minimap_set_bliz_flag(u32, u32, u32) -> i32;
    F_Native_00f3_MinimapSetCorner => native_00f3_minimap_set_corner(u32, u32, u32) -> i32;
    F_Native_00f6_WaitWorkerSignal => native_00f6_wait_worker_signal(u32, u32, u32);
    F_Native_00f6_WaitWorkerSignal_Poll => native_00f6_wait_worker_signal_poll(u32, u32) -> i32;
    F_Native_00f7_WaitPartySignal => native_00f7_wait_party_signal(u32, u32, u32);
    F_Native_00f7_WaitPartySignal_Poll => native_00f7_wait_party_signal_poll(u32, u32) -> i32;
    F_Native_00f8_DebugVarMemset => native_00f8_debug_var_memset(u32, u32, u32) -> i32;
    F_Native_00f9_GetEventNewGame => native_00f9_get_event_new_game() -> i32;
    F_Native_00fa_SetEventNewGame => native_00fa_set_event_new_game(u32, u32, u32) -> i32;
    F_Native_00fb_MsgGetInputCursor => native_00fb_msg_get_input_cursor(u32, u32, u32) -> i32;
    F_Native_00fc_SetSaveEventBit => native_00fc_set_save_event_bit(u32, u32, u32) -> i32;
    F_Native_0102_MusicLoad => native_0102_music_load(u32, u32, u32);
    F_Native_0102_MusicLoad_Poll => native_0102_music_load_poll() -> i32;
    F_Native_0102_MusicLoad_Result => native_0102_music_load_result(u32, u32) -> i32;
    F_Native_0103_MusicClearIfTrack => native_0103_music_clear_if_track(u32, u32, u32) -> i32;
    F_Native_016c_MusicStopCurrent => native_016c_music_stop_current() -> i32;
    F_Native_016d_MusicStop => native_016d_music_stop(u32, u32, u32) -> i32;
    F_Native_0104_MusicPlay => native_0104_music_play(u32, u32, u32) -> i32;
    F_Native_0166_MusicStart => native_0166_music_start(u32, u32, u32) -> i32;
    F_Native_0167_MusicSetReplayPoint => native_0167_music_set_replay_point() -> i32;
}
