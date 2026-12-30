//! Battle end of the ATEL script engine: restores the actors, music, map, screen and battle-end callbacks after a battle, and resets the game on soft reset or game over.
use crate::prelude::*;

mod actor {
    pub const ID: u32 = 0x2e;
    pub const EVENT_LINK_FLAGS: u32 = 0x33;
    pub const FLAGS34: u32 = 0x34;
    pub const FLAGS38: u32 = 0x38;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const CHARACTER: u32 = 0x9c;
    pub const SAVED_HIDE_EVENT: u32 = 0xa0;
    pub const SAVED_CHARACTER: u32 = 0xa4;
    pub const BINDING_ID: u32 = 0xa8;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const SAVED_FIELD_MODE: u32 = 0xac;
    pub const SOUND_ID: u32 = 0xaf;
    pub const SAVED_GRAVITY_MODE: u32 = 0xb0;
    pub const PARTS: u32 = 0xaf4;
    pub const ELEMENT_IDS: u32 = 0xafc;
    pub const MODEL_IDS: u32 = 0xb04;
    pub const CLIP_FLAGS: u32 = 0xb08;
    pub const RECOVERY_FLAGS: u32 = 0xb10;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
    pub const PARTICLES: u32 = 0xb18;
}

mod particle {
    pub const ID_AND_FLAGS: u32 = 0x0;
    pub const TARGET: u32 = 0x2;
    pub const POS_X: u32 = 0x4;
    pub const SIZE: u32 = 0x10;
}

mod state {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const MOVE_YAW: u32 = 0x20;
    pub const YAW: u32 = 0x34;
}

mod ctrl {
    pub const FLAGS: u32 = 0x0;
    pub const SCRIPT: u32 = 0x48;
    pub const B1EA: u32 = 0x1ea;
    pub const SEP_HEADER: u32 = 0x204;
    pub const F210: u32 = 0x210;
    pub const MOTION_CURRENT: u32 = 0x218;
    pub const MOTION_PREVIOUS: u32 = 0x228;
}

mod save {
    pub const XD0: u32 = 0xd0;
    pub const BATTLE_END: u32 = 0xe4;
    pub const EVENT_VARS: u32 = 0x1ec;
}

mod script_blob {
    pub const BATTLE_END_SIGNALS_OFFSET: u32 = 0x24;
}

mod battle_end {
    pub const COUNT: u32 = 0x0;
    pub const SIGNALS: u32 = 0x4;
    pub const SIGNAL_SIZE: u32 = 0x10;
    pub const BATTLE_KEY: u32 = 0x0;
    pub const RECEIVER: u32 = 0x4;
    pub const ENTRY: u32 = 0x6;
}

mod sysvt {
    pub const F8: u32 = 0x8;
}

const ATEL_END_MODE_MASK: i32 = 0xFF;
const ATEL_END_NO_FANFARE: i32 = 0x100;
const ATEL_END_NO_GAME_OVER: i32 = 0x200;
const ATEL_END_NO_WINDOW_FADE: i32 = 0x10000;
const ATEL_END_DEFAULT: i32 = 0x10001;
const ATEL_SAVE_VAR_BYTES: u32 = 0x1000;
const ATEL_PARTICLE_SLOTS: u32 = 4;
const PARTICLE_POS_FLAG: u16 = 0x8000;
const ATEL_BIND_CHARACTER: u8 = 1;
const ATEL_BIND_GROUP: u8 = 4;
const ATEL_BIND_DOBJ: u8 = 5;
const ATEL_SAVED_MGRP_0: u32 = 1;
const ATEL_SAVED_MGRP_2: u32 = 2;
const ATEL_LINK_RESTORE_HIDE: u8 = 0x40;
const ATEL_LINK_RELOAD_CHARACTER: u8 = 0x04;
const ATEL_RELEASE_CHARACTER: u8 = 0x01;
const ATEL_RELEASE_MOTION_GROUPS: u8 = 0x02;
const ATEL_RELEASE_ATTACHMENT_0: u8 = 0x10;
const ATEL_RELEASE_ATTACHMENT_1: u8 = 0x20;
const ATEL_MOVIE_RELEASE: i32 = 6;

/// Bits of flags34.b.savedMotionGroups: bits 29-30 of the word.
fn saved_motion_groups(c: &Ctx, a: u32) -> u32 {
    (c.word(a + actor::FLAGS34) >> 29) & 3
}

/// flags34.b.savedMotionGroups |= flag
fn or_saved_motion_group(c: &mut Ctx, a: u32, flag: u32) {
    let w = c.word(a + actor::FLAGS34);
    c.set_word(a + actor::FLAGS34, w | (flag << 29));
}

/// flags34.b.savedMotionGroups = 0
fn clear_saved_motion_groups(c: &mut Ctx, a: u32) {
    let w = c.word(a + actor::FLAGS34);
    c.set_word(a + actor::FLAGS34, w & !(3u32 << 29));
}

fn basic_work(c: &mut Ctx, i: i32) -> u32 {
    call::<u32>(c, F_AtelGetBasicWork, &[i.into()])
}

fn cur_ctrl(c: &Ctx) -> u32 {
    c.word(g_AtelCurCtrlWork)
}

fn ctrl_total(c: &mut Ctx) -> i32 {
    let cw = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[cw.into()])
}

fn music_number(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetMusicNumber, &[])
}

fn now_playing(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_SndGetNowPlayMusic, &[])
}

fn regist_callback(c: &mut Ctx, step: u32, name: u32) {
    call::<()>(c, F_AtelRegistCallbackQue2, &[0i32.into(), step.into(), name.into()]);
}

fn copy_bytes(c: &mut Ctx, src: u32, dst: u32, n: u32) {
    for i in 0..n {
        let b = c.u8(src + i);
        c.set_u8(dst + i, b);
    }
}

/// Disposes the character of attachment `j` of actor `w`, and its model when `dispose` is set.
fn dispose_part(c: &mut Ctx, w: u32, j: u32, dispose: i32) {
    let part = c.word(w + actor::PARTS + 4 * j);
    if part != 0 {
        call::<()>(c, F_TkCh_Dispose, &[part.into()]);
        if dispose != 0 {
            let m = c.u16(w + actor::MODEL_IDS + 2 * j) as i32;
            call::<i32>(c, F_ChN_DataDispose, &[m.into(), 0i32.into()]);
        }
        c.set_word(w + actor::PARTS + 4 * j, 0);
    }
}

pub fn atel_init_battle_end_status(c: &mut Ctx) {
    c.set_int(g_AtelBattleEndStatus, ATEL_END_DEFAULT);
}

