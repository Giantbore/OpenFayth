//! Display-list (GIF packet) builders for the text, bars, windows and polygons of the menus and battle (tu_218).
use crate::prelude::*;

mod text_item {
    pub const COL: u32 = 0x0;
    pub const BOX_X0: u32 = 0x4;
    pub const BOX_Y0: u32 = 0x6;
    pub const F13: u32 = 0x13;
    pub const SIZE: u32 = 0x14;
}

mod glyph {
    pub const PSM: u32 = 0x2;
    pub const CLUT: u32 = 0x4;
    pub const U0: u32 = 0x6;
    pub const V0: u32 = 0x8;
    pub const U1: u32 = 0xa;
    pub const V1: u32 = 0xc;
    pub const WIDTH: u32 = 0x10;
    pub const HEIGHT: u32 = 0x12;
    pub const MARKS: u32 = 0x16;
}

mod quad {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x8;
    pub const R: u32 = 0x10;
    pub const G: u32 = 0x14;
    pub const B: u32 = 0x18;
    pub const A: u32 = 0x1c;
}

/// GIF_AD / GIF_CUR / GIF_NEXT: store two quadwords at the cursor, then advance it by one quadword.
fn gif_put(c: &mut Ctx, lo: u64, hi: u64) {
    let cur = c.word(g_TOPktCursor);
    c.set_long(cur, lo);
    c.set_long(cur + 8, hi);
    c.set_word(g_TOPktCursor, cur + 16);
}

fn ctrl_pkt(c: &mut Ctx) {
    call::<()>(c, F_TOCtrlPkt, &[]);
}

fn words4(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    call::<()>(c, F_TOGsWords4, &[a.into(), b.into(), cc.into(), d.into()]);
}

fn xy2(c: &mut Ctx, x: i32, y: i32) {
    call::<()>(c, F_TOGsXY2, &[x.into(), y.into()]);
}

fn xyz2_offset(c: &mut Ctx, x: i32, y: i32) {
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
}

fn xyz_offset(c: &mut Ctx, x: i32, y: i32, z: i32) {
    call::<()>(c, F_TOGsXYZOffset, &[x.into(), y.into(), z.into()]);
}

fn make_pkt_scissor(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32) {
    call::<()>(c, F_TOMakePktScissor, &[x0.into(), y0.into(), x1.into(), y1.into()]);
}

fn mkp_shape_xy(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    call::<()>(c, F_TOMkpShapeXY, &[a.into(), b.into(), cc.into()]);
}

/// GS_SET_SCISSOR
fn gs_set_scissor(x0: u64, x1: u64, y0: u64, y1: u64) -> u64 {
    x0 | (x1 << 16) | (y0 << 32) | (y1 << 48)
}

/// GS_SET_BITBLTBUF
fn gs_set_bitbltbuf(sbp: u64, sbw: u64, spsm: u64, dbp: u64, dbw: u64, dpsm: u64) -> u64 {
    sbp | (sbw << 16) | (spsm << 24) | (dbp << 32) | (dbw << 48) | (dpsm << 56)
}

/// Header shared by the two bar builders.
fn bar_caps_header(c: &mut Ctx) {
    gif_put(c, 0x1000000000008005, 0xE);
    gif_put(c, 0, 0x3F);
    gif_put(c, gs_set_scissor(0, 0x1FF, 0, 0x19F), 0x40);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0xF, 0x47);
    gif_put(c, 0x2005D48621313F00, 6);
    gif_put(c, 0x30AF400000008006, 0x431);
}

pub fn to_mkp_plain_draw_regs(c: &mut Ctx) {
    gif_put(c, 0x1000000000008000 | 5, 0xE);
    gif_put(c, 0, 0x3F);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0xF, 0x47);
    gif_put(c, 0x60, 0x14);
    gif_put(c, 5, 8);
    ctrl_pkt(c);
}

