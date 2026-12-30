//! Character drawing: shadow packets, texture uploads and draw flags, draw order (tu_009, 0x10ad70..0x10d0a0).
use crate::prelude::*;

/// Offsets of `Chr` (size 0x840).
mod chr {
    pub const ID: u32 = 0x00;
    pub const ACTIVE: u32 = 0x02;
    pub const NAME: u32 = 0x04;
    pub const NORMAL: u32 = 0x80;
    pub const SHADE_EFFECT_R: u32 = 0xc0;
    pub const MATRIX120: u32 = 0x120;
    pub const OFFSET_Y: u32 = 0x74;
    pub const GROUND_Y: u32 = 0x178;
    pub const CLIP_Z: u32 = 0x180;
    pub const CAMERA_DISTANCE: u32 = 0x184;
    pub const SHADOW_HEIGHT: u32 = 0x188;
    pub const HIDE_FLAGS: u32 = 0x18c;
    pub const SHADOW_MODE: u32 = 0x18f;
    pub const MOTION_TYPE: u32 = 0x192;
    pub const DRAW_SITUATION: u32 = 0x193;
    pub const FLAGS: u32 = 0x1a0;
    pub const ENTS: u32 = 0x1c8;
    pub const HDR: u32 = 0x1cc;
    pub const PARAM: u32 = 0x1d0;
    pub const ROOT_MATRIX10: u32 = 0x1f0;
    pub const ROOT_MATRIX50: u32 = 0x230;
    pub const SLOTS: u32 = 0x320;
    pub const TWEENS: u32 = 0x328;
    pub const THICKNESS: u32 = 0x4f0;
    pub const COLLISION_RADIUS: u32 = 0x4f4;
    pub const SCREEN_SIZE: u32 = 0x524;
    pub const BOTTOM: u32 = 0x6a0;
    pub const TOP: u32 = 0x6b0;
    pub const DRAW_ORDER_Z: u32 = 0x6e0;
    pub const SHADOW_DIR_H: u32 = 0x6e4;
    pub const TEXTURE_LINKS: u32 = 0x6ec;
    pub const CLUT_UPLOADS: u32 = 0x6f0;
    pub const CLUT_COUNT: u32 = 0x6f4;
    pub const IMAGE_UPLOADS: u32 = 0x6f8;
    pub const IMAGE_COUNT: u32 = 0x6fc;
    pub const TEXTURE_LINK_COUNT: u32 = 0x700;
    pub const TEXTURE_ANIM: u32 = 0x708;
    pub const TEXTURE_ANIM_SLOT: u32 = 0x70c;
    pub const SIZE: u32 = 0x840;
}

/// Indices of `Chr.tweens` (FloatTween, 12 bytes each; `cur` first).
mod tween {
    pub const SHADE_R: u32 = 0;
    pub const SHADE_G: u32 = 1;
    pub const SHADE_B: u32 = 2;
    pub const ALPHA: u32 = 3;
    pub const SHADE_SCALE: u32 = 4;
    pub const LINKED_SCALE: u32 = 5;
    pub const EFFECT: u32 = 6;
}

/// `ChrEnt`, 0x30 bytes.
mod chr_ent {
    pub const DATA: u32 = 0x0;
    pub const NORMALS: u32 = 0x4;
    pub const POSITIONS: u32 = 0x8;
    pub const ALPHA: u32 = 0x14;
    pub const HIDDEN: u32 = 0x18;
    pub const SIZE: u32 = 0x30;
}

/// `ChrSlotData`.
mod slot_data {
    pub const BONE_INDEX: u32 = 0x0;
    pub const VERTEX_COUNT: u32 = 0x4;
}

/// `ChrSlot`, 0x140 bytes.
mod slot {
    pub const BASE_MATRIX: u32 = 0x90;
    pub const SIZE: u32 = 0x140;
}

/// `ChrHdr`.
mod hdr {
    pub const VERSION: u32 = 0x4;
    pub const MODEL_COUNT: u32 = 0x6;
    pub const BONE_COUNT: u32 = 0xa;
    pub const MATERIALS: u32 = 0x18;
}

/// `ChrParam`.
mod param {
    pub const SHADOW_TEXTURE: u32 = 0x65;
    pub const SPEC_SIZE: u32 = 0x58;
    pub const SPEC_COEFFICIENT: u32 = 0x5c;
    pub const SPEC_R: u32 = 0x60;
    pub const SPEC_G: u32 = 0x61;
    pub const SPEC_B: u32 = 0x62;
    pub const SPEC_A: u32 = 0x63;
}

/// `ChrTextureInfo`, 0x20 bytes.
mod tex_info {
    pub const CLUT_INDEX: u32 = 0x0;
    pub const IMAGE_INDEX: u32 = 0x2;
    pub const TEX0: u32 = 0x18;
    pub const SIZE: u32 = 0x20;
}

/// `ChrTextureUpload`, 0x70 bytes.
mod upload {
    pub const DATA: u32 = 0x60;
    pub const BLOCKS: u32 = 0x66;
    pub const FIXED_BASE: u32 = 0x68;
    pub const TBP: u32 = 0x6a;
    pub const SIZE: u32 = 0x70;
}

/// `TexDataHdr`: the GS and VIF words at the end of the 0x8000-byte header.
mod tex_data {
    pub const VIF1: u32 = 0x7fec;
    pub const GIF: u32 = 0x7ff0;
}

/// `QwPkt` / `ChrDmaTag`, 16 bytes.
mod pkt {
    pub const TAG: u32 = 0x0;
    pub const ADDRESS: u32 = 0x4;
    pub const VIF: u32 = 0x8;
    pub const SIZE: u32 = 0x10;
}

/// `ShadowPkt`, 16 bytes.
mod shadow {
    pub const Q0: u32 = 0x0;
    pub const Q8: u32 = 0x8;
    pub const W0: u32 = 0x0;
    pub const W4: u32 = 0x4;
    pub const W8: u32 = 0x8;
    pub const WC: u32 = 0xc;
    pub const R: u32 = 0x0;
    pub const G: u32 = 0x1;
    pub const B: u32 = 0x2;
    pub const A: u32 = 0x3;
    pub const SIZE: u32 = 0x10;
}

/// Data symbols named by their address in the decompilation (no entry in addr.txt).
const D_00303690: u32 = 0x0030_3690;
const D_003036A0: u32 = 0x0030_36a0;
/// `func_2035A80`, named by its address.
const FUNC_2035A80: u32 = 0x0203_5a80;

/// Address of the `Chr` at index `i` of `g_ChrPool` end (`g_ChrPool + g_ChrPoolCount`).
fn pool_end(c: &Ctx) -> u32 {
    c.word(g_ChrPool).wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(chr::SIZE))
}

/// `chr->flags.raw >> n & 1`, as FLAGS_BIT.
fn flags_bit(c: &Ctx, chr: u32, n: u32) -> i32 {
    (((c.long(chr + chr::FLAGS) as i64) >> n) & 1) as i32
}

/// FLAGS_SET: the clear mask `~(1L << n)` is built with a 32-bit `long`, so for n >= 32 it clears nothing.
fn flags_set(c: &mut Ctx, chr: u32, n: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS) as i64;
    let clear: i64 = if n < 32 { !(1i32 << n) as i64 } else { -1 };
    let set = ((v & 1) as i64) << n;
    c.set_long(chr + chr::FLAGS, ((raw & clear) | set) as u64);
}

/// `chr->tweens[which].cur`.
fn tween_cur(c: &Ctx, chr: u32, which: u32) -> f32 {
    c.float(chr + chr::TWEENS + which * 12)
}

