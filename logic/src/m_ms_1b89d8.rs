//! Battle setup of the characters and monsters: their slots, their commands, their equipment lists and the item and window memory.
use crate::prelude::*;

/// Offsets in `BtlChr`.
mod chr {
    pub const MODEL_ID: u32 = 0x04;
    pub const MOTION_GROUP_ID: u32 = 0x08;
    pub const ID: u32 = 0x0c;
    pub const BIND_ELEMENT: u32 = 0x0d;
    pub const CHR_NUM: u32 = 0x0e;
    pub const IN_USE: u32 = 0x10;
    pub const OWNS_RESOURCES: u32 = 0x11;
    pub const SPECIAL_WEAPON_ID: u32 = 0x13;
    pub const OWNER_ID: u32 = 0x14;
    pub const SHOWN: u32 = 0x15;
    pub const VISIBLE: u32 = 0x16;
    pub const VISIBLE_OUT: u32 = 0x1b;
    pub const VISIBLE_OUT_ON: u32 = 0x1c;
    pub const WEAPON_VISIBLE: u32 = 0x1d;
    pub const BIND_EFFECT_PENDING: u32 = 0x1e;
    pub const SYSTEM_MOTION_TYPE: u32 = 0x20;
    pub const MOTION_DISPOSE_FLAG: u32 = 0x21;
    pub const MODEL_DISPOSE_FLAG: u32 = 0x22;
    pub const FAST_MODEL_FLAG: u32 = 0x23;
    pub const MODEL_ON: u32 = 0x24;
    pub const SHADOW_ENTRY: u32 = 0x25;
    pub const SHADOW_REQUESTS: u32 = 0x26;
    pub const SHADOW_MODES: u32 = 0x2a;
    pub const BODY_HIT_FLAG: u32 = 0x2d;
    pub const BODY_HIT_REQUESTS: u32 = 0x2e;
    pub const EN_MAP_ID: u32 = 0x32;
    pub const GRAVITY_MODE: u32 = 0x34;
    pub const HIDE_CALC: u32 = 0x37;
    pub const MOTION_REQUEST_ON: u32 = 0x39;
    pub const OPACITY: u32 = 0x40;
    pub const SPECULAR: u32 = 0x44;
    pub const MONSTER_FILE: u32 = 0x48;
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Y: u32 = 0x64;
    pub const SCALE_Z: u32 = 0x68;
    pub const BIND_SCALE: u32 = 0x6c;
    pub const CURRENT_MOTION: u32 = 0xb0;
    pub const WAIT_MOTION: u32 = 0xb1;
    pub const NEXT_MOTION: u32 = 0xb2;
    pub const DEATH_PATTERN: u32 = 0xb5;
    pub const DEFAULT_DEATH_PATTERN: u32 = 0xb6;
    pub const CENTER_CHR_FLAG: u32 = 0xb8;
    pub const DEATH_RETURN: u32 = 0xb9;
    pub const MOTION_SPEED: u32 = 0xbc;
    pub const MOTION_SPEED_NORMAL: u32 = 0xc0;
    pub const SCALE_MULTIPLIER: u32 = 0xc6;
    pub const ATTACK_MOTION_TYPE: u32 = 0xc8;
    pub const RETURN_MOTION_TYPE: u32 = 0xc9;
    pub const FOOT_SOUND_ON: u32 = 0xcf;
    pub const DIRECTION_CHANGE_EFFECT: u32 = 0xdd;
    pub const DAMAGE_CHR: u32 = 0xe2;
    pub const NECK_TARGET_FLAG: u32 = 0xf7;
    pub const HEAD_TARGET_ID: u32 = 0xf8;
    pub const WIN_POSE: u32 = 0xfb;
    pub const APPEAR_MOTION_FLAG: u32 = 0xfd;
    pub const LINK_PARENT: u32 = 0xff;
    pub const NUMBER_PRINT_ELEMENT: u32 = 0x102;
    pub const HIT_REACTION_FLAGS: u32 = 0x107;
    pub const WEAK_MOTION: u32 = 0x10f;
    pub const TURN_FRAMES: u32 = 0x170;
    pub const RETURN_TURN_FRAMES: u32 = 0x172;
    pub const IDLE2_PROBABILITY: u32 = 0x178;
    pub const ATTACK_INC_SPEED: u32 = 0x179;
    pub const ATTACK_DEC_SPEED: u32 = 0x17a;
    pub const ATTACK_DISTANCE: u32 = 0x17c;
    pub const F180: u32 = 0x180;
    pub const F184: u32 = 0x184;
    pub const CUE_MOVE_ACCEL: u32 = 0x190;
    pub const CUE_MOVE_SPEED: u32 = 0x194;
    pub const F198: u32 = 0x198;
    pub const WEIGHT: u32 = 0x19c;
    pub const BATTLE_POS_TOLERANCE: u32 = 0x1b0;
    pub const BATTLE_POSITION_KIND: u32 = 0x1bd;
    pub const BATTLE_POSITION_INDEX: u32 = 0x1be;
    pub const HEIGHT_MODE: u32 = 0x1cc;
    pub const BATTLE_HEIGHT: u32 = 0x1f4;
    pub const PARAMS: u32 = 0x200;
    pub const DAMAGE: u32 = 0x434;
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88;
    pub const CONDITION_ESCAPED: u32 = 0xa8d;
    pub const EXIST_FLAG: u32 = 0xa92;
    pub const BLOW_EXIST_FLAG: u32 = 0xa93;
    pub const COMMAND_USE_ON: u32 = 0xa94;
    pub const NAME_CONVERT_ON: u32 = 0xa95;
    pub const ACTION_ON: u32 = 0xa96;
    pub const CTB_LIST_ON: u32 = 0xa97;
    pub const HP_LIST_ON: u32 = 0xa98;
    pub const CURSOR_ON: u32 = 0xa99;
    pub const EFFECT_TARGET_FLAG: u32 = 0xa9a;
    pub const EVENT_FLAG: u32 = 0xa9e;
    pub const INPUT_CUE_INDEX: u32 = 0xaa4;
    pub const COMMAND_CUE_INDEX: u32 = 0xaa5;
    pub const AUTO_INPUT: u32 = 0xab3;
    pub const CURSOR_ELEMENT: u32 = 0xab9;
    pub const EFFECT_HIT_COUNT: u32 = 0xace;
    pub const FACF: u32 = 0xacf;
    pub const AFTERIMAGE_ALLOWED: u32 = 0xad5;
    pub const EFFECT_LEVEL: u32 = 0xaec;
    pub const INFO_INDEX: u32 = 0xc34;
    pub const DETAIL_INDEX: u32 = 0xc35;
}

