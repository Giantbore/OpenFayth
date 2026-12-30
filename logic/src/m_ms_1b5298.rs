//! Battle characters (tu_184): reads and sets their visibility, transparency, specular, shadow and body-hit state, and their weapons and linked characters.
use crate::prelude::*;

/// Offsets in BtlChr.
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const SPECIAL_WEAPON_ID: u32 = 0x13;
    pub const SHOWN: u32 = 0x15;
    pub const VISIBLE: u32 = 0x16;
    pub const VISIBLE_OUT: u32 = 0x1b;
    pub const WEAPON_VISIBLE: u32 = 0x1d;
    pub const BIND_EFFECT_ACTIVE: u32 = 0x1f;
    pub const SHADOW_ENTRY: u32 = 0x25;
    pub const SHADOW_REQUESTS: u32 = 0x26;
    pub const SHADOW_MODE: u32 = 0x29;
    pub const SHADOW_MODES: u32 = 0x2a;
    pub const BODY_HIT_FLAG: u32 = 0x2d;
    pub const BODY_HIT_REQUESTS: u32 = 0x2e;
    pub const EN_MAP_ID: u32 = 0x32;
    pub const CALC_NORM: u32 = 0x33;
    pub const BIND_EFFECT_REQUESTED: u32 = 0x36;
    pub const OPACITY: u32 = 0x40;
    pub const MOTION_SIGNALS: u32 = 0x5c;
    pub const MOVE_FLAG: u32 = 0xd2;
    pub const APPEAR_INVISIBLE_FLAG: u32 = 0xe3;
    pub const LINK_PARENT: u32 = 0xff;
    pub const LINK_COUNT: u32 = 0x100;
    pub const BATTLE_POSITION_FORMATION: u32 = 0x1bc;
    pub const DISTANCE: u32 = 0x1bf;
    pub const GROUP: u32 = 0x1c4;
    pub const FLYING: u32 = 0x1c5;
    pub const MOVE_POSITION_FORMATION: u32 = 0x1c9;
    pub const OVERDRIVE_MODE: u32 = 0x27b;
    pub const OVERDRIVE: u32 = 0x27c;
    pub const MAX_OVERDRIVE: u32 = 0x27d;
    pub const CURSOR_ON: u32 = 0xa99;
    pub const EVENT_CHR: u32 = 0xa9d;
    pub const EVENT_FLAG: u32 = 0xa9e;
    pub const EFFECT_VAR: u32 = 0xacc;
}

/// Offset in GameState (btl).
mod game_state {
    pub const CAMERA_VISIBLE_CHANGED: u32 = 0x212e;
}

pub fn ms_set_chr_formation(c: &mut Ctx, arg: i32, v: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::BATTLE_POSITION_FORMATION, v as u8);
        c.set_u8(bc + btl_chr::MOVE_POSITION_FORMATION, v as u8);
        return -1;
    }
    0
}

pub fn ms_set_chr_move_flag(c: &mut Ctx, arg: i32, v: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::MOVE_FLAG, v as u8);
        return -1;
    }
    0
}

pub fn ms_get_chr_dist(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.i8(bc + btl_chr::DISTANCE) as i32;
    }
    0
}

pub fn ms_get_chr_group(c: &mut Ctx, id: i32) -> u8 {
    let id = id as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(bc + btl_chr::GROUP) & 7;
    }
    0
}

pub fn ms_get_chr_fly(c: &mut Ctx, id: i32) -> i32 {
    let id = id as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.i8(bc + btl_chr::FLYING) as i32;
    }
    0
}

pub fn ms_get_chr_ground(c: &mut Ctx, arg: i32) -> f32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            return call::<f32>(c, F_Ch_GetJimen, &[chr.into()]);
        }
    }
    0.0
}

pub fn ms_get_chr_event_flag(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let mut r = 0;
    let id = a as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        r = c.i8(bc + btl_chr::EVENT_CHR) as i32;
        let v = c.u16(bc + btl_chr::EVENT_FLAG);
        if r != 0 && v != 0xff && v as i32 != b {
            r = 2;
        }
    }
    r
}

