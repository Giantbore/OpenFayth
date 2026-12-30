//! Animation system of the field renderer: key-frame interpolation of the object transforms, the animation slots
//! (attach, detach, group animations), and the clearing of the animation and texture-swap tables.
use crate::prelude::*;

mod render {
    pub const ANIM: u32 = 0x9f1fc;
    pub const W687B8: u32 = 0x687b8;
    pub const ENT: u32 = 0x687c0;
    pub const WA0108: u32 = 0xa0108;
    pub const GRP: u32 = 0xa010c;
    pub const WBCB20: u32 = 0xbcb20;
    pub const WBCB24: u32 = 0xbcb24;
}

mod anim_info {
    pub const ACTIVE_COUNT: u32 = 0x4;
    pub const ENTRIES: u32 = 0x8;
    pub const COUNT: u32 = 0xa08;
    pub const HEADERS: u32 = 0xa0c;
    pub const KEYS: u32 = 0xb0c;
    pub const KEY_COUNTS: u32 = 0xc0c;
    pub const D0C: u32 = 0xd0c;
    pub const E0C: u32 = 0xe0c;
}

mod anim_ent {
    pub const FLAGS: u32 = 0x0;
    pub const LOOP: u32 = 0x2;
    pub const TYPE: u32 = 0x4;
    pub const TARGET_ID: u32 = 0x6;
    pub const ANIM_INDEX: u32 = 0x8;
    pub const KEY_INDEX: u32 = 0xa;
    pub const W0C: u32 = 0xc;
    pub const W10: u32 = 0x10;
    pub const KEY_START: u32 = 0x14;
    pub const SAMPLE_TIME: u32 = 0x18;
    pub const INTERP_KEY: u32 = 0x24;
    pub const SIZE: u32 = 0x28;
}

mod dobj {
    pub const M10: u32 = 0x10;
    pub const V50: u32 = 0x50;
    pub const V60: u32 = 0x60;
    pub const H86: u32 = 0x86;
    pub const ANIM_COUNT: u32 = 0x8c;
    pub const ANIMS: u32 = 0x90;
    pub const F98: u32 = 0x98;
    pub const SIZE: u32 = 0xc0;
}

mod header {
    pub const H8: u32 = 0x8;
}

mod interp_key {
    pub const H00: u32 = 0x0;
    pub const H02: u32 = 0x2;
    pub const W04: u32 = 0x4;
    pub const F10: u32 = 0x10;
    pub const F20: u32 = 0x20;
    pub const F30: u32 = 0x30;
    pub const F40: u32 = 0x40;
    pub const STEP: u32 = 0x80;
}

mod key {
    pub const W04: u32 = 0x4;
    pub const ROT: u32 = 0x8;
    pub const POS: u32 = 0x14;
    pub const SIZE: u32 = 0x20;
}

mod tex_swap_group {
    pub const FLAGS: u32 = 0x0;
    pub const FRAME: u32 = 0x4;
    pub const ANIM_COUNT: u32 = 0x8;
    pub const ANIMS: u32 = 0xc;
    pub const FRAMES: u32 = 0x20;
    pub const SIZE: u32 = 0x720;
}

mod tex_swap_frame {
    pub const PACKET: u32 = 0x8;
    pub const SIZE: u32 = 0x28;
}

mod s2clr_big {
    pub const COUNT: u32 = 0xa0108;
    pub const ENT: u32 = 0xa010c;
}

mod s2clr_ent {
    pub const IN: u32 = 0x20;
    pub const IN_SIZE: u32 = 0x1c;
    pub const SIZE: u32 = 0x720;
}

fn entry(s: u32, i: u32) -> u32 {
    s + render::ANIM + anim_info::ENTRIES + i.wrapping_mul(anim_ent::SIZE)
}

fn header_at(c: &Ctx, s: u32, idx: u32) -> u32 {
    c.word(s + render::ANIM + anim_info::HEADERS + idx.wrapping_mul(4))
}

fn key_at(c: &Ctx, s: u32, idx: u32) -> u32 {
    c.word(s + render::ANIM + anim_info::KEYS + idx.wrapping_mul(4))
}

fn key_count_at(c: &Ctx, s: u32, idx: u32) -> u32 {
    c.word(s + render::ANIM + anim_info::KEY_COUNTS + idx.wrapping_mul(4))
}

fn dobj(s: u32, id: u32) -> u32 {
    s + render::ENT + id.wrapping_mul(dobj::SIZE)
}

fn group(s: u32, id: u32) -> u32 {
    s + render::GRP + id.wrapping_mul(tex_swap_group::SIZE)
}

fn active_count(s: u32) -> u32 {
    s + render::ANIM + anim_info::ACTIVE_COUNT
}

