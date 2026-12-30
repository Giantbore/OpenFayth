//! ATEL name conversion and page-state helpers.
use crate::prelude::*;

mod globals {
    use crate::prelude::*;
    // s8
    pub const ATEL_PAGE_STATE: u32 = g_AtelPageState;
    // s8
    pub const ATEL_PRE_BG_PAGE: u32 = g_AtelPreBgPage;
    // s8
    pub const ATEL_ID_PAGE: u32 = g_AtelIdPage;
    // sptr (32-bit)
    pub const ATEL_EXPAND_FTC_ADRS: u32 = g_AtelExpandFTCAdrs;
    // f32
    pub const ATEL_HALF_TURN_ANGLE: u32 = g_AtelHalfTurnAngle;
    // u16[256]
    pub const ATEL_NAME_CONV_TABLE: u32 = g_AtelNameConvTable;
    // u16[]
    pub const ATEL_NAME_CONV_TABLE_WIDE: u32 = g_AtelNameConvTableWide;
}

pub fn atel_name_to_lang1(c: &mut Ctx, src: u32, dst: u32) {
    let mut src = src;
    let mut dst = dst;
    let lang = call::<i32>(c, F_FFXGetLang, &[]);
    if lang == 0 {
        loop {
            let mut ch: u16 = c.u8(src) as u16;
            src = src.wrapping_add(1);
            if ch >= 6 && ch < 0x30 {
                ch = (ch << 8) as u16;
                ch |= c.u8(src) as u16;
                src = src.wrapping_add(1);
            }

            let mut p = globals::ATEL_NAME_CONV_TABLE_WIDE;
            let mut start: u16 = c.u16(p);
            loop {
                p = p.wrapping_add(2);
                let count: u16 = c.u16(p);
                p = p.wrapping_add(2);
                if start == 0 {
                    break;
                }
                let start_u32 = start as u32;
                let count_u32 = count as u32;
                let ch_u32 = ch as u32;
                if ch_u32 >= start_u32 && ch_u32 < start_u32.wrapping_add(count_u32) {
                    let code: u16 = c.u16(p.wrapping_add((ch_u32 - start_u32) * 2));
                    if code >= 0x100 {
                        c.set_u8(dst, (code >> 8) as u8);
                        dst = dst.wrapping_add(1);
                    }
                    c.set_u8(dst, code as u8);
                    dst = dst.wrapping_add(1);
                }
                p = p.wrapping_add(count_u32 * 2);
                start = c.u16(p);
            }

            if ch == 0 {
                break;
            }
        }
        c.set_u8(dst, 0);
    } else {
        call::<u32>(c, F_strcpy, &[dst.into(), src.into()]);
    }
}

pub fn atel_name_from_lang1(c: &mut Ctx, src: u32, dst: u32) {
    let mut src = src;
    let mut dst = dst;
    let lang = call::<i32>(c, F_FFXGetLang, &[]);
    if lang == 0 {
        loop {
            let ch: u8 = c.u8(src);
            src = src.wrapping_add(1);
            let code: u16 = c.u16(globals::ATEL_NAME_CONV_TABLE.wrapping_add((ch as u32) * 2));
            if code >= 0x100 {
                c.set_u8(dst, (code >> 8) as u8);
                dst = dst.wrapping_add(1);
            }
            c.set_u8(dst, code as u8);
            dst = dst.wrapping_add(1);
            if ch == 0 {
                break;
            }
        }
    } else {
        call::<u32>(c, F_strcpy, &[dst.into(), src.into()]);
    }
}

pub fn atel_ps2_debug_string_stub(_c: &mut Ctx, _text: u32, _b: i32) {}

pub fn atel_ps2_debug_string(c: &mut Ctx, a: u32) {
    atel_ps2_debug_string_stub(c, a, 0);
}

pub fn atel_ps2_debug_string2(c: &mut Ctx, a: u32) {
    atel_ps2_debug_string_stub(c, a, 0x12);
}

pub fn atel_get_expand_ftc_adrs(c: &mut Ctx) -> i32 {
    c.int(globals::ATEL_EXPAND_FTC_ADRS)
}

