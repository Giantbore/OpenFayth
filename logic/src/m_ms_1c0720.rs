//! Battle turn order (CTB) and weak state of the characters and monsters.
use crate::prelude::*;

mod btl_chr {
    pub const WEAK_MOTION_OFF: u32 = 0x110;
    pub const PARAMS: u32 = 0x200;
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88;
    pub const CONDITION_DEATH: u32 = 0xa8c;
}

mod btl_params {
    pub const MAX_HP: u32 = 0x54;
    pub const AGILITY: u32 = 0x6c;
    pub const CURRENT_HP: u32 = 0x90;
    pub const STATUS_TURNS: u32 = 0xc8;
    pub const WEAK_STATE: u32 = 0xfd;
    pub const WEAK_LEVEL: u32 = 0xfe;
    pub const CTB: u32 = 0x11c;
    pub const BASE_CTB: u32 = 0x11d;
    pub const ABILITY_FLAGS: u32 = 0x17c;
}

mod btl_status {
    pub const SLEEP: u32 = 0;
    pub const SILENCE: u32 = 1;
    pub const DARKNESS: u32 = 2;
    pub const HASTE: u32 = 11;
    pub const SLOW: u32 = 12;
}

mod btl_ability0 {
    pub const FIRST_STRIKE: u32 = 1;
    pub const INITIATIVE: u32 = 2;
}

mod party_slot {
    pub const ABILITY_FLAGS: u32 = 0x4a;
}

mod ctb_entry {
    pub const INITIAL_VARIANCE: u32 = 1;
}

pub fn ms_get_first_attack(c: &mut Ctx, rate: i32) -> i32 {
    let mut r = 2;
    let mut rnd = call::<i32>(c, F_brnd, &[1i32.into()]) as u8 as i32;
    for i in 0..0x12i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.i8(chr + btl_chr::PARTICIPATION_ACTIVE) != 0 {
            let slot = call::<u32>(c, F_MsGetSavePlayerPtr, &[i.into()]);
            if ((c.u16(slot + party_slot::ABILITY_FLAGS) >> btl_ability0::INITIATIVE) & 1) != 0 {
                let t = rnd - 1;
                rnd = t.wrapping_sub(rate);
                break;
            }
        }
    }
    if rnd < 0xFFi32.wrapping_sub(rate) {
        r = (rnd < rate) as i32;
    }
    r
}

pub fn ms_set_first_ctb(c: &mut Ctx, mode: i32) -> i32 {
    let mut min: i32 = -1;
    for i in 0..0x1Fi32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let p = chr + btl_chr::PARAMS;
        let agility = c.u8(p + btl_params::AGILITY);
        let count = call::<u8>(c, F_MsGetRomCTBcount, &[agility.into()]);
        c.set_u8(p + btl_params::BASE_CTB, (count as i32 * 3) as u8);
    }
    for i in 0..0x12i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let p = chr + btl_chr::PARAMS;
        let v: i32 = match mode {
            1 => 0,
            2 => c.u8(p + btl_params::BASE_CTB) as i32,
            _ => {
                let base_ctb = c.u8(p + btl_params::BASE_CTB) as i32;
                let agility = c.u8(p + btl_params::AGILITY);
                let base = call::<u32>(c, F_MsGetRomCTBbase, &[agility.into()]);
                let rnd_chr = call::<i32>(c, F_MsGetRndChr, &[i.into(), 0i32.into()]);
                let roll = call::<i32>(c, F_brnd, &[rnd_chr.into()]);
                let variance = c.u8(base + ctb_entry::INITIAL_VARIANCE) as i32;
                base_ctb - roll.wrapping_rem(variance.wrapping_add(1))
            }
        };
        let first_strike = ((c.u16(p + btl_params::ABILITY_FLAGS) >> btl_ability0::FIRST_STRIKE) & 1) != 0;
        let b = if first_strike { 0 } else { v };
        let haste = c.u8(p + btl_params::STATUS_TURNS + btl_status::HASTE) as i32;
        let slow = c.u8(p + btl_params::STATUS_TURNS + btl_status::SLOW) as i32;
        let ctb = ms_adjust_ctb(c, chr, b, haste, slow);
        c.set_u8(p + btl_params::CTB, ctb as u8);
        if c.i8(chr + btl_chr::PARTICIPATION_ACTIVE) != 0 {
            let ctb_now = c.u8(p + btl_params::CTB) as i32;
            if min < 0 || ctb_now < min {
                min = ctb_now;
            }
        }
    }
    for i in 0..8i32 {
        let chr = call::<u32>(c, F_MsGetMon, &[i.into()]);
        let p = chr + btl_chr::PARAMS;
        let v: i32 = match mode {
            1 => c.u8(p + btl_params::BASE_CTB) as i32,
            2 => 0,
            _ => {
                let base_ctb = c.u8(p + btl_params::BASE_CTB) as i32;
                let rnd_chr = call::<i32>(c, F_MsGetRndChr, &[(i + 0x14).into(), 0i32.into()]);
                let roll = call::<i32>(c, F_brnd, &[rnd_chr.into()]);
                let v = base_ctb.wrapping_mul(100).wrapping_div(100i32.wrapping_sub(roll.wrapping_rem(11)));
                if v > -1 { v } else { 0 }
            }
        };
        let flags = c.u16(p + btl_params::ABILITY_FLAGS);
        let b = if ((flags >> btl_ability0::FIRST_STRIKE) & 1) != 0 { 0 } else { v };
        let haste = c.u8(p + btl_params::STATUS_TURNS + btl_status::HASTE) as i32;
        let slow = c.u8(p + btl_params::STATUS_TURNS + btl_status::SLOW) as i32;
        let ctb = ms_adjust_ctb(c, chr, b, haste, slow);
        c.set_u8(p + btl_params::CTB, ctb as u8);
        if c.i8(chr + btl_chr::PARTICIPATION_ACTIVE) != 0 {
            let ctb_now = c.u8(p + btl_params::CTB) as i32;
            if min < 0 || ctb_now < min {
                min = ctb_now;
            }
        }
    }
    for i in 0..0x1Fi32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.i8(chr + btl_chr::PARTICIPATION_ACTIVE) != 0 {
            let p = chr + btl_chr::PARAMS;
            let ctb = (c.u8(p + btl_params::CTB) as i32).wrapping_sub(min);
            c.set_u8(p + btl_params::CTB, ctb as u8);
        }
    }
    min
}

