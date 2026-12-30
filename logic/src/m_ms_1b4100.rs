//! Battle character slot management: allocation, initialization, registration, weapon attachment, and lookup.
use crate::prelude::*;

const BTL_CHR_SIZE: u32 = 0xC50;
const WEAPON_REC_SIZE: u32 = 0x50;

mod btl {
    pub const CHR: u32 = 0x0;
    pub const MODEL_ID: u32 = 0x4;
    pub const MOTION_GROUP_ID: u32 = 0x8;
    pub const ID: u32 = 0xc;
    pub const BIND_ELEMENT: u32 = 0xd;
    pub const IN_USE: u32 = 0x10;
    pub const OWNS_RESOURCES: u32 = 0x11;
    pub const IS_SPECIAL_WEAPON: u32 = 0x12;
    pub const SPECIAL_WEAPON_ID: u32 = 0x13;
    pub const OWNER_ID: u32 = 0x14;
    pub const SHOWN: u32 = 0x15;
    pub const WEAPON_VISIBLE: u32 = 0x1d;
    pub const BIND_EFFECT_PENDING: u32 = 0x1e;
    pub const BIND_EFFECT_ACTIVE: u32 = 0x1f;
    pub const SYSTEM_MOTION_TYPE: u32 = 0x20;
    pub const MOTION_DISPOSE_FLAG: u32 = 0x21;
    pub const MODEL_DISPOSE_FLAG: u32 = 0x22;
    pub const FAST_MODEL_FLAG: u32 = 0x23;
    pub const SHADOW_MODES: u32 = 0x2a;
    pub const BODY_HIT_REQUESTS: u32 = 0x2e;
    pub const EN_MAP_ID: u32 = 0x32;
    pub const CALC_NORM: u32 = 0x33;
    pub const GRAVITY_MODE: u32 = 0x34;
    pub const HIDE_CALC: u32 = 0x37;
    pub const MOTION_READY: u32 = 0x38;
    pub const PACKET_PENDING: u32 = 0x3a;
    pub const NORMAL_CALC_FLAGS: u32 = 0x3c;
    pub const NORMAL_CALC_TEMPORARY: u32 = 0x3d;
    pub const NO_DISPOSE: u32 = 0x3e;
    pub const FILE_BUFFER: u32 = 0x48;
    pub const EFFECT_RESOURCE: u32 = 0x4c;
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Y: u32 = 0x64;
    pub const SCALE_Z: u32 = 0x68;
    pub const BIND_SCALE: u32 = 0x6c;
    pub const MOTION_SPEED_NORMAL: u32 = 0xc0;
    pub const MOVE_MODE: u32 = 0xd5;
    pub const DIRECTION_CHANGE_FLAG: u32 = 0xdc;
    pub const DIRECTION_FRAMES_LEFT: u32 = 0xee;
    pub const MOTION_PLAYING: u32 = 0xf2;
    pub const APPEAR_INVISIBLE_FLAG: u32 = 0xe3;
    pub const APPEAR_MOTION_FLAG: u32 = 0xfd;
    pub const LINK_PARENT: u32 = 0xff;
    pub const LINK_COUNT: u32 = 0x100;
    pub const THICKNESS_SET: u32 = 0x10c;
    pub const DAMAGE_NUMBER_POS_SET: u32 = 0x10d;
    pub const MOTION_LEVEL: u32 = 0xe0;
    pub const TARGET_DIRECTION: u32 = 0x15c;
    pub const WEAPON_ATTACHABLE: u32 = 0x175;
    pub const WEAPON_DETACHED: u32 = 0x176;
    pub const MOTION_NUMBER: u32 = 0x17b;
    pub const WEIGHT: u32 = 0x19c;
    pub const THICKNESS: u32 = 0x1a4;
    pub const DAMAGE_NUMBER_POS: u32 = 0x1a8;
    pub const BATTLE_POSITION: u32 = 0x1bc;
    pub const F1C6: u32 = 0x1c6;
    pub const ADJUST_POS: u32 = 0x1c8;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
    pub const PARAMS: u32 = 0x200;
    pub const PARTICIPATION: u32 = 0xa88;
    pub const CONDITION: u32 = 0xa8c;
    pub const CONDITION_STONE: u32 = 0xa8e;
    pub const EFFECT_LEVEL: u32 = 0xaec;
}

mod posref {
    pub const FORMATION: u32 = 0x0;
    pub const KIND: u32 = 0x1;
    pub const INDEX: u32 = 0x2;
}

mod params {
    pub const EQUIPMENT_IDS: u32 = 0x52;
}

