//! Sg: screen effects (flash, fade, blur, filters, focus), accumulation buffer, draw targets and draw environment setup.
use crate::prelude::*;

/// Fields of `struct FxSlot` (and of its signed view `FxSlotSigned`, same offsets).
mod slot {
    pub const KIND: u32 = 0x0;
    pub const R: u32 = 0x1;
    pub const G: u32 = 0x2;
    pub const B: u32 = 0x3;
    pub const COUNTER: u32 = 0x4;
    pub const H6: u32 = 0x6;
    pub const TARGET: u32 = 0x8;
    pub const STEP: u32 = 0xa;
    pub const SIZE: u32 = 0x10;
}

/// Bit fields of the 64-bit GS TEX0 register: (first bit, width).
mod tex0 {
    pub const TBP0: (u32, u32) = (0, 14);
    pub const TBW: (u32, u32) = (14, 6);
    pub const PSM: (u32, u32) = (20, 6);
    pub const TW: (u32, u32) = (26, 4);
    pub const TH: (u32, u32) = (30, 4);
    pub const TCC: (u32, u32) = (34, 1);
    pub const TFX: (u32, u32) = (35, 2);
}

/// `GsTex0Pkt`: the TEX0 register, then the address register.
mod pkt {
    pub const TEX0: u32 = 0;
    pub const ADDR: u32 = 8;
}

/// C bit-field assignment in the 64-bit word at `at`: the other bits are kept.
fn set_field(c: &mut Ctx, at: u32, field: (u32, u32), v: u32) {
    let (lo, width) = field;
    let mask = ((1u64 << width) - 1) << lo;
    let old = c.long(at);
    c.set_long(at, (old & !mask) | (((v as u64) << lo) & mask));
}

/// The texture part of the packet of the quads: the TEX0 fields, then the address register.
fn set_tex0(c: &mut Ctx, p: u32, tbp0: u32, psm: u32) {
    set_field(c, p + pkt::TEX0, tex0::TBP0, tbp0);
    set_field(c, p + pkt::TEX0, tex0::TBW, 8);
    set_field(c, p + pkt::TEX0, tex0::PSM, psm);
    set_field(c, p + pkt::TEX0, tex0::TW, 9);
    set_field(c, p + pkt::TEX0, tex0::TH, 9);
    set_field(c, p + pkt::TEX0, tex0::TCC, 0);
    set_field(c, p + pkt::TEX0, tex0::TFX, 1);
    c.set_long(p + pkt::ADDR, 6);
}

/// C `a / b` on the R5900: a division by zero gives 1 if a is negative, -1 otherwise.
fn div(a: i32, b: i32) -> i32 {
    if b == 0 {
        if a < 0 { 1 } else { -1 }
    } else {
        a.wrapping_div(b)
    }
}

/// `(v & bit) ? 0xFF : 0`
fn ff_if(v: i32, bit: i32) -> i32 {
    if (v & bit) != 0 { 0xFF } else { 0 }
}

fn or_filter_mask(c: &mut Ctx, bits: i32) {
    let v = c.int(g_SgFilterActiveMask) | bits;
    c.set_int(g_SgFilterActiveMask, v);
}

/// `s->counter--`
fn dec_counter(c: &mut Ctx, s: u32) {
    let n = c.i16(s + slot::COUNTER).wrapping_sub(1);
    c.set_u16(s + slot::COUNTER, n as u16);
}

/// Address of `g_SgFocusTable[i]`.
fn focus_at(i: i32) -> u32 {
    g_SgFocusTable.wrapping_add((i as u32).wrapping_mul(4))
}

pub fn sg_flash(c: &mut Ctx, frames: i32, r: i32, g: i32, blue: i32) {
    let s = g_SgFlashCmd;
    c.set_u8(s + slot::KIND, 6);
    or_filter_mask(c, 4);
    c.set_u16(s + slot::COUNTER, frames as u16);
    c.set_u16(s + slot::H6, frames as u16);
    c.set_u8(s + slot::R, r as u8);
    c.set_u8(s + slot::G, g as u8);
    c.set_u8(s + slot::B, blue as u8);
}

pub fn sg_fade_common(c: &mut Ctx, frames: i32, fade_in: i32, alt: i32) {
    let s = g_SgFxSlots + 4 * slot::SIZE;
    or_filter_mask(c, 0x10);
    let kind: u8 = if fade_in != 0 {
        if alt != 0 { 4 } else { 2 }
    } else {
        if alt != 0 { 5 } else { 3 }
    };
    c.set_u8(s + slot::KIND, kind);
    c.set_u16(s + slot::COUNTER, frames as u16);
    c.set_u16(s + slot::H6, frames as u16);
    c.set_u8(s + slot::B, 0xFF);
    c.set_u8(s + slot::G, 0xFF);
    c.set_u8(s + slot::R, 0xFF);
}

pub fn sg_fade_out_w(c: &mut Ctx, v: i32) {
    sg_fade_common(c, v, 0, 1);
}

pub fn sg_fade_out(c: &mut Ctx, v: i32) {
    sg_fade_common(c, v, 0, 0);
}

