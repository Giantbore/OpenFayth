//! ATEL event helpers: separate sound loads and transfers, guide map data, actor positions and bindings, save-data flags, music, effects and particles.
use crate::prelude::*;

mod ctrl {
    pub const FLAGS: u32 = 0x0;
    pub const SCRIPT: u32 = 0x48;
    pub const ACTIVE_FRAMES: u32 = 0x1f4;
}

mod actor {
    pub const HDR: u32 = 0x00;
    pub const ID: u32 = 0x2e;
    pub const SLOT_IDX: u32 = 0x32;
    pub const FLAGS34: u32 = 0x34;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_ID: u32 = 0xa8;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const GUIDE_MAP_FLAGS_OVERRIDE: u32 = 0xbc;
    pub const CHARACTERS: u32 = 0xaf4;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
    pub const PARTICLES: u32 = 0xb18;
}

mod actor_hdr {
    pub const TYPE: u32 = 0x0;
}

mod particle {
    pub const ID_AND_FLAGS: u32 = 0x0;
    pub const TARGET: u32 = 0x2;
    pub const X: u32 = 0x4;
    pub const Y: u32 = 0x8;
    pub const Z: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod state {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const PITCH: u32 = 0x30;
    pub const YAW: u32 = 0x34;
    pub const ROLL: u32 = 0x38;
    pub const LINE_END_X: u32 = 0x30;
    pub const LINE_END_Y: u32 = 0x34;
    pub const LINE_END_Z: u32 = 0x38;
}

mod save {
    pub const PARTY_VALID: u32 = 0x20;
    pub const PARTY_MEMBERS: u32 = 0x21;
    pub const JOINED_MASK: u32 = 0x24;
    pub const EFFECT_MODE: u32 = 0x28;
    pub const ALTERNATE_PORTRAIT: u32 = 0xd1;
    pub const WATER_BATTLE_EFFECT: u32 = 0xd7;
    pub const SPHERE_MONITOR: u32 = 0xea;
    pub const STORY_PROGRESS: u32 = 0xbec;
}

mod save_menu {
    pub const OPTIONS_FLAGS: u32 = 0x0;
}

mod sep_load {
    pub const SIZE: u32 = 0x8;
    pub const ID: u32 = 0x0;
    pub const FLAGS: u32 = 0x4;
}

mod sound_table {
    pub const COUNT: u32 = 0x0;
    pub const RECORDS: u32 = 0x4;
    pub const RECORD_SIZE: u32 = 0x3c;
}

mod sound_record {
    pub const PARAMS: u32 = 0x0;
    pub const WORK: u32 = 0x18;
    pub const PARAM: u32 = 0x1c;
}

mod foot_table {
    pub const COUNT: u32 = 0x0;
    pub const ROWS: u32 = 0x4;
    pub const ROW_SIZE: u32 = 0x10;
}

const ATEL_BIND_CHARACTER: u8 = 1;
const ATEL_BIND_GROUP: u8 = 4;
const ATEL_BIND_DOBJ: u8 = 5;
const ATEL_PARTICLE_SLOTS: u32 = 4;
const ATEL_PARTICLE_HAS_POSITION: u32 = 0x8000;

fn cur(c: &Ctx) -> u32 {
    c.word(g_AtelCurCtrlWork)
}

fn cur_flags(c: &Ctx) -> u32 {
    c.word(cur(c))
}

fn cur_script(c: &Ctx) -> u32 {
    c.word(cur(c) + ctrl::SCRIPT)
}

fn save_data(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_TkGetSaveEventAddress, &[])
}

fn save_menu(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_MsGetSaveMenu, &[])
}

fn particle_at(a: u32, slot: u32) -> u32 {
    a + actor::PARTICLES + slot * particle::SIZE
}

pub fn atel_queue_sep_loads(c: &mut Ctx, p: u32) {
    let n = call::<i32>(c, F_Atel_BinTableCount, &[p.into()]);
    call::<()>(c, F_AtelClearSepQueue, &[]);
    let mut i = 0i32;
    while i < c.int(g_AtelSepLoadCount) {
        let entry = g_AtelSepLoads + (i as u32) * sep_load::SIZE;
        let flags = c.int(entry + sep_load::FLAGS);
        let id = c.int(entry + sep_load::ID);
        if (flags & 0x8000) != 0 {
            let mut found = false;
            for j in 0..n {
                if call::<i32>(c, F_Atel_BinTableEntryA, &[p.into(), j.into()]) == id {
                    found = true;
                    break;
                }
            }
            if !found {
                let arg: i32 = if (flags & 0x2000) != 0 { 0x78 } else { 0xF0 };
                let v: i32 = if (flags & 0x4000) != 0 { 0x168 } else { arg };
                let entry_id = c.int(entry + sep_load::ID);
                call::<()>(c, F_AtelPushSepQueue, &[entry_id.into(), v.into()]);
                let f = c.int(entry + sep_load::FLAGS);
                c.set_int(entry + sep_load::FLAGS, f & !0x8000);
            }
        }
        i += 1;
    }
}

pub fn atel_trans_sep_group(c: &mut Ctx, p: u32, hdr: u32, sep_only: i32, idx: i32, flag: i32) -> i32 {
    let mut ret = 0;
    let saved_idx = idx;
    let mut idx = idx;
    let mut flag = flag;
    while call::<i32>(c, F_SndSyncTrans, &[0i32.into()]) != 0 {
        call::<i32>(c, F_TkSyncV, &[0i32.into()]);
        call::<()>(c, F_TkSndUpdate2, &[]);
    }
    if idx < 0 {
        atel_queue_sep_loads(c, p);
    } else {
        flag = 1;
    }
    if hdr == 0 {
        return 0;
    }
    let mut q = hdr;
    let w0 = c.int(q);
    q = q.wrapping_add(4);
    if ((w0 as u32) & 0xC000_0000) != 0 && w0 >= 0 {
        let mut data = q.wrapping_add(0x1c);
        let mut size = w0 & 0x3FFF_FFFF;
        while idx > 0 {
            data = data.wrapping_add(size as u32);
            idx -= 1;
            size = c.int(q);
            q = q.wrapping_add(4);
        }
        if size != 0 {
            ret = 1;
            if flag != 0 && sep_only != 0 {
                call::<()>(c, F_SndSepTransSepOnly, &[data.into(), size.into()]);
            } else {
                call::<()>(c, F_SndSepTransNonblock, &[data.into(), size.into()]);
            }
        }
    }
    if saved_idx >= 0 {
        call::<()>(c, F_AtelSetSepGroup, &[saved_idx.into()]);
    }
    ret
}

