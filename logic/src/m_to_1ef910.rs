//! Display-list packets of the menus and battle screens: screen size, GIF packet cursor, box, font, scissor and frame packets.
use crate::prelude::*;

mod glyph {
    pub const TBP: u32 = 0x0;
    pub const PSM: u32 = 0x2;
    pub const CLUT: u32 = 0x4;
    pub const U0: u32 = 0x6;
    pub const V0: u32 = 0x8;
    pub const U1: u32 = 0xa;
    pub const V1: u32 = 0xc;
    pub const OFFSET_Y: u32 = 0xe;
    pub const WIDTH: u32 = 0x10;
    pub const HEIGHT: u32 = 0x12;
}

mod text_item {
    pub const COL: u32 = 0x0;
    pub const BOX_X0: u32 = 0x4;
    pub const BOX_Y0: u32 = 0x6;
    pub const F12: u32 = 0x12;
    pub const F13: u32 = 0x13;
    pub const SIZE: u32 = 0x14;
}

/// Current GIF packet quadword (GIF_CUR).
fn gif_cur(c: &Ctx) -> u32 {
    c.word(g_TOPktCursor)
}

/// Advances the packet cursor by one quadword (GIF_NEXT).
fn gif_next(c: &mut Ctx) {
    let p = c.word(g_TOPktCursor);
    c.set_word(g_TOPktCursor, p.wrapping_add(16));
}

/// One GIF A+D entry (GIF_AD).
fn gif_ad(c: &mut Ctx, data: u64, reg: u64) {
    let p = gif_cur(c);
    c.set_long(p, data);
    c.set_long(p.wrapping_add(8), reg);
    gif_next(c);
}

/// C int to 64-bit unsigned, sign-extended as C does.
fn sx(v: i32) -> u64 {
    v as i64 as u64
}

/// SCE_GS_SET_TEX0.
fn sce_tex0(tbp0: i32, tbw: i32, psm: i32, tw: i32, th: i32, tcc: i32, tfx: i32, cbp: i32, cpsm: i32, csm: i32, csa: i32, cld: i32) -> u64 {
    sx(tbp0)
        | (sx(tbw) << 14)
        | (sx(psm) << 20)
        | (sx(tw) << 26)
        | (sx(th) << 30)
        | (sx(tcc) << 34)
        | (sx(tfx) << 35)
        | (sx(cbp) << 37)
        | (sx(cpsm) << 51)
        | (sx(csm) << 55)
        | (sx(csa) << 56)
        | (sx(cld) << 61)
}

/// The four colour bytes of a text item.
fn col_rgba(c: &Ctx, it: u32) -> [i32; 4] {
    [
        i32::from(c.u8(it + text_item::COL)),
        i32::from(c.u8(it + text_item::COL + 1)),
        i32::from(c.u8(it + text_item::COL + 2)),
        i32::from(c.u8(it + text_item::COL + 3)),
    ]
}

/// Signed int division as the PS2 divider gives it, including a zero divisor (quotient -1 or 1).
fn c_div(n: i32, d: i32) -> i32 {
    if d == 0 {
        if n < 0 { 1 } else { -1 }
    } else {
        n.wrapping_div(d)
    }
}

pub fn to_init_screen(c: &mut Ctx) {
    to_set_screen_wh(c, 0x200, 0x1a0);
    let ch: u32 = call(c, F_sceDmaGetChan, &[1i32.into()]);
    c.set_word(g_TODmaChannel, ch);
}

pub fn to_open_pktbuff(c: &mut Ctx) {
    let buf = c.word(g_TOPktBuf);
    c.set_word(g_TOPktCursor, buf);
    let cur = gif_cur(c);
    c.set_long(cur, 0);
    c.set_long(cur.wrapping_add(8), 0);
    c.set_word(cur, 0x7000_0000);
    gif_next(c);
    gif_ad(c, 0, 0);
}

pub fn to_close_pktbuff(c: &mut Ctx) {
    let buf = c.word(g_TOPktBuf);
    let cur = c.word(g_TOPktCursor);
    let n = (cur.wrapping_sub(buf) as i32) >> 4;
    let w0 = c.word(buf);
    c.set_word(buf, w0 | n.wrapping_sub(1) as u32);
    c.set_word(buf.wrapping_add(28), (n.wrapping_sub(2) as u32) | 0x5000_0000);
}

