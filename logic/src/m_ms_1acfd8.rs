//! Battle state: encounter weights and rolls, battle memory and table loading, scene banks, battle queries.
use crate::prelude::*;

const ATEL_BIND_CHARACTER: i32 = 1;
const ATEL_PC_NONE: u32 = 0xFFFF_FFFF;
const ATEL_RELEASE_CHARACTER: i32 = 0x01;
const ATEL_RELEASE_MOTION_GROUPS: i32 = 0x02;
const ATEL_RELEASE_ATTACHMENT_0: i32 = 0x10;
const ATEL_RELEASE_ATTACHMENT_1: i32 = 0x20;
const BTL_AB1_HP_STROLL: u32 = 15;

/// Offsets in GameState (`btl`, 0x2148 bytes).
mod gs {
    pub const BATTLE_PHASE: u32 = 0x10; // s8
    pub const ENCOUNT_REQUEST: u32 = 0x12; // s8
    pub const F25: u32 = 0x25; // s8
    pub const ENCOUNT_FADE: u32 = 0x27; // s8
    pub const COMMAND_TABLE: u32 = 0x5c;
    pub const MONSTER_COMMAND1_TABLE: u32 = 0x60;
    pub const MONSTER_COMMAND2_TABLE: u32 = 0x64;
    pub const PLAYER_TABLE: u32 = 0x68;
    pub const P6C: u32 = 0x6c;
    pub const ITEM_TABLE: u32 = 0x70;
    pub const AUTO_ABILITY_TABLE: u32 = 0x74;
    pub const AEON_MINIMUM_TABLE: u32 = 0x78;
    pub const CTB_BASE_TABLE: u32 = 0x7c;
    pub const EFFECT_FILES: u32 = 0x80;
    pub const MOTION_BIN: u32 = 0x84;
    pub const STATUS_TABLE: u32 = 0x88;
    pub const SUMMON_GROW_TABLE: u32 = 0x90;
    pub const KAIZOU_TABLE: u32 = 0x94;
    pub const COMMAND_TABLE_SIZE: u32 = 0x98; // u16
    pub const PLAYER_TABLE_SIZE: u32 = 0x9a; // u16
    pub const ITEM_TABLE_SIZE: u32 = 0x9e; // u16
    pub const AUTO_ABILITY_TABLE_SIZE: u32 = 0xa0; // u16
    pub const AEON_MINIMUM_TABLE_SIZE: u32 = 0xa2; // u16
    pub const CTB_BASE_TABLE_SIZE: u32 = 0xa4; // u16
    pub const EFFECT_FILES_SIZE: u32 = 0xa6; // u16
    pub const STATUS_TABLE_SIZE: u32 = 0xa8; // u16
    pub const MOTION_BIN_SIZE: u32 = 0xaa; // u16
    pub const SUMMON_GROW_TABLE_SIZE: u32 = 0xae; // u16
    pub const KAIZOU_TABLE_SIZE: u32 = 0xb0; // u16
    pub const SCENE_BANKS: u32 = 0xb4; // BattleSceneBank[2]
    pub const BTL_SCENE_TABLE: u32 = 0xf4;
    pub const FIELDS: u32 = 0xf8; // BattleFieldEntry *
    pub const BTL_SCENE_TABLE_SIZE: u32 = 0x102; // s16
    pub const START_BY_SCRIPT: u32 = 0x104; // u8
    pub const ENCOUNT_KIND: u32 = 0x105; // s8
    pub const ENCOUNTER_RATE: u32 = 0x106; // u8
    pub const ENCOUNT_ON: u32 = 0x107; // u8
    pub const ENCOUNTER_REMAINDER: u32 = 0x108; // float
    pub const ENCOUNTER_DISTANCE: u32 = 0x10c; // float
    pub const NO_ENCOUNT_CHANCE: u32 = 0x110; // float
    pub const NO_ENCOUNT_CHANCE_SCALE: u32 = 0x114; // float
    pub const WALK_ABILITY_TIME: u32 = 0x118; // float
    pub const WALK_ABILITY_INTERVAL: u32 = 0x11c; // float
    pub const CURRENT_FIELD: u32 = 0x120; // BattleFieldEntry *
    pub const CURRENT_MEMBER: u32 = 0x12c; // BattleEncounterMember *
    pub const BATTLE_MAP_NO: u32 = 0x1984; // s16
    pub const FIELD_INDEX: u32 = 0x1986; // s16
    pub const GROUP_INDEX: u32 = 0x1988; // s8
    pub const MEMBER_INDEX: u32 = 0x1989; // s8
    pub const EFFECT_MEMORY: u32 = 0x15c8; // void *
    pub const MAIN_PHASE_STARTED: u32 = 0x1752; // u8
    pub const PENDING_USE_ITEM: u32 = 0x2078; // u16
    pub const START_READY: u32 = 0x20fc; // s8
}

/// BattleSceneBank: 0x20 bytes, two per GameState.
mod bank {
    pub const SIZE: u32 = 0x20;
    pub const HANDLE: u32 = 0x4; // void *
    pub const TRANSFER_DATA: u32 = 0x18; // u8 *
}

/// BattleEncounterTable, BattleEncounterGroup, BattleEncounterMember.
mod enc_table {
    pub const GROUP_COUNT: u32 = 0x1; // u8
}
mod enc_group {
    pub const MEMBER_COUNT: u32 = 0x0; // u8
    pub const RATE: u32 = 0x3; // u8
    pub const TOTAL_WEIGHT: u32 = 0x4; // u8
    pub const MEMBERS: u32 = 0x5;
}
mod enc_member {
    pub const SCENE_ID: u32 = 0x0; // u8
    pub const WEIGHTS: u32 = 0x1; // u8
    pub const SIZE: u32 = 0x2;
}

