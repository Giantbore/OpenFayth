//! Character draw packets: GS/VIF/GIF setup and shadow, specular and texture state, and the VU1 draw packet builders.
use crate::prelude::*;

/// Data variables without an entry in addr.txt: their address is the one in their name.
const D_0057EB58: u32 = 0x0057EB58;
const D_0057EB74: u32 = 0x0057EB74;

/// Size of one ChrTextureInfo.
const TEXTURE_INFO_SIZE: u32 = 0x20;

/// Writes the two 64-bit halves of a 128-bit packet word.
fn put_q(c: &mut Ctx, p: u32, lo: u64, hi: u64) {
    c.set_long(p, lo);
    c.set_long(p + 8, hi);
}
/// `pkt->d[i] = v`
fn put_d(c: &mut Ctx, p: u32, i: u32, v: u64) {
    c.set_long(p + 8 * i, v);
}
/// `pkt->w[i] = v`
fn put_w(c: &mut Ctx, p: u32, i: u32, v: u32) {
    c.set_word(p + 4 * i, v);
}
/// `pkt->f[i] = v`
fn put_f(c: &mut Ctx, p: u32, i: u32, v: f32) {
    c.set_float(p + 4 * i, v);
}
/// `*(u_long128 *)dst = *(u_long128 *)src`
fn copy16(c: &mut Ctx, dst: u32, src: u32) {
    let lo = c.long(src);
    let hi = c.long(src + 8);
    c.set_long(dst, lo);
    c.set_long(dst + 8, hi);
}
/// Low 64 bits of a GIF tag: NLOOP 0-14, EOP 15, PRE 46, PRIM 47-57, FLG 58-59, NREG 60-63.
fn gif_lo(nloop: u64, eop: u64, pre: u64, prim: u64, flg: u64, nreg: u64) -> u64 {
    (nloop & 0x7FFF) | (eop & 1) << 15 | (pre & 1) << 46 | (prim & 0x7FF) << 47 | (flg & 3) << 58 | (nreg & 0xF) << 60
}
/// High 64 bits of a GIF tag: the 4-bit register numbers REGS0.. from bit 0.
fn gif_hi(regs: &[u64]) -> u64 {
    let mut v = 0u64;
    for (i, r) in regs.iter().enumerate() {
        v |= (r & 0xF) << (4 * i);
    }
    v
}

/// `func_0010EA50`: stores a 32-bit value in D_0057EB58.
pub fn func_0010ea50(c: &mut Ctx, v: i32) {
    c.set_int(D_0057EB58, v);
}

pub fn ch_packet_set_cull(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrPacketCull, v as u8);
}

pub fn ch_packet_set_texture(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrPacketTexture, v as u8);
}

pub fn ch_packet_set_shadow(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrPacketShadow, v as u8);
}

pub fn ch_packet_set_shadow_semi(c: &mut Ctx, v: u8) {
    c.set_u8(g_ChrPacketShadowSemi, v);
}

pub fn ch_packet_set_shadow_color(c: &mut Ctx, r: i32, g: i32, b: i32) {
    c.set_u8(g_ChrPacketShadowColorR, r as u8);
    c.set_u8(g_ChrPacketShadowColorG, g as u8);
    c.set_u8(g_ChrPacketShadowColorB, b as u8);
}

pub fn ch_packet_set_shadow_texture(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrPacketShadowTexture, v as u8);
}

pub fn ch_packet_set_f_specular(c: &mut Ctx, v: i32) {
    c.set_u8(g_ChrPacketFSpecular, v as u8);
}

pub fn ch_packet_set_specular(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrPacketSpecular, v as u8);
}

pub fn ch_packet_set_spec_size(c: &mut Ctx, v: f32) {
    c.set_float(g_ChrPacketSpecSize, v);
}

pub fn ch_packet_set_spec_coefficient(c: &mut Ctx, v: f32) {
    c.set_float(g_ChrPacketSpecCoefficient, v);
}

pub fn ch_packet_set_spec_color(c: &mut Ctx, r: i32, g: i32, b: i32, a: i32) {
    c.set_u8(g_ChrPacketSpecColorR, r as u8);
    c.set_u8(g_ChrPacketSpecColorG, g as u8);
    c.set_u8(g_ChrPacketSpecColorB, b as u8);
    c.set_u8(g_ChrPacketSpecColorA, a as u8);
}