pub fn ms_get_chr_cursor_flag(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.i8(bc + btl_chr::CURSOR_ON) as i32;
    }
    0
}

pub fn ms_get_chr_effect_level(c: &mut Ctx, id: u8) -> u8 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            return call::<i32>(c, F_Ch_EffectGetEffectLevel, &[chr.into()]) as u8;
        }
    }
    0
}

pub fn ms_get_chr_effect_variable(c: &mut Ctx, arg: i32) -> u8 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(bc + btl_chr::EFFECT_VAR);
    }
    0
}

pub fn ms_get_chr_limit_type(c: &mut Ctx, id: u8) -> u8 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(bc + btl_chr::OVERDRIVE_MODE);
    }
    0
}

pub fn ms_get_chr_limit_gauge(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(bc + btl_chr::OVERDRIVE) as i32;
    }
    0
}

pub fn ms_get_chr_motion_signal(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.int(bc + btl_chr::MOTION_SIGNALS);
    }
    0
}

pub fn ms_get_chr_limit_gauge_max(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(bc + btl_chr::MAX_OVERDRIVE) as i32;
    }
    0
}

pub fn ms_set_all_visible(c: &mut Ctx, id: i32) -> i32 {
    let players = ms_set_players_visible(c, id);
    let monsters = ms_set_mons_visible(c, id);
    players.wrapping_add(monsters)
}

pub fn ms_set_players_visible(c: &mut Ctx, a: i32) -> i32 {
    for i in 0i32..18 {
        call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_set_chr_visible(c, i, a);
    }
    18
}

pub fn ms_set_mons_visible(c: &mut Ctx, a: i32) -> i32 {
    for i in 0x14i32..0x1c {
        call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_set_chr_visible(c, i, a);
    }
    8
}

pub fn ms_set_chr_visible_camera_all(c: &mut Ctx, a: i32) {
    for i in 0i32..0x1f {
        ms_set_chr_visible_camera(c, i, a);
    }
}

pub fn ms_set_chr_visible_main(c: &mut Ctx, a: i32, b: i32) -> i32 {
    ms_set_chr_visible_req(c, a, 0, b)
}

pub fn ms_set_chr_visible_appear(c: &mut Ctx, a: i32, b: i32) -> i32 {
    ms_set_chr_visible_req(c, a, 1, b)
}

pub fn ms_set_chr_visible(c: &mut Ctx, a: i32, b: i32) -> i32 {
    ms_set_chr_visible_req(c, a, 2, b)
}

pub fn ms_set_chr_visible_camera(c: &mut Ctx, a: i32, b: i32) -> i32 {
    c.set_u8(g_BtlCameraVisibleChanged, 1);
    ms_set_chr_visible_req(c, a, 3, b)
}