/// BattleFieldEntry.
mod field {
    pub const ID: u32 = 0x0; // s16
    pub const SIZE: u32 = 0xe;
}

/// BtlChr.
mod btl_chr {
    pub const CHR: u32 = 0x0; // Chr *
    pub const MODEL_ID: u32 = 0x4; // s32
    pub const BIND_ELEMENT: u32 = 0xd; // u8
    pub const IN_USE: u32 = 0x10; // s8
}

/// PartySlot.
mod party {
    pub const ABILITY_FLAGS: u32 = 0x4a; // u16[3]
}

/// SaveData.menu.battleCount.
mod save {
    pub const MENU_BATTLE_COUNT: u32 = 0x3d0c + 0x8; // s32
}

/// SysVt function pointers.
mod sysvt {
    pub const READ_FILE: u32 = 0x0;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

fn scene_bank(i: u32) -> u32 {
    btl + gs::SCENE_BANKS + i.wrapping_mul(bank::SIZE)
}

/// GetCD()->f8(arg)
fn cd_f8(c: &mut Ctx, arg: i32) -> i32 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f = c.word(cd + sysvt::F8);
    call::<i32>(c, f, &[arg.into()])
}

/// GetCD()->f10(arg)
fn cd_f10(c: &mut Ctx, arg: i32) -> i16 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f = c.word(cd + sysvt::F10);
    call::<i16>(c, f, &[arg.into()])
}

/// GetCD()->f14(arg)
fn cd_f14(c: &mut Ctx, arg: i32) -> i32 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f = c.word(cd + sysvt::F14);
    call::<i32>(c, f, &[arg.into()])
}

/// GetCD()->readFile(sector, buf, 0, 0)
fn cd_read_file(c: &mut Ctx, sector: i32, buf: u32) -> i32 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f = c.word(cd + sysvt::READ_FILE);
    call::<i32>(c, f, &[sector.into(), buf.into(), 0u32.into(), 0u32.into()])
}

fn mem_align(c: &mut Ctx) {
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
}

fn alloc(c: &mut Ctx, size: i32, label: u32) -> u32 {
    call::<u32>(c, F_user_malloc, &[size.into(), 5i32.into(), label.into(), (-1i32).into()])
}

fn mem_check_regist(c: &mut Ctx, p: u32, size: i32) {
    call::<()>(c, F_MsMemCheckRegist, &[p.into(), size.into()]);
}

fn user_free5(c: &mut Ctx, p: u32) {
    call::<()>(c, F_user_free, &[p.into(), 5i32.into()]);
}

/// Frees the pointer stored at `btl + off`.
fn free_btl_field(c: &mut Ctx, off: u32) {
    let p = c.word(btl + off);
    user_free5(c, p);
}

fn menu_free(c: &mut Ctx, id: i32) {
    call::<i32>(c, F_MsMenuFreeText, &[id.into()]);
}

pub fn ms_battle_mem_init(c: &mut Ctx) {
    c.set_int(g_MsDebugBattleLabel, 0);
    call::<()>(c, F_MsStructClear, &[btl.into(), 0x2148i32.into()]);
    call::<()>(c, F_MsEtEffectReadInit, &[]);
}

pub fn ms_set_country_name(c: &mut Ctx, s: u32) -> i32 {
    let lang = call::<i32>(c, F_FFXGetLang, &[]);
    let (r, fmt) = match lang {
        0 => (0, Some(g_MsCountryNameJp)),
        1 => (0, Some(g_MsCountryNameUs)),
        2 => (1, Some(g_MsCountryNameDe)),
        3 => (1, Some(g_MsCountryNameFr)),
        4 => (1, Some(g_MsCountryNameIt)),
        5 => (1, Some(g_MsCountryNameEs)),
        6 => (1, Some(g_MsCountryNameUk)),
        _ => (0, None),
    };
    if let Some(fmt) = fmt {
        if s != 0 {
            call::<i32>(c, F_sprintf, &[s.into(), fmt.into()]);
        }
    }
    r
}

pub fn ms_effect_init(c: &mut Ctx) {
    call::<()>(c, F_MsEtEffectRead, &[]);
}

pub fn reset_encount_exe(c: &mut Ctx, a: i32) {
    if a != 0 {
        c.set_u8(btl + gs::START_BY_SCRIPT, 0);
        c.set_u8(btl + gs::ENCOUNT_KIND, 0);
    }
    c.set_float(btl + gs::ENCOUNTER_REMAINDER, 0.0);
    c.set_float(btl + gs::ENCOUNTER_DISTANCE, 0.0);
    c.set_float(btl + gs::NO_ENCOUNT_CHANCE, 1.0);
    c.set_float(btl + gs::NO_ENCOUNT_CHANCE_SCALE, 1.0);
}

pub fn ms_battle_water(c: &mut Ctx) -> i8 {
    c.i8(g_BtlUnderwater)
}

pub fn enc_reset_weights(c: &mut Ctx, a: i32, b: i32) {
    let fld = call::<i32>(c, F_MsBtlListFieldNum, &[a.into()]);
    if fld >= 0 {
        let enc = call::<u32>(c, F_MsBtlListEncount, &[fld.into()]);
        let mut i = 0;
        while i < c.u8(enc + enc_table::GROUP_COUNT) as i32 {
            let p = call::<u32>(c, F_MsBtlListGroup, &[fld.into(), i.into()]);
            let mut q = p + enc_group::MEMBERS;
            let mut sum: i32 = 0;
            let mut j = 0;
            while j < c.u8(p + enc_group::MEMBER_COUNT) as i32 {
                if b == 0 {
                    let w = c.u8(q + enc_member::WEIGHTS);
                    c.set_u8(q + enc_member::WEIGHTS, (w & 0xF) | ((w & 0xF) << 4));
                }
                sum += (c.u8(q + enc_member::WEIGHTS) >> 4) as i32;
                j += 1;
                q += enc_member::SIZE;
            }
            c.set_u8(p + enc_group::TOTAL_WEIGHT, sum as u8);
            i += 1;
        }
    }
}

