//! Battle weapons, equipment, message queue, motion bin, memory checks and voice stream (tu_209, 0x1e08f0-0x1e1f40).
use crate::prelude::*;

/// BtlChr fields.
mod bchr {
    pub const CHR: u32 = 0x00;
    pub const MODEL_ID: u32 = 0x04;
    pub const MOTION_GROUP_ID: u32 = 0x08;
    pub const IS_SPECIAL_WEAPON: u32 = 0x12;
    pub const OWNER_ID: u32 = 0x14;
    pub const SYSTEM_MOTION_TYPE: u32 = 0x20;
    pub const MOTION_READY: u32 = 0x38;
    pub const PACKET_PENDING: u32 = 0x3a;
    pub const NO_DISPOSE: u32 = 0x3e;
    pub const FILE_BUFFER: u32 = 0x48;
    pub const MOTION_SIGNALS: u32 = 0x5c;
    pub const MOTION_SIGNAL_COUNT: u32 = 0xe9;
    pub const COMMAND_TYPE: u32 = 0x106;
    pub const NEAR_MOTION: u32 = 0x10a;
    pub const MOTION_BIN_ENTRY: u32 = 0x1b8;
    pub const EQUIPMENT_IDS: u32 = 0x252;
    pub const TARGETS: u32 = 0xa80;
    pub const EFFECT_STATE: u32 = 0xabb;
    pub const ABD: u32 = 0xabd;
    pub const EFFECT_HIT_COUNT: u32 = 0xace;
    pub const HIT_EFFECT_ON: u32 = 0xad6;
    pub const HIT_SOUND_ON: u32 = 0xad9;
    pub const SOUND_HIT_COUNT: u32 = 0xada;
    pub const WEAPON_READ_SLOT: u32 = 0xc24;
    pub const WEAPON_READ_ITEM: u32 = 0xc26;
    pub const EFFECT_OVERLAY: u32 = 0xc4c;
}

/// SaveEquipment fields and size.
mod equip {
    pub const NAME_ID: u32 = 0x0;
    pub const OCCUPIED: u32 = 0x2;
    pub const FLAGS: u32 = 0x3;
    pub const EQUIPPED_BY: u32 = 0x6;
    pub const SIZE: u32 = 0x16;
}

/// PartySlot fields and size.
mod party {
    pub const WEAPON: u32 = 0x2d;
    pub const ARMOR: u32 = 0x2e;
    pub const SIZE: u32 = 0x94;
}

/// BattleRewards fields.
mod rewards {
    pub const EQUIPMENT_COUNT: u32 = 0xd2;
    pub const EQUIPMENT: u32 = 0xfe;
}

/// BattleMessageQueue fields.
mod mq {
    pub const DRAW_RESULT: u32 = 0x0;
    pub const ENTRIES: u32 = 0x4;
    pub const COUNT: u32 = 0x34;
    pub const HEAD: u32 = 0x35;
    pub const REMAINING: u32 = 0x36;
    pub const SKIP_BELOW: u32 = 0x37;
}

/// BattleMessage fields and size.
mod bmsg {
    pub const OP: u32 = 0x0;
    pub const SKIP_BELOW: u32 = 0x1;
    pub const DURATION: u32 = 0x2;
    pub const ARG0: u32 = 0x4;
    pub const ARG1: u32 = 0x8;
    pub const SIZE: u32 = 0xc;
}

/// GameState fields.
mod gs {
    pub const SCENE_BANKS: u32 = 0xb4;
    pub const LAST_MESSAGE: u32 = 0x1980;
    pub const VOICE_STREAM_ID: u32 = 0x2020;
    pub const PENDING_SYSTEM_MESSAGE: u32 = 0x2024;
    pub const PAD_BUTTONS: u32 = 0x2034;
    pub const PREV_PAD_BUTTONS: u32 = 0x2038;
    pub const MESSAGES: u32 = 0x2040;
    pub const REG_MOTION_FLAG: u32 = 0x20ff;
}

/// BattleSceneBank field.
mod scene {
    pub const MESSAGES: u32 = 0x14;
}

/// SaveData field.
mod save {
    pub const MONSTER_CAPTURES: u32 = 0x420c;
}

