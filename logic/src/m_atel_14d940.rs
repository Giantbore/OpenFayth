//! Atel event state: movie playback buffers and state, battle-end and volume settings, pause and soft-reset checks,
//! event frame and removal, and the summon-name and monster-capture helpers.
use crate::prelude::*;

/// Fields of the save event block (SaveData), at the offsets of the game's layout.
mod save {
    pub const ITEM_MAP_X: u32 = 0xb4;
    pub const ITEM_MAP_Y: u32 = 0xb6;
    pub const MOVIE_ID: u32 = 0xd8;
    pub const MOVIE_FLAGS: u32 = 0xdc;
    pub const MOVIE_STATE: u32 = 0xe0;
    pub const BATTLE_END: u32 = 0xe4;
    pub const DISPATCH_BATTLE_END_SIGNALS: u32 = 0xe8;
}

/// Fields of the control work (EvGameState).
mod ctrl {
    pub const FLAGS: u32 = 0x0;
    pub const ACTIVE_FRAMES: u32 = 0x1f4;
    pub const F210: u32 = 0x210;
}

/// Field of the save menu (SaveMenu).
mod menu {
    pub const OPTIONS_FLAGS: u32 = 0x0;
}

/// Entries of the monster capture table (MonsterCaptureEntry).
mod capture {
    pub const SIZE: u32 = 8;
    pub const GROUP0: u32 = 2;
    pub const GROUP1: u32 = 4;
}

/// Movie states (ATEL_MOVIE_*).
mod movie_state {
    pub const IDLE: i32 = 0;
    pub const LOAD: i32 = 1;
    pub const READY: i32 = 2;
    pub const CHANGE_FLAGS: i32 = 3;
    pub const STOP_KEEP_BUFFERS: i32 = 4;
    pub const PLAYING: i32 = 5;
    pub const RELEASE: i32 = 6;
}

fn save_event(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_TkGetSaveEventAddress, &[])
}

fn debug_string(c: &mut Ctx, s: u32) {
    call::<()>(c, F_AtelPs2DebugString, &[s.into()]);
}

pub fn atel_regist_music_number(c: &mut Ctx, v: i32) {
    c.set_int(g_AtelMusicNumber, v);
}

pub fn atel_get_music_number(c: &mut Ctx) -> i32 {
    c.int(g_AtelMusicNumber)
}

pub fn atel_set_vag_stream_volume(c: &mut Ctx, v: i32) {
    c.set_u8(g_AtelVagStreamVolume, v as u8);
}

pub fn atel_set_voice_pan(c: &mut Ctx, v: i32) {
    c.set_u8(g_AtelVoicePan, v as u8);
}

pub fn atel_get_vag_stream_volume(c: &mut Ctx) -> u8 {
    c.u8(g_AtelVagStreamVolume)
}

pub fn atel_get_voice_pan(c: &mut Ctx) -> u8 {
    c.u8(g_AtelVoicePan)
}

pub fn atel_set_event_mode(c: &mut Ctx, v: i32) {
    c.set_u8(g_AtelEventMode, v as u8);
}

pub fn atel_get_event_mode(c: &mut Ctx) -> i32 {
    if c.u8(g_AtelEventMode) == 0xff {
        return call::<i32>(c, F_FFXGetDefaultEventMode, &[]);
    }
    c.u8(g_AtelEventMode) as i32
}

pub fn atel_event_set_up_hook_stub(_c: &mut Ctx) {}

pub fn yi_reset_thunk(c: &mut Ctx) {
    call::<()>(c, F_yiReset, &[]);
}

pub fn atel_free_actor_buffer(c: &mut Ctx, i: i32) {
    let p = g_AtelActorBuffers.wrapping_add((i as u32).wrapping_mul(4));
    let buffer = c.word(p);
    if buffer != 0 {
        call::<()>(c, F_FlushCache, &[0u32.into()]);
        call::<()>(c, F_TkFree, &[buffer.into()]);
        call::<()>(c, F_FlushCache, &[0u32.into()]);
        c.set_word(p, 0);
    }
}

pub fn atel_alloc_actor_buffer(c: &mut Ctx, i: i32, v: i32) -> u32 {
    atel_free_actor_buffer(c, i);
    call::<()>(c, F_FlushCache, &[0u32.into()]);
    let buffer = call::<u32>(c, F_TkMalloc, &[v.into()]);
    call::<()>(c, F_FlushCache, &[0u32.into()]);
    c.set_word(g_AtelActorBuffers.wrapping_add((i as u32).wrapping_mul(4)), buffer);
    buffer
}