pub fn atel_init_total(c: &mut Ctx) {
    call::<()>(c, F_TkInitMessageSpeed, &[]);
    if c.i8(g_FFXPcFlag) != 0 {
        with_stack(c, 0x400, |c, buf| {
            with_stack(c, 5, |c, s1| {
                with_stack(c, 5, |c, s2| {
                    copy_bytes(c, g_AtelInitNameFromLang1Src, s1, 5);
                    copy_bytes(c, g_AtelInitNameToLang1Src, s2, 5);
                    call::<()>(c, F_Atel_NameFromLang1, &[s1.into(), buf.into()]);
                    call::<()>(c, F_Atel_NameToLang1, &[s2.into(), buf.into()]);
                });
            });
        });
    }
    call::<()>(c, F_TkMenuClearLoadFilePosAll, &[]);
    call::<()>(c, F_AtelSetShopRatio, &[100i32.into()]);
    call::<()>(c, F_AtelSetMCFPInWater, &[(-1i32).into(), (-1i32).into(), (-1i32).into(), (-1i32).into()]);
    call::<()>(c, F_AtelClearPauseFlag, &[]);
    call::<()>(c, F_AtelSetEventMode, &[0xFFi32.into()]);
    call::<()>(c, F_AtelSetMenuExecStatus, &[0i32.into()]);
    call::<()>(c, F_AtelClearCallbackQueAll, &[]);
    call::<()>(c, F_AtelClearBasicWorkCache, &[]);
    call::<()>(c, F_AtelClearShape_thunk, &[]);
    call::<()>(c, F_AtelClearPreBgPage, &[]);
    call::<()>(c, F_AtelClearMenuOtakaraFlag, &[]);
    call::<()>(c, F_AtelRegistAlbhedDic, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_AtelSetForceBattleMapId, &[(-1i32).into()]);
    call::<()>(c, F_AtelAllClearBindMask, &[]);
    call::<()>(c, F_AtelClearSepQueue, &[]);
    call::<()>(c, F_AtelSetHalfTurnAngle, &[179.0f32.into()]);
    call::<()>(c, F_Vibrate_ResetAll, &[]);
    call::<()>(c, F_AtelRegistExpandFTCAdrs, &[0i32.into()]);
    call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
    call::<()>(c, F_Atel_InitMovieState, &[]);
    call::<()>(c, F_AtelInitTotalMenuHookStub, &[]);
    call::<()>(c, F_AtelSetOverlayStatus, &[0u8.into()]);
    c.set_int(g_AtelErrorCount, 0);
    c.set_word(g_AtelPlayTimeFrames, 0);
    call::<()>(c, F_TkSetThreadFunc, &[2i32.into(), F_Atel_PlayTimeUpdate.into()]);
    c.set_int(g_AtelBattleEndStatus, ATEL_END_DEFAULT);
    call::<()>(c, F_AtelSetEffectState, &[0i32.into()]);
    call::<()>(c, F_AtelRegistEventHooks, &[0u32.into(), 0u32.into()]);
    for i in 0..16i32 {
        call::<()>(c, F_AtelSetNativeTable, &[i.into(), 0u32.into()]);
    }
    call::<()>(c, F_AtelSetNativeTable, &[1i32.into(), g_AtelNativeTableId1.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[0i32.into(), g_AtelNativeTableId0.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[12i32.into(), g_AtelNativeTableId12.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[6i32.into(), g_AtelNativeTableId6.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[9i32.into(), g_AtelNativeTableId9.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[5i32.into(), g_AtelNativeTableId5.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[4i32.into(), g_AtelNativeTableId4.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[11i32.into(), g_AtelNativeTableId11.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[7i32.into(), g_AtelNativeTableId7.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[8i32.into(), g_AtelNativeTableId8.into()]);
    call::<()>(c, F_AtelSetNativeTable, &[13i32.into(), g_AtelNativeDebugOpTable.into()]);
    for i in 0..7i32 {
        call::<()>(c, F_AtelRemoveCtrlWork, &[i.into()]);
        call::<u32>(c, F_AtelChangeCurrentCtrl, &[i.into()]);
    }
    call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    call::<()>(c, F_AtelSetGameSpeed, &[1.0f32.into()]);
    call::<()>(c, F_AtelInitActorBuffer, &[]);
    call::<()>(c, F_AtelInitCalcSound, &[]);
    call::<i32>(c, F_Atel_ParseHex, &[g_AtelHexZeroString.into()]);
}

pub fn atel_init_save_work(c: &mut Ctx) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let mut p = r + save::EVENT_VARS + ATEL_SAVE_VAR_BYTES - 1;
    for _ in 0..ATEL_SAVE_VAR_BYTES {
        c.set_u8(p, 0);
        p = p.wrapping_sub(1);
    }
    call::<()>(c, F_AtelClearSepLoadCount, &[]);
    call::<()>(c, F_AtelClearSepGroupMask, &[]);
    call::<u32>(c, F_AbmapGetBuildDateStr, &[]);
}

pub fn atel_get_elem_id(c: &mut Ctx, a: i32, b: i32) -> i32 {
    if b == 1 {
        call::<i32>(c, F_MsGetSaveChrArmorModel, &[a.into()])
    } else {
        call::<i32>(c, F_MsGetSaveChrWeaponModel, &[a.into()])
    }
}

pub fn atel_dispose_fp_for_battle(c: &mut Ctx, a: u32) {
    for i in 0..ATEL_PARTICLE_SLOTS {
        let p = a + actor::PARTICLES + i * particle::SIZE;
        let v = (c.u16(p + particle::ID_AND_FLAGS) & !PARTICLE_POS_FLAG) as i32;
        if v != 0 {
            call::<()>(c, F_pppFpResetStick, &[v.into()]);
        }
    }
}

pub fn atel_recover_fp_from_battle(c: &mut Ctx, a: u32) {
    with_stack(c, 16, |c, vec| {
        for i in 0..ATEL_PARTICLE_SLOTS {
            let p = a + actor::PARTICLES + i * particle::SIZE;
            let v = (c.u16(p + particle::ID_AND_FLAGS) & !PARTICLE_POS_FLAG) as i32;
            if v != 0 {
                let target = c.u16(p + particle::TARGET) as i32;
                match c.u8(a + actor::BINDING_TYPE) {
                    ATEL_BIND_CHARACTER => {
                        let ch = c.word(a + actor::CHARACTER);
                        if ch != 0 {
                            call::<()>(c, F_pppFpSetStickChr, &[v.into(), ch.into(), target.into()]);
                        }
                    }
                    ATEL_BIND_DOBJ => {
                        call::<()>(c, F_pppFpSetStickMapDObj, &[v.into(), target.into()]);
                    }
                    ATEL_BIND_GROUP => {
                        call::<()>(c, F_pppFpSetStickMap, &[v.into(), target.into()]);
                    }
                    _ => return,
                }
                if (c.u16(p + particle::ID_AND_FLAGS) & PARTICLE_POS_FLAG) != 0 {
                    let x = c.float(p + particle::POS_X);
                    let y = c.float(p + particle::POS_X + 4);
                    let z = c.float(p + particle::POS_X + 8);
                    c.set_float(vec, x);
                    c.set_float(vec + 4, y);
                    c.set_float(vec + 8, z);
                    c.set_float(vec + 12, 1.0);
                    call::<()>(c, F_pppFpSetStickPos, &[v.into(), vec.into()]);
                }
            }
        }
    });
}

pub fn atel_read_saved_system_motion_groups(c: &mut Ctx, a: u32) {
    if (saved_motion_groups(c, a) & ATEL_SAVED_MGRP_2) != 0 {
        let id = c.u16(a + actor::BINDING_ID) as i32;
        call::<()>(c, F_ChN_ReadSystemMGRP, &[id.into(), 2i32.into()]);
    }
    if (saved_motion_groups(c, a) & ATEL_SAVED_MGRP_0) != 0 {
        let id = c.u16(a + actor::BINDING_ID) as i32;
        call::<()>(c, F_ChN_ReadSystemMGRP, &[id.into(), 0i32.into()]);
    }
}

pub fn atel_set_elems_hide_event_shadow_off(c: &mut Ctx, a: u32, v: i32) {
    for i in 0..2u32 {
        if ((c.u16(a + actor::ATTACHMENT_MASK) >> i) & 1) != 0 {
            if c.u16(a + actor::MODEL_IDS + 2 * i) != 0xFF {
                let part = c.word(a + actor::PARTS + 4 * i);
                if part != 0 {
                    call::<i32>(c, F_Ch_SetHideEvent, &[part.into(), v.into()]);
                    let part = c.word(a + actor::PARTS + 4 * i);
                    call::<i32>(c, F_Ch_SetShadowMode, &[part.into(), 0i32.into()]);
                }
            }
        }
    }
}

pub fn atel_restore_actor_model(c: &mut Ctx, actor: u32, arg1: i32, arg2: i32) {
    if c.word(actor + actor::CHARACTER) != 0 {
        atel_read_saved_system_motion_groups(c, actor);
        let ch = c.word(actor + actor::CHARACTER);
        let saved = c.word(actor + actor::SAVED_CHARACTER);
        call::<()>(c, F_Ch_WorkRestore, &[ch.into(), saved.into()]);
        let flags = c.u8(actor + actor::EVENT_LINK_FLAGS);
        if c.word(actor + actor::CHARACTER) != 0 && (flags & ATEL_LINK_RESTORE_HIDE) != 0 {
            let ch = c.word(actor + actor::CHARACTER);
            call::<i32>(c, F_Ch_SetHideEvent, &[ch.into(), 1i32.into()]);
            atel_set_elems_hide_event_shadow_off(c, actor, 1);
            let ch = c.word(actor + actor::CHARACTER);
            call::<i32>(c, F_Ch_SetShadowMode, &[ch.into(), 0i32.into()]);
        }
        let flags = c.u8(actor + actor::EVENT_LINK_FLAGS);
        c.set_u8(actor + actor::EVENT_LINK_FLAGS, flags & !ATEL_LINK_RESTORE_HIDE);
        if c.word(actor + actor::CHARACTER) != 0 && (c.int(actor + actor::FLAGS38) & 0x1000) != 0 {
            let id = c.u16(actor + actor::ID) as i32;
            call::<i32>(c, F_printf, &[g_AtelForceDisableHideFmt.into(), id.into()]);
            let ch = c.word(actor + actor::CHARACTER);
            call::<i32>(c, F_Ch_SetHideEvent, &[ch.into(), 0i32.into()]);
            atel_set_elems_hide_event_shadow_off(c, actor, 0);
        }
        let f38 = c.int(actor + actor::FLAGS38);
        c.set_int(actor + actor::FLAGS38, f38 & !0x1000);
        if arg2 != 0 {
            let chr_for_mask = c.word(actor + actor::CHARACTER);
            let slot = c.word(actor + actor::BOUND_PC_ID) as i32;
            if chr_for_mask != 0 && slot < 8 {
                let mask = c.int(g_AtelPartyMask);
                if ((mask >> ((slot as u32) & 31)) & 1) != 0 {
                    call::<i32>(c, F_Ch_SetHideEvent, &[chr_for_mask.into(), 0i32.into()]);
                    atel_set_elems_hide_event_shadow_off(c, actor, 0);
                } else {
                    call::<i32>(c, F_Ch_SetHideEvent, &[chr_for_mask.into(), 1i32.into()]);
                    atel_set_elems_hide_event_shadow_off(c, actor, 1);
                }
            }
        }
        if arg1 == 0 {
            let ch = c.word(actor + actor::CHARACTER);
            call::<()>(c, F_Ch_ResetMotion, &[ch.into()]);
        }
    }
}

pub fn atel_set_run_in_battle(c: &mut Ctx) {
    if call::<i32>(c, F_AtelGetCtrlWorkStatus, &[0i32.into()]) != 0 {
        let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
        let n = ctrl_total(c);
        for i in 0..n {
            let a = basic_work(c, i);
            let w = c.word(a + actor::FLAGS34);
            c.set_word(a + actor::FLAGS34, w | 4);
        }
        call::<()>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    }
}

pub fn atel_battle_music_step(c: &mut Ctx, st: u32) -> i32 {
    let mut ret = 0;
    let mut s = c.int(st);
    loop {
        match s {
            0 => {
                c.set_int(st, 1);
            }
            1 => {
                let cd = call::<u32>(c, F_GetCD, &[]);
                if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) != 0 {
                    break;
                }
                let f8 = c.word(cd + sysvt::F8);
                if call::<i32>(c, f8, &[1i32.into()]) != 0 {
                    break;
                }
                c.set_int(st, 2);
            }
            2 => {
                let cur = cur_ctrl(c);
                let script = c.word(cur + ctrl::SCRIPT);
                call::<()>(c, F_AtelLoadEventSepsAllGroups, &[script.into(), 0i32.into()]);
                c.set_int(st, 3);
            }
            3 => {
                call::<()>(c, F_Atel_TranslateBGSeps, &[0xFi32.into(), 0x3Fi32.into(), 1i32.into()]);
                if c.u8(g_AtelBattleMusicSetUpFlag) == 0 {
                    ret = 1;
                } else {
                    c.set_int(st, 4);
                }
            }
            4 => {
                if now_playing(c) != 0x8A {
                    call::<()>(c, F_SndMusicStop, &[0x8Au32.into()]);
                    call::<()>(c, F_SndMusicClear, &[0x8Au32.into()]);
                }
                if music_number(c) >= 0 && (c.int(g_AtelBattleEndStatus) & 0x400) == 0 && music_number(c) != 0x10 {
                    call::<()>(c, F_SndMusicReplayPointSet, &[]);
                    let m = music_number(c);
                    call::<()>(c, F_SndMusicStop, &[m.into()]);
                    let m = music_number(c);
                    call::<()>(c, F_SndMusicClear, &[m.into()]);
                }
                c.set_int(st, 5);
            }
            5 => {
                let cd = call::<u32>(c, F_GetCD, &[]);
                if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) != 0 {
                    break;
                }
                let f8 = c.word(cd + sysvt::F8);
                if call::<i32>(c, f8, &[1i32.into()]) != 0 {
                    break;
                }
                s = 6;
                continue;
            }
            6 => {
                let a = call::<u32>(c, F_TkGetBattleMusicBuffer, &[]);
                let b = call::<i32>(c, F_TkGetBattleMusicSize, &[]);
                call::<()>(c, F_SndMusicStandby, &[a.into(), b.into()]);
                c.set_int(st, 7);
            }
            7 => {
                if call::<i32>(c, F_SndSyncMusicStandby, &[0i32.into()]) == 0 {
                    c.set_int(st, 8);
                }
            }
            8 => {
                if now_playing(c) == 0x10 {
                    call::<()>(c, F_SndMusicStop, &[0x10u32.into()]);
                    call::<()>(c, F_SndMusicReplayPointClear, &[0x10u32.into()]);
                }
                call::<()>(c, F_SndMusicStart, &[0x10u32.into()]);
                c.set_int(st, 9);
            }
            9 => {
                ret = 1;
            }
            _ => {}
        }
        break;
    }
    ret
}

pub fn atel_event_set_up_for_battle_music(c: &mut Ctx) {
    let flag = if (c.int(g_AtelBattleEndStatus) & 0x400) == 0 { 1 } else { 0 };
    c.set_u8(g_AtelBattleMusicSetUpFlag, flag);
    regist_callback(c, F_Atel_BattleMusicStep, g_AtelBattleMusicQueName);
}

pub fn atel_event_set_up_for_battle(c: &mut Ctx, _unused: i32) {
    call::<()>(c, F_TkSndSetStandbyVoice, &[0i32.into()]);
    if call::<i32>(c, F_MsBattleIsStartedByScript, &[]) as u8 == 0 {
        let p = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let st = c.int(g_AtelBattleEndStatus) & !ATEL_END_NO_WINDOW_FADE;
        c.set_int(g_AtelBattleEndStatus, st);
        let be = c.int(p + save::BATTLE_END);
        let st = c.int(g_AtelBattleEndStatus);
        c.set_int(g_AtelBattleEndStatus, st | be);
    }
    atel_event_set_up_for_battle_music(c);
    call::<()>(c, F_TkSetVibrateMaskBit, &[1i32.into(), 0i32.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[2i32.into(), 0i32.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[3i32.into(), 0i32.into()]);
    call::<()>(c, F_SndPushFootStatus, &[]);
    call::<()>(c, F_SndClearFootStatus, &[]);
    call::<()>(c, F_AtelSetOverlayStatus, &[0u8.into()]);
    call::<()>(c, F_yiPushRenderState, &[]);
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let n = ctrl_total(c);
    for i in 0..n {
        let a = basic_work(c, i);
        let w = c.word(a + actor::FLAGS34);
        c.set_word(a + actor::FLAGS34, w & !4);
        if c.word(a + actor::CHARACTER) != 0 {
            let ch = c.word(a + actor::CHARACTER);
            let fm = call::<i32>(c, F_Ch_GetFieldMode, &[ch.into()]) as i8;
            c.set_u8(a + actor::SAVED_FIELD_MODE, fm as u8);
            let ch = c.word(a + actor::CHARACTER);
            let gm = call::<i32>(c, F_Ch_GetGravMode, &[ch.into()]) as i8;
            c.set_u8(a + actor::SAVED_GRAVITY_MODE, gm as u8);
            let ch = c.word(a + actor::CHARACTER);
            let sw = call::<u32>(c, F_Ch_WorkSwap, &[ch.into()]);
            c.set_word(a + actor::SAVED_CHARACTER, sw);
            if (c.int(a + actor::FLAGS38) & 8) != 0 {
                let el = c.u8(a + actor::EVENT_LINK_FLAGS);
                c.set_u8(a + actor::EVENT_LINK_FLAGS, el | 0x80);
            }
        }
    }
    for i in 0..n {
        let a = basic_work(c, i);
        if c.word(a + actor::CHARACTER) != 0 && c.u16(a + actor::BINDING_ID) == 0x5001 {
            for j in 0..ATEL_PARTICLE_SLOTS {
                let ep = a + actor::PARTICLES + j * particle::SIZE;
                let id = (c.u16(ep + particle::ID_AND_FLAGS) & !PARTICLE_POS_FLAG) as u32;
                if id != 0 {
                    call::<()>(c, F_pppFpIDdispOff, &[id.into()]);
                }
            }
        }
    }
    let cur = c.word(g_AtelCurCtrlWork);
    let f = c.word(cur + ctrl::FLAGS);
    c.set_word(cur + ctrl::FLAGS, f | 0x80000000);
    call::<()>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    call::<()>(c, F_Atel_UcRestore, &[]);
    call::<()>(c, F_AtelEventRemoveGuideMap, &[]);
}

pub fn atel_event_remove_for_battle(c: &mut Ctx, _v: i32) {
    call::<()>(c, F_SndSepLock, &[0i32.into()]);
    let dispose = call::<i32>(c, F_MsBattleGetChrDisposeFlag, &[]);
    call::<()>(c, F_Yn_BattleBegin, &[]);
    call::<()>(c, F_Yn_GuideMapSetDispProg, &[0i32.into()]);
    let mask = call::<i32>(c, F_yiGetDrawMask, &[]);
    c.set_int(g_AtelBattleDrawMask, mask);
    call::<u32>(c, F_memset, &[g_AtelBattleFieldParticles.into(), 0i32.into(), 0x100i32.into()]);
    call::<()>(c, F_pppFpSaveStat, &[g_AtelBattleFieldParticles.into()]);
    call::<()>(c, F_Atel_SaveLights, &[]);
    let map_no = call::<i32>(c, F_Yn_GuideMapGetMapNo, &[]);
    c.set_int(g_AtelBattleGuideMapNo, map_no);
    if call::<i32>(c, F_AtelGetCtrlWorkStatus, &[0i32.into()]) == 0 {
        return;
    }
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let total = ctrl_total(c);
    call::<()>(c, F_SndStopStream, &[]);
    for i in 0..total {
        let w = basic_work(c, i);
        let f = c.word(w + actor::FLAGS34);
        c.set_word(w + actor::FLAGS34, f & !4);
        if c.u8(w + actor::BINDING_TYPE) != ATEL_BIND_CHARACTER {
            continue;
        }
        if c.word(w + actor::CHARACTER) != 0 && (c.word(w + actor::FLAGS34) & 0x400000) == 0 {
            let ch = c.word(w + actor::CHARACTER);
            call::<()>(c, F_Ch_SetSp, &[ch.into(), 0.0f32.into()]);
        }
        let el = c.u8(w + actor::EVENT_LINK_FLAGS);
        c.set_u8(w + actor::EVENT_LINK_FLAGS, el & !(ATEL_LINK_RELOAD_CHARACTER));
        clear_saved_motion_groups(c, w);
        let rf = c.int(w + actor::RECOVERY_FLAGS);
        c.set_int(w + actor::RECOVERY_FLAGS, rf & !1);
        c.set_int(w + actor::SAVED_HIDE_EVENT, 0);
        if c.word(w + actor::CHARACTER) == 0 {
            continue;
        }
        let id = c.u16(w + actor::BINDING_ID) as i32;
        if call::<i32>(c, F_ChN_ExistSystemMGRP, &[id.into(), 0i32.into()]) != 0 {
            or_saved_motion_group(c, w, ATEL_SAVED_MGRP_0);
        }
        let id = c.u16(w + actor::BINDING_ID) as i32;
        if call::<i32>(c, F_ChN_ExistSystemMGRP, &[id.into(), 2i32.into()]) != 0 {
            or_saved_motion_group(c, w, ATEL_SAVED_MGRP_2);
        }
        let ch = c.word(w + actor::CHARACTER);
        let hide = call::<i32>(c, F_Ch_GetHideEvent, &[ch.into()]);
        c.set_int(w + actor::SAVED_HIDE_EVENT, hide);
        if (c.int(w + actor::FLAGS38) & 0x1000) != 0 {
            c.set_int(w + actor::SAVED_HIDE_EVENT, 0);
        }
        if (c.int(w + actor::FLAGS38) & 0x800) == 0 {
            let ch = c.word(w + actor::CHARACTER);
            call::<()>(c, F_Ch_SetResHide, &[ch.into(), 0i32.into()]);
        }
        let f38 = c.int(w + actor::FLAGS38);
        c.set_int(w + actor::FLAGS38, f38 & !0x800);
        atel_dispose_fp_for_battle(c, w);
        if c.word(w + actor::CHARACTER) == 0 {
            continue;
        }
        if (c.u8(w + actor::EVENT_LINK_FLAGS) & ATEL_RELEASE_MOTION_GROUPS) != 0 {
            if (c.word(w + actor::FLAGS34) & 0x400000) == 0 {
                let id = c.u16(w + actor::BINDING_ID) as i32;
                if call::<i32>(c, F_ChN_ExistSystemMGRP, &[id.into(), 0i32.into()]) != 0 {
                    call::<()>(c, F_ChN_DisposeSystemMGRP, &[id.into(), 0i32.into()]);
                }
                let id = c.u16(w + actor::BINDING_ID) as i32;
                if call::<i32>(c, F_ChN_ExistSystemMGRP, &[id.into(), 2i32.into()]) != 0 {
                    call::<()>(c, F_ChN_DisposeSystemMGRP, &[id.into(), 2i32.into()]);
                }
            }
            let el = c.u8(w + actor::EVENT_LINK_FLAGS);
            c.set_u8(w + actor::EVENT_LINK_FLAGS, el & !ATEL_RELEASE_MOTION_GROUPS);
        }
        if c.word(w + actor::CHARACTER) == 0 {
            continue;
        }
        if (c.u8(w + actor::EVENT_LINK_FLAGS) & ATEL_RELEASE_ATTACHMENT_0) != 0 {
            if (c.word(w + actor::FLAGS34) & 0x400000) == 0 {
                dispose_part(c, w, 0, dispose);
            }
            let el = c.u8(w + actor::EVENT_LINK_FLAGS);
            c.set_u8(w + actor::EVENT_LINK_FLAGS, el & !ATEL_RELEASE_ATTACHMENT_0);
        }
        if c.word(w + actor::CHARACTER) == 0 {
            continue;
        }
        if (c.u8(w + actor::EVENT_LINK_FLAGS) & ATEL_RELEASE_ATTACHMENT_1) != 0 {
            if (c.word(w + actor::FLAGS34) & 0x400000) == 0 {
                dispose_part(c, w, 1, dispose);
            }
            let el = c.u8(w + actor::EVENT_LINK_FLAGS);
            c.set_u8(w + actor::EVENT_LINK_FLAGS, el & !ATEL_RELEASE_ATTACHMENT_1);
        }
        if c.word(w + actor::CHARACTER) == 0 {
            continue;
        }
        if (c.u8(w + actor::EVENT_LINK_FLAGS) & ATEL_RELEASE_CHARACTER) != 0 && (c.word(w + actor::FLAGS34) & 0x400000) == 0 {
            let el = c.u8(w + actor::EVENT_LINK_FLAGS);
            c.set_u8(w + actor::EVENT_LINK_FLAGS, el & !ATEL_RELEASE_CHARACTER);
            for j in 0..2u32 {
                dispose_part(c, w, j, dispose);
            }
            let ch = c.word(w + actor::CHARACTER);
            call::<()>(c, F_TkCh_Dispose, &[ch.into()]);
            if dispose != 0 {
                let id = c.u16(w + actor::BINDING_ID) as i32;
                call::<i32>(c, F_ChN_DataDispose, &[id.into(), 0i32.into()]);
            }
            c.set_word(w + actor::CHARACTER, 0);
        }
    }
    call::<()>(c, F_AtelSetCurrentCtrl, &[save.into()]);
}

pub fn atel_request_battle_end_entries(c: &mut Ctx, battle_key: i32) {
    let cur = cur_ctrl(c);
    let script = c.word(cur + ctrl::SCRIPT);
    if script != 0 {
        let off = c.int(script + script_blob::BATTLE_END_SIGNALS_OFFSET);
        if off != 0 {
            let table = script.wrapping_add(off as u32);
            let mut i: u32 = 0;
            while i < c.word(table + battle_end::COUNT) {
                let sig = table + battle_end::SIGNALS + i * battle_end::SIGNAL_SIZE;
                let key = c.int(sig + battle_end::BATTLE_KEY);
                if key == battle_key || (call::<i32>(c, F_AtelGetBattleEndTagAlways, &[]) as u16) != 0 {
                    let receiver = c.u16(sig + battle_end::RECEIVER) as i32;
                    let entry = c.u16(sig + battle_end::ENTRY) as i32;
                    call::<i32>(
                        c,
                        F_AtelRegistSignal,
                        &[0xFFFFi32.into(), receiver.into(), 0i32.into(), 8i32.into(), entry.into()],
                    );
                    call::<()>(c, F_AtelDecodeSignal, &[receiver.into(), (-1i32).into()]);
                }
                i += 1;
            }
        }
    }
}

pub fn func_00146b38(_c: &mut Ctx) {}

pub fn atel_battle_end_music_step(c: &mut Ctx, state: u32) -> i32 {
    let mut ret = 0;
    match c.int(state) {
        0 => {
            c.set_int(state, 1);
        }
        1 => {
            if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0 {
                if atel_get_keep_play_status_recover(c) != 0 {
                    c.set_int(state, 2);
                } else if now_playing(c) >= 0 {
                    ret = 1;
                    if atel_get_keep_play_status_otakara(c) == 0 {
                        let now = now_playing(c);
                        call::<()>(c, F_SndMusicVolumeFadeOut, &[(now as u32).into(), 0x78i32.into()]);
                        ret = 1;
                    }
                } else {
                    ret = 1;
                }
            } else {
                let n = c.u8(g_AtelBattleEndMusicStepCount).wrapping_add(1);
                c.set_u8(g_AtelBattleEndMusicStepCount, n);
            }
        }
        2 => {
            if music_number(c) >= 0 {
                let m = music_number(c);
                call::<()>(c, F_SndMusicRead, &[(m as u32).into()]);
            }
            c.set_int(state, 3);
        }
        3 => {
            if call::<i32>(c, F_SndSyncMusicStandby, &[0i32.into()]) == 0 {
                if atel_get_keep_play_status_no_stop_fanfare(c) != 0 {
                    ret = 1;
                } else if atel_get_keep_play_status_otakara(c) != 0 {
                    ret = 1;
                } else if music_number(c) >= 0 {
                    let m = music_number(c);
                    call::<()>(c, F_SndMusicCrossStart, &[(m as u32).into(), 0x78i32.into()]);
                    ret = 1;
                } else {
                    let now = now_playing(c);
                    call::<()>(c, F_SndMusicVolumeFadeOut, &[(now as u32).into(), 0x78i32.into()]);
                    ret = 1;
                }
            }
        }
        _ => {}
    }
    ret
}

pub fn atel_battle_end_sep_step(c: &mut Ctx, state: u32) -> i32 {
    let mut ret = 0;
    let h = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let mut s = c.int(state);
    if s == 0 {
        c.set_int(g_AtelBattleEndSepGroup, 0);
        c.set_int(state, 1);
        s = 1;
    }
    match s {
        1 => {
            if call::<i32>(c, F_op_oef2_sound_cue_check, &[(-1i32).into()]) == 0 {
                c.set_int(state, 4);
            }
        }
        2 => {
            if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0 {
                c.set_int(state, 3);
            }
        }
        3 => {
            if call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0 {
                c.set_int(state, 4);
            }
        }
        4 => {
            let mut found = false;
            while c.int(g_AtelBattleEndSepGroup) < 7 {
                let m = call::<i32>(c, F_AtelGetSepGroupMask, &[]);
                let i = c.int(g_AtelBattleEndSepGroup);
                c.set_int(g_AtelBattleEndSepGroup, i.wrapping_add(1));
                if ((m >> i) & 1) != 0 {
                    let cur = cur_ctrl(c);
                    let script = c.word(cur + ctrl::SCRIPT);
                    let cur = cur_ctrl(c);
                    let hdr = c.word(cur + ctrl::SEP_HEADER);
                    call::<i32>(
                        c,
                        F_Atel_TransSepGroup,
                        &[script.into(), hdr.into(), 0i32.into(), i.into(), 1i32.into()],
                    );
                    c.set_int(state, 2);
                    found = true;
                    break;
                }
            }
            if !found {
                c.set_int(state, 5);
            }
        }
        5 => {
            if call::<i32>(c, F_SndIsReadStatus, &[]) == 0 {
                c.set_int(state, 6);
            }
        }
        6 => {
            let cur = cur_ctrl(c);
            let script = c.word(cur + ctrl::SCRIPT);
            call::<()>(c, F_AtelEventKickBGSep, &[script.into(), 0i32.into()]);
            ret = 1;
        }
        _ => {}
    }
    call::<()>(c, F_AtelSetCurrentCtrl, &[h.into()]);
    ret
}

pub fn atel_regist_battle_end_music_step(c: &mut Ctx) {
    regist_callback(c, F_Atel_BattleEndMusicStep, g_AtelStrBattleEndSndClr);
}

pub fn atel_regist_battle_end_sep_step(c: &mut Ctx) {
    regist_callback(c, F_Atel_BattleEndSepStep, g_AtelStrBattleEndSndReg);
}

pub fn atel_battle_end_map_step(c: &mut Ctx, state: u32) -> i32 {
    let mut busy = 0;
    let h = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let mut s = c.int(state);
    if s == 4 {
        call::<()>(c, F_yiPopRenderState, &[]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let map_no = c.int(g_AtelBattleGuideMapNo);
        call::<()>(c, F_Yn_GuideMapSetMapNo, &[map_no.into()]);
        call::<()>(c, F_pppFpLoadStat, &[g_AtelBattleFieldParticles.into()]);
        c.set_int(state, 5);
        s = 5;
    }
    match s {
        0 => {
            let j = call::<i32>(c, F_TkGetNowEventJumpMapNo, &[]);
            call::<i32>(c, F_yiFieldTexReadNB, &[j.into()]);
            c.set_int(state, 1);
        }
        1 => {
            if (call::<i32>(c, F_yiGetRenderStatus, &[]) & 0x40) == 0 {
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                c.set_int(state, 2);
            }
        }
        2 => {
            let v = call::<i32>(c, F_TkGetNowEventJumpMapNo, &[]);
            let id = call::<i32>(c, F_TkGetNowEventJumpMapIdNo, &[]);
            call::<i32>(c, F_yiFieldObjReadNB, &[v.into(), id.into()]);
            c.set_int(state, 3);
        }
        3 => {
            if (call::<i32>(c, F_yiGetRenderStatus, &[]) & 0x20) == 0 {
                c.set_int(state, 4);
            }
        }
        5 => {
            busy = 1;
            call::<()>(c, F_AtelRecoverPreBgPage, &[]);
            let mask = c.int(g_AtelBattleDrawMask);
            call::<()>(c, F_yiSetDrawMask, &[mask.into()]);
            call::<()>(c, F_AtelSetGuideMapFlag, &[]);
            call::<()>(c, F_Yn_Dummy, &[]);
        }
        _ => {}
    }
    call::<()>(c, F_AtelSetCurrentCtrl, &[h.into()]);
    busy
}

pub fn atel_battle_end_map_start(c: &mut Ctx, a: i32) {
    if a != call::<i32>(c, F_TkGetNowEventJumpMapNo, &[]) {
        regist_callback(c, F_Atel_BattleEndMapStep, g_AtelStrBattleEndMapReg);
    } else {
        call::<()>(c, F_yiPopRenderState, &[]);
        let id = call::<i32>(c, F_TkGetNowEventJumpMapIdNo, &[]);
        call::<()>(c, F_AtelSetMapIdPage, &[id.into()]);
        let map_no = c.int(g_AtelBattleGuideMapNo);
        call::<()>(c, F_Yn_GuideMapSetMapNo, &[map_no.into()]);
        call::<()>(c, F_pppFpLoadStat, &[g_AtelBattleFieldParticles.into()]);
        let mask = c.int(g_AtelBattleDrawMask);
        call::<()>(c, F_yiSetDrawMask, &[mask.into()]);
        call::<()>(c, F_AtelSetGuideMapFlag, &[]);
        call::<()>(c, F_Yn_Dummy, &[]);
    }
}

pub fn atel_return_actor_from_battle(c: &mut Ctx, a: u32, arg1: i32) {
    let w38 = c.word(a + actor::FLAGS38);
    let b2 = (w38 >> 2) & 1;
    let b8 = (w38 >> 8) & 1;
    let b3 = (w38 >> 3) & 1;
    let f = c.int(a + actor::FLAGS38);
    c.set_int(a + actor::FLAGS38, f & !4);
    let f = c.int(a + actor::FLAGS38);
    c.set_int(a + actor::FLAGS38, f & !8);
    let f = c.int(a + actor::FLAGS38);
    c.set_int(a + actor::FLAGS38, f & !0x100);
    let pos = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let keep = c.int(g_AtelBattleEndKeepStatus);
    let keep_mode_far = ((keep & ATEL_END_MODE_MASK).wrapping_sub(3) as u32) >= 2;
    let pc_differs = c.word(a + actor::BOUND_PC_ID) != c.int(g_AtelBattleEndStatusArg2) as u32;
    if arg1 == 0 || keep_mode_far || pc_differs {
        if b2 != 0 && c.u8(a + actor::BINDING_TYPE) == ATEL_BIND_CHARACTER && c.word(a + actor::CHARACTER) != 0 {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(
                c,
                F_Ch_GetPos,
                &[ch.into(), (pos + state::X).into(), (pos + state::Y).into(), (pos + state::Z).into()],
            );
            call::<()>(c, F_Atel_SyncChrDir, &[a.into()]);
            let my = c.float(pos + state::MOVE_YAW);
            c.set_float(pos + state::YAW, my);
        }
        atel_restore_actor_model(c, a, b3 as i32, b8 as i32);
        let el = c.u8(a + actor::EVENT_LINK_FLAGS);
        c.set_u8(a + actor::EVENT_LINK_FLAGS, el & 0x7F);
        let ch = c.word(a + actor::CHARACTER);
        let x = c.float(pos + state::X);
        let y = fsub(c.float(pos + state::Y), 0.1f32);
        let z = c.float(pos + state::Z);
        call::<()>(c, F_Ch_SetPos3_thunk, &[ch.into(), x.into(), y.into(), z.into()]);
        let ch = c.word(a + actor::CHARACTER);
        call::<()>(c, F_Ch_ClothReset, &[ch.into()]);
        let ch = c.word(a + actor::CHARACTER);
        let my = c.float(pos + state::MOVE_YAW);
        call::<()>(c, F_Ch_SetDirF, &[ch.into(), my.into()]);
        let ch = c.word(a + actor::CHARACTER);
        let yaw = c.float(pos + state::YAW);
        call::<()>(c, F_Ch_SetRot, &[ch.into(), yaw.into()]);
        let ch = c.word(a + actor::CHARACTER);
        let sid = c.u8(a + actor::SOUND_ID) as i32;
        call::<()>(c, F_Ch_SoundSetId, &[ch.into(), sid.into()]);
        let sid = c.u8(a + actor::SOUND_ID) as i32;
        let id = c.u16(a + actor::ID) as i32;
        call::<()>(c, F_SndEventSetPcToActorFoot, &[sid.into(), id.into()]);
        atel_recover_fp_from_battle(c, a);
        if c.u16(a + actor::BINDING_ID) == 3 && c.u8(g_AtelNotAuronPatchFlag) == 0 {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_TkChPatchM160, &[ch.into(), 1i32.into()]);
        }
        if c.u16(a + actor::BINDING_ID) == 7 && c.word(a + actor::CHARACTER) != 0 {
            let ch = c.word(a + actor::CHARACTER);
            if (c.u16(a + actor::ATTACHMENT_MASK) & 1) != 0 {
                call::<i32>(c, F_Ch_ModelSetHide, &[ch.into(), 1i32.into(), 1i32.into()]);
            } else {
                call::<i32>(c, F_Ch_ModelSetHide, &[ch.into(), 1i32.into(), 0i32.into()]);
            }
        }
        if c.u16(a + actor::BINDING_ID) == 0x5001 {
            for i in 0..ATEL_PARTICLE_SLOTS {
                let p = a + actor::PARTICLES + i * particle::SIZE;
                let v = (c.u16(p + particle::ID_AND_FLAGS) & !PARTICLE_POS_FLAG) as i32;
                if v != 0 {
                    call::<()>(c, F_pppFpIDdispOn, &[v.into()]);
                }
            }
        }
        let rf = c.int(a + actor::RECOVERY_FLAGS);
        c.set_int(a + actor::RECOVERY_FLAGS, rf | 1);
        let f = c.int(a + actor::FLAGS38);
        c.set_int(a + actor::FLAGS38, f | 1);
    }
}

pub fn atel_chr_reg_callback(c: &mut Ctx, st: u32) -> i32 {
    let mut ret = 0;
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let mut s = c.int(st);
    loop {
        match s {
            0 => {
                c.set_int(g_AtelChrRegIndex, 0);
                let total = ctrl_total(c);
                c.set_int(g_AtelChrRegTotal, total);
                if call::<i32>(c, F_AtelGetCtrlWorkStatus, &[0i32.into()]) == 0 {
                    ret = 1;
                }
                c.set_int(st, 1);
                s = 1;
                continue;
            }
            1 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if c.u8(a + actor::BINDING_TYPE) == ATEL_BIND_CHARACTER {
                    s = 2;
                    continue;
                }
                atel_recover_fp_from_battle(c, a);
                s = 14;
                continue;
            }
            2 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if c.word(a + actor::CHARACTER) != 0 && (c.u8(a + actor::EVENT_LINK_FLAGS) & ATEL_LINK_RELOAD_CHARACTER) == 0 {
                    s = 4;
                    continue;
                }
                let id = c.u16(a + actor::BINDING_ID) as i32;
                call::<i32>(c, F_Ch_DataRead, &[id.into()]);
                c.set_int(st, 3);
                s = 3;
                continue;
            }
            3 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                let id = c.u16(a + actor::BINDING_ID) as i32;
                if call::<i32>(c, F_Ch_DataReadSync, &[id.into()]) == 1 {
                    break;
                }
                s = 4;
                continue;
            }
            4 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if (c.int(a + actor::FLAGS38) & 0x200) != 0 {
                    call::<()>(c, F_AtelBindElemOff, &[a.into(), 0i32.into()]);
                    let f = c.int(a + actor::FLAGS38);
                    c.set_int(a + actor::FLAGS38, f & !0x200);
                }
                if c.word(a + actor::PARTS) != 0 || (c.u16(a + actor::ATTACHMENT_MASK) & 1) == 0 {
                    s = 6;
                    continue;
                }
                let mid = c.u16(a + actor::MODEL_IDS) as i32;
                call::<i32>(c, F_Ch_DataRead, &[mid.into()]);
                c.set_int(st, 5);
                s = 5;
                continue;
            }
            5 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                let mid = c.u16(a + actor::MODEL_IDS) as i32;
                if call::<i32>(c, F_Ch_DataReadSync, &[mid.into()]) == 1 {
                    break;
                }
                s = 6;
                continue;
            }
            6 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if (c.int(a + actor::FLAGS38) & 0x400) != 0 {
                    call::<()>(c, F_AtelBindElemOff, &[a.into(), 1i32.into()]);
                    let f = c.int(a + actor::FLAGS38);
                    c.set_int(a + actor::FLAGS38, f & !0x400);
                }
                if c.word(a + actor::PARTS + 4) == 0
                    && (c.u16(a + actor::ATTACHMENT_MASK) & 2) != 0
                    && c.u16(a + actor::MODEL_IDS + 2) != 0
                {
                    let mid = c.u16(a + actor::MODEL_IDS + 2) as i32;
                    call::<i32>(c, F_Ch_DataRead, &[mid.into()]);
                    c.set_int(st, 7);
                    s = 7;
                    continue;
                }
                s = 8;
                continue;
            }
            7 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                let mid = c.u16(a + actor::MODEL_IDS + 2) as i32;
                if call::<i32>(c, F_Ch_DataReadSync, &[mid.into()]) == 1 {
                    break;
                }
                s = 8;
                continue;
            }
            8 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if (saved_motion_groups(c, a) & ATEL_SAVED_MGRP_0) == 0 {
                    s = 10;
                    continue;
                }
                let id = c.u16(a + actor::BINDING_ID) as i32;
                call::<()>(c, F_ChN_ReadSystemMGRPstart, &[id.into(), 0i32.into()]);
                c.set_int(st, 9);
                s = 9;
                continue;
            }
            9 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                let id = c.u16(a + actor::BINDING_ID) as i32;
                if call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[id.into(), 0i32.into()]) == 1 {
                    break;
                }
                s = 10;
                continue;
            }
            10 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if (saved_motion_groups(c, a) & ATEL_SAVED_MGRP_2) == 0 {
                    s = 12;
                    continue;
                }
                let id = c.u16(a + actor::BINDING_ID) as i32;
                call::<()>(c, F_ChN_ReadSystemMGRPstart, &[id.into(), 2i32.into()]);
                c.set_int(st, 11);
                s = 11;
                continue;
            }
            11 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                let id = c.u16(a + actor::BINDING_ID) as i32;
                if call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[id.into(), 2i32.into()]) == 1 {
                    break;
                }
                c.set_int(st, 12);
                break;
            }
            12 => {
                let idx = c.int(g_AtelChrRegIndex);
                let a = basic_work(c, idx);
                if c.word(a + actor::CHARACTER) == 0 || (c.u8(a + actor::EVENT_LINK_FLAGS) & ATEL_LINK_RELOAD_CHARACTER) != 0 {
                    let id = c.u16(a + actor::BINDING_ID) as i32;
                    let aid = c.u16(a + actor::ID) as i32;
                    let ch = call::<u32>(c, F_TkCh_Allocate2, &[id.into(), aid.into()]);
                    c.set_word(a + actor::CHARACTER, ch);
                    call::<()>(c, F_TkChSetBattleChrNum, &[a.into()]);
                    if (c.int(a + actor::FLAGS38) & 0x10) != 0 {
                        let ch = c.word(a + actor::CHARACTER);
                        call::<()>(c, F_op_et_bindeff, &[ch.into()]);
                        let ch = c.word(a + actor::CHARACTER);
                        call::<i32>(c, F_op_et_bindeff_draw_on, &[ch.into()]);
                    }
                    if (c.int(a + actor::FLAGS38) & 0x20) != 0 {
                        call::<()>(c, F_AtelBindEff2On, &[a.into(), 0i32.into()]);
                    }
                    if (c.int(a + actor::FLAGS38) & 0x40) != 0 {
                        call::<()>(c, F_AtelBindEff2On, &[a.into(), 1i32.into()]);
                    }
                    if (c.int(a + actor::FLAGS38) & 0x80) != 0 {
                        call::<()>(c, F_AtelBindEff2On, &[a.into(), 2i32.into()]);
                    }
                }
                let el = c.u8(a + actor::EVENT_LINK_FLAGS);
                c.set_u8(a + actor::EVENT_LINK_FLAGS, el & !ATEL_LINK_RELOAD_CHARACTER);
                for i in 0..2u32 {
                    if c.word(a + actor::PARTS + 4 * i) == 0 && ((c.u16(a + actor::ATTACHMENT_MASK) >> i) & 1) != 0 {
                        let bpc = c.word(a + actor::BOUND_PC_ID) as i32;
                        let eid = atel_get_elem_id(c, bpc, i as i32);
                        c.set_u16(a + actor::MODEL_IDS + 2 * i, eid as u16);
                        if c.u16(a + actor::MODEL_IDS + 2 * i) != 0 {
                            let mid = c.u16(a + actor::MODEL_IDS + 2 * i) as i32;
                            let part = call::<u32>(c, F_TkCh_Allocate, &[mid.into()]);
                            c.set_word(a + actor::PARTS + 4 * i, part);
                            let part = c.word(a + actor::PARTS + 4 * i);
                            call::<()>(c, F_Ch_SoundSetId, &[part.into(), 0xFi32.into()]);
                            let bid = c.u16(a + actor::BINDING_ID) as i32;
                            let part = c.word(a + actor::PARTS + 4 * i);
                            let main_ch = c.word(a + actor::CHARACTER);
                            let elem = c.int(a + actor::ELEMENT_IDS + 4 * i);
                            call::<()>(
                                c,
                                F_TkCh_BindToElem,
                                &[bid.into(), part.into(), main_ch.into(), elem.into(), (i as i32).into()],
                            );
                        }
                    }
                    if c.word(a + actor::PARTS + 4 * i) != 0 {
                        let part = c.word(a + actor::PARTS + 4 * i);
                        let enabled = (c.u8(a + actor::CLIP_FLAGS + 4 * i) & 1) as i32;
                        call::<i32>(c, F_Ch_EnClip, &[part.into(), enabled.into()]);
                        let part = c.word(a + actor::PARTS + 4 * i);
                        let mode = ((c.u8(a + actor::CLIP_FLAGS + 4 * i) >> 1) & 1) as i32;
                        call::<()>(c, F_Ch_Vu1SetClipmode, &[part.into(), mode.into()]);
                    }
                }
                if (c.word(a + actor::FLAGS34) & 0x400000) == 0
                    && c.word(a + actor::CHARACTER) != 0
                    && (c.int(a + actor::RECOVERY_FLAGS) & 1) == 0
                {
                    atel_return_actor_from_battle(c, a, 1);
                }
                c.set_int(st, 13);
                break;
            }
            13 => {
                c.set_int(st, 14);
                s = 14;
                continue;
            }
            14 => {
                let idx = c.int(g_AtelChrRegIndex).wrapping_add(1);
                c.set_int(g_AtelChrRegIndex, idx);
                if idx >= c.int(g_AtelChrRegTotal) {
                    c.set_int(st, 15);
                    s = 15;
                    continue;
                }
                c.set_int(st, 1);
                s = 1;
                continue;
            }
            15 => {
                let mut i = 0;
                while i < c.int(g_AtelChrRegTotal) {
                    let a = basic_work(c, i);
                    let f = c.word(a + actor::FLAGS34);
                    c.set_word(a + actor::FLAGS34, f | 4);
                    i += 1;
                }
                let cur = cur_ctrl(c);
                c.set_u8(cur + ctrl::B1EA, 3);
                ret = 1;
                call::<()>(c, F_AtelClearNotAuronPatchFlag, &[]);
                break;
            }
            _ => break,
        }
    }
    call::<()>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    ret
}