pub fn to_glyph_advance(c: &mut Ctx, it: u32, ci: u32) {
    to_adp_glyph_fill(c, it, ci);
    to_adp_glyph_edge(c, it, ci);
    let marks = c.i16(ci + glyph::MARKS);
    if (marks & 1) != 0 || (marks & 2) != 0 {
        to_adp_glyph_draw(c, it, ci);
    }
    let x0 = c.i16(it + text_item::BOX_X0) as i32 + c.i16(ci + glyph::WIDTH) as i32 + 1;
    c.set_u16(it + text_item::BOX_X0, x0 as u16);
}

pub fn to_adp_glyph_edge(c: &mut Ctx, it: u32, ci: u32) {
    gif_put(c, 0x90AB400000008001, 0x43431EEEE);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0x3000F, 0x47);
    gif_put(c, 0x2005D705A1313D80, 6);
    let psm = c.i16(ci + glyph::PSM) as u64;
    let f13 = c.u8(it + text_item::F13) as i32;
    let clut = c.i16(ci + glyph::CLUT) as i32;
    let key = ((f13 & 0xF) * 2 + clut) as u64;
    gif_put(c, (psm << 20) | (0x2EB8u64 << 37) | (key << 56), 0x16);
    let (r, g, b, a) = (
        c.u8(it + text_item::COL) as i32,
        c.u8(it + text_item::COL + 1) as i32,
        c.u8(it + text_item::COL + 2) as i32,
        c.u8(it + text_item::COL + 3) as i32,
    );
    words4(c, r, g, b, a);
    let (u0, v0) = (c.i16(ci + glyph::U0) as i32, c.i16(ci + glyph::V0) as i32);
    xy2(c, u0, v0);
    let (x0, y0) = (c.i16(it + text_item::BOX_X0) as i32, c.i16(it + text_item::BOX_Y0) as i32);
    xyz2_offset(c, x0, y0);
    let (u1, v1) = (c.i16(ci + glyph::U1) as i32, c.i16(ci + glyph::V1) as i32);
    xy2(c, u1, v1);
    let x = x0 + c.i16(ci + glyph::WIDTH) as i32;
    let y = y0 + c.i16(ci + glyph::HEIGHT) as i32;
    xyz2_offset(c, x, y);
    ctrl_pkt(c);
}

pub fn to_adp_glyph_fill(c: &mut Ctx, it: u32, ci: u32) {
    gif_put(c, 0x90AB400000008001, 0x43431EEEE);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0x3000F, 0x47);
    gif_put(c, 0x4005D785A1313D80, 6);
    let f13 = c.u8(it + text_item::F13) as i32;
    let clut = c.i16(ci + glyph::CLUT) as i32;
    let key = ((f13 >> 4) * 2 + clut) as u64;
    gif_put(c, (key << 56) | 0x5D785A1413D80, 6);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    let (u0, v0) = (c.i16(ci + glyph::U0) as i32, c.i16(ci + glyph::V0) as i32);
    xy2(c, u0, v0);
    let x0 = c.i16(it + text_item::BOX_X0) as i32;
    let y0 = c.i16(it + text_item::BOX_Y0) as i32;
    xyz2_offset(c, x0 + 2, y0 + 1);
    let (u1, v1) = (c.i16(ci + glyph::U1) as i32, c.i16(ci + glyph::V1) as i32);
    xy2(c, u1, v1);
    let w = c.i16(ci + glyph::WIDTH) as i32;
    let h = c.i16(ci + glyph::HEIGHT) as i32;
    xyz2_offset(c, x0 + w + 2, y0 + h + 1);
    ctrl_pkt(c);
}