pub fn atel_free_bin_hdr_buffer(c: &mut Ctx, i: i32) {
    let p = g_AtelBinHdrBuffers.wrapping_add((i as u32).wrapping_mul(4));
    let buffer = c.word(p);
    if buffer != 0 {
        call::<()>(c, F_FlushCache, &[0u32.into()]);
        call::<()>(c, F_TkFree, &[buffer.into()]);
        c.set_word(p, 0);
        call::<()>(c, F_FlushCache, &[0u32.into()]);
    }
}

pub fn atel_set_bin_hdr_buffer(c: &mut Ctx, i: i32, event: u32) {
    atel_free_bin_hdr_buffer(c, i);
    c.set_word(g_AtelBinHdrBuffers.wrapping_add((i as u32).wrapping_mul(4)), event);
}

pub fn atel_set_movie_state(c: &mut Ctx, v: i32) {
    let s = save_event(c);
    c.set_int(s + save::MOVIE_STATE, v);
}

pub fn atel_set_movie_id(c: &mut Ctx, v: i32) {
    let s = save_event(c);
    c.set_int(s + save::MOVIE_ID, v);
}

pub fn atel_set_movie_flags(c: &mut Ctx, v: i32) {
    let s = save_event(c);
    c.set_int(s + save::MOVIE_FLAGS, v);
}

pub fn atel_get_movie_state(c: &mut Ctx) -> i32 {
    let s = save_event(c);
    c.int(s + save::MOVIE_STATE)
}

pub fn atel_get_save_movie_id(c: &mut Ctx) -> i32 {
    let s = save_event(c);
    c.int(s + save::MOVIE_ID)
}

pub fn atel_get_save_movie_flags(c: &mut Ctx) -> i32 {
    let s = save_event(c);
    c.int(s + save::MOVIE_FLAGS)
}

pub fn atel_clear_battle_end_flags(c: &mut Ctx) {
    let r = save_event(c);
    c.set_int(r + save::BATTLE_END, 0);
    c.set_u16(r + save::DISPATCH_BATTLE_END_SIGNALS, 0);
}

pub fn atel_set_dispatch_battle_end_signals(c: &mut Ctx, v: i32) {
    let s = save_event(c);
    c.set_u16(s + save::DISPATCH_BATTLE_END_SIGNALS, v as u16);
}

pub fn atel_get_battle_end_tag_always(c: &mut Ctx) -> u16 {
    let s = save_event(c);
    c.u16(s + save::DISPATCH_BATTLE_END_SIGNALS)
}

pub fn atel_set_battle_end(c: &mut Ctx, v: i32) {
    let s = save_event(c);
    c.set_int(s + save::BATTLE_END, v);
}

pub fn atel_get_battle_end(c: &mut Ctx) -> i32 {
    let s = save_event(c);
    c.int(s + save::BATTLE_END)
}

pub fn atel_init_movie_state(c: &mut Ctx) {
    atel_set_movie_state(c, movie_state::IDLE);
    c.set_word(g_AtelMovieHeader, 0);
    c.set_word(g_AtelMovieTaskBuffer, 0);
    c.set_word(g_AtelMovieBuffer, 0);
}

pub fn atel_movie_release_buffers(c: &mut Ctx, all: i32) {
    call::<()>(c, F_MovieStopAndRelease, &[]);
    if all != 0 {
        let buffer = c.word(g_AtelMovieBuffer);
        if buffer != 0 {
            call::<()>(c, F_TkFree, &[buffer.into()]);
            c.set_word(g_AtelMovieBuffer, 0);
        }
        let task = c.word(g_AtelMovieTaskBuffer);
        if task != 0 {
            call::<()>(c, F_TkFree, &[task.into()]);
            c.set_word(g_AtelMovieTaskBuffer, 0);
        }
        let header = c.word(g_AtelMovieHeader);
        if header != 0 {
            call::<()>(c, F_TkFree, &[header.into()]);
            c.set_word(g_AtelMovieHeader, 0);
        }
    }
}