pub fn atel_regist_battle_end_chr_reg(c: &mut Ctx) {
    regist_callback(c, F_Atel_ChrRegCallback, g_AtelStrBattleEndChrReg);
}

pub fn atel_battle_end_translate_bg_seps(c: &mut Ctx) {
    call::<()>(c, F_Atel_TranslateBGSeps, &[0x78i32.into(), 0x7Fi32.into(), 1i32.into()]);
}

pub fn atel_battle_end_done_step(c: &mut Ctx, _state: u32) -> i32 {
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let cur = cur_ctrl(c);
    let f = c.word(cur + ctrl::FLAGS);
    c.set_word(cur + ctrl::FLAGS, f & !0x03000000);
    atel_battle_end_translate_bg_seps(c);
    for i in 0..4u32 {
        let cur = cur_ctrl(c);
        let v = c.float(cur + ctrl::MOTION_CURRENT + 4 * i);
        c.set_float(cur + ctrl::MOTION_PREVIOUS + 4 * i, v);
    }
    call::<()>(c, F_AtelClearMenuOtakaraFlag, &[]);
    call::<()>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    call::<()>(c, F_AtelRegistBattleEndMovieFadeout, &[(-1i32).into(), 0i32.into(), 0i32.into()]);
    1
}

pub fn atel_battle_end_done2_step(c: &mut Ctx, _state: u32) -> i32 {
    call::<()>(c, F_Yn_GuideMapSetDispProg, &[1i32.into()]);
    atel_battle_end_translate_bg_seps(c);
    call::<()>(c, F_AtelRegistBattleEndMovieFadeout, &[(-1i32).into(), 0i32.into(), 0i32.into()]);
    1
}

