//! Palette and colour conversions of the yi renderer: RGBA8 <-> HSV/HSL, mul/add on the palette rows, fade contrast.
use crate::prelude::*;

/// Offsets in YiRenderWork.
mod render {
    pub const SOURCE: u32 = 0x10;
    pub const PALETTE_MODE: u32 = 0x67f44;
    pub const ENT: u32 = 0x687c0;
    pub const IMAGE_COUNT: u32 = 0x9e7d0;
    pub const IMAGES: u32 = 0x9e7d4;
}

/// Offsets in YiPaletteRow.
mod palette_row {
    pub const SIZE: u32 = 0x460;
    pub const COLORS: u32 = 0x60;
}

/// Offsets in YiDObj (the `ent` table).
mod dobj {
    pub const SIZE: u32 = 0xc0;
    pub const FADE_SCALE: u32 = 0xb0;
}

/// Offsets in YiImage (the `images` table).
mod img {
    pub const SIZE: u32 = 0x178;
    pub const CSA: u32 = 0x134;
    pub const PSM: u32 = 0x10c;
    pub const FADE_INDEX: u32 = 0x124;
    pub const CLUT_INDEX: u32 = 0x138;
    pub const CLUT_DATA: u32 = 0x148;
}

const PALETTE_COUNT: u32 = 72;
const PALETTE_COLORS: i32 = 256;
const NO_FADE: u32 = 0xFFFF_FFFF;

pub fn yi_palette_apply_mul_add_all(c: &mut Ctx, sys: u32, mul: u32, add: u32) {
    let mut row = sys + render::SOURCE + palette_row::COLORS;
    for _ in 0..PALETTE_COUNT {
        call::<()>(c, F_yiColor_TransformMulAdd, &[row.into(), row.into(), mul.into(), add.into(), PALETTE_COLORS.into()]);
        row += palette_row::SIZE;
    }
}

/// RGBA8 -> (hue, saturation, lightness, alpha) floats, n pixels.
pub fn yi_color_rgb_to_hsl(c: &mut Ctx, dst_p: u32, src_p: u32, n: i32) {
    let mut dst = dst_p;
    let mut src = src_p;
    let mut i: i32 = 0;
    while i < n {
        let r = ((c.word(src) & 0xFF) as f32);
        let g = (((c.word(src) >> 8) & 0xFF) as f32);
        let b = (((c.word(src) >> 16) & 0xFF) as f32);
        let r = fdiv(r, 255.0);
        let g = fdiv(g, 255.0);
        let b = fdiv(b, 255.0);

        let min: f32 = if flt(r, g) && flt(r, b) { r } else if flt(g, b) { g } else { b };
        let max: f32 = if flt(g, r) && flt(b, r) { r } else if flt(b, g) { g } else { b };
        let l = fmul(fadd(max, min), 0.5);
        let mut s: f32 = 0.0;
        let mut h: f32 = 0.0;
        if feq(max, min) {
            s = 0.0;
            h = -1.0;
        } else {
            s = fdiv(fsub(max, min), fadd(max, min));
        }
        let rc = fdiv(fsub(max, r), fsub(max, min));
        let gc = fdiv(fsub(max, g), fsub(max, min));
        let bc = fdiv(fsub(max, b), fsub(max, min));
        if feq(r, max) {
            h = fsub(bc, gc);
        }
        if feq(g, max) {
            h = fsub(fadd(rc, 2.0), bc);
        }
        if feq(b, max) {
            h = fsub(fadd(gc, 4.0), rc);
        }
        h = fmul(h, 60.0);
        if flt(h, 0.0) {
            h = fadd(h, 360.0);
        }
        c.set_float(dst, h);
        c.set_float(dst + 4, s);
        c.set_float(dst + 8, l);
        c.set_float(dst + 12, (c.word(src) >> 24) as f32);
        src += 4;
        dst += 16;
        i += 1;
    }
}

/// RGBA8 -> (hue, saturation, value, alpha) floats, n pixels.
pub fn yi_color_rgb_to_hsv(c: &mut Ctx, dst_p: u32, src_p: u32, n: i32) {
    let mut dst = dst_p;
    let mut src = src_p;
    let mut i: i32 = 0;
    while i < n {
        let r = ((c.word(src) & 0xFF) as f32);
        let g = (((c.word(src) >> 8) & 0xFF) as f32);
        let b = (((c.word(src) >> 16) & 0xFF) as f32);
        let r = fdiv(r, 255.0);
        let g = fdiv(g, 255.0);
        let b = fdiv(b, 255.0);

        let min: f32 = if flt(r, g) && flt(r, b) { r } else if flt(g, b) { g } else { b };
        let max: f32 = if flt(g, r) && flt(b, r) { r } else if flt(b, g) { g } else { b };
        let delta = fsub(max, min);
        if feq(max, 0.0) {
            return;
        }
        let s = fdiv(delta, max);
        let mut h = if feq(r, max) {
            fdiv(fsub(g, b), delta)
        } else if feq(g, max) {
            fadd(fdiv(fsub(b, r), delta), 2.0)
        } else {
            fadd(fdiv(fsub(r, g), delta), 4.0)
        };
        h = fmul(h, 60.0);
        if flt(h, 0.0) {
            h = fadd(h, 360.0);
        }
        c.set_float(dst, h);
        c.set_float(dst + 4, s);
        c.set_float(dst + 8, max);
        c.set_float(dst + 12, (c.word(src) >> 24) as f32);
        src += 4;
        dst += 16;
        i += 1;
    }
}