pub fn to_draw_kick(c: &mut Ctx) {
    let buf = c.word(g_TOPktBuf);
    let cur = c.word(g_TOPktCursor);
    if ((cur.wrapping_sub(buf) as i32) >> 4) >= 3 {
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        let ch = c.word(g_TODmaChannel);
        let pkt = c.word(g_TOPktBuf);
        call::<()>(c, F_sceDmaSend, &[ch.into(), pkt.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    }
}

pub fn to_ctrl_pkt(c: &mut Ctx) {
    if c.int(g_TOAddPktEnabled) != 0 {
        let cur = c.word(g_TOPktCursor);
        let limit = c.int(g_TOPktBuffKickLimit) as u32;
        if !(cur < limit) {
            to_close_pktbuff(c);
            to_draw_kick(c);
            to_open_pktbuff(c);
        }
    }
}

pub fn to_get_pkt_adrs(c: &mut Ctx) -> u32 {
    c.word(g_TOPktCursor)
}

pub fn to_get_free_buff_adrs(_c: &mut Ctx) -> u32 {
    g_TOFreeBuff
}

pub fn to_set_pkt_buff_adrs(c: &mut Ctx, base: i32, off1: i32, off2: i32) {
    c.set_word(g_TOPktBuf, base as u32);
    c.set_int(g_TOPktBufEnd, base.wrapping_add(off1));
    c.set_int(g_TOPktBuffKickLimit, base.wrapping_add(off2));
}

pub fn to_set_screen_wh(c: &mut Ctx, a: i16, b: i16) {
    c.set_u16(g_TOScreenWidth, a as u16);
    c.set_u16(g_TOScreenHeight, b as u16);
}

pub fn to_get_screen_wh(c: &mut Ctx, a: u32, b: u32) {
    let w = c.u16(g_TOScreenWidth);
    c.set_u16(a, w);
    let h = c.u16(g_TOScreenHeight);
    c.set_u16(b, h);
}

pub fn to_btl_init_gs(c: &mut Ctx) {
    gif_ad(c, 0x1000_0000_0000_8000 | 6, 0xe);
    call::<()>(c, F_TOGsTEXFLUSH, &[]);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(
        c,
        F_TOGsTEX0,
        &[0x3c00i32.into(), 4i32.into(), 0x13i32.into(), 8i32.into(), 9i32.into(), 1i32.into(), 0i32.into(), 0x2eb8i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into()],
    );
    call::<()>(c, F_TOGsTEX1, &[0i32.into(), 0i32.into(), 1i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsCLAMP, &[1i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_sample_blue_window_xy2(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32) {
    gif_ad(c, 0x70A6_4000_0000_8001, 0x0441_441E);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsWords4, &[0x10i32.into(), 0x10i32.into(), 0x70i32.into(), 0x58i32.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x0.into(), y0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x1.into(), y0.into()]);
    call::<()>(c, F_TOGsWords4, &[0x50i32.into(), 0x50i32.into(), 0x50i32.into(), 0x60i32.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x0.into(), y1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x1.into(), y1.into()]);
    to_ctrl_pkt(c);
}

pub fn to_adp_box_xy2_rgba(c: &mut Ctx, p: u32, x0: i32, y0: i32, x1: i32, y1: i32, r: i32, g: i32, b: i32, a: i32) -> u32 {
    let mut p = p;
    c.set_long(p, 0x50A3_4000_0000_8001);
    c.set_long(p.wrapping_add(8), 0x441EE);
    p = call::<u32>(
        c,
        F_TOAdpALPHA,
        &[p.wrapping_add(16).into(), 0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()],
    );
    p = call::<u32>(
        c,
        F_TOAdpTEST,
        &[p.into(), 1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()],
    );
    let mut q: u32 = call(c, F_TOAdpWords4, &[p.into(), r.into(), g.into(), b.into(), a.into()]);
    q = call::<u32>(c, F_TOAdpXYZ2Offset, &[q.into(), x0.into(), y0.into()]);
    call::<u32>(c, F_TOAdpXYZ2Offset, &[q.into(), x1.into(), y1.into()])
}

pub fn to_make_pkt_box_xy2_rgba(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, r: i32, g: i32, b: i32, a: i32) {
    gif_ad(c, 0x50A3_4000_0000_8001, 0x441EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsWords4, &[r.into(), g.into(), b.into(), a.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x0.into(), y0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x1.into(), y1.into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_box_xywhrgba(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, r: i32, g: i32, b: i32, a: i32) {
    gif_ad(c, 0x50A3_4000_0000_8001, 0x441EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsWords4, &[r.into(), g.into(), b.into(), a.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.wrapping_add(h).into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_direct_box_xywh(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, r: i32, g: i32, b: i32, a: i32) {
    gif_ad(c, 0x4003_4000_0000_8001, 0x441E);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsWords4, &[r.into(), g.into(), b.into(), a.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.wrapping_add(h).into()]);
    to_ctrl_pkt(c);
}

pub fn to_draw_box_xy2_rgba(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, r: i32, g: i32, b: i32, a: i32) {
    gif_ad(c, 0x50A3_4000_0000_8001, 0x441EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsWords4, &[r.into(), g.into(), b.into(), a.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x0.into(), y0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x1.into(), y1.into()]);
    to_ctrl_pkt(c);
}

pub fn to_draw_box_xywhrgba(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, r: i32, g: i32, b: i32, a: i32) {
    gif_ad(c, 0x50A3_4000_0000_8001, 0x441EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsWords4, &[r.into(), g.into(), b.into(), a.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.wrapping_add(h).into()]);
    to_ctrl_pkt(c);
}

pub fn to_draw_box_xywhc2(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, c0: u32, c1: u32) {
    gif_ad(c, 0xA026_4000_0000_8001, 0x41_4141_41EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.wrapping_add(h).into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.wrapping_add(h).into()]);
    to_ctrl_pkt(c);
}

pub fn to_draw_box_xy2c2(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, c0: u32, c1: u32) {
    gif_ad(c, 0xA026_4000_0000_8001, 0x41_4141_41EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x0.into(), y0.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x1.into(), y0.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x0.into(), y1.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x1.into(), y1.into()]);
    to_ctrl_pkt(c);
}

pub fn to_draw_box_xywhc2fw(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, c0: u32, c1: u32, maxw: i32) {
    let r0 = (c0 & 0xFF) as i32;
    let g0 = ((c0 >> 8) & 0xFF) as i32;
    let b0 = ((c0 >> 16) & 0xFF) as i32;
    let r1 = ((c1 & 0xFF) as i32) - r0;
    let g1 = (((c1 >> 8) & 0xFF) as i32) - g0;
    let b1 = (((c1 >> 16) & 0xFF) as i32) - b0;
    let r = c_div(r1.wrapping_mul(w), maxw).wrapping_add(r0);
    let g = c_div(g1.wrapping_mul(w), maxw).wrapping_add(g0);
    let b = c_div(b1.wrapping_mul(w), maxw).wrapping_add(b0);
    let mut cm = (r as u32) | 0x8000_0000;
    cm |= ((b << 16) | (g << 8)) as u32;

    gif_ad(c, 0xA026_4000_0000_8001, 0x41_4141_41EE);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[cm.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[c0.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.into(), y.wrapping_add(h).into()]);
    call::<()>(c, F_TOGsDirectRGBA2, &[cm.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[x.wrapping_add(w).into(), y.wrapping_add(h).into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_movie_font1612(c: &mut Ctx, it: u32, ci: u32) {
    // The copy sits 0x50 below the entry, as in the original frame.
    with_stack(c, 0x40, |c, tmp| {
        for i in 0..text_item::SIZE {
            let b = c.u8(it + i);
            c.set_u8(tmp + i, b);
        }
        let y0 = c.i16(tmp + text_item::BOX_Y0);
        c.set_u16(tmp + text_item::BOX_Y0, y0.wrapping_add(1) as u16);
        match c.u8(it + text_item::F12) {
            3 => {
                to_make_pkt_font_l_italic_edge(c, it, ci);
                to_make_pkt_font_l_italic_edge(c, tmp, ci);
                to_make_pkt_font_l_italic_font(c, it, ci);
                to_make_pkt_font_l_italic_font(c, tmp, ci);
            }
            _ => {
                to_make_pkt_movie_font1612_edge(c, it, ci);
                to_make_pkt_movie_font1612_edge(c, tmp, ci);
                to_make_pkt_movie_font1612_font(c, it, ci);
                to_make_pkt_movie_font1612_font(c, tmp, ci);
            }
        }
        let x0 = i32::from(c.i16(it + text_item::BOX_X0));
        let w = i32::from(c.i16(ci + glyph::WIDTH));
        c.set_u16(it + text_item::BOX_X0, (x0 + w + 4) as u16);
    });
}

pub fn to_make_pkt_movie_font1612_font(c: &mut Ctx, it: u32, ci: u32) {
    let mut col: i32 = 0x2EB8;
    gif_ad(c, 0x90AB_4000_0000_8001, 0x0004_3431_EEEE);
    let mut row = (c.u8(it + text_item::F13) & 0xF) as i32;
    if row >= 8 {
        col = 0x2EBC;
        row -= 8;
    }
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), 0x13i32.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), col.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into()]);
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), psm.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), col.into(), 0i32.into(), 0i32.into(), (row * 2 + clut).into(), 0i32.into()]);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), 0x60i32.into()]);
    call::<()>(c, F_TOGsXY2, &[u0.into(), v0.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[x0.into(), (y0 + off_y).into(), 1i32.into()]);
    call::<()>(c, F_TOGsXY2, &[u1.into(), v1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width).into(), (y0 + off_y + height).into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_movie_font1612_edge(c: &mut Ctx, it: u32, ci: u32) {
    gif_ad(c, 0x5000_4000_0000_8001, 0x1EEEE);
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    let csa = ((i32::from(c.u8(it + text_item::F13)) >> 4) << 1) + clut;
    gif_ad(c, 0x2005_D786_9D30_8000 | sx(tbp), 6);
    gif_ad(c, sce_tex0(tbp, 2, psm, 7, 10, 1, 0, 0x2EB8, 0, 0, csa, 0), 6);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOGsWords4, &[0x80i32.into(), 0x80i32.into(), 0x80i32.into(), 0x28i32.into()]);
    gif_ad(c, 0x40AF_4000_0000_800A, 0x4343);
    for i in 0..10u32 {
        let ex = i32::from(c.i8(g_TOMovieFontEdgeOffsets + i * 2));
        let ey = i32::from(c.i8(g_TOMovieFontEdgeOffsets + i * 2 + 1));
        call::<()>(c, F_TOGsXY2, &[u0.into(), v0.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + ex).into(), (y0 + off_y + ey).into()]);
        call::<()>(c, F_TOGsXY2, &[u1.into(), v1.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + ex).into(), (y0 + off_y + height + ey).into()]);
    }
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_font1612(c: &mut Ctx, it: u32, ci: u32) {
    let adv = match c.u8(it + text_item::F12) {
        1 => {
            to_make_pkt_font1612_edge(c, it, ci);
            to_make_pkt_font1612_font(c, it, ci);
            4
        }
        3 => {
            to_make_pkt_font_l_italic_edge(c, it, ci);
            to_make_pkt_font_l_italic_font(c, it, ci);
            4
        }
        _ => {
            to_make_pkt_font1612_shadow(c, it, ci);
            to_make_pkt_font1612_font(c, it, ci);
            2
        }
    };
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let w = i32::from(c.i16(ci + glyph::WIDTH));
    c.set_u16(it + text_item::BOX_X0, (x0 + w + adv) as u16);
}

pub fn to_make_pkt_font1612_font(c: &mut Ctx, it: u32, ci: u32) {
    let mut cbp: i32 = 0x2EB8;
    gif_ad(c, 0x70AB_4000_0000_8001, 0x0434_31EE);
    let mut pal = (c.u8(it + text_item::F13) & 0xF) as i32;
    if pal >= 8 {
        cbp = 0x2EBC;
        pal -= 8;
    }
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), 0x13i32.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), cbp.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into()]);
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), psm.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), cbp.into(), 0i32.into(), 0i32.into(), (pal * 2 + clut).into(), 0i32.into()]);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    call::<()>(c, F_TOGsXY2, &[u0.into(), v0.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[x0.into(), (y0 + off_y).into(), 1i32.into()]);
    call::<()>(c, F_TOGsXY2, &[u1.into(), v1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width).into(), (y0 + off_y + height).into()]);
    to_ctrl_pkt(c);
}

