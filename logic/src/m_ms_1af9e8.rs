//! Battle read sequencing: loads the battle scene, the monsters, the weapons and the read-cue queue, step by step.
use crate::prelude::*;

/// GameState `btl` (offsets in hexadecimal).
mod gs {
    pub const BATTLE_PHASE: u32 = 0x10; // s8
    pub const BATTLE_SCENE_FILE: u32 = 0x1c; // s32
    pub const NO_EFFECT_LOAD: u32 = 0x30; // s8
    pub const READ_DELAY_ON: u32 = 0x48; // s8
    pub const READ_DELAY: u32 = 0x49; // u8
    pub const FIRST_ATTACK_SET: u32 = 0x53; // u8
    pub const WEAPON_READ_INDEX: u32 = 0x59; // u8
    pub const MONSTER_READ_INDEX: u32 = 0x5a; // u8
    pub const SCENE_BANK_0: u32 = 0xb4; // BattleSceneBank[2]
    pub const SCENE_BANK_1: u32 = 0xd4;
    pub const READ_CUES: u32 = 0x15d0; // BattleReadCue[32]
    pub const READ_CUE_HEAD: u32 = 0x1750; // u8
    pub const READ_CUE_COUNT: u32 = 0x1751; // u8
    pub const MAIN_PHASE_STARTED: u32 = 0x1752; // u8
    pub const BATTLE_MAP_NO: u32 = 0x1984; // s16
    pub const ENCOUNTER_NAME: u32 = 0x198a; // char[14]
    pub const START_READY: u32 = 0x20fc; // s8
    pub const UNDERWATER: u32 = 0x20fe; // s8
    pub const MESSAGES_DRAW_RESULT: u32 = 0x2040; // s32, messages.drawResult
    pub const SCENE_FLAG: u32 = 0x2109; // s8, f2109
    pub const PLACE_CHRS_ON_READ: u32 = 0x210a; // s8
    pub const CHR_SCRIPTS_READY: u32 = 0x210b; // s8
    pub const FIRST_ATTACK_MODE: u32 = 0x210c; // s8
    pub const BATTLE_TYPE: u32 = 0x2115; // u8
    pub const EFFECT_ACTOR_ID: u32 = 0x2138; // s8, effects.bytes.actorId
    pub const EFFECT_ID: u32 = 0x2139; // u8, effects.bytes.effectId
}

/// BattleSceneBank.
mod sb {
    pub const ACTOR_COUNT: u32 = 0x0; // s8
    pub const HANDLE: u32 = 0x4;
    pub const SCRIPT: u32 = 0x8;
    pub const DATA: u32 = 0xc;
    pub const REQUESTS: u32 = 0x10;
    pub const MESSAGES: u32 = 0x14;
    pub const TRANSFER_DATA: u32 = 0x18;
    pub const SCENE: u32 = 0x1c;
}

/// BattleSceneConfig.
mod scfg {
    pub const B1: u32 = 0x1; // s8
    pub const SOUND_BANK: u32 = 0x2; // s8
    pub const MODE: u32 = 0x3; // s8
}

/// MsSceneHeader (int offsets, relative to the header).
mod shdr {
    pub const SCRIPT_OFFSET: u32 = 0x4;
    pub const REQUEST_OFFSET: u32 = 0x8;
    pub const FLAGS_OFFSET: u32 = 0xc;
    pub const DATA_OFFSET: u32 = 0x10;
    pub const MESSAGE_OFFSET: u32 = 0x14;
    pub const TRANSFER_OFFSET: u32 = 0x18;
    pub const ALTERNATE_MESSAGE_OFFSET: u32 = 0x1c;
}

/// MsAtelRequestTable.
mod atr {
    pub const ACTOR_COUNT: u32 = 0x0; // u8
}

/// BattleMonsterFile (s32 fields).
mod mfile {
    pub const SECTION_COUNT: u32 = 0x0;
    pub const SCRIPT_OFFSET: u32 = 0x4;
    pub const REQUESTS_OFFSET: u32 = 0x8;
    pub const DATA_OFFSET: u32 = 0xc;
    pub const SOUND_OFFSET: u32 = 0x18;
    pub const ALTERNATE_DATA_OFFSET: u32 = 0x1c;
}

/// BattleSoundBank (s32 fields).
mod sndb {
    pub const SECTION_COUNT: u32 = 0x0;
    pub const SOUND_OFFSET: u32 = 0x4;
    pub const EXTRA_OFFSET: u32 = 0x8;
}

/// BtlChr: the battle character (offsets in hexadecimal).
mod bc {
    pub const CHR: u32 = 0x0; // Chr *
    pub const MODEL_ID: u32 = 0x4; // s32
    pub const MOTION_GROUP_ID: u32 = 0x8; // s32
    pub const ID: u32 = 0xc; // u8
    pub const CHR_NUM: u32 = 0xe; // u16
    pub const IN_USE: u32 = 0x10; // s8
    pub const OWNS_RESOURCES: u32 = 0x11; // s8
    pub const OWNER_ID: u32 = 0x14; // u8
    pub const SYSTEM_MOTION_TYPE: u32 = 0x20; // s8
    pub const MODEL_ON: u32 = 0x24; // s8
    pub const GRAVITY_MODE: u32 = 0x34; // s8
    pub const MOTION_READY: u32 = 0x38; // s8
    pub const OPACITY: u32 = 0x40; // f32
    pub const FILE_BUFFER: u32 = 0x48; // file.buffer, file.monsterFile, file.soundBank
    pub const EFFECT_RESOURCE: u32 = 0x4c;
    pub const CURRENT_MOTION: u32 = 0xb0; // u8
    pub const MOTION_SPEED_NORMAL: u32 = 0xc0; // u16
    pub const DIRECTION_CHANGE_FLAG: u32 = 0xdc; // u8
    pub const APPEAR_SET: u32 = 0xc7; // s8
    pub const APPEAR_INVISIBLE_FLAG: u32 = 0xe3; // u8
    pub const APPEAR_COUNT: u32 = 0xe4; // u8
    pub const HIT_TERMINATE_FLAG: u32 = 0xf3; // s8
    pub const APPEAR_MOTION_FLAG: u32 = 0xfd; // s8
    pub const WEAK_MOTION: u32 = 0x10f; // u8
    pub const ADJUST_POS: u32 = 0x1c8; // s8
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88; // s8, participation.bytes.active
    pub const CONDITION_STONE: u32 = 0xa8e; // s8, condition.bytes.stone
    pub const CTB_LIST_ON: u32 = 0xa97; // s8
    pub const SCRIPT_BIN: u32 = 0xab5; // s8
    pub const SCRIPT_ACTOR_COUNT: u32 = 0xab6; // s8
    pub const SPECIAL_WEAPON_MOTION_PENDING: u32 = 0xabc; // s8
    pub const READ_PENDING: u32 = 0xabd; // s8
    pub const BATTLE_SCRIPT: u32 = 0xc38; // ScrBlobQ *
    pub const REQUESTS: u32 = 0xc3c; // MsAtelRequestTable *
    pub const MONSTER_DATA: u32 = 0xc40; // MonsterData *[2]
    pub const EQUIPMENT_IDS: u32 = 0x252; // params.equipmentIds, u8[2]
    pub const ICON_TYPE: u32 = 0x282; // params.iconType, u8
    pub const ICON_NUMBER: u32 = 0x283; // params.iconNumber, u8
    pub const SHOWN_STATUS_COLOR: u32 = 0x3bc; // params.shownStatusColor, s32
}