pub fn ms_btl_chr_init_mem(c: &mut Ctx) {
    c.set_word(g_MsBtlChrMemBase, 0);
    c.set_word(g_MsBtlMonTable, 0);
    c.set_word(g_MsBtlChrWeaponMem, 0);
}

pub fn ms_btl_chr_get_mem(c: &mut Ctx) {
    let p: u32 = call(c, F_user_malloc, &[0x17DB0i32.into(), 5i32.into(), g_MsBtlChrMemLabel.into(), (-1i32).into()]);
    c.set_word(g_MsBtlChrMemBase, p);
    c.set_word(g_MsBtlMonTable, p.wrapping_add(0xF640));
    let weapon_mem: u32 = call(c, F_user_malloc, &[0x1360i32.into(), 5i32.into(), g_MsBtlWeaponMemLabel.into(), (-1i32).into()]);
    c.set_word(g_MsBtlChrWeaponMem, weapon_mem);
    ms_btl_chr_init(c);
}

pub fn ms_get_chr_top(c: &mut Ctx) -> u32 {
    c.word(g_MsBtlChrMemBase)
}

pub fn ms_btl_chr_free_mem(c: &mut Ctx) {
    let base = c.word(g_MsBtlChrMemBase);
    if base != 0 {
        call::<()>(c, F_user_free, &[base.into(), 5i32.into()]);
    }
    let weapon_mem = c.word(g_MsBtlChrWeaponMem);
    if weapon_mem != 0 {
        call::<()>(c, F_user_free, &[weapon_mem.into(), 5i32.into()]);
    }
    ms_btl_chr_init_mem(c);
}

pub fn ms_btl_chr_init(c: &mut Ctx) {
    let base = c.word(g_MsBtlChrMemBase);
    let mut off: i32 = 0;
    let mut i: i32 = 0x1E;
    loop {
        call::<()>(c, F_MsStructClear, &[base.wrapping_add(off as u32).into(), 0xC50i32.into()]);
        i -= 1;
        off = off.wrapping_add(0xC50);
        if i < 0 {
            break;
        }
    }
    call::<()>(c, F_MsStructClear, &[g_MsBtlDummyChr.into(), 0xC50i32.into()]);

    let weapon_mem = c.word(g_MsBtlChrWeaponMem);
    off = 0;
    i = 0x3D;
    loop {
        call::<()>(c, F_MsStructClear, &[weapon_mem.wrapping_add(off as u32).into(), 0x50i32.into()]);
        i -= 1;
        off = off.wrapping_add(0x50);
        if i < 0 {
            break;
        }
    }
}

pub fn ms_btl_chr_num_check(_c: &mut Ctx, id: i32) -> i32 {
    if (id as u8) < 0x1F { 1 } else { 0 }
}

pub fn ms_get_chr(c: &mut Ctx, id: i32) -> u32 {
    let id = (id as u32) & 0xFF;
    if id < 0x1F {
        let base = c.word(g_MsBtlChrMemBase);
        return base.wrapping_add(id * BTL_CHR_SIZE);
    }
    if id < 0x5D {
        let weapon_mem = c.word(g_MsBtlChrWeaponMem);
        return weapon_mem.wrapping_add(id.wrapping_mul(WEAPON_REC_SIZE).wrapping_sub(0x9B0));
    }
    g_MsBtlDummyChr
}

pub fn ms_get_mon(c: &mut Ctx, id: i32) -> u32 {
    let base = c.word(g_MsBtlMonTable);
    base.wrapping_add((id as u8 as u32) * BTL_CHR_SIZE)
}

pub fn ms_get_weapon(c: &mut Ctx, id: i32, flag: i32) -> u32 {
    let id = (id as u32) & 0xFF;
    if id < 0x1F {
        let weapon_mem = c.word(g_MsBtlChrWeaponMem);
        if flag == 0 {
            return weapon_mem.wrapping_add(id * WEAPON_REC_SIZE);
        }
        return weapon_mem.wrapping_add(id.wrapping_mul(WEAPON_REC_SIZE).wrapping_add(0x9B0));
    }
    0
}