/// SysVt fields (function pointers).
mod sysvt {
    pub const READ_FILE: u32 = 0x0;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

/// BattleTextOffset field.
mod text {
    pub const OFFSET: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
}

/// The battle message queue, inside the battle state.
const MQ: u32 = btl + gs::MESSAGES;
/// Capacity of the battle message queue.
const MESSAGE_CAPACITY: i32 = 4;

pub fn ms_weapon_dispose(c: &mut Ctx, kind: i32, i: i32, flags: i32, p: u32) {
    if p == 0 {
        return;
    }
    let chr = c.word(p + bchr::CHR);
    if chr != 0 {
        if (flags & 8) != 0 {
            call::<i32>(c, F_Ch_ModelPurgePacket, &[chr.into(), 1i32.into()]);
            c.set_u8(p + bchr::PACKET_PENDING, 1);
        }
        if (flags & 1) != 0 {
            call::<()>(c, F_Ch_Dispose, &[chr.into()]);
            c.set_word(p + bchr::CHR, 0);
        }
    }
    let group = c.int(p + bchr::MOTION_GROUP_ID);
    if group != 0 && (flags & 4) != 0 && c.u8(p + bchr::NO_DISPOSE) == 0 {
        let motion_type = c.i8(p + bchr::SYSTEM_MOTION_TYPE) as i32;
        call::<()>(c, F_ChN_DisposeSystemMGRP, &[group.into(), motion_type.into()]);
        c.set_int(p + bchr::MOTION_GROUP_ID, 0);
        c.set_u8(p + bchr::MOTION_READY, 0);
    }
    let model = c.int(p + bchr::MODEL_ID);
    if model != 0 && (flags & 2) != 0 && c.u8(p + bchr::NO_DISPOSE) == 0 {
        call::<i32>(c, F_ChN_DataDispose, &[model.into(), 0i32.into()]);
        c.set_int(p + bchr::MODEL_ID, 0);
    }
    let q = call::<u32>(c, F_MsGetWeaponSpecial, &[kind.into(), i.into()]);
    if q != 0 {
        call::<()>(c, F_MsBtlChrInfoFree, &[q.into()]);
        let src = c.word(p + bchr::CHR);
        c.set_word(q + bchr::CHR, src);
        let m = c.int(p + bchr::MODEL_ID);
        c.set_int(q + bchr::MODEL_ID, m);
        let g = c.int(p + bchr::MOTION_GROUP_ID);
        c.set_int(q + bchr::MOTION_GROUP_ID, g);
        let r = c.u8(p + bchr::MOTION_READY);
        c.set_u8(q + bchr::MOTION_READY, r);
    }
}

pub fn ms_weapon_read_set(c: &mut Ctx, bc: u32, a: i32, b: i32) {
    if c.i8(bc + bchr::EFFECT_STATE) == 0 {
        c.set_u8(bc + bchr::EFFECT_STATE, 8);
        c.set_u8(bc + bchr::WEAPON_READ_SLOT, a as u8);
        c.set_u16(bc + bchr::WEAPON_READ_ITEM, (b & 0xFFF) as u16);
    }
}

pub fn ms_weapon_read(c: &mut Ctx, id: i32, slot: i32, item: i32) {
    let id = id & 0xFF;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let item = item & 0xFFF;
    if c.i8(bc + bchr::EFFECT_STATE) == 9 {
        let wp = (bc + bchr::EQUIPMENT_IDS).wrapping_add(slot as u32);
        let cur = c.u8(wp);
        let old_mdl = call::<i32>(c, F_MsGetSaveWeaponModel, &[cur.into()]);
        let new_mdl = call::<i32>(c, F_MsGetSaveWeaponModel, &[item.into()]);
        call::<()>(c, F_MsEquipSaveWeapon, &[id.into(), slot.into(), item.into()]);
        c.set_u8(wp, item as u8);
        let w = call::<u32>(c, F_MsGetWeapon, &[id.into(), slot.into()]);
        c.set_word(bc + bchr::EFFECT_OVERLAY, 0);
        c.set_u8(bc + bchr::EFFECT_STATE, 10);
        call::<()>(c, F_MsSetSaveParam, &[id.into()]);
        if old_mdl != new_mdl {
            c.set_u8(bc + bchr::ABD, 1);
            ms_weapon_dispose(c, id, slot, 7, w);
            if slot == 0 {
                call::<()>(c, F_MsEffectWeaponFree, &[id.into()]);
                call::<()>(c, F_MsSEPchrClear, &[bc.into(), 1i32.into()]);
                let buf = c.word(bc + bchr::FILE_BUFFER);
                if buf != 0 {
                    call::<()>(c, F_user_free, &[buf.into(), 5i32.into()]);
                    c.set_word(bc + bchr::FILE_BUFFER, 0);
                }
            }
            c.set_int(w + bchr::MODEL_ID, new_mdl);
            let mask = 1i32.wrapping_shl(slot as u32);
            call::<()>(c, F_MsBtlReadCueRegistChrWeapon, &[id.into(), mask.into()]);
            if slot == 0 {
                call::<()>(
                    c,
                    F_MsBtlReadCueRegist,
                    &[3i32.into(), id.into(), id.into(), 0i32.into(), 9i32.into()],
                );
            }
        } else {
            c.set_u8(bc + bchr::ABD, 0);
            ms_weapon_fade_in(c, id, slot, 8);
        }
    }
}

pub fn ms_weapon_set_transparent(c: &mut Ctx, id: i32, a: i32, b: i32) {
    let bc = call::<u32>(c, F_MsGetWeapon, &[id.into(), a.into()]);
    let chr = c.word(bc + bchr::CHR);
    if chr != 0 {
        call::<()>(c, F_Ch_SetTransparent, &[chr.into(), 0.0f32.into(), b.into()]);
    }
}

pub fn ms_weapon_fade_in(c: &mut Ctx, a: i32, b: i32, frames: i32) {
    let bc = call::<u32>(c, F_MsGetWeapon, &[a.into(), b.into()]);
    let w = c.word(bc + bchr::CHR);
    if w != 0 {
        call::<()>(c, F_Ch_SetTransparent, &[w.into(), 0.0f32.into(), 0i32.into()]);
        call::<()>(c, F_Ch_SetTransparent, &[w.into(), 1.0f32.into(), frames.into()]);
    }
}

pub fn ms_equipment_has_unmarked(c: &mut Ctx) -> i32 {
    for i in 0..200u32 {
        let p = g_SaveEquipment + i * equip::SIZE;
        if c.u8(p + equip::OCCUPIED) != 0 {
            let f = c.u8(p + equip::FLAGS);
            if ((f >> 3) & 1) != 0 && ((f >> 1) & 1) == 0 {
                return 1;
            }
        }
    }
    0
}

pub fn ms_equipment_mark_first(c: &mut Ctx, clear: i32) -> i32 {
    for i in 0..200u32 {
        let p = g_SaveEquipment + i * equip::SIZE;
        if c.u8(p + equip::OCCUPIED) != 0 && ((c.u8(p + equip::FLAGS) >> 3) & 1) != 0 {
            let f = c.u8(p + equip::FLAGS);
            if clear != 0 {
                c.set_u8(p + equip::FLAGS, f & 0xFD);
            } else {
                c.set_u8(p + equip::FLAGS, f | 2);
            }
            return 1;
        }
    }
    0
}

pub fn ms_change_weapon_invisible(c: &mut Ctx, arg: i32, flag: i32) {
    let slot = (arg as u8) as i32;
    if slot < 7 {
        let p = g_SavePartySlots + (slot as u32) * party::SIZE;
        for i in 0..2 {
            let id = if i == 0 {
                c.u8(p + party::WEAPON)
            } else {
                c.u8(p + party::ARMOR)
            };
            if id != 0xFF {
                let e = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), 0u32.into()]);
                let f = c.u8(e + equip::FLAGS) as i32;
                let nf = (f & !2) | ((flag & 1) << 1);
                c.set_u8(e + equip::FLAGS, nf as u8);
            }
        }
    }
}