pub fn to_adp_glyph_draw(c: &mut Ctx, it: u32, ci: u32) {
    with_stack(c, text_item::SIZE, |c, tmp| {
        for i in 0..text_item::SIZE {
            let b = c.u8(it + i);
            c.set_u8(tmp + i, b);
        }
        if (c.i16(ci + glyph::MARKS) & 1) != 0 {
            c.set_u16(ci + glyph::U0, 0xC);
            c.set_u16(ci + glyph::V0, 8);
            c.set_u16(ci + glyph::U1, 0x18);
            c.set_u16(ci + glyph::V1, 0x10);
            c.set_u16(ci + glyph::WIDTH, 0xC);
            c.set_u16(ci + glyph::CLUT, 0);
            let y0 = c.i16(tmp + text_item::BOX_Y0) as i32 - 7;
            c.set_u16(tmp + text_item::BOX_Y0, y0 as u16);
            let x0 = c.i16(tmp + text_item::BOX_X0) as i32 + 5;
            c.set_u16(tmp + text_item::BOX_X0, x0 as u16);
            to_adp_glyph_fill(c, tmp, ci);
            to_adp_glyph_edge(c, tmp, ci);
        } else {
            c.set_u16(ci + glyph::U0, 0xC);
            c.set_u16(ci + glyph::V0, 8);
            c.set_u16(ci + glyph::U1, 0x18);
            c.set_u16(ci + glyph::V1, 0x10);
            c.set_u16(ci + glyph::WIDTH, 0xC);
            c.set_u16(ci + glyph::CLUT, 1);
            let y0 = c.i16(tmp + text_item::BOX_Y0) as i32 - 7;
            c.set_u16(tmp + text_item::BOX_Y0, y0 as u16);
            let x0 = c.i16(tmp + text_item::BOX_X0) as i32 + 5;
            c.set_u16(tmp + text_item::BOX_X0, x0 as u16);
            to_adp_glyph_fill(c, tmp, ci);
            to_adp_glyph_edge(c, tmp, ci);
        }
    });
    let x0 = c.i16(it + text_item::BOX_X0) as i32 + 5;
    c.set_u16(it + text_item::BOX_X0, x0 as u16);
}

pub fn to_mkp_set_env_window_sheet(c: &mut Ctx) {
    gif_put(c, 0x1000000000008000 | 6, 0xE);
    gif_put(c, 0, 0x3F);
    gif_put(c, 0xF, 0x47);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0x2005D40621313E00, 6);
    gif_put(c, 0x60, 0x14);
    gif_put(c, 0, 8);
    ctrl_pkt(c);
}

pub fn to_mkp_hand_cursor_reset_scissor(c: &mut Ctx, a: i32, b: i32, flag: i32) {
    make_pkt_scissor(c, 0, 0, 0x1FF, 0x19F);
    if flag == 0 {
        mkp_shape_xy(c, 0x2D, a, b);
    }
    ctrl_pkt(c);
}

pub fn to_copy_frame_buff(c: &mut Ctx, sbp: i32, dbp: i32, psm: i32) {
    gif_put(c, 0x4000000000008001, 0xEEEE);
    let bitbltbuf = gs_set_bitbltbuf(
        sbp as i64 as u64,
        8,
        psm as i64 as u64,
        dbp as i64 as u64,
        8,
        psm as i64 as u64,
    );
    gif_put(c, bitbltbuf, 0x50);
    gif_put(c, 0, 0x51);
    gif_put(c, 0xE000000200, 0x52);
    gif_put(c, 2, 0x53);
    ctrl_pkt(c);
}

pub fn to_set_poly_g4a_xywh(c: &mut Ctx, q: u32, x: i32, y: i32, w: i32, h: i32) {
    let x1 = x.wrapping_add(w);
    let y1 = y.wrapping_add(h);
    c.set_u16(q + quad::X + 4, x as u16);
    c.set_u16(q + quad::X, x as u16);
    c.set_u16(q + quad::X + 6, x1 as u16);
    c.set_u16(q + quad::X + 2, x1 as u16);
    c.set_u16(q + quad::Y + 2, y as u16);
    c.set_u16(q + quad::Y, y as u16);
    c.set_u16(q + quad::Y + 6, y1 as u16);
    c.set_u16(q + quad::Y + 4, y1 as u16);
}