pub fn ms_fld_get_scene(c: &mut Ctx, a: u32, out_fld: u32, out_i: u32, out_j: u32) -> u32 {
    let target = (a & 0xFFFF) as u16;
    let fld = call::<i32>(c, F_MsBtlListFieldNum, &[((a >> 16) as i32).into()]);
    if fld >= 0 {
        let enc = call::<u32>(c, F_MsBtlListEncount, &[fld.into()]);
        let mut i = 0;
        while i < c.u8(enc + enc_table::GROUP_COUNT) as i32 {
            let p = call::<u32>(c, F_MsBtlListGroup, &[fld.into(), i.into()]);
            let mut q = p + enc_group::MEMBERS;
            let mut j = 0;
            while j < c.u8(p + enc_group::MEMBER_COUNT) as i32 {
                if target as u32 == c.u8(q + enc_member::SCENE_ID) as u32 {
                    if out_fld != 0 {
                        c.set_int(out_fld, fld);
                    }
                    if out_i != 0 {
                        c.set_int(out_i, i);
                    }
                    if out_j != 0 {
                        c.set_int(out_j, j);
                    }
                    return q;
                }
                j += 1;
                q += enc_member::SIZE;
            }
            i += 1;
        }
    }
    0
}

pub fn ms_battle_init_at_event(c: &mut Ctx, a: i32) {
    c.set_float(btl + gs::WALK_ABILITY_TIME, 0.0);
    c.set_float(btl + gs::WALK_ABILITY_INTERVAL, 3.0);
    call::<()>(c, F_MsEventEffectInit, &[]);
    reset_encount_exe(c, 1);
    enc_reset_weights(c, a, 0);
}

pub fn ms_battle_dispose_at_event(_c: &mut Ctx) {}

pub fn enc_reset_all(c: &mut Ctx, a: i32) {
    reset_encount_exe(c, 0);
    enc_reset_weights(c, a, 0);
}

pub fn ms_battle_all_free(c: &mut Ctx) {
    ms_battle_free(c);
    ms_btl_script_record_free(c, 0);
    menu_free(c, 0);
    menu_free(c, 1);
    menu_free(c, 3);
    menu_free(c, 4);
    menu_free(c, 5);
    menu_free(c, 6);
    menu_free(c, 8);
    menu_free(c, 0xA);
    menu_free(c, 0xB);
    menu_free(c, 0xC);
    menu_free(c, 7);
    menu_free(c, 0xE);
    menu_free(c, 9);
    menu_free(c, 0xF);
    menu_free(c, 0x10);
    call::<()>(c, F_MsFieldItemFree, &[]);
    call::<()>(c, F_MsWeaponNameFree, &[]);
    call::<()>(c, F_MsMemCheckFree, &[]);
    free_btl_field(c, gs::BTL_SCENE_TABLE);
    free_btl_field(c, gs::COMMAND_TABLE);
    free_btl_field(c, gs::MONSTER_COMMAND1_TABLE);
    free_btl_field(c, gs::MONSTER_COMMAND2_TABLE);
    free_btl_field(c, gs::AUTO_ABILITY_TABLE);
    free_btl_field(c, gs::AEON_MINIMUM_TABLE);
    free_btl_field(c, gs::PLAYER_TABLE);
    free_btl_field(c, gs::P6C);
    free_btl_field(c, gs::ITEM_TABLE);
    free_btl_field(c, gs::EFFECT_FILES);
    free_btl_field(c, gs::STATUS_TABLE);
    free_btl_field(c, gs::MOTION_BIN);
    free_btl_field(c, gs::KAIZOU_TABLE);
    free_btl_field(c, gs::SUMMON_GROW_TABLE);
}

pub fn ms_battle_free(c: &mut Ctx) {
    if c.i8(btl + gs::BATTLE_PHASE) != 0 {
        call::<u8>(c, F_MsSaveEncountCheck, &[]);
        call::<()>(c, F_Sg_IdSetEffectTableIndex, &[0i8.into()]);
        ms_btl_free_effect_mem(c);
        call::<()>(c, F_MsNumberFreeMem, &[]);
        call::<()>(c, F_MsBtlFreeItemMem, &[]);
        call::<()>(c, F_MsBattleSpecialFree, &[]);
        call::<()>(c, F_MsSEPbattleClear, &[]);
        call::<()>(c, F_MsBtlReadSceneFree, &[]);
        call::<()>(c, F_MsEtEffectStop, &[]);
        call::<()>(c, F_MsDebugCameraSleepInit, &[]);
        call::<()>(c, F_TOClearBtlWindow, &[]);
        call::<()>(c, F_MsBtlBridgeBtl2Event, &[]);
        ms_btl_script_record_free(c, 1);
        call::<()>(c, F_MsBtlChrFreeAll, &[]);
        call::<()>(c, F_MsAtelRegistFree, &[]);
        call::<()>(c, F_MsEffectEnvFree, &[]);
        call::<()>(c, F_MsBtlChrFreeMem, &[]);
        c.set_u8(btl + gs::MAIN_PHASE_STARTED, 0);
        c.set_u8(btl + gs::BATTLE_PHASE, 0);
        c.set_u16(btl + gs::PENDING_USE_ITEM, 0);
    }
}

