//! Texture animation of characters (dispatch old/new, new format, channel updates) and the movie debug text helpers.
use crate::prelude::*;

/// TexAnimSlot, one per animated texture (g_TexAnimSlots).
mod slot {
    pub const SIZE: u32 = 0x30;
    pub const HEADER: u32 = 0x00;
    pub const WORK: u32 = 0x04;
    pub const ANIMATION: u32 = 0x08;
    pub const KIND: u32 = 0x0c;
    pub const VERSION: u32 = 0x0d;
    pub const SPEED: u32 = 0x0e;
    pub const FLAGS: u32 = 0x0f;
}

/// TexAnimWorkNew, the work area of a slot.
mod work {
    pub const SIZE: u32 = 0xd4c;
    pub const COUNT: u32 = 0x00;
    pub const OWNER: u32 = 0x04;
    pub const ENT: u32 = 0x08;
    pub const MAP: u32 = 0xd08;
    pub const IMAGES: u32 = 0xd28;
    pub const WIDTHS: u32 = 0xd38;
    pub const HEIGHTS: u32 = 0xd40;
    pub const STATUS: u32 = 0xd48;
}

/// TexAnimChannel, one per channel of the work area.
mod chan {
    pub const SIZE: u32 = 0x34;
    pub const IMAGE: u32 = 0x00;
    pub const KEY_INDEX: u32 = 0x04;
    pub const X: u32 = 0x08;
    pub const Y: u32 = 0x0a;
    pub const WIDTH: u32 = 0x0c;
    pub const HEIGHT: u32 = 0x0e;
    pub const H10: u32 = 0x10;
    pub const H12: u32 = 0x12;
    pub const ELAPSED: u32 = 0x14;
    pub const EXTRA: u32 = 0x16;
    pub const TIMER: u32 = 0x18;
    pub const PHASE: u32 = 0x1a;
    pub const MODE: u32 = 0x1c;
    pub const HIDDEN: u32 = 0x1e;
    pub const TEXTURE_INDEX: u32 = 0x20;
    pub const STEP_X: u32 = 0x24;
    pub const STEP_Y: u32 = 0x28;
    pub const OFFSET_X: u32 = 0x2c;
    pub const OFFSET_Y: u32 = 0x30;
}

/// TexAnimHeader, the header of the animation file.
mod header {
    pub const KIND: u32 = 0x0;
    pub const TEXTURES_OFFSET: u32 = 0x4;
    pub const DATA_OFFSET: u32 = 0x8;
}

/// TaFileHdrNew, the header of the animation file in the new format.
mod file_hdr {
    pub const COUNT: u32 = 0x1;
    pub const W08: u32 = 0x8;
    pub const MAP: u32 = 0xc;
}

/// TaNewData, one per channel in the data area.
mod data {
    pub const SIZE: u32 = 0x110;
    pub const F00: u32 = 0x0;
    pub const F04: u32 = 0x4;
    pub const X: u32 = 0x8;
    pub const Y: u32 = 0xa;
    pub const TEXTURE_INDEX: u32 = 0xc;
    pub const ANIM: u32 = 0x10;
}

/// TexAnimSequence, one per animation of a channel.
mod sequence {
    pub const SIZE: u32 = 0x8;
    pub const OFFSET: u32 = 0x0;
    pub const COUNT: u32 = 0x4;
}

/// TexAnimKey, one per frame.
mod frame {
    pub const SIZE: u32 = 0x4;
    pub const DURATION: u32 = 0x0;
    pub const IMAGE_INDEX: u32 = 0x2;
    pub const RANDOM_DURATION: u32 = 0x3;
}

/// TexAnimTexture, one per image of the animation file.
mod texture {
    pub const SIZE: u32 = 0xc;
    pub const H00: u32 = 0x0;
    pub const H02: u32 = 0x2;
    pub const W: u32 = 0x4;
    pub const H: u32 = 0x6;
    pub const OFFSET: u32 = 0x8;
}

/// ChrParamSub, the parameters of a character.
mod param_sub {
    pub const IMAGE_COUNT: u32 = 0xc;
    pub const IMAGES: u32 = 0x1c;
    pub const ANIMATION: u32 = 0x20;
}