fn current_time(c: &mut Ctx) -> u32 {
    if c.int(g_YiUseVCount) == 0 {
        call::<u32>(c, F_yiGetFCount, &[])
    } else {
        call::<u32>(c, F_yiGetVCount, &[])
    }
}

fn is_paused(c: &mut Ctx) -> bool {
    call::<i32>(c, F_Sg_GetPause, &[]) != 0
}

fn copy_blk(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..8u32 {
        let v = c.long(src + k * 8);
        c.set_long(dst + k * 8, v);
    }
}

pub fn yi_hermite_vec4(c: &mut Ctx, t: f32, p0: u32, p1: u32, m0: u32, m1: u32, out: u32) {
    let t2 = fmul(t, t);
    let h00 = fmul(fmul(fsub(t, 1.0), fsub(t, 1.0)), fadd(fmul(2.0, t), 1.0));
    let h01 = fmul(t2, fsub(3.0, fmul(2.0, t)));
    let h10 = fmul(fmul(fsub(1.0, t), fsub(1.0, t)), t);
    let h11 = fmul(fsub(t, 1.0), t2);
    for i in 0..4u32 {
        let a = fmul(c.float(p0 + i * 4), h00);
        let b = fmul(c.float(p1 + i * 4), h01);
        let d = fmul(c.float(m0 + i * 4), h10);
        let e = fmul(c.float(m1 + i * 4), h11);
        let v = fadd(fadd(fadd(a, b), d), e);
        c.set_float(out + i * 4, v);
    }
}

pub fn yi_hermite_vec2(c: &mut Ctx, t: f32, p0: u32, p1: u32, m0: u32, m1: u32, out: u32) {
    let t2 = fmul(t, t);
    let h00 = fmul(fmul(fsub(t, 1.0), fsub(t, 1.0)), fadd(fmul(2.0, t), 1.0));
    let h01 = fmul(t2, fsub(3.0, fmul(2.0, t)));
    let h10 = fmul(fmul(fsub(1.0, t), fsub(1.0, t)), t);
    let h11 = fmul(fsub(t, 1.0), t2);
    for i in 0..2u32 {
        let a = fmul(c.float(p0 + i * 4), h00);
        let b = fmul(c.float(p1 + i * 4), h01);
        let d = fmul(c.float(m0 + i * 4), h10);
        let e = fmul(c.float(m1 + i * 4), h11);
        let v = fadd(fadd(fadd(a, b), d), e);
        c.set_float(out + i * 4, v);
    }
}

pub fn yi_lerp_float(_c: &mut Ctx, t: f32, a: f32, b: f32) -> f32 {
    fadd(fmul(fsub(b, a), t), a)
}

pub fn yi_lerp_vec4(c: &mut Ctx, t: f32, a: u32, b: u32, out: u32) {
    for i in 0..4u32 {
        let av = c.float(a + i * 4);
        let v = fadd(fmul(fsub(c.float(b + i * 4), av), t), av);
        c.set_float(out + i * 4, v);
    }
}

pub fn yi_lerp_vec2(c: &mut Ctx, a: u32, b: u32, out: u32, t: f32) {
    for i in 0..2u32 {
        let av = c.float(a + i * 4);
        let v = fadd(fmul(fsub(c.float(b + i * 4), av), t), av);
        c.set_float(out + i * 4, v);
    }
}

pub fn yi_key_frame_wrap_angles(c: &mut Ctx, v: u32) {
    let period: f64 = 6.283185307179586;
    let pi: f64 = 3.141592653589793;
    for i in 0..4u32 {
        let p = v + i * 4;
        if c.float(p) as f64 > pi {
            let count = ((c.float(p) as f64 / period) as i32).wrapping_add(1);
            let current = c.float(p) as f64;
            c.set_float(p, (current - (count as f32) as f64 * period) as f32);
        }
        if (c.float(p) as f64) < -pi {
            let count = ((c.float(p) as f64 / period) as i32).wrapping_add(1);
            let current = c.float(p) as f64;
            c.set_float(p, (current + (count as f32) as f64 * period) as f32);
        }
    }
}

pub fn yi_anim_ent_clear(c: &mut Ctx, o: u32) {
    c.set_u16(o + anim_ent::FLAGS, 0);
    c.set_u16(o + anim_ent::LOOP, 0);
    c.set_u16(o + anim_ent::TYPE, 0);
    c.set_word(o + anim_ent::KEY_START, 0);
    c.set_word(o + anim_ent::SAMPLE_TIME, 0);
    c.set_u16(o + anim_ent::TARGET_ID, 0);
    c.set_u16(o + anim_ent::ANIM_INDEX, 0);
    c.set_u16(o + anim_ent::KEY_INDEX, 0);
    c.set_word(o + anim_ent::INTERP_KEY, 0);
}

