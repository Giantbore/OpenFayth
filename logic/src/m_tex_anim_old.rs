//! Old texture animation (tu_107): per-slot channels that step through their keys, animate the image offset,
//! and copy the animated image into the frame buffer.
use crate::prelude::*;

mod slot {
    pub const HEADER: u32 = 0x0;
    pub const WORK: u32 = 0x4;
    pub const ANIMATION: u32 = 0x8;
    pub const SIZE: u32 = 0x30;
}

/// TexAnimHeader: the start of an animation file.
mod header {
    pub const KIND: u32 = 0x0;
    pub const TEXTURES_OFFSET: u32 = 0x4;
    pub const DATA_OFFSET: u32 = 0x8;
}

/// TaFileHdrOld: the old file header.
mod file_hdr {
    pub const B01: u32 = 0x1;
    pub const W08: u32 = 0x8;
    pub const MAP: u32 = 0xc;
}

/// TexAnimChannel.
mod chan {
    pub const IMAGE: u32 = 0x0;
    pub const KEY_INDEX: u32 = 0x4;
    pub const X: u32 = 0x8;
    pub const Y: u32 = 0xa;
    pub const WIDTH: u32 = 0xc;
    pub const HEIGHT: u32 = 0xe;
    pub const H10: u32 = 0x10;
    pub const H12: u32 = 0x12;
    pub const ELAPSED: u32 = 0x14;
    pub const EXTRA_DURATION: u32 = 0x16;
    pub const TIMER: u32 = 0x18;
    pub const PHASE: u32 = 0x1a;
    pub const MODE: u32 = 0x1c;
    pub const HIDDEN: u32 = 0x1e;
    pub const TEXTURE_INDEX: u32 = 0x20;
    pub const STEP_X: u32 = 0x24;
    pub const STEP_Y: u32 = 0x28;
    pub const OFFSET_X: u32 = 0x2c;
    pub const OFFSET_Y: u32 = 0x30;
    pub const SIZE: u32 = 0x34;
}

/// TexAnimWorkOld.
mod work {
    pub const COUNT: u32 = 0x400;
    pub const OWNER: u32 = 0x404;
    pub const ENT: u32 = 0x408;
    pub const MAP: u32 = 0x5a8;
    pub const IMAGES: u32 = 0x5b8;
    pub const WIDTHS: u32 = 0x5c8;
    pub const HEIGHTS: u32 = 0x5d0;
    pub const SIZE: u32 = 0x5d8;
}

/// TaOldData and TaDataEntOld (same size).
mod old_data {
    pub const F00: u32 = 0x0;
    pub const F04: u32 = 0x4;
    pub const X: u32 = 0x8;
    pub const Y: u32 = 0xa;
    pub const TEXTURE_INDEX: u32 = 0xc;
    pub const ANIM: u32 = 0x10;
    pub const SIZE: u32 = 0x90;
}