pub fn atel_snd_trans_sep_spk_data_group(c: &mut Ctx, a: u32, b: u32, idx: i32) -> i32 {
    let r = atel_trans_sep_group(c, a, b, 1, idx, 0);
    call::<i32>(c, F_SndSyncTrans, &[1i32.into()]);
    r
}

pub fn atel_clear_sep_load_count(c: &mut Ctx) {
    c.set_int(g_AtelSepLoadCount, 0);
}

pub fn atel_add_sep_load(c: &mut Ctx, id: i32, flags: i32) -> i32 {
    let mut res = 1;
    if c.int(g_AtelSepLoadCount) < 8 {
        let mut i = 0i32;
        while i < c.int(g_AtelSepLoadCount) {
            if c.int(g_AtelSepLoads + (i as u32) * sep_load::SIZE + sep_load::ID) == id {
                return -1;
            }
            i += 1;
        }
        let f = if (flags & 0x7E0000) == 0 { flags | 0x10000 } else { flags };
        let mask = call::<i32>(c, F_AtelGetSepGroupMask, &[]);
        if (f & mask.wrapping_shl(16)) != 0 {
            let idx = c.int(g_AtelSepLoadCount);
            let entry = g_AtelSepLoads + (idx as u32) * sep_load::SIZE;
            c.set_int(entry + sep_load::ID, id);
            c.set_int(entry + sep_load::FLAGS, flags | 0x8000);
            res = 0;
            c.set_int(g_AtelSepLoadCount, idx + 1);
        } else {
            res = 1;
        }
    }
    res
}

pub fn atel_get_hyouka_menu_enable(c: &mut Ctx) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let mut enable = ((cur_flags(c) >> 12) & 1) as i32;
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        enable = 0;
    }
    if call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 {
        enable = 0;
    } else if (cur_flags(c) & 0x8720_0403) != 3 {
        enable = 0;
    }
    if call::<i32>(c, F_SndIsReadStatus, &[]) != 0 || call::<i32>(c, F_MovieIsActive, &[]) != 0 {
        enable = 0;
    }
    if atel_get_overlay_status(c) == 1 {
        enable = 0;
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    enable
}

pub fn atel_debug_set_hyouka_menu_disable(c: &mut Ctx, v: i32) {
    if c.i8(ffx_debugmode) != 0 {
        let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
        let on = (v != 0) as u32;
        let ctrl_work = cur(c);
        let w = c.word(ctrl_work);
        c.set_word(ctrl_work, (w & !0x0020_0000) | (on << 21));
        call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    }
}

pub fn atel_set_move_hokan_mode(c: &mut Ctx, a: u32, v: i32) {
    let binding = c.u8(a + actor::BINDING_TYPE);
    if binding == ATEL_BIND_CHARACTER {
        let chr = c.word(a + actor::CHARACTER);
        if chr != 0 {
            call::<i32>(c, F_Ch_EnRotHokan, &[chr.into(), v.into()]);
        }
    }
}

pub fn atel_get_actor_start_pos(c: &mut Ctx, id: i32, px: u32, py: u32, pz: u32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let x = c.float(st + state::X);
    let y = c.float(st + state::Y);
    let z = c.float(st + state::Z);
    c.set_float(px, x);
    c.set_float(py, y);
    c.set_float(pz, z);
}

pub fn atel_get_actor_end_pos(c: &mut Ctx, id: i32, px: u32, py: u32, pz: u32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let ty = c.u8(c.word(a) + actor_hdr::TYPE);
    if ty == 2 || ty == 5 {
        let x = c.float(st + state::LINE_END_X);
        let y = c.float(st + state::LINE_END_Y);
        let z = c.float(st + state::LINE_END_Z);
        c.set_float(px, x);
        c.set_float(py, y);
        c.set_float(pz, z);
    } else {
        let x = c.float(st + state::X);
        let y = c.float(st + state::Y);
        let z = c.float(st + state::Z);
        c.set_float(px, x);
        c.set_float(py, y);
        c.set_float(pz, z);
    }
}

pub fn script_get_worker_pos(c: &mut Ctx, id: i32, px: u32, py: u32, pz: u32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let ty = c.u8(c.word(a) + actor_hdr::TYPE);
    if ty == 2 || ty == 5 {
        let sx = c.float(st + state::X);
        let lx = c.float(st + state::LINE_END_X);
        let x = fmul(fadd(sx, lx), 0.5);
        let sy = c.float(st + state::Y);
        let ly = c.float(st + state::LINE_END_Y);
        let y = fmul(fadd(sy, ly), 0.5);
        let sz = c.float(st + state::Z);
        let lz = c.float(st + state::LINE_END_Z);
        let z = fmul(fadd(sz, lz), 0.5);
        c.set_float(px, x);
        c.set_float(py, y);
        c.set_float(pz, z);
    } else {
        let x = c.float(st + state::X);
        let y = c.float(st + state::Y);
        let z = c.float(st + state::Z);
        c.set_float(px, x);
        c.set_float(py, y);
        c.set_float(pz, z);
    }
}

pub fn atel_get_guide_map_ang(c: &mut Ctx) -> f32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let v: f32 = if (cur_flags(c) & 1) != 0 && cur_script(c) != 0 {
        let script = cur_script(c);
        call::<f32>(c, F_AtelGetBinHdrExpandGuideAng, &[script.into()])
    } else {
        0.0
    };
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    v
}

pub fn atel_get_guide_map_ang_ex(c: &mut Ctx, i: i32) -> f32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let v: f32 = if (cur_flags(c) & 1) != 0 && cur_script(c) != 0 {
        let script = cur_script(c);
        call::<f32>(c, F_Atel_GetBinHdrFloat, &[script.into(), i.into()])
    } else {
        0.0
    };
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    v
}

pub fn atel_get_guide_map_actor_number(c: &mut Ctx) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let mut var = 0;
    if (cur_flags(c) & 1) != 0 {
        let temp = cur_script(c);
        if temp != 0 {
            var = call::<i32>(c, F_AtelGetBinHdrGuideActorCount, &[temp.into()]);
        }
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    var
}

pub fn atel_get_gide_map_actor_number(c: &mut Ctx) -> i32 {
    atel_get_guide_map_actor_number(c)
}

