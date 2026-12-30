//! Game init, scene and event-jump control, CD reads and sound data loading (tk_043).
use crate::prelude::*;

// Externals whose names carry their address (func_XXXXXXX) and that have no F_ constant in addr.txt.
const F_FUNC_2058460: u32 = 0x0205_8460;
const F_FUNC_20585B8: u32 = 0x0205_85B8;
const F_FUNC_2058630: u32 = 0x0205_8630;
const F_FUNC_2058698: u32 = 0x0205_8698;
const F_FUNC_2065BA8: u32 = 0x0206_5BA8;
const F_FUNC_20645E0: u32 = 0x0206_45E0;
const F_FUNC_2064640: u32 = 0x0206_4640;

/// Offsets inside `struct SaveData`, the event save block.
mod save_data {
    pub const LOCATION: u32 = 0x0;
    pub const CONTROL10: u32 = 0x10;
    pub const W14: u32 = 0x14;
    pub const SCRIPT_FLAGS: u32 = 0x18;
    pub const PARTY_BACKUP: u32 = 0x20;
    pub const EFFECT_MODE: u32 = 0x28;
    pub const X29: u32 = 0x29;
    pub const RESTORE_EVENT: u32 = 0x2a;
    pub const X2B: u32 = 0x2b;
    pub const LOVE_PARAMS: u32 = 0x2c;
    pub const LOVE_EVENT_BITS: u32 = 0x4c;
    pub const ORDER_AC: u32 = 0xac;
    pub const ITEM_MAP: u32 = 0xb4;
    pub const RESUME: u32 = 0xb8;
    pub const SNAPSHOT: u32 = 0xc0;
    pub const XD0: u32 = 0xd0;
    pub const XD2: u32 = 0xd2;
    pub const XD3: u32 = 0xd3;
    pub const AREA_OVERRIDE: u32 = 0xd4;
    pub const HAS_AREA_OVERRIDE: u32 = 0xd6;
    pub const WATER_BATTLE_EFFECT: u32 = 0xd7;
    pub const BATTLE_END: u32 = 0xe4;
    pub const DISPATCH_ALL_BATTLE_END_SIGNALS: u32 = 0xe8;
    pub const SPHERE_MONITOR: u32 = 0xea;
    pub const TEXT_EC: u32 = 0xec;
    pub const WORDS_10C: u32 = 0x10c;
}

/// Offsets inside `struct AtelEventLocation`.
mod location {
    pub const EVENT_ID: u32 = 0x0;
    pub const PREVIOUS_EVENT_ID: u32 = 0x2;
    pub const MAP: u32 = 0x4;
    pub const PREVIOUS_MAP: u32 = 0x6;
    pub const MAP_PARAM: u32 = 0x8;
    pub const PREVIOUS_MAP_PARAM: u32 = 0xa;
    pub const ENTRY: u32 = 0xc;
    pub const PREVIOUS_ENTRY: u32 = 0xd;
    pub const AREA: u32 = 0xe;
}

/// Offsets inside `struct AtelEventSnapshot`.
mod snapshot {
    pub const EVENT_ID: u32 = 0x0;
    pub const PREVIOUS_EVENT_ID: u32 = 0x2;
    pub const MAP: u32 = 0x4;
    pub const PREVIOUS_MAP: u32 = 0x6;
    pub const MAP_PARAM: u32 = 0x8;
    pub const PREVIOUS_MAP_PARAM: u32 = 0xa;
    pub const ENTRY: u32 = 0xc;
    pub const PREVIOUS_ENTRY: u32 = 0xe;
}

/// Offsets inside `struct AtelPartySnapshot`.
mod party_backup {
    pub const VALID: u32 = 0x0;
    pub const MEMBERS: u32 = 0x1;
    pub const JOINED_MASK: u32 = 0x4;
}

/// Offsets inside the resume and item map structures of `SaveData`.
mod resume {
    pub const ENTRY: u32 = 0x0;
    pub const EVENT_ID: u32 = 0x2;
}

mod item_map {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
}

/// Offsets inside `struct SysVt`, the CD function table.
mod sys_vt {
    pub const READ_FILE: u32 = 0x0;
    pub const F04: u32 = 0x4;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
    pub const F7C: u32 = 0x7c;
    pub const F84: u32 = 0x84;
}

/// Offsets inside `struct DmaChannelRegs`.
mod dma_channel {
    pub const CHCR: u32 = 0x0;
}

pub fn tk_store_lang(c: &mut Ctx) {
    let lang = call::<i32>(c, F_FFXGetLang, &[]);
    c.set_u8(g_TkSavedLang, lang as u8);
}

pub fn tk_get_saved_lang(c: &mut Ctx) -> u8 {
    c.u8(g_TkSavedLang)
}

pub fn tk_set_hdd_error_flag(c: &mut Ctx, v: u8) {
    c.set_u8(g_TkHddErrReported, v);
}

pub fn tk_get_hdd_error_flag(c: &mut Ctx) -> u8 {
    c.u8(g_TkHddErrReported)
}

pub fn tk_get_common_vibrate(_c: &mut Ctx) -> u32 {
    g_TkCommonVibrate
}

pub fn tk_set_tgs(c: &mut Ctx, v: u8) {
    c.set_u8(g_TkTGSFlag, v);
}

pub fn ffx_get_asia_mode_thunk(c: &mut Ctx) {
    let _: u8 = call(c, F_FFXGetAsiaMode, &[]);
}

pub fn tk_get_tgs(c: &mut Ctx) -> u8 {
    c.u8(g_TkTGSFlag)
}

pub fn tk_get_ffx_cofing_adrs(_c: &mut Ctx) -> u32 {
    g_TkFFXConfig
}

pub fn tk_ms_important_set(c: &mut Ctx, a: i32) {
    call::<()>(c, F_MsImportantSet, &[a.into()]);
    let d = a.wrapping_sub(0xA004);
    if (d as u32) < 0x1A {
        call::<()>(c, F_TOSetAlbhedFlg, &[d.into()]);
    }
}

pub fn tk_ms_important_clear(c: &mut Ctx, i: i32) {
    call::<()>(c, F_MsImportantReset, &[i.into()]);
}

pub fn tk_take_first_call_flag(c: &mut Ctx) -> i32 {
    let old = c.u8(g_TkFirstCallFlag);
    c.set_u8(g_TkFirstCallFlag, 0);
    old as i32
}

pub fn tk_get_first_call_flag(c: &mut Ctx) -> u8 {
    c.u8(g_TkFirstCallFlag)
}

pub fn tk_backup_event_jump(c: &mut Ctx, r: u32) {
    let v = c.u16(r + save_data::LOCATION + location::EVENT_ID);
    c.set_u16(r + save_data::SNAPSHOT + snapshot::EVENT_ID, v);
    let v = c.u16(r + save_data::LOCATION + location::PREVIOUS_EVENT_ID);
    c.set_u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_EVENT_ID, v);
    let v = c.u16(r + save_data::LOCATION + location::MAP);
    c.set_u16(r + save_data::SNAPSHOT + snapshot::MAP, v);
    let v = c.u16(r + save_data::LOCATION + location::PREVIOUS_MAP);
    c.set_u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_MAP, v);
    let v = c.u16(r + save_data::LOCATION + location::MAP_PARAM);
    c.set_u16(r + save_data::SNAPSHOT + snapshot::MAP_PARAM, v);
    let v = c.u16(r + save_data::LOCATION + location::PREVIOUS_MAP_PARAM);
    c.set_u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_MAP_PARAM, v);
    let v = c.u8(r + save_data::LOCATION + location::ENTRY) as u16;
    c.set_u16(r + save_data::SNAPSHOT + snapshot::ENTRY, v);
    let v = c.u8(r + save_data::LOCATION + location::PREVIOUS_ENTRY) as u16;
    c.set_u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_ENTRY, v);
}