/// Offsets in `BattleChrParams`, as offsets in `BtlChr`.
mod params {
    pub const EQUIPMENT_IDS: u32 = super::chr::PARAMS + 0x52;
    pub const MAX_HP: u32 = super::chr::PARAMS + 0x54;
    pub const MAX_MP: u32 = super::chr::PARAMS + 0x58;
    pub const CURRENT_HP: u32 = super::chr::PARAMS + 0x90;
    pub const CURRENT_MP: u32 = super::chr::PARAMS + 0x94;
    pub const RECOVERY_BATTLES: u32 = super::chr::PARAMS + 0x198;
    pub const GUARDED_ID: u32 = super::chr::PARAMS + 0x194;
    pub const STATUS_FLAGS: u32 = super::chr::PARAMS + 0xc6;
    pub const STATUS_TURNS: u32 = super::chr::PARAMS + 0xc8;
    pub const STATUS_FLAGS2: u32 = super::chr::PARAMS + 0xd6;
    pub const STAT_LEVELS: u32 = super::chr::PARAMS + 0x11e;
    pub const KNOWN_COMMANDS: u32 = super::chr::PARAMS + 0x124;
    pub const COMMAND_USE_FLAGS: u32 = super::chr::PARAMS + 0x150;
    pub const EXTRA_COMMAND_COUNT: u32 = super::chr::PARAMS + 0x18b;
    pub const EXTRA_COMMANDS: u32 = super::chr::PARAMS + 0x1da;
    pub const EXTRA_COMMAND_POSITIONS: u32 = super::chr::PARAMS + 0x1e2;
}

/// Number of timed status effects (`BTL_TIMED_COUNT`).
const BTL_TIMED_COUNT: u32 = 13;
const BTL_POS_PARTY: u8 = 3;
const BTL_POS_SUMMON: u8 = 4;
const BTL_POS_MONSTER: u8 = 5;

/// Offsets in `GameState btl`.
mod btl_state {
    pub const UNDERWATER: u32 = 0x20fe;
    /// `btl.sceneBanks[1].scene`
    pub const SCENE: u32 = 0xf0;
}

/// Offsets in `BattleSceneConfig`.
mod scene_cfg {
    pub const MONSTER_IDS: u32 = 0xc;
}

/// Offsets in `ExcelTable` and `ExcelRange`.
mod excel {
    pub const RANGES: u32 = 8;
    pub const RANGE_SIZE: u32 = 12;
    pub const FIRST_ID: u32 = 0;
    pub const LAST_ID: u32 = 2;
    pub const STRIDE: u32 = 4;
    pub const RECORD_BYTES: u32 = 6;
    pub const DATA_OFFSET: u32 = 8;
}

/// Offsets in `BtlItemSlot`.
mod itemslot {
    pub const SIZE: u32 = 0x118;
}

/// Offsets in `BtlPlyWin`.
mod btlwin {
    pub const SIZE: u32 = 0x478;
    pub const COMMANDS: u32 = 0x0;
    pub const LEFT: u32 = 0x28;
    pub const RIGHT: u32 = 0x38;
    pub const GROUP2: u32 = 0x48;
    pub const GROUP1: u32 = 0x78;
    pub const GROUP3: u32 = 0xa8;
    pub const GROUP14: u32 = 0xe8;
    pub const GROUP4: u32 = 0x128;
}

/// Offsets in `PartySlot`.
mod party {
    pub const SIZE: u32 = 0x94;
    pub const PARTY_FLAGS: u32 = 0x2c;
    pub const COMMAND_BITS: u32 = 0x3e;
}

/// Offsets in `g_SaveData`.
mod save {
    pub const PARTY_RESERVE: u32 = 0x3d5b;
    pub const SHARED_COMMAND_BITS: u32 = 0x3d6c;
    pub const ITEM_IDS: u32 = 0x3ecc;
    pub const ITEM_COUNTS: u32 = 0x40cc;
}

/// Offsets in `SaveEquipment`.
mod equip {
    pub const SIZE: u32 = 0x16;
    pub const OCCUPIED: u32 = 0x2;
    pub const FLAGS: u32 = 0x3;
    pub const OWNER: u32 = 0x4;
    pub const KIND: u32 = 0x5;
}

/// Offsets in `PlayerCommandData`.
mod plycmd {
    pub const SIZE: u32 = 0x60;
    pub const MENU_FLAGS: u32 = 0x16;
    pub const SUBMENU: u32 = 0x17;
    pub const COMMAND_GROUP: u32 = 0x18;
    pub const COMMAND_OWNER: u32 = 0x19;
    pub const FLAGS: u32 = 0x1c;
}

