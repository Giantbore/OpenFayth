//! Battle characters (BtlChr): sizes, positions, status flags, directions and limit bar.
use crate::prelude::*;

/// Offsets of the fields of a battle character (BtlChr), in bytes.
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const ID: u32 = 0x0c;
    pub const SHOWN: u32 = 0x15;
    pub const GRAVITY_MODE: u32 = 0x34;
    pub const OPACITY: u32 = 0x40;
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Y: u32 = 0x64;
    pub const SCALE_Z: u32 = 0x68;
    pub const DIRECTION_FIX_FLAG: u32 = 0xdb;
    pub const MOTION_LEVEL: u32 = 0xe0;
    pub const DIRECTION_MODE: u32 = 0xeb;
    pub const FEC: u32 = 0xec;
    pub const DIRECTION_CACHED: u32 = 0xed;
    pub const DIRECTION_FRAMES_LEFT: u32 = 0xee;
    pub const DIRECTION_RAMP_FRAMES: u32 = 0xef;
    pub const DIRECTION_HOLD_FRAMES: u32 = 0xf0;
    pub const DIRECTION_TARGET_ID: u32 = 0xf1;
    pub const LINK_PARENT: u32 = 0xff;
    pub const LINK_ELEMENT: u32 = 0x101;
    pub const F150: u32 = 0x150;
    pub const TARGET_DIRECTION: u32 = 0x15c;
    pub const THICKNESS: u32 = 0x1a4;
    pub const LIMIT_BAR_POS: u32 = 0x1ac;
    pub const FLYING: u32 = 0x1c5;
    pub const TARGET_DIRECTION_FORCED: u32 = 0x1d0;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
    pub const FORCED_TARGET_DIRECTION: u32 = 0x1fc;
    /// params.statusFlags
    pub const STATUS_FLAGS: u32 = 0x2c6;
    /// params.weakState
    pub const WEAK_STATE: u32 = 0x2fd;
    /// params.limitBarFlag
    pub const LIMIT_BAR_FLAG: u32 = 0x3d8;
    /// params.limitBarFlagCam
    pub const LIMIT_BAR_FLAG_CAM: u32 = 0x3d9;
    /// condition.bytes.death
    pub const CONDITION_DEATH: u32 = 0xa8c;
    /// condition.bytes.stone
    pub const CONDITION_STONE: u32 = 0xa8e;
    /// groundPosition: x at +0, y at +4
    pub const GROUND_POSITION: u32 = 0xc14;
    pub const DEATH_POSITION_Y: u32 = 0xc30;
}

/// Offsets of the fields of the battle state (GameState `btl`), in bytes.
mod game_state {
    pub const UNDERWATER: u32 = 0x20fe;
    pub const USE_DEATH_POSITION: u32 = 0x210d;
}

/// Bit numbers of statusFlags (enum BattleStatusBit).
const BTL_ST_ZOMBIE: i32 = 1;
const BTL_ST_POISON: i32 = 3;

pub fn ms_get_chr_height(c: &mut Ctx, id: i32) -> f32 {
    let i = id as u8;
    let mut r = 0.0f32;
    let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        let h = call::<f32>(c, F_Ch_GetFixHeight, &[chr.into()]);
        let sy = c.float(bc + btl_chr::SCALE_Y);
        r = fmul(h, sy);
    }
    r
}

pub fn ms_get_chr_width(c: &mut Ctx, id: i32) -> f32 {
    let i = id as u8;
    let mut r = 0.0f32;
    let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        let t = c.float(bc + btl_chr::THICKNESS);
        let sz = c.float(bc + btl_chr::SCALE_Z);
        r = fmul(t, sz);
    }
    r
}

pub fn ms_get_chr_cam_width(c: &mut Ctx, id: i32) -> f32 {
    let i = id as u8;
    let mut r = 0.0f32;
    let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        let t = call::<f32>(c, F_Ch_GetThicknessBtlCam, &[chr.into()]);
        let sz = c.float(bc + btl_chr::SCALE_Z);
        r = fmul(t, sz);
    }
    r
}

pub fn ms_get_chr_cam_height(c: &mut Ctx, id: i32) -> f32 {
    let i = id as u8;
    let mut r = 0.0f32;
    let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        let h = call::<f32>(c, F_Ch_GetCamHeight, &[chr.into()]);
        let sy = c.float(bc + btl_chr::SCALE_Y);
        r = fmul(h, sy);
    }
    r
}

pub fn ms_get_chr_stat_death(c: &mut Ctx, id: i32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.i8(bc + btl_chr::CONDITION_DEATH) != 0 {
            return 1;
        }
    }
    0
}

