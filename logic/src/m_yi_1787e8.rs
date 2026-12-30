//! GS text drawing with the 8x8 and 8x16 bitmap fonts, the three-segment meter, and the matrix dump.
use crate::prelude::*;

const F_FlushCache: u32 = 0x002f8660;
const F_Sg_GetDBuffDC: u32 = 0x0011a538;
const F_fptodp: u32 = 0x002ed038;
const F_printf: u32 = 0x002ef240;
const F_sceDmaGetChan: u32 = 0x002db6d8;
const F_sceDmaSendN: u32 = 0x002dbb00;
const F_sceDmaSync: u32 = 0x002dbf78;
const F_sceGsSyncPath: u32 = 0x002da610;
const F_strlen: u32 = 0x002f0840;
const F_g_YiAsciiFont8x8: u32 = 0x0017a600;
const F_g_YiAsciiFont8x16: u32 = 0x00186c00;
const F_yiSetGsPrintDbuff: u32 = 0x001787e8;
const F_yiPrintGs8: u32 = 0x00178800;
const F_yiPrintGs: u32 = 0x00178c08;
const F_yiDrawThreeSegmentMeter: u32 = 0x00179a10;
const F_yiDumpMatrix: u32 = 0x0017a110;
const g_YiGsPrintDbuff: u32 = 0x0030e9e0;
const D_0030E9E4: u32 = 0x0030e9e4;
const g_YiGsPacketBuf: u32 = 0x0065b550;
const g_YiPrintGlyphPixels: u32 = 0x0065f550;
const g_YiColorTransGray: u32 = 0x0056c3c0;
const g_YiColorTransDarkGray: u32 = 0x0056c3c8;
const g_YiColorTransGreen: u32 = 0x0056c3d0;
const g_YiColorTransRed: u32 = 0x0056c3d8;
const g_YiColorTransBlue: u32 = 0x0056c3e0;
const g_YiMatrixElemFmt: u32 = 0x0056c3e8;
const g_YiDumpMatrixNewlineStr: u32 = 0x0056c3f0;

mod dbuff {
    pub const DISP_SIZE: u32 = 0x28;
}

mod disp_env {
    pub const DISPFB: u32 = 0x10;
}

mod r2qw {
    pub const SIZE: u32 = 0x10;
}

#[derive(Clone, Copy)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

fn read_color(c: &Ctx, a: u32) -> Color {
    Color { r: c.u8(a), g: c.u8(a + 1), b: c.u8(a + 2), a: c.u8(a + 3) }
}

fn color_word(col: Color) -> u32 {
    col.r as u32 | (col.g as u32) << 8 | (col.b as u32) << 16 | (col.a as u32) << 24
}

fn rgbaq(col: Color, q: u64) -> u64 {
    col.r as u64 | (col.g as u64) << 8 | (col.b as u64) << 16 | (col.a as u64) << 24 | q << 32
}

fn xyz_val(x: u32, y: u32, z: u32) -> u64 {
    x as u64 | (y as u64) << 16 | (z as u64) << 32
}

fn set_gs_reg(c: &mut Ctx, p: u32, val: u64, reg: u32) {
    c.set_word(p, val as u32);
    c.set_word(p + 4, (val >> 32) as u32);
    c.set_word(p + 8, reg);
    c.set_word(p + 12, 0);
}

fn set_gs_reg32(c: &mut Ctx, p: u32, lo: u32, hi: u32, reg: u32) {
    c.set_word(p, lo);
    c.set_word(p + 4, hi);
    c.set_word(p + 8, reg);
    c.set_word(p + 12, 0);
}

fn set_gs_xyz(c: &mut Ctx, p: u32, x: u32, y: u32, z: u32, reg: u32) {
    set_gs_reg(c, p, xyz_val(x, y, z), reg);
}

fn set_gs_xyz_s(c: &mut Ctx, p: u32, x: u32, y: i64, z: u32, reg: u32) {
    set_gs_reg(c, p, x as u64 | (y as u64) << 16 | (z as u64) << 32, reg);
}