pub fn ms_change_weapon_wakka(c: &mut Ctx, a: i32) -> i32 {
    for i in 0..200u32 {
        let p = g_SaveEquipment + i * equip::SIZE;
        if c.u8(p + equip::OCCUPIED) != 0
            && ((c.u8(p + equip::FLAGS) >> 3) & 1) != 0
            && ((c.u8(p + equip::FLAGS) >> 1) & 1) == 0
        {
            call::<u32>(c, F_MsFieldItemGetMes, &[a.into()]);
            if c.i8(btlgetdata_mes + rewards::EQUIPMENT_COUNT) > 0 {
                let h0 = c.u16(p + equip::NAME_ID);
                let b2 = c.u8(p + equip::OCCUPIED);
                let b6 = c.u8(p + equip::EQUIPPED_BY);
                let src = btlgetdata_mes + rewards::EQUIPMENT;
                for k in 0..equip::SIZE {
                    let v = c.u8(src + k);
                    c.set_u8(p + k, v);
                }
                c.set_u16(p + equip::NAME_ID, h0);
                c.set_u8(p + equip::OCCUPIED, b2);
                c.set_u8(p + equip::EQUIPPED_BY, b6);
            }
            return 1;
        }
    }
    0
}

pub fn ms_mem_check_init(c: &mut Ctx) {
    c.set_int(g_BtlMemCheck, 0x40);
    c.set_word(g_BtlMemCheckBuf, 0);
}

pub fn ms_mem_check_regist(c: &mut Ctx, _handle: u32, size: i32) {
    let size = size.wrapping_add(0x10);
    let add = (size.wrapping_add(0x3F) / 64).wrapping_mul(64);
    let cur = c.int(g_BtlMemCheck);
    c.set_int(g_BtlMemCheck, cur.wrapping_add(add));
}

pub fn ms_mem_check_sum(c: &mut Ctx, n: i32) {
    let cur = c.int(g_BtlMemCheck);
    let sz = n.wrapping_sub(cur).wrapping_sub(0x10);
    if sz > 0 {
        let size = (sz / 64).wrapping_mul(64);
        let buf = call::<u32>(
            c,
            F_user_malloc,
            &[size.into(), 5i32.into(), g_MsMemReserveLabel.into(), (-1i32).into()],
        );
        c.set_word(g_BtlMemCheckBuf, buf);
    }
    let cur2 = c.int(g_BtlMemCheck);
    if n < cur2 {
        call::<()>(c, F_MsBattleError, &[g_MsMemOverErrMsg.into()]);
    }
}

pub fn ms_mem_check_free(c: &mut Ctx) {
    let buf = c.word(g_BtlMemCheckBuf);
    if buf != 0 {
        call::<()>(c, F_user_free, &[buf.into(), 5i32.into()]);
        c.set_word(g_BtlMemCheckBuf, 0);
    }
}

pub fn ms_set_chr_command_type(c: &mut Ctx, id: u8, v: i32) {
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(bc + bchr::COMMAND_TYPE, v as u8);
}