pub fn _to_make_pkt_font1612_font(c: &mut Ctx, it: u32, ci: u32) {
    let mut cbp: i32 = 0x2EB8;
    gif_ad(c, 0x70AB_4000_0000_8001, 0x0434_31EE);
    let mut pal = (c.u8(it + text_item::F13) & 0xF) as i32;
    if pal >= 8 {
        cbp = 0x2EBC;
        pal -= 8;
    }
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), 0x13i32.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), cbp.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into()]);
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), psm.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), cbp.into(), 0i32.into(), 0i32.into(), (pal * 2 + clut).into(), 0i32.into()]);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    call::<()>(c, F_TOGsXY2, &[u0.into(), v0.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[x0.into(), (y0 + off_y).into(), 1i32.into()]);
    call::<()>(c, F_TOGsXY2, &[u1.into(), v1.into()]);
    call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width).into(), (y0 + off_y + height).into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_font1612_shadow(c: &mut Ctx, it: u32, ci: u32) {
    gif_ad(c, 0x70AB_4000_0000_8001, 0x0434_31EE);
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    let csa = ((i32::from(c.u8(it + text_item::F13)) >> 4) << 1) + clut;
    gif_ad(c, 0x4005_D786_9D30_8000 | sx(tbp), 6);
    gif_ad(c, sce_tex0(tbp, 2, psm, 7, 10, 1, 0, 0x2EBC, 0, 0, csa, 0), 6);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    let cur = gif_cur(c);
    c.set_word(cur, ((u0 << 4) + 8) as u32);
    c.set_word(cur.wrapping_add(4), ((v0 << 4) + 8) as u32);
    gif_next(c);
    call::<()>(c, F_TOGsXYZOffset, &[(x0 + 2).into(), (y0 + off_y + 2).into(), 1i32.into()]);
    let cur = gif_cur(c);
    c.set_word(cur, ((u1 << 4) + 8) as u32);
    c.set_word(cur.wrapping_add(4), ((v1 << 4) + 8) as u32);
    gif_next(c);
    call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + 2).into(), (y0 + off_y + height + 2).into()]);
    to_ctrl_pkt(c);
}