/// BattleReadCue (size 0xc).
mod rc {
    pub const SIZE: u32 = 0xc;
    pub const TYPE: u32 = 0x0; // u8
    pub const CHR_ID: u32 = 0x1; // u8
    pub const STATE: u32 = 0x2; // u8
    pub const ACTION: u32 = 0x3; // u8
    pub const OWNER_ID: u32 = 0x4; // u8
    pub const FILE_ID: u32 = 0x6; // u16
    pub const W8: u32 = 0x8; // s32
}

/// CdReadRequest: the battle part of its `user` union.
mod cdr {
    pub const USER_ID: u32 = 0xc;
    pub const USER_MODE: u32 = 0x10;
}

/// CdReadArgs.
mod cda {
    pub const KEY: u32 = 0xc;
    pub const VALUE: u32 = 0x10;
}

/// SysVt: the CD system table, returned by GetCD().
mod vt {
    pub const READ_FILE: u32 = 0x0;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

/// SaveEquipment.
mod equip {
    pub const MODEL: u32 = 0xc; // u16
}

/// SaveData.menu.battleCount, in g_SaveData.
const SAVE_BATTLE_COUNT: u32 = 0x3d14;

/// BTL_MSG_PREEMPTIVE and BTL_MSG_AMBUSH.
const BTL_MSG_PREEMPTIVE: i32 = 2;
const BTL_MSG_AMBUSH: i32 = 3;

/// func_20471E0 is not in addr.txt; its address is in its name, like func_0010AE48.
const F_FUNC_20471E0: u32 = 0x020471E0;

fn get_chr(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetChr, &[id.into()])
}

fn get_mon(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetMon, &[id.into()])
}

fn get_cd(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_GetCD, &[])
}

fn cd_read_file(c: &mut Ctx, file: i32, buf: u32, done: u32, args: u32) {
    let cd = get_cd(c);
    let read_file = c.word(cd + vt::READ_FILE);
    call::<i32>(c, read_file, &[file.into(), buf.into(), done.into(), args.into()]);
}

fn cd_f10(c: &mut Ctx, arg: i32) {
    let cd = get_cd(c);
    let f = c.word(cd + vt::F10);
    call::<i32>(c, f, &[arg.into()]);
}

fn cd_f14(c: &mut Ctx, arg: i32) -> i32 {
    let cd = get_cd(c);
    let f = c.word(cd + vt::F14);
    call::<i32>(c, f, &[arg.into()])
}

/// user_malloc with the kind 5 used by every call of this file.
fn user_malloc(c: &mut Ctx, size: i32, label: u32, line: i32) -> u32 {
    call::<u32>(c, F_user_malloc, &[size.into(), 5i32.into(), label.into(), line.into()])
}

/// MsAtelRequestCamera(0, 0xFF, kind, 0xFFFF, 0, 1, 0, 0).
fn request_camera(c: &mut Ctx, kind: i32) {
    call::<i32>(
        c,
        F_MsAtelRequestCamera,
        &[0i32.into(), 0xffi32.into(), kind.into(), 0xffffi32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
    );
}

pub fn ms_set_no_effect_load(c: &mut Ctx, flag: i32) -> i8 {
    let old = c.i8(btl + gs::NO_EFFECT_LOAD);
    c.set_u8(btl + gs::NO_EFFECT_LOAD, (flag & 1) as u8);
    old
}

pub fn ms_get_asia_mode(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_FFXGetAsiaMode, &[]) as u8 as i32
}

pub fn ms_debug_fill(c: &mut Ctx, n: i32) {
    if call::<i32>(c, F_TODebugGetPadPrintFlag, &[]) != 0 {
        let mut n = n;
        if n < 0 {
            let color = c.int(g_MsDebugFillColor).wrapping_add(1) & 7;
            c.set_int(g_MsDebugFillColor, color);
            n = c.int(g_MsDebugFillColor);
        }
        call::<()>(c, F_Sg_MemRelinkHeap0, &[]);
        call::<()>(c, F_Sg_DebugFill, &[n.into()]);
    }
}

pub fn ms_btl_read_init(c: &mut Ctx) {
    c.set_int(g_BtlMonScriptBinCount, 0);
    c.set_u8(btl + gs::MONSTER_READ_INDEX, 0);
    c.set_u8(btl + gs::WEAPON_READ_INDEX, 0);
    c.set_word(g_MsBtlReadSoundBank, 0);
}

pub fn ms_btl_read_manage(c: &mut Ctx) {
    if c.i8(btl + gs::READ_DELAY_ON) != 0 && c.i8(btl + gs::READ_DELAY) != 0 {
        let delay = c.u8(btl + gs::READ_DELAY).wrapping_sub(1);
        c.set_u8(btl + gs::READ_DELAY, delay);
        return;
    }
    match c.i8(btl + gs::BATTLE_PHASE) {
        4 => {
            if call::<i32>(c, F_AtelIsCallbackQue, &[]) == 0 {
                c.set_u8(btl + gs::BATTLE_PHASE, 5);
                phase_5(c);
            }
        }
        5 => phase_5(c),
        7 => {
            call::<()>(c, F_FlushCache, &[0i32.into()]);
            if ms_btl_read_set_scene(c) != 10 {
                phase_8(c);
            } else {
                phase_ready(c);
            }
        }
        8 => phase_8(c),
        9 => {
            let st = call::<i32>(c, F_yiGetRenderStatus, &[]);
            if (st & 0x20) == 0 {
                let st = call::<i32>(c, F_yiGetRenderStatus, &[]);
                if (st & 0x40) == 0 {
                    c.set_u8(btl + gs::BATTLE_PHASE, 10);
                    phase_ready(c);
                }
            }
        }
        10 => phase_ready(c),
        11 => {
            phase_11(c);
            phase_12(c);
        }
        12 => phase_12(c),
        14 => phase_14(c),
        15 => {
            if ms_btl_read_cue_level(c) == 0 {
                request_camera(c, 0x76);
                c.set_u8(btl + gs::READ_DELAY, 0x3c);
                c.set_u8(btl + gs::BATTLE_PHASE, 16);
                phase_16(c);
            }
        }
        16 => phase_16(c),
        19 => {
            phase_19(c);
            c.set_u8(btl + gs::BATTLE_PHASE, 20);
            phase_20(c);
        }
        20 => phase_20(c),
        21 => phase_21(c),
        22 => phase_22(c),
        _ => {}
    }
    ms_btl_read_cue_manage(c);
}