/// ChrTextureImage, one per texture of a character.
mod image {
    pub const SIZE: u32 = 0x10;
    pub const W: u32 = 0x8;
    pub const H: u32 = 0xa;
    pub const DATA: u32 = 0xc;
}

/// Address of g_TexAnimSlots[index].
fn slot_at(index: i32) -> u32 {
    g_TexAnimSlots.wrapping_add((index as u32).wrapping_mul(slot::SIZE))
}

pub fn tex_anim_pos_set(c: &mut Ctx, a: i32, channel: i32, value: i32) {
    match c.i8(slot_at(a) + slot::VERSION) {
        0 => call::<()>(c, F_tex_anim_pos_set_old, &[a.into(), channel.into(), value.into()]),
        1 => call::<()>(c, F_TexAnim_ResetPos, &[a.into(), channel.into(), value.into()]),
        _ => {}
    }
}

pub fn tex_anim_no_set(c: &mut Ctx, a: i32, b: i32, v: i32) {
    match c.i8(slot_at(a) + slot::VERSION) {
        0 => call::<()>(c, F_tex_anim_no_set_old, &[a.into(), b.into(), (v & 0xFF).into()]),
        1 => call::<()>(
            c,
            F_tex_anim_no_set_new,
            &[a.into(), b.into(), (v & 0xFF).into(), ((v >> 8) & 0xFF).into()],
        ),
        _ => {}
    }
}

pub fn tex_anim_get_version(c: &mut Ctx, i: i32) -> i32 {
    c.i8(slot_at(i) + slot::VERSION) as i32
}

pub fn chr_texanim_main(c: &mut Ctx, a: i32) {
    match c.i8(slot_at(a) + slot::VERSION) {
        0 => call::<()>(c, F_chr_texanim_main_sub_old, &[a.into()]),
        1 => chr_texanim_main_sub_new(c, a),
        _ => {}
    }
}

pub fn chr_texanim_draw(c: &mut Ctx, index: i32, packet: u32, _unused: i32) -> u32 {
    let mut address: i32 = packet as i32;
    match c.i8(slot_at(index) + slot::VERSION) {
        0 => {
            let result = call::<i32>(c, F_chr_texanim_draw_sub_old, &[index.into(), address.into()]);
            address = result;
        }
        1 => {
            let result = chr_texanim_draw_sub_new(c, index, address);
            address = result;
        }
        _ => {}
    }
    address as u32
}

pub fn chr_texanim_init(c: &mut Ctx) {
    for i in 0..64 {
        let s = slot_at(i);
        c.set_word(s + slot::HEADER, 0);
        c.set_word(s + slot::WORK, 0);
        c.set_int(s + slot::ANIMATION, 0);
        c.set_u8(s + slot::VERSION, 0);
        c.set_u8(s + slot::SPEED, 1);
        for j in (0..32u32).rev() {
            c.set_u8(s + slot::FLAGS + j, 0);
        }
    }
    c.set_u8(g_ChrMovieActive, 0);
    c.set_u8(g_ChrMovieIndex, 0xFF);
}

pub fn chr_movie_main_if_active(c: &mut Ctx) {
    if c.i8(g_ChrMovieActive) != 0 && c.i8(g_ChrMovieIndex) >= 0 {
        let index = c.i8(g_ChrMovieIndex) as i32;
        call::<()>(c, F_chr_movie_main, &[index.into()]);
    }
}

pub fn movie_debug_print_stub(_c: &mut Ctx, _x: i32, _y: i32, _str: u32) {}