pub fn yi_anim_info_init(c: &mut Ctx, info: u32) {
    let flag = call::<i32>(c, F_Sg_GetKeepFps, &[]);
    c.set_int(g_YiUseVCount, flag);
    c.set_word(info + anim_info::ACTIVE_COUNT, 0);
    for i in 0..64u32 {
        yi_anim_ent_clear(c, info + anim_info::ENTRIES + i * anim_ent::SIZE);
    }
    c.set_word(info + anim_info::COUNT, 0);
    for j in 0..64u32 {
        let o = j * 4;
        c.set_word(info + anim_info::D0C + o, 0);
        c.set_word(info + anim_info::HEADERS + o, 0);
        c.set_word(info + anim_info::KEYS + o, 0);
        c.set_word(info + anim_info::KEY_COUNTS + o, 0);
        c.set_word(info + anim_info::E0C + o, 0);
    }
}

pub fn yi_tex_swap_init(c: &mut Ctx, p: u32) {
    c.set_int(p + s2clr_big::COUNT, 0);
    for i in 0..64u32 {
        let base = p + s2clr_big::ENT + i * s2clr_ent::SIZE;
        for k in 0..8u32 {
            c.set_int(base + k * 4, 0);
        }
        for j in 0..64u32 {
            let inb = base + s2clr_ent::IN + j * s2clr_ent::IN_SIZE;
            for k in 0..4u32 {
                c.set_int(inb + k * 4, 0);
            }
        }
    }
}

pub fn yi_anim_attach_default(c: &mut Ctx, s: u32) {
    let mut i: u32 = 0;
    while i < c.word(s + render::W687B8) {
        let mut j: u32 = 0;
        while j < c.word(dobj(s, i) + dobj::ANIM_COUNT) {
            let anim = c.u16(dobj(s, i) + dobj::ANIMS + j * 2) as i32;
            yi_key_frame_attach_d_obj(c, s, i as i32, anim, 0);
            j += 1;
        }
        i += 1;
    }
    let mut i: u32 = 0;
    while i < c.word(s + render::WA0108) {
        let mut j: u32 = 0;
        while j < c.word(group(s, i) + tex_swap_group::ANIM_COUNT) {
            let anim = c.word(group(s, i) + tex_swap_group::ANIMS + j * 4) as i32;
            yi_anim_start_group_anim(c, s, i as i32, anim, 0);
            j += 1;
        }
        i += 1;
    }
}

fn rot_axis(c: &mut Ctx, m: u32, rot: u32, axis: u32) {
    let angle = c.float(rot + axis * 4);
    match axis {
        0 => call::<()>(c, F_sceVu0RotMatrixX, &[m.into(), m.into(), angle.into()]),
        1 => call::<()>(c, F_sceVu0RotMatrixY, &[m.into(), m.into(), angle.into()]),
        _ => call::<()>(c, F_sceVu0RotMatrixZ, &[m.into(), m.into(), angle.into()]),
    }
}

pub fn yi_rot_matrix_seq(c: &mut Ctx, m: u32, rot: u32, order: u32) {
    if order == 0 || order == 3 {
        rot_axis(c, m, rot, 0);
    } else if order == 4 || order == 1 {
        rot_axis(c, m, rot, 1);
    } else if order == 2 || order == 5 {
        rot_axis(c, m, rot, 2);
    }
    if order == 1 || order == 2 {
        rot_axis(c, m, rot, 0);
    } else if order == 0 || order == 5 {
        rot_axis(c, m, rot, 1);
    } else if order == 3 || order == 4 {
        rot_axis(c, m, rot, 2);
    }
    if order == 4 || order == 5 {
        rot_axis(c, m, rot, 0);
    } else if order == 2 || order == 3 {
        rot_axis(c, m, rot, 1);
    } else if order == 0 || order == 1 {
        rot_axis(c, m, rot, 2);
    }
}

pub fn yi_anim_sys_clear_entries(c: &mut Ctx, t: u32) {
    c.set_word(active_count(t), 0);
    for i in (0..64u32).rev() {
        c.set_u16(entry(t, i) + anim_ent::FLAGS, 0);
    }
}