pub fn tk_set_ev_save_status(c: &mut Ctx, r: u32) {
    c.set_u8(r + save_data::RESTORE_EVENT, 1);
}

pub fn tk_restore_event_jump_map_index(c: &mut Ctx, r: u32) {
    let v = c.u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_EVENT_ID);
    c.set_u16(r + save_data::LOCATION + location::PREVIOUS_EVENT_ID, v);
    let v = c.u8(r + save_data::SNAPSHOT + snapshot::PREVIOUS_ENTRY);
    c.set_u8(r + save_data::LOCATION + location::PREVIOUS_ENTRY, v);
}

pub fn tk_restore_event_jump_prev(c: &mut Ctx, r: u32) {
    let v = c.u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_MAP);
    c.set_u16(r + save_data::LOCATION + location::PREVIOUS_MAP, v);
    let v = c.u16(r + save_data::SNAPSHOT + snapshot::PREVIOUS_MAP_PARAM);
    c.set_u16(r + save_data::LOCATION + location::PREVIOUS_MAP_PARAM, v);
}

pub fn tk_get_battle_music_buffer(_c: &mut Ctx) -> u32 {
    g_TkSqsMusicHeader
}

pub fn tk_get_battle_music_size(c: &mut Ctx) -> i32 {
    c.int(g_TkSqsMusicHeaderSize)
}

pub fn tk_set_vu1_chain_request(c: &mut Ctx, v: u8) {
    c.set_u8(g_TkVU1ChainRequest, v);
}

pub fn tk_get_vu1_chain_request(c: &mut Ctx) -> u8 {
    c.u8(g_TkVU1ChainRequest)
}

pub fn tk_set_output_encount(c: &mut Ctx, v: i32) {
    c.set_u8(g_TkOutputEncount, v as u8);
}

pub fn tk_get_output_encount(c: &mut Ctx) -> u8 {
    c.u8(g_TkOutputEncount)
}

pub fn tk_get_encount_counter_event_start(c: &mut Ctx) -> i32 {
    c.int(g_TkEncountCounterEventStart)
}

pub fn tk_get_event_new_game(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u8(r + save_data::X2B) as i32
}

pub fn tk_set_event_new_game(c: &mut Ctx, v: i32) {
    let r = tk_get_save_event_address(c);
    c.set_u8(r + save_data::X2B, v as u8);
}

pub fn tk_set_debug_menu_status(c: &mut Ctx, v: i32) {
    c.set_u8(g_TkDebugMenuStatus, (v != 0) as u8);
}

pub fn tk_get_debug_menu_status(c: &mut Ctx) -> u8 {
    c.u8(g_TkDebugMenuStatus)
}

pub fn tk_malloc(c: &mut Ctx, size: i32) -> u32 {
    let n = size.wrapping_add(0x7FF) / 0x800;
    let n = n.wrapping_mul(0x800);

    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    call::<u32>(c, F_user_malloc, &[n.into(), 4i32.into(), 0u32.into(), (-1i32).into()])
}

pub fn tk_mem_lock(c: &mut Ctx, _unused: u32) {
    call::<()>(c, F_Sg_MemCheck, &[0i32.into(), g_TkMemCheckFileName.into(), 0x173i32.into()]);
    call::<()>(c, F_Sg_MemCheck, &[1i32.into(), g_TkMemCheckFileName.into(), 0x174i32.into()]);
}

pub fn tk_mem_unlock(c: &mut Ctx, _unused: u32) {
    call::<()>(c, F_Sg_MemCheck, &[0i32.into(), g_TkMemCheckFileName.into(), 0x17Ei32.into()]);
    call::<()>(c, F_Sg_MemCheck, &[1i32.into(), g_TkMemCheckFileName.into(), 0x17Fi32.into()]);
}

pub fn tk_free(c: &mut Ctx, buffer: u32) {
    call::<()>(c, F_user_free, &[buffer.into(), 4i32.into()]);
    call::<()>(c, F_Sg_MemCheck, &[0i32.into(), g_TkMemCheckFileName.into(), 0x18Ei32.into()]);
    call::<()>(c, F_Sg_MemCheck, &[1i32.into(), g_TkMemCheckFileName.into(), 0x18Fi32.into()]);
}

pub fn tk_set_map_group_draw_status(c: &mut Ctx, bit: i32, on: i32) {
    let mut m = call::<i32>(c, F_yiGetDrawMask, &[]) as u32;

    if on != 0 {
        m |= 1u32.wrapping_shl(bit as u32);
    } else {
        m &= !1u32.wrapping_shl(bit as u32);
    }
    call::<()>(c, F_yiSetDrawMask, &[(m as i32).into()]);
}

pub fn tk_get_save_event_address(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_MsGetSaveEventAddress, &[])
}

pub fn tk_set_fade_out(c: &mut Ctx, v: i32) {
    c.set_int(g_TkEventJumpDelay, v);
}

pub fn tk_set_start_map_index(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_TkStartMapId, a);
    c.set_int(g_TkStartMapEventIndex, b);
}

pub fn tk_set_local_start_map_index(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_TkLocalStartMapId, a);
    c.set_int(g_TkLocalStartMapEventIndex, b);
}

pub fn tk_get_start_map_event_id(c: &mut Ctx) -> i32 {
    c.int(g_TkStartMapId)
}

pub fn tk_get_start_map_event_index(c: &mut Ctx) -> i32 {
    c.int(g_TkStartMapEventIndex)
}

pub fn tk_get_local_start_map_event_id(c: &mut Ctx) -> i32 {
    c.int(g_TkLocalStartMapId)
}

pub fn tk_get_local_start_map_event_index(c: &mut Ctx) -> i32 {
    c.int(g_TkLocalStartMapEventIndex)
}

pub fn tk_parse_start_map_text(c: &mut Ctx, text: u32) {
    with_stack(c, 0x1200, |c, base| {
        let name = base;
        let tok = base + 0x200;
        let mut p = tok;
        let mut col: i32 = 0;
        let mut val1: i32 = -1;
        let mut val2: i32 = 0;
        let mut active = true;
        let mut s = text;

        c.set_u8(name, 0);
        if call::<u32>(c, F_Sg_GetUserName, &[]) == 0 {
            return;
        }
        loop {
            let ch = c.u8(s);
            s = s.wrapping_add(1);
            if ch == b'\t' || ch == b' ' || ch == b'\r' || ch == b'\n' || ch == 0x1A || ch == 0 {
                if p != tok {
                    c.set_u8(p, 0);
                    match col {
                        0 => {
                            call::<u32>(c, F_strcpy, &[name.into(), tok.into()]);
                        }
                        1 => {
                            val1 = call::<i32>(c, F_atoi, &[tok.into()]);
                        }
                        2 => {
                            val2 = call::<i32>(c, F_atoi, &[tok.into()]);
                        }
                        _ => {}
                    }
                    col += 1;
                }
                p = tok;
                c.set_u8(tok, 0);
                if ch == b'\r' || ch == b'\n' || ch == 0x1A || ch == 0 {
                    if active {
                        let user = call::<u32>(c, F_Sg_GetUserName, &[]);
                        if call::<i32>(c, F_strcmp, &[name.into(), user.into()]) == 0 && val1 >= 0 {
                            tk_set_local_start_map_index(c, val1, val2);
                        }
                    }
                    active = true;
                    val2 = 0;
                    val1 = -1;
                    col = 0;
                    p = tok;
                    if ch == 0x1A {
                        break;
                    }
                    if ch == 0 {
                        break;
                    }
                }
            } else {
                if ch == b'#' {
                    active = false;
                }
                if active {
                    c.set_u8(p, ch);
                    p = p.wrapping_add(1);
                }
            }
        }
    });
}

