//! Sound-effect 3D nodes: a linked list of up to 16 positioned SEP sounds, registered, moved and faded each frame.
use crate::prelude::*;

mod node {
    pub const USED: u32 = 0x0;
    pub const POS_MODE: u32 = 0x1;
    pub const CHR_ID: u32 = 0x2;
    pub const DELAY: u32 = 0x3;
    pub const FADE_FRAMES: u32 = 0x4;
    pub const FADE_LEFT: u32 = 0x6;
    pub const KEY: u32 = 0x8;
    pub const NEXT: u32 = 0xc;
    pub const POS: u32 = 0x10;
    pub const SIZE: u32 = 0x20;
}

fn copy_vec(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..4 {
        let w = c.word(src + k * 4);
        c.set_word(dst + k * 4, w);
    }
}

pub fn ms_sep3d_init(c: &mut Ctx) {
    c.set_word(g_Sep3dList, 0);
    call::<()>(c, F_MsStructClear, &[g_MsSEP3DNodeTable.into(), 0x200i32.into()]);
}

pub fn ms_sep3d_pos(c: &mut Ctx, mode: i32, a: i32, pos: u32) {
    let kind = mode & !0x100;
    match kind {
        1 => {
            call::<i32>(c, F_MsGetChrPos, &[a.into(), pos.into()]);
        }
        2 => {
            call::<i32>(c, F_MsGetChrTopPos, &[a.into(), pos.into()]);
        }
        3 => {
            call::<i32>(c, F_MsGetChrCenterPos, &[a.into(), pos.into()]);
        }
        4 => {
            call::<i32>(c, F_MsGetChrBottomPos, &[a.into(), pos.into()]);
        }
        _ => {}
    }
}

pub fn ms_sep3d_find(c: &mut Ctx, key: i32) -> u32 {
    let mut r: u32 = 0;
    let mut n = c.word(g_Sep3dList);
    while n != 0 {
        if c.int(n + node::KEY) == key {
            r = n;
            break;
        }
        n = c.word(n + node::NEXT);
    }
    r
}

pub fn ms_sep3d_regist(c: &mut Ctx, mode: i32, id: i32, key: i32, flag: i32, pos: u32) -> i32 {
    if c.i8(g_BtlSep3dOff) != 0 {
        return 0;
    }
    let mut found: u32 = 0;
    let mut prev: u32 = g_Sep3dList;
    let mut n = c.word(g_Sep3dList);
    while n != 0 {
        if c.int(n + node::KEY) == key && found == 0 {
            found = n;
        }
        prev = n + node::NEXT;
        n = c.word(n + node::NEXT);
    }
    if found == 0 {
        for i in 0..16u32 {
            let entry = g_MsSEP3DNodeTable + i * node::SIZE;
            if c.u8(entry + node::USED) == 0 {
                found = entry;
                c.set_word(prev, found);
                c.set_word(found + node::NEXT, 0);
                break;
            }
        }
    } else if flag != 0 {
        return 1;
    }
    if found != 0 {
        let mut vol: i32 = 0x7F;
        let mut pan: i32 = 0x3F;
        if id != 0xFF {
            c.set_u8(found + node::USED, 1);
            c.set_u8(found + node::CHR_ID, id as u8);
            c.set_u8(found + node::DELAY, 1);
            c.set_int(found + node::KEY, key);
            c.set_u16(found + node::FADE_FRAMES, 0);
            c.set_u16(found + node::FADE_LEFT, 0);
            if mode == 0 && pos != 0 {
                copy_vec(c, found + node::POS, pos);
            } else {
                ms_sep3d_pos(c, mode, id, found + node::POS);
            }
            if (mode & 0x100) != 0 {
                c.set_u8(found + node::POS_MODE, mode as u8);
            } else {
                c.set_u8(found + node::POS_MODE, 0);
            }
            let p = found + node::POS;
            pan = with_stack(c, 4, |c, out| {
                c.set_int(out, vol);
                let r = call::<i32>(c, F_op_3d_vol_pan_get, &[p.into(), 0x100i32.into(), out.into()]);
                vol = c.int(out);
                r
            });
        }
        call::<()>(c, F_SndSepPlay, &[key.into(), pan.into(), vol.into()]);
        return 0;
    }
    1
}