pub fn _to_make_pkt_font1612_shadow(c: &mut Ctx, it: u32, ci: u32) {
    gif_ad(c, 0xA0AF_4000_0000_8001, 0x4343_1EEE_EE);
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    let csa = ((i32::from(c.u8(it + text_item::F13)) >> 4) << 1) + clut;
    gif_ad(c, 0x4005_D786_9D30_8000 | sx(tbp), 6);
    gif_ad(c, sce_tex0(tbp, 2, psm, 7, 10, 1, 0, 0x2EBC, 0, 0, csa, 0), 6);
    call::<()>(c, F_TOGsALPHA, &[0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0x80i32.into()]);
    call::<()>(c, F_TOGsTEST, &[1i32.into(), 7i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into()]);
    call::<()>(c, F_TOGsTEX1, &[0i32.into(), 0i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    let cur = gif_cur(c);
    c.set_word(cur, ((u0 << 4) + 8) as u32);
    c.set_word(cur.wrapping_add(4), ((v0 << 4) + 8) as u32);
    gif_next(c);
    call::<()>(c, F_TOGsXYZOffset, &[(x0 + 2).into(), (y0 + off_y + 2).into(), 1i32.into()]);
    let cur = gif_cur(c);
    c.set_word(cur, ((u1 << 4) + 8) as u32);
    c.set_word(cur.wrapping_add(4), ((v1 << 4) + 8) as u32);
    gif_next(c);
    call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + 2).into(), (y0 + off_y + height + 2).into()]);
}