pub fn ms_effect_signal(c: &mut Ctx, id: i32, a: i32, _b: i32) -> i32 {
    let mut ch = id & 0xFF;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[ch.into()]) != 0 && call::<u32>(c, F_MsGetChrTop, &[]) != 0 {
        let mut bc = call::<u32>(c, F_MsGetChr, &[ch.into()]);
        if c.i8(bc + bchr::IS_SPECIAL_WEAPON) != 0 {
            ch = c.u8(bc + bchr::OWNER_ID) as i32;
            bc = call::<u32>(c, F_MsGetChr, &[ch.into()]);
        }
        let sig = c.int(bc + bchr::MOTION_SIGNALS);
        c.set_int(bc + bchr::MOTION_SIGNALS, sig | 1i32.wrapping_shl(a as u32));
        match a {
            3..=8 => ms_effect_signal_motion(c, ch, bc, a),
            0 => {
                let n = c.u8(bc + bchr::MOTION_SIGNAL_COUNT);
                c.set_u8(bc + bchr::MOTION_SIGNAL_COUNT, n.wrapping_add(1));
                ms_effect_signal_damage(c, ch, bc, a);
            }
            9 => ms_effect_signal_damage(c, ch, bc, a),
            1 => ms_effect_signal_hit(c, ch, bc),
            2 => ms_effect_signal_avoid(c, ch, bc),
            _ => {}
        }
    }
    0
}

pub fn ms_effect_signal_damage(c: &mut Ctx, id: i32, bc: u32, a: i32) {
    let t = c.u8(bc + bchr::COMMAND_TYPE) as i32;
    match t {
        1 | 4 => {
            let first = call::<i32>(
                c,
                F_Battle_FirstSelectedActor,
                &[id.into(), (-16i32).into(), 0i32.into(), 1i32.into()],
            );
            let (r, fl, has) = with_stack(c, 12, |c, p| {
                let r = call::<i32>(
                    c,
                    F_MsGetDamageResult,
                    &[id.into(), first.into(), p.into(), (p + 4).into(), (p + 8).into()],
                );
                (r, c.int(p), c.int(p + 8))
            });
            if has != 0 {
                let mut k: i32 = 0xFF;
                match r {
                    6 => k = 0,
                    4 => k = 2,
                    0 | 1 | 17 => {}
                    _ => k = 1,
                }
                if k != 0xFF && c.i8(bc + bchr::HIT_SOUND_ON) != 0 {
                    let cnt = c.i16(bc + bchr::SOUND_HIT_COUNT) as i32;
                    if cnt >= 0 {
                        k = cnt;
                    }
                    if k != 0xFF {
                        call::<i32>(c, F_MsChrSePlay, &[id.into(), k.into()]);
                    }
                }
                if (fl & 7) != 0 && c.i8(bc + bchr::HIT_EFFECT_ON) != 0 {
                    let s = c.u8(bc + bchr::EFFECT_HIT_COUNT);
                    if s != 0 {
                        if (fl & 0x100) != 0 {
                            call::<u32>(c, F_MsEtCriticalEffect, &[id.into(), 0i32.into()]);
                        }
                        call::<i32>(
                            c,
                            F_MsSetChrEffect8,
                            &[id.into(), 0i32.into(), s.into(), 1i32.into()],
                        );
                    }
                }
            }
            if a != 0 {
                if a == 9 {
                    c.set_u8(bc + bchr::HIT_SOUND_ON, 0);
                    c.set_u8(bc + bchr::HIT_EFFECT_ON, 0);
                }
            } else if t == 1 {
                call::<i32>(c, F_MsSetDamage, &[id.into(), (-5i32).into(), 0i32.into()]);
            }
        }
        _ => {}
    }
}

pub fn ms_effect_signal_hit(c: &mut Ctx, id: i32, bc: u32) {
    let t0 = c.u8(bc + bchr::COMMAND_TYPE) as i32;
    match t0 {
        1 | 4 => {
            let k = call::<i32>(
                c,
                F_Battle_FirstSelectedActor,
                &[id.into(), (-16i32).into(), 0i32.into(), 1i32.into()],
            );
            let mut r = 1;
            let (t, out1) = with_stack(c, 8, |c, p| {
                let t = call::<i32>(
                    c,
                    F_MsGetDamageResult,
                    &[id.into(), k.into(), 0i32.into(), p.into(), (p + 4).into()],
                );
                (t, c.int(p + 4))
            });
            if out1 != 0 && (t == 1 || t == 0x11) {
                r = 0;
                if c.i8(bc + bchr::NEAR_MOTION) != 0 {
                    call::<i32>(c, F_MsChrSePlay, &[id.into(), 0x1Fi32.into()]);
                } else {
                    call::<i32>(c, F_MsChrSePlay, &[id.into(), 3i32.into()]);
                }
                call::<i32>(c, F_MsSetDamage, &[id.into(), (-5i32).into(), (-3i32).into()]);
            }
            if r != 0 {
                let targets = c.int(bc + bchr::TARGETS);
                call::<()>(c, F_MsClearBodyHitBits, &[targets.into()]);
            }
        }
        _ => {}
    }
}

pub fn ms_effect_signal_avoid(c: &mut Ctx, a: i32, bc: u32) {
    let t = c.u8(bc + bchr::COMMAND_TYPE) as i32;
    match t {
        1 | 4 => {
            call::<i32>(c, F_MsResetAvoidFlag, &[a.into(), (-5i32).into()]);
        }
        _ => {}
    }
}