pub fn ms_set_chr_visible_req(c: &mut Ctx, id: i32, idx: i32, v: i32) -> i32 {
    let mut r = 0;
    let mut vis = 1;
    let id = id & 0xff;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(bc.wrapping_add(btl_chr::VISIBLE).wrapping_add(idx as u32), v as u8);
    let chr = c.word(bc + btl_chr::CHR);
    for i in 0..4u32 {
        if c.i8(bc + btl_chr::VISIBLE + i) == 0 {
            vis = 0;
        }
    }
    c.set_u8(bc + btl_chr::SHOWN, vis as u8);
    if chr != 0 {
        if vis != 0 && c.u8(bc + btl_chr::BIND_EFFECT_REQUESTED) as i8 != 0 {
            c.set_u8(bc + btl_chr::BIND_EFFECT_REQUESTED, 0);
            c.set_u8(bc + btl_chr::BIND_EFFECT_ACTIVE, 1);
            call::<()>(c, F_op_et_bindeff, &[chr.into()]);
        }
        if vis != 0 {
            call::<i32>(c, F_Ch_SetHideBattle, &[chr.into(), 0i32.into()]);
            call::<i32>(c, F_Ch_SetHideEffect, &[chr.into(), 0i32.into()]);
            let en = c.i8(bc + btl_chr::EN_MAP_ID);
            call::<()>(c, F_Ch_EnMapID, &[chr.into(), en.into()]);
            let cn = c.i8(bc + btl_chr::CALC_NORM);
            call::<i32>(c, F_Ch_SetCalcNorm, &[chr.into(), cn.into()]);
            ms_set_chr_shadow_req(c, bc, 1, -1);
        } else {
            call::<i32>(c, F_Ch_SetHideBattle, &[chr.into(), 1i32.into()]);
            call::<i32>(c, F_Ch_SetHideEffect, &[chr.into(), 1i32.into()]);
            call::<()>(c, F_Ch_EnMapID, &[chr.into(), 0i32.into()]);
            call::<i32>(c, F_Ch_SetCalcNorm, &[chr.into(), 0i32.into()]);
            ms_set_chr_shadow_req(c, bc, 1, 0);
        }
        ms_set_chr_body_hit(c, bc, 1, vis);
        r = 1;
    }
    let special = c.u8(bc + btl_chr::SPECIAL_WEAPON_ID);
    if special != 0xff {
        ms_set_chr_visible_req(c, special as i32, idx, v);
    }
    if c.u8(bc + btl_chr::LINK_COUNT) != 0 {
        for i in 0i32..0x1f {
            let o = call::<u32>(c, F_MsGetChr, &[i.into()]);
            if c.u8(o + btl_chr::LINK_PARENT) as i32 == id {
                ms_set_chr_visible_req(c, i, idx, v);
            }
        }
    }
    if c.i8(bc + btl_chr::WEAPON_VISIBLE) == 0 {
        vis = 0;
    }
    for i in 0i32..2 {
        let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
        if s != 0 {
            let wchr = c.word(s + btl_chr::CHR);
            if wchr != 0 {
                if vis != 0 {
                    call::<i32>(c, F_Ch_SetHideBattle, &[wchr.into(), 0i32.into()]);
                    call::<i32>(c, F_Ch_SetHideEffect, &[wchr.into(), 0i32.into()]);
                    let en = c.i8(s + btl_chr::EN_MAP_ID);
                    call::<()>(c, F_Ch_EnMapID, &[wchr.into(), en.into()]);
                    let cn = c.i8(s + btl_chr::CALC_NORM);
                    call::<i32>(c, F_Ch_SetCalcNorm, &[wchr.into(), cn.into()]);
                    ms_set_chr_shadow_req(c, s, 1, -1);
                } else {
                    call::<i32>(c, F_Ch_SetHideBattle, &[wchr.into(), 1i32.into()]);
                    call::<i32>(c, F_Ch_SetHideEffect, &[wchr.into(), 1i32.into()]);
                    call::<()>(c, F_Ch_EnMapID, &[wchr.into(), 0i32.into()]);
                    call::<i32>(c, F_Ch_SetCalcNorm, &[wchr.into(), 0i32.into()]);
                    ms_set_chr_shadow_req(c, s, 1, 0);
                }
                ms_set_chr_body_hit(c, s, 1, vis);
            }
        }
    }
    r
}

pub fn ms_set_chr_visible_btl2_event(c: &mut Ctx, id: u8, idx: i32, v: i32) -> i32 {
    let mut r = 0;
    let mut vis = 1;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(bc.wrapping_add(btl_chr::VISIBLE).wrapping_add(idx as u32), v as u8);
    for i in 0..4u32 {
        if c.i8(bc + btl_chr::VISIBLE + i) == 0 {
            vis = 0;
        }
    }
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        call::<i32>(c, F_Ch_SetHideBattle, &[chr.into(), 0i32.into()]);
        call::<i32>(c, F_Ch_SetHideEffect, &[chr.into(), 0i32.into()]);
        if vis == 0 {
            c.set_u8(bc + btl_chr::VISIBLE_OUT, 0);
            call::<i32>(c, F_Ch_SetHideEvent, &[chr.into(), 1i32.into()]);
        }
        r = 1;
    }
    for i in 0i32..2 {
        let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
        if s != 0 {
            let wchr = c.word(s + btl_chr::CHR);
            if wchr != 0 {
                call::<i32>(c, F_Ch_SetHideBattle, &[wchr.into(), 0i32.into()]);
                call::<i32>(c, F_Ch_SetHideEffect, &[wchr.into(), 0i32.into()]);
                if vis == 0 {
                    call::<i32>(c, F_Ch_SetHideEvent, &[wchr.into(), 1i32.into()]);
                }
            }
        }
    }
    r
}