pub fn ms_get_chr_stat_poison(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let flags = c.u16(bc + btl_chr::STATUS_FLAGS) as i32;
        return (flags >> BTL_ST_POISON) & 1;
    }
    0
}

pub fn ms_get_chr_stat_stone(c: &mut Ctx, id: i32) -> i8 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.i8(bc + btl_chr::CONDITION_STONE);
    }
    0
}

pub fn ms_get_chr_stat_zombie(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let flags = c.u16(bc + btl_chr::STATUS_FLAGS) as i32;
        return (flags >> BTL_ST_ZOMBIE) & 1;
    }
    0
}

pub fn ms_get_chr_stat_weak(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(bc + btl_chr::WEAK_STATE) as i32;
    }
    0
}

pub fn ms_get_trans_chr_pos(c: &mut Ctx, bc: u32, out: u32) {
    let parent = c.u8(bc + btl_chr::LINK_PARENT);
    if parent != 0xff {
        let t = call::<u32>(c, F_MsGetChrHandle, &[parent.into()]);
        if t != 0 {
            let elem = c.u8(bc + btl_chr::LINK_ELEMENT);
            call::<()>(c, F_Ch_OptposGet, &[t.into(), (elem as i32).into(), out.into()]);
        }
    } else {
        let id = c.u8(bc + btl_chr::ID);
        call::<i32>(c, F_MsGetChrBtlPos, &[(id as i32).into(), out.into()]);
    }
}

pub fn ms_get_chr_pos_from_btl_chr(c: &mut Ctx, bc: u32, v: u32) {
    let chr = c.word(bc + btl_chr::CHR);
    let mut t = 0u32;
    let parent = c.u8(bc + btl_chr::LINK_PARENT);
    if parent != 0xff {
        t = call::<u32>(c, F_MsGetChrHandle, &[parent.into()]);
        if t != 0 {
            let elem = c.u8(bc + btl_chr::LINK_ELEMENT);
            call::<()>(c, F_Ch_OptposGet, &[t.into(), (elem as i32).into(), v.into()]);
        }
    }
    if t == 0 {
        if chr != 0 {
            call::<()>(c, F_Ch_GetPos, &[chr.into(), v.into(), (v + 4).into(), (v + 8).into()]);
        } else {
            ms_get_trans_chr_pos(c, bc, v);
        }
    }
    c.set_float(v + 12, 1.0);
}

pub fn ms_get_chr_pos(c: &mut Ctx, id: i32, pos: u32) -> i32 {
    let id8 = id as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id8.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id8.into()]);
        ms_get_chr_pos_from_btl_chr(c, bc, pos);
    }
    0
}

pub fn ms_get_chr_top_pos(c: &mut Ctx, a: i32, v: u32) -> i32 {
    let id = a & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        ms_get_chr_pos_from_btl_chr(c, bc, v);
        let flying = c.i8(bc + btl_chr::FLYING) != 0;
        let y = c.float(v + 4);
        let h = ms_get_chr_height(c, id);
        if flying || c.i8(g_BtlUnderwater) != 0 {
            c.set_float(v + 4, fsub(y, fmul(h, 0.5)));
        } else {
            c.set_float(v + 4, fsub(y, h));
        }
        return -1;
    }
    0
}

pub fn ms_get_chr_center_pos(c: &mut Ctx, a: i32, v: u32) -> i32 {
    let id = a & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        ms_get_chr_pos_from_btl_chr(c, bc, v);
        if c.i8(bc + btl_chr::FLYING) == 0 && c.i8(g_BtlUnderwater) == 0 {
            let y = c.float(v + 4);
            let h = ms_get_chr_height(c, id);
            c.set_float(v + 4, fsub(y, fmul(h, 0.5)));
        }
        return -1;
    }
    0
}

pub fn ms_get_chr_bottom_pos(c: &mut Ctx, id: i32, pos: u32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) == 0 {
        return 0;
    }
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    ms_get_chr_pos_from_btl_chr(c, bc, pos);
    if c.i8(bc + btl_chr::FLYING) != 0 || c.i8(g_BtlUnderwater) != 0 {
        let y = c.float(pos + 4);
        let h = ms_get_chr_height(c, id);
        c.set_float(pos + 4, fadd(y, fmul(h, 0.5)));
    }
    -1
}