pub fn sg_fade_in_w(c: &mut Ctx, v: i32) {
    sg_fade_common(c, v, 1, 1);
}

pub fn sg_fade_in(c: &mut Ctx, v: i32) {
    sg_fade_common(c, v, 1, 0);
}

pub fn sg_get_blur(c: &mut Ctx) -> i16 {
    c.i16(g_SgBlurAmount)
}

pub fn sg_blur(c: &mut Ctx, a: i32) {
    let s = g_SgBlurCmd;
    c.set_u8(s + slot::KIND, 1);
    or_filter_mask(c, 2);
    if a != 0 {
        c.set_u16(s + slot::H6, a as u16);
        c.set_u16(s + slot::COUNTER, 1);
    } else {
        c.set_u16(s + slot::COUNTER, 0);
        c.set_u16(s + slot::H6, 0);
    }
}

pub fn sg_acc_get_alpha(c: &mut Ctx) -> i16 {
    c.i16(g_SgAccAlpha)
}

pub fn sg_acc_set_alpha(c: &mut Ctx, a: i32, b: i32) {
    let s = g_SgFxSlots;
    c.set_u8(s + slot::KIND, 0);
    or_filter_mask(c, 1);
    c.set_u16(s + slot::COUNTER, b as u16);
    if b != 0 {
        c.set_u16(s + slot::TARGET, a as u16);
        let diff = c.i16(s + slot::H6) as i32 - c.i16(s + slot::TARGET) as i32;
        let abs = if diff >= 0 {
            c.i16(s + slot::H6) as i32 - c.i16(s + slot::TARGET) as i32
        } else {
            c.i16(s + slot::TARGET) as i32 - c.i16(s + slot::H6) as i32
        };
        c.set_u16(s + slot::STEP, div(abs, b) as u16);
        if c.i16(s + slot::STEP) == 0 {
            c.set_u16(s + slot::STEP, 1);
        }
    } else {
        c.set_u16(s + slot::H6, a as u16);
    }
    if c.i16(s + slot::H6) != 0 && c.i16(s + slot::COUNTER) == 0 {
        c.set_u16(s + slot::COUNTER, 1);
    }
}

pub fn sg_filter_add(c: &mut Ctx, r: i32, g: i32, blue: i32, h6: i32) {
    let s = g_SgFilterCmd;
    c.set_u8(s + slot::KIND, 7);
    or_filter_mask(c, 8);
    if h6 != 0 {
        c.set_u16(s + slot::COUNTER, 1);
        c.set_u8(s + slot::G, g as u8);
        c.set_u8(s + slot::B, blue as u8);
        c.set_u16(s + slot::H6, h6 as u16);
        c.set_u8(s + slot::R, r as u8);
    } else {
        c.set_u16(s + slot::COUNTER, 0);
    }
}

pub fn sg_filter_sub(c: &mut Ctx, r: i32, g: i32, blue: i32, h6: i32) {
    sg_filter_add(c, r, g, blue, h6);
    c.set_u8(g_SgFilterCmd, 8);
}

pub fn sg_flash_reset(c: &mut Ctx) {
    c.set_u16(g_SgFlashCounter, 0);
}

pub fn sg_filter_reset(c: &mut Ctx) {
    c.set_u16(g_SgFilterCounter, 0);
}

pub fn sg_fade_reset(c: &mut Ctx) {
    c.set_u16(g_SgFadeCounter, 0);
}

pub fn sg_fade_get_counter(c: &mut Ctx) -> i16 {
    c.i16(g_SgFadeCounter)
}

pub fn sg_draw_filter_fill(c: &mut Ctx, s: u32, v: i32) {
    let r = c.u8(s + slot::R);
    let g = c.u8(s + slot::G);
    let b = c.u8(s + slot::B);
    call::<()>(c, F_Sg_GsRGBAQ, &[r.into(), g.into(), b.into(), v.into()]);
    call::<()>(c, F_Sg_GsPRIM, &[0x46i64.into()]);
    call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
    let w = c.int(g_SgScreenWidth);
    let h = c.int(g_SgScreenHeight);
    call::<()>(c, F_Sg_GsXYZF2, &[w.into(), h.into()]);
}

pub fn sg_en_focus(c: &mut Ctx, v: i32) -> i32 {
    let old = c.int(g_SgFocusEnable);
    c.set_int(g_SgFocusEnable, v & 1);
    old
}

pub fn sg_get_focus_enable(c: &mut Ctx) -> i32 {
    c.int(g_SgFocusEnable) & 0x1
}

pub fn sg_get_focus(c: &mut Ctx, i: i32) -> i32 {
    c.int(focus_at(i))
}

pub fn sg_set_focus(c: &mut Ctx, i: i32, v: i32) {
    c.set_int(focus_at(i), v);
    if v != 0 {
        let m = c.int(g_SgFocusMask) | 1i32.wrapping_shl(v as u32);
        c.set_int(g_SgFocusMask, m);
        sg_en_focus(c, 1);
    } else {
        let m = c.int(g_SgFocusMask) & !1;
        c.set_int(g_SgFocusMask, m);
    }
}