/// `&chr->ents[i]`.
fn ent_at(c: &Ctx, chr: u32, i: i32) -> u32 {
    c.word(chr + chr::ENTS).wrapping_add((i as u32).wrapping_mul(chr_ent::SIZE))
}

/// `chr->slots[bone].baseMatrix`.
fn slot_base(c: &Ctx, chr: u32, bone: u32) -> u32 {
    c.word(chr + chr::SLOTS).wrapping_add(bone.wrapping_mul(slot::SIZE)).wrapping_add(slot::BASE_MATRIX)
}

/// Copies four words (a ChrVector).
fn copy16(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..4u32 {
        let w = c.word(src + k * 4);
        c.set_word(dst + k * 4, w);
    }
}

/// The GS and VIF words of the texture data, then the DMA tag of the packet; returns the next packet.
fn tex_data_dma(c: &mut Ctx, t: u32, pkt_addr: u32) -> u32 {
    let h = c.word(t + upload::DATA).wrapping_sub(0x8000);
    let vif1 = c.word(h + tex_data::VIF1);
    c.set_word(h + tex_data::VIF1, (vif1 & 0xffff) | 0x5100_0000);
    let gif = c.word(h + tex_data::GIF);
    c.set_word(pkt_addr + pkt::TAG, ((gif & 0x7fff) + 2) | 0x3000_0000);
    let data = c.word(t + upload::DATA);
    c.set_word(pkt_addr + pkt::ADDRESS, data.wrapping_sub(0x20));
    c.set_long(pkt_addr + pkt::VIF, 0);
    pkt_addr.wrapping_add(pkt::SIZE)
}

pub fn ch_check(c: &mut Ctx, file: u32, line: i32) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        let cur = p;
        p = p.wrapping_add(chr::SIZE);
        if c.i8(cur + chr::ACTIVE) != 0 {
            let hdr_addr = c.word(cur + chr::HDR);
            if c.u16(hdr_addr + hdr::MODEL_COUNT) == 0 {
                let name = c.word(cur + chr::NAME);
                call::<i32>(c, F_sprintf, &[g_SgStringWorkBuf.into(), g_ChrCheckLineFmt.into(), name.into(), file.into(), line.into()]);
            }
        }
    }
}

pub fn func_0010ae48(_c: &mut Ctx) {}

pub fn ch_enable_set_texture(c: &mut Ctx, v: i32) -> i32 {
    let old = c.i8(g_ChrEnableTexture);
    c.set_u8(g_ChrEnableTexture, (v & 1) as u8);
    if v != old as i32 && c.i8(ffx_debugmode) != 0 {
        call::<()>(c, FUNC_2035A80, &[]);
    }
    old as i32
}

pub fn ch_enable_get_texture(c: &mut Ctx) -> i8 {
    c.i8(g_ChrEnableTexture)
}

pub fn ch_sys_set_switch7d8(c: &mut Ctx, v: i32) -> i8 {
    let old = c.i8(D_00303690);
    c.set_u8(D_00303690, (v & 1) as u8);
    old
}

pub fn ch_sys_toggle_switch7d8(c: &mut Ctx) {
    let v = c.i8(D_00303690) as i32;
    c.set_u8(D_00303690, ((v + 1) & 1) as u8);
}

pub fn ch_init_circle_table(c: &mut Ctx) {
    for i in 0..13u32 {
        let k = fmul(3.141592, 2.0);
        let a = fdiv(fmul(i as f32, k), 12.0);
        let cs = call::<f32>(c, F_cosf, &[a.into()]);
        c.set_float(g_ChrCircleCos + i * 4, cs);
        let sn = call::<f32>(c, F_sinf, &[a.into()]);
        c.set_float(g_ChrCircleSin + i * 4, sn);
    }
}

pub fn ch_shadow_set_height(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::SHADOW_HEIGHT, v);
}

pub fn ch_shadow_build_circle_packet(c: &mut Ctx, mat: u32, pkt0: u32, r: f32, alpha: f32, y: f32) -> u32 {
    with_stack(c, 0x1b0, |c, b| {
        let center = b;
        let ring = b + 0xb0;
        let orig = pkt0;
        let mut pkt = pkt0;
        for i in 0..13u32 {
            let vp = ring + i * 16;
            let cs = c.float(g_ChrCircleCos + i * 4);
            c.set_float(vp, fmul(cs, r));
            c.set_float(vp + 4, y);
            let sn = c.float(g_ChrCircleSin + i * 4);
            c.set_float(vp + 8, fmul(sn, r));
            c.set_float(vp + 12, 1.0);
        }
        c.set_long(pkt + shadow::Q0, 0); /* the original clears the tag before publishing the packet */
        c.set_word(g_ChrShadowPacketHead, pkt);
        c.set_long(pkt + shadow::Q0, 0x0126_c000_0000_8001);
        c.set_long(pkt + shadow::Q8, 0x4444_4444_4444_4e4e);
        pkt += shadow::SIZE;
        c.set_word(pkt + shadow::W8, 0);
        c.set_u8(pkt + shadow::B, 0);
        c.set_u8(pkt + shadow::G, 0);
        c.set_u8(pkt + shadow::R, 0);
        let a = ftoi(fmul(alpha, 104.0));
        c.set_u8(pkt + shadow::A, a as u8);
        c.set_long(pkt + shadow::Q8, 1);
        pkt += shadow::SIZE;
        c.set_float(center, 0.0);
        c.set_float(center + 4, y);
        c.set_float(center + 8, 0.0);
        c.set_float(center + 12, 1.0);
        call::<()>(c, F_sceVu0RotTransPers, &[pkt.into(), mat.into(), center.into(), 0i32.into()]);
        if c.int(pkt + shadow::W0) < 0x6e70 {
            return orig;
        }
        if c.int(pkt + shadow::W0) > 0x9190 {
            return orig;
        }
        if c.int(pkt + shadow::W4) < 0x71c0 {
            return orig;
        }
        if c.int(pkt + shadow::W4) > 0x8e40 {
            return orig;
        }
        if c.word(pkt + shadow::W8) > 0x7ff_ffff {
            return orig;
        }
        pkt += shadow::SIZE;
        c.set_word(pkt + shadow::W8, 0);
        c.set_long(pkt + shadow::Q8, 1);
        c.set_u8(pkt + shadow::B, 0);
        c.set_u8(pkt + shadow::G, 0);
        c.set_u8(pkt + shadow::R, 0);
        c.set_u8(pkt + shadow::A, 0);
        pkt += shadow::SIZE;
        let mut clipped = 0i32;
        for i in 0..13u32 {
            call::<()>(c, F_sceVu0RotTransPers, &[pkt.into(), mat.into(), (ring + i * 16).into(), 0i32.into()]);
            c.set_word(pkt + shadow::WC, 0);
            if c.int(pkt + shadow::W0) < 0x6e70 {
                c.set_word(pkt + shadow::W0, 0x6e70);
            } else if c.int(pkt + shadow::W0) > 0x9190 {
                c.set_word(pkt + shadow::W0, 0x9190);
            }
            if c.int(pkt + shadow::W4) < 0x71c0 {
                c.set_word(pkt + shadow::W4, 0x71c0);
            } else if c.int(pkt + shadow::W4) > 0x8e40 {
                c.set_word(pkt + shadow::W4, 0x8e40);
            }
            if c.word(pkt + shadow::W8) > 0x7ff_ffff {
                clipped = 1;
                let wc = c.word(pkt + shadow::WC) | 0x8000;
                c.set_word(pkt + shadow::WC, wc);
            } else if clipped != 0 {
                clipped = 0;
                let wc = c.word(pkt + shadow::WC) | 0x8000;
                c.set_word(pkt + shadow::WC, wc);
            }
            pkt += shadow::SIZE;
        }
        pkt
    })
}