pub fn atel_regist_battle_end_done(c: &mut Ctx, a: i32) {
    regist_callback(c, F_Atel_BattleEndDoneStep, g_AtelStrBattleEndDone);
    if a == 0 {
        regist_callback(c, F_Atel_BattleEndDone2Step, g_AtelStrBattleEndDone2);
    }
}

pub fn atel_event_request_battle_end_entries(c: &mut Ctx, _a: i32, battle_key: i32) {
    let v1 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    atel_request_battle_end_entries(c, battle_key);
    call::<()>(c, F_AtelSetCurrentCtrl, &[v1.into()]);
}

pub fn atel_battle_end_movie_step(c: &mut Ctx, state: u32) -> i32 {
    let mut ret = 0;
    let mut s = c.int(state);
    loop {
        match s {
            0 => {
                c.set_int(state, 1);
                s = 1;
                continue;
            }
            1 => {
                let cd = call::<u32>(c, F_GetCD, &[]);
                let f8 = c.word(cd + sysvt::F8);
                if call::<i32>(c, f8, &[1i32.into()]) == 0 && call::<i32>(c, F_SndIsReadStatus, &[]) == 0 {
                    c.set_int(state, 2);
                    s = 2;
                    continue;
                }
            }
            2 => {
                let id = c.int(g_AtelBattleEndMovieId);
                let arg = c.int(g_AtelBattleEndMovieArg);
                call::<()>(c, F_MovieStartById, &[id.into(), arg.into()]);
                call::<()>(c, F_MovieReleaseStartHold, &[]);
                c.set_int(state, 3);
            }
            3 => {
                let v = call::<i32>(c, F_MovieCheckEndAndRelease, &[]);
                let t = call::<i32>(c, F_MovieGetFrameNoScaled, &[]);
                let fade_time = c.int(g_AtelBattleEndMovieFadeoutTime);
                if fade_time > 0 && t >= fade_time {
                    let frames = c.int(g_AtelBattleEndMovieFadeoutFrames);
                    if c.int(g_AtelBattleEndMovieFadeoutWait) != 0 {
                        call::<()>(c, F_Sg_FadeOutW, &[frames.into()]);
                    } else {
                        call::<()>(c, F_Sg_FadeOut, &[frames.into()]);
                    }
                    c.set_int(g_AtelBattleEndMovieFadeoutTime, -1);
                }
                if (v & 1) != 0 {
                    call::<()>(c, F_MovieStopAndRelease, &[]);
                    ret = 1;
                }
            }
            _ => {}
        }
        break;
    }
    ret
}

