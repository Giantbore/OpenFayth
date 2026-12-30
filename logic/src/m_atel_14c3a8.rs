//! Atel sprite and shape support: per-slot sprite state, animation stepping, drawing of shape packets, and small text helpers (digits, hex parsing, string trimming).
use crate::prelude::*;

/// AtelShapeSlot: one sprite slot, 0x1c bytes.
mod slot {
    pub const ACTIVE: u32 = 0x0;
    pub const BRIGHTNESS: u32 = 0x1;
    pub const B2: u32 = 0x2;
    pub const DRAW_MODE: u32 = 0x3;
    pub const X: u32 = 0x4;
    pub const Y: u32 = 0x6;
    pub const SCALE_X: u32 = 0x8;
    pub const SCALE_Y: u32 = 0xa;
    pub const FRAME: u32 = 0xc;
    pub const RED: u32 = 0x10;
    pub const GREEN: u32 = 0x11;
    pub const BLUE: u32 = 0x12;
    pub const ALPHA: u32 = 0x13;
    pub const ANIMATION: u32 = 0x14;
    pub const ELAPSED: u32 = 0x18;
    pub const SIZE: u32 = 0x1c;
}

/// ShapeAnimation header and its ShapeFrame array.
mod anim {
    pub const FRAME_COUNT: u32 = 0x4;
    pub const FRAMES: u32 = 0x10;
}