pub fn ch_draw_single_shadow(c: &mut Ctx, chr: u32, _unused: u32, pkt: u32) -> u32 {
    with_stack(c, 0x110, |c, f| {
        let m = f + 0x10;
        call::<()>(c, F_sceVu0UnitMatrix, &[m.into()]);
        let v = c.float(chr + chr::NORMAL);
        c.set_float(m + 4, v);
        let v = c.float(chr + chr::NORMAL + 4);
        c.set_float(m + 20, v);
        let v = c.float(chr + chr::NORMAL + 8);
        c.set_float(m + 36, v);
        let v = c.float(chr + chr::BOTTOM);
        c.set_float(m + 48, v);
        let v = c.float(chr + chr::GROUND_Y);
        c.set_float(m + 52, v);
        let v = c.float(chr + chr::BOTTOM + 8);
        c.set_float(m + 56, v);
        let matrix = chr + chr::MATRIX120;
        call::<()>(c, F_sceVu0MulMatrix, &[matrix.into(), g_ChrWorldToScreen.into(), m.into()]);
        let thickness = c.float(chr + chr::THICKNESS);
        let mut radius = ((thickness as f64) * 1.3) as f32;
        let id = c.u16(chr + chr::ID);
        if id == 7 || id == 0x6b {
            radius = 3.9;
        }
        let alpha = tween_cur(c, chr, tween::ALPHA);
        let y = c.float(chr + chr::SHADOW_HEIGHT);
        ch_shadow_build_circle_packet(c, matrix, pkt, radius, alpha, y)
    })
}

pub fn ch_set_draw_icon(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrDrawIcon, (v & 1) as u8);
}

pub fn ch_get_draw_icon(c: &mut Ctx) -> i8 {
    c.i8(g_ChrDrawIcon)
}

pub fn ch_set_draw_icon2(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrDrawIcon2, (v & 1) as u8);
}

pub fn ch_get_draw_icon2(c: &mut Ctx) -> i8 {
    c.i8(g_ChrDrawIcon2)
}

pub fn ch_calc_screen_bounds(c: &mut Ctx, chr: u32, m: u32) -> i32 {
    with_stack(c, 0x70, |c, b| {
        let tmp = b + 0x60;
        let mut min_y: i32 = 0x11c80;
        let mut min_x: i32 = 0x12320;
        let mut min_z: u32 = 0x7fff_ffff;
        let mut max_x: i32 = 0xffff_2320u32 as i32;
        let mut max_y: i32 = 0xffff_1c80u32 as i32;
        let mut idx = g_ChrScreenBoundOptpos;
        for i in 0..6u32 {
            let k = c.i8(idx);
            call::<()>(c, F_Ch_OptposGet, &[chr.into(), k.into(), tmp.into()]);
            let p = b + i * 16;
            call::<()>(c, F_sceVu0RotTransPers, &[p.into(), m.into(), tmp.into(), 0i32.into()]);
            idx += 1;
            let x = c.int(p);
            let y = c.int(p + 4);
            let z = c.word(p + 8);
            if x < min_x {
                min_x = x;
            }
            if x > max_x {
                max_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if y > max_y {
                max_y = y;
            }
            if z < min_z {
                min_z = z;
            }
        }
        let dx = max_x.wrapping_sub(min_x);
        let mut dy = max_y.wrapping_sub(min_y);
        if dy < dx {
            dy = dx;
        }
        let d = dy;
        c.set_word(chr + chr::DRAW_ORDER_Z, min_z);
        c.set_float(chr + chr::SCREEN_SIZE, d as f32);
        let vis: u64 = if max_x <= 0x918f && min_x >= 0x6e71 && max_y <= 0x8e3f && min_y >= 0x71c1 { 1 } else { 0 };
        let raw = c.long(chr + chr::FLAGS);
        c.set_long(chr + chr::FLAGS, (raw & 0xffff_ffff_efff_ffff) | (vis << 28));
        if max_x < 0x6e70 {
            return 6;
        }
        if min_x > 0x9190 {
            return 5;
        }
        if max_y < 0x71c0 {
            return 4;
        }
        if min_y > 0x8e40 {
            return 3;
        }
        if min_z > 0x800_0000 { 2 } else { 0 }
    })
}

pub fn ch_cull_by_distance(c: &mut Ctx, chr: u32) -> i32 {
    let hf = c.u8(chr + chr::HIDE_FLAGS) & 0xd7;
    c.set_u8(chr + chr::HIDE_FLAGS, hf);
    let raw = c.long(chr + chr::FLAGS);
    c.set_long(chr + chr::FLAGS, raw & 0xffff_ffff_efff_ffff);
    with_stack(c, 0x20, |c, b| {
        let cam = b;
        let out = b + 0x10;
        let vx0 = c.float(chr + chr::BOTTOM);
        let vy0 = c.float(chr + chr::BOTTOM + 4);
        let vz0 = c.float(chr + chr::BOTTOM + 8);
        call::<()>(c, F_MsCameraGetPosNow, &[1i32.into(), cam.into()]);
        let cx = c.float(cam);
        let cy = c.float(cam + 4);
        let cz = c.float(cam + 8);
        let vx = fsub(vx0, cx);
        let vy = fsub(vy0, cy);
        let vz = fsub(vz0, cz);
        let sq = fadd(fadd(fmul(vx, vx), fmul(vy, vy)), fmul(vz, vz));
        let d = call::<f32>(c, F_sqrtf, &[sq.into()]);
        c.set_float(chr + chr::CAMERA_DISTANCE, d);
        if c.i8(chr + chr::HIDE_FLAGS) != 0 {
            return 1;
        }
        let r = ch_calc_screen_bounds(c, chr, g_ChrWorldToScreen);
        call::<()>(c, F_sceVu0RotTransPers, &[out.into(), g_ChrWorldToScreen.into(), (chr + chr::BOTTOM).into(), 0i32.into()]);
        let z2 = c.word(out + 8);
        c.set_word(chr + chr::DRAW_ORDER_Z, z2);
        if flags_bit(c, chr, 11) != 0 {
            if r != 0 {
                let h = c.u8(chr + chr::HIDE_FLAGS) | 0x8;
                c.set_u8(chr + chr::HIDE_FLAGS, h);
                return 1;
            }
            let clip = c.float(chr + chr::CLIP_Z);
            if flt(clip, d) {
                let h = c.u8(chr + chr::HIDE_FLAGS) | 0x20;
                c.set_u8(chr + chr::HIDE_FLAGS, h);
                return 1;
            }
        }
        0
    })
}

pub fn ch_texture_set_tex0(c: &mut Ctx, chr: u32) {
    let base = c.word(chr + chr::TEXTURE_LINKS);
    c.set_word(g_ChrCurTextureLinks, base);
    if base == 0 {
        return;
    }
    let mut i: i32 = 0;
    while i < c.int(chr + chr::TEXTURE_LINK_COUNT) {
        let el = base.wrapping_add((i as u32).wrapping_mul(tex_info::SIZE));
        let image = c.u16(el + tex_info::IMAGE_INDEX) as u32;
        let images = c.word(chr + chr::IMAGE_UPLOADS);
        let tbp = c.u16(images.wrapping_add(image.wrapping_mul(upload::SIZE)) + upload::TBP) as u64;
        let t0 = c.long(el + tex_info::TEX0);
        c.set_long(el + tex_info::TEX0, (t0 & !0x3fff) | (tbp & 0x3fff));
        let clut_index = c.u16(el + tex_info::CLUT_INDEX) as u32;
        let cluts = c.word(chr + chr::CLUT_UPLOADS);
        let cbp = c.u16(cluts.wrapping_add(clut_index.wrapping_mul(upload::SIZE)) + upload::TBP) as u64;
        let t1 = c.long(el + tex_info::TEX0);
        c.set_long(el + tex_info::TEX0, (t1 & !(0x3fffu64 << 37)) | ((cbp & 0x3fff) << 37));
        i += 1;
    }
}

pub fn ch_draw_en_effect(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 13, v);
}