pub fn ms_btl_script_record_free(c: &mut Ctx, i: i32) {
    let sb = scene_bank(i as u32);
    if c.word(sb + bank::HANDLE) != 0 {
        let h = c.word(sb + bank::HANDLE);
        user_free5(c, h);
        c.set_word(sb + bank::HANDLE, 0);
    }
}

pub fn ms_btl_free_effect_mem(c: &mut Ctx) {
    if c.word(btl + gs::EFFECT_MEMORY) != 0 {
        free_btl_field(c, gs::EFFECT_MEMORY);
        c.set_word(btl + gs::EFFECT_MEMORY, 0);
    }
}

pub fn ms_battle_cursor_calc(c: &mut Ctx) {
    if ms_battle_get_status(c) != 0 {
        call::<()>(c, F_MsCalcCursorPos, &[]);
        call::<()>(c, F_MsNumberDrawProcess, &[]);
    }
}

pub fn ms_battle_exe_set_index(c: &mut Ctx, flag: i32, v: i32) -> i32 {
    if flag != 0 {
        return ms_get_file_size(c, 0xE, 0xB, v);
    }
    cd_f10(c, 0xE);
    cd_f14(c, v)
}

pub fn ms_battle_get_status(c: &mut Ctx) -> i8 {
    c.i8(g_BtlStatus)
}

pub fn ms_battle_is_start_ready(c: &mut Ctx) -> i8 {
    c.i8(g_BtlStartReady)
}

pub fn ms_btl_encount_effect(c: &mut Ctx, a: i32, out: u32) -> i32 {
    let mut r = -1;
    let mut v = 0;
    let x = call::<i32>(c, F_AtelGetWaterBattleEffect, &[]);
    match a {
        -1 => {}
        1 | 2 | 3 => {
            if x == 0 {
                r = 1;
                v = 0x65;
            } else {
                r = 3;
                v = 0x3F;
            }
        }
        _ => {
            if x == 0 {
                r = 0;
                v = 0x31;
            } else {
                r = 2;
                v = 0x31;
            }
        }
    }
    if out != 0 {
        c.set_int(out, v);
    }
    r
}

pub fn ms_battle_start_ready(c: &mut Ctx) -> i32 {
    match c.i8(btl + gs::ENCOUNT_KIND) as i32 {
        1 | 2 | 3 => {
            let phase = c.i8(btl + gs::BATTLE_PHASE) as i32;
            if phase == 21 || phase == 22 || phase == 1 {
                return 1;
            }
        }
        _ => {
            if c.i8(btl + gs::START_READY) != 0 {
                return 1;
            }
        }
    }
    0
}

pub fn ms_battle_get_map_circle_on(c: &mut Ctx) -> i8 {
    c.i8(g_BtlMapCircleOn)
}

pub fn ms_battle_encount_exe(c: &mut Ctx, field_id: i32, enc: i32, dt: f32) -> i32 {
    let fld = call::<i32>(c, F_MsBtlListFieldNum, &[field_id.into()]);
    if c.i8(btl + gs::ENCOUNT_REQUEST) == 2 {
        return 0;
    }
    if fld < 0 {
        return 0;
    }
    if (dt as f64) == 0.0 {
        return 0;
    }
    if c.u8(btl + gs::ENCOUNT_ON) == 0 {
        return 0;
    }
    let enc_tbl = call::<u32>(c, F_MsBtlListEncount, &[fld.into()]);
    if enc < 0 || enc >= c.u8(enc_tbl + enc_table::GROUP_COUNT) as i32 {
        return 0;
    }
    let p = call::<u32>(c, F_MsBtlListGroup, &[fld.into(), enc.into()]);
    if c.u8(p + enc_group::RATE) == 0 {
        return 0;
    }
    if c.u8(p + enc_group::TOTAL_WEIGHT) == 0 {
        return 0;
    }
    let v = fadd(c.float(btl + gs::ENCOUNTER_REMAINDER), dt);
    c.set_float(btl + gs::ENCOUNTER_REMAINDER, v);
    let v = fadd(c.float(btl + gs::ENCOUNTER_DISTANCE), dt);
    c.set_float(btl + gs::ENCOUNTER_DISTANCE, v);
    let rate = c.u8(p + enc_group::RATE);
    c.set_u8(btl + gs::ENCOUNTER_RATE, rate);
    let mut step = ((c.float(btl + gs::ENCOUNTER_DISTANCE) as f64) / 10.0) as i32;
    while (c.float(btl + gs::ENCOUNTER_REMAINDER) as f64) > 10.0 {
        let rate = c.u8(p + enc_group::RATE);
        if step > (rate >> 1) as i32 {
            step = step.wrapping_sub((rate >> 1) as i32);
            step = step.wrapping_shl(8).wrapping_div((rate as i32).wrapping_mul(4));
            let v = fmul(c.float(btl + gs::NO_ENCOUNT_CHANCE), (256 - step) as f32);
            c.set_float(btl + gs::NO_ENCOUNT_CHANCE, v);
            let v = fmul(c.float(btl + gs::NO_ENCOUNT_CHANCE_SCALE), 256.0);
            c.set_float(btl + gs::NO_ENCOUNT_CHANCE_SCALE, v);
            let roll = call::<i32>(c, F_brnd, &[0i32.into()]);
            if (roll & 0xFF) < step {
                let pick = call::<i32>(c, F_brnd, &[1i32.into()]);
                let total = c.u8(p + enc_group::TOTAL_WEIGHT) as i32;
                let r = pick.wrapping_rem(total);
                let mut sum: i32 = 0;
                let mut q = p + enc_group::MEMBERS;
                let mut i = 0;
                while i < c.u8(p + enc_group::MEMBER_COUNT) as i32 {
                    sum += (c.u8(q + enc_member::WEIGHTS) >> 4) as i32;
                    if r < sum {
                        if c.i8(btl + gs::ENCOUNT_FADE) != 0 {
                            call::<()>(c, F_Sg_FadeInW, &[3i32.into()]);
                            let count_at = g_SaveData + save::MENU_BATTLE_COUNT;
                            let count = c.int(count_at);
                            c.set_int(count_at, count.wrapping_add(1));
                        } else {
                            c.set_u8(btl + gs::ENCOUNT_REQUEST, 1);
                        }
                        c.set_u16(btl + gs::FIELD_INDEX, fld as u16);
                        c.set_u8(btl + gs::GROUP_INDEX, enc as u8);
                        c.set_u8(btl + gs::MEMBER_INDEX, i as u8);
                        reset_encount_exe(c, 1);
                        return -1;
                    }
                    i += 1;
                    q += enc_member::SIZE;
                }
            }
        }
        let x = c.float(btl + gs::ENCOUNTER_REMAINDER) as f64;
        c.set_float(btl + gs::ENCOUNTER_REMAINDER, (x - 10.0) as f32);
    }
    0
}