pub fn yi_key_frame_attach_d_obj(c: &mut Ctx, s: u32, id: i32, anim_idx: i32, loop_: i32) -> i32 {
    let t = current_time(c);
    let ai = anim_idx as u32;
    let mut key: i32 = 0;
    if header_at(c, s, ai) == 0 {
        if key_at(c, s, ai) != 0 {
            key = 1;
        } else {
            // BREAK() trap in the original: nothing is done
            return 0;
        }
    }
    if (id as u32) >= c.word(s + render::W687B8) {
        return 0;
    }
    let mut i: u32 = 0;
    while i < 0x40 {
        let e = entry(s, i);
        if c.u16(e + anim_ent::FLAGS) & 1 == 0 {
            if key != 0 {
                yi_anim_detach(c, s, id, 5);
                c.set_u16(e + anim_ent::FLAGS, 1);
                c.set_u16(e + anim_ent::LOOP, loop_ as u16);
                c.set_u16(e + anim_ent::TYPE, 5);
                c.set_word(e + anim_ent::KEY_START, t);
                c.set_word(e + anim_ent::SAMPLE_TIME, t);
                c.set_word(active_count(s), c.word(active_count(s)).wrapping_add(1));
                c.set_u16(e + anim_ent::TARGET_ID, id as u16);
                c.set_u16(e + anim_ent::ANIM_INDEX, anim_idx as u16);
                c.set_u16(e + anim_ent::KEY_INDEX, 0);
                c.set_word(e + anim_ent::INTERP_KEY, 0);
            } else {
                let h8 = c.word(header_at(c, s, ai) + header::H8);
                yi_anim_detach(c, s, id, h8 as i32);
                let h8 = c.word(header_at(c, s, ai) + header::H8);
                c.set_u16(e + anim_ent::FLAGS, 1);
                c.set_u16(e + anim_ent::LOOP, loop_ as u16);
                c.set_u16(e + anim_ent::TYPE, h8 as u16);
                c.set_word(e + anim_ent::KEY_START, t);
                c.set_word(e + anim_ent::SAMPLE_TIME, t);
                c.set_word(e + anim_ent::INTERP_KEY, header_at(c, s, ai));
                c.set_word(active_count(s), c.word(active_count(s)).wrapping_add(1));
                c.set_u16(e + anim_ent::TARGET_ID, id as u16);
                c.set_u16(e + anim_ent::ANIM_INDEX, anim_idx as u16);
                c.set_u16(e + anim_ent::KEY_INDEX, 0);
            }
            break;
        }
        i += 1;
    }
    if i >= 0x40 {
        return 0;
    }
    0
}

pub fn yi_anim_start_group_anim(c: &mut Ctx, s: u32, grp_idx: i32, anim_idx: i32, loop_: i32) -> i32 {
    let t = current_time(c);
    let ai = anim_idx as u32;
    if header_at(c, s, ai) == 0 {
        return 0;
    }
    if (grp_idx as u32) >= c.word(s + render::WA0108) {
        return 0;
    }
    let mut i: u32 = 0;
    while i < 0x40 {
        let e = entry(s, i);
        if c.u16(e + anim_ent::FLAGS) & 1 == 0 {
            c.set_u16(e + anim_ent::FLAGS, 1);
            c.set_u16(e + anim_ent::LOOP, loop_ as u16);
            let h8 = c.word(header_at(c, s, ai) + header::H8);
            c.set_u16(e + anim_ent::TYPE, h8 as u16);
            c.set_word(e + anim_ent::KEY_START, t);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            c.set_word(e + anim_ent::INTERP_KEY, header_at(c, s, ai));
            c.set_word(active_count(s), c.word(active_count(s)).wrapping_add(1));
            c.set_u16(e + anim_ent::TARGET_ID, grp_idx as u16);
            c.set_u16(e + anim_ent::ANIM_INDEX, anim_idx as u16);
            c.set_u16(e + anim_ent::KEY_INDEX, 0);
            break;
        }
        i += 1;
    }
    if i >= 0x40 {
        return 0;
    }
    0
}

pub fn yi_key_frame_attach_chr_d_obj(c: &mut Ctx, s: u32, id: i32, a: i32, b: i32) -> i32 {
    if (id as u32) >= c.word(s + render::W687B8) {
        return 0;
    }
    for i in 0..0x40u32 {
        let e = entry(s, i);
        if c.u16(e + anim_ent::FLAGS) & 1 != 0 && c.u16(e + anim_ent::TARGET_ID) as i32 == id {
            return 0;
        }
    }
    let t = current_time(c);
    let mut i: u32 = 0;
    while i < 0x40 {
        let e = entry(s, i);
        if c.u16(e + anim_ent::FLAGS) & 1 == 0 {
            c.set_u16(e + anim_ent::FLAGS, 5);
            c.set_word(e + anim_ent::W0C, a as u32);
            c.set_u16(e + anim_ent::LOOP, 0);
            c.set_u16(e + anim_ent::TARGET_ID, id as u16);
            c.set_word(e + anim_ent::W10, b as u32);
            c.set_u16(e + anim_ent::ANIM_INDEX, 0);
            c.set_u16(e + anim_ent::TYPE, 4);
            c.set_word(e + anim_ent::KEY_START, t);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            c.set_u16(e + anim_ent::KEY_INDEX, 0);
            c.set_word(e + anim_ent::INTERP_KEY, 0);
            c.set_word(active_count(s), c.word(active_count(s)).wrapping_add(1));
            break;
        }
        i += 1;
    }
    if i >= 0x40 {
        return 0;
    }
    0
}