pub fn ch_is_shadow_draw_deferred(c: &mut Ctx) -> i32 {
    let status = call::<i32>(c, F_yiGetRenderStatus, &[]);
    (status >> 14) & 1
}

pub fn ch_packet_set_name(c: &mut Ctx, v: u32) {
    c.set_word(g_ChrPacketMaterialTable, v);
}

pub fn ch_effect_set_alpha(c: &mut Ctx, v: f32) {
    c.set_int(g_ChrEffectAlpha, ftoi(fmul(v, 128.0)));
}

pub fn ch_effect_set_color(c: &mut Ctx, red: f32, green: f32, blue: f32) {
    c.set_float(g_ChrEffectColorR, red);
    c.set_float(g_ChrEffectColorG, green);
    c.set_float(g_ChrEffectColorB, blue);
}

pub fn ch_effect_packet_get_buffer(_c: &mut Ctx) -> u32 {
    g_ChrEffectPacket
}

pub fn ch_effect_toggle_tex_linear(c: &mut Ctx) {
    let v = c.int(g_ChrEffectTexLinear);
    c.set_int(g_ChrEffectTexLinear, v.wrapping_add(1) & 1);
}

pub fn ch_packet_build_draw_setup(c: &mut Ctx, pkt: u32) -> u32 {
    with_stack(c, 16, |c, s| {
        let (f0_addr, f1_addr, f2_addr) = (s, s + 4, s + 8);
        let mut p = pkt;

        put_d(c, p, 1, 0);
        put_d(c, p, 0, 0x1000001A);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0x11000000);
        put_w(c, p, 3, 0x51000008);
        p += 16;

        put_d(c, p, 0, 0x1000000000008007);
        put_d(c, p, 1, 0xE);
        p += 16;

        put_d(c, p, 0, 0x5000F);
        put_d(c, p, 1, 0x47);
        p += 16;

        put_d(c, p, 0, 0x0000008000000068);
        put_d(c, p, 1, 0x42);
        p += 16;

        put_d(c, p, 0, 0);
        put_d(c, p, 1, 0x49);
        p += 16;

        put_d(c, p, 0, 5);
        put_d(c, p, 1, 0x14);
        p += 16;

        put_d(c, p, 1, 0x3F);
        p += 16;

        put_d(c, p, 0, 5);
        put_d(c, p, 1, 0x8);
        let tex = call::<u32>(c, F_Sg_TextureGetSpecular, &[]);
        p += 16;

        let tex0 = c.long(tex + 0x18);
        put_d(c, p, 0, tex0);
        put_d(c, p, 1, 6);
        c.set_long(g_ChrPacketGifTag, 0x1000000000000001);
        let gif1 = if c.i8(g_ChrPacketTexture) != 0 { 0xE } else { 0xF };
        c.set_long(g_ChrPacketGifTag + 8, gif1);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C010027);
        p += 16;
        let (g0, g1) = (c.long(g_ChrPacketGifTag), c.long(g_ChrPacketGifTag + 8));
        put_d(c, p, 0, g0);
        put_d(c, p, 1, g1);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C010213);
        p += 16;
        let (g0, g1) = (c.long(g_ChrPacketGifTag), c.long(g_ChrPacketGifTag + 8));
        put_d(c, p, 0, g0);
        put_d(c, p, 1, g1);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C0100DE);
        p += 16;
        let (g0, g1) = (c.long(g_ChrPacketGifTag), c.long(g_ChrPacketGifTag + 8));
        put_d(c, p, 0, g0);
        put_d(c, p, 1, g1);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C0102CA);
        p += 16;
        let (g0, g1) = (c.long(g_ChrPacketGifTag), c.long(g_ChrPacketGifTag + 8));
        put_d(c, p, 0, g0);
        put_d(c, p, 1, g1);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C010028);
        p += 16;
        let tex0 = c.long(tex + 0x18);
        put_d(c, p, 0, tex0);
        put_d(c, p, 1, 0x16);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C010214);
        p += 16;
        let tex0 = c.long(tex + 0x18);
        put_d(c, p, 0, tex0);
        put_d(c, p, 1, 0x16);
        p += 16;

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C010026);
        call::<()>(c, F_yiGetFogParam, &[f0_addr.into(), f1_addr.into(), f2_addr.into()]);
        p += 16;

        let f0 = c.float(f0_addr);
        let f1 = c.float(f1_addr);
        let f2 = c.float(f2_addr);
        put_f(c, p, 0, -(fdiv(255.0, fsub(f1, f0))));
        put_f(c, p, 1, fsub(255.0, f2));
        put_f(c, p, 2, -f0);
        put_w(c, p, 3, 0);
        p += 16;

        // tag1 is a copy of tag0 before the PRIM changes below.
        let regs = gif_hi(&[2, 1, 4]);
        let tag0 = (gif_lo(0, 0, 1, 0x50 | 4, 0, 3), regs);
        let tag1 = (gif_lo(0, 0, 1, 0x50 | 3, 0, 3), regs);

        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C020024);
        p += 16;

        put_q(c, p, tag0.0, tag0.1);
        p += 16;
        put_q(c, p, tag1.0, tag1.1);
        p + 16
    })
}