pub fn atel_get_guide_map_actor_info(c: &mut Ctx, idx: i32, out: u32) -> i32 {
    let mut res = 0;
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    if (cur_flags(c) & 1) != 0 && cur_script(c) != 0 && out != 0 {
        let count = call::<i32>(c, F_AtelGetBinHdrGuideActorCount, &[cur_script(c).into()]);
        if idx < count {
            let id = call::<i32>(c, F_AtelGetBinHdrGuideActorId, &[cur_script(c).into(), idx.into()]);
            let mut flags = call::<i32>(c, F_AtelGetBinHdrGuideActorFlags, &[cur_script(c).into(), idx.into()]);
            let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
            res = ((c.word(a + actor::FLAGS34) >> 27) & 1) as i32;
            c.set_int(out, id);
            let override_flags = c.int(a + actor::GUIDE_MAP_FLAGS_OVERRIDE);
            if override_flags < 0 {
                flags = override_flags & 0x7FFF_FFFF;
            }
            if (cur_flags(c) & 0x0080_0000) != 0 {
                let top = call::<i32>(c, F_AtelEventGetNowCtrlTopId, &[]);
                if id == top {
                    flags |= 0x800;
                }
            }
            c.set_int(out + 4, flags);
            let aid = c.u16(a + actor::ID) as i32;
            script_get_worker_pos(c, aid, out + 8, out + 12, out + 16);
            let ty = c.u8(c.word(a) + actor_hdr::TYPE);
            match ty {
                2 | 3 | 5 | 6 => c.set_float(out + 0x14, 0.0),
                _ => {
                    let dir = call::<f32>(c, F_AtelGetRotYawFromID, &[aid.into()]);
                    c.set_float(out + 0x14, dir);
                }
            }
        } else {
            c.set_int(out, 0);
            c.set_int(out + 4, 0);
            c.set_float(out + 8, 0.0);
            c.set_float(out + 12, 0.0);
            c.set_float(out + 16, 0.0);
            c.set_float(out + 0x14, 0.0);
        }
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    res
}

pub fn atel_get_gide_map_actor_info(c: &mut Ctx, idx: i32, out: u32) -> i32 {
    atel_get_guide_map_actor_info(c, idx, out)
}

fn set_guide_map_flag(c: &mut Ctx, v: i32, shift: u32) -> i32 {
    let on = (v != 0) as u32;
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let s = cur(c);
    let w = c.word(s);
    c.set_word(s, (w & !(1u32 << shift)) | (on << shift));
    let prev = ((w >> shift) & 1) as i32;
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    prev
}

pub fn atel_set_guide_map_draw_bliz_flag(c: &mut Ctx, v: i32) -> i32 {
    set_guide_map_flag(c, v, 29)
}

pub fn atel_set_guide_map_draw_flag(c: &mut Ctx, v: i32) -> i32 {
    set_guide_map_flag(c, v, 30)
}

pub fn atel_set_guide_map_force_draw_flag(c: &mut Ctx, v: i32) -> i32 {
    set_guide_map_flag(c, v, 27)
}

fn register_foot_bank(c: &mut Ctx, p: u32, kind: i32, ch0: i32, ch1: i32, ch2: i32, ch3: i32) {
    for slot in 0..16i32 {
        let table = call::<u32>(c, F_AtelGetBinHdrExpandSoundFoot, &[p.into(), kind.into(), slot.into()]);
        if table != 0 {
            let count = c.int(table + foot_table::COUNT);
            for i in 0..count {
                let row = table + foot_table::ROWS + (i as u32) * foot_table::ROW_SIZE;
                let s0 = c.int(row);
                call::<()>(c, F_SndSetFootSep, &[ch0.into(), slot.into(), i.into(), s0.into()]);
                let s1 = c.int(row + 4);
                call::<()>(c, F_SndSetFootSep, &[ch1.into(), slot.into(), i.into(), s1.into()]);
                if ch2 != 4 || i == 0 {
                    let s2 = c.int(row + 8);
                    call::<()>(c, F_SndSetFootSep, &[ch2.into(), slot.into(), i.into(), s2.into()]);
                }
                let s3 = c.int(row + 12);
                call::<()>(c, F_SndSetFootSep, &[ch3.into(), slot.into(), i.into(), s3.into()]);
            }
        }
    }
}

pub fn atel_event_regist_foot_info(c: &mut Ctx, p: u32) {
    register_foot_bank(c, p, 0, 0, 1, 4, 5);
    register_foot_bank(c, p, 1, 2, 3, 6, 7);
    register_foot_bank(c, p, 2, 8, 9, 4, 13);
    register_foot_bank(c, p, 3, 10, 11, 14, 15);
}

pub fn atel_show_water_fps(c: &mut Ctx, on: i32) {
    for k in 0..4u32 {
        let id = c.int(g_AtelMCFPInWater + k * 4);
        if id >= 0 {
            if on != 0 {
                call::<()>(c, F_pppFpIDon, &[id.into()]);
                call::<()>(c, F_pppFpIDdispOn, &[id.into()]);
            } else {
                call::<()>(c, F_pppFpIDdispOff, &[id.into()]);
            }
        }
    }
}

pub fn atel_kick_bg_seps_on_flag(c: &mut Ctx, p: u32, on: i32) {
    let n = call::<i32>(c, F_Atel_BinTableCount, &[p.into()]);
    for i in 0..n {
        let id = call::<i32>(c, F_Atel_BinTableEntryA, &[p.into(), i.into()]);
        let flags = call::<i32>(c, F_Atel_BinTableEntryB, &[p.into(), i.into()]);
        if (flags & 2) != 0 {
            let mut play = 0;
            if (cur_flags(c) & 0x80000) != 0 && c.word(cur(c) + ctrl::ACTIVE_FRAMES) >= 4 {
                if (flags & 0x100) != 0 {
                    play = if on != 0 { play } else { 1 };
                }
                if (flags & 0x200) != 0 {
                    play = if on != 0 { 1 } else { play };
                }
            }
            if (flags & 0x80) != 0 {
                if on != 0 {
                    play = 1;
                    if (flags & 0x40) == 0 {
                        call::<i32>(c, F_AtelScaleSepFadeFrames, &[0x7Fi32.into()]);
                    }
                } else {
                    call::<()>(c, F_SndSepStop, &[id.into()]);
                }
            } else if play == 0 {
                let vol: i32 = if on != 0 { 0x3F } else { 0x7F };
                if (flags & 0x40) == 0 {
                    call::<()>(c, F_SndSepVolumeTranslate, &[id.into(), 0xCi32.into(), vol.into()]);
                }
            }
            if play != 0 {
                call::<()>(c, F_SndSepPlay, &[id.into(), 0x3Fi32.into(), 0x7Fi32.into()]);
            }
        }
    }
}

pub fn atel_set_event_water_flag(c: &mut Ctx, v: i32) {
    let r = save_data(c);
    let cur_mode = c.u8(r + save::EFFECT_MODE) as i32;
    if v != cur_mode {
        c.set_u8(r + save::EFFECT_MODE, v as u8);
        if cur_script(c) != 0 {
            let script = cur_script(c);
            atel_kick_bg_seps_on_flag(c, script, v);
        }
        atel_show_water_fps(c, v);
    }
}

pub fn atel_exec_event_sound(c: &mut Ctx) {
    let table1 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    call::<()>(c, F_AtelClearCameraMatrixFlag, &[]);
    let flags = cur_flags(c);
    if (flags & 1) != 0 && cur_script(c) != 0 {
        if (flags & 0x0300_0008) == 8 && call::<i32>(c, F_MsBattleCheck_thunk, &[]) == 0 {
            let script = cur_script(c);
            let table = call::<u32>(c, F_AtelGetBinHdrSoundTable, &[script.into()]);
            let context = c.int(cur(c) + ctrl::ACTIVE_FRAMES);
            if table != 0 {
                let mut i = 0i32;
                while i < c.int(table + sound_table::COUNT) {
                    let record = table + sound_table::RECORDS + (i as u32) * sound_table::RECORD_SIZE;
                    c.set_word(record + sound_record::PARAM, record);
                    call::<()>(
                        c,
                        F_Snd3dFootRequest,
                        &[(record + sound_record::WORK).into(), 0i32.into(), context.into()],
                    );
                    i += 1;
                }
            }
            let flags_after = cur_flags(c);
            let mode = if (flags_after & 0x40000) != 0 {
                ((flags_after >> 0x11) & 1) as i32
            } else {
                call::<i32>(c, F_AtelGetInWater, &[])
            };
            atel_set_event_water_flag(c, mode);
        }
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[table1.into()]);
}

pub fn atel_push_member(c: &mut Ctx) -> i32 {
    let r = save_data(c);
    let prev = c.u8(r + save::PARTY_VALID);
    with_stack(c, 12, |c, member| {
        call::<()>(
            c,
            F_MsGetSavePartyMember,
            &[member.into(), (member + 4).into(), (member + 8).into()],
        );
        for k in 0..3u32 {
            let v = c.int(member + 4 * k);
            c.set_u8(r + save::PARTY_MEMBERS + k, v as u8);
        }
    });
    c.set_int(r + save::JOINED_MASK, 0);
    for i in 0..7i32 {
        let j = call::<i32>(c, F_MsGetSavePlyJoin, &[i.into()]);
        if j == 1 {
            let m = c.int(r + save::JOINED_MASK);
            c.set_int(r + save::JOINED_MASK, m | (j << i));
        }
    }
    c.set_u8(r + save::PARTY_VALID, 1);
    prev as i32
}

pub fn atel_pop_member(c: &mut Ctx) -> i32 {
    let r = save_data(c);
    let prev = c.u8(r + save::PARTY_VALID) as i32;
    if prev != 0 {
        for i in 0..7i32 {
            let mask = c.int(r + save::JOINED_MASK);
            if ((mask >> i) & 1) != 0 {
                call::<()>(c, F_MsSetSavePlyJoin, &[i.into(), 1i32.into()]);
            } else {
                call::<()>(c, F_MsSetSavePlyJoin, &[i.into(), 0i32.into()]);
            }
        }
        let mut member = [0i32; 3];
        for k in 0..3usize {
            member[k] = c.u8(r + save::PARTY_MEMBERS + k as u32) as i32;
        }
        call::<()>(
            c,
            F_MsSetSavePartyMember,
            &[member[0].into(), member[1].into(), member[2].into()],
        );
    }
    c.set_u8(r + save::PARTY_VALID, 0);
    prev
}

pub fn atel_is_party_backup_valid(c: &mut Ctx) -> u8 {
    let r = save_data(c);
    c.u8(r + save::PARTY_VALID)
}

pub fn atel_event_get_motion_index(_c: &mut Ctx, a: i32, b: i32) -> i32 {
    a.wrapping_mul(18).wrapping_add(b).wrapping_add(3)
}

pub fn atel_set_bind_object(c: &mut Ctx, a: u32) {
    let state_ptr = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let mode = c.u8(a + actor::BINDING_TYPE);
    let bind_id = c.u16(a + actor::BINDING_ID) as u32;
    with_stack(c, 32, |c, p| {
        let input = p;
        let output = p + 16;
        let pitch = c.float(state_ptr + state::PITCH);
        c.set_float(input, pitch);
        let yaw = c.float(state_ptr + state::YAW);
        c.set_float(input + 4, yaw);
        let roll = c.float(state_ptr + state::ROLL);
        c.set_float(input + 8, roll);
        c.set_float(input + 12, 0.0);
        let x = c.float(state_ptr + state::X);
        c.set_float(output, x);
        let y = c.float(state_ptr + state::Y);
        c.set_float(output + 4, y);
        let z = c.float(state_ptr + state::Z);
        c.set_float(output + 8, z);
        c.set_float(output + 12, 1.0);
        if mode == ATEL_BIND_GROUP {
            call::<()>(c, F_yiSetRotTransGroup, &[(bind_id as i32).into(), input.into(), output.into()]);
        } else if mode == ATEL_BIND_DOBJ {
            call::<()>(c, F_yiSetRotTransDObj, &[bind_id.into(), input.into(), output.into()]);
        }
    });
}

pub fn atel_check_event_effect_start(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    match call::<i8>(c, F_MsEventEffectGetStat, &[]) {
        0 | 1 | 6 => r = 0,
        3 => {
            call::<i32>(c, F_MsEventEffectStart, &[id.into()]);
            r = 0;
        }
        5 => {
            call::<()>(c, F_AtelSetEffectState, &[0i32.into()]);
            r = 5;
        }
        _ => {}
    }
    r
}

pub fn atel_effect_end_poll(c: &mut Ctx, id: i32) -> i32 {
    let _ = id;
    let mut r = 0;
    match call::<i8>(c, F_MsEventEffectGetStat, &[]) {
        0 | 6 => {
            r = 5;
            atel_set_overlay_status(c, 4);
        }
        1 | 3 | 5 => r = 0,
        _ => {}
    }
    r
}

pub fn atel_effect_idle_poll(c: &mut Ctx, id: i32) -> i32 {
    let _ = id;
    let mut r = 0;
    match call::<i8>(c, F_MsEventEffectGetStat, &[]) {
        0 => r = 5,
        1 | 3 | 5 | 6 => r = 0,
        _ => {}
    }
    r
}

pub fn atel_bind_fp(c: &mut Ctx, a: u32, id: i32, target: i32) {
    if c.u8(c.word(a) + actor_hdr::TYPE) == 1 {
        for i in 0..ATEL_PARTICLE_SLOTS {
            let slot = particle_at(a, i);
            let id_and_flags = c.u16(slot + particle::ID_AND_FLAGS);
            if (id_and_flags as u32 & !ATEL_PARTICLE_HAS_POSITION) == 0 {
                c.set_u16(slot + particle::TARGET, target as u16);
                c.set_u16(slot + particle::ID_AND_FLAGS, id_and_flags | (id as u16));
                match c.u8(a + actor::BINDING_TYPE) {
                    ATEL_BIND_CHARACTER => {
                        let chr = c.word(a + actor::CHARACTER);
                        if chr != 0 {
                            call::<()>(c, F_pppFpSetStickChr, &[id.into(), chr.into(), target.into()]);
                        }
                        return;
                    }
                    ATEL_BIND_DOBJ => {
                        call::<()>(c, F_pppFpSetStickMapDObj, &[id.into(), target.into()]);
                        return;
                    }
                    ATEL_BIND_GROUP => {
                        call::<()>(c, F_pppFpSetStickMap, &[id.into(), target.into()]);
                        return;
                    }
                    _ => return,
                }
            }
        }
    }
}

pub fn atel_bind_fp_pos(c: &mut Ctx, a: u32, id: i32, x: f32, y: f32, z: f32) {
    if c.u8(c.word(a) + actor_hdr::TYPE) == 1 {
        for slot_index in 0..ATEL_PARTICLE_SLOTS {
            let slot = particle_at(a, slot_index);
            let id_and_flags = c.u16(slot + particle::ID_AND_FLAGS);
            if (id_and_flags as i32 & 0x7FFF) == id {
                c.set_float(slot + particle::X, x);
                c.set_float(slot + particle::Y, y);
                c.set_float(slot + particle::Z, z);
                c.set_u16(slot + particle::ID_AND_FLAGS, id_and_flags | (ATEL_PARTICLE_HAS_POSITION as u16));
                with_stack(c, 16, |c, vec| {
                    c.set_float(vec, x);
                    c.set_float(vec + 4, y);
                    c.set_float(vec + 8, z);
                    c.set_float(vec + 12, 1.0);
                    call::<()>(c, F_pppFpSetStickPos, &[id.into(), vec.into()]);
                });
            }
        }
    }
}

pub fn atel_bind_fp_off(c: &mut Ctx, a: u32, id: i32) {
    if c.u8(c.word(a) + actor_hdr::TYPE) == 1 {
        if id == 0 {
            for i in 0..ATEL_PARTICLE_SLOTS {
                let slot = particle_at(a, i);
                if (c.u16(slot + particle::ID_AND_FLAGS) as u32 & !ATEL_PARTICLE_HAS_POSITION) != 0 {
                    c.set_u16(slot + particle::ID_AND_FLAGS, 0);
                    call::<()>(c, F_pppFpResetStick, &[id.into()]);
                }
            }
            return;
        }
        for i in 0..ATEL_PARTICLE_SLOTS {
            let slot = particle_at(a, i);
            if (c.u16(slot + particle::ID_AND_FLAGS) as u32 & !ATEL_PARTICLE_HAS_POSITION) == id as u32 {
                c.set_u16(slot + particle::ID_AND_FLAGS, 0);
                call::<()>(c, F_pppFpResetStick, &[id.into()]);
            }
        }
    }
}

pub fn tk_ch_patch_m160(c: &mut Ctx, chr: u32, v: i32) {
    if chr != 0 {
        if v != 0 {
            call::<i8>(c, F_Ch_ModelSetHide, &[chr.into(), 1i32.into(), 1i32.into()]);
            call::<i8>(c, F_Ch_ModelSetHide, &[chr.into(), 2i32.into(), 0i32.into()]);
        } else {
            call::<i8>(c, F_Ch_ModelSetHide, &[chr.into(), 1i32.into(), 0i32.into()]);
            call::<i8>(c, F_Ch_ModelSetHide, &[chr.into(), 2i32.into(), 1i32.into()]);
        }
    }
}

pub fn tk_ch_set_battle_chr_num(c: &mut Ctx, a: u32) {
    if c.word(a + actor::CHARACTER) != 0 {
        let mut v = c.int(a + actor::BOUND_PC_ID);
        if v == -1 {
            v = 0xFF;
        }
        let chr = c.word(a + actor::CHARACTER);
        call::<()>(c, F_Ch_SetBattleChrNum, &[chr.into(), v.into()]);
    }
}

pub fn tk_ch_allocate(c: &mut Ctx, id: i32) -> u32 {
    let chr = call::<u32>(c, F_Ch_Allocate, &[id.into()]);
    call::<()>(c, F_ChN_ReadSystemMGRP, &[id.into(), 0i32.into()]);
    if chr != 0 && id == 3 {
        tk_ch_patch_m160(c, chr, 1);
    }
    chr
}

pub fn tk_ch_allocate2(c: &mut Ctx, id: i32, v: i32) -> u32 {
    let chr = call::<u32>(c, F_Ch_Allocate2, &[id.into(), v.into()]);
    call::<()>(c, F_ChN_ReadSystemMGRP, &[id.into(), 0i32.into()]);
    if chr != 0 && id == 3 {
        tk_ch_patch_m160(c, chr, 1);
    }
    chr
}

pub fn tk_ch_bind_to_elem(c: &mut Ctx, a: i32, b: u32, target: u32, d: i32, e: i32) {
    if a == 7 {
        if target != 0 {
            if e == 0 {
                call::<i8>(c, F_Ch_ModelSetHide, &[target.into(), 1i32.into(), 1i32.into()]);
            }
        }
    }
    call::<()>(c, F_Ch_BindToElem, &[b.into(), target.into(), d.into()]);
}

pub fn func_0014a9d8(c: &mut Ctx, id: i32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let slot = c.u8(a + actor::SLOT_IDX) as i32;
    call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot.into()]);
}