pub fn tk_load_start_map_file(c: &mut Ctx) {
    let handle = call::<i32>(c, F_FUNC_2058460, &[g_TkStartMapFilePath.into()]);

    if handle >= 0 {
        let size = call::<i32>(c, F_FUNC_2058630, &[handle.into()]);
        let capacity = size.wrapping_add(4);
        let buffer = tk_malloc(c, capacity);

        call::<u32>(c, F_memset, &[buffer.into(), 0i32.into(), capacity.into()]);
        call::<()>(c, F_FUNC_20585B8, &[handle.into(), buffer.into(), size.into()]);
        call::<()>(c, F_FUNC_2058698, &[handle.into()]);
        tk_parse_start_map_text(c, buffer);
        tk_free(c, buffer);
    }
}

pub fn func_00124b50(c: &mut Ctx) -> i32 {
    c.int(g_TkCtrlStepDone)
}

pub fn tk_set_event_jump_map_no(c: &mut Ctx, a: i32, b: i32) {
    let r = tk_get_save_event_address(c);

    let v = c.u16(r + save_data::LOCATION + location::MAP);
    c.set_u16(r + save_data::LOCATION + location::PREVIOUS_MAP, v);
    let v = c.u16(r + save_data::LOCATION + location::MAP_PARAM);
    c.set_u16(r + save_data::LOCATION + location::PREVIOUS_MAP_PARAM, v);
    if c.u8(r + save_data::RESTORE_EVENT) != 0 {
        tk_restore_event_jump_prev(c, r);
    }
    c.set_u16(r + save_data::LOCATION + location::MAP_PARAM, b as u16);
    c.set_u16(r + save_data::LOCATION + location::MAP, a as u16);
    c.set_u8(r + save_data::RESTORE_EVENT, 0);
}

pub fn tk_get_last_event_jump_id(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u16(r + save_data::LOCATION + location::PREVIOUS_EVENT_ID) as i32
}

pub fn tk_get_last_event_jump_map_no(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u16(r + save_data::LOCATION + location::PREVIOUS_MAP) as i32
}

pub fn tk_get_last_event_jump_map_id_no(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u16(r + save_data::LOCATION + location::PREVIOUS_MAP_PARAM) as i32
}

pub fn tk_get_last_event_jump_index(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u8(r + save_data::LOCATION + location::PREVIOUS_ENTRY) as i32
}

pub fn tk_get_now_event_jump_id(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u16(r + save_data::LOCATION + location::EVENT_ID) as i32
}

pub fn tk_get_now_event_jump_map_no(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u16(r + save_data::LOCATION + location::MAP) as i32
}

pub fn tk_get_now_event_jump_map_id_no(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u16(r + save_data::LOCATION + location::MAP_PARAM) as i32
}

pub fn tk_get_now_event_jump_index(c: &mut Ctx) -> i32 {
    let r = tk_get_save_event_address(c);
    c.u8(r + save_data::LOCATION + location::ENTRY) as i32
}

pub fn tk_set_event_jump(c: &mut Ctx, mut a: i32, mut b: i32) {
    let r = tk_get_save_event_address(c);
    let old_a = a;

    if old_a < 0 {
        b = c.u16(r + save_data::RESUME + resume::ENTRY) as i32;
        a = c.u16(r + save_data::RESUME + resume::EVENT_ID) as i32;
        c.set_u16(r + save_data::RESUME + resume::ENTRY, 0);
    }
    let v = c.u8(r + save_data::LOCATION + location::ENTRY);
    c.set_u8(r + save_data::LOCATION + location::PREVIOUS_ENTRY, v);
    let v = c.u16(r + save_data::LOCATION + location::EVENT_ID);
    c.set_u16(r + save_data::LOCATION + location::PREVIOUS_EVENT_ID, v);
    c.set_u16(r + save_data::LOCATION + location::EVENT_ID, a as u16);
    c.set_u8(r + save_data::LOCATION + location::ENTRY, b as u8);
    if old_a < 0 {
        tk_restore_event_jump_map_index(c, r);
    }
    c.set_int(g_TkEventJumpRequest, 1);
}

pub fn tk_jump_to_resume_event(c: &mut Ctx) {
    c.set_int(g_TkEventJumpDelay, 0);
    tk_set_event_jump(c, -1, 0);
    c.set_int(g_TkSceneActive, 0);
}

pub fn tk_change_own_priority(c: &mut Ctx, prio: i32) {
    let tid = call::<i32>(c, F_GetThreadId, &[]);
    call::<()>(c, F_ChangeThreadPriority, &[tid.into(), prio.into()]);
}

pub fn tk_remove_scene(c: &mut Ctx) {
    if c.int(g_TkSceneActive) != 0 {
        call::<()>(c, F_TOInitSceneMessageWindow, &[]);
        call::<()>(c, F_AtelEventRemove, &[]);
        c.set_int(g_TkSceneActive, 0);
    }
}

pub fn math_round_up(_c: &mut Ctx, buffer: u32, alignment: u32) -> u32 {
    let addr = buffer;
    let q = if alignment == 0 {
        // MIPS divu by zero: quotient all ones.
        u32::MAX
    } else {
        addr.wrapping_add(alignment).wrapping_sub(1) / alignment
    };
    q.wrapping_mul(alignment)
}

pub fn tk_setup_scene(c: &mut Ctx, v: i32) {
    call::<()>(c, F_MsCameraInit, &[]);
    call::<()>(c, F_TOAllCloseMessageWindow, &[]);
    call::<()>(c, F_TOInitSceneMessageWindow, &[]);
    tk_remove_scene(c);
    call::<()>(c, F_AtelEventSetUp, &[v.into()]);
    c.set_int(g_TkEventJumpRequest, 0);
    c.set_int(g_TkSceneActive, 1);
    c.set_int(g_TkEventJumpDelay, 0);
    let n = call::<i32>(c, F_MsGetSaveBattleCount, &[]);
    c.set_int(g_TkEncountCounterEventStart, n);
}

pub fn func_00124e70(c: &mut Ctx) {
    call::<()>(c, F_func_0014E6F8, &[]);
    c.set_int(g_TkCtrlStepDone, 1);
}

pub fn func_00124e98(_c: &mut Ctx) -> i32 {
    0
}