pub fn atel_regist_expand_ftc_adrs(c: &mut Ctx, v: i32) {
    c.set_int(globals::ATEL_EXPAND_FTC_ADRS, v);
}

pub fn atel_get_half_turn_angle(c: &mut Ctx) -> f32 {
    c.float(globals::ATEL_HALF_TURN_ANGLE)
}

pub fn atel_set_half_turn_angle(c: &mut Ctx, v: f32) {
    c.set_float(globals::ATEL_HALF_TURN_ANGLE, v);
}

pub fn atel_jump_to_entrance(c: &mut Ctx, a: i32) {
    c.set_u8(globals::ATEL_PAGE_STATE, 1);
    c.set_u8(globals::ATEL_PRE_BG_PAGE, a as u8);
    c.set_u8(globals::ATEL_ID_PAGE, (-1i8) as u8);
    let now = call::<i32>(c, F_TkGetNowEventJumpMapNo, &[]);
    call::<()>(c, F_TkSetEventJumpMapNo, &[now.into(), a.into()]);
}

pub fn atel_recover_pre_bg_page(c: &mut Ctx) {
    let pre_bg_page = c.i8(globals::ATEL_PRE_BG_PAGE) as i32;
    if pre_bg_page >= 0 {
        call::<()>(c, F_yiSetPreBgPage, &[pre_bg_page.into()]);
    }
    let id_page = c.i8(globals::ATEL_ID_PAGE) as i32;
    if id_page >= 0 {
        call::<()>(c, F_yiSetIDPage, &[id_page.into()]);
    }
}

pub fn atel_set_map_id_page(c: &mut Ctx, v: i32) {
    c.set_u8(globals::ATEL_PAGE_STATE, 2);
    c.set_u8(globals::ATEL_ID_PAGE, v as u8);
}

pub fn atel_clear_pre_bg_page(c: &mut Ctx) {
    c.set_u8(globals::ATEL_PAGE_STATE, 0);
    c.set_u8(globals::ATEL_PRE_BG_PAGE, (-1i8) as u8);
    c.set_u8(globals::ATEL_ID_PAGE, (-1i8) as u8);
}

pub fn atel_apply_pending_page(c: &mut Ctx) {
    let state = c.i8(globals::ATEL_PAGE_STATE) as i32;
    match state {
        1 => {
            let pre_bg_page = c.i8(globals::ATEL_PRE_BG_PAGE) as i32;
            if pre_bg_page >= 0 {
                call::<()>(c, F_yiSetPreBgPage, &[pre_bg_page.into()]);
            }
        }
        2 => {
            let id_page = c.i8(globals::ATEL_ID_PAGE) as i32;
            if id_page >= 0 {
                call::<()>(c, F_yiSetIDPage, &[id_page.into()]);
            }
        }
        _ => {}
    }
    c.set_u8(globals::ATEL_PAGE_STATE, 0);
}

game! {
    F_Atel_NameToLang1 => atel_name_to_lang1(u32, u32);
    F_Atel_NameFromLang1 => atel_name_from_lang1(u32, u32);
    F_AtelPs2DebugStringStub => atel_ps2_debug_string_stub(u32, i32);
    F_AtelPs2DebugString => atel_ps2_debug_string(u32);
    F_AtelPs2DebugString2 => atel_ps2_debug_string2(u32);
    F_AtelGetExpandFTCAdrs => atel_get_expand_ftc_adrs() -> i32;
    F_AtelRegistExpandFTCAdrs => atel_regist_expand_ftc_adrs(i32);
    F_AtelGetHalfTurnAngle => atel_get_half_turn_angle() -> f32;
    F_AtelSetHalfTurnAngle => atel_set_half_turn_angle(f32);
    F_Atel_JumpToEntrance => atel_jump_to_entrance(i32);
    F_AtelRecoverPreBgPage => atel_recover_pre_bg_page();
    F_AtelSetMapIdPage => atel_set_map_id_page(i32);
    F_AtelClearPreBgPage => atel_clear_pre_bg_page();
    F_AtelApplyPendingPage => atel_apply_pending_page();
}