/// Case 5: asks the CD system for the battle scene file.
fn phase_5(c: &mut Ctx) {
    let p = c.word(btl + gs::SCENE_BANK_1 + sb::HANDLE);
    c.set_u8(btl + gs::BATTLE_PHASE, 6);
    let flag = c.i8(btl + gs::SCENE_FLAG) as i32;
    let file = c.int(btl + gs::BATTLE_SCENE_FILE);
    call::<i32>(c, F_MsBattleExeSetIndex, &[flag.into(), file.into()]);
    let file = c.int(btl + gs::BATTLE_SCENE_FILE);
    cd_read_file(c, file, p, F_MsBtlReadFileDone, 0);
}

/// Case 8: map read, then the start of the battle.
fn phase_8(c: &mut Ctx) {
    c.set_u8(btl + gs::BATTLE_PHASE, 9);
    c.set_u8(btl + gs::PLACE_CHRS_ON_READ, 1);
    let map = c.u16(btl + gs::BATTLE_MAP_NO) as i32;
    let fld = map & 0x3ff;
    if (map & 0x400) != 0 {
        call::<()>(c, F_yiBattleMapReadNB, &[fld.into(), 0i32.into()]);
    } else {
        call::<()>(c, F_yiFieldMapReadNB, &[fld.into(), 0i32.into()]);
    }
}