pub fn ch_effect_packet_build_setup(c: &mut Ctx, pkt: u32) -> u32 {
    let mut p = pkt;

    put_q(c, p, 0, 0);
    put_w(c, p, 3, 0x51000007);
    p += 16;

    put_d(c, p, 0, 0x6000000000008001);
    put_d(c, p, 1, 0x0EEEEEEE);
    p += 16;

    put_d(c, p, 0, 0x7000F);
    put_d(c, p, 1, 0x48);
    p += 16;

    put_d(c, p, 0, 0x44);
    put_d(c, p, 1, 0x43);
    p += 16;

    put_d(c, p, 0, 0);
    put_d(c, p, 1, 0x49);
    p += 16;

    let linear = if c.int(g_ChrEffectTexLinear) != 0 { 0x25 } else { 0x5 };
    put_d(c, p, 0, linear);
    put_d(c, p, 1, 0x15);
    p += 16;

    put_d(c, p, 0, 0);
    put_d(c, p, 1, 0x9);
    p += 16;

    put_d(c, p, 0, 0x1);
    put_d(c, p, 1, 0x46);
    p + 16
}

pub fn ch_draw_build_setup_packet(c: &mut Ctx, pkt: u32) -> u32 {
    ch_effect_packet_build_setup(c, g_ChrEffectPacket);
    copy16(c, pkt, g_ChrVu1SetupRefTag);
    ch_packet_build_draw_setup(c, pkt + 16)
}

pub fn ch_packet_append_flush(c: &mut Ctx, pkt: u32) -> u32 {
    let mut p = pkt;
    put_d(c, p, 0, 0x10000001);
    put_w(c, p, 2, 0x11000000);
    put_w(c, p, 3, 0x11000000);
    p += 16;
    put_d(c, p, 1, 0x11000000);
    put_d(c, p, 0, 0);
    p + 16
}

pub fn ch_packet_set_material_color(c: &mut Ctx, pkt: u32, idx: i32) -> u32 {
    let table = c.word(g_ChrPacketMaterialTable);
    let p8 = c.word(table.wrapping_add((idx as u32).wrapping_mul(4)));
    let mut p = pkt;

    put_d(c, p, 0, 0x10000002);
    put_w(c, p, 2, 0x10000000);
    put_w(c, p, 3, 0x6C010023);
    p += 16;

    let r = c.float(g_ChrEffectColorR);
    let g = c.float(g_ChrEffectColorG);
    let b = c.float(g_ChrEffectColorB);
    let alpha = c.int(g_ChrEffectAlpha) as f32;
    let f0 = fmul(fmul(c.u8(p8 + 4) as f32, r), 2.0);
    let f1 = fmul(fmul(c.u8(p8 + 5) as f32, g), 2.0);
    let f2 = fmul(fmul(c.u8(p8 + 6) as f32, b), 2.0);
    put_f(c, p, 0, f0);
    put_f(c, p, 1, f1);
    put_f(c, p, 2, f2);
    put_f(c, p, 3, alpha);
    p += 16;

    put_d(c, p, 0, 0x14000000);
    put_d(c, p, 1, 0);
    p + 16
}