pub fn sg_toggle_enable_focus(c: &mut Ctx) {
    let e = c.int(g_SgFocusEnable).wrapping_add(1) & 1;
    c.set_int(g_SgFocusEnable, e);
    if c.int(g_SgFocusEnable) != 0 {
        let f0 = sg_get_focus(c, 0);
        sg_set_focus(c, 0, f0);
        let f1 = sg_get_focus(c, 1);
        sg_set_focus(c, 1, f1);
    }
}

pub fn sg_focus_reset(c: &mut Ctx) {
    sg_set_focus(c, 0, 0x10000);
    sg_set_focus(c, 1, 0x20000);
    sg_en_focus(c, 0);
}

pub fn sg_init_filter(c: &mut Ctx) {
    call::<()>(c, F_bzero, &[g_SgFxSlots.into(), 0x50u32.into()]);
    c.set_int(g_SgFilterActiveMask, 0);
    c.set_int(g_SgFocusMask, 0);
    sg_focus_reset(c);
}

pub fn sg_draw_filter_disp_quad(c: &mut Ctx, a: i32) {
    let p = call::<u32>(c, F_Sg_GsGet, &[]);
    c.set_long(p + pkt::TEX0, 0);
    c.set_long(p + pkt::ADDR, 0);
    let tbp0 = (c.int(g_SgVramAddrDisp) as u32) >> 6;
    set_tex0(c, p, tbp0, 1);
    call::<()>(c, F_Sg_GsInc, &[]);
    call::<()>(c, F_Sg_GsTexHokan, &[0i32.into()]);
    call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), a.into()]);
    call::<()>(c, F_Sg_GsPRIM, &[0x156i64.into()]);
    call::<()>(c, F_Sg_GsUV, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsUV2, &[0x200i32.into(), 0x1A0i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2, &[0x200i32.into(), 0x1A0i32.into()]);
}