pub fn atel_all_clear_effect_flag(c: &mut Ctx) {
    c.set_int(g_AtelEffectFlags, 0);
}

pub fn atel_set_effect_flag(c: &mut Ctx, bit: i32) {
    let v = c.int(g_AtelEffectFlags) | 1i32.wrapping_shl(bit as u32);
    c.set_int(g_AtelEffectFlags, v);
}

pub fn atel_clear_effect_flag(c: &mut Ctx, bit: i32) {
    let v = c.int(g_AtelEffectFlags) & !1i32.wrapping_shl(bit as u32);
    c.set_int(g_AtelEffectFlags, v);
}

pub fn atel_get_effect_flag(c: &mut Ctx, bit: i32) -> i32 {
    c.int(g_AtelEffectFlags).wrapping_shr(bit as u32) & 1
}

pub fn atel_event_load_music(c: &mut Ctx, script: u32) {
    let n = call::<i32>(c, F_AtelGetBinHdrExpandMusic, &[script.into()]);
    if n < 0 {
        let n = n & 0xFFFF;
        call::<()>(c, F_AtelPs2DebugString, &[g_AtelStrLoadMusicStart.into()]);
        call::<()>(c, F_SndMusicRead, &[(n as u32).into()]);
        call::<()>(c, F_AtelPs2DebugString, &[g_AtelStrLoadMusicSyncWait.into()]);
        call::<i32>(c, F_SndSyncMusicStandby, &[1i32.into()]);
    }
}