pub fn to_make_pkt_font1612_edge(c: &mut Ctx, it: u32, ci: u32) {
    gif_ad(c, 0x30AF_4000_0000_8001, 0x01EE);
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    let csa = ((i32::from(c.u8(it + text_item::F13)) >> 4) << 1) + clut;
    gif_ad(c, 0x2005_D786_9D30_8000 | sx(tbp), 6);
    gif_ad(c, sce_tex0(tbp, 2, psm, 7, 10, 1, 0, 0x2EB8, 0, 0, csa, 0), 6);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    gif_ad(c, 0x40AF_4000_0000_800A, 0x4343);
    for i in 0..10u32 {
        let ex = i32::from(c.i8(g_TOFontEdgeOffsets + i * 2));
        let ey = i32::from(c.i8(g_TOFontEdgeOffsets + i * 2 + 1));
        call::<()>(c, F_TOGsXY2, &[u0.into(), v0.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + ex).into(), (y0 + off_y + ey).into()]);
        call::<()>(c, F_TOGsXY2, &[u1.into(), v1.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + ex).into(), (y0 + off_y + height + ey).into()]);
    }
    to_ctrl_pkt(c);
}

pub fn _to_make_pkt_font1612_edge(c: &mut Ctx, it: u32, ci: u32) {
    gif_ad(c, 0x30AF_4000_0000_8001, 0x01EE);
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    let csa = ((i32::from(c.u8(it + text_item::F13)) >> 4) << 1) + clut;
    gif_ad(c, 0x2005_D786_9D30_8000 | sx(tbp), 6);
    gif_ad(c, sce_tex0(tbp, 2, psm, 7, 10, 1, 0, 0x2EB8, 0, 0, csa, 0), 6);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    gif_ad(c, 0x40AF_4000_0000_800A, 0x4343);
    for i in 0..10u32 {
        let ex = i32::from(c.i8(g_TOFontEdgeOffsets + i * 2));
        let ey = i32::from(c.i8(g_TOFontEdgeOffsets + i * 2 + 1));
        call::<()>(c, F_TOGsXY2, &[u0.into(), v0.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + ex).into(), (y0 + off_y + ey).into()]);
        call::<()>(c, F_TOGsXY2, &[u1.into(), v1.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + ex).into(), (y0 + off_y + height + ey).into()]);
    }
}