pub fn ms_chr_dispose(c: &mut Ctx, id: i32, p: u32, flags: i32) -> i32 {
    let mut r: i32 = 0;
    let chr = c.word(p + btl::CHR);

    if chr != 0 {
        if (flags & 8) != 0 {
            call::<i32>(c, F_Ch_ModelPurgePacket, &[chr.into(), 1i32.into()]);
            c.set_u8(p + btl::PACKET_PENDING, 1);
        }
        if (flags & 1) != 0 {
            call::<()>(c, F_Ch_Dispose, &[chr.into()]);
            c.set_word(p + btl::CHR, 0);
        }
    }

    let owns_resources = c.i8(p + btl::OWNS_RESOURCES);
    let is_special_weapon = c.i8(p + btl::IS_SPECIAL_WEAPON);
    if owns_resources != 0 && is_special_weapon == 0 {
        r = 1;
        call::<()>(c, F_MsEffectWeaponFree, &[id.into()]);
        let m = c.int(p + btl::MODEL_ID);
        let a = c.int(p + btl::MOTION_GROUP_ID);
        let b = c.int(p + btl::SYSTEM_MOTION_TYPE);
        if a != 0 && (flags & 4) != 0 && c.u8(p + btl::NO_DISPOSE) == 0 {
            call::<()>(c, F_ChN_DisposeSystemMGRP, &[a.into(), b.into()]);
            c.set_u8(p + btl::MOTION_READY, 0);
        }
        if m != 0 && (flags & 2) != 0 && c.u8(p + btl::NO_DISPOSE) == 0 {
            call::<i32>(c, F_ChN_DataDispose, &[m.into(), 0i32.into()]);
        }
        let file_buffer = c.word(p + btl::FILE_BUFFER);
        if file_buffer != 0 {
            call::<()>(c, F_user_free, &[file_buffer.into(), 5i32.into()]);
            c.set_word(p + btl::FILE_BUFFER, 0);
        }
        if id < 31 {
            call::<()>(c, F_MsSEPchrClear, &[p.into(), 0i32.into()]);
        }
    }
    r
}

pub fn ms_btl_chr_free_all(c: &mut Ctx) {
    for i in 0..0x5Di32 {
        let bc = ms_get_chr(c, i);
        let chr = c.word(bc + btl::CHR);
        if chr != 0 && c.i8(bc + btl::IS_SPECIAL_WEAPON) == 0 {
            call::<()>(c, F_Ch_Dispose, &[chr.into()]);
        }
    }
    for i in 0..0x5Di32 {
        let bc = ms_get_chr(c, i);
        let mut flags: i32 = 0;
        if c.i8(bc + btl::MODEL_DISPOSE_FLAG) != 0 {
            flags |= 2;
        }
        if c.i8(bc + btl::MOTION_DISPOSE_FLAG) != 0 {
            flags |= 4;
        }
        c.set_u8(bc + btl::NO_DISPOSE, 0);
        ms_chr_dispose(c, i, bc, flags);
    }
}

pub fn ms_chr_create_packet(c: &mut Ctx, bc: u32) -> i32 {
    let chr = c.word(bc + btl::CHR);
    let mut r: i32 = 0;
    if c.i8(bc + btl::PACKET_PENDING) != 0 && chr != 0 {
        r = 1;
        call::<()>(c, F_Ch_ModelCreatePacket, &[chr.into()]);
    }
    c.set_u8(bc + btl::PACKET_PENDING, 0);
    r
}

pub fn ms_btl_chr_free(c: &mut Ctx, id: i32, v: i32) {
    let mut i: i32 = 0;
    let bc = ms_get_chr(c, id);
    call::<i32>(c, F_MsSetChrVisibleAppear, &[id.into(), 0i32.into()]);
    call::<()>(c, F_MsResetBindEffect, &[id.into()]);
    call::<i32>(c, F_MsStatusEffectClear, &[id.into()]);
    call::<i32>(c, F_MsAtelRequestCancel, &[2i32.into(), 0i32.into(), id.wrapping_add(5).into()]);
    ms_chr_dispose(c, id, bc, v);
    loop {
        let w = ms_get_weapon(c, id, i);
        call::<()>(c, F_MsWeaponDispose, &[id.into(), i.into(), v.into(), w.into()]);
        i += 1;
        if i >= 2 {
            break;
        }
    }
    ms_btl_chr_info_free(c, bc);
}

pub fn ms_btl_chr_info_free(c: &mut Ctx, bc: u32) {
    c.set_u8(bc + btl::ADJUST_POS, 0);
    c.set_u8(bc + btl::MOTION_PLAYING, 0);
    c.set_u8(bc + btl::DIRECTION_FRAMES_LEFT, 0);
    c.set_u8(bc + btl::DIRECTION_CHANGE_FLAG, 0);
    c.set_u8(bc + btl::MOVE_MODE, 0);
    c.set_word(bc + btl::EFFECT_RESOURCE, 0);
}