/// Frame buffer position, width and pixel format of display buffer `disp`.
fn dispfb_fields(c: &Ctx, disp: u32) -> (u32, u32, u32) {
    let fbp = c.word(disp + disp_env::DISPFB) & 0x1FF;
    let d = c.long(disp + disp_env::DISPFB);
    let fbw = (d >> 9) as u32 & 0x3F;
    let psm = (d >> 15) as u32 & 0x1F;
    (fbp, fbw, psm)
}

/// Writes one row of 8 glyph pixels into the glyph buffer.
fn put_glyph_row(c: &mut Ctx, row: u32, bits: u8, bg: u32) {
    let mut bits = bits;
    for j in 0..8u32 {
        let v = if bits & 0x80 != 0 { 0xFFFF_FFFF } else { bg };
        c.set_word(g_YiPrintGlyphPixels + (row * 2 + j / 4) * 16 + (j % 4) * 4, v);
        bits <<= 1;
    }
}

/// Builds and sends the GS packet that draws the glyph buffer at (x, y).
fn print_glyph_packet(c: &mut Ctx, dbuf_idx: i32, x: i32, y: i32, height: u64, tag: u32, units: u32) {
    let pkt = g_YiGsPacketBuf;
    c.set_word(pkt, 0);
    c.set_word(pkt + 4, 0x10030000);
    c.set_word(pkt + 8, 0x0E);
    c.set_word(pkt + 12, 0);
    let mut p = pkt + r2qw::SIZE;

    let db = c.word(g_YiGsPrintDbuff);
    let idx = if dbuf_idx & 1 != 0 { 1 } else { 0 };
    let (fbp, fbw, mut psm) = dispfb_fields(c, db + idx * dbuff::DISP_SIZE);
    if psm == 1 {
        psm = 0;
    }
    set_gs_reg(c, p, ((fbp as u64) << 37) | ((fbw as u64) << 48) | ((psm as u64) << 56), 0x50);
    p += r2qw::SIZE;
    set_gs_reg(c, p, 0x20000, 0x47);
    p += r2qw::SIZE;
    set_gs_reg(c, p, ((x as i64 as u64) << 32) | ((y as i64 as u64) << 48), 0x51);
    p += r2qw::SIZE;
    set_gs_reg(c, p, 8 | (height << 32), 0x52);
    p += r2qw::SIZE;
    set_gs_reg(c, p, 0, 0x53);
    p += r2qw::SIZE;

    let w0 = c.word(pkt) | ((p - pkt) / 16 - 1);
    c.set_word(pkt, w0);

    c.set_word(p + 4, 0x08000000);
    c.set_word(p, tag);
    c.set_word(p + 8, 0);
    c.set_word(p + 12, 0);
    p += r2qw::SIZE;

    for i in 0..units {
        for j in 0..4u32 {
            let v = c.word(g_YiPrintGlyphPixels + i * 16 + j * 4);
            c.set_word(p + j * 4, v);
        }
        p += r2qw::SIZE;
    }

    let n = (p - pkt) / 16;
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0i32.into(), 0x100i32.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    call::<()>(c, F_sceDmaSendN, &[ch.into(), pkt.into(), (n as i32).into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0i32.into(), 0x1000i32.into()]);
}

pub fn yi_set_gs_print_dbuff(c: &mut Ctx, a: u32, b: i32) {
    c.set_word(g_YiGsPrintDbuff, a);
    c.set_int(D_0030E9E4, b);
}