pub fn sg_draw_filter_quad(c: &mut Ctx, a: i32) {
    call::<()>(c, F_Sg_GsTEXFLUSH, &[]);
    let p = call::<u32>(c, F_Sg_GsGet, &[]);
    let tbp0 = (c.int(g_SgVramAddrDraw) as u32) >> 6;
    set_tex0(c, p, tbp0, 1);
    call::<()>(c, F_Sg_GsInc, &[]);
    call::<()>(c, F_Sg_GsTexHokan, &[1i32.into()]);
    call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), 0x40i32.into()]);
    call::<()>(c, F_Sg_GsRGBAQ, &[0xFFi32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsPRIM, &[0x156i64.into()]);
    call::<()>(c, F_Sg_GsUV, &[2i32.into(), 2i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2V, &[0i32.into(), 0i32.into(), a.into()]);
    call::<()>(c, F_Sg_GsUV2, &[0x200i32.into(), 0x1A0i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2V, &[0x1FEi32.into(), 0x19Ei32.into(), a.into()]);
}

pub fn sg_draw_filter(c: &mut Ctx) {
    if c.int(g_SgFilterActiveMask) == 0 && c.int(g_SgFocusMask) == 0 {
        return;
    }
    call::<()>(c, F_Sg_GsSetPacket, &[g_SgDrawEnvPacket.into()]);
    call::<()>(c, F_Sg_GsStart, &[]);
    if c.int(g_SgFocusEnable) != 0 && c.int(g_SgFocusMask) != 0 {
        call::<()>(c, F_Sg_GsTEST, &[1i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 2i32.into()]);
        let f0 = sg_get_focus(c, 0);
        if f0 != 0 {
            let f = sg_get_focus(c, 0);
            sg_draw_filter_quad(c, f);
        }
        let f1 = sg_get_focus(c, 1);
        if f1 != 0 {
            let f = sg_get_focus(c, 1);
            sg_draw_filter_quad(c, f);
        }
    }
    call::<()>(c, F_Sg_GsTEST, &[1i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 1i32.into()]);
    for i in 0..5i32 {
        let s = g_SgFxSlots.wrapping_add((i as u32).wrapping_mul(slot::SIZE));
        if c.i16(s + slot::COUNTER) == 0 {
            let m = c.int(g_SgFilterActiveMask) & !(1i32 << i);
            c.set_int(g_SgFilterActiveMask, m);
            continue;
        }
        let kind = c.u8(s + slot::KIND);
        match kind {
            6 => {
                let v = div(c.i16(s + slot::COUNTER) as i32 * 127, c.i16(s + slot::H6) as i32);
                call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), v.into()]);
                sg_draw_filter_fill(c, s, v);
                dec_counter(c, s);
            }
            4 => {
                let v = div(c.i16(s + slot::COUNTER) as i32 * 255, c.i16(s + slot::H6) as i32);
                call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), v.into()]);
                sg_draw_filter_fill(c, s, v);
                dec_counter(c, s);
            }
            5 => {
                dec_counter(c, s);
                let v = if c.i16(s + slot::COUNTER) == 0 {
                    c.set_u16(s + slot::COUNTER, 1);
                    0xFF
                } else {
                    0xFF - div(c.i16(s + slot::COUNTER) as i32 * 255, c.i16(s + slot::H6) as i32)
                };
                call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), v.into()]);
                sg_draw_filter_fill(c, s, v);
            }
            2 => {
                dec_counter(c, s);
                let v = 0x7F - div(c.i16(s + slot::COUNTER) as i32 * 127, c.i16(s + slot::H6) as i32);
                call::<()>(c, F_Sg_GsALPHA, &[1i32.into(), 2i32.into(), 2i32.into(), 2i32.into(), v.into()]);
                sg_draw_filter_fill(c, s, v);
            }
            3 => {
                dec_counter(c, s);
                let v = if c.i16(s + slot::COUNTER) == 0 {
                    c.set_u16(s + slot::COUNTER, 1);
                    0
                } else {
                    div(c.i16(s + slot::COUNTER) as i32 * 127, c.i16(s + slot::H6) as i32)
                };
                call::<()>(c, F_Sg_GsALPHA, &[1i32.into(), 2i32.into(), 2i32.into(), 2i32.into(), v.into()]);
                sg_draw_filter_fill(c, s, v);
            }
            1 => {
                if c.int(g_SgScreenWidth) == 0x200 {
                    let h6 = c.i16(s + slot::H6) as i32;
                    sg_draw_filter_disp_quad(c, h6);
                }
            }
            0 => {
                dec_counter(c, s);
                if c.i16(s + slot::H6) != c.i16(s + slot::TARGET) {
                    if c.i16(s + slot::H6) < c.i16(s + slot::TARGET) {
                        let h = c.i16(s + slot::H6).wrapping_add(c.i16(s + slot::STEP));
                        c.set_u16(s + slot::H6, h as u16);
                        if c.i16(s + slot::TARGET) < c.i16(s + slot::H6) {
                            let t = c.i16(s + slot::TARGET);
                            c.set_u16(s + slot::H6, t as u16);
                        }
                    } else {
                        let h = c.i16(s + slot::H6).wrapping_sub(c.i16(s + slot::STEP));
                        c.set_u16(s + slot::H6, h as u16);
                        if c.i16(s + slot::H6) < c.i16(s + slot::TARGET) {
                            let t = c.i16(s + slot::TARGET);
                            c.set_u16(s + slot::H6, t as u16);
                        }
                    }
                }
                if c.i16(s + slot::H6) != 0 && c.i16(s + slot::COUNTER) == 0 {
                    c.set_u16(s + slot::COUNTER, 1);
                }
                if c.int(g_SgAccCurrentRequest) == 0 && c.int(g_SgScreenWidth) == 0x200 {
                    let h6 = c.i16(s + slot::H6) as i32;
                    sg_acc_draw_alpha_quad(c, h6);
                }
            }
            7 => {
                let h6 = c.i16(s + slot::H6) as i32;
                call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), h6.into()]);
                sg_draw_filter_fill(c, s, 0);
            }
            8 => {
                let h6 = c.i16(s + slot::H6) as i32;
                call::<()>(c, F_Sg_GsALPHA, &[1i32.into(), 0i32.into(), 2i32.into(), 2i32.into(), h6.into()]);
                sg_draw_filter_fill(c, s, 0);
            }
            _ => {}
        }
    }
    call::<()>(c, F_Sg_GsEnd, &[]);
}

pub fn sg_debug_fill(c: &mut Ctx, mut a: i32) {
    call::<()>(c, F_Sg_GsSetPacket, &[0u32.into()]);
    call::<()>(c, F_Sg_GsStart, &[]);
    call::<()>(c, F_Sg_GsFRAME, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsSCISSOR, &[0i32.into(), 0x200i32.into(), 0i32.into(), 0x340i32.into()]);
    call::<()>(c, F_Sg_GsTEST, &[1i32.into(), 1i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 1i32.into()]);
    call::<()>(c, F_Sg_GsPRIM, &[6i64.into()]);
    if a == -1 {
        call::<()>(c, F_Sg_GsRGBAQ, &[0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsXYZF2, &[0x200i32.into(), 0x340i32.into()]);
    } else {
        let (r, g, b) = (ff_if(a, 2), ff_if(a, 4), ff_if(a, 1));
        call::<()>(c, F_Sg_GsRGBAQ, &[r.into(), g.into(), b.into(), 0i32.into()]);
        let y = c.int(g_SgDebugFillY);
        call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), y.into()]);
        let y4 = c.int(g_SgDebugFillY).wrapping_add(4);
        call::<()>(c, F_Sg_GsXYZF2, &[0x200i32.into(), y4.into()]);
        if (a & 0xF0) != 0 {
            a >>= 4;
            let (r, g, b) = (ff_if(a, 2), ff_if(a, 4), ff_if(a, 1));
            call::<()>(c, F_Sg_GsRGBAQ, &[r.into(), g.into(), b.into(), 0i32.into()]);
            let y = c.int(g_SgDebugFillY);
            call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), y.into()]);
            let y4 = c.int(g_SgDebugFillY).wrapping_add(4);
            call::<()>(c, F_Sg_GsXYZF2, &[0x100i32.into(), y4.into()]);
        }
    }
    let temp_2 = c.int(g_SgDebugFillY).wrapping_add(6);
    c.set_int(g_SgDebugFillY, temp_2);
    if temp_2 >= 0xDD {
        c.set_int(g_SgDebugFillY, 0);
    }
    call::<()>(c, F_Sg_GsEnd, &[]);
}