/// Offsets in `BtlDamageSlot`.
mod damage {
    pub const SIZE: u32 = 0x2d8;
    pub const ID: u32 = 0x2;
}

fn chr_of(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetChr, &[id.into()])
}

fn mon_of(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetMon, &[id.into()])
}

/// `&btl_ply_win[id]`
fn ply_win(c: &Ctx, id: i32) -> u32 {
    c.word(btl_ply_win).wrapping_add((id as u32).wrapping_mul(btlwin::SIZE))
}

/// `&g_SavePartySlots[id]`
fn party_slot(id: i32) -> u32 {
    g_SavePartySlots.wrapping_add((id as u32).wrapping_mul(party::SIZE))
}

/// Whether a saved equipment of this kind, owned by `id` and not equipped elsewhere, exists.
fn owns_equipment(c: &mut Ctx, id: i32, kind: u8) -> bool {
    for j in 0..200u32 {
        let e = g_SaveEquipment + j * equip::SIZE;
        if c.u8(e + equip::OCCUPIED) != 0
            && c.u8(e + equip::KIND) == kind
            && c.u8(e + equip::OWNER) as i32 == id
            && ((c.u8(e + equip::FLAGS) >> 1) & 1) == 0
        {
            return true;
        }
    }
    false
}

/// Distance between two characters, minus their widths.
pub fn ms_get_chr_between_dist(c: &mut Ctx, a: i32, b: i32) -> f32 {
    with_stack(c, 32, |c, p| {
        let (va, vb) = (p, p + 16);
        call::<i32>(c, F_MsGetChrPos, &[a.into(), va.into()]);
        let ra = call::<f32>(c, F_MsGetChrWidth, &[a.into()]);
        call::<i32>(c, F_MsGetChrPos, &[b.into(), vb.into()]);
        let rb = call::<f32>(c, F_MsGetChrWidth, &[b.into()]);
        let len = call::<f32>(c, F_MsPointLen2D, &[va.into(), vb.into()]);
        fsub(fsub(len, ra), rb)
    })
}

/// Looks up the record of an ID in an Excel table; `strings_out` receives the string pool.
pub fn ms_get_excel_data(c: &mut Ctx, id: i32, table: u32, strings_out: u32) -> u32 {
    let first = table + excel::RANGES;
    let mut range = first;
    let mut i: i32 = 0;
    while i < c.i16(table) as i32 {
        let first_id = c.u16(range + excel::FIRST_ID) as i32;
        let last_id = c.u16(range + excel::LAST_ID) as i32;
        if id >= first_id && id <= last_id {
            let record_bytes = c.u16(range + excel::RECORD_BYTES) as u32;
            let data_offset = c.word(range + excel::DATA_OFFSET);
            if strings_out != 0 {
                c.set_word(strings_out, table.wrapping_add(data_offset).wrapping_add(record_bytes));
            }
            let stride = c.u16(range + excel::STRIDE) as i32;
            return table
                .wrapping_add(data_offset)
                .wrapping_add((id - first_id).wrapping_mul(stride) as u32);
        }
        i += 1;
        range = range.wrapping_add(excel::RANGE_SIZE);
    }
    /* Unknown IDs use the first record and its string pool. */
    if strings_out != 0 {
        let record_bytes = c.u16(first + excel::RECORD_BYTES) as u32;
        let data_offset = c.word(first + excel::DATA_OFFSET);
        c.set_word(strings_out, table.wrapping_add(data_offset).wrapping_add(record_bytes));
    }
    table.wrapping_add(c.word(first + excel::DATA_OFFSET))
}

/// Number of IDs in one range of an Excel table.
pub fn ms_get_excel_data_num(c: &mut Ctx, table: u32, i: i32) -> i32 {
    let range = table + excel::RANGES + (i as u32).wrapping_mul(excel::RANGE_SIZE);
    c.u16(range + excel::LAST_ID) as i32 - c.u16(range + excel::FIRST_ID) as i32 + 1
}

pub fn ms_btl_init_item_mem(c: &mut Ctx) {
    c.set_word(g_BtlItemMem, 0);
    c.set_word(btl_ply_win, 0);
}

pub fn ms_btl_get_item_mem(c: &mut Ctx) {
    let items = call::<u32>(
        c,
        F_user_malloc,
        &[(31 * itemslot::SIZE).into(), 5i32.into(), g_MsBtlItemGetMemLabel.into(), (-1i32).into()],
    );
    c.set_word(g_BtlItemMem, items);
    if items != 0 {
        call::<()>(c, F_MsStructClear, &[items.into(), (31 * itemslot::SIZE).into()]);
    }
    let win = call::<u32>(
        c,
        F_user_malloc,
        &[(31 * btlwin::SIZE).into(), 5i32.into(), g_MsBtlPlyWinMemLabel.into(), (-1i32).into()],
    );
    c.set_word(btl_ply_win, win);
    if win != 0 {
        call::<()>(c, F_MsStructFill, &[win.into(), (31 * btlwin::SIZE).into(), 0xFFi32.into()]);
    }
}

pub fn ms_btl_free_item_mem(c: &mut Ctx) {
    let items = c.word(g_BtlItemMem);
    if items != 0 {
        call::<()>(c, F_user_free, &[items.into(), 5i32.into()]);
        c.set_word(g_BtlItemMem, 0);
    }
    let win = c.word(btl_ply_win);
    if win != 0 {
        call::<()>(c, F_user_free, &[win.into(), 5i32.into()]);
        c.set_word(btl_ply_win, 0);
    }
}