pub fn ch_model_get_matrix(c: &mut Ctx, chr: u32, i: i32, dst: u32) {
    if dst != 0 {
        let e = ent_at(c, chr, i);
        let d = c.word(e + chr_ent::DATA);
        let bone = c.u16(d + slot_data::BONE_INDEX) as u32;
        let base = slot_base(c, chr, bone);
        call::<()>(c, F_sceVu0MulMatrix, &[dst.into(), (chr + chr::ROOT_MATRIX10).into(), base.into()]);
    }
}

pub fn ch_model_get_base_matrix(c: &mut Ctx, chr: u32, i: i32, dst: u32) -> u32 {
    let e = ent_at(c, chr, i);
    let d = c.word(e + chr_ent::DATA);
    let bone = c.u16(d + slot_data::BONE_INDEX) as u32;
    let p = slot_base(c, chr, bone);
    if dst != 0 {
        call::<()>(c, F_sceVu0CopyMatrix, &[dst.into(), p.into()]);
    }
    p
}

pub fn ch_model_calc_size_effect_packet(c: &mut Ctx, chr: u32, i: i32) -> i32 {
    let e = ent_at(c, chr, i);
    c.set_word(g_ChrCurTextureLinks, 0);
    call::<()>(c, F_Ch_EffectPacketSetPtr, &[0i32.into()]);
    call::<()>(c, F_Ch_EffectPacketCreateMain, &[e.into()]);
    call::<i32>(c, F_Ch_EffectPacketGetSize, &[])
}

pub fn ch_model_create_effect_packet(c: &mut Ctx, chr: u32, index: i32, value: i32) {
    let entry = ent_at(c, chr, index);
    let positions = c.word(entry + chr_ent::POSITIONS);
    let normals = c.word(entry + chr_ent::NORMALS);
    call::<i32>(c, F_sg_setvtex_and_normal, &[positions.into(), normals.into()]);
    let links = if c.i8(g_ChrEnableTexture) != 0 { c.word(chr + chr::TEXTURE_LINKS) } else { 0 };
    c.set_word(g_ChrCurTextureLinks, links);
    ch_texture_set_tex0(c, chr);
    call::<()>(c, F_Ch_EffectPacketSetPtr, &[value.into()]);
    call::<()>(c, F_Ch_EffectPacketCreateMain, &[entry.into()]);
}

pub fn ch_get_nb_model(c: &mut Ctx, chr: u32) -> i32 {
    let hdr_addr = c.word(chr + chr::HDR);
    if (c.u16(hdr_addr + hdr::VERSION) as i32) >= 0x831 {
        return c.u16(hdr_addr + hdr::MODEL_COUNT) as i32;
    }
    0
}

pub fn ch_get_nb_elem(c: &mut Ctx, chr: u32) -> u16 {
    let hdr_addr = c.word(chr + chr::HDR);
    c.u16(hdr_addr + hdr::BONE_COUNT)
}

pub fn ch_packet_get_local_light_matrix_ptr(_c: &mut Ctx) -> u32 {
    g_ChrPacketLocalLightMatrix
}

pub fn func_0010b968(c: &mut Ctx, v: i32) {
    c.set_int(D_003036A0, v);
}

pub fn ch_effect_packet_add_ref_tag(c: &mut Ctx, _unused: u32, p: u32) -> u32 {
    c.set_word(p + pkt::TAG, 0x3000_0008);
    let buffer = call::<u32>(c, F_Ch_EffectPacketGetBuffer, &[]);
    c.set_word(p + pkt::ADDRESS, buffer);
    c.set_long(p + pkt::VIF, 0);
    p.wrapping_add(pkt::SIZE)
}

pub fn ch_texture_anim_set_enable(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 40, v);
}

pub fn sg_gui_set_texture_anim(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrTextureAnimOn, v as u8);
}

pub fn sg_gui_get_texture_anim(c: &mut Ctx) -> i8 {
    c.i8(g_ChrTextureAnimOn)
}

pub fn chr_range_class(_c: &mut Ctx, a: i32, b: i32, cc: i32, dd: i32) -> i32 {
    if a == b {
        return 1;
    }
    if a < b {
        if cc >= a && cc < b {
            return 2;
        }
        if dd >= a && dd < b {
            return 4;
        }
    } else {
        if cc >= a || cc < b {
            return 3;
        }
        if dd >= a || dd < b {
            return 5;
        }
    }
    0
}

pub fn ch_texture_upload_dynamic(c: &mut Ctx, chr: u32, pkt_in: u32) -> u32 {
    let mut pkt_addr = pkt_in;
    if c.i8(g_ChrEnableTexture) == 0 {
        c.set_word(g_ChrCurTextureLinks, 0);
        return pkt_addr;
    }
    let links = c.word(chr + chr::TEXTURE_LINKS);
    c.set_word(g_ChrCurTextureLinks, links);
    if links != 0 {
        let mut t = c.word(chr + chr::CLUT_UPLOADS);
        let mut first: i32 = -1;
        let mut prev_start = c.int(g_ChrClutPrevStart);
        let mut need_flush: i32 = 1;
        let mut prev_end = c.int(g_ChrClutPrevEnd);
        let mut last_end: i32 = 0;
        let mut i: i32 = 0;
        while i < c.i16(chr + chr::CLUT_COUNT) as i32 {
            if c.i16(t + upload::FIXED_BASE) as i32 == -1 {
                let size = c.u16(t + upload::BLOCKS) as i32;
                if c.int(g_ChrClutVramCursor).wrapping_add(size) > c.int(g_ChrClutVramLimit) {
                    let base = c.int(g_ChrClutVramBase);
                    c.set_int(g_ChrClutVramCursor, base);
                }
                let cur = c.int(g_ChrClutVramCursor);
                if chr_range_class(c, prev_start, prev_end, cur, cur.wrapping_add(size)) != 0 && need_flush != 0 {
                    pkt_addr = call::<u32>(c, F_Ch_PacketAppendFlush, &[pkt_addr.into()]);
                    need_flush = 0;
                }
                if first == -1 {
                    first = c.int(g_ChrClutVramCursor);
                }
                let tp = t;
                let sz = c.u16(t + upload::BLOCKS) as i32;
                let tbp = c.int(g_ChrClutVramCursor) as u16;
                let next = c.int(g_ChrClutVramCursor).wrapping_add(sz);
                c.set_u16(t + upload::TBP, tbp);
                c.set_int(g_ChrClutVramCursor, next);
                call::<()>(c, F_Sg_GsloadSetBase, &[tp.into()]);
                pkt_addr = call::<u32>(c, F_Ch_TextureUploadPktWrite, &[pkt_addr.into(), t.into()]);
                pkt_addr = tex_data_dma(c, t, pkt_addr);
            }
            i += 1;
            t = t.wrapping_add(upload::SIZE);
        }
        i = 0;
        c.set_int(g_ChrClutPrevStart, first);
        let clut_end = c.int(g_ChrClutVramCursor);
        c.set_int(g_ChrClutPrevEnd, clut_end);

        need_flush = 1;
        t = c.word(chr + chr::IMAGE_UPLOADS);
        prev_start = c.int(g_ChrImagePrevStart);
        first = -1;
        prev_end = c.int(g_ChrImagePrevEnd);
        while i < c.i16(chr + chr::IMAGE_COUNT) as i32 {
            if c.i16(t + upload::FIXED_BASE) as i32 == -1 {
                let size = c.u16(t + upload::BLOCKS) as i32;
                if c.int(g_ChrTexDynCursor).wrapping_add(size) > c.int(g_ChrTexDynLimit) {
                    let base = c.int(g_ChrTexDynBase);
                    c.set_int(g_ChrTexDynCursor, base);
                }
                let cur = c.int(g_ChrTexDynCursor);
                if chr_range_class(c, prev_start, prev_end, cur, cur.wrapping_add(size)) != 0 && need_flush != 0 {
                    pkt_addr = call::<u32>(c, F_Ch_PacketAppendFlush, &[pkt_addr.into()]);
                    need_flush = 0;
                }
                let sz = c.u16(t + upload::BLOCKS) as i32;
                let cur = c.int(g_ChrTexDynCursor);
                let tbp = c.int(g_ChrTexDynCursor) as u16;
                if first == -1 {
                    first = cur;
                }
                let next = cur.wrapping_add(sz);
                c.set_u16(t + upload::TBP, tbp);
                last_end = cur.wrapping_add(sz);
                c.set_int(g_ChrTexDynCursor, next);
                call::<()>(c, F_Sg_GsloadSetBase, &[t.into()]);
                if c.word(t + upload::DATA) != 0 {
                    pkt_addr = call::<u32>(c, F_Ch_TextureUploadPktWrite, &[pkt_addr.into(), t.into()]);
                    pkt_addr = tex_data_dma(c, t, pkt_addr);
                }
            }
            i += 1;
            t = t.wrapping_add(upload::SIZE);
        }
        c.set_int(g_ChrImagePrevEnd, last_end);
        c.set_int(g_ChrImagePrevStart, first);
        let anim = c.word(chr + chr::TEXTURE_ANIM);
        if anim != 0 && flags_bit(c, chr, 40) != 0 && c.i8(g_ChrTextureAnimOn) != 0 {
            let anim_slot = c.int(chr + chr::TEXTURE_ANIM_SLOT);
            pkt_addr = call::<u32>(c, F_chr_texanim_draw, &[anim_slot.into(), pkt_addr.into(), first.into()]);
        }
        call::<()>(c, F_FlushCache, &[0i32.into()]);
    }
    pkt_addr
}

