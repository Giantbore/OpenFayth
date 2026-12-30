//! Menu text: font codes, glyph metrics, text widths, number queue and the GS packet for the text alpha state.
use crate::prelude::*;

mod glyph {
    pub const CLUT: u32 = 0x4;
    pub const U0: u32 = 0x6;
    pub const V0: u32 = 0x8;
    pub const U1: u32 = 0xa;
    pub const V1: u32 = 0xc;
    pub const PSM: u32 = 0x2;
    pub const WIDTH: u32 = 0x10;
    pub const HEIGHT: u32 = 0x12;
    pub const MARKS: u32 = 0x16;
}

mod text_item {
    pub const COL: u32 = 0x0;
    pub const X0: u32 = 0x4;
    pub const Y0: u32 = 0x6;
    pub const F13: u32 = 0x13;
}

mod rec12 {
    pub const H0: u32 = 0x0;
    pub const H4: u32 = 0x4;
    pub const H6: u32 = 0x6;
    pub const W8: u32 = 0x8;
    pub const SIZE: u32 = 0xc;
}

mod gs_packet {
    pub const DATA: u32 = 0x0;
    pub const REG: u32 = 0x8;
    pub const SIZE: u32 = 0x10;
}

const U3_CHARMAP: u32 = g_TOAsciiFontCodeTableByte1 - 1;
const GS_REG_CLAMP_1: u64 = 0x08;
const GS_REG_TEX1_1: u64 = 0x14;
const GS_REG_TEXFLUSH: u64 = 0x3F;
const GS_REG_ALPHA_1: u64 = 0x42;
const GS_REG_TEST_1: u64 = 0x47;
const SCE_GIF_SET_TAG_5_1: u64 = 5 | (1 << 15) | (1 << 60);
const TONUMBER_QUEUE_BYTES: u32 = 0x180;

pub fn to_ascii_to_font_codes(c: &mut Ctx, mut s: u32, mut d: u32) {
    while c.i8(s) != 0 {
        let ch = c.i8(s);
        if ch >= 0x20 && ch < 0x7B {
            let k = ch as i32 - 0x20;
            let row = U3_CHARMAP + (k as u32).wrapping_mul(2);
            let first = c.u8(row);
            let second = c.u8(row + 1);
            if first == 0 {
                c.set_u8(d, second);
                d += 1;
            } else {
                c.set_u8(d, first);
                c.set_u8(d + 1, second);
                d += 2;
            }
        }
        s += 1;
    }
    c.set_u8(d, 0);
}

pub fn to_text_width_glyphs(c: &mut Ctx, mut s: u32) -> i32 {
    with_stack(c, 0x20, |c, info| {
        let mut w: i32 = 0;
        while c.u8(s) != 0 {
            to_font_glyph_sprite(c, s, info);
            w = w.wrapping_add(1 + c.i16(info + glyph::WIDTH) as i32);
            if c.i16(info + glyph::MARKS) != 0 {
                w = w.wrapping_add(5);
            }
            s = call::<u32>(c, F_TOSkipCode, &[s.into()]);
        }
        w
    })
}

pub fn to_number_queue_clear(c: &mut Ctx) {
    call::<u32>(c, F_memset, &[g_TONumberQueue.into(), 0u32.into(), TONUMBER_QUEUE_BYTES.into()]);
    c.set_int(g_TONumberQueueCount, 0);
}

pub fn to_draw_font_string(c: &mut Ctx, s: u32, x: i16, y: i16) {
    to_draw_font_string_ex(c, s, x, y, 0);
}