pub fn ms_walk_ability_process(c: &mut Ctx, dt: f32) {
    let t = fadd(c.float(btl + gs::WALK_ABILITY_TIME), dt);
    c.set_float(btl + gs::WALK_ABILITY_TIME, t);
    let interval = c.float(btl + gs::WALK_ABILITY_INTERVAL);
    if flt(interval, c.float(btl + gs::WALK_ABILITY_TIME)) {
        c.set_float(btl + gs::WALK_ABILITY_TIME, 0.0);
        for i in 0..18 {
            if call::<i32>(c, F_MsGetSavePlyJoin, &[i.into()]) != 0 {
                let s = call::<u32>(c, F_MsGetSavePlayerPtr, &[i.into()]);
                if ((c.u16(s + party::ABILITY_FLAGS + 2) as u32) >> BTL_AB1_HP_STROLL) != 0 {
                    call::<()>(c, F_MsSaveAddHP, &[i.into(), 1i32.into()]);
                }
                if (c.u16(s + party::ABILITY_FLAGS + 4) & 1) != 0 {
                    call::<()>(c, F_MsSaveAddMP, &[i.into(), 1i32.into()]);
                }
            }
        }
    }
}

pub fn ms_battle_label_exe(c: &mut Ctx, a: i32, b: i32, kind: i32) -> i32 {
    if ms_battle_get_status(c) == 0 {
        with_stack(c, 12, |c, p| {
            if ms_fld_get_scene(c, a as u32, p, p + 4, p + 8) != 0 {
                let h = c.int(p);
                let b1 = c.int(p + 4);
                let b2 = c.int(p + 8);
                c.set_u8(btl + gs::ENCOUNT_REQUEST, 2);
                c.set_u16(btl + gs::FIELD_INDEX, h as u16);
                c.set_u8(btl + gs::GROUP_INDEX, b1 as u8);
                c.set_u8(btl + gs::MEMBER_INDEX, b2 as u8);
                c.set_u8(btl + gs::START_BY_SCRIPT, b as u8);
                c.set_u8(btl + gs::ENCOUNT_KIND, kind as u8);
            }
        });
    }
    -1
}

pub fn ms_battle_exe_clear(c: &mut Ctx) -> i32 {
    let v = c.i8(btl + gs::ENCOUNT_REQUEST);
    if c.i8(btl + gs::F25) == 0 {
        c.set_u8(btl + gs::ENCOUNT_REQUEST, 0);
    }
    v as i32
}

pub fn enc_reset_scene_weights(c: &mut Ctx, a: i32) {
    if ms_fld_get_scene(c, a as u32, 0, 0, 0) != 0 {
        enc_reset_weights(c, a >> 16, 0);
    }
}

pub fn ms_fld_get_scene_high(c: &mut Ctx, a: i32) -> i32 {
    let p = ms_fld_get_scene(c, a as u32, 0, 0, 0);
    if p != 0 {
        return (c.u8(p + enc_member::WEIGHTS) >> 4) as i32;
    }
    0
}

pub fn enc_set_group_weight(c: &mut Ctx, a: i32, v: i32) -> i32 {
    let mut r = 0;
    let p = ms_fld_get_scene(c, a as u32, 0, 0, 0);
    if p != 0 {
        let old = c.u8(p + enc_member::WEIGHTS);
        r = (old >> 4) as i32;
        let mut v = v;
        if v < 0 {
            v = 0;
        } else if v >= 16 {
            v = 15;
        }
        c.set_u8(p + enc_member::WEIGHTS, ((old & 0xF) as i32 + v.wrapping_mul(16)) as u8);
        enc_reset_weights(c, a >> 16, 1);
    }
    r
}

pub fn ms_battle_check(c: &mut Ctx) -> i32 {
    if ms_battle_get_status(c) != 0 || c.i8(g_BtlEncountRequest) != 0 {
        return 1;
    }
    0
}

pub fn ms_battle_chr_start(c: &mut Ctx) -> i32 {
    (call::<u32>(c, F_MsGetChrTop, &[]) != 0) as i32
}

pub fn ms_battle_get_num(c: &mut Ctx) -> i32 {
    if ms_battle_get_status(c) != 0 {
        let idx = c.i16(btl + gs::FIELD_INDEX) as i32;
        let entry = c.word(btl + gs::FIELDS).wrapping_add((idx as u32).wrapping_mul(field::SIZE));
        let id = c.i16(entry + field::ID) as i32;
        let member = c.word(btl + gs::CURRENT_MEMBER);
        return id.wrapping_shl(16) | c.u8(member + enc_member::SCENE_ID) as i32;
    }
    0
}