pub fn ch_texture_get_fixed_uploaded(c: &mut Ctx) -> i8 {
    c.i8(g_ChrTexFixedUploaded)
}

pub fn ch_texture_upload_fixed(c: &mut Ctx, chr: u32, pkt_in: u32) -> u32 {
    let mut pkt_addr = pkt_in;
    if c.i8(g_ChrEnableTexture) == 0 {
        c.set_word(g_ChrCurTextureLinks, 0);
        return pkt_addr;
    }
    let links = c.word(chr + chr::TEXTURE_LINKS);
    c.set_word(g_ChrCurTextureLinks, links);
    if links != 0 {
        call::<i32>(c, F_Ch_TextureSetImageBase, &[chr.into(), 1i32.into(), 0x3400i32.into()]);
        c.set_u8(g_ChrTexFixedUploaded, 1);
        let mut t = c.word(chr + chr::IMAGE_UPLOADS);
        let mut i: i32 = 0;
        while i < c.i16(chr + chr::IMAGE_COUNT) as i32 {
            if c.i16(t + upload::FIXED_BASE) as i32 != -1 {
                let fixed = c.i16(t + upload::FIXED_BASE) as u16;
                c.set_u16(t + upload::TBP, fixed);
                call::<()>(c, F_Sg_GsloadSetBase, &[t.into()]);
                if c.word(t + upload::DATA) != 0 {
                    c.set_word(pkt_addr + pkt::TAG, 0x3000_0006);
                    c.set_word(pkt_addr + pkt::ADDRESS, t);
                    c.set_long(pkt_addr + pkt::VIF, 0);
                    pkt_addr = pkt_addr.wrapping_add(pkt::SIZE);
                    pkt_addr = tex_data_dma(c, t, pkt_addr);
                }
            }
            i += 1;
            t = t.wrapping_add(upload::SIZE);
        }
        call::<()>(c, F_FlushCache, &[0i32.into()]);
    }
    pkt_addr
}

pub fn ch_calc_height(c: &mut Ctx, chr: u32) {
    let mut max_y: f32 = 0.0;
    let mut i: i32 = 0;
    while i < c.u16(c.word(chr + chr::HDR) + hdr::MODEL_COUNT) as i32 {
        let e = ent_at(c, chr, i);
        let mut j: i32 = 0;
        while j < c.u16(c.word(e + chr_ent::DATA) + slot_data::VERTEX_COUNT) as i32 {
            let positions = c.word(e + chr_ent::POSITIONS);
            let y = c.float(positions.wrapping_add((j as u32).wrapping_mul(16)) + 4);
            max_y = if flt(max_y, y) { y } else { max_y };
            j += 1;
        }
        i += 1;
    }
    max_y = fdiv(max_y, 1000.0);
    c.set_float(chr + chr::OFFSET_Y, -max_y);
}

pub fn ch_draw_set_cull(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 19, v);
}

pub fn ch_set_enable_cloth_system(c: &mut Ctx, v: i8) {
    c.set_u8(EnableClothSystem, v as u8);
}

pub fn ch_get_enable_cloth_system(c: &mut Ctx) -> i8 {
    c.i8(EnableClothSystem)
}

pub fn ch_engine_set_fast(_c: &mut Ctx) {}

pub fn ch_draw_set_para_edit(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrDrawParaEdit, v as u8);
}

pub fn ch_draw_get_para_edit(c: &mut Ctx) -> i8 {
    c.i8(g_ChrDrawParaEdit)
}

pub fn ch_draw_set_fource_spec(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrDrawFourceSpec, v as u8);
}

pub fn ch_draw_get_fource_spec(c: &mut Ctx) -> i8 {
    c.i8(g_ChrDrawFourceSpec)
}

pub fn ch_draw_set_disable_spec(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrDrawDisableSpec, v as u8);
}

pub fn ch_draw_get_disable_spec(c: &mut Ctx) -> i8 {
    c.i8(g_ChrDrawDisableSpec)
}

pub fn ch_draw_get_shadow_mode(c: &mut Ctx) -> u8 {
    c.u8(g_ChrShadowMode)
}

pub fn ch_draw_get_shadow_semi(c: &mut Ctx) -> u8 {
    c.u8(g_ChrShadowSemi)
}

pub fn ch_draw_set_shadow_mode(c: &mut Ctx, v: u8) {
    c.set_u8(g_ChrShadowMode, v);
}

pub fn ch_draw_set_shadow_semi(c: &mut Ctx, v: u8) {
    c.set_u8(g_ChrShadowSemi, v);
}

pub fn ch_draw_set_shadow_color(c: &mut Ctx, a: i8, b: i8, cc: i8) {
    c.set_u8(g_ChrShadowColor, a as u8);
    c.set_u8(g_ChrShadowColorG, b as u8);
    c.set_u8(g_ChrShadowColorB, cc as u8);
}

pub fn ch_draw_get_shadow_color(c: &mut Ctx, a: u32, b: u32, cc: u32) {
    if a != 0 {
        let v = c.u8(g_ChrShadowColor) as i32;
        c.set_int(a, v);
    }
    if b != 0 {
        let v = c.u8(g_ChrShadowColorG) as i32;
        c.set_int(b, v);
    }
    if cc != 0 {
        let v = c.u8(g_ChrShadowColorB) as i32;
        c.set_int(cc, v);
    }
}