pub fn yi_anim_detach_all(c: &mut Ctx, p: u32, id: i32, _unused: i32) {
    // the time of a removed entry is never set in the original: 0
    let u: u32 = 0;
    let mut seen: u32 = 0;
    for i in 0..0x40u32 {
        let e = entry(p, i);
        if c.u16(e + anim_ent::FLAGS) & 1 != 0 {
            if c.u16(e + anim_ent::TARGET_ID) as i32 == id {
                c.set_word(e + anim_ent::KEY_START, u);
                c.set_word(e + anim_ent::SAMPLE_TIME, u);
                c.set_u16(e + anim_ent::FLAGS, 0);
                c.set_word(active_count(p), c.word(active_count(p)).wrapping_sub(1));
                c.set_u16(e + anim_ent::ANIM_INDEX, 0);
                c.set_u16(e + anim_ent::KEY_INDEX, 0);
                c.set_u16(e + anim_ent::TARGET_ID, 0);
            }
            seen = seen.wrapping_add(1);
            if !(seen < c.word(active_count(p))) {
                break;
            }
        }
    }
}

pub fn yi_anim_detach(c: &mut Ctx, p: u32, id: i32, id2: i32) {
    // the time of a removed entry is never set in the original: 0
    let u: u32 = 0;
    let mut seen: u32 = 0;
    for i in 0..0x40u32 {
        let e = entry(p, i);
        if c.u16(e + anim_ent::FLAGS) & 1 != 0 {
            if c.u16(e + anim_ent::TARGET_ID) as i32 == id && c.u16(e + anim_ent::TYPE) as i32 == id2 {
                c.set_word(e + anim_ent::KEY_START, u);
                c.set_word(e + anim_ent::SAMPLE_TIME, u);
                c.set_u16(e + anim_ent::FLAGS, 0);
                c.set_word(active_count(p), c.word(active_count(p)).wrapping_sub(1));
                c.set_u16(e + anim_ent::ANIM_INDEX, 0);
                c.set_u16(e + anim_ent::KEY_INDEX, 0);
                c.set_u16(e + anim_ent::TARGET_ID, 0);
            }
            seen = seen.wrapping_add(1);
            if !(seen < c.word(active_count(p))) {
                break;
            }
        }
    }
}

/// Time advance of a linked (chained) entry: walks its interpolation keys.
pub fn yi_key_frame_advance_linked(c: &mut Ctx, s: u32, e: u32, t: u32) {
    if is_paused(c) {
        let d = t.wrapping_sub(c.word(e + anim_ent::SAMPLE_TIME));
        c.set_word(e + anim_ent::SAMPLE_TIME, t);
        let ks = c.word(e + anim_ent::KEY_START).wrapping_add(d);
        c.set_word(e + anim_ent::KEY_START, ks);
        return;
    }
    if t < c.word(e + anim_ent::KEY_START) {
        c.set_word(e + anim_ent::KEY_START, t);
    }
    c.set_word(e + anim_ent::SAMPLE_TIME, t);
    loop {
        let ik = c.word(e + anim_ent::INTERP_KEY);
        if t < c.word(ik + interp_key::W04).wrapping_add(c.word(e + anim_ent::KEY_START)) {
            break;
        }
        if c.u16(ik + interp_key::H00) & 1 != 0 {
            c.set_u16(e + anim_ent::FLAGS, 0);
            c.set_word(e + anim_ent::KEY_START, t);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            c.set_u16(e + anim_ent::ANIM_INDEX, 0);
            c.set_u16(e + anim_ent::KEY_INDEX, 0);
            c.set_u16(e + anim_ent::TARGET_ID, 0);
            c.set_word(e + anim_ent::INTERP_KEY, 0);
            break;
        }
        let ki = c.u16(e + anim_ent::KEY_INDEX).wrapping_add(1);
        c.set_u16(e + anim_ent::KEY_INDEX, ki);
        let ai = c.u16(e + anim_ent::ANIM_INDEX) as u32;
        if (ki as u32) < key_count_at(c, s, ai) {
            let ks = c.word(ik + interp_key::W04).wrapping_add(c.word(e + anim_ent::KEY_START));
            c.set_word(e + anim_ent::KEY_START, ks);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            let next = ik + interp_key::STEP;
            c.set_word(e + anim_ent::INTERP_KEY, next);
            if c.word(next + interp_key::W04) == 0 {
                break;
            }
        } else if c.u16(e + anim_ent::LOOP) != 0 {
            if t > c.word(ik + interp_key::W04).wrapping_add(c.word(e + anim_ent::KEY_START)) {
                c.set_word(e + anim_ent::KEY_START, t);
                c.set_word(e + anim_ent::SAMPLE_TIME, t);
                c.set_u16(e + anim_ent::FLAGS, 0);
                c.set_word(active_count(s), c.word(active_count(s)).wrapping_sub(1));
                c.set_u16(e + anim_ent::ANIM_INDEX, 0);
                c.set_u16(e + anim_ent::KEY_INDEX, 0);
                c.set_u16(e + anim_ent::TARGET_ID, 0);
                c.set_word(e + anim_ent::INTERP_KEY, 0);
            }
            break;
        } else {
            let ks = c.word(ik + interp_key::W04).wrapping_add(c.word(e + anim_ent::KEY_START));
            c.set_word(e + anim_ent::KEY_START, ks);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            let h = header_at(c, s, ai);
            c.set_word(e + anim_ent::INTERP_KEY, h);
            c.set_u16(e + anim_ent::KEY_INDEX, 0);
            if c.word(h + interp_key::W04) == 0 {
                break;
            }
        }
    }
}