pub fn ms_effect_signal_motion(c: &mut Ctx, id: i32, bc: u32, a: i32) {
    let t = c.u8(bc + bchr::COMMAND_TYPE) as i32;
    match t {
        1 | 4 => {
            let first = call::<i32>(
                c,
                F_Battle_FirstSelectedActor,
                &[id.into(), (-16i32).into(), 0i32.into(), 1i32.into()],
            );
            let r = with_stack(c, 4, |c, p| {
                call::<i32>(
                    c,
                    F_MsGetDamageResult,
                    &[id.into(), first.into(), 0i32.into(), 0i32.into(), p.into()],
                )
            });
            let mut v: i32 = -1;
            if r < 0 || (r > 1 && r != 17) {
                match a {
                    3 => v = 5,
                    4 => v = 6,
                    5 => v = 13,
                    6 => v = 14,
                    7 => v = 15,
                    8 => v = 16,
                    _ => {}
                }
            }
            if v >= 0 {
                call::<()>(c, F_MsSetDamageMotion, &[id.into(), (-5i32).into(), v.into()]);
            }
        }
        _ => {}
    }
}

pub fn ms_message_cue_init(c: &mut Ctx) {
    c.set_int(MQ + mq::DRAW_RESULT, 0);
    c.set_u8(MQ + mq::COUNT, 0);
    c.set_u8(MQ + mq::HEAD, 0);
    c.set_u8(MQ + mq::REMAINING, 0);
    c.set_u8(MQ + mq::SKIP_BELOW, 0);
}

pub fn ms_message_cue_regist(c: &mut Ctx, op: i32, arg0: i32, arg1: i32, skip_below: i32, duration: i32) -> i32 {
    let mut r = 0;
    let count = c.u8(MQ + mq::COUNT) as i32;
    if count < MESSAGE_CAPACITY {
        call::<()>(c, F_MsMenuCloseTitleWindow, &[0i32.into()]);
        r = 1;
        let head = c.u8(MQ + mq::HEAD) as i32;
        let count = c.u8(MQ + mq::COUNT) as i32;
        let idx = ((head + count) % MESSAGE_CAPACITY) as u32;
        let e = MQ + mq::ENTRIES + idx * bmsg::SIZE;
        c.set_u8(e + bmsg::OP, op as u8);
        c.set_int(e + bmsg::ARG0, arg0);
        c.set_int(e + bmsg::ARG1, arg1);
        c.set_u8(e + bmsg::SKIP_BELOW, skip_below as u8);
        c.set_u8(e + bmsg::DURATION, duration as u8);
        let n = c.u8(MQ + mq::COUNT);
        c.set_u8(MQ + mq::COUNT, n.wrapping_add(1));
    }
    r
}

pub fn ms_message_cue_process(c: &mut Ctx) -> i32 {
    let rem = c.i8(MQ + mq::REMAINING) as i32;
    if rem != 0 {
        c.set_u8(MQ + mq::REMAINING, (rem - 1) as u8);
    }
    while c.u8(MQ + mq::COUNT) != 0 {
        let r0 = c.int(MQ + mq::DRAW_RESULT);
        if r0 == 0 {
            let head = c.u8(MQ + mq::HEAD) as u32;
            let e = MQ + mq::ENTRIES + (head & 3) * bmsg::SIZE;
            let op = c.u8(e + bmsg::OP) as i32;
            let mut r: i32 = -1;
            match op {
                1 => {
                    let a0 = c.int(e + bmsg::ARG0);
                    let a1 = c.int(e + bmsg::ARG1);
                    r = call::<i32>(c, F_TOBtlDrawStdChrNameMessageWindow, &[a0.into(), a1.into()]);
                }
                4 => {
                    let a0 = c.int(e + bmsg::ARG0);
                    let a1 = c.int(e + bmsg::ARG1);
                    r = call::<i32>(c, F_TOBtlDrawGetItemMessageWindow, &[a0.into(), a1.into()]);
                }
                8 => {
                    let a0 = c.int(e + bmsg::ARG0);
                    r = call::<i32>(c, F_TOBtlDrawGetMoneyMessageWindow, &[a0.into()]);
                }
                5 => {
                    let a0 = c.int(e + bmsg::ARG0);
                    let a1 = c.int(e + bmsg::ARG1);
                    r = call::<i32>(c, F_TOBtlDrawCaptureMonsterMessageWindow, &[a0.into(), a1.into()]);
                }
                6 => {
                    call::<i32>(c, F_MsRegSEplay, &[0xFFi32.into(), 0x39u32.into()]);
                    let a0 = c.int(e + bmsg::ARG0);
                    let a1 = c.int(e + bmsg::ARG1);
                    r = call::<i32>(c, F_TOBtlDrawLearningMessageWindow, &[a0.into(), a1.into()]);
                }
                7 => {
                    call::<i32>(c, F_MsRegSEplay, &[0xFFi32.into(), 0x39u32.into()]);
                    let a0 = c.int(e + bmsg::ARG0);
                    let a1 = c.int(e + bmsg::ARG1);
                    r = call::<i32>(c, F_TOBtlDrawGetLimitTypeMessageWindow, &[a0.into(), a1.into()]);
                }
                2 => {
                    r = call::<i32>(c, F_TOBtlDrawFirstStrikePlayerMessageWindow, &[]);
                }
                3 => {
                    r = call::<i32>(c, F_TOBtlDrawFirstStrikeEnemyMessageWindow, &[]);
                }
                _ => {}
            }
            c.set_int(MQ + mq::DRAW_RESULT, r);
            let dur = c.u8(e + bmsg::DURATION);
            c.set_u8(MQ + mq::REMAINING, dur);
            let sb = c.u8(e + bmsg::SKIP_BELOW);
            c.set_u8(MQ + mq::SKIP_BELOW, sb);
        } else {
            let mut done = false;
            if r0 < 0 {
                done = true;
            } else {
                let t = c.i8(MQ + mq::REMAINING) as i32;
                let pad = c.word(btl + gs::PAD_BUTTONS);
                let prev = c.word(btl + gs::PREV_PAD_BUTTONS);
                let skip = c.i8(MQ + mq::SKIP_BELOW) as i32;
                if ((pad & 0x20) != 0 && (prev & 0x20) == 0 && t < skip) || t == 0 {
                    done = true;
                }
            }
            if done {
                if r0 >= 0 {
                    call::<()>(c, F_TOBtlCloseSimpleHelpMes, &[]);
                }
                let head = c.u8(MQ + mq::HEAD) as u32;
                c.set_u8(MQ + mq::HEAD, ((head + 1) % (MESSAGE_CAPACITY as u32)) as u8);
                let n = c.u8(MQ + mq::COUNT);
                c.set_u8(MQ + mq::COUNT, n.wrapping_sub(1));
                c.set_u8(MQ + mq::REMAINING, 0);
                c.set_u8(MQ + mq::SKIP_BELOW, 0);
                c.set_int(MQ + mq::DRAW_RESULT, 0);
            } else {
                break;
            }
        }
    }
    c.u8(MQ + mq::COUNT) as i32
}