pub fn atel_event_free_movie(c: &mut Ctx) {
    match atel_get_movie_state(c) {
        movie_state::STOP_KEEP_BUFFERS => atel_movie_release_buffers(c, 0),
        movie_state::LOAD | movie_state::READY | movie_state::CHANGE_FLAGS | movie_state::PLAYING => {}
        _ => {
            atel_movie_release_buffers(c, 1);
            atel_set_movie_state(c, movie_state::IDLE);
        }
    }
}

pub fn atel_movie_start_play(c: &mut Ctx) -> i32 {
    let mut r = 0;
    match atel_get_movie_state(c) {
        movie_state::READY | movie_state::CHANGE_FLAGS | movie_state::STOP_KEEP_BUFFERS => {
            r = 1;
            let flags = atel_get_save_movie_flags(c);
            let header = c.word(g_AtelMovieHeader);
            let cd_size = c.int(g_AtelMovieCdSize);
            let work = c.word(g_AtelMovieBuffer + 4);
            let group = c.word(g_AtelMovieTaskBuffer + 4);
            call::<()>(
                c,
                F_MovieStartFromMemory,
                &[flags.into(), header.into(), cd_size.into(), work.into(), group.into()],
            );
            atel_set_movie_state(c, movie_state::PLAYING);
        }
        _ => {}
    }
    r
}

pub fn atel_movie_prepare_buffers(c: &mut Ctx) {
    match atel_get_movie_state(c) {
        movie_state::CHANGE_FLAGS => {
            debug_string(c, g_AtelStrMovieInitRdy2);
            atel_movie_release_buffers(c, 0);
        }
        movie_state::LOAD => {
            with_stack(c, 8, |c, p| {
                debug_string(c, g_AtelStrMovieInitWait);
                atel_movie_release_buffers(c, 1);
                let id = atel_get_save_movie_id(c);
                call::<()>(c, F_MovieGetCdFileInfo, &[id.into(), p.into(), (p + 4).into()]);
                let a = c.int(p);
                let b = c.int(p + 4);
                let cd_size = call::<i32>(c, F_TkCdSize, &[a.into(), b.into()]);
                c.set_int(g_AtelMovieCdSize, cd_size);
                let header = call::<u32>(c, F_TkCdReadWithMalloc, &[a.into(), b.into()]);
                c.set_word(g_AtelMovieHeader, header);
                debug_string(c, g_AtelStrMovieInitSaTask);
                let t = call::<i32>(c, F_sa_task_buff_size_get, &[1i32.into()]);
                debug_string(c, g_AtelStrMovieInitMalloc1);
                let task = call::<u32>(c, F_TkMalloc, &[t.into()]);
                c.set_word(g_AtelMovieTaskBuffer, task);
                debug_string(c, g_AtelStrMovieInitMalloc1Done);
                let header = c.word(g_AtelMovieHeader);
                let t = call::<i32>(c, F_MovieCalcMemWorkSize, &[header.into()]);
                debug_string(c, g_AtelStrMovieInitMalloc2);
                let work = call::<u32>(c, F_TkMalloc, &[t.into()]);
                c.set_word(g_AtelMovieBuffer, work);
                debug_string(c, g_AtelStrMovieInitMalloc2Done);
                debug_string(c, g_AtelStrMovieInitChange);
                atel_set_movie_state(c, movie_state::READY);
            });
        }
        _ => {}
    }
}

pub fn atel_set_on_memory_movie_file_wait(c: &mut Ctx, a: i32, b: i32) {
    atel_set_movie_state(c, movie_state::LOAD);
    atel_set_movie_id(c, a);
    atel_set_movie_flags(c, b);
}

pub fn atel_movie_reload(c: &mut Ctx) {
    match atel_get_movie_state(c) {
        movie_state::READY | movie_state::CHANGE_FLAGS | movie_state::STOP_KEEP_BUFFERS | movie_state::PLAYING => {
            atel_set_movie_state(c, movie_state::LOAD);
        }
        _ => {}
    }
}

pub fn atel_movie_stop_keep_buffers(c: &mut Ctx) {
    match atel_get_movie_state(c) {
        movie_state::READY | movie_state::CHANGE_FLAGS | movie_state::STOP_KEEP_BUFFERS | movie_state::PLAYING => {
            atel_set_movie_state(c, movie_state::STOP_KEEP_BUFFERS);
        }
        _ => {}
    }
}