/// Time advance of a keyed entry: walks its key frames.
pub fn yi_key_frame_main(c: &mut Ctx, s: u32, e: u32, t: u32) {
    if is_paused(c) {
        let d = t.wrapping_sub(c.word(e + anim_ent::SAMPLE_TIME));
        c.set_word(e + anim_ent::SAMPLE_TIME, t);
        let ks = c.word(e + anim_ent::KEY_START).wrapping_add(d);
        c.set_word(e + anim_ent::KEY_START, ks);
        return;
    }
    if t < c.word(e + anim_ent::KEY_START) {
        c.set_word(e + anim_ent::KEY_START, t);
    }
    let ai = c.u16(e + anim_ent::ANIM_INDEX) as u32;
    c.set_word(e + anim_ent::SAMPLE_TIME, t);
    let k = key_at(c, s, ai) + (c.u16(e + anim_ent::KEY_INDEX) as u32).wrapping_mul(key::SIZE);
    loop {
        let step = c.word(k + key::W04).wrapping_shl(1);
        if t < step.wrapping_add(c.word(e + anim_ent::KEY_START)) {
            break;
        }
        let ki = c.u16(e + anim_ent::KEY_INDEX).wrapping_add(1);
        c.set_u16(e + anim_ent::KEY_INDEX, ki);
        if (ki as u32) < key_count_at(c, s, ai) {
            let ks = c.word(k + key::W04).wrapping_shl(1).wrapping_add(c.word(e + anim_ent::KEY_START));
            c.set_word(e + anim_ent::KEY_START, ks);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
        } else if c.u16(e + anim_ent::LOOP) != 0 {
            c.set_word(e + anim_ent::KEY_START, t);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            c.set_u16(e + anim_ent::FLAGS, 0);
            c.set_word(active_count(s), c.word(active_count(s)).wrapping_sub(1));
            c.set_u16(e + anim_ent::ANIM_INDEX, 0);
            c.set_u16(e + anim_ent::KEY_INDEX, 0);
            c.set_u16(e + anim_ent::TARGET_ID, 0);
            c.set_word(e + anim_ent::INTERP_KEY, 0);
            return;
        } else {
            let ks = c.word(k + key::W04).wrapping_shl(1).wrapping_add(c.word(e + anim_ent::KEY_START));
            c.set_word(e + anim_ent::KEY_START, ks);
            c.set_word(e + anim_ent::SAMPLE_TIME, t);
            c.set_u16(e + anim_ent::KEY_INDEX, 0);
        }
    }
}

pub fn yi_anim_update_all(c: &mut Ctx, s: u32) {
    let wbcb20 = c.word(s + render::WBCB20);
    c.set_word(s + render::WBCB24, wbcb20);
    with_stack(c, 384, |c, st| update_entries(c, s, st));
}