pub fn ms_get_next_ctb(c: &mut Ctx, chr: u32, a: i32, b: i32, d: i32) -> i32 {
    let m = if a > 0 { a } else { 1 };
    let agility = c.u8(chr + btl_chr::PARAMS + btl_params::AGILITY);
    let count = call::<u8>(c, F_MsGetRomCTBcount, &[agility.into()]);
    ms_adjust_ctb(c, chr, (count as i32).wrapping_mul(m), b, d)
}

pub fn ms_adjust_ctb(c: &mut Ctx, _chr: u32, b: i32, half: i32, dbl: i32) -> i32 {
    let mut v = b;
    if half != 0 {
        v = b / 2;
    }
    let val = if dbl != 0 { v.wrapping_mul(2) } else { v };
    call::<i32>(c, F_MsCheckRange, &[val.into(), 0i32.into(), 255i32.into()])
}

pub fn ms_calc_weak_level(_c: &mut Ctx, a: i32, b: i32) -> i32 {
    let mut q = 0;
    if b != 0 {
        q = a.wrapping_mul(4).wrapping_div(b);
    }
    if a <= 0 {
        return 3;
    }
    if q <= 0 {
        return 2;
    }
    (q < 2) as i32
}

pub fn ms_set_chr_weak(c: &mut Ctx, id: i32, mode: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let p = chr + btl_chr::PARAMS;
    let cur = c.int(p + btl_params::CURRENT_HP);
    let max = c.int(p + btl_params::MAX_HP);
    let s = ms_calc_weak_level(c, cur, max);
    let mut mode = mode;
    let mut t = 0;

    if c.u8(chr + btl_chr::WEAK_MOTION_OFF) != 0 {
        mode = 0;
    } else if mode == -1 {
        mode = s;
        t = 0;
        if mode == 0 {
            let st = p + btl_params::STATUS_TURNS;
            if c.u8(st + btl_status::SLEEP) != 0 || c.u8(st + btl_status::SILENCE) != 0 || c.u8(st + btl_status::DARKNESS) != 0 {
                mode = 1;
            }
        }
        if mode == 3 {
            if call::<i32>(c, F_MsCheckDeathMotion, &[id.into(), chr.into()]) == 0 {
                t = 1;
                mode = 2;
            }
            if c.i8(chr + btl_chr::CONDITION_DEATH) == 0 {
                mode = 2;
            }
        }
        if mode == 2 {
            if c.i8(g_BtlUnderwater) != 0 {
                mode = 1;
            }
            if call::<i32>(c, F_MsGetRamChrSummon, &[id.into()]) != 0 {
                t ^= 1;
                mode = t;
            }
        }
    }
    c.set_u8(p + btl_params::WEAK_LEVEL, s as u8);
    c.set_u8(p + btl_params::WEAK_STATE, mode as u8);
    mode
}

pub fn ms_get_chr_vigor(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let p = chr + btl_chr::PARAMS;
    let cur = c.int(p + btl_params::CURRENT_HP);
    let max = c.int(p + btl_params::MAX_HP);
    if ms_calc_weak_level(c, cur, max) == 0 && call::<i32>(c, F_MsGetChrStatDeath, &[id.into()]) == 0 {
        if (call::<i32>(c, F_MsGetChrStatStone, &[id.into()]) as i8) == 0 {
            return 1;
        }
    }
    0
}

game! {
    F_MsGetFirstAttack => ms_get_first_attack(i32) -> i32;
    F_MsSetFirstCTB => ms_set_first_ctb(i32) -> i32;
    F_MsGetNextCTB => ms_get_next_ctb(u32, i32, i32, i32) -> i32;
    F_MsAdjustCTB => ms_adjust_ctb(u32, i32, i32, i32) -> i32;
    F_MsCalcWeakLevel => ms_calc_weak_level(i32, i32) -> i32;
    F_MsSetChrWeak => ms_set_chr_weak(i32, i32) -> i32;
    F_MsGetChrVigor => ms_get_chr_vigor(i32) -> i32;
}