pub fn ms_battle_encount_flag(c: &mut Ctx, flag: i32) {
    c.set_u8(g_BtlEncountFade, (flag & 1) as u8);
}

pub fn ms_btl_bridge_event2_btl(c: &mut Ctx) {
    let n = call::<i32>(c, F_AtelGetEventActorTotal, &[]);
    for i in 0..n {
        let mut not_found: i32;
        let bind_id = call::<i32>(c, F_AtelGetEventBindIdFromID, &[i.into()]);
        let mut chr_idx: i32 = 0xFF;
        let char_id = call::<i32>(c, F_AtelGetEventCharIDFromID, &[i.into()]);
        let handle = call::<u32>(c, F_AtelGetEventCharHandleFromID, &[i.into()]);
        let mut link = call::<i32>(c, F_AtelGetEventActorLinkWork, &[i.into()]);
        let pc = call::<i32>(c, F_AtelGetBindPCFromID, &[i.into()]);

        not_found = -1;
        if bind_id == ATEL_BIND_CHARACTER && handle != 0 {
            link |= ATEL_RELEASE_MOTION_GROUPS;
            let mut found: u32 = 0;
            if (pc as u32) != ATEL_PC_NONE && pc >= 0 && pc < 0x1C {
                let bc = call::<u32>(c, F_MsGetChr, &[pc.into()]);
                let cid = c.int(bc + btl_chr::MODEL_ID);
                if c.i8(bc + btl_chr::IN_USE) != 0 && c.word(bc + btl_chr::CHR) == 0 && cid == char_id {
                    chr_idx = pc;
                    found = bc;
                }
            }
            if found == 0 {
                for j in 0..0x1F {
                    let bc = call::<u32>(c, F_MsGetChr, &[j.into()]);
                    let cid = c.int(bc + btl_chr::MODEL_ID);
                    if c.i8(bc + btl_chr::IN_USE) != 0 && c.word(bc + btl_chr::CHR) == 0 && cid == char_id {
                        chr_idx = j;
                        found = bc;
                        break;
                    }
                }
            }
            if found != 0 {
                for w in 0..2 {
                    let wp = call::<u32>(c, F_MsGetWeapon, &[chr_idx.into(), w.into()]);
                    let wid = call::<u16>(c, F_AtelGetEventElemCharIDFromID, &[i.into(), w.into()]) as i32;
                    let attach = call::<i32>(c, F_AtelGetEventElemHandleFromID, &[i.into(), w.into()]) as u32;
                    if wid != 0 && attach != 0 {
                        let mut ok = false;
                        let st = call::<i32>(c, F_AtelGetEventElemPosFromID, &[i.into(), w.into()]);
                        if c.word(wp + btl_chr::CHR) == 0 {
                            c.set_u8(wp + btl_chr::BIND_ELEMENT, st as u8);
                            ok = true;
                            c.set_word(wp + btl_chr::CHR, attach);
                            c.set_int(wp + btl_chr::MODEL_ID, wid);
                        }
                        if !ok {
                            if w == 0 {
                                link |= ATEL_RELEASE_ATTACHMENT_0;
                            } else {
                                link |= ATEL_RELEASE_ATTACHMENT_1;
                            }
                        }
                    }
                }
                not_found = 0;
                c.set_word(found + btl_chr::CHR, handle);
            }
            if not_found != 0 {
                link |= ATEL_RELEASE_CHARACTER;
                link |= ATEL_RELEASE_ATTACHMENT_0;
                link |= ATEL_RELEASE_ATTACHMENT_1;
            }
        }
        call::<()>(c, F_AtelSetEventActorLinkWork, &[i.into(), ((link & 0xFF) as u8).into()]);
    }
}

pub fn ms_battle_get_chr_dispose_flag(_c: &mut Ctx) -> i32 {
    1
}

pub fn ms_battle_cursor_type(c: &mut Ctx) -> i8 {
    c.i8(g_MsBattleCursorType)
}

pub fn ms_battle_get_font_address(c: &mut Ctx) -> u32 {
    if c.i8(btl + gs::BATTLE_PHASE) != 0 {
        return c.word(scene_bank(1) + bank::TRANSFER_DATA);
    }
    0
}

pub fn ms_battle_is_started_by_script(c: &mut Ctx) -> u8 {
    c.u8(g_BtlStartedByScript)
}

pub fn ms_get_battle_scene(c: &mut Ctx) -> i32 {
    let mut r = 0;
    if c.i8(btl + gs::BATTLE_PHASE) != 0 && c.word(btl + gs::CURRENT_FIELD) != 0 {
        let field_entry = c.word(btl + gs::CURRENT_FIELD);
        let id = c.i16(field_entry + field::ID) as i32;
        let member = c.word(btl + gs::CURRENT_MEMBER);
        r = id.wrapping_shl(16).wrapping_add(c.u8(member + enc_member::SCENE_ID) as i32);
    }
    r
}

pub fn ms_get_file_size(c: &mut Ctx, a: i32, b: i32, idx: i32) -> i32 {
    let mut sz2 = 0;
    cd_f10(c, a);
    let sz1 = cd_f14(c, idx);
    if call::<i32>(c, F_MsGetCheckEnglish, &[]) != 0 {
        cd_f10(c, b);
        sz2 = cd_f14(c, idx);
        if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
            cd_f10(c, a);
        }
    }
    if sz1 > sz2 {
        sz1
    } else {
        sz2
    }
}

pub fn ms_battle_read_data(c: &mut Ctx) -> i32 {
    let mut r = 0;
    let mut i = 0;
    while ms_battle_read_data_nb(c, i) != 0 {
        r = -1;
        cd_f8(c, 0);
        i += 1;
    }
    r
}