/// Evaluates every active entry; `st` is the local area: matrices and vectors of the update.
fn update_entries(c: &mut Ctx, s: u32, st: u32) {
    let m0 = st;
    let m40 = st + 64;
    let m80 = st + 128;
    let vc0 = st + 192;
    let md0 = st + 208;
    let v110 = st + 272;
    let m120 = st + 288;
    let v160 = st + 352;
    let v1b0 = st + 368;
    let t = current_time(c);
    let mut r: f32 = 0.0;
    for i in 0..0x40u32 {
        let e = entry(s, i);
        if c.u16(e + anim_ent::FLAGS) & 1 == 0 {
            continue;
        }
        let interp = c.word(e + anim_ent::INTERP_KEY);
        if interp != 0 {
            let elapsed = c.word(e + anim_ent::SAMPLE_TIME).wrapping_sub(c.word(e + anim_ent::KEY_START));
            r = fdiv(elapsed as f32, c.word(interp + interp_key::W04) as f32);
            if flt(1.0, r) {
                r = 1.0;
            }
        }
        match c.u16(e + anim_ent::TYPE) {
            4 => {
                let w0c = c.word(e + anim_ent::W0C);
                let w10 = c.word(e + anim_ent::W10);
                let tid = c.u16(e + anim_ent::TARGET_ID) as u32;
                call::<()>(c, F_Ch_ElemGetMatrix, &[w0c.into(), w10.into(), m0.into()]);
                call::<()>(c, F_sceVu0UnitMatrix, &[m40.into()]);
                let scale = call::<f32>(c, F_Ch_GetDataScale, &[w0c.into()]);
                let f = fmul(fdiv(1.0, scale), 100.0);
                c.set_float(m40 + 40, f);
                c.set_float(m40 + 20, f);
                c.set_float(m40, f);
                call::<()>(c, F_sceVu0MulMatrix, &[m0.into(), m0.into(), m40.into()]);
                copy_blk(c, dobj(s, tid) + dobj::M10, m0);
            }
            5 => {
                let tid = c.u16(e + anim_ent::TARGET_ID) as u32;
                if tid < c.word(s + render::W687B8) {
                    let ai = c.u16(e + anim_ent::ANIM_INDEX) as u32;
                    let ki = c.u16(e + anim_ent::KEY_INDEX) as u32;
                    let key = key_at(c, s, ai) + ki.wrapping_mul(key::SIZE);
                    call::<()>(c, F_sceVu0UnitMatrix, &[m80.into()]);
                    c.set_float(vc0 + 12, 1.0);
                    for j in 0..3u32 {
                        let v = c.float(key + key::ROT + j * 4);
                        c.set_float(vc0 + j * 4, v);
                    }
                    let h86 = c.u16(dobj(s, tid) + dobj::H86) as u32;
                    yi_rot_matrix_seq(c, m80, vc0, h86);
                    for j in 0..3u32 {
                        let v = fadd(c.float(key + key::POS + j * 4), c.float(dobj(s, tid) + dobj::V60 + j * 4));
                        c.set_float(vc0 + j * 4, v);
                    }
                    call::<()>(c, F_sceVu0TransMatrix, &[m80.into(), m80.into(), vc0.into()]);
                    copy_blk(c, dobj(s, tid) + dobj::M10, m80);
                    yi_key_frame_main(c, s, e, t);
                }
            }
            0 => {
                let tid = c.u16(e + anim_ent::TARGET_ID) as u32;
                if tid < c.word(s + render::W687B8) {
                    let ik = c.word(e + anim_ent::INTERP_KEY);
                    match c.u16(ik + interp_key::H02) {
                        0 => yi_lerp_vec4(c, r, ik + interp_key::F30, ik + interp_key::F40, v110),
                        1 => yi_hermite_vec4(c, r, ik + interp_key::F30, ik + interp_key::F40, ik + interp_key::F10, ik + interp_key::F20, v110),
                        2 => call::<()>(c, F_sceVu0CopyVector, &[v110.into(), (ik + interp_key::F40).into()]),
                        _ => {}
                    }
                    c.set_float(v110 + 12, 1.0);
                    call::<()>(c, F_sceVu0CopyVector, &[(dobj(s, tid) + dobj::V60).into(), v110.into()]);
                    call::<()>(c, F_sceVu0UnitMatrix, &[md0.into()]);
                    let h86 = c.u16(dobj(s, tid) + dobj::H86) as u32;
                    yi_rot_matrix_seq(c, md0, dobj(s, tid) + dobj::V50, h86);
                    call::<()>(c, F_sceVu0TransMatrix, &[md0.into(), md0.into(), (dobj(s, tid) + dobj::V60).into()]);
                    copy_blk(c, dobj(s, tid) + dobj::M10, md0);
                    yi_key_frame_advance_linked(c, s, e, t);
                }
            }
            1 => {
                let tid = c.u16(e + anim_ent::TARGET_ID) as u32;
                if tid < c.word(s + render::W687B8) {
                    let ik = c.word(e + anim_ent::INTERP_KEY);
                    match c.u16(ik + interp_key::H02) {
                        0 => yi_lerp_vec4(c, r, ik + interp_key::F30, ik + interp_key::F40, v160),
                        1 => yi_hermite_vec4(c, r, ik + interp_key::F30, ik + interp_key::F40, ik + interp_key::F10, ik + interp_key::F20, v160),
                        2 => call::<()>(c, F_sceVu0CopyVector, &[v160.into(), (ik + interp_key::F40).into()]),
                        _ => {}
                    }
                    c.set_float(v160 + 12, 1.0);
                    call::<()>(c, F_sceVu0CopyVector, &[(dobj(s, tid) + dobj::V50).into(), v160.into()]);
                    yi_key_frame_wrap_angles(c, dobj(s, tid) + dobj::V50);
                    call::<()>(c, F_sceVu0UnitMatrix, &[m120.into()]);
                    let h86 = c.u16(dobj(s, tid) + dobj::H86) as u32;
                    yi_rot_matrix_seq(c, m120, dobj(s, tid) + dobj::V50, h86);
                    call::<()>(c, F_sceVu0TransMatrix, &[m120.into(), m120.into(), (dobj(s, tid) + dobj::V60).into()]);
                    copy_blk(c, dobj(s, tid) + dobj::M10, m120);
                    yi_key_frame_advance_linked(c, s, e, t);
                }
            }
            2 => {
                let tid = c.u16(e + anim_ent::TARGET_ID) as u32;
                if tid < c.word(s + render::W687B8) {
                    let ik = c.word(e + anim_ent::INTERP_KEY);
                    match c.u16(ik + interp_key::H02) {
                        0 => yi_lerp_vec2(c, ik + interp_key::F30, ik + interp_key::F40, v1b0, r),
                        1 => yi_hermite_vec2(c, r, ik + interp_key::F30, ik + interp_key::F40, ik + interp_key::F10, ik + interp_key::F20, v1b0),
                        2 => call::<()>(c, F_sceVu0CopyVector, &[v1b0.into(), (ik + interp_key::F40).into()]),
                        _ => {}
                    }
                    let f0 = c.float(v1b0);
                    let f1 = c.float(v1b0 + 4);
                    c.set_float(dobj(s, tid) + dobj::F98, f0);
                    c.set_float(dobj(s, tid) + dobj::F98 + 4, f1);
                    yi_key_frame_advance_linked(c, s, e, t);
                }
            }
            3 => {
                let tid = c.u16(e + anim_ent::TARGET_ID) as u32;
                if tid < c.word(s + render::WA0108) {
                    let ik = c.word(e + anim_ent::INTERP_KEY);
                    let idx = ftoi(c.float(ik + interp_key::F40));
                    let g = group(s, tid);
                    let frame = g + tex_swap_group::FRAMES + (idx as u32).wrapping_mul(tex_swap_frame::SIZE);
                    if c.word(frame + tex_swap_frame::PACKET) != 0 {
                        let flags = c.word(g + tex_swap_group::FLAGS);
                        c.set_word(g + tex_swap_group::FLAGS, flags | 1);
                        c.set_word(g + tex_swap_group::FRAME, idx as u32);
                    }
                    yi_key_frame_advance_linked(c, s, e, t);
                }
            }
            _ => {
                // BREAK() trap in the original: nothing is done
            }
        }
    }
}