pub fn yi_print_gs8(c: &mut Ctx, text: u32, x0: i32, y0: i32, center: i32, rgba: u32) {
    let dbuf_idx = with_stack(c, 4, |c, p| {
        let db = call::<u32>(c, F_Sg_GetDBuffDC, &[p.into()]);
        c.set_word(g_YiGsPrintDbuff, db);
        c.int(p)
    });
    let mut x = x0;
    let mut y = y0;
    let bg = color_word(read_color(c, rgba));
    if center != 0 {
        let len = call::<i32>(c, F_strlen, &[text.into()]);
        x = x.wrapping_sub(len.wrapping_mul(4));
    }
    let mut s = text;
    while c.u8(s) != 0 {
        if c.u8(s) == b'\n' {
            x = x0;
            y = y.wrapping_add(8);
            s += 1;
        } else {
            let mut glyph = F_g_YiAsciiFont8x8.wrapping_add(((c.u8(s) as i32 - 0x20) * 8) as u32);
            for i in 0..8u32 {
                let bits = c.u8(glyph);
                glyph += 1;
                put_glyph_row(c, i, bits, bg);
            }
            print_glyph_packet(c, dbuf_idx, x, y, 8, 0x8010, 16);
            s += 1;
            x = x.wrapping_add(8);
        }
    }
}

pub fn yi_print_gs(c: &mut Ctx, text: u32, x0: i32, y0: i32, max_cols: u32, max_rows: u32, center: i32, rgba: u32) {
    let dbuf_idx = with_stack(c, 4, |c, p| {
        let db = call::<u32>(c, F_Sg_GetDBuffDC, &[p.into()]);
        c.set_word(g_YiGsPrintDbuff, db);
        c.int(p)
    });
    let mut x = x0;
    let mut y = y0;
    let mut cur_col: u32 = 0;
    let mut cur_row: u32 = 0;
    let bg = color_word(read_color(c, rgba));
    if center != 0 {
        let len = call::<i32>(c, F_strlen, &[text.into()]);
        x = x.wrapping_sub(len.wrapping_mul(4));
    }
    let mut s = text;
    while c.u8(s) != 0 {
        let ch = c.u8(s);
        if ch == b'\n' || cur_col >= max_cols {
            if ch == b'\n' {
                s += 1;
            }
            x = x0;
            y = y.wrapping_add(16);
            cur_row = cur_row.wrapping_add(1);
            cur_col = 0;
            if cur_row >= max_rows {
                return;
            }
        } else {
            let mut glyph = F_g_YiAsciiFont8x16;
            if ch >= 0x20 && ch < 0x7E {
                glyph = glyph.wrapping_add(((ch as i32 - 0x20) * 16) as u32);
            }
            for i in 0..16u32 {
                let bits = c.u8(glyph);
                glyph += 1;
                put_glyph_row(c, i, bits, bg);
            }
            print_glyph_packet(c, dbuf_idx, x, y, 16, 0x8020, 32);
            s += 1;
            x = x.wrapping_add(8);
            cur_col += 1;
        }
    }
}