pub fn sg_acc_request_current(c: &mut Ctx, _unused: i32) {
    c.set_int(g_SgAccCurrentRequest, 1);
}

pub fn sg_acc_set_draw_map(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgAccDrawMapEnable, v as u8);
}

pub fn sg_acc_set_draw_chr(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgAccDrawChrEnable, v as u8);
}

pub fn sg_acc_enable_bg(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgAccBgEnable, v as u8);
}

pub fn sg_acc_draw_alpha_quad(c: &mut Ctx, a: i32) {
    call::<()>(c, F_Sg_GsTEXFLUSH, &[]);
    let p = call::<u32>(c, F_Sg_GsGet, &[]);
    set_tex0(c, p, 0x1A00, 0xA);
    call::<()>(c, F_Sg_GsInc, &[]);
    call::<()>(c, F_Sg_GsTexHokan, &[0i32.into()]);
    call::<()>(c, F_Sg_GsALPHA, &[0i32.into(), 1i32.into(), 2i32.into(), 1i32.into(), a.into()]);
    call::<()>(c, F_Sg_GsPRIM, &[0x156i64.into()]);
    call::<()>(c, F_Sg_GsUV, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsUV2, &[0x200i32.into(), 0x1A0i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2, &[0x200i32.into(), 0x1A0i32.into()]);
}

pub fn sg_acc_set_current(c: &mut Ctx) {
    if c.int(g_SgAccCurrentRequest) != 0 {
        call::<()>(c, F_Sg_GsSetPacket, &[g_SgDrawEnvPacket.into()]);
        call::<()>(c, F_Sg_GsStart, &[]);
        call::<()>(c, F_Sg_GsFRAME_16, &[0xD0i32.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsTEXFLUSH, &[]);
        let p = call::<u32>(c, F_Sg_GsGet, &[]);
        c.set_long(p + pkt::TEX0, 0);
        let tbp0 = (c.int(g_SgVramAddrDraw) as u32) >> 6;
        set_tex0(c, p, tbp0, 1);
        call::<()>(c, F_Sg_GsInc, &[]);
        call::<()>(c, F_Sg_GsTexHokan, &[0i32.into()]);
        call::<()>(c, F_Sg_GsPRIM, &[0x116i64.into()]);
        call::<()>(c, F_Sg_GsUV, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsUV2, &[0x200i32.into(), 0x1A0i32.into()]);
        call::<()>(c, F_Sg_GsXYZF2, &[0x200i32.into(), 0x1A0i32.into()]);
        let f = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
        call::<()>(c, F_Sg_GsFRAME, &[f.into(), 0i32.into()]);
        c.set_int(g_SgAccCurrentRequest, 0);
        call::<()>(c, F_Sg_GsEnd, &[]);
    }
}

pub fn sg_draw_set_frame(c: &mut Ctx) {
    match c.i8(g_SgDrawTarget) {
        0 => {
            let f = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
            call::<()>(c, F_Sg_GsFRAME, &[f.into(), 0i32.into()]);
            let f2 = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
            call::<()>(c, F_Sg_GsFRAME2, &[f2.into(), 0i32.into()]);
        }
        1 => {
            call::<()>(c, F_Sg_GsFRAME_16, &[0xD0i32.into(), 0i32.into()]);
            call::<()>(c, F_Sg_GsFRAME2_16, &[0xD0i32.into(), 0i32.into()]);
        }
        2 => {
            let f = c.int(g_SgDrawTargetAddr) / 2048;
            call::<()>(c, F_Sg_GsFRAME_16, &[f.into(), 0i32.into()]);
            let f2 = c.int(g_SgDrawTargetAddr) / 2048;
            call::<()>(c, F_Sg_GsFRAME2_16, &[f2.into(), 0i32.into()]);
        }
        _ => {}
    }
}

pub fn sg_acc_set_frame_chr(c: &mut Ctx) {
    let buffer = call::<u32>(c, F_Sg_GetSpadPtr, &[]);
    if c.i8(g_SgAccDrawChrEnable) != 0 {
        call::<()>(c, F_Sg_GsSetPacket, &[buffer.into()]);
        call::<()>(c, F_Sg_GsStartVIF, &[]);
        if c.i8(g_SgAccDrawChrEnable) != 0 {
            call::<()>(c, F_Sg_GsFRAME_16, &[0xD0i32.into(), 0i32.into()]);
            call::<()>(c, F_Sg_GsFRAME2_16, &[0xD0i32.into(), 0i32.into()]);
        } else {
            sg_draw_set_frame(c);
        }
        let pk = call::<u32>(c, F_Sg_GsEnd2, &[]);
        call::<u32>(c, F_SendSpadToMFIFO, &[pk.into()]);
    }
}

pub fn sg_acc_draw_bg(c: &mut Ctx) {
    let buffer = call::<u32>(c, F_Sg_GetSpadPtr, &[]);
    call::<()>(c, F_Sg_GsSetPacket, &[buffer.into()]);
    call::<()>(c, F_Sg_GsStartVIF, &[]);
    if c.i8(g_SgAccBgEnable) != 0 {
        call::<()>(c, F_Sg_GsFRAME_16, &[0xD0i32.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsFRAME2_16, &[0xD0i32.into(), 0i32.into()]);
    } else {
        sg_draw_set_frame(c);
    }
    let pk = call::<u32>(c, F_Sg_GsEnd2, &[]);
    call::<u32>(c, F_SendSpadToMFIFO, &[pk.into()]);
}

pub fn sg_acc_set_frame_map(c: &mut Ctx) {
    let buffer = call::<u32>(c, F_Sg_GetSpadPtr, &[]);
    if c.i8(g_SgAccDrawMapEnable) != 0 {
        call::<()>(c, F_Sg_GsSetPacket, &[buffer.into()]);
        call::<()>(c, F_Sg_GsStartVIF, &[]);
        call::<()>(c, F_Sg_GsTEST, &[0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 1i32.into()]);
        call::<()>(c, F_Sg_GsZBUF, &[1i32.into()]);
        sg_acc_draw_alpha_quad(c, 0x80);
        call::<()>(c, F_Sg_GsZBUF, &[0i32.into()]);
        let pk = call::<u32>(c, F_Sg_GsEnd2, &[]);
        call::<u32>(c, F_SendSpadToMFIFO, &[pk.into()]);
    }
}

pub fn sg_acc_set_clear(c: &mut Ctx, mode: i32, r: i32, g: i32, blue: i32) {
    c.set_u8(g_SgAccClearMode, mode as u8);
    c.set_u8(g_SgAccClearR, r as u8);
    c.set_u8(g_SgAccClearG, g as u8);
    c.set_u8(g_SgAccClearB, blue as u8);
}

pub fn sg_acc_init(c: &mut Ctx) {
    sg_acc_set_alpha(c, 0, 0);
    sg_acc_set_draw_map(c, 0);
    sg_acc_request_current(c, 0);
    sg_acc_set_draw_chr(c, 0);
    sg_acc_enable_bg(c, 0);
    sg_acc_set_clear(c, 0, 0, 0, 0);
}

pub fn sg_draw_get_base(c: &mut Ctx) -> i32 {
    c.int(g_SgVramAddrDraw)
}

pub fn sg_vram_get_addr_z(_c: &mut Ctx) -> i32 {
    0x84000
}

pub fn sg_vram_get_addr_disp(c: &mut Ctx) -> i32 {
    c.int(g_SgVramAddrDisp)
}

pub fn sg_vram_get_addr_draw(c: &mut Ctx) -> i32 {
    c.int(g_SgVramAddrDraw)
}

pub fn sg_draw_set_clear_ignore(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgClearIgnoreCount, v as u8);
}

pub fn sg_draw_set_clear_ignore_z(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgClearIgnoreZFlag, v as u8);
}

pub fn sg_draw_set_environment_init(c: &mut Ctx) {
    let odd = (c.int(g_SgFrameCount) & 1) != 0;
    c.set_int(g_SgVramAddrDraw, if odd { 0 } else { 0x34000 });
    c.set_int(g_SgVramAddrDisp, if odd { 0x34000 } else { 0 });
    if c.i8(g_SgClearIgnoreZFlag) != 0 {
        c.set_u8(g_SgDrawTargetPrev, 0xFF);
        c.set_u8(g_SgClearIgnoreZFlag, 0);
    } else {
        c.set_u8(g_SgDrawTargetPrev, 0);
    }
    with_stack(c, 16, |c, col| {
        call::<()>(c, F_yiGetBackColor, &[col.into()]);
        call::<()>(c, F_Sg_GsSetPacket, &[g_SgDrawEnvPacket.into()]);
        call::<()>(c, F_Sg_GsStart, &[]);
        call::<()>(c, F_Sg_GsDIMX, &[]);
        call::<()>(c, F_Sg_GsDTHE, &[0i64.into()]);
        let f = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
        call::<()>(c, F_Sg_GsFRAME, &[f.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsXYOFFSET, &[0i32.into(), 0i32.into()]);
        let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
        call::<()>(c, F_Sg_GsSCISSOR, &[0i32.into(), w.into(), 0i32.into(), h.into()]);
        call::<()>(c, F_Sg_GsZBUF, &[0i32.into()]);
        let f2 = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
        call::<()>(c, F_Sg_GsFRAME2, &[f2.into(), 0i32.into()]);
        call::<()>(c, F_Sg_GsXYOFFSET2, &[0i32.into(), 0i32.into()]);
        let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
        call::<()>(c, F_Sg_GsSCISSOR2, &[0i32.into(), w.into(), 0i32.into(), h.into()]);
        call::<()>(c, F_Sg_GsZBUF2, &[0i32.into()]);
        if c.i8(g_SgClearIgnoreCount) == 0 {
            call::<()>(c, F_Sg_GsTEST2, &[0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 1i32.into()]);
            call::<()>(c, F_Sg_GsPRIM, &[0x206i64.into()]);
            let (r, g, b) = (c.int(col), c.int(col + 4), c.int(col + 8));
            call::<()>(c, F_Sg_GsRGBAQ, &[r.into(), g.into(), b.into(), 0i32.into()]);
            let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
            call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
            call::<()>(c, F_Sg_GsXYZF2, &[w.into(), h.into()]);
            if c.u8(g_SgAccClearMode) != 0 {
                if c.u8(g_SgAccClearMode) == 2 {
                    let (r, g, b) = (c.u8(g_SgAccClearR), c.u8(g_SgAccClearG), c.u8(g_SgAccClearB));
                    call::<()>(c, F_Sg_GsRGBAQ, &[r.into(), g.into(), b.into(), 0i32.into()]);
                }
                call::<()>(c, F_Sg_GsFRAME2_16, &[0xD0i32.into(), 0i32.into()]);
                call::<()>(c, F_Sg_GsXYZF2, &[0i32.into(), 0i32.into()]);
                let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
                call::<()>(c, F_Sg_GsXYZF2, &[w.into(), h.into()]);
            }
        } else {
            let n = c.i8(g_SgClearIgnoreCount).wrapping_sub(1);
            c.set_u8(g_SgClearIgnoreCount, n as u8);
        }
        call::<()>(c, F_Sg_GsEnd, &[]);
        call::<()>(c, F_Sg_GsSync, &[]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    });
}

pub fn sg_draw_set_environment_init_movie(c: &mut Ctx) -> i32 {
    let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
    let draw = if (c.int(g_SgFrameCount) & 1) != 0 { 0 } else { w.wrapping_mul(h) };
    c.set_int(g_SgVramAddrDraw, draw);
    call::<()>(c, F_Sg_GsSetPacket, &[g_SgDrawEnvPacket.into()]);
    call::<()>(c, F_Sg_GsStart, &[]);
    let f = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
    call::<()>(c, F_Sg_GsFRAME, &[f.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsXYOFFSET, &[0i32.into(), 0i32.into()]);
    let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
    call::<()>(c, F_Sg_GsSCISSOR, &[0i32.into(), w.into(), 0i32.into(), h.into()]);
    call::<()>(c, F_Sg_GsZBUF, &[1i32.into()]);
    let f2 = ((c.int(g_SgVramAddrDraw) as u32) >> 11) as i32;
    call::<()>(c, F_Sg_GsFRAME2, &[f2.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsXYOFFSET2, &[0i32.into(), 0i32.into()]);
    let (w, h) = (c.int(g_SgScreenWidth), c.int(g_SgScreenHeight));
    call::<()>(c, F_Sg_GsSCISSOR2, &[0i32.into(), w.into(), 0i32.into(), h.into()]);
    call::<()>(c, F_Sg_GsZBUF2, &[1i32.into()]);
    call::<()>(c, F_Sg_GsEnd, &[]);
    call::<()>(c, F_Sg_GsSync, &[]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()])
}

pub fn sg_draw_set_environment(c: &mut Ctx, _screen: i32) {
    with_stack(c, 16, |c, p| {
        // p: sp10, p+4: sp14, p+8: sp18, p+12: sp1C
        let temp_16 = call::<u32>(c, F_Sg_GetSpadPtr, &[]);
        let target = call::<i32>(c, F_MsGetScreenData, &[p.into(), (p + 4).into(), (p + 8).into(), (p + 12).into(), g_SgDrawTargetAddr.into()]) as i8;
        c.set_u8(g_SgDrawTarget, target as u8);
        let w = c.int(p + 8).wrapping_add(1);
        c.set_int(p + 8, w);
        let h = c.int(p + 12).wrapping_add(1);
        c.set_int(p + 12, h);
        call::<()>(c, F_Sg_GsSetPacket, &[temp_16.into()]);
        call::<()>(c, F_Sg_GsStartVIF, &[]);
        let temp_16_2 = c.i8(g_SgDrawTarget);
        sg_draw_set_frame(c);
        if temp_16_2 != c.i8(g_SgDrawTargetPrev) {
            call::<()>(c, F_Sg_GsXYOFFSET2, &[0i32.into(), 0i32.into()]);
            call::<()>(c, F_Sg_GsSCISSOR2, &[0i32.into(), 0x200i32.into(), 0i32.into(), 0x1A1i32.into()]);
            call::<()>(c, F_Sg_GsTEST2, &[1i32.into(), 0i32.into(), 0i32.into(), 2i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 1i32.into()]);
            call::<()>(c, F_Sg_GsPRIM, &[0x206i64.into()]);
            let (x, y) = (c.int(p), c.int(p + 4));
            call::<()>(c, F_Sg_GsXYZF2, &[x.into(), y.into()]);
            let (x, y) = (c.int(p).wrapping_add(c.int(p + 8)), c.int(p + 4).wrapping_add(c.int(p + 12)));
            call::<()>(c, F_Sg_GsXYZF2, &[x.into(), y.into()]);
        }
        c.set_u8(g_SgDrawTargetPrev, temp_16_2 as u8);
        let (x, y) = (c.int(p), c.int(p + 4));
        call::<()>(c, F_Sg_GsXYOFFSET2, &[x.into(), y.into()]);
        let (x, y) = (c.int(p), c.int(p + 4));
        let (x2, y2) = (x.wrapping_add(c.int(p + 8)), y.wrapping_add(c.int(p + 12)));
        call::<()>(c, F_Sg_GsSCISSOR2, &[x.into(), x2.into(), y.into(), y2.into()]);
        let (x, y) = (c.int(p), c.int(p + 4));
        call::<()>(c, F_Sg_GsXYOFFSET, &[x.into(), y.into()]);
        let (x, y) = (c.int(p), c.int(p + 4));
        let (x2, y2) = (x.wrapping_add(c.int(p + 8)), y.wrapping_add(c.int(p + 12)));
        call::<()>(c, F_Sg_GsSCISSOR, &[x.into(), x2.into(), y.into(), y2.into()]);
        let pk = call::<u32>(c, F_Sg_GsEnd2, &[]);
        call::<u32>(c, F_SendSpadToMFIFO, &[pk.into()]);
    });
}

game! {
    F_Sg_Flash => sg_flash(i32, i32, i32, i32);
    F_Sg_Fade_Common => sg_fade_common(i32, i32, i32);
    F_Sg_FadeOutW => sg_fade_out_w(i32);
    F_Sg_FadeOut => sg_fade_out(i32);
    F_Sg_FadeInW => sg_fade_in_w(i32);
    F_Sg_FadeIn => sg_fade_in(i32);
    F_Sg_GetBlur => sg_get_blur() -> i16;
    F_Sg_Blur => sg_blur(i32);
    F_Sg_AccGetAlpha => sg_acc_get_alpha() -> i16;
    F_Sg_AccSetAlpha => sg_acc_set_alpha(i32, i32);
    F_Sg_FilterAdd => sg_filter_add(i32, i32, i32, i32);
    F_Sg_FilterSub => sg_filter_sub(i32, i32, i32, i32);
    F_Sg_FlashReset => sg_flash_reset();
    F_Sg_FilterReset => sg_filter_reset();
    F_Sg_FadeReset => sg_fade_reset();
    F_Sg_FadeGetCounter => sg_fade_get_counter() -> i16;
    F_Sg_DrawFilterFill => sg_draw_filter_fill(u32, i32);
    F_Sg_EnFocus => sg_en_focus(i32) -> i32;
    F_Sg_GetFocusEnable => sg_get_focus_enable() -> i32;
    F_Sg_GetFocus => sg_get_focus(i32) -> i32;
    F_Sg_SetFocus => sg_set_focus(i32, i32);
    F_Sg_ToggleEnableFocus => sg_toggle_enable_focus();
    F_Sg_FocusReset => sg_focus_reset();
    F_Sg_InitFilter => sg_init_filter();
    F_Sg_DrawFilterDispQuad => sg_draw_filter_disp_quad(i32);
    F_Sg_DrawFilterQuad => sg_draw_filter_quad(i32);
    F_Sg_DrawFilter => sg_draw_filter();
    F_Sg_DebugFill => sg_debug_fill(i32);
    F_Sg_AccRequestCurrent => sg_acc_request_current(i32);
    F_Sg_AccSetDrawMap => sg_acc_set_draw_map(i32);
    F_Sg_AccSetDrawChr => sg_acc_set_draw_chr(i32);
    F_Sg_AccEnableBG => sg_acc_enable_bg(i32);
    F_Sg_AccDrawAlphaQuad => sg_acc_draw_alpha_quad(i32);
    F_sg_AccSetCurrent => sg_acc_set_current();
    F_Sg_DrawSetFrame => sg_draw_set_frame();
    F_Sg_AccSetFrameChr => sg_acc_set_frame_chr();
    F_Sg_AccDrawBG => sg_acc_draw_bg();
    F_Sg_AccSetFrameMap => sg_acc_set_frame_map();
    F_Sg_AccSetClear => sg_acc_set_clear(i32, i32, i32, i32);
    F_Sg_AccInit => sg_acc_init();
    F_Sg_DrawGetBase => sg_draw_get_base() -> i32;
    F_Sg_VramGetAddrZ => sg_vram_get_addr_z() -> i32;
    F_Sg_VramGetAddrDisp => sg_vram_get_addr_disp() -> i32;
    F_Sg_VramGetAddrDraw => sg_vram_get_addr_draw() -> i32;
    F_Sg_DrawSetClearIgnore => sg_draw_set_clear_ignore(i8);
    F_Sg_DrawSetClearIgnoreZ => sg_draw_set_clear_ignore_z(i8);
    F_Sg_DrawSetEnvironmentInit => sg_draw_set_environment_init();
    F_Sg_DrawSetEnvironmentInitMovie => sg_draw_set_environment_init_movie() -> i32;
    F_Sg_DrawSetEnvironment => sg_draw_set_environment(i32);
}