game! {
    F_yiHermiteVec4 => yi_hermite_vec4(f32, u32, u32, u32, u32, u32);
    F_yiHermiteVec2 => yi_hermite_vec2(f32, u32, u32, u32, u32, u32);
    F_yiLerpFloat => yi_lerp_float(f32, f32, f32) -> f32;
    F_yiLerpVec4 => yi_lerp_vec4(f32, u32, u32, u32);
    F_yiLerpVec2 => yi_lerp_vec2(u32, u32, u32, f32);
    F_yiKeyFrameWrapAngles => yi_key_frame_wrap_angles(u32);
    F_yiAnimEnt_Clear => yi_anim_ent_clear(u32);
    F_yiAnimInfo_init => yi_anim_info_init(u32);
    F_yiTexSwap_init => yi_tex_swap_init(u32);
    F_yiAnimAttachDefault => yi_anim_attach_default(u32);
    F_yiRotMatrixSeq => yi_rot_matrix_seq(u32, u32, u32);
    F_yiAnimSys_ClearEntries => yi_anim_sys_clear_entries(u32);
    F_yiKeyFrame_attachDObj => yi_key_frame_attach_d_obj(u32, i32, i32, i32) -> i32;
    F_yiAnim_StartGroupAnim => yi_anim_start_group_anim(u32, i32, i32, i32) -> i32;
    F_yiKeyFrame_attachChrDObj => yi_key_frame_attach_chr_d_obj(u32, i32, i32, i32) -> i32;
    F_yiAnimDetachAll => yi_anim_detach_all(u32, i32, i32);
    F_yiAnimDetach => yi_anim_detach(u32, i32, i32);
    F_yiKeyFrameAdvanceLinked => yi_key_frame_advance_linked(u32, u32, u32);
    F_yiKeyFrame_main => yi_key_frame_main(u32, u32, u32);
    F_yiAnim_UpdateAll => yi_anim_update_all(u32);
}