pub fn to_make_pkt_font_l_italic_font(c: &mut Ctx, it: u32, ci: u32) {
    let mut col: i32 = 0x2EB8;
    gif_ad(c, 0xB0AA_4000_0000_8001, 0x0434_3434_31EE);
    let mut row = (c.u8(it + text_item::F13) & 0xF) as i32;
    if row >= 8 {
        col = 0x2EBC;
        row -= 8;
    }
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), 0x13i32.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), col.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into()]);
    call::<()>(c, F_TOGsTEX0, &[tbp.into(), 2i32.into(), psm.into(), 7i32.into(), 0xAi32.into(), 1i32.into(), 0i32.into(), col.into(), 0i32.into(), 0i32.into(), (row * 2 + clut).into(), 0i32.into()]);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    call::<()>(c, F_TOGsXYFrac, &[u0.into(), 8i32.into(), v0.into(), 8i32.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[(x0 + 5).into(), (y0 + off_y).into(), 1i32.into()]);
    call::<()>(c, F_TOGsXYFrac, &[u1.into(), (-4i32).into(), v0.into(), 8i32.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[(x0 + width + 5).into(), (y0 + off_y).into(), 1i32.into()]);
    call::<()>(c, F_TOGsXYFrac, &[u0.into(), 8i32.into(), v1.into(), 8i32.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[x0.into(), (y0 + off_y + height).into(), 1i32.into()]);
    call::<()>(c, F_TOGsXYFrac, &[u1.into(), (-4i32).into(), v1.into(), 8i32.into()]);
    call::<()>(c, F_TOGsXYZOffset, &[(x0 + width).into(), (y0 + off_y + height).into(), 1i32.into()]);
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_font_l_italic_edge(c: &mut Ctx, it: u32, ci: u32) {
    gif_ad(c, 0x30AF_4000_0000_8001, 0x01EE);
    let tbp = i32::from(c.i16(ci + glyph::TBP));
    let psm = i32::from(c.i16(ci + glyph::PSM));
    let clut = i32::from(c.i16(ci + glyph::CLUT));
    let u0 = i32::from(c.i16(ci + glyph::U0));
    let v0 = i32::from(c.i16(ci + glyph::V0));
    let u1 = i32::from(c.i16(ci + glyph::U1));
    let v1 = i32::from(c.i16(ci + glyph::V1));
    let off_y = i32::from(c.i16(ci + glyph::OFFSET_Y));
    let width = i32::from(c.i16(ci + glyph::WIDTH));
    let height = i32::from(c.i16(ci + glyph::HEIGHT));
    let x0 = i32::from(c.i16(it + text_item::BOX_X0));
    let y0 = i32::from(c.i16(it + text_item::BOX_Y0));
    let csa = ((i32::from(c.u8(it + text_item::F13)) >> 4) << 1) + clut;
    gif_ad(c, 0x2005_D786_9D30_8000 | sx(tbp), 6);
    gif_ad(c, sce_tex0(tbp, 2, psm, 7, 10, 1, 0, 0x2EB8, 0, 0, csa, 0), 6);
    let col = col_rgba(c, it);
    call::<()>(c, F_TOGsWords4, &[col[0].into(), col[1].into(), col[2].into(), col[3].into()]);
    gif_ad(c, 0x80AE_4000_0000_800A, 0x4343_4343);
    for i in 0..10u32 {
        let ex = i32::from(c.i8(g_TOFontEdgeOffsets + i * 2));
        let ey = i32::from(c.i8(g_TOFontEdgeOffsets + i * 2 + 1));
        call::<()>(c, F_TOGsXYFrac, &[u0.into(), 8i32.into(), v0.into(), 8i32.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + ex + 5).into(), (y0 + off_y + ey).into()]);
        call::<()>(c, F_TOGsXYFrac, &[u1.into(), (-4i32).into(), v0.into(), 8i32.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + ex + 5).into(), (y0 + off_y + ey).into()]);
        call::<()>(c, F_TOGsXYFrac, &[u0.into(), 8i32.into(), v1.into(), 8i32.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + ex).into(), (y0 + off_y + height + ey).into()]);
        call::<()>(c, F_TOGsXYFrac, &[u1.into(), (-4i32).into(), v1.into(), 8i32.into()]);
        call::<()>(c, F_TOGsXYZ2Offset, &[(x0 + width + ex).into(), (y0 + off_y + height + ey).into()]);
    }
    to_ctrl_pkt(c);
}