/// Sets the model and motion group of a character from its number; returns the index.
pub fn ms_get_chr_id(c: &mut Ctx, o: u32) -> i32 {
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut r: i32 = 0;
    let cmd = c.u16(o + chr::CHR_NUM) as i32;
    let i = cmd & 0xFFF;
    match cmd >> 12 {
        0 => {
            b = c.int(g_MsChrModelIds.wrapping_add((i as u32).wrapping_mul(4)));
            if i == 6 && call::<u8>(c, F_AtelGetAlbhedRikku, &[6i32.into()]) != 0 {
                a = 0x29;
                c.set_u8(o + chr::WEAPON_VISIBLE, 0);
            } else {
                a = b;
            }
            r = i;
        }
        1 => {
            b = i + 0x1000;
            r = i;
            a = b;
        }
        _ => {}
    }
    c.set_int(o + chr::MOTION_GROUP_ID, b);
    c.set_int(o + chr::MODEL_ID, a);
    r
}

/// Clamps `val` to `lo..=hi`.
pub fn ms_check_range(_c: &mut Ctx, val: i32, lo: i32, hi: i32) -> i32 {
    let mut val = val;
    if val < lo {
        val = lo;
    }
    if val > hi {
        val = hi;
    }
    val
}

pub fn ms_check_status(c: &mut Ctx) {
    for i in 0..0x1F {
        let o = chr_of(c, i);
        if c.i8(o + chr::IN_USE) != 0 {
            let hp = c.int(o + params::CURRENT_HP);
            let max_hp = c.int(o + params::MAX_HP);
            let v = ms_check_range(c, hp, 0, max_hp);
            c.set_int(o + params::CURRENT_HP, v);
            let mp = c.int(o + params::CURRENT_MP);
            let max_mp = c.int(o + params::MAX_MP);
            let v = ms_check_range(c, mp, 0, max_mp);
            c.set_int(o + params::CURRENT_MP, v);
        }
    }
}