pub fn ms_get_chr_org_center_pos(c: &mut Ctx, id: i32, pos: u32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        let p = if chr != 0 {
            call::<u32>(c, F_Ch_GetOrgMatrix, &[chr.into()])
        } else {
            0
        };
        if p != 0 {
            let x = c.float(p + 48);
            let y = c.float(p + 52);
            let z = c.float(p + 56);
            c.set_float(pos, x);
            c.set_float(pos + 4, y);
            c.set_float(pos + 8, z);
        } else {
            ms_get_chr_pos_from_btl_chr(c, bc, pos);
            if c.i8(btl + game_state::USE_DEATH_POSITION) != 0 && c.i8(bc + btl_chr::CONDITION_DEATH) == 2 {
                let dy = c.float(bc + btl_chr::DEATH_POSITION_Y);
                c.set_float(pos + 4, dy);
            }
            if c.i8(bc + btl_chr::FLYING) != 0 || c.i8(btl + game_state::UNDERWATER) != 0 {
                let y = c.float(pos + 4);
                let h = ms_get_chr_height(c, id);
                c.set_float(pos + 4, fadd(y, fmul(h, 0.5)));
            }
        }
        c.set_float(pos + 12, 1.0);
        return -1;
    }
    0
}

pub fn ms_get_chr_target_dir(c: &mut Ctx, id: i32, a: f32) -> f32 {
    let mut b = 0.0f32;
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.i8(bc + btl_chr::TARGET_DIRECTION_FORCED) != 0 {
            b = c.float(bc + btl_chr::FORCED_TARGET_DIRECTION);
        } else {
            b = c.float(bc + btl_chr::TARGET_DIRECTION);
        }
    }
    call::<f32>(c, F_MsNearRag, &[a.into(), b.into()])
}

pub fn ms_get_chr_scale(c: &mut Ctx, arg: i32, out: u32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 && out != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let sx = c.float(bc + btl_chr::SCALE_X);
        let sy = c.float(bc + btl_chr::SCALE_Y);
        let sz = c.float(bc + btl_chr::SCALE_Z);
        c.set_float(out, sx);
        c.set_float(out + 4, sy);
        c.set_float(out + 8, sz);
        return -1;
    }
    0
}

pub fn ms_set_chr_pos(c: &mut Ctx, arg: i32, v: u32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            let x = c.float(v);
            let y = c.float(v + 4);
            let z = c.float(v + 8);
            if c.i8(bc + btl_chr::GRAVITY_MODE) == 0 {
                call::<()>(c, F_Ch_SetPos3, &[chr.into(), x.into(), y.into(), z.into()]);
            } else {
                call::<()>(c, F_Ch_SetPos, &[chr.into(), x.into(), z.into()]);
            }
            return -1;
        }
    }
    0
}

pub fn ms_set_chr_pos2d(c: &mut Ctx, id: u8, v: u32) -> i32 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            let x = c.float(v);
            let z = c.float(v + 8);
            call::<()>(c, F_Ch_SetPos, &[chr.into(), x.into(), z.into()]);
            return -1;
        }
    }
    0
}

pub fn ms_set_chr_pos_reset(c: &mut Ctx, id: i32, v: u32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            let x = c.float(v);
            let y = c.float(v + 4);
            let z = c.float(v + 8);
            if c.i8(bc + btl_chr::GRAVITY_MODE) == 0 {
                call::<()>(c, F_Ch_SetPos3, &[chr.into(), x.into(), y.into(), z.into()]);
            } else {
                call::<()>(c, F_Ch_SetPos, &[chr.into(), x.into(), z.into()]);
            }
            call::<()>(c, F_Ch_ClothReset, &[chr.into()]);
            return -1;
        }
    }
    0
}

pub fn ms_set_bind_to_elem(c: &mut Ctx, a_arg: i32, b: i32, elem: i32) {
    let a = a_arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[a.into()]) != 0 {
        let s1 = call::<u32>(c, F_MsGetChrHandle, &[a.into()]);
        if s1 != 0 {
            if b >= 0 {
                let s0 = call::<u32>(c, F_MsGetChrHandle, &[(b as u8).into()]);
                if s0 != 0 {
                    call::<()>(c, F_Ch_BindToElem, &[s1.into(), s0.into(), elem.into()]);
                    with_stack(c, 16, |c, v| {
                        call::<()>(c, F_Ch_OptposGet, &[s0.into(), elem.into(), v.into()]);
                        ms_set_chr_pos(c, a as i32, v);
                    });
                }
            } else {
                call::<()>(c, F_Ch_BindToElem, &[s1.into(), 0u32.into(), elem.into()]);
            }
        }
    }
}