pub fn ms_battle_read_data_nb(c: &mut Ctx, reset: i32) -> i32 {
    let mut r = 0;
    if call::<i32>(c, F_MsGetCheckEnglish, &[]) != 0 {
        let cur = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        if cur != c.int(g_MsBattleDataLang) {
            r = -1;
            if reset == 0 {
                c.set_int(g_MsBattleReadState, 0);
                c.set_int(g_MsBattleReadStep, 0);
            }
            match c.int(g_MsBattleReadState) {
                0 => {
                    call::<()>(c, F_MsBattleExe, &[(-1i32).into(), 0i32.into(), 0i32.into(), 1i32.into()]);
                    c.set_int(g_MsBattleReadState, 1);
                }
                1 => {
                    call::<i32>(c, F_MsBtlReadSetScene, &[]);
                    ms_btl_script_record_shift(c);
                    c.set_int(g_MsBattleReadState, 2);
                }
                2 => {
                    let step = c.int(g_MsBattleReadStep);
                    if kernel_load_tables(c, step) != 0 {
                        c.set_int(g_MsBattleReadStep, step.wrapping_add(1));
                    } else {
                        c.set_int(g_MsBattleReadStep, 0);
                        c.set_int(g_MsBattleReadState, 3);
                    }
                }
                3 => {
                    let step = c.int(g_MsBattleReadStep);
                    if ms_battle_preload_menu_text(c, step) != 0 {
                        c.set_int(g_MsBattleReadStep, step.wrapping_add(1));
                    } else {
                        c.set_int(g_MsBattleReadStep, 0);
                        c.set_int(g_MsBattleReadState, 4);
                    }
                }
                4 => {
                    call::<i32>(c, F_MsImportantRead, &[]);
                    c.set_int(g_MsBattleReadState, 5);
                }
                5 => {
                    call::<()>(c, F_MsWeaponNameRead, &[]);
                    c.set_int(g_MsBattleReadState, 6);
                }
                6 => {
                    call::<()>(c, F_eiAbmSetLang, &[]);
                    c.set_int(g_MsBattleReadState, 7);
                }
                _ => {
                    c.set_int(g_MsBattleDataLang, cur);
                    r = 0;
                }
            }
        }
    }
    r
}

pub fn kernel_load_tables(c: &mut Ctx, which: i32) -> i32 {
    let mut r = -1;
    match which {
        0 => {
            let v = ms_get_file_size(c, 13, 7, 2);
            c.set_u16(btl + gs::COMMAND_TABLE_SIZE, v as u16);
            if c.word(btl + gs::COMMAND_TABLE) == 0 {
                mem_align(c);
                let size = c.u16(btl + gs::COMMAND_TABLE_SIZE) as i32;
                let p = alloc(c, size, g_MsCommandMemLabel);
                c.set_word(btl + gs::COMMAND_TABLE, p);
                let p = c.word(btl + gs::COMMAND_TABLE);
                let size = c.u16(btl + gs::COMMAND_TABLE_SIZE) as i32;
                mem_check_regist(c, p, size);
            }
            let t = c.word(btl + gs::COMMAND_TABLE);
            cd_read_file(c, 2, t);
        }
        1 => {
            let v = ms_get_file_size(c, 13, 7, 8);
            c.set_u16(btl + gs::PLAYER_TABLE_SIZE, v as u16);
            if c.word(btl + gs::PLAYER_TABLE) == 0 {
                mem_align(c);
                let size = c.u16(btl + gs::PLAYER_TABLE_SIZE) as i32;
                let p = alloc(c, size, g_MsPlyRomMemLabel);
                c.set_word(btl + gs::PLAYER_TABLE, p);
                let p = c.word(btl + gs::PLAYER_TABLE);
                let size = c.u16(btl + gs::PLAYER_TABLE_SIZE) as i32;
                mem_check_regist(c, p, size);
            }
            let t = c.word(btl + gs::PLAYER_TABLE);
            cd_read_file(c, 8, t);
        }
        2 => {
            let v = ms_get_file_size(c, 13, 7, 9);
            c.set_u16(btl + gs::AUTO_ABILITY_TABLE_SIZE, v as u16);
            if c.word(btl + gs::AUTO_ABILITY_TABLE) == 0 {
                mem_align(c);
                let size = c.u16(btl + gs::AUTO_ABILITY_TABLE_SIZE) as i32;
                let p = alloc(c, size, g_MsAutoAbilityMemLabel);
                c.set_word(btl + gs::AUTO_ABILITY_TABLE, p);
                let p = c.word(btl + gs::AUTO_ABILITY_TABLE);
                let size = c.u16(btl + gs::AUTO_ABILITY_TABLE_SIZE) as i32;
                mem_check_regist(c, p, size);
            }
            let t = c.word(btl + gs::AUTO_ABILITY_TABLE);
            cd_read_file(c, 9, t);
        }
        3 => {
            let v = ms_get_file_size(c, 13, 7, 13);
            c.set_u16(btl + gs::ITEM_TABLE_SIZE, v as u16);
            if c.word(btl + gs::ITEM_TABLE) == 0 {
                mem_align(c);
                let size = c.u16(btl + gs::ITEM_TABLE_SIZE) as i32;
                let p = alloc(c, size, g_MsItemMemLabel);
                c.set_word(btl + gs::ITEM_TABLE, p);
                let p = c.word(btl + gs::ITEM_TABLE);
                let size = c.u16(btl + gs::ITEM_TABLE_SIZE) as i32;
                mem_check_regist(c, p, size);
            }
            let t = c.word(btl + gs::ITEM_TABLE);
            cd_read_file(c, 13, t);
        }
        4 => {
            let id = ms_get_file_size(c, 13, 7, 19);
            if c.word(btl + gs::MONSTER_COMMAND1_TABLE) == 0 {
                mem_align(c);
                let p = alloc(c, id, g_MsMonMagic1MemLabel);
                c.set_word(btl + gs::MONSTER_COMMAND1_TABLE, p);
                let p = c.word(btl + gs::MONSTER_COMMAND1_TABLE);
                mem_check_regist(c, p, id);
            }
            let t = c.word(btl + gs::MONSTER_COMMAND1_TABLE);
            cd_read_file(c, 19, t);
        }
        5 => {
            let id = ms_get_file_size(c, 13, 7, 20);
            if c.word(btl + gs::MONSTER_COMMAND2_TABLE) == 0 {
                mem_align(c);
                let p = alloc(c, id, g_MsMonMagic2MemLabel);
                c.set_word(btl + gs::MONSTER_COMMAND2_TABLE, p);
                let p = c.word(btl + gs::MONSTER_COMMAND2_TABLE);
                mem_check_regist(c, p, id);
            }
            let t = c.word(btl + gs::MONSTER_COMMAND2_TABLE);
            cd_read_file(c, 20, t);
        }
        _ => {
            r = 0;
        }
    }
    r
}