pub fn tk_ctrl(c: &mut Ctx) {
    if c.int(g_TkEventJumpRequest) != 0 {
        if c.int(g_TkEventJumpDelay) <= 0 {
            let r = tk_get_save_event_address(c);
            let ev = c.u16(r + save_data::LOCATION + location::EVENT_ID) as i32;
            tk_setup_scene(c, ev);
        } else {
            let d = c.int(g_TkEventJumpDelay).wrapping_sub(1);
            c.set_int(g_TkEventJumpDelay, d);
        }
    }
    call::<()>(c, F_Atel_EventFrame, &[]);
    c.set_int(g_TkCtrlStepDone, 0);
    func_00124e70(c);
    call::<()>(c, F_Atel_TkCtrlHookStub, &[1i32.into()]);
    call::<()>(c, F_TkSndUpdate2, &[]);
}

pub fn tk_vu1_sync_path(c: &mut Ctx) {
    tk_gs_sync_path(c, 0, 0);
}

pub fn tk_send_vu1_chain_if_requested(c: &mut Ctx) {
    call::<()>(c, F_func_0014E7F8, &[]);
    let r = call::<u32>(c, F_FUNC_2065BA8, &[0i32.into(), 0i32.into(), 0i32.into()]);
    if tk_get_vu1_chain_request(c) != 0 {
        call::<()>(c, F_TkVU1SendChain, &[r.into()]);
        tk_gs_sync_path(c, 0, 0);
    }
    tk_set_vu1_chain_request(c, 0);
}

pub fn tk_draw_no_trans(c: &mut Ctx) {
    call::<()>(c, F_AtelDrawNoTrans, &[]);
    call::<()>(c, F_TkSndUpdate2, &[]);
}

pub fn tk_gs_sync_path(c: &mut Ctx, a: i32, b: u16) -> i32 {
    call::<i32>(c, F_sceGsSyncPath, &[a.into(), b.into()])
}

pub fn tk_draw_debug(_c: &mut Ctx) {}

pub fn atel_draw_semi_trans_thunk(c: &mut Ctx) {
    call::<()>(c, F_AtelDrawSemiTrans, &[]);
}

pub fn func_00125018(_c: &mut Ctx) {}

pub fn func_00125020(_c: &mut Ctx) {}

pub fn tk_init_pad_and_event_jump(c: &mut Ctx) {
    call::<()>(c, F_TkInitPadStub, &[]);
    call::<()>(c, F_Pad_InitWorks, &[]);
    tk_jump_to_resume_event(c);
    c.set_int(g_TkCtrlStepDone, 1);
}

pub fn pad_init_works_thunk(c: &mut Ctx) {
    call::<()>(c, F_Pad_InitWorks, &[]);
}

pub fn func_00125068(c: &mut Ctx) {
    pad_init_works_thunk(c);
    tk_init_pad_and_event_jump(c);
}

pub fn tk_remove(c: &mut Ctx) {
    call::<()>(c, F_AtelRemoveTotal, &[]);
    call::<()>(c, F_func_002D9188, &[]);
    call::<()>(c, F_Pad_PortClose, &[(-1i32).into(), 0i32.into()]);
    call::<()>(c, F_TkTermThreads, &[]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_FUNC_2064640, &[]);
    }
    call::<i32>(c, F_scePadEnd, &[]);
    tk_change_own_priority(c, 0);
    call::<()>(c, F_TOTermNop, &[]);
}

pub fn tk_cd_read_with_malloc(c: &mut Ctx, a: i32, b: i32) -> u32 {
    let api = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(api + sys_vt::F10);
    call::<i16>(c, f10, &[a.into()]);
    let f14 = c.word(api + sys_vt::F14);
    let size = call::<i32>(c, f14, &[b.into()]);
    let buffer = tk_malloc(c, size);
    for k in 0..4u32 {
        c.set_u8(buffer + k, 0);
    }
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let read_file = c.word(api + sys_vt::READ_FILE);
    call::<i32>(c, read_file, &[b.into(), buffer.into(), 0u32.into(), 0u32.into()]);
    let f8 = c.word(api + sys_vt::F8);
    call::<i32>(c, f8, &[0i32.into()]);
    buffer
}