pub fn to_draw_font_string_ex(c: &mut Ctx, s: u32, x: i16, y: i16, a: i32) {
    with_stack(c, 0x20, |c, ci| {
        with_stack(c, 0x14, |c, it| {
            call::<u32>(c, F_memset, &[ci.into(), 0u32.into(), 0x20u32.into()]);
            call::<u32>(c, F_memset, &[it.into(), 0u32.into(), 0x14u32.into()]);
            c.set_u16(it + text_item::X0, x as u16);
            c.set_u16(it + text_item::Y0, y as u16);
            for k in 0..4 {
                c.set_u8(it + text_item::COL + k, 0x80);
            }
            c.set_u8(it + text_item::F13, a as u8);
            call::<i32>(c, F_TOMkpPlainDrawRegs, &[]);
            let mut s = s;
            while c.u8(s) != 0 {
                to_font_glyph_sprite(c, s, ci);
                call::<()>(c, F_TOGlyphAdvance, &[it.into(), ci.into()]);
                s = call::<u32>(c, F_TOSkipCode, &[s.into()]);
            }
        })
    })
}

fn glyph_table(c: &Ctx, idx: i32, k: u32) -> i32 {
    c.u8(g_TOFontGlyphTable + (idx as u32).wrapping_mul(4) + k) as i32
}

pub fn to_font_glyph_sprite(c: &mut Ctx, s: u32, out: u32) -> u32 {
    let first = c.u8(s);
    let idx: i32 = if first < 0x30 { c.u8(s + 1) as i32 + 0xA0 } else { first as i32 - 0x30 };
    c.set_u16(out + glyph::PSM, 0x14);
    let w = glyph_table(c, idx, 3);
    c.set_u16(out + glyph::HEIGHT, 8);
    c.set_u16(out + glyph::WIDTH, w as u16);
    let u = glyph_table(c, idx, 0);
    c.set_u16(out + glyph::U0, u as u16);
    let v = glyph_table(c, idx, 1);
    c.set_u16(out + glyph::U1, (u + w) as u16);
    c.set_u16(out + glyph::V0, v as u16);
    c.set_u16(out + glyph::V1, (v + 8) as u16);
    let marks = glyph_table(c, idx, 2);
    c.set_u16(out + glyph::MARKS, marks as u16);
    c.set_u16(out + glyph::CLUT, ((marks & 8) >> 3) as u16);
    s
}

pub fn to_number_font_string(c: &mut Ctx, mut s: u32, mut d: u32) {
    let rep: [u8; 4] = [
        c.u8(g_TOFontNumberSymbolChars),
        c.u8(g_TOFontNumberSymbolChars + 1),
        c.u8(g_TOFontNumberSymbolChars + 2),
        c.u8(g_TOFontNumberSymbolChars + 3),
    ];
    while c.u8(s) != 0 {
        let ch = c.u8(s);
        if ch.wrapping_sub(b'0') < 10 {
            c.set_u8(d, ch);
            s += 1;
            d += 1;
        } else if ch == b' ' {
            c.set_u8(d, b':');
            s += 1;
            d += 1;
        } else if ch.wrapping_sub(b'-') < 3 {
            c.set_u8(d, rep[(ch - b'-') as usize]);
            s += 1;
            d += 1;
        }
    }
    c.set_u8(d, 0);
}

pub fn to_number_queue_push(c: &mut Ctx, a: i32, b: i32, c_val: i32) {
    let n = c.int(g_TONumberQueueCount);
    c.set_int(g_TONumberQueueCount, n.wrapping_add(1));
    let e = g_TONumberQueue + (n as u32).wrapping_mul(rec12::SIZE);
    c.set_u16(e + rec12::H0, 1);
    c.set_u16(e + rec12::H4, a as u16);
    c.set_u16(e + rec12::H6, b as u16);
    c.set_int(e + rec12::W8, c_val);
}

pub fn to_draw_number_queue(c: &mut Ctx) {
    call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    with_stack(c, 0x20, |c, buf| {
        with_stack(c, 0x20, |c, work| {
            let mut i: i32 = 0;
            while i < c.int(g_TONumberQueueCount) {
                let e = g_TONumberQueue + (i as u32).wrapping_mul(rec12::SIZE);
                let w8 = c.int(e + rec12::W8);
                call::<i32>(c, F_sprintf, &[buf.into(), g_TONumberQueueFmt.into(), w8.into()]);
                to_number_font_string(c, buf, work);
                let h4 = c.i16(e + rec12::H4);
                let h6 = c.i16(e + rec12::H6);
                call::<()>(c, F_TOMkpFont3d80String, &[work.into(), h4.into(), h6.into()]);
                i += 1;
            }
        })
    });
    to_number_queue_clear(c);
}