pub fn atel_event_play_music(c: &mut Ctx, script: u32) {
    let v = call::<i32>(c, F_AtelGetBinHdrExpandMusic, &[script.into()]);
    if v < 0 {
        let fade = (((v as u32) >> 16) & 0x7FFF) as i32;
        let v = v & 0xFFFF;
        if (v as u32) < 0x100 {
            if call::<i32>(c, F_SndGetNowPlayMusic, &[]) >= 0 {
                if call::<i32>(c, F_SndGetNowPlayMusic, &[]) == v {
                    return;
                }
                if call::<i32>(c, F_SndGetNowPlayMusic, &[]) >= 0 {
                    call::<()>(c, F_SndMusicCrossStart, &[(v as u32).into(), fade.into()]);
                } else {
                    call::<()>(c, F_SndMusicStart, &[(v as u32).into()]);
                }
            } else {
                call::<()>(c, F_SndMusicStart, &[(v as u32).into()]);
            }
            call::<()>(c, F_AtelRegistMusicNumber, &[v.into()]);
        } else {
            if call::<i32>(c, F_SndGetNowPlayMusic, &[]) >= 0 {
                let now = call::<i32>(c, F_SndGetNowPlayMusic, &[]);
                call::<()>(c, F_SndMusicVolumeFadeOut, &[(now as u32).into(), fade.into()]);
            }
            call::<()>(c, F_AtelRegistMusicNumber, &[(-1i32).into()]);
        }
    }
}