pub fn atel_regist_battle_end_movie(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_AtelBattleEndMovieId, a);
    c.set_int(g_AtelBattleEndMovieArg, b);
    regist_callback(c, F_Atel_BattleEndMovieStep, g_AtelStrBattleEndMovie);
}

pub fn atel_effect_callback(c: &mut Ctx, state: u32) -> i32 {
    let mut r = 0;
    match c.int(state) {
        0 => {
            let arg = c.int(g_AtelEffectReadArg);
            call::<i32>(c, F_AtelEventEffectRead, &[arg.into()]);
            if (call::<i32>(c, F_MsEventEffectGetStat, &[]) as i8) != 1 {
                c.set_int(state, 0);
            } else {
                c.set_int(state, 1);
            }
        }
        1 => {
            let id = c.int(g_AtelEffectStartArg);
            if (call::<i32>(c, F_AtelCheckEventEffectStart, &[id.into()]) & 1) != 0 {
                r = 1;
            }
        }
        _ => {}
    }
    r
}

pub fn atel_regist_battle_end_effect(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_AtelEffectReadArg, a);
    c.set_int(g_AtelEffectStartArg, b);
    regist_callback(c, F_Atel_EffectCallback, g_AtelStrEffect);
    call::<()>(c, F_AtelSetEffectState, &[1i32.into()]);
}