pub fn ms_btl_chr_regist(c: &mut Ctx, a: i32, model: i32) -> u32 {
    let id = a as u8;
    with_stack(c, 12, |c, pos| {
        let mut created: i32 = 0;
        let bc = ms_get_chr(c, id as i32);
        ms_chr_create_packet(c, bc);
        let mut chr = c.word(bc + btl::CHR);
        if chr == 0 {
            created = 1;
            let got = call::<u32>(c, F_Ch_Allocate, &[model.into()]);
            c.set_word(bc + btl::CHR, got);
            chr = c.word(bc + btl::CHR);
        }
        call::<()>(c, F_Ch_SetBattleChrNum, &[chr.into(), (id as i32).into()]);
        call::<()>(c, F_MsSetChrHeight, &[(id as i32).into()]);
        if created != 0 || c.i8(g_BtlPlaceChrsOnRead) != 0 || c.i8(bc + btl::F1C6) != 0 {
            call::<i32>(c, F_MsGetChrBtlPos, &[(id as i32).into(), pos.into()]);
            let x = c.float(pos);
            let y = c.float(pos + 4);
            let z = c.float(pos + 8);
            call::<()>(c, F_Ch_SetPos3, &[chr.into(), x.into(), y.into(), z.into()]);
            call::<()>(c, F_Ch_ClothReset, &[chr.into()]);
        } else {
            call::<()>(c, F_Ch_GetPos, &[chr.into(), pos.into(), (pos + 4).into(), (pos + 8).into()]);
        }
        if c.i8(bc + btl::THICKNESS_SET) == 0 {
            let t = call::<f32>(c, F_Ch_GetThicknessBtl, &[chr.into()]);
            c.set_float(bc + btl::THICKNESS, t);
        }
        if c.i8(bc + btl::DAMAGE_NUMBER_POS_SET) == 0 {
            let h = call::<f32>(c, F_MsGetChrHeight, &[(id as i32).into()]);
            let v = fdiv(fmul(h, 13.0f32), 14.0f32);
            c.set_float(bc + btl::DAMAGE_NUMBER_POS, v);
        }
        let mut weight = c.float(bc + btl::WEIGHT);
        if c.i8(bc + btl::CONDITION_STONE) != 0 {
            weight = -1.0f32;
        }
        let motion_speed = c.u16(bc + btl::MOTION_SPEED_NORMAL);
        call::<()>(c, F_Ch_SetMotionSpeed, &[chr.into(), motion_speed.into()]);
        let thickness = c.float(bc + btl::THICKNESS);
        call::<()>(c, F_Ch_SetThickness, &[chr.into(), thickness.into()]);
        call::<()>(c, F_Ch_SetWeight, &[chr.into(), weight.into()]);
        let dir_index = c.i8(bc + btl::BATTLE_DIRECTION_INDEX) as i32;
        let dir = c.float(bc + btl::BATTLE_DIRECTIONS + (dir_index as u32).wrapping_mul(4));
        call::<()>(c, F_Ch_SetDirF, &[chr.into(), dir.into()]);
        let sx = c.float(bc + btl::SCALE_X);
        let sy = c.float(bc + btl::SCALE_Y);
        let sz = c.float(bc + btl::SCALE_Z);
        call::<()>(c, F_Ch_SetScale, &[chr.into(), 7i32.into(), sx.into(), sy.into(), sz.into()]);
        let bind_scale = c.float(bc + btl::BIND_SCALE);
        call::<()>(c, F_Ch_BindSetScale, &[chr.into(), bind_scale.into()]);
        call::<()>(c, F_Ch_SetSp, &[chr.into(), 0.0f32.into()]);
        call::<()>(c, F_Ch_SetTransparent, &[chr.into(), 1.0f32.into(), 0i32.into()]);
        let effect_level = c.int(bc + btl::EFFECT_LEVEL);
        call::<()>(c, F_Ch_EffectSetEffectLevel, &[chr.into(), effect_level.into()]);
        ms_set_normal_calc(c, bc);
        let motion_number = c.u8(bc + btl::MOTION_NUMBER);
        call::<u32>(c, F_MsSetMotBinAddress, &[bc.into(), motion_number.into()]);
        ms_set_chr_engine(c, chr, bc);
        if c.word(bc + btl::EFFECT_RESOURCE) == 0 {
            let res = call::<u32>(c, F_Ch_EffectGetResidentPtr, &[chr.into()]);
            c.set_word(bc + btl::EFFECT_RESOURCE, res);
        }
        call::<()>(c, F_op_et_chrhd_bind_en, &[]);
        let mut show: i32 = 1;
        let fd = c.i8(bc + btl::APPEAR_MOTION_FLAG) as i32;
        if (fd & 1) != 0 {
            let f = c.u8(bc + btl::APPEAR_INVISIBLE_FLAG);
            c.set_u8(bc + btl::APPEAR_INVISIBLE_FLAG, f | 1);
            show = 0;
        }
        if (fd & 4) != 0 {
            show = 0;
        }
        if created != 0 && (fd & 8) != 0 {
            let f = c.u8(bc + btl::APPEAR_INVISIBLE_FLAG);
            c.set_u8(bc + btl::APPEAR_INVISIBLE_FLAG, f | 1);
            show = 0;
        }
        if c.i8(bc + btl::BIND_EFFECT_PENDING) != 0 {
            c.set_u8(bc + btl::BIND_EFFECT_ACTIVE, 1);
            call::<()>(c, F_op_et_bindeff, &[chr.into()]);
        }
        call::<i32>(c, F_MsSetChrVisibleAppear, &[id.into(), show.into()]);
        chr
    })
}