fn gs_packet(c: &mut Ctx, p: u32, index: u32, data: u64, reg: u64) {
    let base = p + index * gs_packet::SIZE;
    c.set_long(base + gs_packet::DATA, data);
    c.set_long(base + gs_packet::REG, reg);
}

pub fn to_make_pkt_tex_alpha_state(c: &mut Ctx, p: u32) -> u32 {
    gs_packet(c, p, 0, SCE_GIF_SET_TAG_5_1, 0xE);
    gs_packet(c, p, 1, 0, GS_REG_TEXFLUSH);
    gs_packet(c, p, 2, 0x8000000044, GS_REG_ALPHA_1);
    gs_packet(c, p, 3, 0xF, GS_REG_TEST_1);
    gs_packet(c, p, 4, 0x60, GS_REG_TEX1_1);
    gs_packet(c, p, 5, 5, GS_REG_CLAMP_1);
    p + 6 * gs_packet::SIZE
}

pub fn to_text_width12_raw(c: &mut Ctx, mut s: u32) -> i32 {
    let mut w: i32 = 0;
    while c.u8(s) != 0 {
        w = w.wrapping_add(12);
        s = call::<u32>(c, F_TOSkipCode, &[s.into()]);
    }
    w
}

pub fn to_text_width12_out(c: &mut Ctx, s: u32, out: u32) -> i32 {
    let w = to_text_width12_raw(c, s).wrapping_sub(2);
    c.set_int(out, w);
    0
}

pub fn to_text_width12(c: &mut Ctx, s: u32) -> i32 {
    to_text_width12_raw(c, s).wrapping_sub(2)
}

fn str_width(c: &mut Ctx, s: u32, per_char: u32) -> i32 {
    let len = call::<u32>(c, F_strlen, &[s.into()]);
    len.wrapping_mul(per_char) as i32
}

pub fn to_str_width12(c: &mut Ctx, s: u32) -> i32 {
    str_width(c, s, 12)
}

pub fn to_str_width10(c: &mut Ctx, s: u32) -> i32 {
    str_width(c, s, 10)
}

pub fn to_str_width10_2(c: &mut Ctx, s: u32) -> i32 {
    str_width(c, s, 10)
}

game! {
    F_TOAsciiToFontCodes => to_ascii_to_font_codes(u32, u32);
    F_TOTextWidthGlyphs => to_text_width_glyphs(u32) -> i32;
    F_TONumberQueueClear => to_number_queue_clear();
    F_TODrawFontString => to_draw_font_string(u32, i16, i16);
    F_TODrawFontStringEx => to_draw_font_string_ex(u32, i16, i16, i32);
    F_TOFontGlyphSprite => to_font_glyph_sprite(u32, u32) -> u32;
    F_TONumberFontString => to_number_font_string(u32, u32);
    F_TONumberQueuePush => to_number_queue_push(i32, i32, i32);
    F_TODrawNumberQueue => to_draw_number_queue();
    F_TOMakePktTexAlphaState => to_make_pkt_tex_alpha_state(u32) -> u32;
    F_TOTextWidth12Raw => to_text_width12_raw(u32) -> i32;
    F_TOTextWidth12Out => to_text_width12_out(u32, u32) -> i32;
    F_TOTextWidth12 => to_text_width12(u32) -> i32;
    F_TOStrWidth12 => to_str_width12(u32) -> i32;
    F_TOStrWidth10 => to_str_width10(u32) -> i32;
    F_TOStrWidth10_2 => to_str_width10_2(u32) -> i32;
}