pub fn atel_get_albhed_rikku(c: &mut Ctx) -> u8 {
    let r = save_data(c);
    c.u8(r + save::ALTERNATE_PORTRAIT)
}

pub fn atel_set_alternate_portrait(c: &mut Ctx, v: i32) {
    let r = save_data(c);
    let v = if v != 0 { 1 } else { v };
    c.set_u8(r + save::ALTERNATE_PORTRAIT, v as u8);
}

pub fn atel_get_scenario_flag(c: &mut Ctx) -> u16 {
    let r = save_data(c);
    c.u16(r + save::STORY_PROGRESS)
}

pub fn tk_check_play_voice(c: &mut Ctx) -> i32 {
    let p = save_menu(c);
    (c.int(p + save_menu::OPTIONS_FLAGS) >> 8) & 1
}

pub fn tk_set_controler_actuator_mode(c: &mut Ctx) {
    let p = save_menu(c);
    let v = (c.int(p + save_menu::OPTIONS_FLAGS) >> 4) & 1;
    call::<()>(c, F_TkSetControlerPadActuatorMode, &[0i32.into(), 0i32.into(), v.into()]);
}

pub fn tk_refresh_sound_mode(c: &mut Ctx) {
    let p = save_menu(c);
    let w = c.int(p + save_menu::OPTIONS_FLAGS);
    let k: i32 = if ((w >> 7) & 1) != 0 {
        0
    } else if (w & 1) != 0 {
        1
    } else {
        2
    };
    call::<()>(c, F_SndSetSoundMode, &[k.into()]);
    tk_set_controler_actuator_mode(c);
}

pub fn atel_ctrl_running(c: &mut Ctx, strict: i32) -> i32 {
    let p = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let flags = c.int(p);
    let mut r = (flags & 0x22) != 0;
    if strict != 0 && ((flags as u32) & 0x8400_0400) != 0 {
        r = false;
    }
    r as i32
}

pub fn atel_set_overlay_status(c: &mut Ctx, v: u8) {
    c.set_u8(g_AtelOverlayStatus, v);
}

pub fn atel_get_overlay_status(c: &mut Ctx) -> u8 {
    c.u8(g_AtelOverlayStatus)
}

pub fn atel_event_effect_read(c: &mut Ctx, a: i32) -> i32 {
    atel_set_overlay_status(c, 1);
    call::<i32>(c, F_MsEventEffectRead, &[a.into()])
}

pub fn atel_set_water_battle_effect(c: &mut Ctx, v: i32) {
    let r = save_data(c);
    let v = if v != 0 { 1 } else { v };
    c.set_u8(r + save::WATER_BATTLE_EFFECT, v as u8);
}

pub fn atel_get_water_battle_effect(c: &mut Ctx) -> i32 {
    let r = save_data(c);
    c.u8(r + save::WATER_BATTLE_EFFECT) as i32
}

pub fn atel_clear_not_auron_patch_flag(c: &mut Ctx) {
    c.set_u8(g_AtelNotAuronPatchFlag, 0);
}

pub fn atel_set_not_auron_patch_flag(c: &mut Ctx) {
    c.set_u8(g_AtelNotAuronPatchFlag, 1);
}

pub fn atel_clear_effect_param(c: &mut Ctx) {
    for i in (0..4u32).rev() {
        c.set_int(g_AtelEffectParams + i * 4, 0);
    }
}

pub fn atel_set_effect_param(c: &mut Ctx, idx: i32, v: i32) {
    c.set_int(g_AtelEffectParams + (idx as u32).wrapping_mul(4), v);
}

pub fn atel_get_effect_param(c: &mut Ctx, idx: i32) -> i32 {
    c.int(g_AtelEffectParams + (idx as u32).wrapping_mul(4))
}