pub fn ms_set_normal_calc(c: &mut Ctx, bc: u32) -> i32 {
    let r: i32 = (c.u16(bc + btl::NORMAL_CALC_FLAGS) != 0) as i32;
    let chr = c.word(bc + btl::CHR);
    if chr != 0 {
        call::<()>(c, F_Ch_SetCalcNorm2, &[chr.into(), r.into()]);
    }
    r
}

pub fn ms_reset_normal_calc(c: &mut Ctx) -> i32 {
    let mut n: i32 = 0;
    for i in 0..31i32 {
        let bc = ms_get_chr(c, i);
        if c.i8(bc + btl::NORMAL_CALC_TEMPORARY) != 0 {
            n += 1;
            c.set_u8(bc + btl::NORMAL_CALC_TEMPORARY, 0);
            ms_set_normal_calc(c, bc);
        }
    }
    n
}

pub fn ms_get_weapon_special(c: &mut Ctx, kind: i32, flag: i32) -> u32 {
    let mut r: u32 = 0;
    if flag == 0 {
        match kind {
            4 => r = ms_get_chr(c, 0x1C),
            5 => r = ms_get_chr(c, 0x1D),
            14 => r = ms_get_chr(c, 0x1E),
            _ => {}
        }
    }
    r
}

pub fn ms_btl_weapon_regist(c: &mut Ctx, chr_id: i32, a1: i32, slot: i32) -> u32 {
    with_stack(c, 16, |c, pos| {
        let chr = ms_get_chr(c, chr_id);
        let mut created: i32 = 0;
        let wep = ms_get_weapon(c, chr_id, slot);
        let equip = c.u8(chr + btl::PARAMS + params::EQUIPMENT_IDS + slot as u32);
        let model = call::<i32>(c, F_MsGetSaveWeaponModel, &[equip.into()]);

        if c.int(wep + btl::MODEL_ID) != model {
            c.set_int(wep + btl::MODEL_ID, model);
            let old = c.word(wep + btl::CHR);
            if old != 0 {
                call::<()>(c, F_Ch_Dispose, &[old.into()]);
                let mid = c.int(wep + btl::MODEL_ID);
                call::<i32>(c, F_ChN_DataDispose, &[mid.into(), 0i32.into()]);
                c.set_word(wep + btl::CHR, 0);
            }
        }
        let mut hdl = c.word(wep + btl::CHR);
        ms_chr_create_packet(c, wep);
        if model != 0 && hdl == 0 {
            created = 1;
            hdl = call::<u32>(c, F_Ch_Allocate, &[model.into()]);
            c.set_word(wep + btl::CHR, hdl);
        }
        if hdl != 0 {
            let sp = ms_get_weapon_special(c, chr_id, slot);
            let mut f175: i32 = 1;
            let mut f32_: i32 = 0;
            let mut f34: i32 = 1;
            let mut f2e: i32 = 0;
            let mut f2b: i32 = 0;

            if sp != 0 {
                let sp_id = c.u8(sp + btl::ID);
                c.set_word(sp + btl::CHR, hdl);
                match sp_id {
                    0x1C => {
                        f34 = 0;
                    }
                    0x1E => {
                        c.set_u8(sp + btl::BATTLE_POSITION + posref::FORMATION, 0);
                        c.set_u8(sp + btl::BATTLE_POSITION + posref::INDEX, chr_id as u8);
                        c.set_u8(sp + btl::BATTLE_POSITION + posref::KIND, 0xE);
                        f175 = 0;
                        call::<()>(c, F_MsPushBtlPos, &[sp.into()]);
                        call::<i32>(c, F_MsGetChrBtlPos, &[0x1Ei32.into(), pos.into()]);
                        call::<i32>(c, F_MsSetChrPosReset, &[0x1Ei32.into(), pos.into()]);
                        let d0 = c.float(chr + btl::BATTLE_DIRECTIONS);
                        c.set_float(sp + btl::BATTLE_DIRECTIONS, d0);
                        let d1 = c.float(chr + btl::BATTLE_DIRECTIONS + 4);
                        c.set_float(sp + btl::BATTLE_DIRECTIONS + 4, d1);
                        let idx = c.i8(sp + btl::BATTLE_DIRECTION_INDEX) as i32;
                        let dir = c.float(sp + btl::BATTLE_DIRECTIONS + (idx as u32).wrapping_mul(4));
                        call::<i32>(c, F_MsSetChrDirF, &[0x1Ei32.into(), dir.into()]);
                        // falls through to case 0x1D in the C source
                        f2e = 1;
                        f2b = 1;
                        f32_ = 1;
                    }
                    0x1D => {
                        f2e = 1;
                        f2b = 1;
                        f32_ = 1;
                    }
                    _ => {}
                }
                c.set_u8(chr + btl::SPECIAL_WEAPON_ID, sp_id);
                c.set_u8(sp + btl::OWNER_ID, chr_id as u8);
                c.set_u8(sp + btl::IS_SPECIAL_WEAPON, 1);
                c.set_u8(sp + btl::SHOWN, 1);
                c.set_u8(sp + btl::SHADOW_MODES + 1, f2b as u8);
                c.set_u8(sp + btl::BODY_HIT_REQUESTS, f2e as u8);
                c.set_u8(sp + btl::EN_MAP_ID, f32_ as u8);
                c.set_u8(sp + btl::GRAVITY_MODE, f34 as u8);
                let sp_motion = c.u8(sp + btl::MOTION_NUMBER);
                call::<u32>(c, F_MsSetMotBinAddress, &[sp.into(), sp_motion.into()]);
                call::<()>(c, F_Ch_SetBattleChrNum, &[hdl.into(), sp_id.into()]);
                let sp_weight = c.float(sp + btl::WEIGHT);
                call::<()>(c, F_Ch_SetWeight, &[hdl.into(), sp_weight.into()]);
                if c.int(wep + btl::MOTION_GROUP_ID) != 0 {
                    c.set_u8(sp + btl::MOTION_READY, 1);
                    call::<i32>(c, F_MsSetMotion, &[sp_id.into(), 0x27i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
                    call::<i32>(c, F_MsSetMotion, &[sp_id.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
                }
            }
            c.set_u8(wep + btl::SHADOW_MODES + 1, f2b as u8);
            c.set_u8(wep + btl::BODY_HIT_REQUESTS, f2e as u8);
            c.set_u8(wep + btl::EN_MAP_ID, f32_ as u8);
            c.set_u8(wep + btl::GRAVITY_MODE, f34 as u8);
            ms_set_chr_engine(c, hdl, wep);
            c.set_u8(chr + btl::WEAPON_ATTACHABLE, f175 as u8);
            if f175 == 0 || c.i8(chr + btl::WEAPON_VISIBLE) == 0 {
                call::<i32>(c, F_Ch_SetHideBattle, &[hdl.into(), 1i32.into()]);
                call::<i32>(c, F_Ch_SetHideEffect, &[hdl.into(), 1i32.into()]);
            } else if created != 0 {
                call::<()>(c, F_Ch_SetTransparent, &[hdl.into(), 0.0f32.into(), 0i32.into()]);
                call::<()>(c, F_Ch_SetTransparent, &[hdl.into(), 1.0f32.into(), 8i32.into()]);
            }
            ms_attach_weapon(c, chr_id, slot);
            if a1 == 0 {
                call::<i32>(c, F_MsSetWeaponEffectAttribute, &[chr_id.into(), chr.into()]);
            }
        }
        hdl
    })
}

pub fn ms_set_chr_engine(c: &mut Ctx, chr: u32, bc: u32) {
    call::<()>(c, F_Ch_SetOffset, &[chr.into(), 0.0f32.into(), 0.0f32.into(), 0.0f32.into()]);
    let hide_calc = c.i8(bc + btl::HIDE_CALC);
    call::<()>(c, F_Ch_SetHideCalc, &[chr.into(), hide_calc.into()]);
    let motion_type = c.i8(bc + btl::SYSTEM_MOTION_TYPE);
    call::<()>(c, F_Ch_SetMotionType, &[chr.into(), motion_type.into()]);
    call::<()>(c, F_Ch_SetFieldMode, &[chr.into(), motion_type.into()]);
    let en_map = c.i8(bc + btl::EN_MAP_ID);
    call::<()>(c, F_Ch_EnMapID, &[chr.into(), en_map.into()]);
    let grav = c.i8(bc + btl::GRAVITY_MODE);
    call::<()>(c, F_Ch_SetGravMode, &[chr.into(), grav.into()]);
    let calc = c.i8(bc + btl::CALC_NORM);
    call::<i32>(c, F_Ch_SetCalcNorm, &[chr.into(), calc.into()]);
    let fast = c.u8(bc + btl::FAST_MODEL_FLAG);
    call::<()>(c, F_Ch_EngineSetFast, &[chr.into(), fast.into()]);
    call::<i32>(c, F_Ch_EnClip, &[chr.into(), 0i32.into()]);
    call::<f32>(c, F_Ch_SetClipZ, &[chr.into(), 5000.0f32.into()]);
    call::<u32>(c, F_msSetChrBodyHit, &[bc.into(), 2i32.into(), 1i32.into()]);
    call::<u32>(c, F_msSetChrShadowReq, &[bc.into(), 2i32.into(), (-1i32).into()]);
}

pub fn ms_get_chr_model_id(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if ms_btl_chr_num_check(c, id as i32) != 0 {
        let bc = ms_get_chr(c, id as i32);
        return c.int(bc + btl::MODEL_ID);
    }
    0
}

pub fn ms_get_chr_handle(c: &mut Ctx, arg: i32) -> u32 {
    let id = arg as u8;
    let mut r: u32 = 0;
    if ms_btl_chr_num_check(c, id as i32) != 0 {
        let bc = ms_get_chr(c, id as i32);
        r = c.word(bc + btl::CHR);
    }
    r
}

pub fn ms_get_weapon_handle(c: &mut Ctx, id: i32, n: i32) -> u32 {
    let id = id & 0xFF;
    let mut chr: u32 = 0;
    let s = ms_get_weapon(c, id, n);
    if s != 0 {
        chr = c.word(s + btl::CHR);
        if chr == 0 && c.u8(s + btl::LINK_COUNT) != 0 {
            let mut cnt: i32 = 0;
            for i in 0..0x1Fi32 {
                let b = ms_get_chr(c, i);
                if c.u8(b + btl::LINK_PARENT) as i32 == id {
                    cnt += 1;
                    chr = c.word(b + btl::CHR);
                    if cnt > n {
                        break;
                    }
                }
            }
        }
    }
    chr
}

pub fn ms_attach_weapon(c: &mut Ctx, id: i32, i: i32) -> i32 {
    let id = id & 0xFF;
    let bc = ms_get_chr(c, id);
    let s = ms_get_weapon(c, id, i);
    let chr = c.word(s + btl::CHR);
    let t = ms_get_chr_handle(c, id);
    if chr != 0 && t != 0 && c.u8(bc + btl::WEAPON_ATTACHABLE) != 0 {
        ms_hide_arm(c, id, 1);
        let bind = c.u8(s + btl::BIND_ELEMENT);
        call::<()>(c, F_Ch_BindToElem, &[chr.into(), t.into(), bind.into()]);
        let detached_addr = bc + btl::WEAPON_DETACHED + i as u32;
        if c.u8(detached_addr) != 0 {
            c.set_u8(detached_addr, 0);
            if id == 5 {
                let b = ms_get_weapon_special(c, 5, i);
                if b != 0 {
                    let out = with_stack(c, 4, |c, out| {
                        call::<i32>(c, F_MsGetChrStatInfo, &[5i32.into(), 0xDBi32.into(), (-0xDi32).into(), out.into()]);
                        c.int(out)
                    });
                    call::<i32>(c, F_MsSetChrDirTarget, &[5i32.into(), 1i32.into(), 0i32.into(), (-1i32).into(), out.into(), 0i32.into()]);
                    c.set_u8(b + btl::MOTION_LEVEL, 2);
                }
            }
        }
        return 1;
    }
    0
}

pub fn ms_detach_weapon(c: &mut Ctx, id: i32, i: i32) -> i32 {
    let id = id & 0xFF;
    let bc = ms_get_chr(c, id);
    let sp = ms_get_weapon_special(c, id, i);
    if sp != 0 {
        let td = c.float(bc + btl::TARGET_DIRECTION);
        c.set_float(sp + btl::TARGET_DIRECTION, td);
    }
    let s = ms_get_weapon(c, id, i);
    let chr = c.word(s + btl::CHR);
    let t = ms_get_chr_handle(c, id);
    if chr != 0 && c.u8(bc + btl::WEAPON_ATTACHABLE) != 0 {
        c.set_u8(bc + btl::WEAPON_DETACHED + i as u32, 1);
        ms_hide_arm(c, id, 0);
        let bind = c.u8(s + btl::BIND_ELEMENT);
        with_stack(c, 16, |c, pos| {
            call::<()>(c, F_Ch_OptposGet, &[t.into(), bind.into(), pos.into()]);
            let f = call::<f32>(c, F_Ch_GetRot, &[t.into()]);
            call::<()>(c, F_Ch_BindToElem, &[chr.into(), 0u32.into(), 0i32.into()]);
            let x = c.float(pos);
            let y = c.float(pos + 4);
            let z = c.float(pos + 8);
            call::<()>(c, F_Ch_SetPos3, &[chr.into(), x.into(), y.into(), z.into()]);
            call::<()>(c, F_Ch_SetDirF, &[chr.into(), f.into()]);
        });
        return 1;
    }
    0
}

pub fn ms_hide_arm(c: &mut Ctx, id: i32, a: i32) {
    if id == 6 {
        let bc = ms_get_chr(c, 6);
        if c.int(bc + btl::MODEL_ID) == 7 {
            let p = ms_get_chr_handle(c, 6);
            if p != 0 {
                let _ = call::<i32>(c, F_Ch_ModelSetHide, &[p.into(), 1i32.into(), a.into()]) as i8;
            }
        }
    }
}

pub fn ms_get_chr_in_battle(c: &mut Ctx, id: u8) -> i32 {
    if ms_btl_chr_num_check(c, id as i32) != 0 {
        let bc = ms_get_chr(c, id as i32);
        if c.i8(bc + btl::IN_USE) != 0 {
            return c.i8(bc + btl::PARTICIPATION) as i32;
        }
    }
    0
}

pub fn ms_get_chr_formation(c: &mut Ctx, arg: i32) -> i8 {
    let id = arg as u8;
    if ms_btl_chr_num_check(c, id as i32) != 0 {
        let bc = ms_get_chr(c, id as i32);
        return c.i8(bc + btl::BATTLE_POSITION + posref::FORMATION);
    }
    0
}

game! {
    F_MsBtlChrInitMem => ms_btl_chr_init_mem();
    F_MsBtlChrGetMem => ms_btl_chr_get_mem();
    F_MsGetChrTop => ms_get_chr_top() -> u32;
    F_MsBtlChrFreeMem => ms_btl_chr_free_mem();
    F_MsBtlChrInit => ms_btl_chr_init();
    F_MsBtlChrNumCheck => ms_btl_chr_num_check(i32) -> i32;
    F_MsGetChr => ms_get_chr(i32) -> u32;
    F_MsGetMon => ms_get_mon(i32) -> u32;
    F_MsGetWeapon => ms_get_weapon(i32, i32) -> u32;
    F_MsChrDispose => ms_chr_dispose(i32, u32, i32) -> i32;
    F_MsBtlChrFreeAll => ms_btl_chr_free_all();
    F_MsChrCreatePacket => ms_chr_create_packet(u32) -> i32;
    F_MsBtlChrFree => ms_btl_chr_free(i32, i32);
    F_MsBtlChrInfoFree => ms_btl_chr_info_free(u32);
    F_MsBtlChrRegist => ms_btl_chr_regist(i32, i32) -> u32;
    F_MsSetNormalCalc => ms_set_normal_calc(u32) -> i32;
    F_MsResetNormalCalc => ms_reset_normal_calc() -> i32;
    F_MsGetWeaponSpecial => ms_get_weapon_special(i32, i32) -> u32;
    F_MsBtlWeaponRegist => ms_btl_weapon_regist(i32, i32, i32) -> u32;
    F_MsSetChrEngine => ms_set_chr_engine(u32, u32);
    F_MsGetChrModelID => ms_get_chr_model_id(i32) -> i32;
    F_MsGetChrHandle => ms_get_chr_handle(i32) -> u32;
    F_MsGetWeaponHandle => ms_get_weapon_handle(i32, i32) -> u32;
    F_MsAttachWeapon => ms_attach_weapon(i32, i32) -> i32;
    F_MsDetachWeapon => ms_detach_weapon(i32, i32) -> i32;
    F_MsHideArm => ms_hide_arm(i32, i32);
    F_MsGetChrInBattle => ms_get_chr_in_battle(u8) -> i32;
    F_MsGetChrFormation => ms_get_chr_formation(i32) -> i8;
}