pub fn ms_battle_preload_menu_text(c: &mut Ctx, idx: i32) -> i32 {
    let v = c.i8(g_MsMenuTextPreloadIds + idx as u32);
    let mut r = 0;
    if v >= 0 {
        r = -1;
        call::<i32>(c, F_MsMenuReadText, &[(v as i32).into(), 1i32.into()]);
    }
    r
}

pub fn ms_btl_script_record_shift(c: &mut Ctx) {
    let src = scene_bank(1);
    let dst = scene_bank(0);
    let mut k = 0;
    while k < bank::SIZE {
        let v = c.word(src + k);
        c.set_word(dst + k, v);
        k += 4;
    }
    c.set_u8(btl + gs::BATTLE_PHASE, 0);
    c.set_word(scene_bank(1) + bank::HANDLE, 0);
}

game! {
    F_MsBattleMemInit => ms_battle_mem_init();
    F_MsSetCountryName => ms_set_country_name(u32) -> i32;
    F_MsEffectInit => ms_effect_init();
    F_ResetEncountExe => reset_encount_exe(i32);
    F_MsBattleWater => ms_battle_water() -> i8;
    F_Enc_ResetWeights => enc_reset_weights(i32, i32);
    F_MsFldGetScene => ms_fld_get_scene(u32, u32, u32, u32) -> u32;
    F_MsBattleInitAtEvent => ms_battle_init_at_event(i32);
    F_MsBattleDisposeAtEvent => ms_battle_dispose_at_event();
    F_Enc_ResetAll => enc_reset_all(i32);
    F_MsBattleAllFree => ms_battle_all_free();
    F_MsBattleFree => ms_battle_free();
    F_MsBtlScriptRecordFree => ms_btl_script_record_free(i32);
    F_MsBtlFreeEffectMem => ms_btl_free_effect_mem();
    F_MsBattleCursorCalc => ms_battle_cursor_calc();
    F_MsBattleExeSetIndex => ms_battle_exe_set_index(i32, i32) -> i32;
    F_MsBattleGetStatus => ms_battle_get_status() -> i8;
    F_MsBattleIsStartReady => ms_battle_is_start_ready() -> i8;
    F_MsBtlEncountEffect => ms_btl_encount_effect(i32, u32) -> i32;
    F_MsBattleStartReady => ms_battle_start_ready() -> i32;
    F_MsBattleGetMapCircleOn => ms_battle_get_map_circle_on() -> i8;
    F_MsBattleEncountExe => ms_battle_encount_exe(i32, i32, f32) -> i32;
    F_MsWalkAbilityProcess => ms_walk_ability_process(f32);
    F_MsBattleLabelExe => ms_battle_label_exe(i32, i32, i32) -> i32;
    F_MsBattleExeClear => ms_battle_exe_clear() -> i32;
    F_Enc_ResetSceneWeights => enc_reset_scene_weights(i32);
    F_MsFldGetSceneHigh => ms_fld_get_scene_high(i32) -> i32;
    F_Enc_SetGroupWeight => enc_set_group_weight(i32, i32) -> i32;
    F_MsBattleCheck => ms_battle_check() -> i32;
    F_MsBattleChrStart => ms_battle_chr_start() -> i32;
    F_MsBattleGetNum => ms_battle_get_num() -> i32;
    F_MsBattleEncountFlag => ms_battle_encount_flag(i32);
    F_MsBtlBridgeEvent2Btl => ms_btl_bridge_event2_btl();
    F_MsBattleGetChrDisposeFlag => ms_battle_get_chr_dispose_flag() -> i32;
    F_MsBattleCursorType => ms_battle_cursor_type() -> i8;
    F_MsBattleGetFontAddress => ms_battle_get_font_address() -> u32;
    F_MsBattleIsStartedByScript => ms_battle_is_started_by_script() -> u8;
    F_MsGetBattleScene => ms_get_battle_scene() -> i32;
    F_MsGetFileSize => ms_get_file_size(i32, i32, i32) -> i32;
    F_MsBattleReadData => ms_battle_read_data() -> i32;
    F_MsBattleReadDataNB => ms_battle_read_data_nb(i32) -> i32;
    F_Kernel_LoadTables => kernel_load_tables(i32) -> i32;
    F_MsBattlePreloadMenuText => ms_battle_preload_menu_text(i32) -> i32;
    F_MsBtlScriptRecordShift => ms_btl_script_record_shift();
}