pub fn atel_set_movie_texture(c: &mut Ctx, a: i32, b: i32) {
    match atel_get_movie_state(c) {
        movie_state::READY | movie_state::CHANGE_FLAGS | movie_state::STOP_KEEP_BUFFERS | movie_state::PLAYING => {
            if a == atel_get_save_movie_id(c) {
                if b != atel_get_save_movie_flags(c) {
                    atel_set_movie_state(c, movie_state::CHANGE_FLAGS);
                    atel_set_movie_flags(c, b);
                }
            } else {
                atel_set_on_memory_movie_file_wait(c, a, b);
            }
        }
        _ => atel_set_on_memory_movie_file_wait(c, a, b),
    }
}

pub fn atel_release_movie(c: &mut Ctx) {
    atel_set_movie_state(c, movie_state::RELEASE);
    atel_set_movie_id(c, -1);
}

pub fn func_0014e180(_c: &mut Ctx) {}

pub fn func_0014e188(_c: &mut Ctx) {}

pub fn func_0014e190(_c: &mut Ctx) {}

pub fn func_0014e198(_c: &mut Ctx) {}

pub fn func_0014e1a0(_c: &mut Ctx) {}

pub fn atel_event_frame_hook_stub(_c: &mut Ctx) {}

pub fn atel_clear_pause_flag(c: &mut Ctx) {
    c.set_int(g_AtelPauseFlag, 0);
    c.set_int(g_AtelPauseDelay, 0);
}

pub fn atel_set_pause_flag(c: &mut Ctx) {
    c.set_int(g_AtelPauseFlag, 1);
}

pub fn atel_check_pause(c: &mut Ctx) {
    let mut pad1 = call::<i32>(c, F_AtelGetControler, &[]);
    let mut pad2 = call::<i32>(c, F_AtelGetPadHeld, &[]);
    pad1 &= 0xfff;
    pad2 &= 0xfff;
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let gs = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let f210 = gs + ctrl::F210;

    let w = c.int(f210) & !4;
    c.set_int(f210, w);
    if c.int(g_AtelPauseDelay) != 0 {
        let d = c.int(g_AtelPauseDelay);
        c.set_int(g_AtelPauseDelay, d.wrapping_sub(1));
    }

    let mut ok = true;
    let mut hdd = 0i32;
    if (c.word(gs + ctrl::FLAGS) & 1) == 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if pad1 == 0x800 && pad2 == pad1 && c.int(g_AtelPauseDelay) == 0 {
        atel_set_pause_flag(c);
    }
    if (c.word(gs + ctrl::FLAGS) & 8) == 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if call::<i32>(c, F_MovieIsActive, &[]) != 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 || (c.word(gs + ctrl::FLAGS) & 0x3000000) != 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if call::<i32>(c, F_Atel_EffectIdlePoll, &[0i32.into()]) == 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if (c.word(gs + ctrl::FLAGS) & 0x80000400) != 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if call::<i32>(c, F_AtelGetTotalActorNumber2, &[]) == 0 {
        atel_clear_pause_flag(c);
        ok = false;
    }
    let r = i32::from(call::<u8>(c, F_AtelGetOverlayStatus, &[]));
    if r < 4 && r > 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if ((c.word(f210) >> 4) & 1) == 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if ((c.word(f210) >> 3) & 1) == 0 {
        atel_clear_pause_flag(c);
        ok = false;
    }
    if ((c.word(f210) >> 1) & 1) != 0 {
        atel_clear_pause_flag(c);
        ok = false;
        c.set_int(g_AtelPauseDelay, 12);
    }
    if ok
        && c.int(g_AtelPauseFlag) == 0
        && call::<u8>(c, F_TkGetHddErrorFlag, &[]) == 0
        && call::<i32>(c, F_get_hdd_err, &[]) != 0
    {
        hdd = 1;
        c.set_int(g_AtelPauseFlag, 1);
        call::<()>(c, F_TkSetHddErrorFlag, &[1u8.into()]);
    }
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        ok = false;
    }
    if ok && c.int(g_AtelPauseFlag) != 0 {
        call::<()>(c, F_Sg_MenuSetReserve, &[((hdd as u32) | 0x4100_0000).into()]);
        let v = c.int(f210) | 4;
        c.set_int(f210, v);
        atel_clear_pause_flag(c);
        c.set_int(g_AtelPauseDelay, 12);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
}