pub fn ch_packet_set_tex0_alpha(c: &mut Ctx, pkt: u32, idx: i32) -> u32 {
    let base = c.word(g_ChrCurTextureLinks);
    if base == 0 {
        return pkt;
    }
    let ent = base.wrapping_add((idx as u32).wrapping_mul(TEXTURE_INFO_SIZE));
    c.set_word(g_ChrPacketTexEntry, ent);
    let mut p = pkt;

    if c.int(g_ChrPacketTexMode) == 2 {
        put_q(c, p, 0x10000007, 0);
    } else {
        put_q(c, p, 0x10000009, 0);
    }
    p += 16;

    put_q(c, p, 0, 0);
    put_w(c, p, 3, 0x51000004);
    put_w(c, p, 2, 0x10000000);

    p += 16;
    put_d(c, p, 0, 0x3000000000008001);
    put_d(c, p, 1, 0xEEE);
    let mode = c.int(g_ChrPacketTexMode);

    p += 16;
    put_d(c, p, 1, 0x3F);

    p += 16;
    let tex0 = c.long(ent + 0x18);
    put_d(c, p, 0, tex0);
    put_d(c, p, 1, 7);

    p += 16;
    let alpha_mode = c.u8(ent + 0x11) as i8;
    let alpha_fix = c.u8(ent + 0x12) as i8;
    put_w(c, p, 0, alpha_mode as i32 as u32);
    put_w(c, p, 1, alpha_fix as i32 as u32);
    put_d(c, p, 1, 0x43);
    p += 16;

    if mode == 2 {
        put_q(c, p, 0, 0);
        put_w(c, p, 3, 0x6C010027);
        p += 16;
        let tex = c.long(ent + 0x18);
        put_d(c, p, 1, 0x17);
        put_d(c, p, 0, tex);
        p += 16;
    } else {
        put_q(c, p, 0, 0);
        put_w(c, p, 3, 0x6C0100DF);
        p += 16;
        let tex = c.long(ent + 0x18);
        put_d(c, p, 1, 0x17);
        put_d(c, p, 0, tex);
        p += 16;

        put_q(c, p, 0, 0);
        put_w(c, p, 3, 0x6C0102CB);
        p += 16;
        let tex = c.long(ent + 0x18);
        put_d(c, p, 1, 0x17);
        put_d(c, p, 0, tex);
        p += 16;
    }
    p
}

pub fn ch_packet_set_tex_mode(c: &mut Ctx, pkt: u32, mut mode: i32) -> i32 {
    let mut ret = 0;
    let mut p = pkt;

    if mode == 0 && c.int(g_ChrPacketTexMode) != 0 {
        c.set_int(g_ChrPacketTexMode, 0);
        mode = 1;
    } else {
        c.set_int(g_ChrPacketTexMode, mode);
    }
    if mode == 1 {
        put_d(c, p, 0, 0);
        put_w(c, p, 2, 0);
        put_w(c, p, 3, 0x6C010027);
        p += 16;
        let (g0, g1) = (c.long(g_ChrPacketGifTag), c.long(g_ChrPacketGifTag + 8));
        put_d(c, p, 0, g0);
        put_d(c, p, 1, g1);
        p += 16;

        let p78 = c.word(g_ChrPacketTexEntry);
        if p78 != 0 {
            put_q(c, p, 0, 0);
            put_w(c, p, 3, 0x6C0100DF);
            p += 16;
            let tex = c.long(p78 + 0x18);
            put_d(c, p, 0, tex);
            put_d(c, p, 1, 0x17);
            p += 16;

            put_q(c, p, 0, 0);
            put_w(c, p, 3, 0x6C0102CB);
            p += 16;
            let tex = c.long(p78 + 0x18);
            put_d(c, p, 0, tex);
            put_d(c, p, 1, 0x17);
        } else {
            put_q(c, p, 0, 0);
            put_w(c, p, 3, 0x6C0100DF);
            p += 16;
            put_d(c, p, 0, 0);
            put_d(c, p, 1, 1);
            p += 16;

            put_q(c, p, 0, 0);
            put_w(c, p, 3, 0x6C0102CB);
            p += 16;
            put_d(c, p, 0, 0);
            put_d(c, p, 1, 1);
        }
        ret = 6;
    } else if mode == 2 {
        let t = c.word(g_ChrPacketTexEntry);
        if t != 0 {
            put_q(c, p, 0, 0);
            put_w(c, p, 3, 0x6C010027);
            p += 16;
            let tex = c.long(t + 0x18);
            put_d(c, p, 0, tex);
            put_d(c, p, 1, 0x17);
            ret = 2;
        }
    }
    ret
}