pub fn ms_system_message_open(c: &mut Ctx, a: i32) -> i32 {
    let p = c.word(btl + gs::SCENE_BANKS + scene::MESSAGES);
    c.set_int(btl + gs::LAST_MESSAGE, a);
    if p != 0 && call::<i32>(c, F_MsGetBattleMessageFlag, &[]) != 0 {
        let h = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
        let idx = a.wrapping_mul(2).wrapping_add(h) as u32;
        let off = c.u16(p.wrapping_add(idx.wrapping_mul(text::SIZE)) + text::OFFSET) as u32;
        let s = p.wrapping_add(off);
        call::<()>(c, F_TODrawAMES_CENTERMES, &[7i32.into(), s.into()]);
    }
    0
}

pub fn ms_system_message_check(c: &mut Ctx) -> i32 {
    let mut r = 0;
    let a = call::<i32>(c, F_TOGetMessageStatus, &[7i32.into()]);
    if a != 0 {
        let b = call::<i32>(c, F_TOGetWindowStatus, &[7i32.into()]);
        if a == 3 && b == 2 {
            call::<()>(c, F_TOCloseMessageWindow, &[7i32.into()]);
        } else {
            r = -1;
        }
    }
    r
}

pub fn ms_get_monster_capture(c: &mut Ctx, i: i32) -> i32 {
    c.u8(g_SaveData + save::MONSTER_CAPTURES + ((i & 0xFFF) as u32)) as i32
}

pub fn ms_set_monster_check(c: &mut Ctx, i: i32, bits: u32) {
    let i = i & 0xFFF;
    let a = bits.wrapping_add(((i / 16) as u32).wrapping_mul(2));
    let v = c.u16(a) | (1u16 << ((i & 0xF) as u32));
    c.set_u16(a, v);
}

pub fn ms_get_save_monster_meet(_c: &mut Ctx) -> u32 {
    g_SaveMonsterMeet
}

pub fn ms_get_save_monster_defeat(_c: &mut Ctx) -> u32 {
    g_SaveMonsterDefeat
}

pub fn add_monster_capture(c: &mut Ctx, idx: i32, delta: i32) -> i32 {
    let i = idx & 0xFFF;
    let mut v = 0;
    if i != 0xFF {
        v = ms_get_monster_capture(c, i).wrapping_add(delta);
        if v < 0 {
            v = 0;
        }
        if v > 10 {
            v = 10;
        }
        c.set_u8(g_SaveData + save::MONSTER_CAPTURES + (i as u32), v as u8);
    }
    v
}

pub fn ms_monster_capture(c: &mut Ctx, a: i32, id: i32) -> i32 {
    let mut r = 0;
    let msg = if id == 0xFF {
        0x300C
    } else if ms_get_monster_capture(c, id) >= 10 {
        0x300B
    } else {
        r = 1;
        add_monster_capture(c, id, 1);
        0x300A
    };
    ms_message_cue_regist(c, 5, a, msg, 0x1B, 0x23);
    r
}

pub fn ms_reg_motion_read_done(c: &mut Ctx, _req: u32) {
    c.set_u8(g_BtlRegMotionFlag, 1);
    let reg = c.word(g_BtlRegMotion);
    call::<()>(c, F_Ch_RegMotionSetup, &[reg.into()]);
}

pub fn ms_reg_motion_init(c: &mut Ctx) {
    c.set_word(g_BtlRegMotion, 0);
    c.set_u8(g_BtlRegMotionFlag, 0);
}