pub fn atel_exec_soft_ware_reset(c: &mut Ctx) {
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let gs = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let f210 = gs + ctrl::F210;
    let mut ok = (c.word(gs + ctrl::FLAGS) & 1) != 0;
    if call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 || (c.word(gs + ctrl::FLAGS) & 0x3000000) != 0 {
        ok = false;
    }
    if call::<i32>(c, F_Atel_EffectIdlePoll, &[0i32.into()]) == 0 {
        ok = false;
    }
    if (c.word(gs + ctrl::FLAGS) & 0x80000000) != 0 {
        ok = false;
    }
    if ((c.word(f210) >> 1) & 1) != 0 {
        ok = false;
    }
    if call::<i32>(c, F_MovieIsActive, &[]) != 0 {
        ok = false;
    }
    match call::<u8>(c, F_AtelGetOverlayStatus, &[]) {
        1 | 2 | 3 => ok = false,
        _ => {}
    }
    if ((c.word(f210) >> 4) & 1) == 0 {
        ok = false;
    }
    if call::<i32>(c, F_AtelGetNowEventJumpId, &[]) == 0x15c {
        ok = false;
    }
    if call::<i32>(c, F_AtelGetNowEventJumpId, &[]) == 0x15d {
        ok = false;
    }
    if call::<i32>(c, F_AtelGetNowEventJumpId, &[]) == 0x17 {
        ok = false;
    }
    if ((c.word(f210) >> 6) & 1) == 0 {
        ok = false;
    }
    if call::<i32>(c, F_TkSndIsStandbyVoice, &[]) != 0 {
        ok = false;
    }
    if call::<i32>(c, F_TkSndIsReadVoice, &[]) != 0 {
        ok = false;
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
    if ok && call::<i32>(c, F_TkCheckSoftWareReset, &[]) != 0 {
        call::<()>(c, F_AtelResetForSoftReset, &[]);
    }
}

pub fn atel_exec_vibrate(c: &mut Ctx, a: i32) {
    with_stack(c, 8, |c, w| {
        if (a & 1) != 0 {
            call::<()>(c, F_Vibrate_UpdateVolume, &[]);
        }
        call::<()>(c, F_TkGetVibrateVolume, &[w.into(), (w + 4).into()]);
        let left = c.int(w).wrapping_mul(2);
        call::<()>(c, F_Pad_SetActuatorFF, &[0i32.into(), 0i32.into(), left.into()]);
        let right = c.int(w + 4).wrapping_mul(2);
        call::<()>(c, F_Pad_SetActuatorFE, &[0i32.into(), 0i32.into(), right.into()]);
    });
}

pub fn atel_event_frame(c: &mut Ctx) {
    call::<()>(c, F_AtelApplyPendingPage, &[]);
    call::<()>(c, F_AtelExec, &[]);
    call::<()>(c, F_AtelUpdateBattleStatus, &[]);
    call::<()>(c, F_Atel_StepSprites, &[]);
    call::<()>(c, F_Atel_StepSprites, &[]);
    atel_event_frame_hook_stub(c);
    atel_exec_vibrate(c, 1);
    atel_check_pause(c);
    atel_exec_soft_ware_reset(c);
    if call::<i32>(c, F_TkGetSoundSyncVFlag3, &[]) != 0 {
        call::<()>(c, F_AtelExecSound, &[]);
        call::<()>(c, F_AtelExecEventSound, &[]);
        call::<()>(c, F_TkClearSoundSyncVFlag3, &[]);
    }
}

pub fn atel_exec_menu_ctrl(c: &mut Ctx) {
    call::<()>(c, F_AtelMenuExec, &[]);
    if call::<i32>(c, F_AtelCheckCallbackQue, &[0i32.into()]) != 0 {
        call::<i32>(c, F_AtelExecCallbackQue, &[0i32.into()]);
    }
}

pub fn func_0014e6f8(_c: &mut Ctx) {}

pub fn atel_draw_no_trans(c: &mut Ctx) {
    call::<()>(c, F_AtelUpdateWaterStatus, &[]);
    call::<()>(c, F_AtelExecDrawShape, &[]);
}

pub fn atel_draw_semi_trans(c: &mut Ctx) {
    let gs = call::<u32>(c, F_AtelGetCtrlWork, &[0i32.into()]);
    if (c.word(gs + ctrl::FLAGS) & 1) == 0 {
        return;
    }
    if call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 {
        return;
    }
    let flags = c.word(gs + ctrl::FLAGS);
    let mut on = false;
    if (flags & 0x20000000) != 0 {
        on = true;
    }
    if (flags & 0x10000000) != 0 {
        on = false;
    }
    if (flags & 0x40000000) != 0 {
        on = true;
    }
    let save_menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    if ((c.int(save_menu + menu::OPTIONS_FLAGS) >> 6) & 1) == 0 {
        on = false;
    }
    if (c.word(gs + ctrl::FLAGS) & 0x8000000) != 0 {
        on = true;
    }
    if c.word(gs + ctrl::ACTIVE_FRAMES) < 3 {
        on = false;
    }
    call::<()>(c, F_Yn_GuideMapProcEx, &[i32::from(on).into()]);
}

pub fn atel_event_remove(c: &mut Ctx) {
    if call::<i32>(c, F_AtelGetCtrlWorkStatus, &[0i32.into()]) != 0 {
        call::<()>(c, F_AtelClearShape, &[]);
        atel_clear_pause_flag(c);
        call::<()>(c, F_op_event_effect_free, &[]);
        call::<()>(c, F_SndSepLock, &[1i32.into()]);
        call::<()>(c, F_SndStopStream, &[]);
        call::<i32>(c, F_TkSyncV, &[0i32.into()]);
        call::<()>(c, F_TkSndUpdate, &[]);
        call::<i32>(c, F_TkSyncV, &[0i32.into()]);
        call::<()>(c, F_TkSndUpdate, &[]);
        call::<i32>(c, F_MsBattleExeClear, &[]);
        call::<()>(c, F_AtelAllClearBindMask, &[]);
        call::<()>(c, F_AtelSetForceBattleMapId, &[(-1i32).into()]);
        call::<()>(c, F_AtelRegistAlbhedDic, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_AtelSetEncountBattleEndStatus, &[0i32.into(), 0i32.into(), 0i32.into()]);
        call::<()>(c, F_AtelInitBattleEndStatus, &[]);
        call::<()>(
            c,
            F_AtelSetMCFPInWater,
            &[(-1i32).into(), (-1i32).into(), (-1i32).into(), (-1i32).into()],
        );
        call::<()>(c, F_Yn_GuideMapSetDispProg, &[0i32.into()]);
        call::<()>(c, F_TkStopVibrateAll, &[]);
        call::<()>(c, F_AtelSetVibrateStreamExt, &[0u32.into()]);
        call::<()>(c, F_AtelSetMenuExecStatus, &[0i32.into()]);
        call::<()>(c, F_SndMusicStop, &[0x8au32.into()]);
        call::<()>(c, F_SndMusicClear, &[0x8au32.into()]);
        call::<()>(c, F_AtelRegistExpandFTCAdrs, &[0u32.into()]);
        call::<()>(c, F_AtelClearForcePlaceId, &[]);
        atel_clear_battle_end_flags(c);
        call::<i32>(c, F_MsEventEffectFree, &[]);
        call::<()>(c, F_AtelInitMotionRequest, &[]);
        call::<()>(c, F_SndEventClearPcToActorFoot, &[]);
        call::<()>(c, F_AtelActorRemove, &[]);
        call::<()>(c, F_MsBattleDisposeAtEvent, &[]);
        call::<()>(c, F_AtelClearSnd3dWorkAll, &[]);
        call::<()>(c, F_AtelSetSnd3dVolumeTotalRatio, &[0.0f32.into()]);
        call::<()>(c, F_AtelSetSnd3dVolumeDiffRatio, &[0.0f32.into()]);
        call::<()>(c, F_SndRemoveFootSepWork, &[]);
        call::<()>(c, F_SndClearFootStatus, &[]);
        call::<()>(c, F_AtelEventRemoveSep, &[1i32.into()]);
        call::<()>(c, F_AtelClearCtrlSepHeader, &[0i32.into()]);
        call::<()>(c, F_func_002D7C28, &[(-2i32).into()]);
        call::<()>(c, F_AtelClearCtrlWorkActive, &[0i32.into()]);
    }
    call::<()>(c, F_AtelEventRemoveGuideMap, &[]);
    atel_free_actor_buffer(c, 0);
    atel_free_bin_hdr_buffer(c, 0);
    call::<()>(c, F_TkSndSetStandbyVoice, &[0i32.into()]);
    atel_event_free_movie(c);
    yi_reset_thunk(c);
    call::<()>(c, F_AtelCharDispose, &[]);
}

pub fn atel_clear_menu_otakara_flag(c: &mut Ctx) {
    c.set_u8(g_AtelMenuOtakaraFlag, 0);
}

pub fn atel_set_menu_otakara_flag(c: &mut Ctx) {
    c.set_u8(g_AtelMenuOtakaraFlag, 1);
}

pub fn atel_check_menu_otakara_flag(c: &mut Ctx) -> i8 {
    c.i8(g_AtelMenuOtakaraFlag)
}

pub fn tk_cd_size_kb_cached(c: &mut Ctx) -> i32 {
    if c.int(g_TkCdSizeKBCached) < 0 {
        let size = call::<i32>(c, F_TkCdSize, &[0x2ai32.into(), 0i32.into()]);
        let v = size.wrapping_add(0x3ff).wrapping_div(1024).wrapping_add(0x1f);
        c.set_int(g_TkCdSizeKBCached, v);
    }
    c.int(g_TkCdSizeKBCached)
}

pub fn atel_get_summon_name_for_final_battle_selector(c: &mut Ctx, id: i32) -> u32 {
    if id >= 15 {
        call::<u32>(c, F_TkMn2GetCommandName, &[0x30ffi32.into()])
    } else {
        let mut s = call::<u32>(c, F_MsGetSaveChrName, &[id.into()]);
        if call::<i32>(c, F_TkGetSaveConfigEnglish, &[]) == 0 {
            call::<()>(c, F_Atel_NameFromLang1, &[s.into(), g_AtelSummonNameBuf.into()]);
            s = g_AtelSummonNameBuf;
        }
        s
    }
}

pub fn atel_check_capt_monster(c: &mut Ctx, mode: i32, group: i32, minimum: i32, unused: i32) -> i32 {
    let _ = unused;
    let mut result = 0;
    let total = call::<i32>(c, F_NkzGetMonsterListNum, &[]);
    match mode {
        2 => {
            for i in 0..total {
                if call::<i32>(c, F_MsGetMonsterCapture, &[i.into()]) >= minimum {
                    result += 1;
                }
            }
        }
        1 => {
            for i in 0..total {
                let field = g_AtelMonsterCaptureGroups
                    .wrapping_add((i as u32).wrapping_mul(capture::SIZE))
                    .wrapping_add(capture::GROUP1);
                let value = i32::from(c.u16(field));
                if value == group && call::<i32>(c, F_MsGetMonsterCapture, &[i.into()]) >= minimum {
                    result += 1;
                }
            }
        }
        0 => {
            for i in 0..total {
                let field = g_AtelMonsterCaptureGroups
                    .wrapping_add((i as u32).wrapping_mul(capture::SIZE))
                    .wrapping_add(capture::GROUP0);
                let value = i32::from(c.u16(field));
                if value == group && call::<i32>(c, F_MsGetMonsterCapture, &[i.into()]) >= minimum {
                    result += 1;
                }
            }
        }
        _ => {}
    }
    result
}

pub fn ms_set_save_command_with_prefix(c: &mut Ctx, a: i32, b: i32, on: i32) -> i32 {
    call::<i32>(
        c,
        F_MsSetSaveCommand,
        &[a.into(), ((b & 0xfff) | 0x3000).into(), on.into()],
    )
}

pub fn atel_get_item_map_x(c: &mut Ctx) -> u16 {
    let s = save_event(c);
    c.u16(s + save::ITEM_MAP_X)
}

pub fn atel_get_item_map_y(c: &mut Ctx) -> u16 {
    let s = save_event(c);
    c.u16(s + save::ITEM_MAP_Y)
}

game! {
    F_AtelRegistMusicNumber => atel_regist_music_number(i32);
    F_AtelGetMusicNumber => atel_get_music_number() -> i32;
    F_AtelSetVagStreamVolume => atel_set_vag_stream_volume(i32);
    F_AtelSetVoicePan => atel_set_voice_pan(i32);
    F_AtelGetVagStreamVolume => atel_get_vag_stream_volume() -> u8;
    F_AtelGetVoicePan => atel_get_voice_pan() -> u8;
    F_AtelSetEventMode => atel_set_event_mode(i32);
    F_AtelGetEventMode => atel_get_event_mode() -> i32;
    F_AtelEventSetUpHookStub => atel_event_set_up_hook_stub();
    F_yiReset_thunk => yi_reset_thunk();
    F_AtelFreeActorBuffer => atel_free_actor_buffer(i32);
    F_AtelAllocActorBuffer => atel_alloc_actor_buffer(i32, i32) -> u32;
    F_AtelFreeBinHdrBuffer => atel_free_bin_hdr_buffer(i32);
    F_AtelSetBinHdrBuffer => atel_set_bin_hdr_buffer(i32, u32);
    F_AtelSetMovieState => atel_set_movie_state(i32);
    F_AtelSetMovieId => atel_set_movie_id(i32);
    F_AtelSetMovieFlags => atel_set_movie_flags(i32);
    F_AtelGetMovieState => atel_get_movie_state() -> i32;
    F_AtelGetSaveMovieId => atel_get_save_movie_id() -> i32;
    F_AtelGetSaveMovieFlags => atel_get_save_movie_flags() -> i32;
    F_AtelClearBattleEndFlags => atel_clear_battle_end_flags();
    F_AtelSetDispatchBattleEndSignals => atel_set_dispatch_battle_end_signals(i32);
    F_AtelGetBattleEndTagAlways => atel_get_battle_end_tag_always() -> u16;
    F_AtelSetBattleEnd => atel_set_battle_end(i32);
    F_AtelGetBattleEnd => atel_get_battle_end() -> i32;
    F_Atel_InitMovieState => atel_init_movie_state();
    F_AtelMovieReleaseBuffers => atel_movie_release_buffers(i32);
    F_AtelEvent_FreeMovie => atel_event_free_movie();
    F_AtelMovieStartPlay => atel_movie_start_play() -> i32;
    F_AtelMoviePrepareBuffers => atel_movie_prepare_buffers();
    F_AtelSetOnMemoryMovieFileWait => atel_set_on_memory_movie_file_wait(i32, i32);
    F_AtelMovieReload => atel_movie_reload();
    F_AtelMovieStopKeepBuffers => atel_movie_stop_keep_buffers();
    F_Atel_SetMovieTexture => atel_set_movie_texture(i32, i32);
    F_AtelReleaseMovie => atel_release_movie();
    F_func_0014E180 => func_0014e180();
    F_func_0014E188 => func_0014e188();
    F_func_0014E190 => func_0014e190();
    F_func_0014E198 => func_0014e198();
    F_func_0014E1A0 => func_0014e1a0();
    F_Atel_EventFrameHookStub => atel_event_frame_hook_stub();
    F_AtelClearPauseFlag => atel_clear_pause_flag();
    F_AtelSetPauseFlag => atel_set_pause_flag();
    F_Atel_CheckPause => atel_check_pause();
    F_AtelExecSoftWareReset => atel_exec_soft_ware_reset();
    F_AtelExecVibrate => atel_exec_vibrate(i32);
    F_Atel_EventFrame => atel_event_frame();
    F_AtelExecMenuCtrl => atel_exec_menu_ctrl();
    F_func_0014E6F8 => func_0014e6f8();
    F_AtelDrawNoTrans => atel_draw_no_trans();
    F_AtelDrawSemiTrans => atel_draw_semi_trans();
    F_AtelEventRemove => atel_event_remove();
    F_AtelClearMenuOtakaraFlag => atel_clear_menu_otakara_flag();
    F_AtelSetMenuOtakaraFlag => atel_set_menu_otakara_flag();
    F_AtelCheckMenuOtakaraFlag => atel_check_menu_otakara_flag() -> i8;
    F_TkCdSizeKBCached => tk_cd_size_kb_cached() -> i32;
    F_AtelGetSummonNameforFinalBattleSelector => atel_get_summon_name_for_final_battle_selector(i32) -> u32;
    F_AtelCheckCaptMonster => atel_check_capt_monster(i32, i32, i32, i32) -> i32;
    F_MsSetSaveCommandWithPrefix => ms_set_save_command_with_prefix(i32, i32, i32) -> i32;
    F_AtelGetItemMapX => atel_get_item_map_x() -> u16;
    F_AtelGetItemMapY => atel_get_item_map_y() -> u16;
}