pub fn ms_set_chr_gravity(c: &mut Ctx, id: i32, v: i32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) == 0 {
        return 1;
    }
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let old = c.i8(bc + btl_chr::GRAVITY_MODE);
    c.set_u8(bc + btl_chr::GRAVITY_MODE, v as u8);
    let chr = c.word(bc + btl_chr::CHR);
    if chr != 0 {
        let mode = c.i8(bc + btl_chr::GRAVITY_MODE) as i32;
        call::<()>(c, F_Ch_SetGravMode, &[chr.into(), mode.into()]);
    }
    old as i32
}

pub fn ms_get_chr_dir(c: &mut Ctx, arg: i32, out: u32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            let r = call::<f32>(c, F_Ch_GetRot, &[chr.into()]);
            c.set_float(out, r);
            return -1;
        }
    }
    0
}

pub fn ms_get_chr_btl_dir(c: &mut Ctx, arg: i32) -> f32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let idx = c.i8(bc + btl_chr::BATTLE_DIRECTION_INDEX) as i32;
        let at = bc.wrapping_add(btl_chr::BATTLE_DIRECTIONS).wrapping_add((idx as u32).wrapping_mul(4));
        return c.float(at);
    }
    0.0
}

pub fn ms_set_chr_rot(c: &mut Ctx, arg: i32, v: f32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            call::<()>(c, F_Ch_SetRot, &[chr.into(), v.into()]);
            return -1;
        }
    }
    0
}

pub fn ms_set_chr_dir_f(c: &mut Ctx, arg: i32, v: f32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            call::<()>(c, F_Ch_SetDirF, &[chr.into(), v.into()]);
            return -1;
        }
    }
    0
}

pub fn ms_get_chr_motion_level(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.i8(bc + btl_chr::MOTION_LEVEL) as i32
}

pub fn ms_set_chr_motion_level(c: &mut Ctx, arg: i32, v: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::MOTION_LEVEL, v as u8);
        return -1;
    }
    0
}

pub fn ms_get_chr_limit_bar_flag(c: &mut Ctx, id: i32) -> i32 {
    let id = id & 0xff;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let visible = c.u8(bc + btl_chr::LIMIT_BAR_FLAG) != 0
        && c.u8(bc + btl_chr::LIMIT_BAR_FLAG_CAM) != 0
        && c.i8(bc + btl_chr::SHOWN) != 0
        && !feq(c.float(bc + btl_chr::OPACITY), 0.0);
    if !visible {
        return 0;
    }
    // Local arrays: m[16] at +0, pos[4] at +64, v50[4] at +80, screen x and y at +96 and +100.
    with_stack(c, 104, |c, s| {
        let (m, pos, v50, xy) = (s, s + 64, s + 80, s + 96);
        ms_get_chr_pos(c, id, pos);
        let ground = call::<f32>(c, F_MsGetChrGround, &[id.into()]);
        let limit = c.float(bc + btl_chr::LIMIT_BAR_POS);
        c.set_float(pos + 4, fsub(ground, limit));
        let screen = call::<u32>(c, F_MsGetScreenMatrix, &[]);
        let camera = call::<u32>(c, F_MsGetCameraMatrix, &[]);
        call::<()>(c, F_MsMulMatrix, &[m.into(), screen.into(), camera.into()]);
        let w = call::<f32>(c, F_MsRotTransPers, &[v50.into(), m.into(), pos.into(), 1i32.into()]);
        let v0 = c.int(v50);
        let v1 = c.int(v50 + 4);
        call::<()>(c, F_MsGsPosToScreenPos, &[v0.into(), v1.into(), xy.into(), (xy + 4).into()]);
        let mut x = c.int(xy);
        let y = c.int(xy + 4);
        if fle(w, 0.0) {
            x = -0x200;
        }
        c.set_int(bc + btl_chr::GROUND_POSITION, x);
        c.set_int(bc + btl_chr::GROUND_POSITION + 4, y);
        if x < 0 || x > 0x200 || y < 0 || y > 0x1a0 {
            0
        } else {
            1
        }
    })
}