pub fn atel_force_music_all_stop(c: &mut Ctx) {
    let v1 = call::<i32>(c, F_AtelGetMusicNumber, &[]);
    let v2 = call::<i32>(c, F_SndGetNowPlayMusic, &[]);
    call::<()>(c, F_SndMusicStop, &[(v1 as u32).into()]);
    call::<()>(c, F_SndMusicClear, &[(v1 as u32).into()]);
    call::<()>(c, F_SndMusicStop, &[(v2 as u32).into()]);
    call::<()>(c, F_SndMusicClear, &[(v2 as u32).into()]);
    call::<()>(c, F_SndSepClearAll, &[]);
    call::<()>(c, F_func_002D7C28, &[(-1i32).into()]);
}

pub fn atel_force_stop_effect_ovl(c: &mut Ctx) {
    call::<()>(c, F_opd_exit_from_ovl, &[]);
}

pub fn atel_init_motion_request(c: &mut Ctx) {
    c.set_int(g_AtelMotionRequestResult, 0);
    c.set_int(g_AtelMotionRequestKeyA, -1);
    c.set_int(g_AtelMotionRequestKeyB, -1);
}

pub fn tk_ch_dispose(c: &mut Ctx, v: u32) {
    if call::<i32>(c, F_Ch_CheckHandle, &[v.into()]) == 0 {
        call::<()>(c, F_Ch_Dispose, &[v.into()]);
    }
}

pub fn atel_set_sphere_monitor(c: &mut Ctx, v: u16) {
    let r = save_data(c);
    c.set_u16(r + save::SPHERE_MONITOR, v);
}

pub fn atel_get_sphere_monitor(c: &mut Ctx) -> u16 {
    let r = save_data(c);
    c.u16(r + save::SPHERE_MONITOR)
}

pub fn atel_get_battle_map_id(c: &mut Ctx, def: i32) -> i32 {
    let mut def = def;
    if c.int(g_AtelForceBattleMapId) >= 1 {
        def = c.int(g_AtelForceBattleMapId);
    }
    def
}

pub fn get_g_atel_force_battle_map_id(c: &mut Ctx) -> i32 {
    c.int(g_AtelForceBattleMapId)
}

pub fn atel_set_force_battle_map_id(c: &mut Ctx, v: i32) {
    c.set_int(g_AtelForceBattleMapId, v);
}

pub fn atel_get_help_event_flag(c: &mut Ctx, a: i32) -> i32 {
    let p = call::<u32>(c, F_MsGetSaveEventFlag, &[]);
    let a = if a < 0 { 0 } else { a };
    let mask = 1u8.wrapping_shl((a % 8) as u32);
    let a = a >> 3;
    let a = if a >= 0x80 { 0x7F } else { a };
    if (c.u8(p + a as u32) & mask) != 0 {
        1
    } else {
        0
    }
}

pub fn atel_set_help_event_flag(c: &mut Ctx, a: i32, b: i32) {
    let p = call::<u32>(c, F_MsGetSaveEventFlag, &[]);
    let a = if a < 0 { 0 } else { a };
    let mask = 1u8.wrapping_shl((a % 8) as u32);
    let a = a >> 3;
    let a = if a >= 0x80 { 0x7F } else { a };
    let addr = p + a as u32;
    if b != 0 {
        let v = c.u8(addr) | mask;
        c.set_u8(addr, v);
    } else {
        let v = c.u8(addr) & !mask;
        c.set_u8(addr, v);
    }
}

pub fn atel_set_shop_ratio(c: &mut Ctx, v: i32) {
    c.set_int(g_AtelShopRatio, v);
}

pub fn get_g_atel_shop_ratio(c: &mut Ctx) -> i32 {
    c.int(g_AtelShopRatio)
}

pub fn atel_bind_elem_off(c: &mut Ctx, actor_ptr: u32, index: i32) {
    let offset = index.wrapping_mul(4) as u32;
    let base = actor_ptr + actor::CHARACTERS;
    let entry = base.wrapping_add(offset);
    let chr = c.word(entry);
    if chr != 0 {
        tk_ch_dispose(c, chr);
        c.set_word(entry, 0);
    }
    if index == 0 && c.u16(actor_ptr + actor::BINDING_ID) == 7 {
        let attached = c.word(actor_ptr + actor::CHARACTER);
        if attached != 0 {
            call::<i8>(c, F_Ch_ModelSetHide, &[attached.into(), 1i32.into(), 0i32.into()]);
        }
    }
    let m = c.u16(actor_ptr + actor::ATTACHMENT_MASK) as i32;
    let m = m & !1i32.wrapping_shl(index as u32);
    c.set_u16(actor_ptr + actor::ATTACHMENT_MASK, m as u16);
}

pub fn atel_set_mcfp_in_water(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    c.set_int(g_AtelMCFPInWater, a);
    c.set_int(g_AtelMCFPInWater + 4, b);
    c.set_int(g_AtelMCFPInWater + 8, cc);
    c.set_int(g_AtelMCFPInWater + 12, d);
}

pub fn atel_regist_albhed_dic(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_AtelAlbhedDicFound, a);
    c.set_int(g_AtelAlbhedDicBits, b);
}

pub fn atel_flush_albhed_dic(c: &mut Ctx) {
    if c.int(g_AtelAlbhedDicFound) != 0 {
        let mask = c.int(g_TOAlbhedFlg);
        let pending = c.int(g_AtelAlbhedDicBits);
        for i in 0..26i32 {
            if ((mask >> i) & 1) == 0 && ((pending >> i) & 1) != 0 {
                call::<()>(c, F_TkMsImportantSet, &[(i + 0xA004).into()]);
            }
        }
    }
    c.set_int(g_AtelAlbhedDicFound, 0);
    c.set_int(g_AtelAlbhedDicBits, 0);
}

pub fn atel_get_albhed_dic_bits(c: &mut Ctx) -> i32 {
    if c.int(g_AtelAlbhedDicFound) == 0 {
        return 0;
    }
    c.int(g_AtelAlbhedDicBits)
}