pub fn ms_set_chr_visible_event(c: &mut Ctx, arg: i32, v: i32) -> i32 {
    let id = arg as u8;
    let mut r = 0;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        call::<i32>(c, F_Ch_SetHideEvent, &[chr.into(), v.into()]);
        r = 1;
    }
    for i in 0i32..2 {
        let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
        if s != 0 {
            let wchr = c.word(s + btl_chr::CHR);
            if wchr != 0 {
                call::<i32>(c, F_Ch_SetHideEvent, &[wchr.into(), v.into()]);
            }
        }
    }
    r
}

pub fn ms_return_camera_visible(c: &mut Ctx) {
    if c.i8(btl + game_state::CAMERA_VISIBLE_CHANGED) != 0 {
        c.set_u8(btl + game_state::CAMERA_VISIBLE_CHANGED, 0);
        ms_set_chr_visible_camera_all(c, 1);
    }
}

pub fn ms_set_chr_transparent(c: &mut Ctx, id: i32, f: f32, b: i32) -> i32 {
    let id = id & 0xff;
    let mut r = 0;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_float(bc + btl_chr::OPACITY, f);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        call::<()>(c, F_Ch_SetTransparent, &[chr.into(), f.into(), b.into()]);
        r = 1;
    }
    for i in 0i32..2 {
        let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
        if s != 0 {
            c.set_float(s + btl_chr::OPACITY, f);
            let schr = c.word(s + btl_chr::CHR);
            if schr != 0 {
                call::<()>(c, F_Ch_SetTransparent, &[schr.into(), f.into(), b.into()]);
            }
        }
    }
    if c.u8(bc + btl_chr::LINK_COUNT) != 0 {
        for i in 0i32..0x1f {
            let o = call::<u32>(c, F_MsGetChr, &[i.into()]);
            if c.u8(o + btl_chr::LINK_PARENT) as i32 == id {
                ms_set_chr_transparent(c, i, f, b);
            }
        }
    }
    r
}

pub fn ms_set_chr_transparent_visible(c: &mut Ctx, id: i32, f1: f32, f2: f32, a: i32, flags: i32) -> i32 {
    let id = id & 0xff;
    let mut r = 0;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let mut chr = c.word(bc + btl_chr::CHR);
    if chr != 0 && (flags & 1) != 0 {
        c.set_float(bc + btl_chr::OPACITY, f2);
        c.set_u8(bc + btl_chr::APPEAR_INVISIBLE_FLAG, 0);
        r = 1;
        ms_set_chr_visible_appear(c, id, 1);
        call::<()>(c, F_Ch_SetTransparent, &[chr.into(), f1.into(), 0i32.into()]);
        call::<()>(c, F_Ch_SetTransparent, &[chr.into(), f2.into(), a.into()]);
        for i in 0i32..2 {
            let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
            if s != 0 {
                chr = c.word(s + btl_chr::CHR);
                c.set_float(s + btl_chr::OPACITY, f2);
                if chr != 0 {
                    call::<()>(c, F_Ch_SetTransparent, &[chr.into(), f1.into(), 0i32.into()]);
                    call::<()>(c, F_Ch_SetTransparent, &[chr.into(), f2.into(), a.into()]);
                }
            }
        }
        if c.u8(bc + btl_chr::LINK_COUNT) != 0 {
            for i in 0i32..0x1f {
                let o = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.u8(o + btl_chr::LINK_PARENT) as i32 == id {
                    ms_set_chr_transparent_visible(c, i, f1, f2, a, flags);
                }
            }
        }
    }
    r
}