pub fn ms_reg_motion_read(c: &mut Ctx, a: i32) -> i32 {
    let _ = a;
    if call::<i32>(c, F_ChN_SystemMgrpLoaded, &[]) != 0 {
        c.set_u8(btl + gs::REG_MOTION_FLAG, 1);
    } else if call::<i32>(c, F_Ch_RegMotionGetExistMem, &[]) == 0 {
        c.set_u8(btl + gs::REG_MOTION_FLAG, 0);
        let cd0 = call::<u32>(c, F_GetCD, &[]);
        let f10 = c.word(cd0 + sysvt::F10);
        call::<i16>(c, f10, &[0x2Ei32.into()]);
        let cd1 = call::<u32>(c, F_GetCD, &[]);
        let f14 = c.word(cd1 + sysvt::F14);
        let n = call::<i32>(c, f14, &[0i32.into()]);
        let size = (n.wrapping_add(0x8F) & !0x7F).wrapping_sub(0x10);
        call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
        let buf = call::<u32>(
            c,
            F_user_malloc,
            &[size.into(), 5i32.into(), g_MsRegMotionMemLabel.into(), (-1i32).into()],
        );
        c.set_word(g_BtlRegMotion, buf);
        let reg = c.word(g_BtlRegMotion);
        call::<()>(c, F_Ch_RegMotionEntryCache, &[reg.into()]);
        let cd2 = call::<u32>(c, F_GetCD, &[]);
        let read_file = c.word(cd2 + sysvt::READ_FILE);
        let reg2 = c.word(g_BtlRegMotion);
        call::<i32>(
            c,
            read_file,
            &[0i32.into(), reg2.into(), F_MsRegMotionReadDone.into(), 0u32.into()],
        );
    }
    c.i8(btl + gs::REG_MOTION_FLAG) as i32
}

pub fn ms_reg_motion_dispose(c: &mut Ctx) {
    c.set_u8(g_BtlRegMotionFlag, 0);
    if c.word(g_BtlRegMotion) != 0 && call::<i32>(c, F_ChN_SystemMgrpLoaded, &[]) != 0 {
        c.set_word(g_BtlRegMotion, 0);
        call::<()>(c, F_Ch_RegMotionDispose, &[]);
    }
}

pub fn ms_set_mot_bin_address(c: &mut Ctx, bc: u32, idx: i32) -> u32 {
    let t = c.word(g_BtlMotBin);
    let mut p: u32 = 0;
    if t != 0 && idx >= 0 && idx < (c.u16(t) as i32) {
        let off = c.u16(t.wrapping_add(2).wrapping_add((idx as u32).wrapping_mul(2)));
        p = t.wrapping_add(off as u32);
    }
    c.set_word(bc + bchr::MOTION_BIN_ENTRY, p);
    t
}

pub fn func_001e1c68(_c: &mut Ctx) {}

pub fn ms_mot_bin_frame(c: &mut Ctx, _arg0: i32, bc: u32, key: i32, val: i32) -> i32 {
    let mut ret = 0;
    let p0 = c.word(bc + bchr::MOTION_BIN_ENTRY);
    if p0 != 0 {
        let base = p0;
        let mut lo: i32 = 0;
        let tbl = base + 2;
        let cnt = c.u16(base) as i32;
        let mut hi: i32 = cnt - 1;
        let mut found: u32 = 0;
        if hi >= 0 {
            let mut s: i32 = hi;
            loop {
                let mid = s >> 1;
                let ent = tbl.wrapping_add((mid as u32).wrapping_mul(4));
                let ek = c.u16(ent) as i32;
                if ek == key {
                    found = ent;
                    break;
                }
                if key < ek {
                    hi = mid - 1;
                } else {
                    lo = mid + 1;
                }
                if lo > hi {
                    break;
                }
                s = lo + hi;
                s += ((s as u32) >> 31) as i32;
            }
        }
        if found != 0 {
            let off = c.u16(found + 2) as u32;
            let base = base.wrapping_add(off);
            let count = c.u16(base) as i32;
            let mut fp = base + 2;
            for _i in 0..count {
                let rec = base.wrapping_add(c.u16(fp) as u32);
                let mut q = rec + 4;
                let n1 = c.u8(rec + 1);
                for _j in 0..n1 {
                    let v = c.u16(q) as i32;
                    q += 2;
                    if v == 0xFFFF || v == val {
                        ret = c.u8(rec) as i32;
                        break;
                    }
                }
                let n2 = c.u8(rec + 2);
                for _j in 0..n2 {
                    let v = c.u16(q) as i32;
                    q += 2;
                    if v == 0xFFFF || v == val {
                        ret = 0;
                        break;
                    }
                }
                if ret != 0 {
                    break;
                }
                fp += 2;
            }
        }
    }
    ret
}

pub fn ms_voice_check_stanby(c: &mut Ctx, a: i32) -> i32 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f8 = c.word(cd + sysvt::F8);
    if call::<i32>(c, f8, &[1i32.into()]) != 0
        || call::<i32>(c, F_TkSndReportStatus, &[]) == 1
        || (call::<i32>(c, F_SndIsReadStatus, &[]) != 0 && a != 0)
        || call::<i32>(c, F_SndGetStreamState, &[]) != 0
        || call::<i32>(c, F_SndIsReadShoutVoiceStatus, &[]) != 0
    {
        return -1;
    }
    0
}