pub fn ms_set_ram_chr_data(c: &mut Ctx) {
    call::<()>(c, F_MsStructClear, &[g_MsPlayerCommandData.into(), plycmd::SIZE.into()]);
    for i in 0..0x5Di32 {
        let o = chr_of(c, i);
        c.set_u8(o + chr::ID, i as u8);
        c.set_u8(o + chr::OWNER_ID, i as u8);
        c.set_u8(o + chr::SPECIAL_WEAPON_ID, 0xFF);
        c.set_u8(o + chr::OWNS_RESOURCES, 1);
        c.set_u8(o + chr::MODEL_ON, 1);
        c.set_u8(o + chr::HIDE_CALC, 1);
        let (a, b): (u8, u8) = if c.i8(btl + btl_state::UNDERWATER) != 0 {
            (if i <= 0x11 { 3 } else { 1 }, 0)
        } else {
            (1, 1)
        };
        c.set_u8(o + chr::SHADOW_MODES + 2, 3);
        c.set_u8(o + chr::MOTION_DISPOSE_FLAG, 1);
        c.set_u8(o + chr::MODEL_DISPOSE_FLAG, 1);
        c.set_u8(o + chr::SHADOW_ENTRY, b);
        c.set_u8(o + chr::SHADOW_REQUESTS + 1, 0xFF);
        c.set_u8(o + chr::SHADOW_REQUESTS + 2, 0xFF);
        c.set_u8(o + chr::SHADOW_MODES, 0);
        c.set_u8(o + chr::SHADOW_MODES + 1, 1);
        c.set_u8(o + chr::SHADOW_REQUESTS, b);
        c.set_u8(o + chr::SYSTEM_MOTION_TYPE, a);
    }
    for i in 0..0x1F {
        let o = chr_of(c, i);
        ms_clear_damage_slots(c, o);
        c.set_u8(o + chr::EXIST_FLAG, 1);
        c.set_u8(o + chr::BLOW_EXIST_FLAG, 1);
        c.set_u8(o + chr::COMMAND_USE_ON, 1);
        c.set_u16(o + chr::EVENT_FLAG, 0xFF);
        c.set_float(o + chr::OPACITY, 1.0);
        c.set_float(o + chr::SPECULAR, 1.0);
        c.set_u8(o + chr::SHOWN, 1);
        c.set_u8(o + chr::VISIBLE_OUT, 1);
        c.set_u8(o + chr::VISIBLE_OUT_ON, 0);
        c.set_u8(o + chr::WEAPON_VISIBLE, 1);
        for j in 0..4u32 {
            c.set_u8(o + chr::VISIBLE + j, 1);
        }
        c.set_u8(o + chr::BODY_HIT_FLAG, 1);
        for j in 0..4u32 {
            c.set_u8(o + chr::BODY_HIT_REQUESTS + j, 1);
        }
        c.set_u8(o + chr::FAST_MODEL_FLAG, 1);
        c.set_u8(o + chr::DAMAGE_CHR, i as u8);
        c.set_u8(o + chr::CURSOR_ELEMENT, 1);
        c.set_u8(o + chr::INPUT_CUE_INDEX, 0xFF);
        c.set_u8(o + chr::COMMAND_CUE_INDEX, 0xFF);
        c.set_u8(o + chr::EFFECT_HIT_COUNT, 8);
        c.set_u8(o + chr::FACF, 1);
        c.set_int(o + chr::EFFECT_LEVEL, 1);
        c.set_u8(o + chr::AFTERIMAGE_ALLOWED, 1);
        c.set_u8(o + chr::WAIT_MOTION, 0x10);
        call::<()>(c, F_MsMagicEffectSet, &[i.into(), o.into()]);
        c.set_u16(o + chr::MOTION_SPEED, 0x100);
        c.set_u16(o + chr::MOTION_SPEED_NORMAL, 0x100);
        c.set_u8(o + chr::SCALE_MULTIPLIER, 8);
        c.set_float(o + chr::ATTACK_DISTANCE, 40.0);
        c.set_u8(o + chr::WIN_POSE, 1);
        c.set_u8(o + chr::DIRECTION_CHANGE_EFFECT, 1);
        c.set_u8(o + chr::LINK_PARENT, 0xFF);
        c.set_u8(o + chr::NUMBER_PRINT_ELEMENT, 0xFF);
        c.set_u8(o + chr::NEXT_MOTION, 0xFF);
        c.set_u8(o + chr::WEAK_MOTION, 0);
        c.set_u8(o + chr::ATTACK_MOTION_TYPE, 0);
        c.set_u8(o + chr::RETURN_MOTION_TYPE, 0);
        c.set_u8(o + chr::FOOT_SOUND_ON, 1);
        c.set_u8(o + chr::HEAD_TARGET_ID, 0xFF);
        c.set_u8(o + chr::INFO_INDEX, 0xFF);
        c.set_u8(o + chr::DETAIL_INDEX, 0xFF);
        c.set_float(o + chr::SCALE_X, 1.0);
        c.set_float(o + chr::SCALE_Y, 1.0);
        c.set_float(o + chr::SCALE_Z, 1.0);
        c.set_float(o + chr::BIND_SCALE, 1.0);
        c.set_u8(o + chr::CURRENT_MOTION, 0xFF);
        c.set_float(o + chr::F180, 0.0);
        c.set_float(o + chr::F184, 0.0);
        c.set_float(o + chr::CUE_MOVE_SPEED, 3.0);
        c.set_float(o + chr::F198, 3.0);
        c.set_float(o + chr::CUE_MOVE_ACCEL, 0.4);
        c.set_u16(o + chr::TURN_FRAMES, 6);
        c.set_u16(o + chr::RETURN_TURN_FRAMES, 6);
        /* j is 4 after the two loops above. */
        c.set_u8(o + chr::IDLE2_PROBABILITY, 4);
        c.set_u8(o + chr::ATTACK_INC_SPEED, 0x20);
        c.set_u8(o + chr::ATTACK_DEC_SPEED, 0x20);
        c.set_float(o + chr::WEIGHT, 50.0);
        c.set_float(o + chr::BATTLE_POS_TOLERANCE, 0.2);
        c.set_u8(o + chr::EN_MAP_ID, 1);
        c.set_float(o + chr::BATTLE_HEIGHT, 0.0);
        c.set_u8(o + chr::HEIGHT_MODE, 1);
        c.set_u8(o + params::GUARDED_ID, 0xFF);
        let underwater = c.i8(btl + btl_state::UNDERWATER) != 0;
        c.set_u8(o + chr::GRAVITY_MODE, if underwater { 0 } else { 1 });
        let w = call::<u32>(c, F_MsGetWeapon, &[i.into(), 0i32.into()]);
        c.set_u16(w + chr::CHR_NUM, (i + 0x5000) as u16);
        c.set_u8(w + chr::BIND_ELEMENT, 0xE);
        let w = call::<u32>(c, F_MsGetWeapon, &[i.into(), 1i32.into()]);
        c.set_u16(w + chr::CHR_NUM, (i + 0x5100) as u16);
        c.set_u8(w + chr::BIND_ELEMENT, 0xF);
    }
    for i in 0..3u32 {
        let id = c.u8(g_SaveInParty + i);
        if id != 0xFF {
            let o = chr_of(c, id as i32);
            c.set_u8(o + chr::BATTLE_POSITION_INDEX, i as u8);
            c.set_u8(o + chr::IN_USE, 1);
            c.set_u8(o + chr::PARTICIPATION_ACTIVE, 1);
            if i == 1 {
                c.set_u8(o + chr::CENTER_CHR_FLAG, i as u8);
            }
        }
        c.set_u8(g_BtlParty + i, id);
    }
    for i in 3..7u32 {
        c.set_u8(g_BtlParty + i, 0xFF);
    }
    for i in 0..0x11u32 {
        let v = c.u8(g_SaveData + save::PARTY_RESERVE + i);
        c.set_u8(g_MsPartyReserveList + i, v);
    }
    for i in 0..0x12i32 {
        let o = chr_of(c, i);
        let joined = call::<i32>(c, F_MsGetSavePlyJoin, &[i.into()]);
        if joined == 1 || c.i8(o + chr::IN_USE) != 0 {
            c.set_u8(o + chr::IN_USE, 1);
            c.set_u8(o + chr::ACTION_ON, 1);
            c.set_u8(o + chr::EFFECT_TARGET_FLAG, 1);
            c.set_u8(o + chr::CTB_LIST_ON, 1);
            c.set_u8(o + chr::HP_LIST_ON, 1);
            c.set_u8(o + chr::CURSOR_ON, 1);
        }
    }
    for i in 0..0x12i32 {
        let o = chr_of(c, i);
        c.set_u8(o + chr::NAME_CONVERT_ON, 1);
        c.set_u16(o + chr::CHR_NUM, i as u16);
        ms_get_chr_id(c, o);
        call::<()>(c, F_MsSetRamChr, &[0i32.into(), i.into()]);
        for j in 0..2i32 {
            let w = call::<u32>(c, F_MsGetWeapon, &[i.into(), j.into()]);
            let eq = c.u8(o + params::EQUIPMENT_IDS + j as u32);
            let model = call::<i32>(c, F_MsGetSaveWeaponModel, &[eq.into()]);
            c.set_int(w + chr::MODEL_ID, model);
        }
    }
    for i in 0..0x1F {
        let o = chr_of(c, i);
        if call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) != 0 {
            c.set_u8(o + chr::DEATH_PATTERN, 3);
            c.set_u8(o + chr::DEFAULT_DEATH_PATTERN, 3);
            c.set_u8(o + chr::APPEAR_MOTION_FLAG, 3);
            c.set_u8(o + chr::BATTLE_POSITION_KIND, BTL_POS_MONSTER);
        } else {
            c.set_u8(o + chr::DEATH_PATTERN, 0);
            c.set_u8(o + chr::DEFAULT_DEATH_PATTERN, 0);
            if call::<i32>(c, F_MsGetRamChrSummon, &[i.into()]) != 0 {
                c.set_u8(o + chr::BATTLE_POSITION_INDEX, (i - 8) as u8);
                c.set_u8(o + chr::BATTLE_POSITION_KIND, BTL_POS_SUMMON);
                c.set_u8(o + chr::BIND_EFFECT_PENDING, 1);
                c.set_u8(o + chr::APPEAR_MOTION_FLAG, 8);
                c.set_u8(o + chr::DEATH_RETURN, 1);
                c.set_u8(o + chr::AFTERIMAGE_ALLOWED, 0);
                if i == 0x10 {
                    c.set_u8(o + chr::CENTER_CHR_FLAG, 1);
                }
            } else {
                c.set_u8(o + chr::BATTLE_POSITION_KIND, BTL_POS_PARTY);
                c.set_u8(o + chr::APPEAR_MOTION_FLAG, 8);
                c.set_u8(o + chr::NECK_TARGET_FLAG, 1);
            }
        }
    }
    let mut j: i32 = 0;
    for i in 0..8i32 {
        let o = mon_of(c, i);
        let scene = c.word(btl + btl_state::SCENE);
        let monster_id = c.u16(scene + scene_cfg::MONSTER_IDS + (i as u32) * 2);
        c.set_u16(o + chr::CHR_NUM, monster_id);
        ms_get_chr_id(c, o);
        if c.u16(o + chr::CHR_NUM) != 0xFFFF {
            let id = c.u16(o + chr::CHR_NUM);
            let bits = call::<u32>(c, F_MsGetSaveMonsterMeet, &[]);
            call::<()>(c, F_MsSetMonsterCheck, &[(id as i32).into(), bits.into()]);
            c.set_u8(o + chr::BATTLE_POSITION_INDEX, j as u8);
            j += 1;
            c.set_u8(o + chr::AUTO_INPUT, 1);
            c.set_u8(o + chr::IN_USE, 1);
            c.set_u8(o + chr::MOTION_REQUEST_ON, 1);
            c.set_u8(o + chr::ACTION_ON, 1);
            c.set_u8(o + chr::EFFECT_TARGET_FLAG, 1);
            c.set_u8(o + chr::CTB_LIST_ON, 1);
            c.set_u8(o + chr::HP_LIST_ON, 1);
            c.set_u8(o + chr::CURSOR_ON, 1);
            c.set_u8(o + chr::PARTICIPATION_ACTIVE, 1);
            c.set_u8(o + chr::HIT_REACTION_FLAGS, 3);
        }
    }
}