pub fn ch_packet_build_shadow_tags(c: &mut Ctx, dst: u32) {
    let r = c.u8(g_ChrPacketShadowColorR) as u32;
    let g = c.u8(g_ChrPacketShadowColorG) as u32;
    let b = c.u8(g_ChrPacketShadowColorB) as u32;
    let rgba = [r, g, b, 0xFF];

    // reg[1] and reg[3] are not set by the original; they stay zero here.
    let reg = [if c.u8(g_ChrPacketShadowSemi) != 0 { 2 } else { 0 }, 0, 0x22, 0];

    let mut flag = c.i8(g_ChrPacketShadowTexture) as i32;
    if r != 0 || g != 0 || b != 0 {
        flag = 0;
    }
    let prim = if flag != 0 { 0x350 } else { 0x200 };

    let tag0 = (gif_lo(1, 0, 0, 0, 0, 2), gif_hi(&[1, 0xE]));
    let tag1 = (gif_lo(1, 1, 0, 0, 0, 1), gif_hi(&[0xE]));
    let tag2 = (gif_lo(0, 0, 1, prim | 0xC, 0, 2), gif_hi(&[3, 4]));
    let tag3 = (gif_lo(0, 0, 1, prim | 0xB, 0, 2), gif_hi(&[3, 4]));

    put_q(c, dst + 0x170, tag0.0, tag0.1);
    for i in 0..4 {
        c.set_word(dst + 0x180 + 4 * i, rgba[i as usize]);
    }
    for i in 0..4 {
        c.set_word(dst + 0x190 + 4 * i, reg[i as usize]);
    }
    put_q(c, dst + 0x1A0, tag1.0, tag1.1);
    put_q(c, dst + 0x1B0, tag2.0, tag2.1);
    put_q(c, dst + 0x1C0, tag3.0, tag3.1);
}

pub fn sg_vector_to_matrix(c: &mut Ctx, m: u32, v: u32, axes: i32) {
    with_stack(c, 80, |c, s| {
        let (up, a, b, cv, d) = (s, s + 16, s + 32, s + 48, s + 64);

        c.set_float(up + 8, 1.0);
        c.set_float(up, 0.0);
        c.set_float(up + 4, 0.0);
        call::<()>(c, F_sceVu0Normalize, &[cv.into(), v.into()]);
        call::<()>(c, F_sceVu0OuterProduct, &[a.into(), up.into(), cv.into()]);
        call::<()>(c, F_sceVu0Normalize, &[b.into(), a.into()]);
        call::<()>(c, F_sceVu0OuterProduct, &[a.into(), b.into(), cv.into()]);
        call::<()>(c, F_sceVu0Normalize, &[d.into(), a.into()]);
        call::<()>(c, F_sceVu0UnitMatrix, &[m.into()]);

        let r = ((axes >> 8) & 0xF) as u32;
        copy3(c, m + r * 16, b);
        let r = ((axes >> 4) & 0xF) as u32;
        copy3(c, m + r * 16, d);
        let r = (axes & 0xF) as u32;
        copy3(c, m + r * 16, cv);
    });
}

/// `dst[0..3] = src[0..3]` for floats.
fn copy3(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..3 {
        let x = c.float(src + 4 * k);
        c.set_float(dst + 4 * k, x);
    }
}