pub fn ms_set_chr_dir_target(c: &mut Ctx, id: i32, a: i32, b: i32, target: i32, d: i32, e: i32) -> i32 {
    let mut e = e;
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.u8(bc + btl_chr::DIRECTION_FIX_FLAG) == 0 {
            c.set_u8(bc + btl_chr::DIRECTION_MODE, a as u8);
            if d.wrapping_add(e).wrapping_add(d) <= 0 {
                e = 1;
            }
            c.set_u8(bc + btl_chr::DIRECTION_HOLD_FRAMES, e as u8);
            c.set_u8(bc + btl_chr::FEC, b as u8);
            c.set_u8(bc + btl_chr::DIRECTION_CACHED, 0);
            c.set_u8(bc + btl_chr::DIRECTION_FRAMES_LEFT, d.wrapping_add(e).wrapping_add(d) as u8);
            c.set_u8(bc + btl_chr::DIRECTION_RAMP_FRAMES, d as u8);
            c.set_u8(bc + btl_chr::DIRECTION_TARGET_ID, target as u8);
            // Local variables: dir at +0, zero_pos[4] at +16.
            return with_stack(c, 32, |c, s| {
                let (dir, zero_pos) = (s, s + 16);
                ms_get_chr_dir(c, id, dir);
                let raw = c.float(dir);
                let near = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), raw.into()]);
                c.set_float(bc + btl_chr::F150, near);
                if b == 0 {
                    c.set_word(zero_pos, 0);
                    c.set_word(zero_pos + 4, 0);
                    c.set_word(zero_pos + 8, 0);
                    c.set_word(zero_pos + 12, 0);
                    let target_dir = call::<f32>(
                        c,
                        F_MsGetDirMode,
                        &[id.into(), bc.into(), zero_pos.into(), 0i32.into(), 0u32.into(), 0u32.into()],
                    );
                    let between = call::<f32>(c, F_MsNearRag, &[near.into(), target_dir.into()]);
                    c.set_float(bc + btl_chr::F150 + 4, fsub(between, near));
                }
                -1
            });
        }
    }
    0
}

pub fn ms_set_chr_dir_leave(c: &mut Ctx, id: u8) {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.u8(bc + btl_chr::DIRECTION_FRAMES_LEFT) != 0 {
            c.set_u8(bc + btl_chr::DIRECTION_MODE, 12);
        }
    }
}

game! {
    F_MsGetChrHeight => ms_get_chr_height(i32) -> f32;
    F_MsGetChrWidth => ms_get_chr_width(i32) -> f32;
    F_MsGetChrCamWidth => ms_get_chr_cam_width(i32) -> f32;
    F_MsGetChrCamHeight => ms_get_chr_cam_height(i32) -> f32;
    F_MsGetChrStatDeath => ms_get_chr_stat_death(i32) -> i32;
    F_MsGetChrStatPoison => ms_get_chr_stat_poison(i32) -> i32;
    F_MsGetChrStatStone => ms_get_chr_stat_stone(i32) -> i8;
    F_MsGetChrStatZombie => ms_get_chr_stat_zombie(i32) -> i32;
    F_MsGetChrStatWeak => ms_get_chr_stat_weak(i32) -> i32;
    F_MsGetTransChrPos => ms_get_trans_chr_pos(u32, u32);
    F_MsGetChrPosFromBtlChr => ms_get_chr_pos_from_btl_chr(u32, u32);
    F_MsGetChrPos => ms_get_chr_pos(i32, u32) -> i32;
    F_MsGetChrTopPos => ms_get_chr_top_pos(i32, u32) -> i32;
    F_MsGetChrCenterPos => ms_get_chr_center_pos(i32, u32) -> i32;
    F_MsGetChrBottomPos => ms_get_chr_bottom_pos(i32, u32) -> i32;
    F_MsGetChrOrgCenterPos => ms_get_chr_org_center_pos(i32, u32) -> i32;
    F_MsGetChrTargetDir => ms_get_chr_target_dir(i32, f32) -> f32;
    F_MsGetChrScale => ms_get_chr_scale(i32, u32) -> i32;
    F_MsSetChrPos => ms_set_chr_pos(i32, u32) -> i32;
    F_MsSetChrPos2D => ms_set_chr_pos2d(u8, u32) -> i32;
    F_MsSetChrPosReset => ms_set_chr_pos_reset(i32, u32) -> i32;
    F_MsSetBindToElem => ms_set_bind_to_elem(i32, i32, i32);
    F_MsSetChrGravity => ms_set_chr_gravity(i32, i32) -> i32;
    F_MsGetChrDir => ms_get_chr_dir(i32, u32) -> i32;
    F_MsGetChrBtlDir => ms_get_chr_btl_dir(i32) -> f32;
    F_MsSetChrRot => ms_set_chr_rot(i32, f32) -> i32;
    F_MsSetChrDirF => ms_set_chr_dir_f(i32, f32) -> i32;
    F_MsGetChrMotionLevel => ms_get_chr_motion_level(i32) -> i32;
    F_MsSetChrMotionLevel => ms_set_chr_motion_level(i32, i32) -> i32;
    F_MsGetChrLimitBarFlag => ms_get_chr_limit_bar_flag(i32) -> i32;
    F_MsSetChrDirTarget => ms_set_chr_dir_target(i32, i32, i32, i32, i32, i32) -> i32;
    F_MsSetChrDirLeave => ms_set_chr_dir_leave(u8);
}