pub fn ms_set_ram_mon_data(c: &mut Ctx) {
    for i in 0..8i32 {
        let o = mon_of(c, i);
        if c.i8(o + chr::IN_USE) != 0 {
            call::<()>(c, F_MsSetRamChr, &[0i32.into(), (i + 0x14).into()]);
        }
    }
}

pub fn ms_get_chr_command_flag(c: &mut Ctx, id: i32, n: i32) -> i32 {
    let o = chr_of(c, id);
    let mut r = 0;
    let n = n & 0xFFF;
    let m = 1 << (n & 15);
    let i = (n / 16) as u32;
    if (c.u16(o + params::KNOWN_COMMANDS + i * 2) as i32 & m) != 0 {
        r = 1;
    }
    if (c.u16(o + params::COMMAND_USE_FLAGS + i * 2) as i32 & m) != 0 {
        r |= 2;
    }
    r
}

pub fn ms_set_ram_chr_command(c: &mut Ctx, id: i32, n: i32, on: i32) {
    let o = chr_of(c, id);
    let n = n & 0xFFF;
    let i = (n / 16) as u32;
    let m = 1 << (n & 15);
    let at = o + params::KNOWN_COMMANDS + i * 2;
    if on != 0 {
        let v = c.u16(at) as i32 | m;
        c.set_u16(at, v as u16);
    } else {
        let v = c.u16(at) as i32 & !m;
        c.set_u16(at, v as u16);
    }
}

pub fn ms_set_ram_chr_command_use(c: &mut Ctx, id: i32, n: i32, on: i32) {
    let o = chr_of(c, id);
    let n = n & 0xFFF;
    let i = (n / 16) as u32;
    let m = 1 << (n & 15);
    let at = o + params::COMMAND_USE_FLAGS + i * 2;
    if on != 0 {
        let v = c.u16(at) as i32 | m;
        c.set_u16(at, v as u16);
    } else {
        let v = c.u16(at) as i32 & !m;
        c.set_u16(at, v as u16);
    }
}

pub fn ms_chr_unable_to_act(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    let o = chr_of(c, id);
    if c.int(o + params::CURRENT_HP) <= 0
        || c.i8(o + chr::COMMAND_USE_ON) == 0
        || c.i8(o + chr::CONDITION_ESCAPED) != 0
        || c.u8(o + params::RECOVERY_BATTLES) != 0
    {
        r = 1;
    }
    r
}