pub fn ms_voice_standby(c: &mut Ctx) -> i32 {
    if c.int(btl + gs::VOICE_STREAM_ID) == 0 {
        return 0;
    }
    if ms_voice_check_stanby(c, 1) != 0 {
        return -1;
    }
    let id = c.int(btl + gs::VOICE_STREAM_ID);
    call::<()>(c, F_SndStandbyStream, &[id.into()]);
    0
}

pub fn ms_voice_start(c: &mut Ctx) -> i32 {
    if c.int(btl + gs::VOICE_STREAM_ID) != 0 {
        if ms_voice_check_stanby(c, 0) != 0 {
            return -1;
        }
        call::<()>(c, F_SndStartStream, &[]);
        let pending = c.int(btl + gs::PENDING_SYSTEM_MESSAGE);
        if pending >= 0 {
            ms_system_message_open(c, pending);
            c.set_int(btl + gs::PENDING_SYSTEM_MESSAGE, -1);
        }
    }
    0
}

pub fn ms_voice_stop(c: &mut Ctx) -> i32 {
    call::<()>(c, F_SndStopStream, &[]);
    0
}

pub fn ms_voice_status(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_SndGetStreamState, &[]) != 0 {
        return 1;
    }
    (ms_system_message_check(c) != 0) as i32
}

pub fn ms_set_voice_wait(c: &mut Ctx, v: i32) -> i32 {
    c.set_int(g_BtlVoiceStreamId, v);
    v
}

pub fn ms_set_voice_id(c: &mut Ctx, v: i32) -> i32 {
    c.set_int(g_MsVoiceSystemMessage, v);
    v
}

game! {
    F_MsWeaponDispose => ms_weapon_dispose(i32, i32, i32, u32);
    F_MsWeaponReadSet => ms_weapon_read_set(u32, i32, i32);
    F_MsWeaponRead => ms_weapon_read(i32, i32, i32);
    F_MsWeaponSetTransparent => ms_weapon_set_transparent(i32, i32, i32);
    F_MsWeaponFadeIn => ms_weapon_fade_in(i32, i32, i32);
    F_MsEquipmentHasUnmarked => ms_equipment_has_unmarked() -> i32;
    F_MsEquipmentMarkFirst => ms_equipment_mark_first(i32) -> i32;
    F_MsChangeWeaponInvisible => ms_change_weapon_invisible(i32, i32);
    F_MsChangeWeaponWakka => ms_change_weapon_wakka(i32) -> i32;
    F_MsMemCheckInit => ms_mem_check_init();
    F_MsMemCheckRegist => ms_mem_check_regist(u32, i32);
    F_MsMemCheckSum => ms_mem_check_sum(i32);
    F_MsMemCheckFree => ms_mem_check_free();
    F_MsSetChrCommandType => ms_set_chr_command_type(u8, i32);
    F_MsEffectSignal => ms_effect_signal(i32, i32, i32) -> i32;
    F_MsEffectSignalDamage => ms_effect_signal_damage(i32, u32, i32);
    F_MsEffectSignalHit => ms_effect_signal_hit(i32, u32);
    F_MsEffectSignalAvoid => ms_effect_signal_avoid(i32, u32);
    F_MsEffectSignalMotion => ms_effect_signal_motion(i32, u32, i32);
    F_MsMessageCueInit => ms_message_cue_init();
    F_MsMessageCueRegist => ms_message_cue_regist(i32, i32, i32, i32, i32) -> i32;
    F_MsMessageCueProcess => ms_message_cue_process() -> i32;
    F_MsSystemMessageOpen => ms_system_message_open(i32) -> i32;
    F_MsSystemMessageCheck => ms_system_message_check() -> i32;
    F_MsGetMonsterCapture => ms_get_monster_capture(i32) -> i32;
    F_MsSetMonsterCheck => ms_set_monster_check(i32, u32);
    F_MsGetSaveMonsterMeet => ms_get_save_monster_meet() -> u32;
    F_MsGetSaveMonsterDefeat => ms_get_save_monster_defeat() -> u32;
    F_AddMonsterCapture => add_monster_capture(i32, i32) -> i32;
    F_MsMonsterCapture => ms_monster_capture(i32, i32) -> i32;
    F_MsRegMotionReadDone => ms_reg_motion_read_done(u32);
    F_MsRegMotionInit => ms_reg_motion_init();
    F_MsRegMotionRead => ms_reg_motion_read(i32) -> i32;
    F_MsRegMotionDispose => ms_reg_motion_dispose();
    F_MsSetMotBinAddress => ms_set_mot_bin_address(u32, i32) -> u32;
    F_func_001E1C68 => func_001e1c68();
    F_MsMotBinFrame => ms_mot_bin_frame(i32, u32, i32, i32) -> i32;
    F_msVoiceCheckStanby => ms_voice_check_stanby(i32) -> i32;
    F_MsVoiceStandby => ms_voice_standby() -> i32;
    F_MsVoiceStart => ms_voice_start() -> i32;
    F_MsVoiceStop => ms_voice_stop() -> i32;
    F_MsVoiceStatus => ms_voice_status() -> i32;
    F_MsSetVoiceWait => ms_set_voice_wait(i32) -> i32;
    F_MsSetVoiceId => ms_set_voice_id(i32) -> i32;
}