pub fn atel_effect_done_callback(c: &mut Ctx, st: u32) -> i32 {
    let id = c.int(g_AtelEffectStartArg);
    let r = call::<i32>(c, F_Atel_EffectEndPoll, &[id.into()]);
    if c.int(st) == 0 {
        c.set_int(st, 1);
    }
    r & 1
}

pub fn atel_regist_battle_end_effect_done(c: &mut Ctx) {
    regist_callback(c, F_Atel_EffectDoneCallback, g_AtelStrEffectDone);
}

pub fn atel_camera_callback(c: &mut Ctx, st: u32) -> i32 {
    let mut result = 0;
    if c.int(st) != 0 {
        call::<()>(c, F_MsBattleCameraFree, &[]);
        result = 1;
    }
    let v = c.int(st).wrapping_add(1);
    c.set_int(st, v);
    result
}

pub fn atel_regist_battle_end_camera(c: &mut Ctx) {
    regist_callback(c, F_Atel_CameraCallback, g_AtelStrBattleEndCamera);
}

pub fn atel_set_encount_battle_end_status(c: &mut Ctx, status: i32, arg_b: i32, arg_c: i32) {
    c.set_int(g_AtelBattleEndStatus, status);
    c.set_int(g_AtelBattleEndStatusArg1, arg_b);
    c.set_int(g_AtelBattleEndStatusArg2, arg_c);
}