/// ShapeFrame: 8 bytes.
mod frame {
    pub const OFFSET: u32 = 0x0;
    pub const DURATION: u32 = 0x2;
    pub const FLAGS: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

/// ShapeMat: float m[4][4], 0x40 bytes.
mod mat {
    pub const SIZE: u32 = 0x40;
    pub const M00: u32 = 0x0;
    pub const M11: u32 = 0x14;
    pub const M30: u32 = 0x30;
    pub const M31: u32 = 0x34;
}

/// ShapeDrawWork: a ShapeDrawParams (0x20 bytes) followed by 16 bytes, 0x30 bytes.
mod draw {
    pub const FLAGS: u32 = 0x2;
    pub const CHANNEL: u32 = 0x4;
    pub const P0: u32 = 0x8;
    pub const P1: u32 = 0xa;
    pub const OT_INDEX: u32 = 0xc;
    pub const DEPTH_BIAS: u32 = 0xe;
    pub const MATRIX: u32 = 0x10;
    pub const PACKET: u32 = 0x14;
    pub const FIELD18: u32 = 0x18;
    pub const SECOND_MATRIX: u32 = 0x1c;
    pub const FIELD00: u32 = 0x0;
}

/// GsEnvPacket: the tex1 entry (data and reg words).
mod gs_env {
    pub const TEX1_DATA: u32 = 0x70;
    pub const TEX1_REG: u32 = 0x78;
}

/// AtelShapeIndex: a table index clamped to 0..=0x7f.
fn shape_index(i: i32) -> u32 {
    if i >= 0 {
        if i >= 0x80 {
            return 0x7f;
        }
        return i as u32;
    }
    0
}

/// Address of the slot at a clamped index.
fn slot_at(index: u32) -> u32 {
    atelShapeSlots + index * slot::SIZE
}

/// ClampU8: a value clamped to 0..=0xff.
fn clamp_u8(i: i32) -> i32 {
    if i >= 0 {
        if i >= 0x100 {
            return 0xff;
        }
        return i;
    }
    0
}

pub fn atel_step_sprites(c: &mut Ctx) {
    if c.word(g_AtelShapeBuffer) != 0 && call::<i32>(c, F_MsBattleCheck_thunk, &[]) == 0 && c.int(g_AtelShapeEnable) != 0 {
        let mut e = atelShapeSlots;
        for _ in 0..0x80 {
            if c.u8(e + slot::ACTIVE) != 0 {
                let mut frame_no = c.u16(e + slot::FRAME) as i32;
                let anim_p = c.word(e + slot::ANIMATION);
                let f = anim_p + anim::FRAMES + frame_no as u32 * frame::SIZE;
                let mut t = c.int(e + slot::ELAPSED).wrapping_add(0x100);
                if t >= c.i16(f + frame::DURATION) as i32 {
                    frame_no += 1;
                    t = 0;
                    if frame_no >= c.i16(anim_p + anim::FRAME_COUNT) as i32 {
                        frame_no = 0;
                        if c.i8(f + frame::FLAGS) as i32 & 0x80 == 0 {
                            c.set_u8(e + slot::ACTIVE, 0);
                        }
                    }
                    c.set_u16(e + slot::FRAME, frame_no as u16);
                }
                c.set_int(e + slot::ELAPSED, t);
            }
            e += slot::SIZE;
        }
    }
}

pub fn atel_add_shape_tex1_nearest(c: &mut Ctx, a: i32, p: u32) -> u32 {
    c.set_long(p + 16, 0x1000_0000_0000_0001);
    c.set_long(p + 24, 0xe);
    let next = p + 48;
    c.set_long(p + 32, 1);
    let reg = c.long(g_GsEnvInitPacket + gs_env::TEX1_REG);
    c.set_long(p + 40, reg);
    call::<()>(c, F_op_packet_add_ot_main, &[p.into(), 3i32.into(), a.into(), 0i32.into()]);
    next
}

pub fn atel_add_shape_tex1_default(c: &mut Ctx, a: i32, p: u32) -> u32 {
    c.set_long(p + 16, 0x1000_0000_0000_0001);
    c.set_long(p + 24, 0xe);
    let next = p + 48;
    let data = c.long(g_GsEnvInitPacket + gs_env::TEX1_DATA);
    c.set_long(p + 32, data);
    let reg = c.long(g_GsEnvInitPacket + gs_env::TEX1_REG);
    c.set_long(p + 40, reg);
    call::<()>(c, F_op_packet_add_ot_main, &[p.into(), 3i32.into(), a.into(), 0i32.into()]);
    next
}

pub fn atel_exec_draw_shape(c: &mut Ctx) {
    if c.word(g_AtelShapeBuffer) == 0 {
        return;
    }
    if call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 {
        return;
    }
    if c.int(g_AtelShapeEnable) == 0 {
        return;
    }
    with_stack(c, 0x70, |c, mat_p| {
        let work = mat_p + mat::SIZE;
        let mut e = atelShapeSlots;
        let mut ptr = c.word(g_AtelShapeBuffer);
        c.set_u16(work + draw::FLAGS, 0x70);
        let mut mode: i32 = 1;
        c.set_u16(work + draw::FIELD00, 0);
        c.set_word(work + draw::MATRIX, mat_p);
        c.set_word(work + draw::SECOND_MATRIX, 0);
        c.set_int(work + draw::P0, 0);
        c.set_int(work + draw::P1, 0);
        c.set_u8(work + draw::FIELD18, 0);
        c.set_u16(work + draw::DEPTH_BIAS, 0);
        let tex = c.word(g_AtelShapeTexture);
        if tex != 0 {
            ptr = call::<u32>(c, F_op_tim2_upload_packet, &[ptr.into(), 8i32.into(), tex.into(), 0x1A00i16.into(), 0x1B00i16.into()]);
        }
        for _ in 0..0x80 {
            if c.u8(e + slot::ACTIVE) != 0 && c.word(e + slot::ANIMATION) != 0 {
                let base = c.word(e + slot::ANIMATION);
                for k in (0..mat::SIZE).step_by(4) {
                    let v = c.word(g_AtelShapeBaseMatrix + k);
                    c.set_word(mat_p + k, v);
                }
                let scale_x = c.u16(e + slot::SCALE_X) as f32;
                c.set_float(mat_p + mat::M00, fmul(scale_x, 1.0f32 / 256.0f32));
                let scale_y = c.u16(e + slot::SCALE_Y) as f32;
                c.set_float(mat_p + mat::M11, fmul(scale_y, 1.0f32 / 256.0f32));
                let x = c.i16(e + slot::X) as f32;
                let m30 = c.float(mat_p + mat::M30);
                c.set_float(mat_p + mat::M30, fadd(m30, x));
                let y = c.i16(e + slot::Y) as f32;
                let m31 = c.float(mat_p + mat::M31);
                c.set_float(mat_p + mat::M31, fadd(m31, y));
                let frame_off = c.u16(e + slot::FRAME) as u32;
                let off = c.i16(base + anim::FRAMES + frame_off * frame::SIZE + frame::OFFSET) as i32;
                let shape = base.wrapping_add(off as u32);
                let brightness = c.u8(e + slot::BRIGHTNESS) as u32;
                let red = c.u8(e + slot::RED) as u32;
                let green = c.u8(e + slot::GREEN) as u32;
                let blue = c.u8(e + slot::BLUE) as u32;
                c.set_u8(work + draw::CHANNEL, (brightness * red / 0xff) as u8);
                c.set_u8(work + draw::CHANNEL + 1, (brightness * green / 0xff) as u8);
                c.set_u8(work + draw::CHANNEL + 2, (brightness * blue / 0xff) as u8);
                let alpha = c.u8(e + slot::ALPHA);
                c.set_u8(work + draw::CHANNEL + 3, alpha);
                c.set_int(work + draw::OT_INDEX, 0x1030);
                let draw_mode = c.u8(e + slot::DRAW_MODE) as i32;
                if draw_mode != mode {
                    if draw_mode != 0 {
                        ptr = atel_add_shape_tex1_default(c, 0x1030, ptr);
                    } else {
                        ptr = atel_add_shape_tex1_nearest(c, 0x1030, ptr);
                    }
                    mode = draw_mode;
                }
                c.set_word(work + draw::PACKET, ptr);
                let size = call::<i32>(c, F_op_shape_packet_size, &[shape.into()]);
                if c.word(g_AtelShapeBufferLimit) > ptr.wrapping_add(size as u32) {
                    ptr = call::<u32>(c, F_op_shape_draw, &[shape.into(), work.into()]);
                } else {
                    break;
                }
            }
            e += slot::SIZE;
        }
        if mode == 0 {
            let ot = c.i16(work + draw::OT_INDEX) as i32;
            atel_add_shape_tex1_default(c, ot, ptr);
        }
    });
}

pub fn atel_setup_shape(c: &mut Ctx, buffer: u32, size: i32, texture: u32) {
    c.set_word(g_AtelShapeBuffer, buffer);
    c.set_word(g_AtelShapeBufferLimit, buffer.wrapping_add(size as u32).wrapping_sub(0xa0));
    c.set_word(g_AtelShapeTexture, texture);
    c.set_int(g_AtelShapeEnable, 1);
}

pub fn atel_set_shape_enable(c: &mut Ctx, v: i32) {
    c.set_int(g_AtelShapeEnable, v);
}

pub fn atel_regist_shape(c: &mut Ctx, i: i32, animation: u32) {
    let index = shape_index(i);
    call::<()>(c, F_op_shape_tex0_set_uv, &[animation.into(), 0x1A00u16.into(), 0x1B00u16.into()]);
    let e = slot_at(index);
    c.set_word(e + slot::ANIMATION, animation);
    c.set_u8(e + slot::ACTIVE, 1);
    c.set_u8(e + slot::BRIGHTNESS, 0xff);
    c.set_u8(e + slot::RED, 0x80);
    c.set_u8(e + slot::GREEN, 0x80);
    c.set_u8(e + slot::BLUE, 0x80);
    c.set_u8(e + slot::ALPHA, 0x80);
    c.set_u8(e + slot::DRAW_MODE, 1);
    c.set_int(e + slot::ELAPSED, 0);
    c.set_u16(e + slot::FRAME, 0);
}

pub fn atel_set_shape_brightness(c: &mut Ctx, i: i32, v: i32) {
    let index = shape_index(i);
    let v = clamp_u8(v);
    c.set_u8(slot_at(index) + slot::BRIGHTNESS, v as u8);
}

pub fn atel_set_sprite_color(c: &mut Ctx, i: i32, r: i32, g: i32, b: i32) {
    let index = shape_index(i);
    let r = clamp_u8(r);
    let g = clamp_u8(g);
    let b = clamp_u8(b);
    let e = slot_at(index);
    c.set_u8(e + slot::RED, r as u8);
    c.set_u8(e + slot::GREEN, g as u8);
    c.set_u8(e + slot::BLUE, b as u8);
}

pub fn atel_set_sprite_alpha(c: &mut Ctx, i: i32, v: i32) {
    c.set_u8(slot_at(shape_index(i)) + slot::ALPHA, v as u8);
}

pub fn atel_set_sprite_pos(c: &mut Ctx, i: i32, a: i32, b: i32) {
    let e = slot_at(shape_index(i));
    c.set_u16(e + slot::X, a as u16);
    c.set_u16(e + slot::Y, b as u16);
}

pub fn atel_set_sprite_scale(c: &mut Ctx, a: i32, x: f32, y: f32) {
    let index = shape_index(a);
    let e = slot_at(index);
    c.set_u16(e + slot::SCALE_X, ftoi(fmul(x, 256.0f32)) as u16);
    c.set_u16(e + slot::SCALE_Y, ftoi(fmul(y, 256.0f32)) as u16);
}

pub fn atel_set_sprite_flag(c: &mut Ctx, a: i32, b: i32) {
    let index = shape_index(a);
    let b = if b != 0 { 1 } else { b };
    c.set_u8(slot_at(index) + slot::DRAW_MODE, b as u8);
}

pub fn atel_clear_sprite(c: &mut Ctx, i: i32) {
    c.set_u8(slot_at(shape_index(i)) + slot::ACTIVE, 0);
}

pub fn atel_get_sprite(_c: &mut Ctx, i: i32) -> u32 {
    slot_at(shape_index(i))
}

pub fn atel_clear_shape(c: &mut Ctx) {
    let mut e = atelShapeSlots;
    for _ in 0..128 {
        c.set_u8(e + slot::ACTIVE, 0);
        c.set_u8(e + slot::B2, 0);
        c.set_u8(e + slot::BRIGHTNESS, 0x80);
        c.set_u16(e + slot::X, 0);
        c.set_u16(e + slot::Y, 0);
        c.set_u16(e + slot::SCALE_X, 0x100);
        c.set_u16(e + slot::SCALE_Y, 0x100);
        c.set_u8(e + slot::ALPHA, 0x80);
        c.set_u8(e + slot::RED, 0x80);
        c.set_u8(e + slot::GREEN, 0x80);
        c.set_u8(e + slot::BLUE, 0x80);
        c.set_word(e + slot::ANIMATION, 0);
        e += slot::SIZE;
    }
    atel_setup_shape(c, 0, 0, 0);
}

pub fn atel_clear_shape_thunk(c: &mut Ctx) {
    atel_clear_shape(c);
}

pub fn atel_put_digits(c: &mut Ctx, mut val: u32, mut dst: u32, base_char: i32) {
    let mut tbl = g_AtelDigitDivisors;
    let mut d = c.word(tbl);
    tbl += 4;
    while d != 0 {
        let mut digit: i32 = 0;
        while val >= d {
            val -= d;
            digit += 1;
        }
        digit = digit.wrapping_add(base_char);
        c.set_u8(dst, digit as u8);
        dst += 1;
        d = c.word(tbl);
        tbl += 4;
    }
    c.set_u8(dst, 0);
}

pub fn atel_put_digits64(c: &mut Ctx, mut val: i64, mut dst: u32, base_char: i32) {
    let mut tbl = g_AtelDigitDivisors64;
    let mut d = c.word(tbl);
    tbl += 4;
    while d != 0 {
        let mut digit: i32 = 0;
        while val >= d as i64 {
            val = val.wrapping_sub(d as i64);
            digit += 1;
        }
        digit = digit.wrapping_add(base_char);
        c.set_u8(dst, digit as u8);
        dst += 1;
        d = c.word(tbl);
        tbl += 4;
    }
    c.set_u8(dst, 0);
}

pub fn atel_replace_leading_chars(c: &mut Ctx, mut p: u32, n: i32, from: i32, to: i32) {
    let mut i = 0;
    if n > 0 {
        loop {
            if c.i8(p) as i32 != from {
                break;
            }
            i += 1;
            c.set_u8(p, to as u8);
            p += 1;
            if !(i < n) {
                break;
            }
        }
    }
}

pub fn atel_str_trim_leading(c: &mut Ctx, str_p: u32, max: i32, ch: i32) {
    let mut p = str_p;
    let mut q = str_p;
    for _ in 0..max {
        p = q;
        let here = c.i8(q) as i32;
        q += 1;
        if here != ch {
            break;
        }
    }
    let mut s = str_p;
    while c.u8(p) != 0 {
        let b = c.u8(p);
        c.set_u8(s, b);
        s += 1;
        p += 1;
    }
    c.set_u8(s, 0);
}

pub fn atel_parse_hex(c: &mut Ctx, mut s: u32) -> i32 {
    let mut v: i32 = 0;
    if c.u8(s) == b'0' && c.u8(s + 1) == b'x' {
        s += 2;
    } else if c.u8(s) == b'$' {
        s += 1;
    }
    let mut more = true;
    while more {
        let ch = c.u8(s);
        match ch {
            b'0'..=b'9' => {
                v = v.wrapping_shl(4).wrapping_add((ch - b'0') as i32);
                s += 1;
            }
            b'A'..=b'F' | b'a'..=b'f' => {
                v = v.wrapping_shl(4).wrapping_add(((ch & 0xdf) - b'A' + 10) as i32);
                s += 1;
            }
            _ => more = false,
        }
    }
    v
}

game! {
    F_Atel_StepSprites => atel_step_sprites();
    F_AtelAddShapeTex1Nearest => atel_add_shape_tex1_nearest(i32, u32) -> u32;
    F_AtelAddShapeTex1Default => atel_add_shape_tex1_default(i32, u32) -> u32;
    F_AtelExecDrawShape => atel_exec_draw_shape();
    F_AtelSetupShape => atel_setup_shape(u32, i32, u32);
    F_AtelSetShapeEnable => atel_set_shape_enable(i32);
    F_AtelRegistShape => atel_regist_shape(i32, u32);
    F_AtelSetShapeBrightness => atel_set_shape_brightness(i32, i32);
    F_Atel_SetSpriteColor => atel_set_sprite_color(i32, i32, i32, i32);
    F_Atel_SetSpriteAlpha => atel_set_sprite_alpha(i32, i32);
    F_Atel_SetSpritePos => atel_set_sprite_pos(i32, i32, i32);
    F_Atel_SetSpriteScale => atel_set_sprite_scale(i32, f32, f32);
    F_Atel_SetSpriteFlag => atel_set_sprite_flag(i32, i32);
    F_Atel_ClearSprite => atel_clear_sprite(i32);
    F_Atel_GetSprite => atel_get_sprite(i32) -> u32;
    F_AtelClearShape => atel_clear_shape();
    F_AtelClearShape_thunk => atel_clear_shape_thunk();
    F_Atel_PutDigits => atel_put_digits(u32, u32, i32);
    F_AtelPutDigits64 => atel_put_digits64(i64, u32, i32);
    F_AtelReplaceLeadingChars => atel_replace_leading_chars(u32, i32, i32, i32);
    F_Atel_StrTrimLeading => atel_str_trim_leading(u32, i32, i32);
    F_Atel_ParseHex => atel_parse_hex(u32) -> i32;
}