/// The start block of the battle (after the scene is set), then cases 11 and 12.
fn phase_ready(c: &mut Ctx) {
    c.set_u8(btl + gs::START_READY, 1);
    call::<()>(c, F_MsCalcChrDirAll, &[]);
    let first = call::<i32>(c, F_MsGetFirstAttack, &[0x20i32.into()]);
    c.set_u8(btl + gs::FIRST_ATTACK_MODE, first as u8);
    let name = btl + gs::ENCOUNTER_NAME;
    let script0 = c.word(btl + gs::SCENE_BANK_0 + sb::SCRIPT);
    call::<i32>(c, F_MsAtelRegist, &[0i32.into(), name.into(), script0.into()]);
    let script1 = c.word(btl + gs::SCENE_BANK_1 + sb::SCRIPT);
    call::<i32>(c, F_MsAtelRegist, &[0i32.into(), name.into(), script1.into()]);
    call::<()>(c, F_MsAtelSetUp, &[0i32.into()]);
    if c.u8(btl + gs::FIRST_ATTACK_SET) != 0xff {
        let v = c.u8(btl + gs::FIRST_ATTACK_SET);
        c.set_u8(btl + gs::FIRST_ATTACK_MODE, v);
    }
    let scene = c.word(btl + gs::SCENE_BANK_1 + sb::SCENE);
    let b1 = c.i8(scene + scfg::B1);
    let reverb = (b1 == 1) as i32;
    call::<()>(c, F_SndSetReverbPlaySwitch, &[reverb.into()]);
    let bc_addr = g_SaveData + SAVE_BATTLE_COUNT;
    if c.word(bc_addr) < 0x0fff_ffff && c.u8(btl + gs::BATTLE_TYPE) != 2 {
        let n = c.int(bc_addr).wrapping_add(1);
        c.set_int(bc_addr, n);
    }
    request_camera(c, 0x18);
    c.set_u8(btl + gs::READ_DELAY, 0x3c);
    for i in 0..18 {
        let chr = get_chr(c, i);
        call::<i32>(c, F_MsSetChrVisibleEvent, &[i.into(), 0i32.into()]);
        if c.i8(chr + bc::PARTICIPATION_ACTIVE) == 0 {
            call::<i32>(c, F_MsSetChrVisibleAppear, &[i.into(), 0i32.into()]);
        } else {
            call::<i32>(
                c,
                F_MsSetMotion,
                &[i.into(), 0x3fi32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
            );
        }
    }
    if c.i8(btl + gs::PLACE_CHRS_ON_READ) != 0 {
        ms_place_monsters(c);
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 11);
    phase_11(c);
    phase_12(c);
}

/// Case 11: registers the read cues of the characters.
fn phase_11(c: &mut Ctx) {
    for i in 0..18 {
        let chr = get_chr(c, i);
        let id = c.u8(chr + bc::ID) as i32;
        if c.i8(chr + bc::PARTICIPATION_ACTIVE) != 0 {
            c.set_u8(btlgetdata + id as u32, 1);
            let model = c.int(chr + bc::MODEL_ID);
            ms_btl_read_cue_regist(c, 0, id, id, model, 1);
        }
    }
    for i in 0..18 {
        let chr = get_chr(c, i);
        let id = c.u8(chr + bc::ID) as i32;
        if c.i8(chr + bc::PARTICIPATION_ACTIVE) != 0 {
            ms_btl_read_cue_regist_chr_weapon(c, id, 3);
        }
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 12);
}

/// Case 12: waits for the cues, then reads the monsters.
fn phase_12(c: &mut Ctx) {
    if ms_btl_read_cue_level(c) != 0 {
        return;
    }
    request_camera(c, 0x75);
    c.set_u8(btl + gs::READ_DELAY, 0x3c);
    ms_btl_read_monster(c);
}

/// Case 14: counts the monster icons and registers the monster cues.
fn phase_14(c: &mut Ctx) {
    c.set_int(g_MsMonIconCount14, 0);
    c.set_int(g_MsMonIconCount15, 0);
    c.set_int(g_MsMonIconCount16, 0);
    for i in 0..8 {
        let id = i + 20;
        let chr = get_chr(c, id);
        if c.u16(chr + bc::CHR_NUM) != 0xffff && c.i8(chr + bc::MODEL_ON) != 0 {
            let f04 = c.int(chr + bc::MODEL_ID);
            let f08 = c.int(chr + bc::MOTION_GROUP_ID);
            ms_btl_read_cue_regist(c, 0, id, id, f04, 0);
            ms_btl_read_cue_regist(c, 2, id, id, f08, 3);
        }
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 15);
}

/// Case 16: starts the scene sound bank read.
fn phase_16(c: &mut Ctx) {
    c.set_u8(btl + gs::BATTLE_PHASE, 17);
    let scene = c.word(btl + gs::SCENE_BANK_1 + sb::SCENE);
    let bank = c.i8(scene + scfg::SOUND_BANK) as i32;
    ms_btl_read_scene(c, bank);
}

/// Case 19: registers the motion cues of the characters.
fn phase_19(c: &mut Ctx) {
    for i in 0..18 {
        let chr = get_chr(c, i);
        let id = c.u8(chr + bc::ID) as i32;
        if c.i8(chr + bc::PARTICIPATION_ACTIVE) != 0 {
            let mg = c.int(chr + bc::MOTION_GROUP_ID);
            ms_btl_read_cue_regist(c, 2, id, id, mg, 2);
        }
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 20);
}

/// Case 20: waits for the cues, then goes on.
fn phase_20(c: &mut Ctx) {
    if ms_btl_read_cue_level(c) != 0 {
        return;
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 21);
    phase_21(c);
}

/// Case 21: the first-attack message, then case 22.
fn phase_21(c: &mut Ctx) {
    match c.i8(btl + gs::FIRST_ATTACK_MODE) {
        0 => {}
        1 => {
            call::<i32>(
                c,
                F_MsMessageCueRegist,
                &[BTL_MSG_PREEMPTIVE.into(), 0i32.into(), 0i32.into(), 0x11i32.into(), 0x19i32.into()],
            );
        }
        2 => {
            call::<i32>(
                c,
                F_MsMessageCueRegist,
                &[BTL_MSG_AMBUSH.into(), 0i32.into(), 0i32.into(), 0x11i32.into(), 0x19i32.into()],
            );
        }
        _ => {}
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 22);
    phase_22(c);
}

/// Case 22: waits for the messages and the effects, then starts the main phase.
fn phase_22(c: &mut Ctx) {
    if c.int(btl + gs::MESSAGES_DRAW_RESULT) != 0 {
        return;
    }
    if call::<i32>(c, F_MsSEPtransCheck, &[]) != 0 {
        return;
    }
    if ms_check_hit_terminate_all(c) != 0 {
        return;
    }
    call::<()>(c, F_func_0010AE48, &[]);
    c.set_u8(btl + gs::BATTLE_PHASE, 1);
    c.set_u8(btl + gs::MAIN_PHASE_STARTED, 1);
    call::<i32>(
        c,
        F_MsAtelRequestSystemCheckExe,
        &[5i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
    );
    request_camera(c, 0x7c);
}

pub fn ms_btl_read_file_done(c: &mut Ctx, _req: u32) {
    c.set_u8(g_BtlStatus, 7);
}

pub fn ms_btl_read_set_scene(c: &mut Ctx) -> i32 {
    let flag = c.i8(btl + gs::SCENE_FLAG);
    let s = btl + gs::SCENE_BANK_1;
    let p = c.word(s + sb::HANDLE);
    let script = p.wrapping_add(c.int(p + shdr::SCRIPT_OFFSET) as u32);
    c.set_word(s + sb::SCRIPT, script);
    let requests = p.wrapping_add(c.int(p + shdr::REQUEST_OFFSET) as u32);
    c.set_word(s + sb::REQUESTS, requests);
    let scene = p.wrapping_add(c.int(p + shdr::FLAGS_OFFSET) as u32);
    c.set_word(s + sb::SCENE, scene);
    let data = p.wrapping_add(c.int(p + shdr::DATA_OFFSET) as u32);
    c.set_word(s + sb::DATA, data);
    c.set_word(s + sb::MESSAGES, 0);
    c.set_word(s + sb::TRANSFER_DATA, 0);
    let mut off1 = c.int(p + shdr::MESSAGE_OFFSET);
    let mut off2 = c.int(p + shdr::TRANSFER_OFFSET);
    if flag == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) != 0 {
        off1 = c.int(p + shdr::ALTERNATE_MESSAGE_OFFSET);
        off2 = 0;
    }
    if off1 != 0 {
        let messages = p.wrapping_add(off1 as u32);
        c.set_word(s + sb::MESSAGES, messages);
        if off2 != 0 && flag == 0 {
            let ptr = p.wrapping_add(off2 as u32);
            c.set_word(s + sb::TRANSFER_DATA, ptr);
            call::<i32>(c, F_TOFTCTransfer, &[ptr.into()]);
        }
    }
    let req = c.word(s + sb::REQUESTS);
    let count = c.u8(req + atr::ACTOR_COUNT);
    c.set_u8(s + sb::ACTOR_COUNT, count);
    let scene = c.word(s + sb::SCENE);
    let mode = c.u8(scene + scfg::MODE);
    c.set_u8(btl + gs::UNDERWATER, mode);
    if flag == 0 && (call::<i32>(c, F_FFXIsDebug, &[]) as i8) != 0 {
        call::<()>(c, F_FUNC_20471E0, &[]);
    }
    let mut next = 0;
    if flag == 0 {
        call::<()>(c, F_MsActionInit, &[]);
        call::<()>(c, F_MsSetRamChrData, &[]);
        call::<()>(c, F_MsPushBtlPosAll, &[]);
        call::<()>(c, F_MsBtlBridgeEvent2Btl, &[]);
        let map_no = c.i16(btl + gs::BATTLE_MAP_NO) as i32;
        call::<()>(c, F_AtelEventRemoveForBattle, &[map_no.into()]);
        call::<()>(c, F_Sg_SetPlayer, &[0u32.into()]);
        call::<()>(c, F_Sg_IdSetEffectTableIndex, &[1i8.into()]);
        let jump = call::<i32>(c, F_AtelGetNowEventJumpMapNo, &[]);
        let map_no = c.i16(btl + gs::BATTLE_MAP_NO) as i32;
        next = if jump != map_no { 8 } else { 10 };
    }
    c.set_u8(btl + gs::BATTLE_PHASE, next as u8);
    next
}

pub fn ms_btl_read_monster(c: &mut Ctx) -> i32 {
    let first = c.i8(btl + gs::MONSTER_READ_INDEX) as i32;
    c.set_u8(btl + gs::BATTLE_PHASE, 0xd);
    with_stack(c, 0x20, |c, sp0| {
        let mut i = first;
        while i < 8 {
            let m = get_mon(c, i);
            if c.u16(m + bc::CHR_NUM) != 0xffff {
                cd_f10(c, 0x10);
                let id = call::<i32>(c, F_MsGetChrID, &[m.into()]);
                let sz = cd_f14(c, id);
                if sz != 0 {
                    let mut buf = 0u32;
                    let mut j = 0;
                    while j < i {
                        let m2 = get_mon(c, j);
                        let shared = if c.u16(m2 + bc::CHR_NUM) == c.u16(m + bc::CHR_NUM) {
                            c.word(m2 + bc::FILE_BUFFER)
                        } else {
                            0
                        };
                        if shared != 0 {
                            c.set_u8(m + bc::OWNS_RESOURCES, 0);
                            c.set_u8(m + bc::OWNER_ID, (j + 20) as u8);
                            buf = shared;
                            break;
                        }
                        j += 1;
                    }
                    if buf == 0 {
                        call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
                        buf = user_malloc(c, sz, g_MsMonDataMemLabel, -1);
                        c.set_word(sp0 + cda::KEY, i as u32);
                        c.set_word(m + bc::FILE_BUFFER, buf);
                        c.set_u8(btl + gs::MONSTER_READ_INDEX, (i + 1) as u8);
                        cd_read_file(c, id, buf, F_MsBtlReadMonsterDone, sp0);
                        return -1;
                    } else {
                        c.set_word(m + bc::FILE_BUFFER, buf);
                        mon_attach_data(c, i);
                    }
                }
            }
            i += 1;
        }
        mon_load_all(c);
        c.set_u8(btl + gs::BATTLE_PHASE, 0xe);
        0
    })
}

pub fn ms_btl_read_monster_done(c: &mut Ctx, req: u32) {
    let id = c.int(req + cdr::USER_ID);
    mon_attach_data(c, id);
    ms_btl_read_monster(c);
}

pub fn mon_attach_data(c: &mut Ctx, id: i32) {
    let m = get_mon(c, id);
    let h = c.word(m + bc::FILE_BUFFER);
    let se = c.i8(m + bc::OWNS_RESOURCES);
    let n = c.int(h + mfile::SECTION_COUNT);
    let script = h.wrapping_add(c.int(h + mfile::SCRIPT_OFFSET) as u32);
    c.set_word(m + bc::BATTLE_SCRIPT, script);
    let requests = h.wrapping_add(c.int(h + mfile::REQUESTS_OFFSET) as u32);
    c.set_word(m + bc::REQUESTS, requests);
    let data = h.wrapping_add(c.int(h + mfile::DATA_OFFSET) as u32);
    c.set_word(m + bc::MONSTER_DATA, data);
    let alternate = h.wrapping_add(c.int(h + mfile::ALTERNATE_DATA_OFFSET) as u32);
    c.set_word(m + bc::MONSTER_DATA + 4, alternate);
    if se != 0 {
        let off = c.int(h + mfile::SOUND_OFFSET);
        if n >= 7 && off != 0 {
            call::<i32>(c, F_MsRegistSEdata, &[m.into(), h.wrapping_add(off as u32).into()]);
        }
    }
    let req = c.word(m + bc::REQUESTS);
    let count = c.u8(req + atr::ACTOR_COUNT);
    c.set_u8(m + bc::SCRIPT_ACTOR_COUNT, count);
    let bin = c.int(g_BtlMonScriptBinCount);
    c.set_u8(m + bc::SCRIPT_BIN, bin as u8);
    c.set_int(g_BtlMonScriptBinCount, bin.wrapping_add(1));
}

pub fn mon_load_all(c: &mut Ctx) {
    with_stack(c, 0x10, |c, name| {
        call::<()>(c, F_MsSetRamMonData, &[]);
        let mut n = 0;
        let mut i = 0;
        loop {
            let m = get_mon(c, i);
            if c.word(m + bc::FILE_BUFFER) != 0 {
                n += 1;
                let num = (c.u16(m + bc::CHR_NUM) & 0x3ff) as i32;
                call::<i32>(c, F_sprintf, &[name.into(), g_MsMonsterNameFmt.into(), num.into()]);
                let script = c.word(m + bc::BATTLE_SCRIPT);
                call::<i32>(c, F_MsAtelRegist, &[1i32.into(), name.into(), script.into()]);
            }
            i += 1;
            if i >= 8 {
                break;
            }
        }
        if n > 0 {
            c.set_u8(btl + gs::CHR_SCRIPTS_READY, 1);
            call::<()>(c, F_MsAtelSetUp, &[1i32.into()]);
        }
        ms_mon_shuffle_variants(c);
        let first = c.i8(btl + gs::FIRST_ATTACK_MODE) as i32;
        call::<i32>(c, F_MsSetFirstCTB, &[first.into()]);
        call::<()>(c, F_MsCheckStatus, &[]);
    });
}

pub fn ms_mon_shuffle_variants(c: &mut Ctx) {
    with_stack(c, 16, |c, arr| {
        for i in 20..28 {
            let chr = get_chr(c, i);
            if c.i8(chr + bc::IN_USE) != 0 && c.i8(chr + bc::OWNS_RESOURCES) != 0 {
                let mut count: i32 = 1;
                for j in (i + 1)..28 {
                    let o = get_chr(c, j);
                    if i == c.u8(o + bc::OWNER_ID) as i32 {
                        count += 1;
                    }
                }
                if count >= 2 {
                    for j in 0..count {
                        let r = call::<i32>(c, F_MsGetRndChr, &[i.into(), 0i32.into()]);
                        let b = call::<i32>(c, F_brnd, &[r.into()]);
                        c.set_u8(arr + j as u32, (j * 8 + (b & 3)) as u8);
                    }
                    for j in i..28 {
                        let t = get_chr(c, j);
                        if i == c.u8(t + bc::OWNER_ID) as i32 {
                            let r = call::<i32>(c, F_MsGetRndChr, &[j.into(), 0i32.into()]);
                            let idx = call::<i32>(c, F_brnd, &[r.into()]) % count;
                            count -= 1;
                            let v = c.u8(arr + idx as u32);
                            c.set_u8(t + bc::APPEAR_COUNT, v);
                            let mut k = idx;
                            while k < count {
                                let w = c.u8(arr + (k + 1) as u32);
                                c.set_u8(arr + k as u32, w);
                                k += 1;
                            }
                        }
                    }
                }
            }
        }
    });
}

pub fn ms_cd_read_weapon_done(c: &mut Ctx, req: u32) {
    let m = c.int(req + cdr::USER_MODE);
    let id = c.int(req + cdr::USER_ID);
    ms_attach_weapon_data(c, id);
    match m {
        0 => {
            ms_btl_read_weapon(c);
        }
        2 => ms_btl_read_cue_done(c),
        _ => {}
    }
}

pub fn ms_cd_read_weapon(c: &mut Ctx, id: i32, chr: u32, mode: i32) -> i32 {
    if c.word(chr + bc::FILE_BUFFER) == 0 {
        with_stack(c, 0x20, |c, sp0| {
            let file = if id < 7 {
                cd_f10(c, 0x28);
                let eq = c.u8(chr + bc::EQUIPMENT_IDS) as i32;
                let equip_addr = call::<u32>(c, F_MsGetSaveWeapon, &[eq.into(), 0u32.into()]);
                let val = (c.u16(equip_addr + equip::MODEL) & 0xff) as i32;
                let q = (val / 10) * 8 - 1;
                q + (val % 10)
            } else {
                cd_f10(c, 0x2b);
                id - 7
            };
            let sz = cd_f14(c, file);
            call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
            let buf = user_malloc(c, sz, g_MsReadWeaponMemLabel, id);
            c.set_word(sp0 + cda::KEY, id as u32);
            c.set_word(chr + bc::FILE_BUFFER, buf);
            c.set_word(sp0 + cda::VALUE, mode as u32);
            cd_read_file(c, file, buf, F_MsCDreadWeaponDone, sp0);
            0
        })
    } else {
        ms_attach_weapon_data(c, id);
        -1
    }
}

pub fn ms_btl_read_weapon(c: &mut Ctx) -> i32 {
    let mut i = c.i8(btl + gs::WEAPON_READ_INDEX) as i32;
    c.set_u8(btl + gs::BATTLE_PHASE, 0x12);
    while i < 0x12 {
        let chr = get_chr(c, i);
        if c.i8(chr + bc::PARTICIPATION_ACTIVE) != 0 && ms_cd_read_weapon(c, i, chr, 0) == 0 {
            c.set_u8(btl + gs::WEAPON_READ_INDEX, (i + 1) as u8);
            return -1;
        }
        i += 1;
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 0x13);
    0
}

pub fn ms_attach_weapon_data(c: &mut Ctx, id: i32) {
    let chr = get_chr(c, id);
    let p = c.word(chr + bc::FILE_BUFFER);
    let f11 = c.i8(chr + bc::OWNS_RESOURCES);
    let n = c.int(p + sndb::SECTION_COUNT);
    if f11 != 0 {
        if c.word(chr + bc::EFFECT_RESOURCE) == 0 {
            let off = c.int(p + sndb::EXTRA_OFFSET);
            if n < 3 || off == 0 {
                c.set_word(chr + bc::EFFECT_RESOURCE, 0);
            } else {
                let ptr = p.wrapping_add(off as u32);
                c.set_word(chr + bc::EFFECT_RESOURCE, ptr);
                call::<()>(c, F_MsEffectWeaponInit, &[ptr.into(), id.into()]);
            }
        }
        let off = c.int(p + sndb::SOUND_OFFSET);
        if n >= 2 && off != 0 {
            call::<i32>(c, F_MsRegistSEdata, &[chr.into(), p.wrapping_add(off as u32).into()]);
        }
    }
}

pub fn ms_btl_read_scene(c: &mut Ctx, arg: i32) {
    cd_f10(c, 0x29);
    let sz = cd_f14(c, arg);
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    let bank = user_malloc(c, sz, g_MsFootDataMemLabel, -1);
    c.set_word(g_MsBtlReadSoundBank, bank);
    let buf = c.word(g_MsBtlReadSoundBank);
    cd_read_file(c, arg, buf, F_MsBtlReadSceneDone, 0);
}

pub fn ms_btl_read_scene_done(c: &mut Ctx, _req: u32) {
    let p = c.word(g_MsBtlReadSoundBank);
    let off = c.int(p + sndb::SOUND_OFFSET);
    if c.int(p + sndb::SECTION_COUNT) >= 2 && off != 0 {
        call::<i32>(c, F_MsRegistSEdata, &[0u32.into(), p.wrapping_add(off as u32).into()]);
    } else {
        ms_btl_read_scene_free(c);
    }
    ms_btl_read_weapon(c);
}

pub fn ms_btl_read_scene_free(c: &mut Ctx) {
    let bank = c.word(g_MsBtlReadSoundBank);
    if bank != 0 {
        call::<()>(c, F_user_free, &[bank.into(), 5i32.into()]);
        c.set_word(g_MsBtlReadSoundBank, 0);
    }
}

pub fn ms_btl_read_player_model_process(c: &mut Ctx, id: i32) {
    let chr = get_chr(c, id);
    let model = c.int(chr + bc::MODEL_ID);
    call::<u32>(c, F_MsBtlChrRegist, &[id.into(), model.into()]);
    call::<()>(c, F_MsStatusEffectCheck, &[id.into()]);
}

pub fn ms_btl_read_player_process(c: &mut Ctx, id: i32, mode: i32) {
    with_stack(c, 16, |c, pos| {
        let chr = get_chr(c, id);
        c.set_u8(chr + bc::MOTION_READY, 1);
        c.set_u8(chr + bc::SPECIAL_WEAPON_MOTION_PENDING, 0);
        c.set_float(chr + bc::OPACITY, 1.0);
        c.set_int(chr + bc::SHOWN_STATUS_COLOR, -1);
        call::<i32>(c, F_MsEffectResetMotionDisable, &[chr.into()]);
        let f04 = c.int(chr + bc::MODEL_ID);
        if mode != 2 {
            call::<u32>(c, F_MsBtlChrRegist, &[id.into(), f04.into()]);
        }
        let ch = c.word(chr + bc::CHR);
        if id < 8 {
            call::<()>(c, F_op_et_bindeff2, &[ch.into()]);
        }
        call::<i32>(
            c,
            F_MsActionRequest,
            &[id.into(), 0xffi32.into(), 5i32.into(), 0i32.into(), 2i32.into(), 0u32.into()],
        );
        let mut mot = 0x31;
        call::<i32>(
            c,
            F_MsSetMotion,
            &[id.into(), 0x27i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
        );
        match mode {
            10 => {
                c.set_u8(chr + bc::CURRENT_MOTION, 0xff);
                mot = 0x39;
                c.set_u16(chr + bc::MOTION_SPEED_NORMAL, 0xffff);
            }
            6 => {
                c.set_u8(chr + bc::DIRECTION_CHANGE_FLAG, 1);
                c.set_u8(chr + bc::CURRENT_MOTION, 0xff);
                c.set_u16(chr + bc::MOTION_SPEED_NORMAL, 0xffff);
                mot = 0x32;
                call::<i32>(c, F_MsGetChrEscapePos, &[id.into(), pos.into()]);
                call::<i32>(c, F_MsSetChrPosReset, &[id.into(), pos.into()]);
            }
            8 => {
                c.set_u8(chr + bc::CURRENT_MOTION, 0xff);
                mot = 0;
                call::<u32>(c, F_msSetChrBodyHit, &[chr.into(), 2i32.into(), 0i32.into()]);
                call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), pos.into()]);
                call::<i32>(c, F_MsSetChrPosReset, &[id.into(), pos.into()]);
            }
            _ => {}
        }
        if mode != 8 {
            call::<()>(c, F_MsStatusEffectCheck, &[id.into()]);
        }
        c.set_u8(chr + bc::WEAK_MOTION, 0);
        call::<i32>(c, F_MsSetChrWeak, &[id.into(), (-1i32).into()]);
        if c.i8(chr + bc::CONDITION_STONE) != 0 {
            c.set_u8(chr + bc::ADJUST_POS, 0);
            if mode == 10 {
                call::<i32>(c, F_MsSetChrVisibleAppear, &[id.into(), 0i32.into()]);
            }
        } else {
            let gravity = c.i8(chr + bc::GRAVITY_MODE) as i32;
            let adjust = call::<i32>(c, F_MsCheckBtlPos, &[id.into(), chr.into(), gravity.into()]);
            c.set_u8(chr + bc::ADJUST_POS, adjust as u8);
            call::<i32>(
                c,
                F_MsSetMotion,
                &[id.into(), mot.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
            );
        }
    });
}