pub fn ms_set_chr_specular(c: &mut Ctx, id: i32, f: f32, b: i32) -> i32 {
    let id = id & 0xff;
    let mut r = 0;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        call::<()>(c, F_Ch_SetSpecularAlpha, &[chr.into(), f.into(), b.into()]);
        r = 1;
    }
    for i in 0i32..2 {
        let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), i.into()]);
        if s != 0 {
            let schr = c.word(s + btl_chr::CHR);
            if schr != 0 {
                call::<()>(c, F_Ch_SetSpecularAlpha, &[schr.into(), f.into(), b.into()]);
            }
        }
    }
    if c.u8(bc + btl_chr::LINK_COUNT) != 0 {
        for i in 0i32..0x1f {
            let o = call::<u32>(c, F_MsGetChr, &[i.into()]);
            if c.u8(o + btl_chr::LINK_PARENT) as i32 == id {
                ms_set_chr_specular(c, i, f, b);
            }
        }
    }
    r
}

pub fn ms_set_all_body_hit(c: &mut Ctx, a: i32) {
    for i in 0i32..0x1f {
        let o = call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_set_chr_body_hit(c, o, 2, a);
    }
}

pub fn ms_clear_body_hit_bits(c: &mut Ctx, mask: i32) {
    for i in 0i32..0x1f {
        if ((mask >> i) & 1) != 0 {
            let o = call::<u32>(c, F_MsGetChr, &[i.into()]);
            ms_set_chr_body_hit(c, o, 2, 0);
        }
    }
}

pub fn ms_set_chr_body_hit_by_id(c: &mut Ctx, id: u8, b: i32) -> u32 {
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    ms_set_chr_body_hit(c, bc, 2, b)
}

pub fn ms_set_chr_body_hit(c: &mut Ctx, bc: u32, i: i32, v: i32) -> u32 {
    let chr = c.word(bc + btl_chr::CHR);
    if v >= 0 && i < 4 {
        c.set_u8(bc.wrapping_add(btl_chr::BODY_HIT_REQUESTS).wrapping_add(i as u32), v as u8);
    }
    let mut all = 1i8;
    for k in 0..4u32 {
        if c.i8(bc + btl_chr::BODY_HIT_REQUESTS + k) == 0 {
            all = 0;
            break;
        }
    }
    c.set_u8(bc + btl_chr::BODY_HIT_FLAG, all as u8);
    if chr != 0 {
        call::<i32>(c, F_Ch_EnBodyHit, &[chr.into(), all.into()]);
    }
    chr
}

pub fn ms_set_chr_shadow(c: &mut Ctx, a: i32, b: i32) -> i32 {
    ms_set_chr_shadow_mode(c, a, 2, b)
}

pub fn ms_set_chr_shadow_mode(c: &mut Ctx, id: i32, i: i32, v: i32) -> i32 {
    let id = id & 0xff;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    ms_set_chr_shadow_req(c, bc, i, v);
    for k in 0i32..2 {
        let s = call::<u32>(c, F_MsGetWeapon, &[id.into(), k.into()]);
        if s != 0 {
            ms_set_chr_shadow_req(c, s, i, v);
        }
    }
    if c.u8(bc + btl_chr::LINK_COUNT) != 0 {
        for k in 0i32..0x1f {
            let o = call::<u32>(c, F_MsGetChr, &[k.into()]);
            if c.u8(o + btl_chr::LINK_PARENT) as i32 == id {
                ms_set_chr_shadow_mode(c, k, i, v);
            }
        }
    }
    0
}

pub fn ms_set_chr_shadow_req(c: &mut Ctx, bc: u32, i: i32, v: i32) -> u32 {
    let chr = c.word(bc + btl_chr::CHR);
    if i < 3 {
        c.set_u8(bc.wrapping_add(btl_chr::SHADOW_REQUESTS).wrapping_add(i as u32), v as u8);
    }
    let mut sel = 0i8;
    for k in 0..3u32 {
        let req = c.i8(bc + btl_chr::SHADOW_REQUESTS + k);
        if req >= 0 {
            sel = req;
            if sel == 0 {
                break;
            }
        }
    }
    c.set_u8(bc + btl_chr::SHADOW_ENTRY, sel as u8);
    let mode = c.i8(bc + btl_chr::SHADOW_MODES + sel as u32);
    c.set_u8(bc + btl_chr::SHADOW_MODE, mode as u8);
    if chr != 0 {
        call::<i8>(c, F_Ch_SetShadowMode, &[chr.into(), mode.into()]);
    }
    chr
}