pub fn tk_cd_read_with_malloc_with_message(c: &mut Ctx, a: i32, b: i32) -> u32 {
    let api = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(api + sys_vt::F10);
    call::<i16>(c, f10, &[a.into()]);
    let f14 = c.word(api + sys_vt::F14);
    let size = call::<i32>(c, f14, &[b.into()]);
    call::<()>(c, F_AtelPs2DebugString, &[g_TkCdReadMsgEventMalloc.into()]);
    let buffer = tk_malloc(c, size);
    call::<()>(c, F_AtelPs2DebugString, &[g_TkCdReadMsgEventMallocDone.into()]);
    for k in 0..4u32 {
        c.set_u8(buffer + k, 0);
    }
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<()>(c, F_AtelPs2DebugString, &[g_TkCdReadMsgEventRead.into()]);
    let read_file = c.word(api + sys_vt::READ_FILE);
    call::<i32>(c, read_file, &[b.into(), buffer.into(), 0u32.into(), 0u32.into()]);
    call::<()>(c, F_AtelPs2DebugString, &[g_TkCdReadMsgEventReadSync.into()]);
    let f8 = c.word(api + sys_vt::F8);
    call::<i32>(c, f8, &[0i32.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    buffer
}

pub fn tk_cd_read(c: &mut Ctx, a: i32, b: i32, buffer: u32) {
    let api = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(api + sys_vt::F10);
    call::<i16>(c, f10, &[a.into()]);
    let f14 = c.word(api + sys_vt::F14);
    call::<i32>(c, f14, &[b.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let read_file = c.word(api + sys_vt::READ_FILE);
    call::<i32>(c, read_file, &[b.into(), buffer.into(), 0u32.into(), 0u32.into()]);
    let f8 = c.word(api + sys_vt::F8);
    call::<i32>(c, f8, &[0i32.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
}

pub fn tk_cd_read_nb(c: &mut Ctx, group: i32, file: i32, dest: u32) {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(vt + sys_vt::F10);
    call::<i16>(c, f10, &[group.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let read_file = c.word(vt + sys_vt::READ_FILE);
    call::<i32>(c, read_file, &[file.into(), dest.into(), 0u32.into(), 0u32.into()]);
}

pub fn tk_cd_read_sync(c: &mut Ctx, v: i32) -> i32 {
    let api = call::<u32>(c, F_GetCD, &[]);
    let f8 = c.word(api + sys_vt::F8);
    call::<i32>(c, f8, &[v.into()])
}

pub fn tk_cd_read_with_malloc2(c: &mut Ctx, a: i32, b: i32, minimum: i32) -> u32 {
    let api = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(api + sys_vt::F10);
    call::<i16>(c, f10, &[a.into()]);
    let f14 = c.word(api + sys_vt::F14);
    let size = call::<i32>(c, f14, &[b.into()]);
    let n = if size >= minimum { size } else { minimum };
    let buffer = tk_malloc(c, n);
    for k in 0..4u32 {
        c.set_u8(buffer + k, 0);
    }
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let read_file = c.word(api + sys_vt::READ_FILE);
    call::<i32>(c, read_file, &[b.into(), buffer.into(), 0u32.into(), 0u32.into()]);
    let f8 = c.word(api + sys_vt::F8);
    call::<i32>(c, f8, &[0i32.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    buffer
}

pub fn tk_cd_size(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(vt + sys_vt::F10);
    call::<i16>(c, f10, &[a.into()]);
    let f14 = c.word(vt + sys_vt::F14);
    call::<i32>(c, f14, &[b.into()])
}

pub fn tk_load_map_info(c: &mut Ctx) {
    let info = tk_cd_read_with_malloc(c, 0x18, 4);
    c.set_word(g_TkMapInfo, info);
}

pub fn func_001254e0(_c: &mut Ctx) {}

pub fn tk_config_set_byte_c(c: &mut Ctx, v: i32) {
    let cfg = tk_get_ffx_cofing_adrs(c);
    c.set_u8(cfg + 0xC, v as u8);
}

pub fn tk_reset_cycle_counter(c: &mut Ctx) {
    c.set_int(g_TkCycleCounter, 0);
}

pub fn tk_step_cycle_counter(c: &mut Ctx) {
    let n = c.int(g_TkCycleStepCount).wrapping_add(1);
    c.set_int(g_TkCycleStepCount, n);
    let cc = c.int(g_TkCycleCounter);
    if cc < 0x14C {
        c.set_int(g_TkCycleCounter, cc.wrapping_add(0x14));
    } else {
        c.set_int(g_TkCycleCounter, 0);
    }
}

pub fn tk_print_msg_stub(_c: &mut Ctx, _msg: u32) {}

pub fn tk_load_stream_dvd_pos_table(c: &mut Ctx) {
    let old = c.word(g_SndStreamDVDPosTable);
    if old != 0 {
        tk_free(c, old);
    }
    let table = tk_cd_read_with_malloc2(c, 0x19, 0, 0x8000);
    c.set_word(g_SndStreamDVDPosTable, table);
}

pub fn tk_init_work(c: &mut Ctx) {
    tk_reset_cycle_counter(c);
    c.set_int(g_TkCycleStepCount, 0);
    call::<()>(c, F_TkInitWorkStub, &[]);
    call::<()>(c, F_TkInitControlerWork, &[]);
    call::<()>(c, F_TkInitSyncV, &[]);
    c.set_u8(g_TkDebugMenuStatus, 1);
    c.set_u8(g_TkOutputEncount, 0);
    c.set_word(g_SndStreamDVDPosTable, 0);
    tk_set_hdd_error_flag(c, 0);
    tk_set_event_new_game(c, 0);
    tk_set_vu1_chain_request(c, 0);
    let save = tk_get_save_event_address(c);
    let flags = c.word(save + save_data::CONTROL10);
    c.set_word(save + save_data::CONTROL10, (flags | 0x0200_0000) & !0x0400_0000);
}

pub fn tk_init_start_map(c: &mut Ctx) {
    if tk_get_tgs(c) != 0 {
        // Local copy of the three disc-info pointers, as the C struct copy.
        with_stack(c, 12, |c, info| {
            for k in 0..3u32 {
                let v = c.word(g_TkDemoDiscInfo + k * 4);
                c.set_word(info + k * 4, v);
            }
            if c.i8(g_FFXPcFlag) == 0 {
                let a0 = c.word(info);
                call::<i32>(c, F_printf, &[g_TkDiscInfoDebugFmt0.into(), a0.into()]);
                let a1 = c.word(info + 4);
                call::<i32>(c, F_printf, &[g_TkDiscInfoDebugFmt1.into(), a1.into()]);
                let a2 = c.word(info + 8);
                call::<i32>(c, F_printf, &[g_TkDiscInfoDebugFmt2.into(), a2.into()]);
                call::<()>(c, F_file_offset_get, &[info.into()]);
            }
        });
    }
    call::<()>(c, F_CdSetInitStandbyFlag, &[0i32.into()]);
    call::<()>(c, F_sa_cd_callback_init, &[0i32.into()]);
    tk_set_start_map_index(c, 0x17, 0);
    tk_set_local_start_map_index(c, 0x17, 0);
    c.set_word(g_TkMapInfo, 0);
}

pub fn tk_init_scene_send_shout_stream(c: &mut Ctx) {
    tk_print_msg_stub(c, g_TkMsgShout1);
    let size = tk_cd_size(c, 0x18, 5);
    let buffer = tk_cd_read_with_malloc(c, 0x18, 5);
    tk_print_msg_stub(c, g_TkMsgShout2);
    call::<()>(c, F_SndStandbyShoutStream, &[buffer.into(), size.into()]);
    tk_print_msg_stub(c, g_TkMsgShout3);
    call::<i32>(c, F_SndDataSendSync, &[1i32.into()]);
    if buffer != 0 {
        tk_free(c, buffer);
    }
    tk_print_msg_stub(c, g_TkMsgShout4);
}

pub fn tk_init_scene_load_battle_music_header(c: &mut Ctx) {
    tk_print_msg_stub(c, g_TkMsgBattleMusic1);
    let r = tk_cd_size(c, 0x26, 0x10);
    tk_print_msg_stub(c, g_TkMsgBattleMusic2);
    let buffer = tk_get_battle_music_buffer(c);
    tk_cd_read(c, 0x26, 0x10, buffer);
    c.set_int(g_TkSqsMusicHeaderSize, r);
}

pub fn tk_init_scene_load_shout_stream(c: &mut Ctx) {
    tk_print_msg_stub(c, g_TkMsgSndSaveInit);
    tk_cd_size(c, 0x18, 0);
    let buffer = tk_cd_read_with_malloc(c, 0x18, 0);
    tk_print_msg_stub(c, g_TkMsgSndBlock);
    call::<()>(c, F_SqsSeBlockDataSend, &[buffer.into()]);
    tk_print_msg_stub(c, g_TkMsgSndBlock1);
    call::<i32>(c, F_SndDataSendSync, &[1i32.into()]);
    call::<i32>(c, F_SqsReportStandbyStatus, &[1i32.into()]);
    tk_print_msg_stub(c, g_TkMsgSendSyncDone);
    tk_free(c, buffer);
}

pub fn tk_init_scene_snd_save_standby(c: &mut Ctx) {
    tk_print_msg_stub(c, g_TkMsgSndSaveStb);
    for i in 0..0x62i32 {
        call::<()>(c, F_SqsSeBlockWaveLoad, &[i.into(), 1i32.into()]);
        call::<i32>(c, F_SqsReportStandbyStatus, &[1i32.into()]);
    }
    tk_print_msg_stub(c, g_TkMsgSndSaveStbDone);
}

/// Reads an optional buffer: (buffer, size), zero when not loaded.
fn tk_load_optional_buffer(c: &mut Ctx, id: i32, load: i32) -> (u32, i32) {
    if load != 0 {
        let buf = tk_cd_read_with_malloc(c, id, 1);
        let size = tk_cd_size(c, id, 1);
        (buf, size)
    } else {
        (0, 0)
    }
}

pub fn tk_sqs_load_wave_info(c: &mut Ctx, load: i32) {
    if c.i8(g_FFXPcFlag) == 0 {
        tk_print_msg_stub(c, g_TkMsgInitWaveInfoReadFile);
        let (buf, size) = tk_load_optional_buffer(c, 0x2C, load);
        tk_print_msg_stub(c, g_TkMsgInitWaveRegistWave);
        let cd = call::<u32>(c, F_GetCD, &[]);
        let f10 = c.word(cd + sys_vt::F10);
        call::<i16>(c, f10, &[0x2Ci32.into()]);
        let f04 = c.word(cd + sys_vt::F04);
        let addr = call::<i32>(c, f04, &[0i32.into()]);
        tk_print_msg_stub(c, g_TkMsgInitWaveTransToIop);
        call::<()>(c, F_SqsInitWaveInfo, &[buf.into(), size.into(), addr.into()]);
        tk_print_msg_stub(c, g_TkMsgInitWaveTransDone);
        if buf != 0 {
            tk_free(c, buf);
        }
    }
}

pub fn tk_sqs_load_info(c: &mut Ctx, load: i32) {
    if c.i8(g_FFXPcFlag) == 0 {
        tk_print_msg_stub(c, g_TkMsgMusicInfoReadFile);
        let (buf, size) = tk_load_optional_buffer(c, 0x2D, load);
        let cd = call::<u32>(c, F_GetCD, &[]);
        let f10 = c.word(cd + sys_vt::F10);
        call::<i16>(c, f10, &[0x2Di32.into()]);
        let f04 = c.word(cd + sys_vt::F04);
        let addr = call::<i32>(c, f04, &[0i32.into()]);
        tk_print_msg_stub(c, g_TkMsgMusicInfoTransToIop);
        call::<()>(c, F_SqsInitMusicInfo, &[buf.into(), size.into(), addr.into()]);
        tk_print_msg_stub(c, g_TkMsgMusicInfoTransDone);
        if buf != 0 {
            tk_free(c, buf);
        }
    }
}

pub fn tk_init_sound_data(c: &mut Ctx) {
    tk_print_msg_stub(c, g_TkMsgSndInit);
    call::<()>(c, F_SndInitWork, &[]);
    tk_print_msg_stub(c, g_TkMsgWaveInfo);
    tk_sqs_load_wave_info(c, 1);
    tk_print_msg_stub(c, g_TkMsgWaveWithSet);
    call::<()>(c, F_SndSortCommonWaveWithSet, &[0u32.into()]);
    tk_print_msg_stub(c, g_TkMsgSoundSave);
    tk_init_scene_load_shout_stream(c);
    tk_print_msg_stub(c, g_TkMsgSoundSave2);
    tk_init_scene_snd_save_standby(c);
    tk_print_msg_stub(c, g_TkMsgMusicInfo);
    tk_sqs_load_info(c, 1);
    tk_print_msg_stub(c, g_TkMsgShout);
    tk_init_scene_send_shout_stream(c);
    tk_print_msg_stub(c, g_TkMsgBattle);
    tk_init_scene_load_battle_music_header(c);
}

pub fn tk_refresh_hdd_mode(c: &mut Ctx) {
    let mut s = g_TkHddModeEmptyString;
    if c.i8(g_HddMode) != 0 {
        s = call::<u32>(c, F_get_hdd_name, &[0x2Ci32.into()]);
    }
    call::<()>(c, F_SqsInitWaveInfoHdd, &[s.into()]);
    s = g_TkHddModeEmptyString;
    if c.i8(g_HddMode) != 0 {
        s = call::<u32>(c, F_get_hdd_name, &[0x2Di32.into()]);
    }
    call::<()>(c, F_SqsInitMusicInfoHdd, &[s.into()]);
}

pub fn tk_sqs_load_wave_info_no_read(c: &mut Ctx) {
    tk_sqs_load_wave_info(c, 0);
}

pub fn tk_sqs_load_wave_info_no_read_thunk(c: &mut Ctx) {
    tk_sqs_load_wave_info_no_read(c);
}

pub fn tk_init_save_work(c: &mut Ctx) {
    let s = tk_get_save_event_address(c);

    c.set_u16(s + save_data::LOCATION + location::EVENT_ID, 0);
    c.set_u8(s + save_data::LOCATION + location::ENTRY, 0);
    c.set_u16(s + save_data::LOCATION + location::MAP, 0xFFFF);
    c.set_u16(s + save_data::LOCATION + location::PREVIOUS_EVENT_ID, 0);
    c.set_u16(s + save_data::LOCATION + location::PREVIOUS_MAP, 0xFFFF);
    c.set_u8(s + save_data::LOCATION + location::PREVIOUS_ENTRY, 0);
    c.set_u16(s + save_data::LOCATION + location::AREA, 0);
    // control10 bitfields: hi (bits 27-31) = 0, b25 = 1, b26 = 0.
    let f = c.word(s + save_data::CONTROL10);
    c.set_word(s + save_data::CONTROL10, f & 0x07FF_FFFF);
    let f = c.word(s + save_data::CONTROL10);
    c.set_word(s + save_data::CONTROL10, f | 0x0200_0000);
    let f = c.word(s + save_data::CONTROL10);
    c.set_word(s + save_data::CONTROL10, f & !0x0400_0000);
    c.set_int(s + save_data::W14, 0);
    c.set_int(s + save_data::SCRIPT_FLAGS, 0);
    c.set_int(s + save_data::SCRIPT_FLAGS + 4, 0);
    c.set_u8(s + save_data::XD2, 0);
    c.set_u8(s + save_data::XD3, 0);
    c.set_u16(s + save_data::AREA_OVERRIDE, 0);
    c.set_u8(s + save_data::HAS_AREA_OVERRIDE, 0);
    c.set_u8(s + save_data::WATER_BATTLE_EFFECT, 0);
    for i in 0..0x38u32 {
        c.set_int(s + save_data::WORDS_10C + i * 4, 0);
    }
    for i in 0..8u32 {
        c.set_int(s + save_data::LOVE_PARAMS + i * 4, 0);
    }
    for i in 0..20u32 {
        c.set_word(s + save_data::LOVE_EVENT_BITS + i * 4, 0);
    }
    for i in 0..8u32 {
        c.set_u8(s + save_data::ORDER_AC + i, i as u8);
    }
    c.set_u8(s + save_data::RESTORE_EVENT, 0);
    c.set_u16(s + save_data::RESUME + resume::ENTRY, 0);
    c.set_u16(s + save_data::RESUME + resume::EVENT_ID, 0);
    c.set_u16(s + save_data::ITEM_MAP + item_map::X, 0);
    c.set_u16(s + save_data::ITEM_MAP + item_map::Y, 0);
    c.set_u8(s + save_data::PARTY_BACKUP + party_backup::VALID, 0);
    c.set_u8(s + save_data::PARTY_BACKUP + party_backup::MEMBERS, 0xFF);
    c.set_u8(s + save_data::PARTY_BACKUP + party_backup::MEMBERS + 1, 0xFF);
    c.set_u8(s + save_data::PARTY_BACKUP + party_backup::MEMBERS + 2, 0xFF);
    c.set_u8(s + save_data::XD0, 2);
    c.set_int(s + save_data::PARTY_BACKUP + party_backup::JOINED_MASK, 0);
    c.set_u8(s + save_data::EFFECT_MODE, 0);
    c.set_u8(s + save_data::X29, 0);
    c.set_u8(s + save_data::X2B, 0);
    c.set_int(s + save_data::BATTLE_END, 0);
    c.set_u16(s + save_data::DISPATCH_ALL_BATTLE_END_SIGNALS, 0);
    c.set_u16(s + save_data::SPHERE_MONITOR, 0);
    c.set_u8(s + save_data::TEXT_EC, 0);
    call::<()>(c, F_AtelInitSaveWork, &[]);
    call::<()>(c, F_TkRefreshSoundMode, &[]);
    if call::<i32>(c, F_TkGetAsiaMode, &[]) != 0 {
        call::<()>(c, F_MsSetSaveConfigEnglish, &[1i32.into()]);
    }
}

pub fn math_exp_ease_lookup(c: &mut Ctx, i: i32) -> u16 {
    let idx = (i / 64).wrapping_mul(2) as u32;
    c.u16(g_MathExpEaseTable.wrapping_add(idx))
}

pub fn math_exp_ease_lookup_reverse(c: &mut Ctx, a: i32) -> i32 {
    let idx = 0x1000i32.wrapping_sub(a) / 64;
    c.u16(g_MathExpEaseTable.wrapping_add(idx.wrapping_mul(2) as u32)) as i32
}

pub fn math_init_exp_ease_table(c: &mut Ctx) {
    let mut p = g_MathExpEaseTable + 64 * 2;
    let mut v: i32 = 0x1000;
    c.set_u16(p, v as u16);
    for _ in 0..64 {
        p = p.wrapping_sub(2);
        c.set_u16(p, v as u16);
        v = v.wrapping_mul(9) / 10;
    }
    p = p.wrapping_sub(2);
    c.set_u16(p, 0);
}

pub fn tk_load_vibrate(c: &mut Ctx) {
    tk_cd_read(c, 0x18, 8, g_TkCommonVibrate);
}

pub fn tk_load_vibrate_thunk(c: &mut Ctx) {
    tk_load_vibrate(c);
}

pub fn tk_init(c: &mut Ctx) {
    tk_change_own_priority(c, 0x20);
    tk_init_work(c);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_FUNC_20645E0, &[]);
        call::<()>(c, F_TkInitDeci2, &[]);
    }
    call::<()>(c, F_TkInitThreads, &[]);
    tk_init_pad_and_event_jump(c);
    call::<()>(c, F_TkOpenControler, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_TkOpenControler, &[1i32.into(), 0i32.into()]);
    call::<()>(c, F_TkInitMc, &[]);
    call::<i32>(c, F_TkSyncV, &[2i32.into()]);
    let cfg0 = tk_get_ffx_cofing_adrs(c);
    call::<u32>(c, F_memset, &[cfg0.into(), 0i32.into(), 0x40i32.into()]);
    {
        let cfg = tk_get_ffx_cofing_adrs(c);
        let hdd = c.i8(g_HddMode) as u8;

        c.set_u8(cfg + 0xF, 1);
        c.set_u8(cfg + 0xE, hdd);
        c.set_u8(cfg + 0x10, 1);
        for i in 0..8u32 {
            c.set_u8(cfg + 0x11 + i, 0);
        }
        let v = c.u8(cfg + 0x11);
        c.set_u8(cfg + 0x11, v | 2);
        let v = c.u8(cfg + 0x13);
        c.set_u8(cfg + 0x13, v | 0x20);
        let v = c.u8(cfg + 0x17);
        c.set_u8(cfg + 0x17, v | 2);
        let v = c.u8(cfg + 0x14);
        c.set_u8(cfg + 0x14, v | 0xA);
    }
    {
        let cfg = tk_get_ffx_cofing_adrs(c);
        let d = c.i8(cfg + 0xD) as i32;
        call::<()>(c, F_SndClearMusicMute, &[d.into()]);
        let e = c.u8(cfg + 0xE);
        c.set_u8(g_HddMode, e);
    }
    tk_init_start_map(c);
    call::<()>(c, F_read_thread_init, &[]);
    if c.i8(g_FFXPcFlag) == 0 {
        call::<()>(c, F_printf_cut, &[]);
    }
    let cd = call::<u32>(c, F_GetCD, &[]);
    let cfg = tk_get_ffx_cofing_adrs(c);
    let f7c = c.word(cd + sys_vt::F7C);
    let a = c.i8(cfg + 0xA) as i32;
    call::<()>(c, f7c, &[a.into()]);
    let f84 = c.word(cd + sys_vt::F84);
    let b = c.i8(cfg + 0xF) as i32;
    call::<()>(c, f84, &[b.into()]);
    tk_print_msg_stub(c, g_TkMsgMapInfo);
    tk_load_map_info(c);
    tk_print_msg_stub(c, g_TkMsgToInit);
    call::<()>(c, F_TOInit, &[]);
    func_001254e0(c);
    tk_print_msg_stub(c, g_TkMsgAtelInit);
    call::<()>(c, F_AtelInitTotal, &[]);
    tk_print_msg_stub(c, g_TkMsgEvJmp);
    math_init_exp_ease_table(c);
    let lang = call::<i32>(c, F_FFXGetLang, &[]);
    if lang < 7 && lang > 0 {
        call::<i32>(c, F_SsSetProjectBase, &[g_SndProjectBasePathUs.into()]);
    }
    let mode = call::<i32>(c, F_FFXGetVideoMode, &[]);
    match mode {
        0 => call::<()>(c, F_SndSetCycleMode, &[0i32.into()]),
        1 => call::<()>(c, F_SndSetCycleMode, &[1i32.into()]),
        _ => {}
    }
    tk_print_msg_stub(c, g_TkMsgInitSound);
    tk_init_sound_data(c);
    tk_print_msg_stub(c, g_TkMsgInitVoice);
    tk_load_stream_dvd_pos_table(c);
    tk_print_msg_stub(c, g_TkMsgHdd);
    tk_refresh_hdd_mode(c);
    tk_print_msg_stub(c, g_TkMsgVibrate);
    tk_load_vibrate_thunk(c);
    tk_print_msg_stub(c, g_TkMsgAbMap);
    call::<()>(c, F_eiAbmLoad, &[]);
    tk_print_msg_stub(c, g_TkMsgMenuIcon);
    call::<()>(c, F_TkInitMenuIconNop, &[]);
    tk_store_lang(c);
    tk_print_msg_stub(c, g_TkMsgTkInitDone);
}

game! {
    F_TkStoreLang => tk_store_lang();
    F_TkGetSavedLang => tk_get_saved_lang() -> u8;
    F_TkSetHddErrorFlag => tk_set_hdd_error_flag(u8);
    F_TkGetHddErrorFlag => tk_get_hdd_error_flag() -> u8;
    F_TkGetCommonVibrate => tk_get_common_vibrate() -> u32;
    F_TkSetTGS => tk_set_tgs(u8);
    F_FFXGetAsiaMode_thunk => ffx_get_asia_mode_thunk();
    F_TkGetTGS => tk_get_tgs() -> u8;
    F_TkGetFFXCofingAdrs => tk_get_ffx_cofing_adrs() -> u32;
    F_TkMsImportantSet => tk_ms_important_set(i32);
    F_TkMsImportantClear => tk_ms_important_clear(i32);
    F_TkTakeFirstCallFlag => tk_take_first_call_flag() -> i32;
    F_TkGetFirstCallFlag => tk_get_first_call_flag() -> u8;
    F_TkBackupEventJump => tk_backup_event_jump(u32);
    F_TkSetEvSaveStatus => tk_set_ev_save_status(u32);
    F_TkRestoreEventJumpMapIndex => tk_restore_event_jump_map_index(u32);
    F_TkRestoreEventJumpPrev => tk_restore_event_jump_prev(u32);
    F_TkGetBattleMusicBuffer => tk_get_battle_music_buffer() -> u32;
    F_TkGetBattleMusicSize => tk_get_battle_music_size() -> i32;
    F_TkSetVU1ChainRequest => tk_set_vu1_chain_request(u8);
    F_TkGetVU1ChainRequest => tk_get_vu1_chain_request() -> u8;
    F_TkSetOutputEncount => tk_set_output_encount(i32);
    F_TkGetOutputEncount => tk_get_output_encount() -> u8;
    F_TkGetEncountCounterEventStart => tk_get_encount_counter_event_start() -> i32;
    F_TkGetEventNewGame => tk_get_event_new_game() -> i32;
    F_TkSetEventNewGame => tk_set_event_new_game(i32);
    F_TkSetDebugMenuStatus => tk_set_debug_menu_status(i32);
    F_TkGetDebugMenuStatus => tk_get_debug_menu_status() -> u8;
    F_TkMalloc => tk_malloc(i32) -> u32;
    F_TkMemLock => tk_mem_lock(u32);
    F_TkMemUnlock => tk_mem_unlock(u32);
    F_TkFree => tk_free(u32);
    F_TkSetMapGroupDrawStatus => tk_set_map_group_draw_status(i32, i32);
    F_TkGetSaveEventAddress => tk_get_save_event_address() -> u32;
    F_TkSetFadeOut => tk_set_fade_out(i32);
    F_TkSetStartMapIndex => tk_set_start_map_index(i32, i32);
    F_TkSetLocalStartMapIndex => tk_set_local_start_map_index(i32, i32);
    F_TkGetStartMapEventId => tk_get_start_map_event_id() -> i32;
    F_TkGetStartMapEventIndex => tk_get_start_map_event_index() -> i32;
    F_TkGetLocalStartMapEventId => tk_get_local_start_map_event_id() -> i32;
    F_TkGetLocalStartMapEventIndex => tk_get_local_start_map_event_index() -> i32;
    F_TkParseStartMapText => tk_parse_start_map_text(u32);
    F_TkLoadStartMapFile => tk_load_start_map_file();
    F_func_00124B50 => func_00124b50() -> i32;
    F_TkSetEventJumpMapNo => tk_set_event_jump_map_no(i32, i32);
    F_TkGetLastEventJumpId => tk_get_last_event_jump_id() -> i32;
    F_TkGetLastEventJumpMapNo => tk_get_last_event_jump_map_no() -> i32;
    F_TkGetLastEventJumpMapIdNo => tk_get_last_event_jump_map_id_no() -> i32;
    F_TkGetLastEventJumpIndex => tk_get_last_event_jump_index() -> i32;
    F_TkGetNowEventJumpId => tk_get_now_event_jump_id() -> i32;
    F_TkGetNowEventJumpMapNo => tk_get_now_event_jump_map_no() -> i32;
    F_TkGetNowEventJumpMapIdNo => tk_get_now_event_jump_map_id_no() -> i32;
    F_TkGetNowEventJumpIndex => tk_get_now_event_jump_index() -> i32;
    F_TkSetEventJump => tk_set_event_jump(i32, i32);
    F_TkJumpToResumeEvent => tk_jump_to_resume_event();
    F_TkChangeOwnPriority => tk_change_own_priority(i32);
    F_TkRemoveScene => tk_remove_scene();
    F_Math_RoundUp => math_round_up(u32, u32) -> u32;
    F_TkSetupScene => tk_setup_scene(i32);
    F_func_00124E70 => func_00124e70();
    F_func_00124E98 => func_00124e98() -> i32;
    F_TkCtrl => tk_ctrl();
    F_TkVU1SyncPath => tk_vu1_sync_path();
    F_TkSendVU1ChainIfRequested => tk_send_vu1_chain_if_requested();
    F_TkDrawNoTrans => tk_draw_no_trans();
    F_TkGsSyncPath => tk_gs_sync_path(i32, u16) -> i32;
    F_TkDrawDebug => tk_draw_debug();
    F_AtelDrawSemiTrans_thunk => atel_draw_semi_trans_thunk();
    F_func_00125018 => func_00125018();
    F_func_00125020 => func_00125020();
    F_TkInitPadAndEventJump => tk_init_pad_and_event_jump();
    F_Pad_InitWorks_thunk => pad_init_works_thunk();
    F_func_00125068 => func_00125068();
    F_TkRemove => tk_remove();
    F_TkCdReadWithMalloc => tk_cd_read_with_malloc(i32, i32) -> u32;
    F_TkCdReadWithMallocWithMessage => tk_cd_read_with_malloc_with_message(i32, i32) -> u32;
    F_TkCdRead => tk_cd_read(i32, i32, u32);
    F_TkCdReadNB => tk_cd_read_nb(i32, i32, u32);
    F_TkCdReadSync => tk_cd_read_sync(i32) -> i32;
    F_TkCdReadWithMalloc2 => tk_cd_read_with_malloc2(i32, i32, i32) -> u32;
    F_TkCdSize => tk_cd_size(i32, i32) -> i32;
    F_TkLoadMapInfo => tk_load_map_info();
    F_func_001254E0 => func_001254e0();
    F_TkConfig_SetByteC => tk_config_set_byte_c(i32);
    F_TkResetCycleCounter => tk_reset_cycle_counter();
    F_TkStepCycleCounter => tk_step_cycle_counter();
    F_TkPrintMsgStub => tk_print_msg_stub(u32);
    F_TkLoadStreamDVDPosTable => tk_load_stream_dvd_pos_table();
    F_TkInitWork => tk_init_work();
    F_TkInitStartMap => tk_init_start_map();
    F_TkInitScene_SendShoutStream => tk_init_scene_send_shout_stream();
    F_TkInitScene_LoadBattleMusicHeader => tk_init_scene_load_battle_music_header();
    F_TkInitScene_LoadShoutStream => tk_init_scene_load_shout_stream();
    F_TkInitScene_SndSaveStandby => tk_init_scene_snd_save_standby();
    F_TkSqsLoadWaveInfo => tk_sqs_load_wave_info(i32);
    F_TkSqsLoadInfo => tk_sqs_load_info(i32);
    F_TkInitSoundData => tk_init_sound_data();
    F_TkRefreshHDDMode => tk_refresh_hdd_mode();
    F_TkSqsLoadWaveInfoNoRead => tk_sqs_load_wave_info_no_read();
    F_TkSqsLoadWaveInfoNoRead_thunk => tk_sqs_load_wave_info_no_read_thunk();
    F_TkInitSaveWork => tk_init_save_work();
    F_Math_ExpEaseLookup => math_exp_ease_lookup(i32) -> u16;
    F_Math_ExpEaseLookupReverse => math_exp_ease_lookup_reverse(i32) -> i32;
    F_Math_InitExpEaseTable => math_init_exp_ease_table();
    F_TkLoadVibrate => tk_load_vibrate();
    F_TkLoadVibrate_thunk => tk_load_vibrate_thunk();
    F_TkInit => tk_init();
}