/// (hue, saturation, value, alpha) floats -> RGBA8, n pixels.
pub fn yi_color_hsv_to_rgb(c: &mut Ctx, dst_p: u32, src_p: u32, n: i32) {
    let mut dst = dst_p;
    let mut src = src_p;
    let mut i: i32 = 0;
    while i < n {
        let h0 = c.float(src);
        let s = c.float(src + 4);
        let v = c.float(src + 8);
        let a = ftoi(c.float(src + 12)) as u32;

        if feq(s, 0.0) {
            let gi = ftoi(v) as u32;
            let ri = gi;
            let bi = gi;
            src += 16;
            c.set_word(dst, (ri & 0xFF) | ((gi << 8) & 0xFF00) | ((bi << 16) & 0xFF0000) | (a << 24));
        } else {
            let h = fdiv(h0, 60.0);
            let hi = ftoi(h);
            let f = fsub(h, hi as f32);
            let p = fmul(v, fsub(1.0, s));
            let q = fmul(v, fsub(1.0, fmul(s, f)));
            let t = fmul(v, fsub(1.0, fmul(s, fsub(1.0, f))));
            let (r, g, b) = match hi {
                0 => (v, t, p),
                1 => (q, v, p),
                2 => (p, v, t),
                3 => (p, q, v),
                4 => (t, p, v),
                _ => (v, p, q),
            };
            src += 16;
            let ri = ftoi(fmul(r, 255.0)) as u32;
            let gi = ftoi(fmul(g, 255.0)) as u32;
            let bi = ftoi(fmul(b, 255.0)) as u32;
            c.set_word(dst, (ri & 0xFF) | ((gi << 8) & 0xFF00) | ((bi << 16) & 0xFF0000) | (a << 24));
        }
        dst += 4;
        i += 1;
    }
}

/// Test of the conversions above on the table g_YiColorHsvTestColors.
pub fn yi_color_test_hsv_round_trip(c: &mut Ctx) {
    with_stack(c, 32, |c, tbl| {
        for k in 0..8 {
            let v = c.int(g_YiColorHsvTestColors + 4 * k);
            c.set_int(tbl + 4 * k, v);
        }
        with_stack(c, 0x80, |c, buf1| {
            with_stack(c, 0x20, |c, buf2| {
                call::<()>(c, F_yiColor_RgbToHsvVu, &[buf1.into(), tbl.into(), 8i32.into()]);
                yi_color_rgb_to_hsv(c, buf1, tbl, 8);
                yi_color_hsv_to_rgb(c, buf2, buf1, 8);
            });
        });
    });
}

/// Scales the contrast of the CLUTs of the images that have a fade.
pub fn yi_palette_apply_fade_contrast(c: &mut Ctx, ctx: u32) {
    let mut i: i32 = 0;
    while (i as u32) < c.word(ctx + render::IMAGE_COUNT) {
        let image = c.word(ctx + render::IMAGES) + (i as u32).wrapping_mul(img::SIZE);
        let fade_index = c.word(image + img::FADE_INDEX);
        if fade_index != NO_FADE {
            let ent = ctx + render::ENT + fade_index.wrapping_mul(dobj::SIZE);
            let scale = c.float(ent + dobj::FADE_SCALE);
            if !feq(scale, 1.0) {
                let psm = c.u16(image + img::PSM);
                let cnt: i32 = match psm {
                    0x14 | 0x24 | 0x2C => 0x10,
                    0x13 | 0x1B => 0x100,
                    _ => 0,
                };
                if cnt > 0 {
                    with_stack(c, 0x400, |c, buf| {
                        let clut = c.word(image + img::CLUT_DATA);
                        call::<()>(c, F_yiColor_ScaleContrast, &[buf.into(), clut.into(), cnt.into(), scale.into()]);
                        let psm = c.u16(image + img::PSM);
                        match psm {
                            0x14 | 0x24 | 0x2C => {
                                let clut_index = c.u16(image + img::CLUT_INDEX);
                                let csa = c.u16(image + img::CSA);
                                call::<()>(c, F_yiClutAlloc_copy16, &[ctx.into(), buf.into(), clut_index.into(), csa.into()]);
                            }
                            0x13 | 0x1B => {
                                let clut_index = c.u16(image + img::CLUT_INDEX);
                                call::<()>(c, F_yiClutAlloc_copy256, &[ctx.into(), buf.into(), clut_index.into()]);
                            }
                            _ => {}
                        }
                    });
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

game! {
    F_yiPalette_ApplyMulAddAll => yi_palette_apply_mul_add_all(u32, u32, u32);
    F_yiColor_RgbToHsl => yi_color_rgb_to_hsl(u32, u32, i32);
    F_yiColor_RgbToHsv => yi_color_rgb_to_hsv(u32, u32, i32);
    F_yiColor_HsvToRgb => yi_color_hsv_to_rgb(u32, u32, i32);
    F_yiColor_TestHsvRoundTrip => yi_color_test_hsv_round_trip();
    F_yiPalette_ApplyFadeContrast => yi_palette_apply_fade_contrast(u32);
}