pub fn ch_draw_set_shadow_dir(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_ChrShadowDirAngle, a);
    c.set_int(g_ChrShadowDirElev, b);
}

pub fn ch_draw_get_shadow_dir(c: &mut Ctx, a: u32, b: u32) {
    if a != 0 {
        let v = c.int(g_ChrShadowDirAngle);
        c.set_int(a, v);
    }
    if b != 0 {
        let v = c.int(g_ChrShadowDirElev);
        c.set_int(b, v);
    }
}

pub fn ch_set_shadow_dir_h(c: &mut Ctx, chr: u32, v: i32) {
    c.set_int(chr + chr::SHADOW_DIR_H, v);
}

pub fn ch_get_shadow_dir_h(c: &mut Ctx, chr: u32) -> i32 {
    c.int(chr + chr::SHADOW_DIR_H)
}

pub fn ch_draw_calc_shade(c: &mut Ctx, chr: u32, x: u32, y: u32, z: u32) {
    let s = if c.i8(EnableClothSystem) != 0 {
        fmul(tween_cur(c, chr, tween::SHADE_SCALE), tween_cur(c, chr, tween::LINKED_SCALE))
    } else {
        tween_cur(c, chr, tween::SHADE_SCALE)
    };
    let er = c.float(chr + chr::SHADE_EFFECT_R);
    let vx = fmul(fmul(tween_cur(c, chr, tween::SHADE_R), s), er);
    c.set_float(x, vx);
    let eg = c.float(chr + chr::SHADE_EFFECT_R + 4);
    let vy = fmul(fmul(tween_cur(c, chr, tween::SHADE_G), s), eg);
    c.set_float(y, vy);
    let eb = c.float(chr + chr::SHADE_EFFECT_R + 8);
    let vz = fmul(fmul(tween_cur(c, chr, tween::SHADE_B), s), eb);
    c.set_float(z, vz);
}

pub fn ch_draw_get_model_alpha(c: &mut Ctx, chr: u32, i: i32) -> f32 {
    if i == -1 {
        return tween_cur(c, chr, tween::ALPHA);
    }
    let e = ent_at(c, chr, i);
    let ea = c.float(e + chr_ent::ALPHA);
    fmul(ea, tween_cur(c, chr, tween::ALPHA))
}

pub fn ch_draw_set_packet_params(c: &mut Ctx, chr: u32) {
    with_stack(c, 0x1f0, |c, b| {
        let mat0 = b;
        let mat40 = b + 0x40;
        let mat80 = b + 0x80;
        let mat140 = b + 0x140;
        let mat180 = b + 0x180;
        let vec1c0 = b + 0x1c0;
        let shade_x = b + 0x1e0;
        let shade_y = b + 0x1e4;
        let shade_z = b + 0x1e8;

        let shadow_mode = c.u8(g_ChrShadowMode);
        let mut mode: i32 = if shadow_mode != 0 { shadow_mode as i32 - 1 } else { c.i8(chr + chr::SHADOW_MODE) as i32 };
        let hidden = call::<i32>(c, F_Ch_IsShadowHidden, &[chr.into()]);
        if hidden != 0 {
            mode = 3;
        }
        ch_texture_set_tex0(c, chr);
        let cull = flags_bit(c, chr, 19);
        call::<()>(c, F_Ch_PacketSetCull, &[cull.into()]);
        let tex = ch_enable_get_texture(c);
        call::<()>(c, F_Ch_PacketSetTexture, &[tex.into()]);
        if mode == 2 || mode == 3 {
            call::<()>(c, F_Ch_PacketSetShadow, &[1i32.into()]);
            let p = c.word(chr + chr::PARAM);
            let st = c.u8(p + param::SHADOW_TEXTURE);
            call::<()>(c, F_Ch_PacketSetShadowTexture, &[st.into()]);
            let sr = c.u8(g_ChrShadowColor);
            let sg = c.u8(g_ChrShadowColorG);
            let sb = c.u8(g_ChrShadowColorB);
            call::<()>(c, F_Ch_PacketSetShadowColor, &[sr.into(), sg.into(), sb.into()]);
            let semi = c.u8(g_ChrShadowSemi);
            call::<()>(c, F_Ch_PacketSetShadowSemi, &[semi.into()]);
        } else {
            call::<()>(c, F_Ch_PacketSetShadow, &[0i32.into()]);
        }
        let fource = c.i8(g_ChrDrawFourceSpec);
        call::<()>(c, F_Ch_PacketSetFSpecular, &[fource.into()]);
        let spec: i8 = if c.i8(g_ChrDrawDisableSpec) == 0 { 1 } else { 0 };
        call::<()>(c, F_Ch_PacketSetSpecular, &[spec.into()]);
        if c.i8(g_ChrDrawParaEdit) == 0 {
            let f = tween_cur(c, chr, tween::EFFECT);
            if feq(f, 0.0) {
                call::<()>(c, F_Ch_PacketSetFSpecular, &[0i32.into()]);
                call::<()>(c, F_Ch_PacketSetSpecular, &[0i8.into()]);
            } else {
                let p = c.word(chr + chr::PARAM);
                let size = c.float(p + param::SPEC_SIZE);
                call::<()>(c, F_Ch_PacketSetSpecSize, &[size.into()]);
                let p = c.word(chr + chr::PARAM);
                let coef = c.float(p + param::SPEC_COEFFICIENT);
                call::<()>(c, F_Ch_PacketSetSpecCoefficient, &[coef.into()]);
                let p = c.word(chr + chr::PARAM);
                let r = c.u8(p + param::SPEC_R) as f32;
                let sr = ftoi(fmul(r, f));
                let p = c.word(chr + chr::PARAM);
                let g = c.u8(p + param::SPEC_G) as f32;
                let sg = ftoi(fmul(g, f));
                let p = c.word(chr + chr::PARAM);
                let bl = c.u8(p + param::SPEC_B) as f32;
                let sb = ftoi(fmul(bl, f));
                let p = c.word(chr + chr::PARAM);
                let sa = c.u8(p + param::SPEC_A);
                call::<()>(c, F_Ch_PacketSetSpecColor, &[sr.into(), sg.into(), sb.into(), sa.into()]);
            }
        }
        call::<()>(c, F_Sg_LightSetChr, &[chr.into()]);
        let cam_mat = call::<u32>(c, F_Sg_LightGetNormalMatrixPtr, &[]);
        ch_draw_calc_shade(c, chr, shade_x, shade_y, shade_z);
        let sx = c.float(shade_x);
        let sy = c.float(shade_y);
        let sz = c.float(shade_z);
        call::<()>(c, F_Ch_EffectSetColor, &[sx.into(), sy.into(), sz.into()]);
        let hdr_addr = c.word(chr + chr::HDR);
        let materials = c.word(hdr_addr + hdr::MATERIALS);
        call::<()>(c, F_Ch_PacketSetName, &[materials.into()]);
        let clip_mode = ((c.long(chr + chr::FLAGS) >> 35) & 1) as i32;
        call::<()>(c, F_Sg_CalcViewClipMatrix, &[mat180.into(), clip_mode.into()]);
        let screen = call::<u32>(c, F_Ch_SysGetScreenMatrixPtr, &[]);
        call::<()>(c, F_sceVu0MulMatrix, &[mat140.into(), mat180.into(), screen.into()]);
        if mode == 2 || mode == 3 {
            if mode == 2 {
                c.set_float(vec1c0 + 8, 0.0);
                c.set_float(vec1c0 + 4, -1.0);
                c.set_float(vec1c0, 0.0);
            } else {
                let dir_h = c.int(chr + chr::SHADOW_DIR_H);
                let angle = if dir_h != 0 { dir_h } else { c.int(g_ChrShadowDirAngle) };
                let elev = c.int(g_ChrShadowDirElev);
                call::<()>(c, F_Sg_CreateVectorFromHV, &[vec1c0.into(), (angle as f32).into(), (elev as f32).into()]);
            }
            c.set_float(vec1c0 + 12, 1.0);
            call::<()>(
                c,
                F_sceVu0DropShadowMatrix,
                &[mat80.into(), vec1c0.into(), 0.0f32.into(), (-3.0f32).into(), 0.0f32.into(), 0i32.into()],
            );
        }
        let alpha = tween_cur(c, chr, tween::ALPHA);
        let mut i: i32 = 0;
        while i < c.u16(c.word(chr + chr::HDR) + hdr::MODEL_COUNT) as i32 {
            let ent = ent_at(c, chr, i);
            let hidden_ent = c.i8(ent + chr_ent::HIDDEN);
            let ea = c.float(ent + chr_ent::ALPHA);
            if hidden_ent == 0 && !feq(ea, 0.0) {
                call::<()>(c, F_Ch_EffectSetAlpha, &[fmul(ea, alpha).into()]);
                let data = c.word(ent + chr_ent::DATA);
                let bone = c.u16(data + slot_data::BONE_INDEX) as u32;
                let base = slot_base(c, chr, bone);
                call::<()>(c, F_sceVu0MulMatrix, &[mat0.into(), (chr + chr::ROOT_MATRIX50).into(), base.into()]);
                call::<()>(c, F_sceVu0MulMatrix, &[g_ChrPacketLocalLightMatrix.into(), cam_mat.into(), mat0.into()]);
                let data = c.word(ent + chr_ent::DATA);
                let bone = c.u16(data + slot_data::BONE_INDEX) as u32;
                let base = slot_base(c, chr, bone);
                call::<()>(c, F_sceVu0MulMatrix, &[g_ChrPacketLocalWorldMatrix.into(), (chr + chr::ROOT_MATRIX10).into(), base.into()]);
                call::<()>(c, F_sceVu0MulMatrix, &[g_ChrPacketLocalClipMatrix.into(), mat140.into(), g_ChrPacketLocalWorldMatrix.into()]);
                call::<()>(c, F_sceVu0MulMatrix, &[g_ChrPacketLocalScreenMatrix.into(), g_ChrWorldToScreen.into(), g_ChrPacketLocalWorldMatrix.into()]);
                if ((mode - 2) as u32) < 2 {
                    call::<()>(c, F_sceVu0MulMatrix, &[mat40.into(), mat80.into(), g_ChrPacketLocalWorldMatrix.into()]);
                    call::<()>(c, F_sceVu0MulMatrix, &[g_ChrPacketShadowScreenMatrix.into(), g_ChrWorldToScreen.into(), mat40.into()]);
                    call::<()>(c, F_sceVu0MulMatrix, &[g_ChrPacketShadowClipMatrix.into(), mat140.into(), mat40.into()]);
                }
                call::<u32>(c, F_Ch_CreateVu1Packet, &[ent.into()]);
            }
            i += 1;
        }
    });
}