pub fn func_00147d58(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndStatus) & 0x8000) != 0 {
        return 0;
    }
    1
}

pub fn atel_get_status_win_fade_out(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndStatus) & ATEL_END_NO_WINDOW_FADE) != 0 {
        0
    } else {
        1
    }
}

pub fn atel_get_play_status_fanfare(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndStatus) & ATEL_END_NO_FANFARE) != 0 {
        0
    } else {
        1
    }
}

pub fn atel_get_play_status_game_over(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndStatus) & ATEL_END_NO_GAME_OVER) != 0 {
        0
    } else {
        1
    }
}

pub fn atel_get_keep_play_status_fanfare(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndKeepStatus) & ATEL_END_NO_FANFARE) != 0 {
        0
    } else {
        1
    }
}

pub fn atel_get_keep_play_status_no_stop_fanfare(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndKeepStatus) & 0x20000) != 0 {
        1
    } else {
        0
    }
}

pub fn atel_set_battle_end_keep_recover_type(c: &mut Ctx, v: i32) {
    c.set_int(g_AtelBattleEndKeepStatus, v & !ATEL_END_MODE_MASK);
}

pub fn atel_get_keep_play_status_recover(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndKeepStatus) & 0x800) != 0 {
        0
    } else {
        1
    }
}

pub fn atel_get_keep_play_status_otakara(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndKeepStatus) & ATEL_END_MODE_MASK) == 0 {
        1
    } else {
        0
    }
}

pub fn atel_get_play_status_otakara(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndStatus) & ATEL_END_MODE_MASK) == 0 {
        1
    } else {
        0
    }
}

pub fn atel_get_keep_play_status_fade_in(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndKeepStatus) & 0x1000) != 0 {
        0
    } else {
        1
    }
}

pub fn atel_get_keep_play_status_white_in_out(c: &mut Ctx) -> i32 {
    if (c.int(g_AtelBattleEndKeepStatus) & 0x2000) != 0 {
        1
    } else {
        0
    }
}

pub fn tk_check_soft_ware_reset(c: &mut Ctx) -> i32 {
    let mut ret = 1;
    if (call::<i32>(c, F_TkGetTGS, &[]) as u8) != 0 {
        return 0;
    }
    for i in 0..6i32 {
        let hist = call::<i32>(c, F_TkGetControlerHist, &[0i32.into(), 0i32.into(), (-(i + 1)).into()]);
        if hist != 0x90F {
            ret = 0;
        }
    }
    ret
}

pub fn atel_reset_screen_filters(c: &mut Ctx) {
    call::<i32>(c, F_Sg_EnFocus, &[0i32.into()]);
    call::<()>(c, F_Sg_Blur, &[0i32.into()]);
    call::<()>(c, F_Sg_FilterReset, &[]);
    call::<()>(c, F_yiScreff_disable, &[]);
}

pub fn atel_reset_text_language(c: &mut Ctx) {
    let old = call::<i32>(c, F_TkGetSaveConfigEnglish, &[]);
    if call::<i32>(c, F_TkGetAsiaMode, &[]) != 0 {
        call::<()>(c, F_MsSetSaveConfigEnglish, &[1i32.into()]);
    } else {
        call::<()>(c, F_MsSetSaveConfigEnglish, &[0i32.into()]);
    }
    if old != call::<i32>(c, F_TkGetSaveConfigEnglish, &[]) {
        let v = call::<i32>(c, F_TkGetSaveConfigEnglish, &[]);
        call::<()>(c, F_TOSwapInternationalEnvInit, &[v.into()]);
        while call::<i32>(c, F_TOSwapInternationalEnvExec, &[]) == 0 {
            call::<i32>(c, F_TkSyncV, &[0i32.into()]);
            call::<()>(c, F_FileReadMain, &[]);
        }
    }
}

/// Clears the music, the sounds and the movie, then restores the screen and the language.
fn reset_common_music_and_sound(c: &mut Ctx) {
    if music_number(c) >= 0 {
        let m = music_number(c);
        call::<()>(c, F_SndMusicReplayPointClear, &[(m as u32).into()]);
    }
    if now_playing(c) >= 0 {
        let n = now_playing(c);
        call::<()>(c, F_SndMusicReplayPointClear, &[(n as u32).into()]);
        let n = now_playing(c);
        call::<()>(c, F_SndMusicVolumeFadeOut, &[(n as u32).into(), 0x78i32.into()]);
    }
}