pub fn ms_btl_read_monster_process(c: &mut Ctx, id: i32, _mode: i32) {
    let chr = get_chr(c, id);
    let f04 = c.int(chr + bc::MODEL_ID);
    if c.u16(chr + bc::CHR_NUM) != 0xffff && c.i8(chr + bc::MODEL_ON) != 0 {
        c.set_u8(chr + bc::MOTION_READY, 1);
        call::<i32>(c, F_MsEffectResetMotionDisable, &[chr.into()]);
        if c.i8(chr + bc::CTB_LIST_ON) != 0 {
            match c.u8(chr + bc::ICON_TYPE) {
                0x14 => {
                    let n = c.int(g_MsMonIconCount14);
                    c.set_u8(chr + bc::ICON_NUMBER, n as u8);
                    c.set_int(g_MsMonIconCount14, n.wrapping_add(1));
                }
                0x15 => {
                    let n = c.int(g_MsMonIconCount15);
                    c.set_u8(chr + bc::ICON_NUMBER, n as u8);
                    c.set_int(g_MsMonIconCount15, n.wrapping_add(1));
                }
                0x16 => {
                    let n = c.int(g_MsMonIconCount16);
                    c.set_u8(chr + bc::ICON_NUMBER, n as u8);
                    c.set_int(g_MsMonIconCount16, n.wrapping_add(1));
                }
                0x17 => c.set_u8(chr + bc::ICON_NUMBER, 0),
                _ => c.set_u8(chr + bc::ICON_NUMBER, 1),
            }
        }
        call::<u32>(c, F_MsBtlChrRegist, &[id.into(), f04.into()]);
        call::<i32>(
            c,
            F_MsActionRequest,
            &[id.into(), 0xffi32.into(), 5i32.into(), 0i32.into(), 2i32.into(), 0u32.into()],
        );
        call::<i32>(
            c,
            F_MsSetMotion,
            &[id.into(), 0x27i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
        );
        let mot;
        if ((c.i8(chr + bc::APPEAR_MOTION_FLAG) as i32) & 2) != 0 {
            c.set_u8(chr + bc::CURRENT_MOTION, 0xff);
            c.set_u8(chr + bc::HIT_TERMINATE_FLAG, 1);
            mot = 0x31;
        } else {
            let invisible = c.u8(chr + bc::APPEAR_INVISIBLE_FLAG) as i32;
            call::<i32>(
                c,
                F_MsSetChrTransparentVisible,
                &[id.into(), 0.0f32.into(), 1.0f32.into(), 8i32.into(), invisible.into()],
            );
            mot = 0;
        }
        call::<i32>(
            c,
            F_MsSetMotion,
            &[id.into(), mot.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
        );
        call::<()>(c, F_MsStatusEffectCheck, &[id.into()]);
    }
}

pub fn ms_check_hit_terminate_all(c: &mut Ctx) -> i32 {
    for i in 0..31 {
        let chr = get_chr(c, i);
        if c.i8(chr + bc::HIT_TERMINATE_FLAG) != 0 {
            c.set_u8(btl + gs::EFFECT_ACTOR_ID, i as u8);
            c.set_u8(btl + gs::EFFECT_ID, 0xd0);
            return -1;
        }
    }
    0
}

pub fn ms_place_monsters(c: &mut Ctx) -> i32 {
    with_stack(c, 12, |c, v| {
        let mut n = 0;
        for i in 20..28 {
            let chr = get_chr(c, i);
            let ch = c.word(chr + bc::CHR);
            if ch != 0 {
                call::<i32>(c, F_MsGetChrBtlPos, &[i.into(), v.into()]);
                n += 1;
                call::<i32>(c, F_Ch_SetHideEvent, &[ch.into(), 0i32.into()]);
                let x = c.float(v);
                let y = c.float(v + 4);
                let z = c.float(v + 8);
                call::<()>(c, F_Ch_SetPos3, &[ch.into(), x.into(), y.into(), z.into()]);
                if c.i8(chr + bc::APPEAR_SET) == 0 {
                    call::<i32>(c, F_MsSetChrVisibleAppear, &[i.into(), 0i32.into()]);
                }
            }
        }
        n
    })
}

pub fn ms_btl_read_cue_level(c: &mut Ctx) -> u8 {
    c.u8(g_BtlReadCueCount)
}

pub fn ms_btl_read_cue_manage(c: &mut Ctx) {
    if c.u8(btl + gs::READ_CUE_COUNT) == 0 {
        return;
    }
    let mut cont = true;
    loop {
        let idx = c.u8(btl + gs::READ_CUE_HEAD) as u32;
        let q = btl + gs::READ_CUES + idx * rc::SIZE;
        let id = c.u8(q + rc::CHR_ID) as i32;
        let chr = get_chr(c, id);
        match c.u8(q + rc::STATE) {
            0 => match c.u8(q + rc::TYPE) {
                0 => {
                    if c.word(chr + bc::CHR) != 0 {
                        c.set_u8(q + rc::STATE, 2);
                    } else {
                        let file = c.u16(q + rc::FILE_ID) as i32;
                        call::<i32>(c, F_Ch_DataRead, &[file.into()]);
                        c.set_u8(q + rc::STATE, 1);
                    }
                }
                2 => {
                    if c.i8(chr + bc::OWNS_RESOURCES) != 0 && c.u16(q + rc::FILE_ID) != 0 {
                        let file = c.u16(q + rc::FILE_ID) as i32;
                        let sys = c.i8(chr + bc::SYSTEM_MOTION_TYPE) as i32;
                        call::<()>(c, F_ChN_ReadSystemMGRPstart, &[file.into(), sys.into()]);
                        c.set_u8(q + rc::STATE, 1);
                    } else {
                        c.set_u8(q + rc::STATE, 2);
                    }
                }
                3 => {
                    if ms_cd_read_weapon(c, id, chr, 2) == 0 {
                        c.set_u8(q + rc::STATE, 1);
                        cont = false;
                    } else {
                        c.set_u8(q + rc::STATE, 2);
                    }
                }
                _ => {}
            },
            1 => match c.u8(q + rc::TYPE) {
                0 => {
                    let file = c.u16(q + rc::FILE_ID) as i32;
                    if call::<i32>(c, F_Ch_DataReadSync, &[file.into()]) != 0 {
                        cont = false;
                    } else {
                        c.set_u8(q + rc::STATE, 2);
                    }
                }
                1 => cont = false,
                2 => {
                    let file = c.u16(q + rc::FILE_ID) as i32;
                    let sys = c.i8(chr + bc::SYSTEM_MOTION_TYPE) as i32;
                    if call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[file.into(), sys.into()]) != 0 {
                        cont = false;
                    } else {
                        c.set_u8(q + rc::STATE, 2);
                    }
                }
                3 => cont = false,
                _ => {}
            },
            2 => {
                if c.u8(q + rc::TYPE) == 2 && c.u16(q + rc::FILE_ID) != 0 {
                    let file = c.u16(q + rc::FILE_ID) as i32;
                    let sys = c.i8(chr + bc::SYSTEM_MOTION_TYPE) as i32;
                    call::<()>(c, F_ChN_ReadSystemMGRP, &[file.into(), sys.into()]);
                }
                let mode = c.u8(q + rc::ACTION) as i32;
                let owner_id = c.u8(q + rc::OWNER_ID) as i32;
                let chr2 = get_chr(c, owner_id);
                match mode {
                    1 => ms_btl_read_player_model_process(c, id),
                    2 | 6 | 8 | 10 => ms_btl_read_player_process(c, id, mode),
                    3 | 7 => ms_btl_read_monster_process(c, id, mode),
                    4 | 5 => {
                        let pending = c.i8(chr2 + bc::READ_PENDING) as i32;
                        let owner = c.u8(q + rc::OWNER_ID) as i32;
                        call::<u32>(c, F_MsBtlWeaponRegist, &[owner.into(), pending.into(), (mode - 4).into()]);
                        c.set_u8(chr2 + bc::READ_PENDING, 0);
                    }
                    _ => {}
                }
                c.set_u8(btl + gs::READ_CUE_HEAD, ((idx + 1) % 32) as u8);
                let left = c.u8(btl + gs::READ_CUE_COUNT).wrapping_sub(1);
                c.set_u8(btl + gs::READ_CUE_COUNT, left);
                if left == 0 {
                    cont = false;
                }
            }
            _ => {}
        }
        if !cont {
            break;
        }
    }
}

pub fn ms_btl_read_cue_regist(c: &mut Ctx, kind: i32, chr_id: i32, owner_id: i32, file_id: i32, action: i32) {
    let count = c.u8(btl + gs::READ_CUE_COUNT);
    if count < 0x20 {
        let head = c.u8(btl + gs::READ_CUE_HEAD) as u32;
        let idx = (head + count as u32) % 32;
        let q = btl + gs::READ_CUES + idx * rc::SIZE;
        c.set_u8(q + rc::TYPE, kind as u8);
        c.set_u8(q + rc::CHR_ID, chr_id as u8);
        c.set_u8(q + rc::OWNER_ID, owner_id as u8);
        c.set_u16(q + rc::FILE_ID, file_id as u16);
        c.set_u8(q + rc::ACTION, action as u8);
        c.set_u8(q + rc::STATE, 0);
        c.set_int(q + rc::W8, 0);
        c.set_u8(btl + gs::READ_CUE_COUNT, count.wrapping_add(1));
        ms_btl_read_cue_manage(c);
    }
}

pub fn ms_btl_read_cue_regist_weapon(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    let mut p = g_MsBtlReadCueWeaponModels;
    loop {
        let v = c.u16(p);
        if v == 0 {
            break;
        }
        if id == v as i32 {
            r = 1;
            break;
        }
        p += 2;
    }
    r
}

pub fn ms_btl_read_cue_regist_chr_weapon(c: &mut Ctx, id: i32, mask: i32) {
    let chr = get_chr(c, id);
    let p = chr + bc::EQUIPMENT_IDS;
    for i in 0..2 {
        if ((mask >> i) & 1) != 0 {
            let eq = c.u8(p + i as u32) as i32;
            let model = call::<i32>(c, F_MsGetSaveWeaponModel, &[eq.into()]);
            if model != 0 {
                let wpn = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
                let slot_id = id + 0x1f + i * 0x1f;
                if ms_btl_read_cue_regist_weapon(c, model) != 0 {
                    c.set_word(wpn + 8, model as u32);
                    ms_btl_read_cue_regist(c, 0, slot_id, id, model, 0);
                    ms_btl_read_cue_regist(c, 2, slot_id, id, model, i + 4);
                } else {
                    c.set_word(wpn + 8, 0);
                    ms_btl_read_cue_regist(c, 0, slot_id, id, model, i + 4);
                }
            }
        }
    }
}

pub fn ms_btl_read_cue_done(c: &mut Ctx) {
    if c.u8(btl + gs::READ_CUE_COUNT) != 0 {
        let idx = c.u8(btl + gs::READ_CUE_HEAD) as u32;
        c.set_u8(btl + gs::READ_CUES + idx * rc::SIZE + rc::STATE, 2);
    }
}

game! {
    F_MsSetNoEffectLoad => ms_set_no_effect_load(i32) -> i8;
    F_MsGetAsiaMode => ms_get_asia_mode() -> i32;
    F_MsDebugFill => ms_debug_fill(i32);
    F_MsBtlReadInit => ms_btl_read_init();
    F_MsBtlReadManage => ms_btl_read_manage();
    F_MsBtlReadFileDone => ms_btl_read_file_done(u32);
    F_MsBtlReadSetScene => ms_btl_read_set_scene() -> i32;
    F_MsBtlReadMonster => ms_btl_read_monster() -> i32;
    F_MsBtlReadMonsterDone => ms_btl_read_monster_done(u32);
    F_Mon_AttachData => mon_attach_data(i32);
    F_Mon_LoadAll => mon_load_all();
    F_MsMonShuffleVariants => ms_mon_shuffle_variants();
    F_MsCDreadWeaponDone => ms_cd_read_weapon_done(u32);
    F_MsCDreadWeapon => ms_cd_read_weapon(i32, u32, i32) -> i32;
    F_MsBtlReadWeapon => ms_btl_read_weapon() -> i32;
    F_MsAttachWeaponData => ms_attach_weapon_data(i32);
    F_MsBtlReadScene => ms_btl_read_scene(i32);
    F_MsBtlReadSceneDone => ms_btl_read_scene_done(u32);
    F_MsBtlReadSceneFree => ms_btl_read_scene_free();
    F_MsBtlReadPlayerModelProcess => ms_btl_read_player_model_process(i32);
    F_MsBtlReadPlayerProcess => ms_btl_read_player_process(i32, i32);
    F_MsBtlReadMonsterProcess => ms_btl_read_monster_process(i32, i32);
    F_MsCheckHitTerminateAll => ms_check_hit_terminate_all() -> i32;
    F_MsPlaceMonsters => ms_place_monsters() -> i32;
    F_MsBtlReadCueLevel => ms_btl_read_cue_level() -> u8;
    F_MsBtlReadCueManage => ms_btl_read_cue_manage();
    F_MsBtlReadCueRegist => ms_btl_read_cue_regist(i32, i32, i32, i32, i32);
    F_MsBtlReadCueRegistWeapon => ms_btl_read_cue_regist_weapon(i32) -> i32;
    F_MsBtlReadCueRegistChrWeapon => ms_btl_read_cue_regist_chr_weapon(i32, i32);
    F_MsBtlReadCueDone => ms_btl_read_cue_done();
}