pub fn ch_draw_icons(c: &mut Ctx, chr: u32) {
    if c.i8(g_ChrDrawIcon) != 0 {
        call::<()>(c, F_Sg_DbColor8, &[4i32.into()]);
        call::<()>(c, F_Sg_DbLine, &[]);
        call::<()>(c, F_Sg_DbVertex, &[(chr + chr::TOP).into()]);
        call::<()>(c, F_Sg_DbVertex, &[(chr + chr::BOTTOM).into()]);
        call::<()>(c, F_Sg_DbColor8, &[6i32.into()]);
        let radius = c.float(chr + chr::COLLISION_RADIUS);
        call::<()>(c, F_Sg_DbCircle, &[(chr + chr::TOP).into(), radius.into()]);
        with_stack(c, 16, |c, tmp| {
            copy16(c, tmp, chr + chr::BOTTOM);
            let gy = c.float(chr + chr::GROUND_Y);
            c.set_float(tmp + 4, gy);
            let radius = c.float(chr + chr::COLLISION_RADIUS);
            call::<()>(c, F_Sg_DbCircle, &[tmp.into(), radius.into()]);
        });
    }
}

pub fn ch_draw_init_all(c: &mut Ctx) {
    ch_enable_set_texture(c, 1);
    call::<()>(c, F_Ch_GuiSetCalcNormAll, &[0i32.into()]);
    ch_init_circle_table(c);
}

pub fn ch_compare_draw_order(c: &mut Ctx, a: u32, b: u32) -> i32 {
    let ca = c.word(a);
    let za = c.int(ca + chr::DRAW_ORDER_Z);
    let cb = c.word(b);
    let zb = c.int(cb + chr::DRAW_ORDER_Z);
    za.wrapping_sub(zb)
}

pub fn ch_sys_draw_set_situation(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrDrawSituation, v as u8);
}

pub fn ch_draw_set_situation(c: &mut Ctx, chr: u32, v: i8) {
    c.set_u8(chr + chr::DRAW_SITUATION, v as u8);
}

pub fn ch_draw_shadow(c: &mut Ctx, use_spad: i32) {
    let (mut base, mut pkt_addr) = if use_spad != 0 {
        let b = call::<u32>(c, F_Sg_GetSpadPtr, &[]);
        (b, b.wrapping_add(5 * shadow::SIZE))
    } else {
        let b = call::<u32>(c, F_Sg_PacketGetPtr, &[]);
        (b, b.wrapping_add(4 * shadow::SIZE))
    };
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        let cur = p;
        p = p.wrapping_add(chr::SIZE);
        if c.i8(cur + chr::ACTIVE) == 0 {
            continue;
        }
        if flags_bit(c, cur, 36) == 0 {
            continue;
        }
        let hidden = call::<i32>(c, F_Ch_IsShadowHidden, &[cur.into()]);
        if hidden != 0 {
            continue;
        }
        let v = c.i8(cur + chr::MOTION_TYPE) as i32;
        if v == 2 {
            continue;
        }
        if v != 3 {
            let shadow_mode = c.u8(g_ChrShadowMode);
            let mode = if shadow_mode != 0 { shadow_mode as i32 - 1 } else { c.i8(cur + chr::SHADOW_MODE) as i32 };
            if mode == 3 {
                continue;
            }
            if mode == 1 {
                pkt_addr = ch_draw_single_shadow(c, cur, cur + chr::MATRIX120, pkt_addr);
            }
        }
    }
    let qwc = (pkt_addr.wrapping_sub(base) as i32) / 16;
    if use_spad != 0 {
        if qwc >= 6 {
            c.set_long(base + shadow::Q8, 0);
            c.set_long(base + shadow::Q0, ((qwc - 1) as u64) | 0x1000_0000);
            base = base.wrapping_add(shadow::SIZE);
            c.set_long(base + shadow::Q0, 0);
            c.set_word(base + shadow::W8, 0x1100_0000);
            c.set_word(base + shadow::WC, ((qwc - 2) as u32) | 0x5000_0000);
            base = base.wrapping_add(shadow::SIZE);
            c.set_long(base + shadow::Q0, 0x2000_0000_0000_8001);
            c.set_long(base + shadow::Q8, 0xeeee);
            base = base.wrapping_add(shadow::SIZE);
            c.set_long(base + shadow::Q0, 0x46);
            c.set_long(base + shadow::Q8, 0x43);
            base = base.wrapping_add(shadow::SIZE);
            c.set_long(base + shadow::Q0, 0x5_1001);
            c.set_long(base + shadow::Q8, 0x48);
            call::<u32>(c, F_SendSpadToMFIFO, &[pkt_addr.into()]);
        }
    } else if qwc >= 5 {
        c.set_long(base + shadow::Q8, 0);
        c.set_long(base + shadow::Q0, ((qwc - 1) as u64) | 0x7000_0000);
        base = base.wrapping_add(shadow::SIZE);
        c.set_long(base + shadow::Q0, 0x2000_0000_0000_8001);
        c.set_long(base + shadow::Q8, 0xeeee);
        base = base.wrapping_add(shadow::SIZE);
        c.set_long(base + shadow::Q0, 0x46);
        c.set_long(base + shadow::Q8, 0x43);
        base = base.wrapping_add(shadow::SIZE);
        c.set_long(base + shadow::Q0, 0x5_1001);
        c.set_long(base + shadow::Q8, 0x48);
        base = base.wrapping_add(shadow::SIZE);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let ch1 = c.word(dmaGif);
        call::<i32>(c, F_sceDmaSync, &[ch1.into(), 0i32.into(), 0i32.into()]);
        let ch2 = c.word(dmaGif);
        call::<()>(c, F_sceDmaSend, &[ch2.into(), base.wrapping_sub(4 * shadow::SIZE).into()]);
        let ch3 = c.word(dmaGif);
        call::<i32>(c, F_sceDmaSync, &[ch3.into(), 0i32.into(), 0i32.into()]);
    }
}