pub fn to_make_pkt_scissor(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32) {
    gif_ad(c, 0x1000_0000_0000_8001, 0xE);
    gif_ad(c, sx(x0) | (sx(x1) << 16) | (sx(y0) << 32) | (sx(y1) << 48), 0x40);
}

pub fn to_draw_scissor_xy2(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32) {
    gif_ad(c, 0x1000_0000_0000_8001, 0xE);
    gif_ad(c, sx(x0) | (sx(x1) << 16) | (sx(y0) << 32) | (sx(y1) << 48), 0x40);
}

pub fn to_draw_scissor_xywh(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32) {
    gif_ad(c, 0x1000_0000_0000_8001, 0xE);
    let x1 = x.wrapping_add(w);
    let y1 = y.wrapping_add(h);
    gif_ad(c, sx(x) | (sx(x1) << 16) | (sx(y) << 32) | (sx(y1) << 48), 0x40);
}

pub fn to_make_pkt_frame(c: &mut Ctx, fbp: i32, fbw: i32, psm: i32, fbmsk: i32) {
    gif_ad(c, 0x1000_0000_0000_8001, 0xE);
    gif_ad(c, sx(fbp) | (sx(fbw) << 16) | (sx(psm) << 24) | (sx(fbmsk) << 32), 0x4C);
}

pub fn to_make_pkt_xy_offset(c: &mut Ctx, x: i32, y: i32) {
    gif_ad(c, 0x1000_0000_0000_8001, 0xE);
    gif_ad(c, (sx(y) << 32) | sx(x), 0x18);
}