pub fn atel_reset_for_soft_reset(c: &mut Ctx) {
    let cd = call::<u32>(c, F_GetCD, &[]);
    call::<()>(c, F_MsBtlGetInit, &[]);
    call::<()>(c, F_TkStopVibrateAll, &[]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[(-1i32).into(), 1i32.into()]);
    call::<()>(c, F_TOReset1, &[]);
    while call::<i32>(c, F_TkSndIsReadVoice, &[]) != 0 {
        call::<()>(c, F_SndSeqIopCommandSendMain, &[]);
        call::<i32>(c, F_TkSyncV, &[0i32.into()]);
        call::<()>(c, F_TkSndUpdate, &[]);
    }
    let mut busy = call::<i32>(c, F_SndIsReadStatus_thunk, &[]) != 0;
    if !busy {
        let f8 = c.word(cd + sysvt::F8);
        busy = call::<i32>(c, f8, &[1i32.into()]) != 0;
    }
    if busy {
        call::<i32>(c, F_TkSyncV, &[0i32.into()]);
        call::<()>(c, F_TkSndUpdate, &[]);
    }
    reset_common_music_and_sound(c);
    call::<()>(c, F_SndMusicStop, &[0x8Au32.into()]);
    call::<()>(c, F_SndMusicClear, &[0x8Au32.into()]);
    call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
    call::<()>(c, F_AtelForceMusicAllStop, &[]);
    call::<()>(c, F_AtelMovieReleaseBuffers, &[1i32.into()]);
    if call::<i32>(c, F_MovieIsActive, &[]) != 0 {
        call::<()>(c, F_MovieStopAndRelease, &[]);
    }
    call::<()>(c, F_SndSepClearAll, &[]);
    call::<()>(c, F_AtelStopSoundAll, &[]);
    call::<()>(c, F_func_002D7C28, &[(-2i32).into()]);
    call::<()>(c, F_AtelClearSepLoadCount, &[]);
    call::<()>(c, F_AtelClearSepGroupMask, &[]);
    call::<()>(c, F_SndStopStream, &[]);
    call::<()>(c, F_SndSeqIopCommandSendMain, &[]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
    while call::<i32>(c, F_SndIsReadStatus_thunk, &[]) != 0 {
        call::<i32>(c, F_TkSyncV, &[2i32.into()]);
        call::<()>(c, F_TkSndUpdate, &[]);
    }
    call::<i32>(c, F_TkCdReadSync, &[0i32.into()]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_Sg_CacheClear, &[]);
    let prev = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let cur = cur_ctrl(c);
    let f = c.word(cur + ctrl::FLAGS);
    c.set_word(cur + ctrl::FLAGS, f | 0x80);
    let cur = cur_ctrl(c);
    let f = c.word(cur + ctrl::F210);
    c.set_word(cur + ctrl::F210, f | 2);
    atel_reset_screen_filters(c);
    atel_reset_text_language(c);
    call::<()>(c, F_TOReset2, &[]);
    call::<()>(c, F_TkInitMessageSpeed, &[]);
    call::<()>(c, F_AtelSetEventJumpNoFade, &[0x17i32.into(), 0i32.into()]);
    call::<()>(c, F_AtelSetCurrentCtrl, &[prev.into()]);
}

pub fn atel_reset_for_game_over(c: &mut Ctx) {
    call::<()>(c, F_TOReset1, &[]);
    call::<()>(c, F_MsBtlGetInit, &[]);
    call::<()>(c, F_TkStopVibrateAll, &[]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[(-1i32).into(), 1i32.into()]);
    reset_common_music_and_sound(c);
    call::<()>(c, F_SndMusicStop, &[0x8Au32.into()]);
    call::<()>(c, F_SndMusicClear, &[0x8Au32.into()]);
    call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
    call::<()>(c, F_SndSepClearAll, &[]);
    call::<()>(c, F_AtelStopSoundAll, &[]);
    call::<()>(c, F_func_002D7C28, &[(-2i32).into()]);
    call::<()>(c, F_AtelClearSepLoadCount, &[]);
    call::<()>(c, F_AtelClearSepGroupMask, &[]);
    call::<()>(c, F_AtelSetMovieState, &[ATEL_MOVIE_RELEASE.into()]);
    let temp = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let cur = cur_ctrl(c);
    let f = c.word(cur + ctrl::FLAGS);
    c.set_word(cur + ctrl::FLAGS, f | 0x80);
    let cur = cur_ctrl(c);
    let f = c.word(cur + ctrl::F210);
    c.set_word(cur + ctrl::F210, f | 2);
    atel_reset_screen_filters(c);
    atel_reset_text_language(c);
    call::<()>(c, F_TOReset2, &[]);
    call::<()>(c, F_TkInitMessageSpeed, &[]);
    call::<()>(c, F_AtelSetEventJumpNoFade, &[0x17i32.into(), 0i32.into()]);
    call::<()>(c, F_AtelSetCurrentCtrl, &[temp.into()]);
}

pub fn atel_set_party_mask(c: &mut Ctx) {
    c.set_int(g_AtelPartyMask, 0);
    with_stack(c, 12, |c, ids| {
        call::<()>(c, F_MsGetSavePartyMember, &[ids.into(), (ids + 4).into(), (ids + 8).into()]);
        for i in 0..3u32 {
            let id = c.int(ids + 4 * i);
            if id != 0xFF {
                let mask = c.int(g_AtelPartyMask);
                c.set_int(g_AtelPartyMask, mask | 1i32.wrapping_shl(id as u32));
            }
        }
    });
}

pub fn atel_battle_end_callback(c: &mut Ctx, a: i32, battle_key: i32, map_arg: i32, d: i32) -> i32 {
    atel_set_party_mask(c);
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    call::<()>(c, F_AtelSetEffectState, &[0i32.into()]);
    call::<()>(c, F_Atel_RestoreLights, &[]);
    call::<()>(c, F_SndSepLock, &[0i32.into()]);
    call::<()>(c, F_SndStopStream, &[]);
    call::<()>(c, F_TkSndSetStandbyVoice, &[0i32.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[1i32.into(), 1i32.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[2i32.into(), 1i32.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[3i32.into(), 1i32.into()]);
    c.set_u8(r + save::XD0, d as u8);
    if d == 6 {
        atel_reset_for_soft_reset(c);
    } else {
        let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
        let status = c.int(g_AtelBattleEndStatus);
        c.set_int(g_AtelBattleEndKeepStatus, status);
        if d == 1 && atel_get_play_status_game_over(c) != 0 {
            atel_reset_for_game_over(c);
        } else {
            call::<()>(c, F_AtelSetMenuOtakaraFlag, &[]);
            atel_event_request_battle_end_entries(c, a, battle_key);
            atel_set_run_in_battle(c);
            let mut ok = 0;
            let cur = cur_ctrl(c);
            if c.word(cur + ctrl::SCRIPT) != 0 {
                let cur = cur_ctrl(c);
                let script = c.word(cur + ctrl::SCRIPT);
                call::<()>(c, F_AtelEventRegistFootInfo, &[script.into()]);
                call::<()>(c, F_SndPopFootStatus, &[]);
            }
            if a == 1 {
                let cur = cur_ctrl(c);
                let f = c.word(cur + ctrl::FLAGS);
                c.set_word(cur + ctrl::FLAGS, (f & 0xFCFFFFFF) | 0x2000000);
                if (c.int(g_AtelBattleEndStatus) & 0x4000) == 0 {
                    atel_regist_battle_end_camera(c);
                }
                match c.int(g_AtelBattleEndStatus) & ATEL_END_MODE_MASK {
                    2 => {
                        call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
                        let arg1 = c.int(g_AtelBattleEndStatusArg1);
                        let arg2 = c.int(g_AtelBattleEndStatusArg2);
                        atel_regist_battle_end_movie(c, arg1, arg2);
                    }
                    3 | 4 => {
                        let arg1 = c.int(g_AtelBattleEndStatusArg1);
                        let arg2 = c.int(g_AtelBattleEndStatusArg2);
                        atel_regist_battle_end_effect(c, arg1, arg2);
                    }
                    1 => {}
                    _ => {
                        ok = 1;
                    }
                }
            } else {
                let cur = cur_ctrl(c);
                let f = c.word(cur + ctrl::FLAGS);
                c.set_word(cur + ctrl::FLAGS, (f & 0xFCFFFFFF) | 0x1000000);
                ok = 1;
                c.set_int(g_AtelBattleEndKeepStatus, 0);
                atel_regist_battle_end_camera(c);
            }
            atel_regist_battle_end_music_step(c);
            atel_regist_battle_end_sep_step(c);
            atel_battle_end_map_start(c, map_arg);
            atel_regist_battle_end_chr_reg(c);
            if a == 1 && (c.int(g_AtelBattleEndStatus) & ATEL_END_MODE_MASK) == 3 {
                atel_regist_battle_end_effect_done(c);
            }
            atel_regist_battle_end_done(c, ok);
            if ok != 0 {
                call::<i32>(c, F_Sg_MenuSetReserve, &[0x40010002i32.into()]);
                let keep = c.int(g_AtelBattleEndKeepStatus);
                c.set_int(g_AtelBattleEndKeepStatus, keep & !ATEL_END_MODE_MASK);
            }
        }
        c.set_int(g_AtelBattleEndStatus, ATEL_END_DEFAULT);
        call::<()>(c, F_AtelWalkCallbackQueStub, &[0i32.into()]);
        call::<()>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    }
    1
}

game! {
    F_AtelInitBattleEndStatus => atel_init_battle_end_status();
    F_AtelInitTotal => atel_init_total();
    F_AtelInitSaveWork => atel_init_save_work();
    F_AtelGetElemId => atel_get_elem_id(i32, i32) -> i32;
    F_AtelDisposeFPForBattle => atel_dispose_fp_for_battle(u32);
    F_AtelRecoverFPFromBattle => atel_recover_fp_from_battle(u32);
    F_AtelReadSavedSystemMotionGroups => atel_read_saved_system_motion_groups(u32);
    F_Atel_SetElemsHideEventShadowOff => atel_set_elems_hide_event_shadow_off(u32, i32);
    F_Atel_RestoreActorModel => atel_restore_actor_model(u32, i32, i32);
    F_Atel_SetRunInBattle => atel_set_run_in_battle();
    F_Atel_BattleMusicStep => atel_battle_music_step(u32) -> i32;
    F_AtelEventSetUpForBattleMusic => atel_event_set_up_for_battle_music();
    F_AtelEventSetUpForBattle => atel_event_set_up_for_battle(i32);
    F_AtelEventRemoveForBattle => atel_event_remove_for_battle(i32);
    F_Atel_RequestBattleEndEntries => atel_request_battle_end_entries(i32);
    F_func_00146B38 => func_00146b38();
    F_Atel_BattleEndMusicStep => atel_battle_end_music_step(u32) -> i32;
    F_Atel_BattleEndSepStep => atel_battle_end_sep_step(u32) -> i32;
    F_AtelRegistBattleEndMusicStep => atel_regist_battle_end_music_step();
    F_AtelRegistBattleEndSepStep => atel_regist_battle_end_sep_step();
    F_Atel_BattleEndMapStep => atel_battle_end_map_step(u32) -> i32;
    F_Atel_BattleEndMapStart => atel_battle_end_map_start(i32);
    F_Atel_ReturnActorFromBattle => atel_return_actor_from_battle(u32, i32);
    F_Atel_ChrRegCallback => atel_chr_reg_callback(u32) -> i32;
    F_AtelRegistBattleEndChrReg => atel_regist_battle_end_chr_reg();
    F_Atel_BattleEndTranslateBGSeps => atel_battle_end_translate_bg_seps();
    F_Atel_BattleEndDoneStep => atel_battle_end_done_step(u32) -> i32;
    F_Atel_BattleEndDone2Step => atel_battle_end_done2_step(u32) -> i32;
    F_AtelRegistBattleEndDone => atel_regist_battle_end_done(i32);
    F_AtelEventRequestBattleEndEntries => atel_event_request_battle_end_entries(i32, i32);
    F_Atel_BattleEndMovieStep => atel_battle_end_movie_step(u32) -> i32;
    F_AtelRegistBattleEndMovie => atel_regist_battle_end_movie(i32, i32);
    F_Atel_EffectCallback => atel_effect_callback(u32) -> i32;
    F_AtelRegistBattleEndEffect => atel_regist_battle_end_effect(i32, i32);
    F_Atel_EffectDoneCallback => atel_effect_done_callback(u32) -> i32;
    F_AtelRegistBattleEndEffectDone => atel_regist_battle_end_effect_done();
    F_Atel_CameraCallback => atel_camera_callback(u32) -> i32;
    F_AtelRegistBattleEndCamera => atel_regist_battle_end_camera();
    F_AtelSetEncountBattleEndStatus => atel_set_encount_battle_end_status(i32, i32, i32);
    F_func_00147D58 => func_00147d58() -> i32;
    F_AtelGetStatusWinFadeOut => atel_get_status_win_fade_out() -> i32;
    F_AtelGetPlayStatusFanfare => atel_get_play_status_fanfare() -> i32;
    F_AtelGetPlayStatusGameOver => atel_get_play_status_game_over() -> i32;
    F_AtelGetKeepPlayStatusFanfare => atel_get_keep_play_status_fanfare() -> i32;
    F_AtelGetKeepPlayStatusNoStopFanfare => atel_get_keep_play_status_no_stop_fanfare() -> i32;
    F_AtelSetBattleEndKeepRecoverType => atel_set_battle_end_keep_recover_type(i32);
    F_AtelGetKeepPlayStatusRecover => atel_get_keep_play_status_recover() -> i32;
    F_AtelGetKeepPlayStatusOtakara => atel_get_keep_play_status_otakara() -> i32;
    F_AtelGetPlayStatusOtakara => atel_get_play_status_otakara() -> i32;
    F_AtelGetKeepPlayStatusFadeIn => atel_get_keep_play_status_fade_in() -> i32;
    F_AtelGetKeepPlayStatusWhiteInOut => atel_get_keep_play_status_white_in_out() -> i32;
    F_TkCheckSoftWareReset => tk_check_soft_ware_reset() -> i32;
    F_AtelResetScreenFilters => atel_reset_screen_filters();
    F_Atel_ResetTextLanguage => atel_reset_text_language();
    F_AtelResetForSoftReset => atel_reset_for_soft_reset();
    F_AtelResetForGameOver => atel_reset_for_game_over();
    F_Atel_SetPartyMask => atel_set_party_mask();
    F_AtelBattleEndCallback => atel_battle_end_callback(i32, i32, i32, i32) -> i32;
}