game! {
    F_Ch_Check => ch_check(u32, i32);
    F_func_0010AE48 => func_0010ae48();
    F_Ch_EnableSetTexture => ch_enable_set_texture(i32) -> i32;
    F_Ch_EnableGetTexture => ch_enable_get_texture() -> i8;
    F_Ch_SysSetSwitch7d8 => ch_sys_set_switch7d8(i32) -> i8;
    F_Ch_SysToggleSwitch7d8 => ch_sys_toggle_switch7d8();
    F_Ch_InitCircleTable => ch_init_circle_table();
    F_Ch_ShadowSetHeight => ch_shadow_set_height(u32, f32);
    F_Ch_ShadowBuildCirclePacket => ch_shadow_build_circle_packet(u32, u32, f32, f32, f32) -> u32;
    F_Ch_DrawSingleShadow => ch_draw_single_shadow(u32, u32, u32) -> u32;
    F_Ch_SetDrawIcon => ch_set_draw_icon(i32);
    F_Ch_GetDrawIcon => ch_get_draw_icon() -> i8;
    F_Ch_SetDrawIcon2 => ch_set_draw_icon2(i32);
    F_Ch_GetDrawIcon2 => ch_get_draw_icon2() -> i8;
    F_Ch_CalcScreenBounds => ch_calc_screen_bounds(u32, u32) -> i32;
    F_Ch_CullByDistance => ch_cull_by_distance(u32) -> i32;
    F_Ch_TextureSetTex0 => ch_texture_set_tex0(u32);
    F_Ch_DrawEnEffect => ch_draw_en_effect(u32, i32);
    F_Ch_ModelGetMatrix => ch_model_get_matrix(u32, i32, u32);
    F_Ch_ModelGetBaseMatrix => ch_model_get_base_matrix(u32, i32, u32) -> u32;
    F_Ch_ModelCalcSizeEffectPacket => ch_model_calc_size_effect_packet(u32, i32) -> i32;
    F_Ch_ModelCreateEffectPacket => ch_model_create_effect_packet(u32, i32, i32);
    F_Ch_GetNbModel => ch_get_nb_model(u32) -> i32;
    F_Ch_GetNbElem => ch_get_nb_elem(u32) -> u16;
    F_Ch_PacketGetLocalLightMatrixPtr => ch_packet_get_local_light_matrix_ptr() -> u32;
    F_func_0010B968 => func_0010b968(i32);
    F_Ch_EffectPacketAddRefTag => ch_effect_packet_add_ref_tag(u32, u32) -> u32;
    F_Ch_TextureAnimSetEnable => ch_texture_anim_set_enable(u32, i32);
    F_Sg_GuiSetTextureAnim => sg_gui_set_texture_anim(i8);
    F_Sg_GuiGetTextureAnim => sg_gui_get_texture_anim() -> i8;
    F_Chr_RangeClass => chr_range_class(i32, i32, i32, i32) -> i32;
    F_Ch_TextureUploadDynamic => ch_texture_upload_dynamic(u32, u32) -> u32;
    F_Ch_TextureGetFixedUploaded => ch_texture_get_fixed_uploaded() -> i8;
    F_Ch_TextureUploadFixed => ch_texture_upload_fixed(u32, u32) -> u32;
    F_Ch_CalcHeight => ch_calc_height(u32);
    F_Ch_DrawSetCull => ch_draw_set_cull(u32, i32);
    F_Ch_SetEnableClothSystem => ch_set_enable_cloth_system(i8);
    F_Ch_GetEnableClothSystem => ch_get_enable_cloth_system() -> i8;
    F_Ch_EngineSetFast => ch_engine_set_fast();
    F_Ch_DrawSetParaEdit => ch_draw_set_para_edit(i8);
    F_Ch_DrawGetParaEdit => ch_draw_get_para_edit() -> i8;
    F_Ch_DrawSetFourceSpec => ch_draw_set_fource_spec(i8);
    F_Ch_DrawGetFourceSpec => ch_draw_get_fource_spec() -> i8;
    F_Ch_DrawSetDisableSpec => ch_draw_set_disable_spec(i8);
    F_Ch_DrawGetDisableSpec => ch_draw_get_disable_spec() -> i8;
    F_Ch_DrawGetShadowMode => ch_draw_get_shadow_mode() -> u8;
    F_Ch_DrawGetShadowSemi => ch_draw_get_shadow_semi() -> u8;
    F_Ch_DrawSetShadowMode => ch_draw_set_shadow_mode(u8);
    F_Ch_DrawSetShadowSemi => ch_draw_set_shadow_semi(u8);
    F_Ch_DrawSetShadowColor => ch_draw_set_shadow_color(i8, i8, i8);
    F_Ch_DrawGetShadowColor => ch_draw_get_shadow_color(u32, u32, u32);
    F_Ch_DrawSetShadowDir => ch_draw_set_shadow_dir(i32, i32);
    F_Ch_DrawGetShadowDir => ch_draw_get_shadow_dir(u32, u32);
    F_Ch_SetShadowDirH => ch_set_shadow_dir_h(u32, i32);
    F_Ch_GetShadowDirH => ch_get_shadow_dir_h(u32) -> i32;
    F_Ch_DrawCalcShade => ch_draw_calc_shade(u32, u32, u32, u32);
    F_Ch_DrawGetModelAlpha => ch_draw_get_model_alpha(u32, i32) -> f32;
    F_Ch_DrawSetPacketParams => ch_draw_set_packet_params(u32);
    F_Ch_DrawIcons => ch_draw_icons(u32);
    F_Ch_DrawInitAll => ch_draw_init_all();
    F_Ch_CompareDrawOrder => ch_compare_draw_order(u32, u32) -> i32;
    F_Ch_SysDrawSetSituation => ch_sys_draw_set_situation(i32);
    F_Ch_DrawSetSituation => ch_draw_set_situation(u32, i8);
    F_Ch_DrawShadow => ch_draw_shadow(i32);
}