pub fn ms_get_command_use(c: &mut Ctx, id: i32, cmd: i32) -> i32 {
    let i = cmd & 0xFFF;
    let mut r = 0;
    match cmd >> 12 {
        3 => {
            let o = chr_of(c, id);
            let w = (i / 16) as u32;
            let m = 1 << (cmd & 0xF);
            if (c.u16(o + params::COMMAND_USE_FLAGS + w * 2) as i32 & m) != 0 {
                r = 1;
            }
            if cmd == 0x30FF {
                for k in 15..18i32 {
                    if ms_chr_unable_to_act(c, k) != 0 {
                        r = 1;
                        break;
                    }
                }
            }
        }
        0 => {
            if ms_chr_unable_to_act(c, i) != 0 {
                r = 1;
            }
        }
        2 => {
            if cmd == c.u16(g_BtlPendingUseItem) as i32
                && call::<i32>(c, F_MsGetSaveItemNum, &[cmd.into()]) <= 0
            {
                r = 1;
            }
        }
        _ => {}
    }
    r
}

pub fn ms_set_command_use(c: &mut Ctx, id: i32, cmd: i32, on: i32) {
    let i = cmd & 0xFFF;
    match cmd >> 12 {
        0 => {
            let o = chr_of(c, i);
            c.set_u8(o + chr::COMMAND_USE_ON, on as u8);
        }
        3 => {
            let o = chr_of(c, id);
            let w = (i / 16) as u32;
            let m = 1 << (cmd & 0xF);
            let at = o + params::COMMAND_USE_FLAGS + w * 2;
            if on != 0 {
                let v = c.u16(at) as i32 | m;
                c.set_u16(at, v as u16);
            } else {
                let v = c.u16(at) as i32 & !m;
                c.set_u16(at, v as u16);
            }
        }
        _ => {}
    }
}

/// -1 when the bit of `n` is set in the 16-bit table `bits`, 0 otherwise.
pub fn ms_check_id_bit(c: &mut Ctx, bits: u32, n: i32) -> i32 {
    let n = n & 0xFFF;
    let mask = 1 << (n & 15);
    if (c.i16(bits + (n / 16) as u32 * 2) as i32 & mask) != 0 {
        return -1;
    }
    0
}

pub fn ms_clear_status(c: &mut Ctx, id: i32, dead: i32) {
    let o = chr_of(c, id);
    c.set_u16(o + params::STATUS_FLAGS, 0);
    for i in 0..BTL_TIMED_COUNT {
        c.set_u8(o + params::STATUS_TURNS + i, 0);
    }
    c.set_u16(o + params::STATUS_FLAGS2, 0);
    for i in 0..6u32 {
        c.set_u8(o + params::STAT_LEVELS + i, 0);
    }
    call::<i32>(c, F_MsLimitStatusProcess, &[id.into(), o.into(), 0i32.into()]);
    let flags = c.u16(o + params::STATUS_FLAGS) as i32;
    c.set_u16(o + params::STATUS_FLAGS, ((flags & 0xFFFE) | (dead & 1)) as u16);
}

pub fn ms_clear_damage_slots(c: &mut Ctx, p: u32) {
    for i in 0..2u32 {
        c.set_u8(p + chr::DAMAGE + i * damage::SIZE + damage::ID, 0xFF);
    }
}