pub fn yi_draw_three_segment_meter(c: &mut Ctx, buf: u32, v1: u32, v2: u32, v3: u32, flag: i32) {
    let c1 = read_color(c, g_YiColorTransGray);
    let c2 = read_color(c, g_YiColorTransDarkGray);
    let c3 = read_color(c, g_YiColorTransGreen);
    let c4 = read_color(c, g_YiColorTransRed);
    let c5 = read_color(c, g_YiColorTransBlue);

    let mut p = buf;
    set_gs_reg32(c, p, 0x8000, 0x11030000, 0xE);
    p += r2qw::SIZE;
    set_gs_reg32(c, p, 0x20000, 0, 0x47);
    p += r2qw::SIZE;
    set_gs_reg32(c, p, 0x44, 0, 0x42);
    p += r2qw::SIZE;

    let y: i32 = if flag != 0 { 0x8C0 } else { 0x860 };

    set_gs_reg(c, p, rgbaq(c2, 1), 1);
    p += r2qw::SIZE;
    set_gs_reg32(c, p, 0x46, 0, 0);
    p += r2qw::SIZE;
    set_gs_xyz_s(c, p, 0x70C0, ((y - 1) << 4) as i64, 0x800000, 0xD);
    p += r2qw::SIZE;
    set_gs_xyz(c, p, 0x8F40, ((y + 9) << 4) as u32, 0x800000, 0x5);
    p += r2qw::SIZE;

    let mut shift: u32 = 0;
    while (v1 >> shift) >= 0x1E0 || (v2 >> shift) >= 0x1E0 || (v3 >> shift) >= 0x1E0 {
        shift += 1;
    }

    let mut step: i32 = 0x104;
    while ((step as u32) >> shift) < 0x1E0 {
        let tx = ((step as u32) >> shift) + 0x710;
        set_gs_reg32(c, p, 1, 0, 0);
        p += r2qw::SIZE;
        set_gs_reg(c, p, rgbaq(c1, 1), 1);
        p += r2qw::SIZE;
        set_gs_xyz(c, p, tx << 4, (y << 4) as u32, 0x800000, 0xD);
        p += r2qw::SIZE;
        set_gs_xyz(c, p, tx << 4, ((y + 8) << 4) as u32, 0x800000, 0x5);
        p += r2qw::SIZE;
        step += 0x104;
    }

    set_gs_reg32(c, p, 6, 0, 0);
    p += r2qw::SIZE;
    set_gs_reg(c, p, rgbaq(c5, 1), 1);
    p += r2qw::SIZE;
    let xyz0 = 0x7100u64 | (((y + 2) << 4) as u64) << 16 | 0x800000u64 << 32;
    set_gs_reg(c, p, xyz0, 0xD);
    p += r2qw::SIZE;
    let xyz1 = (((v1 >> shift) + 0x710) << 4) as u64 | (((y + 4) << 4) as u64) << 16 | 0x800000u64 << 32;
    set_gs_reg(c, p, xyz1, 0x5);
    p += r2qw::SIZE;
    set_gs_reg(c, p, rgbaq(c3, 1), 1);
    p += r2qw::SIZE;
    set_gs_reg(c, p, xyz1, 0xD);
    p += r2qw::SIZE;
    let xyz2 = (((v2 >> shift) + 0x710) << 4) as u64 | (((y + 6) << 4) as u64) << 16 | 0x800000u64 << 32;
    set_gs_reg(c, p, xyz2, 0x5);
    p += r2qw::SIZE;
    set_gs_reg(c, p, rgbaq(c4, 1), 1);
    p += r2qw::SIZE;
    set_gs_reg(c, p, xyz2, 0xD);
    p += r2qw::SIZE;
    set_gs_reg(c, p, xyz_val((((v3 >> shift) + 0x710) << 4), ((y + 8) << 4) as u32, 0x800000), 0x5);
    p += r2qw::SIZE;

    let n = (p - buf) / 16;
    let w0 = c.word(buf) | (n - 1);
    c.set_word(buf, w0);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    call::<()>(c, F_sceDmaSendN, &[ch.into(), buf.into(), (n as i32).into()]);
}

pub fn yi_dump_matrix(c: &mut Ctx, m: u32) {
    for i in 0..4u32 {
        for j in 0..4u32 {
            let v = c.float(m + (i * 4 + j) * 4);
            let d = call::<u64>(c, F_fptodp, &[v.into()]);
            call::<i32>(c, F_printf, &[g_YiMatrixElemFmt.into(), d.into()]);
        }
        call::<i32>(c, F_printf, &[g_YiDumpMatrixNewlineStr.into()]);
    }
    call::<i32>(c, F_printf, &[g_YiDumpMatrixNewlineStr.into()]);
}

game! {
    F_yiSetGsPrintDbuff => yi_set_gs_print_dbuff(u32, i32);
    F_yiPrintGs8 => yi_print_gs8(u32, i32, i32, i32, u32);
    F_yiPrintGs => yi_print_gs(u32, i32, i32, u32, u32, i32, u32);
    F_yiDrawThreeSegmentMeter => yi_draw_three_segment_meter(u32, u32, u32, u32, i32);
    F_yiDumpMatrix => yi_dump_matrix(u32);
}