pub fn ms_sep3d_process(c: &mut Ctx) -> i32 {
    let mut node = c.word(g_Sep3dList);
    let mut prev = g_Sep3dList;
    let mut n: i32 = 0;
    while node != 0 {
        if c.u8(node + node::DELAY) != 0 {
            let d = c.u8(node + node::DELAY).wrapping_sub(1);
            c.set_u8(node + node::DELAY, d);
            prev = node + node::NEXT;
        } else {
            let h = c.int(node + node::KEY);
            if call::<i32>(c, F_SndIsSepPlay, &[h.into()]) == 0 {
                c.set_u8(node + node::USED, 0);
                let next = c.word(node + node::NEXT);
                c.set_word(prev, next);
            } else {
                let d = c.i16(node + node::FADE_FRAMES) as i32;
                let mut scale: i32 = 0x100;
                if d != 0 {
                    let left = (c.i16(node + node::FADE_LEFT) as i32).wrapping_sub(1) as i16;
                    c.set_u16(node + node::FADE_LEFT, left as u16);
                    if left > 0 {
                        scale = ((left as i32) << 8).wrapping_div(d);
                    } else {
                        scale = 0;
                        call::<()>(c, F_SndSepStop, &[h.into()]);
                    }
                }
                let pos_mode = c.u8(node + node::POS_MODE) as i32;
                let chr_id = c.u8(node + node::CHR_ID) as i32;
                let p = node + node::POS;
                ms_sep3d_pos(c, pos_mode, chr_id, p);
                prev = node + node::NEXT;
                let (r, out) = with_stack(c, 4, |c, out| {
                    let r = call::<i32>(c, F_op_3d_vol_pan_get, &[p.into(), scale.into(), out.into()]);
                    (r, c.int(out))
                });
                call::<()>(c, F_SndSepVolumeDirect, &[h.into(), out.into()]);
                call::<()>(c, F_SndSepPanDirect, &[h.into(), r.into()]);
            }
        }
        node = c.word(node + node::NEXT);
        n += 1;
    }
    n
}

pub fn ms_sep3d_fade_out(c: &mut Ctx, a: u32, val: i32) -> i32 {
    let mut r = 0;
    let m = ms_sep3d_find(c, a as i32);
    if m != 0 && c.u16(m + node::FADE_FRAMES) == 0 {
        c.set_u16(m + node::FADE_FRAMES, val as u16);
        r = 1;
        c.set_u16(m + node::FADE_LEFT, val as u16);
    }
    r
}

pub fn ms_sep3d_fade_out_all(c: &mut Ctx, v: i32) -> i32 {
    let mut cnt = 0;
    let mut n = c.word(g_Sep3dList);
    while n != 0 {
        if c.u16(n + node::FADE_FRAMES) == 0 {
            c.set_u16(n + node::FADE_FRAMES, v as u16);
            c.set_u16(n + node::FADE_LEFT, v as u16);
            cnt += 1;
        }
        n = c.word(n + node::NEXT);
    }
    cnt
}

game! {
    F_MsSEP3Dinit => ms_sep3d_init();
    F_MsSEP3DPos => ms_sep3d_pos(i32, i32, u32);
    F_MsSEP3DFind => ms_sep3d_find(i32) -> u32;
    F_MsSEP3Dregist => ms_sep3d_regist(i32, i32, i32, i32, u32) -> i32;
    F_MsSEP3Dprocess => ms_sep3d_process() -> i32;
    F_MsSEP3DfadeOut => ms_sep3d_fade_out(u32, i32) -> i32;
    F_MsSEP3DfadeOutAll => ms_sep3d_fade_out_all(i32) -> i32;
}