pub fn to_set_poly_g4a_xy4(c: &mut Ctx, q: u32, x0: i32, y0: i32, x1: i32, y1: i32) {
    c.set_u16(q + quad::X + 4, x0 as u16);
    c.set_u16(q + quad::X, x0 as u16);
    c.set_u16(q + quad::X + 6, x1 as u16);
    c.set_u16(q + quad::X + 2, x1 as u16);
    c.set_u16(q + quad::Y + 2, y0 as u16);
    c.set_u16(q + quad::Y, y0 as u16);
    c.set_u16(q + quad::Y + 6, y1 as u16);
    c.set_u16(q + quad::Y + 4, y1 as u16);
}

pub fn to_set_poly_g4a_rgba(c: &mut Ctx, q: u32, i: u32, r: u8, g: u8, b: u8, a: u8) {
    if i < 4 {
        c.set_u8(q + quad::R + i, r);
        c.set_u8(q + quad::G + i, g);
        c.set_u8(q + quad::B + i, b);
        c.set_u8(q + quad::A + i, a);
    } else {
        for k in [3, 2, 1, 0] {
            c.set_u8(q + quad::R + k, r);
        }
        for k in [3, 2, 1, 0] {
            c.set_u8(q + quad::G + k, g);
        }
        for k in [3, 2, 1, 0] {
            c.set_u8(q + quad::B + k, b);
        }
        for k in [3, 2, 1, 0] {
            c.set_u8(q + quad::A + k, a);
        }
    }
}

pub fn to_draw_poly_g4a(c: &mut Ctx, q: u32) {
    gif_put(c, 0x1000000000000003, 0xE);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0x3000F, 0x47);
    gif_put(c, 0, 8);
    gif_put(c, 0x2026400000008004, 0x41);
    for i in 0..4u32 {
        let (r, g, b, a) = (
            c.u8(q + quad::R + i) as i32,
            c.u8(q + quad::G + i) as i32,
            c.u8(q + quad::B + i) as i32,
            c.u8(q + quad::A + i) as i32,
        );
        words4(c, r, g, b, a);
        let cur = c.word(g_TOPktCursor);
        let x = c.i16(q + quad::X + 2 * i) as i32;
        let y = c.i16(q + quad::Y + 2 * i) as i32;
        c.set_word(cur, ((x + 0x700) << 4) as u32);
        c.set_word(cur + 4, ((y + 0x730) << 4) as u32);
        c.set_word(cur + 8, 0x4000);
        c.set_word(cur + 12, 0);
        c.set_word(g_TOPktCursor, cur + 16);
    }
    ctrl_pkt(c);
}

pub fn to_make_pkt_bar_caps(c: &mut Ctx, x: i32, y: i32, w: i32) {
    bar_caps_header(c);
    let w = w.wrapping_sub(0x87);
    let x1 = x.wrapping_add(0x55);
    let x2 = x1.wrapping_add(w);
    let x3 = x2.wrapping_add(0x57);
    let y1 = y.wrapping_add(0x41);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    xy2(c, 0, 0x42);
    xyz2_offset(c, x, y);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    xy2(c, 0x55, 0x83);
    xyz2_offset(c, x1, y1);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    xy2(c, 0x55, 0x42);
    xyz2_offset(c, x1, y);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    xy2(c, 0x5B, 0x83);
    xyz2_offset(c, x2, y1);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    xy2(c, 0x5B, 0x42);
    xyz2_offset(c, x2, y);
    words4(c, 0x80, 0x80, 0x80, 0x80);
    xy2(c, 0xB2, 0x83);
    xyz2_offset(c, x3, y1);
    ctrl_pkt(c);
}