game! {
    F_Atel_QueueSepLoads => atel_queue_sep_loads(u32);
    F_Atel_TransSepGroup => atel_trans_sep_group(u32, u32, i32, i32, i32) -> i32;
    F_AtelSndTransSepSPKDataGroup => atel_snd_trans_sep_spk_data_group(u32, u32, i32) -> i32;
    F_AtelClearSepLoadCount => atel_clear_sep_load_count();
    F_Atel_AddSepLoad => atel_add_sep_load(i32, i32) -> i32;
    F_AtelGetHyoukaMenuEnable => atel_get_hyouka_menu_enable() -> i32;
    F_AtelDebugSetHyoukaMenuDisable => atel_debug_set_hyouka_menu_disable(i32);
    F_AtelSetMoveHokanMode => atel_set_move_hokan_mode(u32, i32);
    F_AtelGetActorStartPos => atel_get_actor_start_pos(i32, u32, u32, u32);
    F_AtelGetActorEndPos => atel_get_actor_end_pos(i32, u32, u32, u32);
    F_Script_GetWorkerPos => script_get_worker_pos(i32, u32, u32, u32);
    F_AtelGetGuideMapAng => atel_get_guide_map_ang() -> f32;
    F_AtelGetGuideMapAngEx => atel_get_guide_map_ang_ex(i32) -> f32;
    F_AtelGetGuideMapActorNumber => atel_get_guide_map_actor_number() -> i32;
    F_AtelGetGideMapActorNumber => atel_get_gide_map_actor_number() -> i32;
    F_AtelGetGuideMapActorInfo => atel_get_guide_map_actor_info(i32, u32) -> i32;
    F_AtelGetGideMapActorInfo => atel_get_gide_map_actor_info(i32, u32) -> i32;
    F_AtelSetGuideMapDrawBlizFlag => atel_set_guide_map_draw_bliz_flag(i32) -> i32;
    F_AtelSetGuideMapDrawFlag => atel_set_guide_map_draw_flag(i32) -> i32;
    F_AtelSetGuideMapForceDrawFlag => atel_set_guide_map_force_draw_flag(i32) -> i32;
    F_AtelEventRegistFootInfo => atel_event_regist_foot_info(u32);
    F_Atel_ShowWaterFps => atel_show_water_fps(i32);
    F_Atel_KickBGSepsOnFlag => atel_kick_bg_seps_on_flag(u32, i32);
    F_Atel_SetEventWaterFlag => atel_set_event_water_flag(i32);
    F_AtelExecEventSound => atel_exec_event_sound();
    F_AtelPushMember => atel_push_member() -> i32;
    F_AtelPopMember => atel_pop_member() -> i32;
    F_AtelIsPartyBackupValid => atel_is_party_backup_valid() -> u8;
    F_AtelEventGetMotionIndex => atel_event_get_motion_index(i32, i32) -> i32;
    F_AtelSetBindObject => atel_set_bind_object(u32);
    F_AtelCheckEventEffectStart => atel_check_event_effect_start(i32) -> i32;
    F_Atel_EffectEndPoll => atel_effect_end_poll(i32) -> i32;
    F_Atel_EffectIdlePoll => atel_effect_idle_poll(i32) -> i32;
    F_AtelBindFp => atel_bind_fp(u32, i32, i32);
    F_AtelBindFpPos => atel_bind_fp_pos(u32, i32, f32, f32, f32);
    F_AtelBindFpOff => atel_bind_fp_off(u32, i32);
    F_TkChPatchM160 => tk_ch_patch_m160(u32, i32);
    F_TkChSetBattleChrNum => tk_ch_set_battle_chr_num(u32);
    F_TkCh_Allocate => tk_ch_allocate(i32) -> u32;
    F_TkCh_Allocate2 => tk_ch_allocate2(i32, i32) -> u32;
    F_TkCh_BindToElem => tk_ch_bind_to_elem(i32, u32, u32, i32, i32);
    F_func_0014A9D8 => func_0014a9d8(i32);
    F_AtelAllClearEffectFlag => atel_all_clear_effect_flag();
    F_AtelSetEffectFlag => atel_set_effect_flag(i32);
    F_AtelClearEffectFlag => atel_clear_effect_flag(i32);
    F_AtelGetEffectFlag => atel_get_effect_flag(i32) -> i32;
    F_AtelEventLoadMusic => atel_event_load_music(u32);
    F_AtelEventPlayMusic => atel_event_play_music(u32);
    F_AtelGetAlbhedRikku => atel_get_albhed_rikku() -> u8;
    F_AtelSetAlternatePortrait => atel_set_alternate_portrait(i32);
    F_AtelGetScenarioFlag => atel_get_scenario_flag() -> u16;
    F_TkCheckPlayVoice => tk_check_play_voice() -> i32;
    F_TkSetControlerActuatorMode => tk_set_controler_actuator_mode();
    F_TkRefreshSoundMode => tk_refresh_sound_mode();
    F_Atel_CtrlRunning => atel_ctrl_running(i32) -> i32;
    F_AtelSetOverlayStatus => atel_set_overlay_status(u8);
    F_AtelGetOverlayStatus => atel_get_overlay_status() -> u8;
    F_AtelEventEffectRead => atel_event_effect_read(i32) -> i32;
    F_AtelSetWaterBattleEffect => atel_set_water_battle_effect(i32);
    F_AtelGetWaterBattleEffect => atel_get_water_battle_effect() -> i32;
    F_AtelClearNotAuronPatchFlag => atel_clear_not_auron_patch_flag();
    F_AtelSetNotAuronPatchFlag => atel_set_not_auron_patch_flag();
    F_AtelClearEffectParam => atel_clear_effect_param();
    F_AtelSetEffectParam => atel_set_effect_param(i32, i32);
    F_AtelGetEffectParam => atel_get_effect_param(i32) -> i32;
    F_AtelForceMusicAllStop => atel_force_music_all_stop();
    F_AtelForceStopEffectOvl => atel_force_stop_effect_ovl();
    F_AtelInitMotionRequest => atel_init_motion_request();
    F_TkCh_Dispose => tk_ch_dispose(u32);
    F_AtelSetSphereMonitor => atel_set_sphere_monitor(u16);
    F_AtelGetSphereMonitor => atel_get_sphere_monitor() -> u16;
    F_Atel_GetBattleMapId => atel_get_battle_map_id(i32) -> i32;
    F_Get_g_AtelForceBattleMapId => get_g_atel_force_battle_map_id() -> i32;
    F_AtelSetForceBattleMapId => atel_set_force_battle_map_id(i32);
    F_AtelGetHelpEventFlag => atel_get_help_event_flag(i32) -> i32;
    F_AtelSetHelpEventFlag => atel_set_help_event_flag(i32, i32);
    F_AtelSetShopRatio => atel_set_shop_ratio(i32);
    F_Get_g_AtelShopRatio => get_g_atel_shop_ratio() -> i32;
    F_AtelBindElemOff => atel_bind_elem_off(u32, i32);
    F_AtelSetMCFPInWater => atel_set_mcfp_in_water(i32, i32, i32, i32);
    F_AtelRegistAlbhedDic => atel_regist_albhed_dic(i32, i32);
    F_AtelFlushAlbhedDic => atel_flush_albhed_dic();
    F_AtelGetAlbhedDicBits => atel_get_albhed_dic_bits() -> i32;
}