pub fn ms_set_ram_chr_ability(c: &mut Ctx, id: i32, o: u32) {
    let dst = o + params::KNOWN_COMMANDS;
    let ps = party_slot(id);
    for i in 0..6u32 {
        let v = c.u16(ps + party::COMMAND_BITS + i * 2);
        c.set_u16(dst + i * 2, v);
    }
    for i in 0..16u32 {
        let v = c.u16(g_SaveData + save::SHARED_COMMAND_BITS + i * 2);
        c.set_u16(dst + (6 + i) * 2, v);
    }
    let is_yojimbo = id == 0xE;
    let is_magus = id >= 0xF && id <= 0x11;
    for i in 0..0x140i32 {
        let cmd_addr = call::<u32>(c, F_MsGetRomPlyCommand, &[i.into(), 0u32.into()]);
        let kind = c.u8(cmd_addr + plycmd::MENU_FLAGS) & 0xF8;
        if kind == 8 {
            let mut has: i32 = 0;
            let sub = c.u8(cmd_addr + plycmd::SUBMENU) as i32;
            for j in 0..0x140i32 {
                let c2 = call::<u32>(c, F_MsGetRomPlyCommand, &[j.into(), 0u32.into()]);
                if (c.u8(c2 + plycmd::MENU_FLAGS) & 7) == 0
                    && c.u8(c2 + plycmd::COMMAND_GROUP) as i32 == sub
                    && (ms_get_chr_command_flag(c, id, j) & 1) != 0
                {
                    has = 1;
                    break;
                }
            }
            match sub {
                6 | 17 => {
                    for j in 0..0x70u32 {
                        if c.u16(g_SaveData + save::ITEM_IDS + j * 2) != 0
                            && c.u8(g_SaveData + save::ITEM_COUNTS + j) != 0
                        {
                            has = 1;
                        }
                    }
                }
                5 => {
                    for j in 8..0x12u32 {
                        if (c.u8(g_SavePartySlots + j * party::SIZE + party::PARTY_FLAGS) & 1) != 0 {
                            has = 1;
                            break;
                        }
                    }
                }
                7 => {
                    if owns_equipment(c, id, 0) {
                        has = 1;
                    }
                }
                15 => {
                    if owns_equipment(c, id, 1) {
                        has = 1;
                    }
                }
                10 => {
                    let before = has;
                    has = with_stack(c, 4, |c, p| {
                        c.set_int(p, before);
                        call::<u32>(c, F_MsGetBattleList, &[sub.into(), p.into()]);
                        let v = c.int(p);
                        if v != 0 {
                            1
                        } else {
                            v
                        }
                    });
                }
                _ => {}
            }
            /* kind is 8 here, so the command bit is always set. */
            ms_set_ram_chr_command(c, id, i, has);
        }
        let owner = c.u8(cmd_addr + plycmd::COMMAND_OWNER);
        if owner == 0xFF {
            if is_yojimbo || is_magus {
                ms_set_ram_chr_command(c, id, i, 0);
            }
        } else if owner as i32 != id {
            ms_set_ram_chr_command(c, id, i, 0);
        }
    }
    for i in 0..0x140i32 {
        let cmd_addr = call::<u32>(c, F_MsGetRomPlyCommand, &[i.into(), 0u32.into()]);
        let cmd_id = i + 0x3000;
        let mut list: u32 = 0;
        let mut max: i32 = 0;
        if (c.u8(cmd_addr + plycmd::MENU_FLAGS) & 7) == 0 {
            let win = ply_win(c, id);
            match c.u8(cmd_addr + plycmd::COMMAND_GROUP) {
                1 => {
                    list = win + btlwin::GROUP1;
                    max = 0x18;
                }
                2 => {
                    list = win + btlwin::GROUP2;
                    max = 0x18;
                }
                3 => {
                    list = win + btlwin::GROUP3;
                    max = 0x20;
                }
                14 => {
                    list = win + btlwin::GROUP14;
                    max = 0x20;
                }
                4 => {
                    list = win + btlwin::GROUP4;
                    max = 0x18;
                }
                _ => {}
            }
        } else {
            let flags = c.word(cmd_addr + plycmd::FLAGS);
            let win = ply_win(c, id);
            if ((flags >> 12) & 1) != 0 {
                list = win + btlwin::LEFT;
                max = 8;
            } else if ((flags >> 11) & 1) != 0 {
                list = win + btlwin::RIGHT;
                max = 8;
            } else {
                list = win + btlwin::COMMANDS;
                max = 0x14;
            }
        }
        let mut on = ms_get_chr_command_flag(c, id, i) & 1;
        let mut empty: i32 = -1;
        if list != 0 {
            for j in 0..max {
                let v = c.u16(list + (j as u32) * 2);
                if v == 0xFF && empty < 0 {
                    empty = j;
                }
                if v as i32 == cmd_id {
                    if on == 0 {
                        c.set_u16(list + (j as u32) * 2, 0xFF);
                    } else {
                        on = -1;
                    }
                }
            }
            if on > 0 && empty >= 0 {
                c.set_u16(list + (empty as u32) * 2, cmd_id as u16);
            }
        }
    }
    let win = ply_win(c, id);
    call::<()>(c, F_MsSortCommand, &[win.into()]);
    let mut i: u32 = 0;
    while i < c.u8(o + params::EXTRA_COMMAND_COUNT) as u32 {
        let cmd_id = c.u16(o + params::EXTRA_COMMANDS + i * 2) as i32;
        let pos = c.u8(o + params::EXTRA_COMMAND_POSITIONS + i) as i32;
        let win = ply_win(c, id);
        let mut j: i32 = 7;
        while j > pos {
            let v = c.u16(win + btlwin::LEFT + (j as u32 - 1) * 2);
            c.set_u16(win + btlwin::LEFT + (j as u32) * 2, v);
            j -= 1;
        }
        c.set_u16(win + btlwin::LEFT + (pos as u32) * 2, cmd_id as u16);
        i += 1;
    }
}

game! {
    F_MsGetChrBetweenDist => ms_get_chr_between_dist(i32, i32) -> f32;
    F_MsGetExcelData => ms_get_excel_data(i32, u32, u32) -> u32;
    F_MsGetExcelDataNum => ms_get_excel_data_num(u32, i32) -> i32;
    F_MsBtlInitItemMem => ms_btl_init_item_mem();
    F_MsBtlGetItemMem => ms_btl_get_item_mem();
    F_MsBtlFreeItemMem => ms_btl_free_item_mem();
    F_MsGetChrID => ms_get_chr_id(u32) -> i32;
    F_MsCheckRange => ms_check_range(i32, i32, i32) -> i32;
    F_MsCheckStatus => ms_check_status();
    F_MsSetRamChrData => ms_set_ram_chr_data();
    F_MsSetRamMonData => ms_set_ram_mon_data();
    F_MsGetChrCommandFlag => ms_get_chr_command_flag(i32, i32) -> i32;
    F_MsSetRamChrCommand => ms_set_ram_chr_command(i32, i32, i32);
    F_MsSetRamChrCommandUse => ms_set_ram_chr_command_use(i32, i32, i32);
    F_MsChrUnableToAct => ms_chr_unable_to_act(i32) -> i32;
    F_MsGetCommandUse => ms_get_command_use(i32, i32) -> i32;
    F_MsSetCommandUse => ms_set_command_use(i32, i32, i32);
    F_MsCheckIdBit => ms_check_id_bit(u32, i32) -> i32;
    F_MsClearStatus => ms_clear_status(i32, i32);
    F_MsClearDamageSlots => ms_clear_damage_slots(u32);
    F_MsSetRamChrAbility => ms_set_ram_chr_ability(i32, u32);
}