pub fn to_make_pkt_bar_caps_rgba(c: &mut Ctx, x: i32, y: i32, w: i32, r: i32, g: i32, b: i32, a: i32) {
    bar_caps_header(c);
    let w = if w <= 0xB2 { 0xB2 } else { w };
    let w = w.wrapping_sub(0xAC);
    let x1 = x.wrapping_add(0x55);
    let x2 = x1.wrapping_add(w);
    let x3 = x2.wrapping_add(0x57);
    let y1 = y.wrapping_add(0x41);
    words4(c, r, g, b, a);
    xy2(c, 0, 0);
    xyz2_offset(c, x, y);
    words4(c, r, g, b, a);
    xy2(c, 0x55, 0x41);
    xyz2_offset(c, x1, y1);
    words4(c, r, g, b, a);
    xy2(c, 0x55, 0);
    xyz2_offset(c, x1, y);
    words4(c, r, g, b, a);
    xy2(c, 0x5B, 0x41);
    xyz2_offset(c, x2, y1);
    words4(c, r, g, b, a);
    xy2(c, 0x5B, 0);
    xyz2_offset(c, x2, y);
    words4(c, r, g, b, a);
    xy2(c, 0xB2, 0x41);
    xyz2_offset(c, x3, y1);
    ctrl_pkt(c);
}

pub fn to_make_btl_easy_edge_font_chr_name(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, c0: u32, c1: u32) {
    let r0 = (c0 & 0xFF) as i32;
    let g0 = ((c0 >> 8) & 0xFF) as i32;
    let b0 = ((c0 >> 16) & 0xFF) as i32;
    let a0 = (c0 >> 24) as i32;
    let r1 = (c1 & 0xFF) as i32;
    let g1 = ((c1 >> 8) & 0xFF) as i32;
    let b1 = ((c1 >> 16) & 0xFF) as i32;
    let a1 = (c1 >> 24) as i32;
    gif_put(c, 0x6024C00000008001, 0x4141EE);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0xF, 0x47);
    words4(c, r0, g0, b0, a0);
    xyz_offset(c, x0, y0, 1);
    words4(c, r1, g1, b1, a1);
    xyz_offset(c, x1, y1, 1);
    ctrl_pkt(c);
}

pub fn to_make_pkt_z_clear(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, z: i32) {
    gif_put(c, 0x6020C00000008001, 0x4141EE);
    gif_put(c, 0x8000000044, 0x42);
    gif_put(c, 0x32001, 0x47);
    words4(c, 0, 0, 0, 0);
    xyz_offset(c, x0, y0, z);
    words4(c, 0, 0, 0, 0);
    xyz_offset(c, x1, y1, z);
    ctrl_pkt(c);
}

