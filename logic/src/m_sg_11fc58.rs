//! Sg: the TK anti-aliasing settings and the Shift-JIS to EUC text conversion.
use crate::prelude::*;

/// Toggles the TK anti-aliasing enable flag (0 or 1).
pub fn sg_toggle_enable_tk_anti(c: &mut Ctx) {
    let v = c.u8(g_SgTkAntiEnable);
    c.set_u8(g_SgTkAntiEnable, v.wrapping_add(1) & 1);
}

/// Sets the TK anti-aliasing enable flag to the low bit of `v`; returns the old value.
pub fn sg_set_tk_anti_enable(c: &mut Ctx, v: i32) -> i8 {
    let old = c.i8(g_SgTkAntiEnable);
    c.set_u8(g_SgTkAntiEnable, (v & 1) as u8);
    old
}

pub fn sg_set_tk_anti_xyb(c: &mut Ctx, x: i32, y: i32, b: i32) {
    c.set_int(g_SgTkAntiX, x);
    c.set_int(g_SgTkAntiY, y);
    c.set_int(g_SgTkAntiB, b);
}

/// Each pointer that is not null receives the stored value.
pub fn sg_get_tk_anti_xyb(c: &mut Ctx, pa: u32, pb: u32, pc: u32) {
    if pa != 0 {
        let x = c.int(g_SgTkAntiX);
        c.set_int(pa, x);
    }
    if pb != 0 {
        let y = c.int(g_SgTkAntiY);
        c.set_int(pb, y);
    }
    if pc != 0 {
        let b = c.int(g_SgTkAntiB);
        c.set_int(pc, b);
    }
}

/// Shift-JIS two-byte code to JIS code; 0 when the pair is not a Shift-JIS character.
pub fn sg_sjis_to_jis(c: &mut Ctx, code: u16) -> u16 {
    let mut hi = (code >> 8) as i32;
    let mut lo = (code & 0xff) as i32;

    if hi < 0xf0
        && (c.u8(g_SgSjisCharClass + hi as u32) & 4) != 0
        && (c.u8(g_SgSjisCharClass + lo as u32) & 8) != 0
    {
        if hi >= 0xe0 {
            hi -= 0x40;
        }
        hi -= 0x70;
        hi <<= 1;
        if lo < 0x9f {
            lo -= 0x1f;
            hi -= 1;
            if lo >= 0x61 {
                lo -= 1;
            }
        } else {
            lo -= 0x7e;
        }
        return ((hi << 8) | lo) as u16;
    }
    0
}

/// Converts a zero-terminated Shift-JIS string to EUC; unconvertible bytes become a space.
pub fn sg_sjis_to_euc_str(c: &mut Ctx, src: u32, dst: u32) {
    let (mut s, mut d) = (src, dst);

    while c.u8(s) != 0 {
        let b = c.u8(s);
        let f = c.u8(g_SgSjisCharClass + b as u32);

        if (f & 3) == 0 {
            let second = c.u8(s + 1);
            if (f & 4) == 0 || (c.u8(g_SgSjisCharClass + second as u32) & 8) == 0 {
                c.set_u8(d, b);
                s += 1;
            } else {
                let code = (second as u16) | ((b as u16) << 8);
                s += 2;
                let jis = sg_sjis_to_jis(c, code);
                let euc = (jis as u32 + 0x8080) as u16;
                c.set_u8(d, (euc >> 8) as u8);
                d += 1;
                c.set_u8(d, euc as u8);
            }
        } else {
            c.set_u8(d, 0x20);
        }
        d += 1;
    }
    c.set_u8(d, 0);
}

pub fn sg_sjis_to_euc_str_thunk(c: &mut Ctx, src: u32, dst: u32) {
    sg_sjis_to_euc_str(c, src, dst);
}

game! {
    F_Sg_ToggleEnableTkAnti => sg_toggle_enable_tk_anti();
    F_Sg_SetTkAntiEnable => sg_set_tk_anti_enable(i32) -> i8;
    F_Sg_SetTkAntiXYB => sg_set_tk_anti_xyb(i32, i32, i32);
    F_Sg_GetTkAntiXYB => sg_get_tk_anti_xyb(u32, u32, u32);
    F_Sg_SjisToJis => sg_sjis_to_jis(u16) -> u16;
    F_Sg_SjisToEucStr => sg_sjis_to_euc_str(u32, u32);
    F_Sg_SjisToEucStr_thunk => sg_sjis_to_euc_str_thunk(u32, u32);
}