pub fn movie_debug_draw_char(c: &mut Ctx, x: i32, y: i32, ch: i32, a3: i32, a4: i32) {
    let p2 = a3.wrapping_add(0x400);
    let tbl = [0x1A0i32, 0];
    if a4 == 0 {
        let idx = with_stack(c, 4, |c, p| {
            call::<()>(c, F_Sg_GetDBuffDC, &[p.into()]);
            c.int(p)
        });
        let idx = (idx & 1) as usize;
        call::<()>(c, F_MovieDebug_ExpandFontChar, &[a3.into(), ch.into()]);
        let line = y.wrapping_add(tbl[idx]);
        call::<()>(
            c,
            F_IpuBuildUploadChain,
            &[
                p2.into(),
                a3.into(),
                x.into(),
                line.into(),
                0x10i32.into(),
                0x10i32.into(),
                0x200i32.into(),
                0i32.into(),
                0i32.into(),
                0i32.into(),
                0i32.into(),
            ],
        );
        call::<()>(c, F_GsGifDmaStartChain, &[p2.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    } else {
        for idx in 0..2usize {
            call::<()>(c, F_MovieDebug_ExpandFontChar, &[a3.into(), ch.into()]);
            let line = y.wrapping_add(tbl[idx]);
            call::<()>(
                c,
                F_IpuBuildUploadChain,
                &[
                    p2.into(),
                    a3.into(),
                    x.into(),
                    line.into(),
                    0x10i32.into(),
                    0x10i32.into(),
                    0x200i32.into(),
                    0i32.into(),
                    0i32.into(),
                    0i32.into(),
                    0i32.into(),
                ],
            );
            call::<()>(c, F_GsGifDmaStartChain, &[p2.into()]);
            call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        }
    }
}

pub fn movie_debug_draw_string(c: &mut Ctx, x: i32, y: i32, str: u32, a3: i32, a4: i32) {
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let mut x = x;
    let mut p = str;
    loop {
        let ch = c.u8(p);
        p = p.wrapping_add(1);
        if ch == 0 {
            break;
        }
        if ((ch as i32).wrapping_sub(0x20) as u32) < 0x60 {
            movie_debug_draw_char(c, x, y, ch as i32, a3, a4);
        }
        x = x.wrapping_add(0x10);
    }
}

pub fn movie_debug_sync_wait_msg_stub(c: &mut Ctx) {
    if call::<i32>(c, F_TODebugGetPadPrintFlag, &[]) != 0 {
        movie_debug_print_stub(c, 0x20, 0x4C, g_MovieSyncWaitMsg);
    }
}

pub fn movie_get_msg_work_base(_c: &mut Ctx) -> i32 {
    0x1FA0040
}

pub fn movie_get_msg_work_size(_c: &mut Ctx) -> i32 {
    0x60000
}

pub fn tex_anim_start_new(c: &mut Ctx, a0: i32, a1: i32, a2: i32) {
    let r = slot_at(a0);
    if c.word(r + slot::HEADER) != 0 {
        let ent = c
            .word(r + slot::WORK)
            .wrapping_add(work::ENT)
            .wrapping_add((a1 as u32).wrapping_mul(chan::SIZE));
        c.set_u16(ent + chan::MODE, a2 as u16);
        c.set_int(ent + chan::KEY_INDEX, 0);
        c.set_u16(ent + chan::ELAPSED, 0);
        c.set_u16(ent + chan::EXTRA, 0);
        c.set_float(ent + chan::STEP_X, 0.0);
        c.set_float(ent + chan::STEP_Y, 0.0);
        c.set_float(ent + chan::OFFSET_X, 0.0);
        c.set_float(ent + chan::OFFSET_Y, 0.0);
        c.set_u16(ent + chan::TIMER, 0);
        c.set_u16(ent + chan::PHASE, 0);
    }
}

pub fn tex_anim_timer(c: &mut Ctx, i: i32, v: i32) {
    c.set_u8(slot_at(i) + slot::SPEED, v as u8);
}

pub fn chr_texanim_memory_move_new(c: &mut Ctx, sub: u32, idx: i32) {
    let animation = c.word(sub + param_sub::ANIMATION);
    c.set_word(slot_at(idx) + slot::HEADER, animation);
    let w = c.word(slot_at(idx) + slot::WORK);
    let count = c.u16(sub + param_sub::IMAGE_COUNT);
    if count != 0 {
        let mut i: u32 = 0;
        loop {
            let images = c.word(sub + param_sub::IMAGES);
            let data = c.word(images.wrapping_add(i.wrapping_mul(image::SIZE)).wrapping_add(image::DATA));
            c.set_word(w + work::IMAGES + i * 4, data);
            i += 1;
            if i >= c.u16(sub + param_sub::IMAGE_COUNT) as u32 {
                break;
            }
        }
    }
}

pub fn chr_texanim_set_new(c: &mut Ctx, idx: i32, owner: u32, sub: u32) {
    let hdr = c.word(slot_at(idx) + slot::HEADER);
    let w = call::<u32>(
        c,
        F_user_malloc,
        &[work::SIZE.into(), 10u32.into(), g_TexAnimNewSrcFileName.into(), 0x90u32.into()],
    );
    c.set_word(slot_at(idx) + slot::WORK, w);
    c.set_int(slot_at(idx) + slot::ANIMATION, 0);
    for i in (0..32u32).rev() {
        c.set_u8(slot_at(idx) + slot::FLAGS + i, 0);
    }
    for i in 0..64u32 {
        let ent = w.wrapping_add(work::ENT).wrapping_add(i.wrapping_mul(chan::SIZE));
        c.set_int(ent + chan::KEY_INDEX, 0);
        c.set_u16(ent + chan::ELAPSED, 0);
        c.set_u16(ent + chan::EXTRA, 0);
        c.set_u16(ent + chan::TIMER, 0);
        c.set_u16(ent + chan::PHASE, 0);
        c.set_float(ent + chan::STEP_X, 0.0);
        c.set_float(ent + chan::STEP_Y, 0.0);
        c.set_float(ent + chan::OFFSET_X, 0.0);
        c.set_float(ent + chan::OFFSET_Y, 0.0);
        c.set_u16(ent + chan::MODE, 0);
        c.set_u16(ent + chan::HIDDEN, 0);
        c.set_word(ent + chan::IMAGE, 0);
    }
    for k in 0..32u32 {
        let b = c.u8(hdr + file_hdr::MAP + k);
        c.set_u8(w + work::MAP + k, b);
    }
    c.set_word(w + work::OWNER, owner);
    c.set_int(w + work::STATUS, 0);
    let mut cnt = c.u8(hdr + file_hdr::COUNT) as i32;
    for i in 0..32i32 {
        let iu = i as u32;
        let map_i = c.i8(w + work::MAP + iu);
        if map_i != -1 {
            match map_i {
                0 => {
                    tex_anim_start_new(c, idx, i, 2);
                    call::<()>(c, F_TexAnim_ResetPos, &[idx.into(), i.into(), 0i32.into()]);
                }
                4 => {
                    tex_anim_start_new(c, idx, i, 0);
                    call::<()>(c, F_TexAnim_ResetPos, &[idx.into(), i.into(), 0i32.into()]);
                }
                1 | 3 => {
                    tex_anim_start_new(c, idx, i, 1);
                    call::<()>(c, F_TexAnim_ResetPos, &[idx.into(), i.into(), 1i32.into()]);
                }
                2 => {
                    tex_anim_start_new(c, idx, i, 3);
                    call::<()>(c, F_TexAnim_ResetPos, &[idx.into(), i.into(), 0i32.into()]);
                    let j = c.i8(w + work::MAP + iu);
                    if j != -1 {
                        let base = hdr.wrapping_add(c.word(hdr + file_hdr::W08));
                        let d = base.wrapping_add(iu.wrapping_mul(data::SIZE));
                        let e = w.wrapping_add(work::ENT).wrapping_add(iu.wrapping_mul(chan::SIZE));
                        let step_x = c.float(d + data::F00);
                        c.set_float(e + chan::STEP_X, step_x);
                        let step_y = c.float(d + data::F04);
                        c.set_float(e + chan::STEP_Y, step_y);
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
    let mut j: u32 = 0;
    while j < c.u16(sub + param_sub::IMAGE_COUNT) as u32 {
        let img = c.word(sub + param_sub::IMAGES).wrapping_add(j.wrapping_mul(image::SIZE));
        let data = c.word(img + image::DATA);
        c.set_word(w + work::IMAGES + j * 4, data);
        let width = c.u16(img + image::W);
        c.set_u16(w + work::WIDTHS + j * 2, width);
        let height = c.u16(img + image::H);
        c.set_u16(w + work::HEIGHTS + j * 2, height);
        j += 1;
    }
}

pub fn chr_texanim_main_sub_new(c: &mut Ctx, idx: i32) {
    let mut pass0_list = [0i8; 6];
    for k in 0..6u32 {
        pass0_list[k as usize] = c.i8(g_TexAnimNewPassInitList + k);
    }
    let mut pass1_list = [0i8; 48];
    let r = slot_at(idx);
    let hdr = c.word(r + slot::HEADER);
    if hdr == 0 {
        return;
    }
    if hdr > 0x1FF_FFFF {
        let w = c.word(r + slot::WORK);
        c.set_int(w + work::STATUS, 1);
        return;
    }
    if c.i8(hdr + header::KIND) != 2 {
        return;
    }
    let anim0 = c.int(r + slot::ANIMATION);
    let speed = c.i8(r + slot::SPEED) as i32;
    let mut pass1_cnt: usize = 0;
    pass1_list[0] = -1;
    pass0_list[3] = anim0 as i8;
    if anim0 == 1 {
        pass0_list[3] = -1;
    }
    if anim0 == 2 {
        pass0_list[3] = -1;
    }
    if anim0 == 21 {
        pass0_list[3] = -1;
    }
    for pass in 0..2 {
        let mut k: usize = 0;
        loop {
            let anim: i32;
            if pass == 0 {
                let a = pass0_list[k] as i32;
                if a == -1 {
                    break;
                }
                let flags = c.u8(r + slot::FLAGS + a as u32);
                if flags & 2 != 0 {
                    k += 1;
                    continue;
                }
                if flags & 1 != 0 {
                    pass1_list[pass1_cnt] = a as i8;
                    pass1_cnt += 1;
                    pass1_list[pass1_cnt] = -1;
                    k += 1;
                    continue;
                }
                anim = a;
            } else {
                let a = pass1_list[k] as i32;
                if a == -1 {
                    break;
                }
                anim = a;
            }

            let w = c.word(r + slot::WORK);
            if w > 0x1FF_FFFF {
                c.set_int(w + work::STATUS, 2);
                return;
            }
            let tex_tbl = hdr.wrapping_add(c.word(hdr + header::TEXTURES_OFFSET));
            let mut i: i32 = 0;
            while i < c.int(w + work::COUNT) {
                let iu = i as u32;
                let y = c.i8(w + work::MAP + iu) as i32;
                if y != -1 {
                    let ent = w.wrapping_add(work::ENT).wrapping_add(iu.wrapping_mul(chan::SIZE));
                    let data_ofs = c.word(hdr + header::DATA_OFFSET);
                    if data_ofs > 0x1FF_FFFF {
                        c.set_int(w + work::STATUS, 3);
                        return;
                    }
                    let mut dat_p = hdr.wrapping_add(data_ofs);
                    if dat_p > 0x1FF_FFFF {
                        c.set_int(w + work::STATUS, 4);
                        return;
                    }
                    dat_p = dat_p.wrapping_add(iu.wrapping_mul(data::SIZE));
                    if dat_p > 0x1FF_FFFF {
                        c.set_int(w + work::STATUS, 5);
                        return;
                    }
                    let dat = dat_p;
                    let anim_u = anim as u32;
                    let seq = dat.wrapping_add(data::ANIM).wrapping_add(anim_u.wrapping_mul(sequence::SIZE));
                    let cnt = c.i16(seq + sequence::COUNT) as i32;
                    if cnt != 0 {
                        let mode = c.i16(ent + chan::MODE) as i32;
                        let key: u32 = match mode {
                            1 | 4 => {
                                let w04 = c.int(ent + chan::KEY_INDEX);
                                let ofs = c.int(seq + sequence::OFFSET);
                                let kidx = (w04 == 0) as u32;
                                let keys = hdr.wrapping_add(ofs as u32);
                                keys.wrapping_add(kidx.wrapping_mul(frame::SIZE))
                            }
                            2 => {
                                let keys = hdr.wrapping_add(c.word(seq + sequence::OFFSET));
                                match c.i16(ent + chan::PHASE) {
                                    0 => {
                                        let rnd = call::<i32>(c, F_rand, &[]);
                                        c.set_u16(ent + chan::TIMER, (rnd % 90 + 60) as u16);
                                        c.set_u16(ent + chan::PHASE, 1);
                                        c.set_int(ent + chan::KEY_INDEX, 0);
                                    }
                                    1 => {
                                        let t = c.i16(ent + chan::TIMER) as i32 - speed;
                                        c.set_u16(ent + chan::TIMER, t as u16);
                                        if c.i16(ent + chan::TIMER) < 0 {
                                            c.set_u16(ent + chan::PHASE, 2);
                                            c.set_u16(ent + chan::TIMER, 4);
                                        }
                                    }
                                    2 => {
                                        let t = c.i16(ent + chan::TIMER) as i32 - speed;
                                        c.set_u16(ent + chan::TIMER, t as u16);
                                        if c.i16(ent + chan::TIMER) < 0 {
                                            let ki = c.int(ent + chan::KEY_INDEX).wrapping_add(1);
                                            c.set_int(ent + chan::KEY_INDEX, ki);
                                            if ki < cnt {
                                                c.set_u16(ent + chan::TIMER, 1);
                                            } else {
                                                c.set_int(ent + chan::KEY_INDEX, ki - 1);
                                                c.set_u16(ent + chan::TIMER, 0);
                                                c.set_u16(ent + chan::PHASE, 0);
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                                keys.wrapping_add((c.int(ent + chan::KEY_INDEX) as u32).wrapping_mul(frame::SIZE))
                            }
                            3 => {
                                let keys = hdr.wrapping_add(c.word(seq + sequence::OFFSET));
                                let mut key = keys.wrapping_add((c.int(ent + chan::KEY_INDEX) as u32).wrapping_mul(frame::SIZE));
                                if c.i16(key + frame::DURATION) >= 0 {
                                    let e = (c.i16(ent + chan::ELAPSED) as i32 + speed) as u16;
                                    c.set_u16(ent + chan::ELAPSED, e);
                                    if c.i16(ent + chan::ELAPSED) as i32
                                        > c.i16(key + frame::DURATION) as i32 + c.i16(ent + chan::EXTRA) as i32
                                    {
                                        c.set_u16(ent + chan::ELAPSED, 0);
                                        let rnd = call::<i32>(c, F_rand, &[]);
                                        let extra = ((rnd & 0xFF) * c.u8(key + frame::RANDOM_DURATION) as i32) / 256;
                                        c.set_u16(ent + chan::EXTRA, extra as u16);
                                        let ki = c.int(ent + chan::KEY_INDEX).wrapping_add(1);
                                        c.set_int(ent + chan::KEY_INDEX, ki);
                                        if ki >= cnt {
                                            c.set_int(ent + chan::KEY_INDEX, 0);
                                            key = keys;
                                        }
                                    }
                                }
                                let ox = fadd(c.float(ent + chan::OFFSET_X), c.float(ent + chan::STEP_X));
                                c.set_float(ent + chan::OFFSET_X, ox);
                                let oy = fadd(c.float(ent + chan::OFFSET_Y), c.float(ent + chan::STEP_Y));
                                c.set_float(ent + chan::OFFSET_Y, oy);
                                let tex = tex_tbl.wrapping_add((c.u8(key + frame::IMAGE_INDEX) as u32).wrapping_mul(texture::SIZE));
                                if flt(c.float(ent + chan::OFFSET_X), 0.0) {
                                    let v = fadd(c.float(ent + chan::OFFSET_X), c.i16(tex + texture::W) as f32);
                                    c.set_float(ent + chan::OFFSET_X, v);
                                }
                                if flt(c.float(ent + chan::OFFSET_Y), 0.0) {
                                    let v = fadd(c.float(ent + chan::OFFSET_Y), c.i16(tex + texture::H) as f32);
                                    c.set_float(ent + chan::OFFSET_Y, v);
                                }
                                if fle(c.i16(tex + texture::W) as f32, c.float(ent + chan::OFFSET_X)) {
                                    let v = fsub(c.float(ent + chan::OFFSET_X), c.i16(tex + texture::W) as f32);
                                    c.set_float(ent + chan::OFFSET_X, v);
                                }
                                if fle(c.i16(tex + texture::H) as f32, c.float(ent + chan::OFFSET_Y)) {
                                    let v = fsub(c.float(ent + chan::OFFSET_Y), c.i16(tex + texture::H) as f32);
                                    c.set_float(ent + chan::OFFSET_Y, v);
                                }
                                key
                            }
                            _ => {
                                let keys = hdr.wrapping_add(c.word(seq + sequence::OFFSET));
                                let mut key = keys.wrapping_add((c.int(ent + chan::KEY_INDEX) as u32).wrapping_mul(frame::SIZE));
                                if c.i16(key + frame::DURATION) >= 0 {
                                    let e = (c.i16(ent + chan::ELAPSED) as i32 + speed) as u16;
                                    c.set_u16(ent + chan::ELAPSED, e);
                                    if c.i16(ent + chan::ELAPSED) as i32
                                        >= c.i16(key + frame::DURATION) as i32 + c.i16(ent + chan::EXTRA) as i32
                                    {
                                        c.set_u16(ent + chan::ELAPSED, 0);
                                        let rnd = call::<i32>(c, F_rand, &[]);
                                        let extra = ((rnd & 0xFF) * c.u8(key + frame::RANDOM_DURATION) as i32) / 256;
                                        c.set_u16(ent + chan::EXTRA, extra as u16);
                                        let ki = c.int(ent + chan::KEY_INDEX).wrapping_add(1);
                                        c.set_int(ent + chan::KEY_INDEX, ki);
                                        if ki >= cnt {
                                            c.set_int(ent + chan::KEY_INDEX, 0);
                                            key = keys;
                                        }
                                    }
                                }
                                key
                            }
                        };

                        let tex = tex_tbl.wrapping_add((c.u8(key + frame::IMAGE_INDEX) as u32).wrapping_mul(texture::SIZE));
                        c.set_u16(ent + chan::HIDDEN, 0);
                        let img = hdr.wrapping_add(c.word(tex + texture::OFFSET));
                        let x = c.u16(dat + data::X);
                        c.set_u16(ent + chan::X, x);
                        let dy = c.u16(dat + data::Y);
                        c.set_u16(ent + chan::Y, dy);
                        let tex_index = c.i16(dat + data::TEXTURE_INDEX) as i32;
                        c.set_u16(ent + chan::TEXTURE_INDEX, tex_index as u16);
                        let tw = c.u16(tex + texture::W);
                        c.set_u16(ent + chan::WIDTH, tw);
                        let th = c.u16(tex + texture::H);
                        c.set_u16(ent + chan::HEIGHT, th);
                        let h10 = c.u16(tex + texture::H00);
                        c.set_u16(ent + chan::H10, h10);
                        let h12 = c.u16(tex + texture::H02);
                        c.set_u16(ent + chan::H12, h12);
                        c.set_word(ent + chan::IMAGE, img);
                        if c.i16(ent + chan::MODE) == 3 {
                            let src = img.wrapping_add(0x20);
                            let dst_base = c.word(w + work::IMAGES + (tex_index as u32).wrapping_mul(4));
                            let pitch = c.i16(w + work::WIDTHS + (tex_index as u32).wrapping_mul(2)) as i32;
                            let y0 = ftoi(c.float(ent + chan::OFFSET_Y));
                            let dst = dst_base.wrapping_add(x as i16 as i32 as u32);
                            let mut yy: i32 = 0;
                            while yy < c.i16(tex + texture::H) as i32 {
                                let height = c.i16(ent + chan::HEIGHT) as i32;
                                let sy = (yy + y0) % height;
                                let ey = c.i16(ent + chan::Y) as i32;
                                let d = dst.wrapping_add(pitch.wrapping_mul(yy.wrapping_add(ey)) as u32);
                                let ew = c.i16(ent + chan::WIDTH) as i32;
                                let s = src.wrapping_add(ew.wrapping_mul(sy) as u32);
                                call::<u32>(c, F_memcpy, &[d.into(), s.into(), ew.into()]);
                                yy += 1;
                            }
                        }
                    } else if k == 0 {
                        c.set_u16(ent + chan::HIDDEN, 1);
                    }
                }
                i += 1;
            }
            k += 1;
        }
    }
}

pub fn chr_texanim_draw_sub_new(c: &mut Ctx, index: i32, value: i32) -> i32 {
    let r = slot_at(index);
    let start = value;
    let mut value = value;
    let hdr = c.word(r + slot::HEADER);
    if hdr != 0 {
        match c.i8(hdr + header::KIND) {
            2 => {
                let w = c.word(r + slot::WORK);
                if c.int(w + work::STATUS) == 0 {
                    let mut i: i32 = 0;
                    while i < c.int(w + work::COUNT) {
                        let iu = i as u32;
                        if c.i8(w + work::MAP + iu) != -1 {
                            let ent = w.wrapping_add(work::ENT).wrapping_add(iu.wrapping_mul(chan::SIZE));
                            if c.i16(ent + chan::HIDDEN) == 0
                                && c.i16(ent + chan::MODE) != 3
                                && c.word(ent + chan::IMAGE) != 0
                            {
                                let owner = c.word(w + work::OWNER);
                                let texture_index = c.i16(ent + chan::TEXTURE_INDEX) as i32;
                                let base = call::<u16>(
                                    c,
                                    F_Ch_TextureGetImageBase,
                                    &[owner.into(), texture_index.into()],
                                ) as i32;
                                let image = c.word(ent + chan::IMAGE);
                                let x = c.i16(ent + chan::X);
                                let dy = c.i16(ent + chan::Y);
                                let width = c.i16(ent + chan::WIDTH);
                                let height = c.i16(ent + chan::HEIGHT);
                                let h10 = c.i16(ent + chan::H10);
                                value = call::<u32>(
                                    c,
                                    F_setLoadImageTagsTexAnim,
                                    &[
                                        value.into(),
                                        image.into(),
                                        x.into(),
                                        dy.into(),
                                        width.into(),
                                        height.into(),
                                        h10.into(),
                                        base.into(),
                                    ],
                                ) as i32;
                            }
                        }
                        i += 1;
                    }
                } else {
                    call::<i32>(c, F_TODebugGetPadPrintFlag, &[]);
                }
            }
            _ => {}
        }
    }
    if value.wrapping_sub(start) >= 0xA00 {
        let handle = call::<u32>(c, F_Ch_TextureAnimGetHandle, &[index.into()]);
        call::<u32>(c, F_Ch_GetName, &[handle.into()]);
    }
    value
}

game! {
    F_tex_anim_pos_set => tex_anim_pos_set(i32, i32, i32);
    F_tex_anim_no_set => tex_anim_no_set(i32, i32, i32);
    F_TexAnim_GetVersion => tex_anim_get_version(i32) -> i32;
    F_chr_texanim_main => chr_texanim_main(i32);
    F_chr_texanim_draw => chr_texanim_draw(i32, u32, i32) -> u32;
    F_chr_texanim_init => chr_texanim_init();
    F_ChrMovie_MainIfActive => chr_movie_main_if_active();
    F_MovieDebug_PrintStub => movie_debug_print_stub(i32, i32, u32);
    F_MovieDebug_DrawChar => movie_debug_draw_char(i32, i32, i32, i32, i32);
    F_MovieDebug_DrawString => movie_debug_draw_string(i32, i32, u32, i32, i32);
    F_MovieDebug_SyncWaitMsgStub => movie_debug_sync_wait_msg_stub();
    F_MovieGetMsgWorkBase => movie_get_msg_work_base() -> i32;
    F_MovieGetMsgWorkSize => movie_get_msg_work_size() -> i32;
    F_TexAnim_StartNew => tex_anim_start_new(i32, i32, i32);
    F_tex_anim_timer => tex_anim_timer(i32, i32);
    F_chr_texanim_memory_move_new => chr_texanim_memory_move_new(u32, i32);
    F_chr_texanim_set_new => chr_texanim_set_new(i32, u32, u32);
    F_chr_texanim_main_sub_new => chr_texanim_main_sub_new(i32);
    F_chr_texanim_draw_sub_new => chr_texanim_draw_sub_new(i32, i32) -> i32;
}