/// The 9th argument is on the stack.
fn to_adp_box_xy2_rgba_entry(c: &mut Ctx, p: u32, x0: i32, y0: i32, x1: i32, y1: i32, r: i32, g: i32, b: i32) -> u32 {
    let sp = c.u32(29);
    let a = c.word(sp) as i32;
    to_adp_box_xy2_rgba(c, p, x0, y0, x1, y1, r, g, b, a)
}

game! {
    F_TOInitScreen => to_init_screen();
    F_TOOpenPktbuff => to_open_pktbuff();
    F_TOClosePktbuff => to_close_pktbuff();
    F_TODrawKick => to_draw_kick();
    F_TOCtrlPkt => to_ctrl_pkt();
    F_TOGetPktAdrs => to_get_pkt_adrs() -> u32;
    F_TOGetFreeBuffAdrs => to_get_free_buff_adrs() -> u32;
    F_TOSetPktBuffAdrs => to_set_pkt_buff_adrs(i32, i32, i32);
    F_TOSetScreenWH => to_set_screen_wh(i16, i16);
    F_TOGetScreenWH => to_get_screen_wh(u32, u32);
    F_TOBtlInitGS => to_btl_init_gs();
    F_TOMakePktSampleBlueWindowXY2 => to_make_pkt_sample_blue_window_xy2(i32, i32, i32, i32);
    F_TOAdpBoxXY2RGBA => to_adp_box_xy2_rgba_entry(u32, i32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TOMakePktBoxXY2RGBA => to_make_pkt_box_xy2_rgba(i32, i32, i32, i32, i32, i32, i32, i32);
    F_TOMakePktBoxXYWHRGBA => to_make_pkt_box_xywhrgba(i32, i32, i32, i32, i32, i32, i32, i32);
    F_TOMakePktDirectBoxXYWH => to_make_pkt_direct_box_xywh(i32, i32, i32, i32, i32, i32, i32, i32);
    F_TODrawBoxXY2RGBA => to_draw_box_xy2_rgba(i32, i32, i32, i32, i32, i32, i32, i32);
    F_TODrawBoxXYWHRGBA => to_draw_box_xywhrgba(i32, i32, i32, i32, i32, i32, i32, i32);
    F_TODrawBoxXYWHC2 => to_draw_box_xywhc2(i32, i32, i32, i32, u32, u32);
    F_TODrawBoxXY2C2 => to_draw_box_xy2c2(i32, i32, i32, i32, u32, u32);
    F_TODrawBoxXYWHC2FW => to_draw_box_xywhc2fw(i32, i32, i32, i32, u32, u32, i32);
    F_TOMakePktMovieFont1612 => to_make_pkt_movie_font1612(u32, u32);
    F_TOMakePktMovieFont1612Font => to_make_pkt_movie_font1612_font(u32, u32);
    F_TOMakePktMovieFont1612Edge => to_make_pkt_movie_font1612_edge(u32, u32);
    F_TOMakePktFont1612 => to_make_pkt_font1612(u32, u32);
    F_TOMakePktFont1612Font => to_make_pkt_font1612_font(u32, u32);
    F__TOMakePktFont1612Font => _to_make_pkt_font1612_font(u32, u32);
    F_TOMakePktFont1612Shadow => to_make_pkt_font1612_shadow(u32, u32);
    F__TOMakePktFont1612Shadow => _to_make_pkt_font1612_shadow(u32, u32);
    F_TOMakePktFont1612Edge => to_make_pkt_font1612_edge(u32, u32);
    F__TOMakePktFont1612Edge => _to_make_pkt_font1612_edge(u32, u32);
    F_TOMakePktFontLItalicFont => to_make_pkt_font_l_italic_font(u32, u32);
    F_TOMakePktFontLItalicEdge => to_make_pkt_font_l_italic_edge(u32, u32);
    F_TOMakePktScissor => to_make_pkt_scissor(i32, i32, i32, i32);
    F_TODrawScissorXY2 => to_draw_scissor_xy2(i32, i32, i32, i32);
    F_TODrawScissorXYWH => to_draw_scissor_xywh(i32, i32, i32, i32);
    F_TOMakePktFrame => to_make_pkt_frame(i32, i32, i32, i32);
    F_TOMakePktXYOffset => to_make_pkt_xy_offset(i32, i32);
}