pub fn to_mkp_set_env_screen_scissor(c: &mut Ctx) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpSetEnvScreenScissor, &[cur.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_window_frame_sheet3e00(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpWindowFrameSheet3E00, &[cur.into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_value_font_s_right(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpValueFontSRight, &[cur.into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_button_icon_code(c: &mut Ctx, s: u32, b: i32, cc: i32) {
    let icon = c.u8(s + 1) as i32 - 0x34;
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpButtonIcon, &[cur.into(), icon.into(), b.into(), cc.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_menu_icon(c: &mut Ctx, a: i32, b: i32, c_arg: i32) {
    let icon = c_arg as u8;
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAddPktMenuIcon, &[cur.into(), a.into(), b.into(), icon.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_make_pkt_btl_icon(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpBtlIcon, &[cur.into(), a.into(), b.into(), cc.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_make_pkt_btl_icon_a(c: &mut Ctx, a: i32, b: i32, cc: i32, d: u8) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(
        c,
        F_TOAdpBtlIconRGBA,
        &[cur.into(), a.into(), b.into(), cc.into(), 0x80u8.into(), 0x80u8.into(), 0x80u8.into(), d.into()],
    );
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_make_pkt_btl_damage_num_rgba(c: &mut Ctx, a: i32, b: i32, cc: i32, d: u8, e: u8, f: u8, g: u8) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(
        c,
        F_TOAdpBtlDamageNumRGBA,
        &[cur.into(), a.into(), b.into(), cc.into(), d.into(), e.into(), f.into(), g.into()],
    );
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_button_icon(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpButtonIcon, &[cur.into(), a.into(), b.into(), cc.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_black_bar_xyw(c: &mut Ctx, a: i32, b: i32, cc: i32, d: u8) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(
        c,
        F_TOAdpBlackBarXYW,
        &[cur.into(), a.into(), b.into(), cc.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), d.into()],
    );
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

pub fn to_mkp_window_frame_sheet3f00(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let cur = c.word(g_TOPktCursor);
    let next: u32 = call(c, F_TOAdpWindowFrameSheet3F00, &[cur.into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TOPktCursor, next);
    ctrl_pkt(c);
}

game! {
    F_TOMkpPlainDrawRegs => to_mkp_plain_draw_regs();
    F_TOGlyphAdvance => to_glyph_advance(u32, u32);
    F_TOAdpGlyphEdge => to_adp_glyph_edge(u32, u32);
    F_TOAdpGlyphFill => to_adp_glyph_fill(u32, u32);
    F_TOAdpGlyphDraw => to_adp_glyph_draw(u32, u32);
    F_TOMkpSetEnvWindowSheet => to_mkp_set_env_window_sheet();
    F_TOMkpHandCursorResetScissor => to_mkp_hand_cursor_reset_scissor(i32, i32, i32);
    F_TOCopyFrameBuff => to_copy_frame_buff(i32, i32, i32);
    F_TOSetPolyG4A_XYWH => to_set_poly_g4a_xywh(u32, i32, i32, i32, i32);
    F_TOSetPolyG4A_XY4 => to_set_poly_g4a_xy4(u32, i32, i32, i32, i32);
    F_TOSetPolyG4A_RGBA => to_set_poly_g4a_rgba(u32, u32, u8, u8, u8, u8);
    F_TODrawPolyG4A => to_draw_poly_g4a(u32);
    F_TOMakePktBarCaps => to_make_pkt_bar_caps(i32, i32, i32);
    F_TOMakePktBarCapsRGBA => to_make_pkt_bar_caps_rgba(i32, i32, i32, i32, i32, i32, i32);
    F_ToMakeBtlEasyEdgeFontChrName => to_make_btl_easy_edge_font_chr_name(i32, i32, i32, i32, u32, u32);
    F_TOMakePktZClear => to_make_pkt_z_clear(i32, i32, i32, i32, i32);
    F_TOMkpSetEnvScreenScissor => to_mkp_set_env_screen_scissor();
    F_TOMkpWindowFrameSheet3E00 => to_mkp_window_frame_sheet3e00(i32, i32, i32, i32);
    F_TOMkpValueFontSRight => to_mkp_value_font_s_right(i32, i32, i32, i32);
    F_TOMkpButtonIconCode => to_mkp_button_icon_code(u32, i32, i32);
    F_TOMkpMenuIcon => to_mkp_menu_icon(i32, i32, i32);
    F_TOMakePktBtlIcon => to_make_pkt_btl_icon(i32, i32, i32);
    F_TOMakePktBtlIconA => to_make_pkt_btl_icon_a(i32, i32, i32, u8);
    F_TOMakePktBtlDamageNumRGBA => to_make_pkt_btl_damage_num_rgba(i32, i32, i32, u8, u8, u8, u8);
    F_TOMkpButtonIcon => to_mkp_button_icon(i32, i32, i32);
    F_TOMkpBlackBarXYW => to_mkp_black_bar_xyw(i32, i32, i32, u8);
    F_TOMkpWindowFrameSheet3F00 => to_mkp_window_frame_sheet3f00(i32, i32, i32, i32);
}