game! {
    F_MsSetChrFormation => ms_set_chr_formation(i32, i32) -> i32;
    F_MsSetChrMoveFlag => ms_set_chr_move_flag(i32, i32) -> i32;
    F_MsGetChrDist => ms_get_chr_dist(i32) -> i32;
    F_MsGetChrGroup => ms_get_chr_group(i32) -> u8;
    F_MsGetChrFly => ms_get_chr_fly(i32) -> i32;
    F_MsGetChrGround => ms_get_chr_ground(i32) -> f32;
    F_MsGetChrEventFlag => ms_get_chr_event_flag(i32, i32) -> i32;
    F_MsGetChrCursorFlag => ms_get_chr_cursor_flag(i32) -> i32;
    F_MsGetChrEffectLevel => ms_get_chr_effect_level(u8) -> u8;
    F_MsGetChrEffectVariable => ms_get_chr_effect_variable(i32) -> u8;
    F_MsGetChrLimitType => ms_get_chr_limit_type(u8) -> u8;
    F_MsGetChrLimitGauge => ms_get_chr_limit_gauge(i32) -> i32;
    F_MsGetChrMotionSignal => ms_get_chr_motion_signal(i32) -> i32;
    F_MsGetChrLimitGaugeMax => ms_get_chr_limit_gauge_max(i32) -> i32;
    F_MsSetAllVisible => ms_set_all_visible(i32) -> i32;
    F_MsSetPlayersVisible => ms_set_players_visible(i32) -> i32;
    F_MsSetMonsVisible => ms_set_mons_visible(i32) -> i32;
    F_MsSetChrVisibleCameraAll => ms_set_chr_visible_camera_all(i32);
    F_MsSetChrVisibleMain => ms_set_chr_visible_main(i32, i32) -> i32;
    F_MsSetChrVisibleAppear => ms_set_chr_visible_appear(i32, i32) -> i32;
    F_MsSetChrVisible => ms_set_chr_visible(i32, i32) -> i32;
    F_MsSetChrVisibleCamera => ms_set_chr_visible_camera(i32, i32) -> i32;
    F_msSetChrVisibleReq => ms_set_chr_visible_req(i32, i32, i32) -> i32;
    F_MsSetChrVisibleBtl2Event => ms_set_chr_visible_btl2_event(u8, i32, i32) -> i32;
    F_MsSetChrVisibleEvent => ms_set_chr_visible_event(i32, i32) -> i32;
    F_MsReturnCameraVisible => ms_return_camera_visible();
    F_MsSetChrTransparent => ms_set_chr_transparent(i32, f32, i32) -> i32;
    F_MsSetChrTransparentVisible => ms_set_chr_transparent_visible(i32, f32, f32, i32, i32) -> i32;
    F_MsSetChrSpecular => ms_set_chr_specular(i32, f32, i32) -> i32;
    F_MsSetAllBodyHit => ms_set_all_body_hit(i32);
    F_MsClearBodyHitBits => ms_clear_body_hit_bits(i32);
    F_MsSetChrBodyHitById => ms_set_chr_body_hit_by_id(u8, i32) -> u32;
    F_msSetChrBodyHit => ms_set_chr_body_hit(u32, i32, i32) -> u32;
    F_MsSetChrShadow => ms_set_chr_shadow(i32, i32) -> i32;
    F_MsSetChrShadowMode => ms_set_chr_shadow_mode(i32, i32, i32) -> i32;
    F_msSetChrShadowReq => ms_set_chr_shadow_req(u32, i32, i32) -> u32;
}