pub fn ch_packet_build_spec_light(c: &mut Ctx, dst: u32) {
    with_stack(c, 128, |c, s| {
        let (mat0, mat1) = (s, s + 64);
        let cam = g_ChrSpecLightCamPos;
        let dir = g_ChrSpecLightDir;
        let matrix = g_ChrSpecLightMatrix;

        call::<()>(c, F_sceVu0UnitMatrix, &[mat1.into()]);
        c.set_float(mat1 + 40, 1000.0);
        c.set_float(mat1 + 20, 1000.0);
        c.set_float(mat1, 1000.0);
        call::<()>(c, F_sceVu0MulMatrix, &[mat0.into(), g_ChrPacketLocalWorldMatrix.into(), mat1.into()]);
        call::<u32>(c, F_Sg_CameraGetPos, &[cam.into()]);
        for k in 0..3 {
            let x = fsub(c.float(cam + 4 * k), c.float(mat0 + 48 + 4 * k));
            c.set_float(cam + 4 * k, x);
        }
        copy16(c, dir, cam);
        call::<()>(c, F_sceVu0TransposeMatrix, &[mat0.into(), mat0.into()]);
        call::<()>(c, F_sceVu0ApplyMatrix, &[cam.into(), mat0.into(), cam.into()]);
        for k in 0..3 {
            let x = fmul(c.float(cam + 4 * k), -1000.0);
            c.set_float(cam + 4 * k, x);
        }
        call::<()>(c, F_sceVu0ApplyMatrix, &[dir.into(), mat0.into(), dir.into()]);
        call::<()>(c, F_sceVu0Normalize, &[dir.into(), dir.into()]);
        sg_vector_to_matrix(c, matrix, dir, 0x12);
        call::<()>(c, F_sceVu0TransposeMatrix, &[matrix.into(), matrix.into()]);

        let size = c.float(g_ChrPacketSpecSize);
        c.set_float(cam + 12, size);
        let coefficient = c.float(g_ChrPacketSpecCoefficient);
        c.set_float(dir + 12, coefficient);

        let cr = c.u8(g_ChrPacketSpecColorR) as u32;
        let cg = c.u8(g_ChrPacketSpecColorG) as u32;
        let cb = c.u8(g_ChrPacketSpecColorB) as u32;
        let ca = c.u8(g_ChrPacketSpecColorA) as u32;
        c.set_word(dst + 0x1D0, cr);
        c.set_word(dst + 0x1D4, cg);
        c.set_word(dst + 0x1D8, cb);
        c.set_word(dst + 0x1DC, ca);
        copy16(c, dst + 0x220, dir);
        copy16(c, dst + 0x210, cam);
        copy16(c, dst + 0x1E0, matrix);
        copy16(c, dst + 0x1F0, matrix + 16);
        copy16(c, dst + 0x200, matrix + 32);
    });
}

/// `func_0010F9E0`: stores an 8-bit value in D_0057EB74.
pub fn func_0010f9e0(c: &mut Ctx, v: u8) {
    c.set_u8(D_0057EB74, v);
}

game! {
    F_func_0010EA50 => func_0010ea50(i32);
    F_Ch_PacketSetCull => ch_packet_set_cull(i32);
    F_Ch_PacketSetTexture => ch_packet_set_texture(i32);
    F_Ch_PacketSetShadow => ch_packet_set_shadow(i32);
    F_Ch_PacketSetShadowSemi => ch_packet_set_shadow_semi(u8);
    F_Ch_PacketSetShadowColor => ch_packet_set_shadow_color(i32, i32, i32);
    F_Ch_PacketSetShadowTexture => ch_packet_set_shadow_texture(i32);
    F_Ch_PacketSetFSpecular => ch_packet_set_f_specular(i32);
    F_Ch_PacketSetSpecular => ch_packet_set_specular(i8);
    F_Ch_PacketSetSpecSize => ch_packet_set_spec_size(f32);
    F_Ch_PacketSetSpecCoefficient => ch_packet_set_spec_coefficient(f32);
    F_Ch_PacketSetSpecColor => ch_packet_set_spec_color(i32, i32, i32, i32);
    F_Ch_IsShadowDrawDeferred => ch_is_shadow_draw_deferred() -> i32;
    F_Ch_PacketSetName => ch_packet_set_name(u32);
    F_Ch_EffectSetAlpha => ch_effect_set_alpha(f32);
    F_Ch_EffectSetColor => ch_effect_set_color(f32, f32, f32);
    F_Ch_EffectPacketGetBuffer => ch_effect_packet_get_buffer() -> u32;
    F_Ch_EffectToggleTexLinear => ch_effect_toggle_tex_linear();
    F_Ch_PacketBuildDrawSetup => ch_packet_build_draw_setup(u32) -> u32;
    F_Ch_EffectPacketBuildSetup => ch_effect_packet_build_setup(u32) -> u32;
    F_Ch_DrawBuildSetupPacket => ch_draw_build_setup_packet(u32) -> u32;
    F_Ch_PacketAppendFlush => ch_packet_append_flush(u32) -> u32;
    F_Ch_PacketSetMaterialColor => ch_packet_set_material_color(u32, i32) -> u32;
    F_Ch_PacketSetTex0Alpha => ch_packet_set_tex0_alpha(u32, i32) -> u32;
    F_Ch_PacketSetTexMode => ch_packet_set_tex_mode(u32, i32) -> i32;
    F_Ch_PacketBuildShadowTags => ch_packet_build_shadow_tags(u32);
    F_Sg_VectorToMatrix => sg_vector_to_matrix(u32, u32, i32);
    F_Ch_PacketBuildSpecLight => ch_packet_build_spec_light(u32);
    F_func_0010F9E0 => func_0010f9e0(u8);
}