/// TexAnimSequence.
mod anim_seq {
    pub const OFFSET: u32 = 0x0;
    pub const COUNT: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

/// TexAnimKey.
mod keyframe {
    pub const DURATION: u32 = 0x0;
    pub const IMAGE_INDEX: u32 = 0x2;
    pub const RANDOM_DURATION: u32 = 0x3;
    pub const SIZE: u32 = 0x4;
}

/// TexAnimTexture.
mod texture {
    pub const H00: u32 = 0x0;
    pub const H02: u32 = 0x2;
    pub const W: u32 = 0x4;
    pub const H: u32 = 0x6;
    pub const OFFSET: u32 = 0x8;
    pub const SIZE: u32 = 0xc;
}

/// ChrParamSub.
mod chr_sub {
    pub const IMAGE_COUNT: u32 = 0xc;
    pub const IMAGES: u32 = 0x1c;
    pub const ANIMATION: u32 = 0x20;
}

/// ChrTextureImage.
mod tex_image {
    pub const W: u32 = 0x8;
    pub const H: u32 = 0xa;
    pub const DATA: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

/// Address of the slot `idx` of the texture animation table.
fn slot_at(idx: i32) -> u32 {
    g_TexAnimSlots.wrapping_add((idx as u32).wrapping_mul(slot::SIZE))
}

/// Address of channel `i` of a work area (`ent[i]`).
fn chan_at(w: u32, i: i32) -> u32 {
    w.wrapping_add(work::ENT).wrapping_add((i as u32).wrapping_mul(chan::SIZE))
}

/// C `a % b` as the R5900 computes it: with `b == 0` the remainder is `a`.
fn c_rem(a: i32, b: i32) -> i32 {
    if b == 0 {
        a
    } else {
        a.wrapping_rem(b)
    }
}

/// Puts a channel back at the start of a key, with its offsets cleared.
fn reset_channel(c: &mut Ctx, ent: u32, key_index: i32) {
    c.set_int(ent + chan::KEY_INDEX, key_index);
    c.set_u16(ent + chan::ELAPSED, 0);
    c.set_u16(ent + chan::EXTRA_DURATION, 0);
    c.set_float(ent + chan::STEP_X, 0.0);
    c.set_float(ent + chan::STEP_Y, 0.0);
    c.set_float(ent + chan::OFFSET_X, 0.0);
    c.set_float(ent + chan::OFFSET_Y, 0.0);
    c.set_u16(ent + chan::TIMER, 0);
    c.set_u16(ent + chan::PHASE, 0);
}

/// Advances the key of a channel when its time is up; returns the current key address.
fn advance_key(c: &mut Ctx, ent: u32, keys: u32, cnt: i32, key: u32) -> u32 {
    let mut key = key;
    if c.i16(key + keyframe::DURATION) >= 0 {
        let e = c.i16(ent + chan::ELAPSED).wrapping_add(1);
        c.set_u16(ent + chan::ELAPSED, e as u16);
        if e as i32 > c.i16(key + keyframe::DURATION) as i32 + c.i16(ent + chan::EXTRA_DURATION) as i32 {
            c.set_u16(ent + chan::ELAPSED, 0);
            let k = c.int(ent + chan::KEY_INDEX).wrapping_add(1);
            c.set_int(ent + chan::KEY_INDEX, k);
            if k >= cnt {
                c.set_int(ent + chan::KEY_INDEX, 0);
                key = keys;
            }
            let r: i32 = call(c, F_rand, &[]);
            let extra = ((r & 0xff) * c.u8(key + keyframe::RANDOM_DURATION) as i32) / 256;
            c.set_u16(ent + chan::EXTRA_DURATION, extra as u16);
        }
    }
    key
}

pub fn tex_anim_start_old(c: &mut Ctx, a0: i32, a1: i32, a2: i32) {
    let r = slot_at(a0);
    if c.word(r + slot::HEADER) != 0 {
        let w = c.word(r + slot::WORK);
        let ent = chan_at(w, a1);
        c.set_u16(ent + chan::MODE, a2 as u16);
        reset_channel(c, ent, 0);
    }
}

pub fn chr_texanim_set_old(c: &mut Ctx, idx: i32, owner: u32, sub: u32) {
    let r = slot_at(idx);
    let hdr = c.word(r + slot::HEADER);
    let w: u32 = call(c, F_user_malloc, &[work::SIZE.into(), 10i32.into(), g_TexAnimOldSrcFileName.into(), 0x69i32.into()]);
    c.set_word(r + slot::WORK, w);
    c.set_int(r + slot::ANIMATION, 0);
    let mut ent = w + work::ENT;
    for _ in 0..8 {
        c.set_int(ent + chan::KEY_INDEX, 0);
        c.set_u16(ent + chan::ELAPSED, 0);
        c.set_u16(ent + chan::EXTRA_DURATION, 0);
        c.set_u16(ent + chan::TIMER, 0);
        c.set_u16(ent + chan::PHASE, 0);
        c.set_float(ent + chan::STEP_X, 0.0);
        c.set_float(ent + chan::STEP_Y, 0.0);
        c.set_float(ent + chan::OFFSET_X, 0.0);
        c.set_float(ent + chan::OFFSET_Y, 0.0);
        c.set_u16(ent + chan::MODE, 0);
        c.set_u16(ent + chan::HIDDEN, 0);
        ent += chan::SIZE;
    }
    for k in 0..16u32 {
        let b = c.u8(hdr + file_hdr::MAP + k);
        c.set_u8(w + work::MAP + k, b);
    }
    c.set_word(w + work::OWNER, owner);
    let mut cnt = c.i8(hdr + file_hdr::B01) as i32;
    for i in 0..16i32 {
        let m = c.i8(w + work::MAP + i as u32) as i32;
        if m != -1 {
            match m {
                0 => {
                    tex_anim_start_old(c, idx, i, 2);
                    tex_anim_pos_set_old(c, idx, i, 0);
                }
                4 => {
                    tex_anim_start_old(c, idx, i, 0);
                    tex_anim_pos_set_old(c, idx, i, 0);
                }
                1 | 3 => {
                    tex_anim_start_old(c, idx, i, 1);
                    tex_anim_pos_set_old(c, idx, i, 0);
                }
                2 => {
                    tex_anim_start_old(c, idx, i, 3);
                    tex_anim_pos_set_old(c, idx, i, 0);
                    let j = c.i8(w + work::MAP + i as u32) as i32;
                    if j != -1 {
                        let d = hdr.wrapping_add(c.int(hdr + file_hdr::W08) as u32).wrapping_add((i as u32).wrapping_mul(old_data::SIZE));
                        let e = chan_at(w, i);
                        let sx = c.float(d + old_data::F00);
                        c.set_float(e + chan::STEP_X, sx);
                        let sy = c.float(d + old_data::F04);
                        c.set_float(e + chan::STEP_Y, sy);
                    }
                }
                _ => {}
            }
            if cnt < i + 1 {
                cnt = i + 1;
            }
        }
    }
    c.set_int(w + work::COUNT, cnt);
    let mut j: i32 = 0;
    while j < c.u16(sub + chr_sub::IMAGE_COUNT) as i32 {
        let k = j as u32;
        let t = c.word(sub + chr_sub::IMAGES).wrapping_add(k.wrapping_mul(tex_image::SIZE));
        let data = c.word(t + tex_image::DATA);
        c.set_word(w + work::IMAGES + k.wrapping_mul(4), data);
        let tw = c.u16(t + tex_image::W);
        c.set_u16(w + work::WIDTHS + k.wrapping_mul(2), tw);
        let th = c.u16(t + tex_image::H);
        c.set_u16(w + work::HEIGHTS + k.wrapping_mul(2), th);
        j += 1;
    }
}

pub fn chr_texanim_main_sub_old(c: &mut Ctx, idx: i32) {
    let r = slot_at(idx);
    let hdr = c.word(r + slot::HEADER);
    if hdr == 0 {
        return;
    }
    match c.i8(hdr + header::KIND) as i32 {
        1 => {}
        2 => {
            let w = c.word(r + slot::WORK);
            let tex_tbl = hdr.wrapping_add(c.int(hdr + header::TEXTURES_OFFSET) as u32);
            let anim = c.int(r + slot::ANIMATION);
            let mut i: i32 = 0;
            while i < c.int(w + work::COUNT) {
                let map_b = c.i8(w + work::MAP + (i as u32)) as i32;
                if map_b != -1 {
                    let dat = hdr
                        .wrapping_add(c.int(hdr + header::DATA_OFFSET) as u32)
                        .wrapping_add((i as u32).wrapping_mul(old_data::SIZE));
                    let ent = chan_at(w, i);
                    let seq = dat
                        .wrapping_add(old_data::ANIM)
                        .wrapping_add((anim as u32).wrapping_mul(anim_seq::SIZE));
                    let cnt = c.i16(seq + anim_seq::COUNT) as i32;
                    let keys = hdr.wrapping_add(c.int(seq + anim_seq::OFFSET) as u32);
                    let mut key = keys
                        .wrapping_add((c.int(ent + chan::KEY_INDEX) as u32).wrapping_mul(keyframe::SIZE));
                    match c.i16(ent + chan::MODE) as i32 {
                        1 | 4 => {}
                        2 => {
                            if cnt != 0 {
                                match c.i16(ent + chan::PHASE) {
                                    0 => {
                                        let t = call::<i32>(c, F_rand, &[]) % 90 + 60;
                                        c.set_u16(ent + chan::TIMER, t as u16);
                                        c.set_u16(ent + chan::PHASE, 1);
                                        c.set_int(ent + chan::KEY_INDEX, 0);
                                    }
                                    1 => {
                                        let t = c.i16(ent + chan::TIMER).wrapping_sub(1);
                                        c.set_u16(ent + chan::TIMER, t as u16);
                                        if t < 0 {
                                            c.set_u16(ent + chan::PHASE, 2);
                                            c.set_u16(ent + chan::TIMER, 4);
                                        }
                                    }
                                    2 => {
                                        let t = c.i16(ent + chan::TIMER).wrapping_sub(1);
                                        c.set_u16(ent + chan::TIMER, t as u16);
                                        if t < 0 {
                                            let k = c.int(ent + chan::KEY_INDEX).wrapping_add(1);
                                            c.set_int(ent + chan::KEY_INDEX, k);
                                            if k < cnt {
                                                c.set_u16(ent + chan::TIMER, 1);
                                            } else {
                                                c.set_int(ent + chan::KEY_INDEX, k - 1);
                                                c.set_u16(ent + chan::TIMER, 0);
                                                c.set_u16(ent + chan::PHASE, 0);
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                                key = keys.wrapping_add(
                                    (c.int(ent + chan::KEY_INDEX) as u32).wrapping_mul(keyframe::SIZE),
                                );
                            }
                        }
                        3 => {
                            if cnt != 0 {
                                key = advance_key(c, ent, keys, cnt, key);
                                let ox = fadd(c.float(ent + chan::OFFSET_X), c.float(ent + chan::STEP_X));
                                c.set_float(ent + chan::OFFSET_X, ox);
                                let oy = fadd(c.float(ent + chan::OFFSET_Y), c.float(ent + chan::STEP_Y));
                                c.set_float(ent + chan::OFFSET_Y, oy);
                                let t = tex_tbl
                                    .wrapping_add((c.u8(key + keyframe::IMAGE_INDEX) as u32).wrapping_mul(texture::SIZE));
                                let tex_w = c.i16(t + texture::W) as f32;
                                let tex_h = c.i16(t + texture::H) as f32;
                                if flt(c.float(ent + chan::OFFSET_X), 0.0) {
                                    let v = fadd(c.float(ent + chan::OFFSET_X), tex_w);
                                    c.set_float(ent + chan::OFFSET_X, v);
                                }
                                if flt(c.float(ent + chan::OFFSET_Y), 0.0) {
                                    let v = fadd(c.float(ent + chan::OFFSET_Y), tex_h);
                                    c.set_float(ent + chan::OFFSET_Y, v);
                                }
                                if fle(tex_w, c.float(ent + chan::OFFSET_X)) {
                                    let v = fsub(c.float(ent + chan::OFFSET_X), tex_w);
                                    c.set_float(ent + chan::OFFSET_X, v);
                                }
                                if fle(tex_h, c.float(ent + chan::OFFSET_Y)) {
                                    let v = fsub(c.float(ent + chan::OFFSET_Y), tex_h);
                                    c.set_float(ent + chan::OFFSET_Y, v);
                                }
                            }
                        }
                        _ => {
                            if cnt != 0 {
                                key = advance_key(c, ent, keys, cnt, key);
                            }
                        }
                    }
                    if cnt != 0 {
                        c.set_u16(ent + chan::HIDDEN, 0);
                        let tex = tex_tbl
                            .wrapping_add((c.u8(key + keyframe::IMAGE_INDEX) as u32).wrapping_mul(texture::SIZE));
                        let img = hdr.wrapping_add(c.int(tex + texture::OFFSET) as u32);
                        let x = c.u16(dat + old_data::X);
                        c.set_u16(ent + chan::X, x);
                        let y = c.u16(dat + old_data::Y);
                        c.set_u16(ent + chan::Y, y);
                        let ti = c.u16(dat + old_data::TEXTURE_INDEX);
                        c.set_u16(ent + chan::TEXTURE_INDEX, ti);
                        let v = c.u16(tex + texture::W);
                        c.set_u16(ent + chan::WIDTH, v);
                        let v = c.u16(tex + texture::H);
                        c.set_u16(ent + chan::HEIGHT, v);
                        let v = c.u16(tex + texture::H00);
                        c.set_u16(ent + chan::H10, v);
                        let v = c.u16(tex + texture::H02);
                        c.set_u16(ent + chan::H12, v);
                        c.set_word(ent + chan::IMAGE, img);
                        if c.i16(ent + chan::MODE) == 3 {
                            let src = img.wrapping_add(0x20);
                            let tex_index = c.i16(dat + old_data::TEXTURE_INDEX) as i32 as u32;
                            let mut dst = c.word(w + work::IMAGES + tex_index.wrapping_mul(4));
                            let pitch = c.i16(w + work::WIDTHS + tex_index.wrapping_mul(2)) as i32;
                            let y0 = ftoi(c.float(ent + chan::OFFSET_Y));
                            dst = dst.wrapping_add(x as i16 as i32 as u32);
                            let mut yy: i32 = 0;
                            while yy < c.i16(tex + texture::H) as i32 {
                                let sy = c_rem(yy.wrapping_add(y0), c.i16(ent + chan::HEIGHT) as i32);
                                let width = c.i16(ent + chan::WIDTH) as i32;
                                let row = pitch.wrapping_mul(yy.wrapping_add(c.i16(ent + chan::Y) as i32));
                                let to = dst.wrapping_add(row as u32);
                                let from = src.wrapping_add(width.wrapping_mul(sy) as u32);
                                call::<()>(c, F_memcpy, &[to.into(), from.into(), (width as u32).into()]);
                                yy += 1;
                            }
                        }
                    } else {
                        c.set_u16(ent + chan::HIDDEN, 1);
                    }
                }
                i += 1;
            }
        }
        _ => {}
    }
}

pub fn chr_texanim_draw_sub_old(c: &mut Ctx, index: i32, value: i32) -> i32 {
    let mut value = value;
    let r = slot_at(index);
    let hdr = c.word(r + slot::HEADER);
    if hdr != 0 {
        match c.i8(hdr + header::KIND) as i32 {
            1 => {}
            2 => {
                let w = c.word(r + slot::WORK);
                let mut i: i32 = 0;
                while i < c.int(w + work::COUNT) {
                    if c.i8(w + work::MAP + (i as u32)) as i32 != -1 {
                        let ent = chan_at(w, i);
                        if c.i16(ent + chan::HIDDEN) == 0 && c.i16(ent + chan::MODE) != 3 {
                            let owner = c.word(w + work::OWNER);
                            let tex_index = c.i16(ent + chan::TEXTURE_INDEX) as i32;
                            let base = call::<u16>(c, F_Ch_TextureGetImageBase, &[owner.into(), tex_index.into()]) as i32;
                            let tag = value as u32;
                            let data = c.word(ent + chan::IMAGE);
                            let x = c.i16(ent + chan::X) as i32 as u32;
                            let y = c.i16(ent + chan::Y) as i32 as u32;
                            let tw = c.i16(ent + chan::WIDTH) as i32;
                            let th = c.i16(ent + chan::HEIGHT) as i32;
                            let tbw = c.i16(ent + chan::H10) as i32;
                            let tbp = base as u32;
                            value = call::<u32>(
                                c,
                                F_setLoadImageTagsTexAnim,
                                &[tag.into(), data.into(), x.into(), y.into(), tw.into(), th.into(), tbw.into(), tbp.into()],
                            ) as i32;
                        }
                    }
                    i += 1;
                }
            }
            _ => {}
        }
    }
    value
}

pub fn chr_texanim_memory_move_old(c: &mut Ctx, sub: u32, idx: i32) {
    let r = slot_at(idx);
    let animation = c.word(sub + chr_sub::ANIMATION);
    c.set_word(r + slot::HEADER, animation);
    let w = c.word(r + slot::WORK);
    if c.u16(sub + chr_sub::IMAGE_COUNT) != 0 {
        let mut i: i32 = 0;
        loop {
            let k = i as u32;
            let t = c.word(sub + chr_sub::IMAGES).wrapping_add(k.wrapping_mul(tex_image::SIZE));
            let data = c.word(t + tex_image::DATA);
            c.set_word(w + work::IMAGES + k.wrapping_mul(4), data);
            i += 1;
            if i >= c.u16(sub + chr_sub::IMAGE_COUNT) as i32 {
                break;
            }
        }
    }
}

pub fn tex_anim_pos_set_old(c: &mut Ctx, a0: i32, a1: i32, a2: i32) {
    let r = slot_at(a0);
    if c.word(r + slot::HEADER) != 0 {
        let w = c.word(r + slot::WORK);
        if a1 == 1 {
            let p = w + work::MAP + 1;
            for _ in 0..8 {
                if c.i8(p) == 1 {
                    reset_channel(c, chan_at(w, 1), a2);
                }
            }
        } else {
            reset_channel(c, chan_at(w, a1), a2);
        }
    }
}

pub fn tex_anim_no_set_old(c: &mut Ctx, i: i32, mode: i32, v: i32) {
    if mode == 4 {
        let r = slot_at(i);
        if c.word(r + slot::HEADER) != 0 {
            c.set_int(r + slot::ANIMATION, v);
            let mut s = c.word(r + slot::WORK) + work::ENT;
            for _ in 0..8 {
                c.set_int(s + chan::KEY_INDEX, 0);
                c.set_u16(s + chan::ELAPSED, 0);
                c.set_u16(s + chan::EXTRA_DURATION, 0);
                c.set_u16(s + chan::TIMER, 0);
                c.set_float(s + chan::OFFSET_X, 0.0);
                c.set_float(s + chan::OFFSET_Y, 0.0);
                c.set_u16(s + chan::PHASE, 0);
                s += chan::SIZE;
            }
        }
    }
}

game! {
    F_TexAnim_StartOld => tex_anim_start_old(i32, i32, i32);
    F_chr_texanim_set_old => chr_texanim_set_old(i32, u32, u32);
    F_chr_texanim_main_sub_old => chr_texanim_main_sub_old(i32);
    F_chr_texanim_draw_sub_old => chr_texanim_draw_sub_old(i32, i32) -> i32;
    F_chr_texanim_memory_move_old => chr_texanim_memory_move_old(u32, i32);
    F_tex_anim_pos_set_old => tex_anim_pos_set_old(i32, i32, i32);
    F_tex_anim_no_set_old => tex_anim_no_set_old(i32, i32, i32);
}
