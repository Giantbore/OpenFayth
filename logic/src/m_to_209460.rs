//! Message and menu window slots: open, close, rectangles, colours, message positions, language and swap-environment state (tu_231).
use crate::prelude::*;

/// sizeof(MenuSlot)
const SLOT_SIZE: u32 = 0x5c;
/// sizeof(R4Ptrs)
const R4_SIZE: u32 = 0x1c;

mod slot {
    pub const ACTIVE: u32 = 0x00;
    pub const ID: u32 = 0x02;
    pub const STYLE: u32 = 0x04;
    pub const PROGRESS: u32 = 0x06;
    pub const STATE: u32 = 0x08;
    pub const WIDTH: u32 = 0x10;
    pub const HEIGHT: u32 = 0x14;
    pub const TARGET: u32 = 0x1e;
    pub const CUR: u32 = 0x2e;
    pub const COLOR: u32 = 0x36;
    pub const INIT: u32 = 0x40;
    pub const OPENING: u32 = 0x44;
    pub const CLOSING: u32 = 0x4c;
    pub const UPDATE: u32 = 0x54;
    pub const DRAW: u32 = 0x58;
}

mod r4 {
    pub const W00: u32 = 0x00;
    pub const W04: u32 = 0x04;
    pub const W06: u32 = 0x06;
    pub const H8: u32 = 0x08;
    pub const HA: u32 = 0x0a;
    pub const HC: u32 = 0x0c;
    pub const P10: u32 = 0x10;
    pub const P14: u32 = 0x14;
    pub const INPUT: u32 = 0x18;
}

mod msg {
    pub const OPEN: u32 = 0x00;
    pub const ID: u32 = 0x04;
    pub const TYPE: u32 = 0x08;
    pub const ALWAYS_DRAW: u32 = 0x0c;
    pub const ALBHED: u32 = 0x10;
    pub const POS_X: u32 = 0x14;
    pub const POS_Y: u32 = 0x16;
    pub const ALIGN: u32 = 0x18;
    pub const FONT_MODE: u32 = 0x1a;
    pub const INPUT_MODE: u32 = 0x1c;
    pub const STATE: u32 = 0x2c;
    pub const W: u32 = 0x38;
    pub const H: u32 = 0x3a;
    pub const TEXT_W: u32 = 0x3c;
    pub const TEXT_H: u32 = 0x3e;
    pub const HANDLE_PAD: u32 = 0xdc;
}

mod input {
    pub const B0: u32 = 0x00;
    pub const STATE: u32 = 0x01;
    pub const CURSOR: u32 = 0x02;
    pub const CANCEL_CURSOR: u32 = 0x03;
    pub const REQUIRED_CHOICES: u32 = 0x06;
    pub const CHOICE_COUNT: u32 = 0x07;
    pub const VALUE: u32 = 0x0c;
    pub const INITIAL_VALUE: u32 = 0x10;
}

mod frame {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x02;
    pub const W: u32 = 0x04;
    pub const H: u32 = 0x06;
}

mod font {
    pub const PIXELS: u32 = 0x00;
    pub const WIDTHS: u32 = 0x04;
}

mod sys {
    pub const F8: u32 = 0x08;
}

/// Address of element `i` of an array whose elements are `size` bytes long.
fn at(base: u32, i: i32, size: u32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(size))
}

/// MENU_CLAMP: the upper bound is tested first.
fn menu_clamp(v: i32, lo: i32, hi: i32) -> i32 {
    if v > hi {
        hi
    } else if v < lo {
        lo
    } else {
        v
    }
}

/// g_TOWindows[i]
fn window(c: &Ctx, i: i32) -> u32 {
    c.word(at(g_TOWindows, i, 4))
}

/// R4PT(i): g_TOMessageWindows[i]
fn msg_slot(c: &Ctx, i: i32) -> u32 {
    c.word(at(g_TOMessageWindows, i, 4))
}

fn r4_p10(c: &Ctx, i: i32) -> u32 {
    c.word(msg_slot(c, i) + r4::P10)
}

fn r4_p14(c: &Ctx, i: i32) -> u32 {
    c.word(msg_slot(c, i) + r4::P14)
}

fn r4_input(c: &Ctx, i: i32) -> u32 {
    c.word(msg_slot(c, i) + r4::INPUT)
}

fn clear_message_slot(c: &mut Ctx, i: i32) {
    let p10 = r4_p10(c, i);
    c.set_u16(p10 + slot::ACTIVE, 0);
    let p14 = r4_p14(c, i);
    c.set_u16(p14 + msg::OPEN, 0);
    let inp = r4_input(c, i);
    c.set_u8(inp + input::B0, 0);
    let p10 = r4_p10(c, i);
    c.set_u16(p10 + slot::STATE, 0);
    let p14 = r4_p14(c, i);
    c.set_u16(p14 + msg::STATE, 0);
    let inp = r4_input(c, i);
    c.set_u8(inp + input::STATE, 0);
}

fn control_message(c: &mut Ctx, i: i32) {
    let w00 = c.i16(msg_slot(c, i) + r4::W00);
    if w00 != 0 {
        let r = to_control_window(c, i);
        call::<i32>(c, F_TOControlMessage, &[i.into()]);
        if r != 0 {
            let p10 = r4_p10(c, i);
            let state = c.i16(p10 + slot::STATE) as i32;
            call::<()>(c, F_TOSetMessageFunc, &[i.into(), state.into()]);
        }
        let w06 = c.i16(msg_slot(c, i) + r4::W06);
        if w06 == 1 {
            call::<()>(c, F_TOGetControlPadStatus, &[i.into()]);
        }
    }
}

fn set_lang(c: &mut Ctx, lang: i32, swap: i32, video: i32) {
    c.set_int(g_TOLang, lang);
    c.set_int(g_TOLangSwapFlag, swap);
    c.set_int(g_TOVideoMode, video);
}

fn draw_condition(c: &mut Ctx, i: i32) -> bool {
    let sm = call::<u32>(c, F_MsGetSaveMenu, &[]);
    let flags = c.int(sm);
    let p14 = r4_p14(c, i);
    ((flags >> 9) & 1) != 0
        || c.int(p14 + msg::TYPE) != 2
        || (c.i16(p14 + msg::FONT_MODE) != 1 && c.i16(p14 + msg::FONT_MODE) != 3)
        || c.u16(p14 + msg::ALBHED) == 0x4000
        || c.i16(p14 + msg::ALWAYS_DRAW) != 0
        || c.int(g_TOExeMessageWindowArea) != 0
}

fn swap_read(c: &mut Ctx, id: i32, buf: u32) {
    let lang = c.int(g_TOSwapEnvLanguage);
    call::<()>(c, F_TODVDFileRead, &[lang.into(), id.into(), buf.into()]);
}

fn swap_start_read(c: &mut Ctx, id: i32, buf: u32) {
    let lang = c.int(g_TOSwapEnvLanguage);
    call::<()>(c, F_TODVDFileStartRead, &[lang.into(), id.into(), buf.into()]);
}

pub fn to_clear_window_slot(c: &mut Ctx, i: i32) {
    let w = window(c, i);
    call::<u32>(c, F_memset, &[w.into(), 0i32.into(), 0x5ci32.into()]);
}

pub fn to_set_exe_window_area(c: &mut Ctx, a: i32) {
    if a == 0 {
        for i in (0..8i32).rev() {
            c.set_word(at(g_TOWindows, i, 4), at(g_TOWindowBufA, i, SLOT_SIZE));
        }
    } else {
        for i in (0..8i32).rev() {
            c.set_word(at(g_TOWindows, i, 4), at(g_TOWindowBufB, i, SLOT_SIZE));
        }
    }
}

pub fn to_snap_window_rect(c: &mut Ctx, w: u32) {
    c.set_u16(w + slot::PROGRESS, 0x1000);
    for k in 0u32..4 {
        let v = c.u16(w + slot::TARGET + 2 * k);
        c.set_u16(w + slot::CUR + 2 * k, v);
    }
}

pub fn to_get_window_struct_adrs(c: &mut Ctx, idx: i32) -> u32 {
    window(c, idx)
}

pub fn to_open_window(c: &mut Ctx, i: i32) {
    let s = window(c, i);
    c.set_u16(s + slot::ACTIVE, 1);
    c.set_u16(s + slot::STATE, 0);
    let init = c.word(s + slot::INIT);
    call::<i32>(c, init, &[s.into()]);
    let s = window(c, i);
    c.set_u16(s + slot::STATE, 1);
    let opening = c.word(s + slot::OPENING);
    c.set_word(s + slot::UPDATE, opening);
}

pub fn to_control_window(c: &mut Ctx, i: i32) -> i32 {
    let m = window(c, i);
    if c.i16(m + slot::ACTIVE) == 0 {
        return 0;
    }
    let update = c.word(m + slot::UPDATE);
    call::<i32>(c, update, &[m.into()])
}

pub fn to_close_window(c: &mut Ctx, i: i32) {
    let s = window(c, i);
    if c.i16(s + slot::ACTIVE) != 0 {
        c.set_u16(s + slot::STATE, 3);
        let closing = c.word(s + slot::CLOSING);
        c.set_word(s + slot::UPDATE, closing);
    }
}

pub fn to_get_window_type(c: &mut Ctx, i: i32) -> i16 {
    let s = window(c, i);
    c.i16(s + slot::STYLE)
}

pub fn to_draw_window(c: &mut Ctx, i: i32) {
    let s = window(c, i);
    if c.i16(s + slot::ACTIVE) != 0 {
        let draw = c.word(s + slot::DRAW);
        call::<i32>(c, draw, &[s.into()]);
    }
}

pub fn to_set_window_status(c: &mut Ctx, i: i32, v: i16) -> i32 {
    let s = window(c, i);
    c.set_u16(s + slot::STATE, v as u16);
    0
}

pub fn to_get_window_status(c: &mut Ctx, i: i32) -> i32 {
    let s = window(c, i);
    c.i16(s + slot::STATE) as i32
}

pub fn to_set_window_kind(c: &mut Ctx, i: i32, v: i32) {
    let s = window(c, i);
    c.set_u16(s + slot::STYLE, v as u16);
    call::<()>(c, F_TOInitWindowCallBack, &[s.into()]);
}

pub fn to_set_window_rect(c: &mut Ctx, i: i32, x: i32, y: i32, w: i32, h: i32) {
    let m = window(c, i);
    c.set_u16(m + slot::WIDTH, w as u16);
    c.set_u16(m + slot::HEIGHT, h as u16);
    c.set_u16(m + slot::TARGET, x as u16);
    c.set_u16(m + slot::TARGET + 2, y as u16);
    c.set_u16(m + slot::TARGET + 4, x.wrapping_add(w) as u16);
    c.set_u16(m + slot::TARGET + 6, y.wrapping_add(h) as u16);
}

pub fn _to_get_window_rect(c: &mut Ctx, i: i32, x: u32, y: u32, w: u32, h: u32) {
    let s = window(c, i);
    let tx = c.i16(s + slot::TARGET) as i32;
    c.set_int(x, tx);
    let ty = c.i16(s + slot::TARGET + 2) as i32;
    c.set_int(y, ty);
    let sw = c.i16(s + slot::WIDTH) as i32;
    c.set_int(w, sw);
    let sh = c.i16(s + slot::HEIGHT) as i32;
    c.set_int(h, sh);
}

pub fn to_set_window_rgba(c: &mut Ctx, i: i32, col0: u8, col1: u8, col2: u8, col3: u8) {
    let s = window(c, i);
    c.set_u8(s + slot::COLOR, col0);
    c.set_u8(s + slot::COLOR + 1, col1);
    c.set_u8(s + slot::COLOR + 2, col2);
    c.set_u8(s + slot::COLOR + 3, col3);
}

pub fn to_init(c: &mut Ctx) {
    to_init_language(c);
    call::<()>(c, F_TOMenuMakeSaveFileName, &[]);
    call::<()>(c, F_TOInitPadData, &[]);
    call::<()>(c, F_TOInitScreen, &[]);
    c.set_int(g_TOExeMessageWindowArea, 0);
    c.set_int(g_TOMessageWindowMode, 0);
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[0x12i32.into(), 0i32.into()]);
    call::<i32>(c, F_TOFTCTransfer, &[p.into()]);
    call::<()>(c, F_user_free, &[p.into(), 2i32.into()]);
    if to_get_ffx_lang_swap_flag(c) == 1 {
        let p = call::<u32>(c, F_TODVDFileReadAuto, &[4i32.into(), 0i32.into()]);
        call::<i32>(c, F_TOFTCTransfer, &[p.into()]);
        call::<()>(c, F_user_free, &[p.into(), 2i32.into()]);
    }
    let lang: i32 = if to_get_ffx_lang(c) == 0x11 || to_get_ffx_lang(c) == 0x12 { 4 } else { 0x12 };
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[lang.into(), 0xbi32.into()]);
    c.set_word(g_TOMenuTexAdrs, p);
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[lang.into(), 0xai32.into()]);
    c.set_word(g_TOBtlMenuTexAdrs, p);
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[lang.into(), 0xfi32.into()]);
    c.set_word(g_TOStrTexAdrs, p);
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[lang.into(), 0xei32.into()]);
    c.set_word(g_TOIconTexAdrs, p);
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[lang.into(), 8i32.into()]);
    c.set_word(g_TOClutPackAdrs, p);
    call::<()>(c, F_TODVDFileRead, &[lang.into(), 6i32.into(), g_TOChangeMacroBuf.into()]);
    c.set_word(g_TOChangeMacroTablePtr, g_TOChangeMacroBuf);
    let albhed = call::<u32>(c, F_TOGetFFXToAlbhedTblAdrs, &[]);
    call::<()>(c, F_TODVDFileRead, &[lang.into(), 5i32.into(), albhed.into()]);
    call::<()>(c, F_TODVDFileRead, &[lang.into(), 7i32.into(), g_TOSjisConvTable.into()]);
    call::<()>(c, F_TODVDFileRead, &[lang.into(), 0x16i32.into(), g_TOSeqBattleData.into()]);
    let p = call::<u32>(c, F_TODVDFileReadAuto, &[0x12i32.into(), 0x13i32.into()]);
    c.set_word(g_TOTextureImage, p);
    call::<()>(c, F_TODVDFileRead, &[0x12i32.into(), 0x14i32.into(), g_TOSeqSysData.into()]);
    call::<()>(c, F_TODVDFileRead, &[0x12i32.into(), 0x15i32.into(), g_TOSeqMenuData.into()]);
    call::<()>(c, F_TOSeqClearSlots, &[]);
    call::<()>(c, F_TkMenuInitSeq, &[]);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[0i32.into(), g_TOSeqSysData.into()]);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[1i32.into(), g_TOSeqMenuData.into()]);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[2i32.into(), g_TOSeqBattleData.into()]);
    to_seq_init_param(c);
    call::<i32>(c, F_MacroDic_Load, &[]);
    c.set_u8(g_TONameSeparatorMacro, 0x12);
    c.set_u8(g_TONameSeparatorMacro + 1, 0x50);
    c.set_u8(g_TONameSeparatorMacro + 2, 0);
    to_set_exe_message_window_area(c, 1);
    for i in 0..8i32 {
        to_init_message_window(c, i);
    }
    for i in 0..8i32 {
        call::<()>(c, F_TOInitMacroCmd, &[i.into()]);
    }
    to_set_exe_message_window_area(c, 0);
    for i in 0..8i32 {
        to_init_message_window(c, i);
    }
    for i in 0..8i32 {
        call::<()>(c, F_TOInitMacroCmd, &[i.into()]);
    }
    call::<()>(c, F_TODapsInit, &[]);
    call::<()>(c, F_TOMenuInit, &[]);
    call::<()>(c, F_TOBtlInit, &[]);
    c.set_u8(g_TODebugPrintFlag, 0);
}

pub fn to_reset1(c: &mut Ctx) {
    call::<()>(c, F_TOInitPadData, &[]);
    c.set_int(g_TOExeMessageWindowArea, 0);
    c.set_int(g_TOMessageWindowMode, 0);
    to_set_exe_message_window_area(c, 1);
    for i in 0..8i32 {
        to_init_message_window(c, i);
    }
    for i in 0..8i32 {
        call::<()>(c, F_TOInitMacroCmd, &[i.into()]);
    }
    to_set_exe_message_window_area(c, 0);
    for i in 0..8i32 {
        to_init_message_window(c, i);
    }
    for i in 0..8i32 {
        call::<()>(c, F_TOInitMacroCmd, &[i.into()]);
    }
    call::<()>(c, F_TOMenuInit, &[]);
    call::<()>(c, F_TOBtlInit, &[]);
    call::<()>(c, F_TODapsInit, &[]);
}

pub fn to_reset2(c: &mut Ctx) {
    call::<()>(c, F_TOSeqClearSlots, &[]);
    call::<()>(c, F_TkMenuInitSeq, &[]);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[0i32.into(), g_TOSeqSysData.into()]);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[1i32.into(), g_TOSeqMenuData.into()]);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[2i32.into(), g_TOSeqBattleData.into()]);
    to_seq_init_param(c);
}

pub fn to_seq_init_param(c: &mut Ctx) {
    with_stack(c, 2, |c, dummy| {
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColMssgWind0.into(), g_TOSeqWindowColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColMssgWind1.into(), g_TOSeqWindowColor1.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyCursorColorMode5.into(), g_TOCursorColorMode5.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyCursorColorMode4.into(), g_TOCursorColorMode4.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyCursorColorHand.into(), g_TOCursorColorHand.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColBsoPlt0.into(), g_TOSeqShapeKindGroup0ColorA.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColBsoPlt1.into(), g_TOSeqShapeKindGroup0ColorB.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColBitemPlt0.into(), g_TOSeqShapeKindGroup1ColorA.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColBitemPlt1.into(), g_TOSeqShapeKindGroup1ColorB.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColBabPlt0.into(), g_TOSeqShapeKindGroup2ColorA.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColBabPlt1.into(), g_TOSeqShapeKindGroup2ColorB.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColLmtPlt0.into(), g_TOSeqShapeKindGroup3ColorA.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColLmtPlt1.into(), g_TOSeqShapeKindGroup3ColorB.into()]);
        call::<()>(c, F_TOSeqGetColorRGBA, &[1i32.into(), g_TOSeqKeyColMenuBg.into(), g_TOSeqColor0R.into(), g_TOSeqColor0G.into(), g_TOSeqColor0B.into(), g_TOSeqColor0A.into()]);
        call::<()>(c, F_TOSeqGetColorRGBA, &[1i32.into(), g_TOSeqKeyColMenuBg0.into(), g_TkMenuColor0R.into(), g_TkMenuColor0G.into(), g_TkMenuColor0B.into(), g_TkMenuColor0A.into()]);
        call::<()>(c, F_TOSeqGetColorRGBA, &[1i32.into(), g_TOSeqKeyColMenuBg1.into(), g_TkMenuColor1R.into(), g_TkMenuColor1G.into(), g_TkMenuColor1B.into(), g_TkMenuColor1A.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectNamePlt.into(), g_TkMenuMainBaseX.into(), g_TkMenuMainBaseY.into(), g_TOChrPlateWidth.into(), dummy.into()]);
        call::<()>(c, F_TOSeqGetNum, &[1i32.into(), g_TOSeqKeyNumNamePltSpc.into(), g_TkMenuMainRowStep.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColNamePlt0.into(), g_TOChrPlateColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColNamePlt1.into(), g_TOChrPlateColor1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosNameStr.into(), g_TOChrPlateNameX.into(), g_TOChrPlateNameY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosHpTex.into(), g_TOChrPlateHpIconX.into(), g_TOChrPlateHpIconY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosHpStr.into(), g_TOChrPlateHpX.into(), g_TOChrPlateHpY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosMpTex.into(), g_TOChrPlateMpIconX.into(), g_TOChrPlateMpIconY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosMpStr.into(), g_TOChrPlateMpX.into(), g_TOChrPlateMpY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosSlvShape.into(), g_TOChrPlateApBaseX.into(), g_TOChrPlateApBaseY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosSpStr.into(), g_TOChrPlateSLvValueDX.into(), g_TOChrPlateSLvValueDY.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectComPlt.into(), g_MenuMainCmdWindowX.into(), g_MenuMainCmdWindowY.into(), g_TOMesBoxW.into(), g_TOMesBoxH.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColComPlt0.into(), g_TOMesBoxColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColComPlt1.into(), g_TOMesBoxColor1.into()]);
        call::<()>(c, F_TOSeqGetNum, &[1i32.into(), g_TOSeqKeyNumComPltSpc.into(), g_MenuMainOptionRowStep.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosComStr.into(), g_TOSeqComStrX.into(), g_TOSeqComStrY.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectHelpSubPlt.into(), g_TOHelpWinX.into(), g_TOHelpWinY.into(), g_TOHelpWinW.into(), dummy.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColHelpSubPlt0.into(), g_TOHelpWinColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColHelpSubPlt1.into(), g_TOHelpWinColor1.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectHelpPlt.into(), g_TOHelpPlateX.into(), g_TOHelpPlateY.into(), g_TOHelpPlateW.into(), dummy.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColHelpPlt0.into(), g_TOHelpPlateColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColHelpPlt1.into(), g_TOHelpPlateColor1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosHelpStr.into(), g_TOHelpTextOfsX.into(), g_TOHelpTextOfsY.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectPlaceSubPlt.into(), g_TkMenuMainPlateAX.into(), g_TkMenuMainPlateAY.into(), g_TkMenuMainPlateAW.into(), dummy.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColPlaceSubPlt0.into(), g_TkMenuMainPlateAColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColPlaceSubPlt1.into(), g_TkMenuMainPlateAColor1.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectPlacePlt.into(), g_TkMenuMainPlateBX.into(), g_TkMenuMainPlateBY.into(), g_TkMenuMainPlateBW.into(), dummy.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColPlacePlt0.into(), g_TkMenuMainPlateBColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColPlacePlt1.into(), g_TkMenuMainPlateBColor1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosPlaceShape.into(), g_TkMenuMainPlateBIconOfsX.into(), g_TkMenuMainPlateBIconOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosPlaceStr.into(), g_TkMenuMainPlateBTextOfsX.into(), g_TkMenuMainPlateBTextOfsY.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColIsnmPlt.into(), g_MenuItemTargetShadowColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColIsnmPlt.into(), g_MenuItemTargetShadowColor1.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColIbnmPlt0.into(), g_MenuItemTargetBackColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColIbnmPlt1.into(), g_MenuItemTargetBackColor1.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColInmLine.into(), g_TOSeqInmLineColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColInmLine.into(), g_TOSeqInmLineColor1.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColInmPlt0.into(), g_MenuItemTargetFrameColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColInmPlt1.into(), g_MenuItemTargetFrameColor1.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColCnamePlt0.into(), g_TOSeqCNamePltColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColCnamePlt1.into(), g_TOSeqCNamePltColor1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosCname.into(), g_TOSeqCNameX.into(), g_TOSeqCNameY.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectCscroll.into(), g_TOSeqCScrollX.into(), g_TOSeqCScrollY.into(), g_TOSeqCScrollW.into(), g_TOSeqCScrollH.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyCol5NamePlt0.into(), g_TOChrPlateAltColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyCol5NamePlt1.into(), g_TOChrPlateAltColor1.into()]);
        call::<()>(c, F_TOSeqGetRect, &[1i32.into(), g_TOSeqKeyRectSnoPlt.into(), g_TOSeqSnoPltX.into(), g_TOSeqSnoPltY.into(), g_TOSeqSnoPltW.into(), g_TOSeqSnoPltH.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColSnoPlt0.into(), g_TOSeqSnoPltColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[1i32.into(), g_TOSeqKeyColSnoPlt1.into(), g_TOSeqSnoPltColor1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TOSeqKeyPosSnoPlt.into(), g_TOSeqSnoPltPosX.into(), g_TOSeqSnoPltPosY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlWindowLayoutPos.into(), g_TOBtlWindowLayoutPosX.into(), g_TOBtlWindowLayoutPosY.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyBtlWinFrameColor0.into(), g_TOBtlWinFrameColor0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyBtlWinFrameColor1.into(), g_TOBtlWinFrameColor1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlStatusWinPos.into(), g_TOBtlStatusWinX.into(), g_TOBtlStatusWinY.into()]);
        call::<()>(c, F_TOSeqGetNum, &[2i32.into(), g_TOSeqKeyBtlStatusWinWidth.into(), g_TOBtlStatusWinWidth.into()]);
        call::<()>(c, F_TOSeqGetNum, &[2i32.into(), g_TOSeqKeyBtlStatusWinRowStep.into(), g_TOBtlStatusWinRowStep.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyBtlStatusWinColorA0.into(), g_TOBtlStatusWinColorA0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyBtlStatusWinColorA1.into(), g_TOBtlStatusWinColorA1.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyBtlStatusWinColorB0.into(), g_TOBtlStatusWinColorB0.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyBtlStatusWinColorB1.into(), g_TOBtlStatusWinColorB1.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlStatusWinPartOfs.into(), g_TOBtlStatusWinPartOfsX.into(), g_TOBtlStatusWinPartOfsY.into()]);
        call::<()>(c, F_TOSeqGetRect, &[2i32.into(), g_TOSeqKeyBtlParamPlateRect.into(), g_TOBtlStatusWinParamOfsX.into(), g_TOBtlStatusWinParamOfsY.into(), g_TOBtlParamPlateW.into(), g_TOBtlParamPlateH.into()]);
        call::<()>(c, F_TOSeqGetColorRGBA, &[2i32.into(), g_TOSeqKeyBtlParamPlateColor.into(), g_TOBtlParamPlateColorR.into(), g_TOBtlParamPlateColorG.into(), g_TOBtlParamPlateColorB.into(), g_TOBtlParamPlateColorA.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlParamHpIconOfs.into(), g_TOBtlParamPlateHpIconOfsX.into(), g_TOBtlParamPlateHpIconOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlParamHpValueOfs.into(), g_TOBtlParamPlateHpValueOfsX.into(), g_TOBtlParamPlateHpValueOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlParamMpIconOfs.into(), g_TOBtlParamPlateMpIconOfsX.into(), g_TOBtlParamPlateMpIconOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlParamMpValueOfs.into(), g_TOBtlParamPlateMpValueOfsX.into(), g_TOBtlParamPlateMpValueOfsY.into()]);
        call::<()>(c, F_TOSeqGetRect, &[2i32.into(), g_TOSeqKeyBtlGaugeFrameRect.into(), g_TOBtlGaugeFrameX.into(), g_TOBtlGaugeFrameY.into(), g_TOBtlGaugeFrameW.into(), g_TOBtlGaugeFrameH.into()]);
        call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOSeqKeyDum54.into(), g_TOSeqColorDum54.into()]);
        call::<()>(c, F_TOSeqGetRect, &[2i32.into(), g_TOSeqKeyBtlGaugeFillRect.into(), g_TOBtlGaugeFillOfsX.into(), g_TOBtlGaugeFillOfsY.into(), g_TOBtlGaugeFillW.into(), g_TOBtlGaugeFillH.into()]);
        call::<()>(c, F_TOSeqGetRect, &[2i32.into(), g_TOSeqKeyBtlSummonListRect.into(), g_TOBtlSummonListX.into(), g_TOBtlChangeListY.into(), g_TOBtlSummonPrimW.into(), g_TOBtlSummonPrimH.into()]);
        call::<()>(c, F_TOSeqGetNum, &[2i32.into(), g_TOSeqKeyBtlSummonListRowPitch.into(), g_TOBtlSummonListRowPitch.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlSummonPrimNameOfs.into(), g_TOBtlChangePrimNameOfsX.into(), g_TOBtlSummonPrimNameOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlChangePrimShapeOfs.into(), g_TOBtlChangePrimShapeOfsX.into(), g_TOBtlChangePrimShapeOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlSummonPrimPlateOfs.into(), g_TOBtlSummonPrimPlateOfsX.into(), g_TOBtlSummonPrimPlateOfsY.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[2i32.into(), g_TOSeqKeyBtlCtbWindowPos.into(), g_TOBtlCtbWindowX.into(), g_TOBtlCtbWindowY.into()]);
        call::<()>(c, F_TOSeqGetNum, &[2i32.into(), g_TOSeqKeyDum60.into(), g_TOSeqNumDum60.into()]);
    });
}

pub fn to_set_exe_message_window_area(c: &mut Ctx, a: i32) {
    if a == 0 {
        for i in (0..8i32).rev() {
            c.set_word(at(g_TOMessageWindows, i, 4), at(g_TOMessageWindowBufA, i, R4_SIZE));
        }
    } else {
        for i in (0..8i32).rev() {
            c.set_word(at(g_TOMessageWindows, i, 4), at(g_TOMessageWindowBufB, i, R4_SIZE));
        }
    }
    to_store_exe_message_window_area(c, a);
    to_set_exe_window_area(c, a);
    call::<()>(c, F_TOSetExeMessageArea, &[a.into()]);
}

pub fn func_0020a758(_c: &mut Ctx) {}

pub fn to_get_international_base_dic_type(c: &mut Ctx) -> i32 {
    if to_get_ffx_lang(c) == 0 {
        if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
            0
        } else {
            4
        }
    } else {
        4
    }
}

pub fn to_get_exe_message_window_area(c: &mut Ctx) -> i32 {
    c.int(g_TOExeMessageWindowArea)
}

pub fn to_store_exe_message_window_area(c: &mut Ctx, v: i32) {
    c.set_int(g_TOExeMessageWindowArea, v);
}

pub fn to_init_scene_message_window(c: &mut Ctx) {
    for i in 0..8i32 {
        clear_message_slot(c, i);
    }
}

pub fn to_term_nop(_c: &mut Ctx) {}

pub fn to_init_message_window(c: &mut Ctx, i: i32) {
    let r = msg_slot(c, i);
    call::<u32>(c, F_memset, &[r.into(), 0i32.into(), 0x1ci32.into()]);
    let p10 = to_get_window_struct_adrs(c, i);
    let r = msg_slot(c, i);
    c.set_word(r + r4::P10, p10);
    let p14 = call::<u32>(c, F__TOGetMessageStructAdrs, &[i.into()]);
    let r = msg_slot(c, i);
    c.set_word(r + r4::P14, p14);
    let inp = call::<u32>(c, F__TOGetSelectStructAdrs, &[i.into()]);
    let r = msg_slot(c, i);
    c.set_word(r + r4::INPUT, inp);
    let p10 = r4_p10(c, i);
    call::<u32>(c, F_memset, &[p10.into(), 0i32.into(), 0x5ci32.into()]);
    call::<()>(c, F_TOInitMessage, &[i.into()]);
    let p10 = r4_p10(c, i);
    c.set_u16(p10 + slot::ID, i as u16);
    let p14 = r4_p14(c, i);
    c.set_u16(p14 + msg::ID, i as u16);
    let r = msg_slot(c, i);
    c.set_u16(r + r4::W04, 0xffff);
    let p14 = r4_p14(c, i);
    c.set_word(p14 + msg::HANDLE_PAD, F_TOFuncPadMessageNewPage);
}

pub fn to_open_message_window(c: &mut Ctx, w: i32) {
    let r = msg_slot(c, w);
    c.set_u16(r + r4::W00, 1);
    to_open_window(c, w);
    call::<()>(c, F_TOOpenMessage, &[w.into()]);
}

pub fn to_close_message_window(c: &mut Ctx, i: i32) {
    to_close_window(c, i);
    call::<()>(c, F_TOCloseMessage, &[i.into()]);
}

pub fn to_clear_message_slot(c: &mut Ctx, i: i32) {
    clear_message_slot(c, i);
}

pub fn to_control_message_window(c: &mut Ctx) {
    call::<()>(c, F_TOGetPadStatus, &[]);
    for i in 0..8i32 {
        control_message(c, i);
    }
}

pub fn to_draw_message_window(c: &mut Ctx) {
    call::<()>(c, F_TOSetAddPkt, &[]);
    call::<()>(c, F_TOTransTexture, &[]);
    call::<()>(c, F_TOSetPktBuffAdrs, &[0x01f0_0000u32.into(), 0x10_0000i32.into(), 0xf_0000i32.into()]);
    call::<()>(c, F_TOOpenPktbuff, &[]);
    with_stack(c, 16, |c, area| {
        to_sort_message_window_priority(c, area);
        call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
        call::<()>(c, F_TOBtlInitGS, &[]);
        for i in 0..8i32 {
            if draw_condition(c, i) {
                to_draw_window(c, i);
                call::<()>(c, F_TODrawMessage, &[i.into()]);
            }
        }
        call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
        call::<()>(c, F_TODrawBtlWindow, &[]);
        call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
        call::<()>(c, F_TODrawNumberQueue, &[]);
        call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
        if c.i8(g_TODebugPrintFlag) != 0 {
            call::<()>(c, F_TOMkpPadButtonState, &[0xai32.into(), 0x172i32.into()]);
        }
        call::<()>(c, F_TOClosePktbuff, &[]);
        call::<()>(c, F_TODrawKick, &[]);
        c.set_u8(toPad + 0, 1);
        call::<()>(c, F_TOInitAddPkt, &[]);
        call::<()>(c, F_TODapsDraw, &[]);
    });
}

pub fn to_control_message_window_for_menu(c: &mut Ctx) {
    for i in 0..8i32 {
        control_message(c, i);
    }
}

pub fn to_draw_message_window_for_menu(c: &mut Ctx) {
    call::<()>(c, F_TOSetPktBuffAdrs, &[0x01f0_0000u32.into(), 0x10_0000i32.into(), 0xf_0000i32.into()]);
    call::<()>(c, F_TOOpenPktbuff, &[]);
    with_stack(c, 16, |c, area| {
        to_sort_message_window_priority(c, area);
        call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
        call::<()>(c, F_TOBtlInitGS, &[]);
        for i in 0..8i32 {
            if draw_condition(c, i) {
                to_draw_window(c, i);
                call::<()>(c, F_TODrawMessage, &[i.into()]);
            }
        }
        call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
        call::<()>(c, F_TOClosePktbuff, &[]);
        call::<()>(c, F_TODrawKick, &[]);
        c.set_u8(toPad + 0, 1);
    });
}

pub fn to_all_close_message_window(c: &mut Ctx) {
    for i in 0..8i32 {
        to_close_window(c, i);
        call::<()>(c, F_TOCloseMessage, &[i.into()]);
    }
}

pub fn to_all_clear_message_window(c: &mut Ctx) {
    for i in 0..8i32 {
        clear_message_slot(c, i);
    }
}

pub fn to_set_message_window_type(c: &mut Ctx, i: i32, mode: i32, v: i32) {
    to_set_window_kind(c, i, mode);
    call::<i32>(c, F_TOSetMessageType, &[i.into(), v.into()]);
}

pub fn to_set_message_window_position(c: &mut Ctx, i: i32, align: i32, mut x: i32, mut y: i32) {
    let r = msg_slot(c, i);
    c.set_u16(r + r4::HC, align as u16);
    c.set_u16(r + r4::H8, x as u16);
    c.set_u16(r + r4::HA, y as u16);
    let p14 = r4_p14(c, i);
    c.set_u16(p14 + msg::ALIGN, align as u16);
    c.set_u16(p14 + msg::POS_X, x as u16);
    c.set_u16(p14 + msg::POS_Y, y as u16);

    let k = c.i16(r4_p10(c, i) + slot::STYLE) as i32;
    let p14 = r4_p14(c, i);
    let tw = c.i16(p14 + msg::W) as i32;
    let th = c.i16(p14 + msg::H) as i32;
    let f = at(g_TOMessageWindowFrameTable, k, 8);
    let mut w: i16 = (c.u16(f + frame::X) as i32 + c.u16(f + frame::W) as i32) as i16;
    let mut h: i16 = (c.u16(f + frame::Y) as i32 + c.u16(f + frame::H) as i32) as i16;
    w = (w as i32 + tw) as i16;
    h = (h as i32 + th) as i16;

    match align {
        0 => {}
        4 => {
            x = x.wrapping_sub(((w as i32) / 2) as i16 as i32);
            y = y.wrapping_sub(((h as i32) / 2) as i16 as i32);
        }
        2 => {
            x = x.wrapping_sub(w as i32);
        }
        3 => {
            x = x.wrapping_sub(w as i32);
            y = y.wrapping_sub(h as i32);
        }
        1 => {
            y = y.wrapping_sub(h as i32);
        }
        _ => {}
    }

    w = menu_clamp(w as i32, 0, 0x1ff) as i16;
    x = menu_clamp(x, 0, 0x1ffi32.wrapping_sub(w as i32));
    if to_get_message_window_mode(c) == 1 {
        h = menu_clamp(h as i32, 4, 0x7f) as i16;
        y = menu_clamp(y, 4, 0x7bi32.wrapping_sub(h as i32));
    } else {
        h = menu_clamp(h as i32, 4, 0x19f) as i16;
        y = menu_clamp(y, 4, 0x19bi32.wrapping_sub(h as i32));
    }
    to_place_message_window(c, i, x, y, w as i32, h as i32);
}

pub fn to_set_message_window_position_rect(c: &mut Ctx, i: i32, align: i32, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    match align {
        0 => {}
        4 => {
            x = x.wrapping_sub(w / 2);
            y = y.wrapping_sub(h / 2);
        }
        2 => {
            x = x.wrapping_sub(w);
        }
        3 => {
            x = x.wrapping_sub(w);
            y = y.wrapping_sub(h);
        }
        1 => {
            y = y.wrapping_sub(h);
        }
        _ => {}
    }
    w = menu_clamp(w, 0, 0x1ff);
    h = menu_clamp(h, 4, 0x19b);
    x = menu_clamp(x, 0, 0x1ffi32.wrapping_sub(w));
    y = menu_clamp(y, 4, 0x19bi32.wrapping_sub(h));
    to_place_message_window(c, i, x, y, w, h);
}

pub fn to_get_message_window_wh(c: &mut Ctx, font: i32, text: u32) -> i32 {
    let k = c.i16(r4_p10(c, font) + slot::STYLE) as i32;
    let f = at(g_TOMessageWindowFrameTable, k, 8);
    let mut x: i16 = (c.u16(f + frame::X) as i32 + c.u16(f + frame::W) as i32) as i16;
    let mut y: i16 = (c.u16(f + frame::Y) as i32 + c.u16(f + frame::H) as i32) as i16;
    with_stack(c, 4, |c, size| {
        let mode = c.i16(r4_p14(c, font) + msg::FONT_MODE) as i32;
        call::<u32>(
            c,
            F__TOGetMessageWH,
            &[font.into(), text.into(), size.into(), size.wrapping_add(2).into(), mode.into(), 0i32.into()],
        );
    });
    let p14 = r4_p14(c, font);
    x = (x as i32 + c.i16(p14 + msg::TEXT_W) as i32) as i16;
    y = (y as i32 + c.i16(p14 + msg::TEXT_H) as i32) as i16;
    (y as i32).wrapping_shl(16) | (x as i32)
}

pub fn to_place_message_window(c: &mut Ctx, id: i32, x: i32, y: i32, w: i32, h: i32) {
    to_set_window_rect(c, id, x, y, w, h);
    if to_get_message_window_mode(c) == 1 {
        call::<()>(c, F_TOSetMessageArea, &[id.into(), x.into(), y.into(), w.into(), h.into()]);
    } else {
        let k = c.i16(r4_p10(c, id) + slot::STYLE) as i32;
        let f = at(g_TOMessageWindowFrameTable, k, 8);
        let dx = c.u16(f + frame::X) as i16 as i32;
        let dy = c.u16(f + frame::Y) as i16 as i32;
        let fw = c.u16(f + frame::W) as i16 as i32;
        let fh = c.u16(f + frame::H) as i16 as i32;
        let nx = x.wrapping_add(dx);
        let ny = y.wrapping_add(dy);
        let nw = w.wrapping_sub(dx.wrapping_add(fw));
        let nh = h.wrapping_sub(dy.wrapping_add(fh));
        call::<()>(c, F_TOSetMessageArea, &[id.into(), nx.into(), ny.into(), nw.into(), nh.into()]);
    }
}

pub fn to_set_select_message_window(c: &mut Ctx, i: i32, cursor: i32, cancel_cursor: i32, required: i32) {
    let p14 = r4_p14(c, i);
    c.set_u16(p14 + msg::INPUT_MODE, 1);
    let inp = r4_input(c, i);
    c.set_u8(inp + input::STATE, 0);
    let inp = r4_input(c, i);
    c.set_u8(inp + input::CURSOR, cursor as u8);
    c.set_u8(inp + input::CANCEL_CURSOR, cancel_cursor as u8);
    let inp = r4_input(c, i);
    c.set_u8(inp + input::CHOICE_COUNT, 0);
    c.set_u8(inp + input::REQUIRED_CHOICES, required as u8);
    let p14 = r4_p14(c, i);
    c.set_word(p14 + msg::HANDLE_PAD, F_TOFuncPadMessageSelect);
}

pub fn to_set_input_value_message_window(c: &mut Ctx, i: i32, x: i32, mut y: i32, v: i32) {
    let n: i32 = if x < 8 {
        if x < 0 {
            0
        } else {
            x
        }
    } else {
        7
    };
    if y < 8 {
        if y < 0 {
            y = 0;
        }
    } else {
        y = 7;
    }
    let inp = r4_input(c, i);
    c.set_u8(inp + input::CURSOR, n as u8);
    let inp = r4_input(c, i);
    c.set_u8(inp + input::CANCEL_CURSOR, y as u8);
    let inp = r4_input(c, i);
    c.set_int(inp + input::INITIAL_VALUE, v);
    let p14 = r4_p14(c, i);
    c.set_word(p14 + msg::HANDLE_PAD, F_TOFuncPadMessageInputValue);
    let inp = r4_input(c, i);
    c.set_int(inp + input::VALUE, v);
}

pub fn to_set_message_window_priority(c: &mut Ctx, i: i32, v: i32) {
    let r = msg_slot(c, i);
    c.set_u16(r + r4::W04, v as u16);
}

pub fn to_sort_message_window_priority(c: &mut Ctx, out: u32) {
    // (id, pri) of the eight window slots
    let mut arr: [(i16, i16); 8] = [(0x7fff, 0x7fff); 8];
    for i in 0..8usize {
        let p = msg_slot(c, i as i32);
        if c.i16(p + r4::W00) == 1 {
            arr[i] = (i as i16, c.i16(p + r4::W04));
        }
    }
    for i in 0..8usize {
        for j in 0..8usize {
            if arr[j].1 < arr[i].1 {
                let tmp = arr[i];
                arr[i] = arr[j];
                arr[j] = tmp;
            }
        }
    }
    call::<u32>(c, F_memset, &[out.into(), (-1i32).into(), 0x10i32.into()]);
    let mut o = out;
    let mut i = 0usize;
    while i < 8 && arr[i].0 != 0x7fff {
        c.set_u16(o, arr[i].0 as u16);
        o = o.wrapping_add(2);
        i += 1;
    }
}

pub fn to_set_message_window_focus(c: &mut Ctx, i: i32) {
    for j in 0..8i32 {
        let r = msg_slot(c, j);
        c.set_u16(r + r4::W06, 0);
    }
    let r = msg_slot(c, i);
    c.set_u16(r + r4::W06, 1);
}

pub fn to_set_message_window_mode(c: &mut Ctx, v: i32) {
    c.set_int(g_TOMessageWindowMode, v);
}

pub fn to_get_message_window_mode(c: &mut Ctx) -> i32 {
    c.int(g_TOMessageWindowMode)
}

pub fn to_init_language(c: &mut Ctx) {
    let lang = call::<i32>(c, F_FFXGetLang, &[]);
    match lang {
        0 => {
            let asia = call::<u8>(c, F_FFXGetAsiaMode, &[]);
            match asia {
                0 => set_lang(c, 0, 1, 0),
                1 => set_lang(c, 0x11, 1, 0),
                2 => set_lang(c, 0x12, 1, 0),
                _ => {}
            }
        }
        1 => set_lang(c, 1, 0, 0),
        6 => set_lang(c, 2, 0, 1),
        2 => set_lang(c, 3, 0, 1),
        3 => set_lang(c, 4, 0, 1),
        4 => set_lang(c, 5, 0, 1),
        5 => set_lang(c, 6, 0, 1),
        _ => {}
    }
}

pub fn to_get_ffx_lang(c: &mut Ctx) -> i32 {
    c.int(g_TOLang)
}

pub fn to_get_ffx_lang_swap_flag(c: &mut Ctx) -> i32 {
    c.int(g_TOLangSwapFlag)
}

pub fn to_get_ffx_video_mode(c: &mut Ctx) -> i32 {
    c.int(g_TOVideoMode)
}

pub fn to_get_font_image_adrs(c: &mut Ctx, i: i32) -> u32 {
    c.word(at(g_TOFonts, i, 0x10) + font::PIXELS)
}

pub fn to_get_font_width_tbl_adrs(c: &mut Ctx, i: i32) -> u32 {
    c.word(at(g_TOFonts, i, 0x10) + font::WIDTHS)
}

pub fn to_get_menu_tex_adrs(c: &mut Ctx) -> u32 {
    c.word(g_TOMenuTexAdrs)
}

pub fn to_get_btl_menu_tex_adrs(c: &mut Ctx) -> u32 {
    c.word(g_TOBtlMenuTexAdrs)
}

pub fn to_get_str_tex_adrs(c: &mut Ctx) -> u32 {
    c.word(g_TOStrTexAdrs)
}

pub fn to_get_icon_tex_adrs(c: &mut Ctx) -> u32 {
    c.word(g_TOIconTexAdrs)
}

pub fn to_get_clut_pack_adrs(c: &mut Ctx) -> u32 {
    c.word(g_TOClutPackAdrs)
}

pub fn to_get_seq_sys_adrs(_c: &mut Ctx) -> u32 {
    g_TOSeqSysData
}

pub fn to_get_seq_menu_adrs(_c: &mut Ctx) -> u32 {
    g_TOSeqMenuData
}

pub fn to_get_seq_battle_adrs(_c: &mut Ctx) -> u32 {
    g_TOSeqBattleData
}

pub fn to_swap_international_env_init(c: &mut Ctx, a: i32) {
    call::<()>(c, F_MsSetSaveConfigEnglish, &[a.into()]);
    c.set_int(g_TOSwapEnvNBState, 0);
    let lang = if a == 1 { 4 } else { 0x12 };
    c.set_int(g_TOSwapEnvLanguage, lang);
    c.set_int(g_TOSwapEnvDone, 0);
    c.set_int(g_TOSwapEnvExecFlag, 0);
    c.set_int(g_TOSwapEnvBattleReadIdx, 0);
}

pub fn to_swap_international_env_exec(c: &mut Ctx) -> i32 {
    c.set_int(g_TOSwapEnvExecFlag, 1);
    let p = to_get_menu_tex_adrs(c);
    swap_read(c, 0xb, p);
    let p = to_get_btl_menu_tex_adrs(c);
    swap_read(c, 0xa, p);
    let p = to_get_str_tex_adrs(c);
    swap_read(c, 0xf, p);
    let p = to_get_icon_tex_adrs(c);
    swap_read(c, 0xe, p);
    let p = to_get_clut_pack_adrs(c);
    swap_read(c, 8, p);
    swap_read(c, 6, g_TOChangeMacroBuf);
    let albhed = call::<u32>(c, F_TOGetFFXToAlbhedTblAdrs, &[]);
    swap_read(c, 5, albhed);
    swap_read(c, 7, g_TOSjisConvTable);
    call::<()>(c, F_TOSeqInitAllScene, &[2i32.into()]);
    swap_read(c, 0x16, g_TOSeqBattleData);
    call::<()>(c, F_TkMenuSetSceneDataAdrs, &[2i32.into(), g_TOSeqBattleData.into()]);
    to_seq_init_param(c);
    call::<i32>(c, F_MsBattleReadData, &[]);
    c.set_int(g_TOSwapEnvExecFlag, 0);
    c.set_int(g_TOSwapEnvDone, 1);
    1
}

pub fn to_swap_international_env_exec_non_block(c: &mut Ctx) -> i32 {
    let st = g_TOSwapEnvNBState;
    let s = c.int(st);
    match s {
        0 => {
            c.set_int(g_TOSwapEnvExecFlag, 1);
            c.set_int(st, 1);
        }
        1 => c.set_int(st, 2),
        2 => {
            let p = to_get_menu_tex_adrs(c);
            swap_start_read(c, 0xb, p);
            c.set_int(st, 3);
        }
        3 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 4);
            }
        }
        4 => {
            let p = to_get_btl_menu_tex_adrs(c);
            swap_start_read(c, 0xa, p);
            c.set_int(st, 5);
        }
        5 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 6);
            }
        }
        6 => {
            let p = to_get_str_tex_adrs(c);
            swap_start_read(c, 0xf, p);
            c.set_int(st, 7);
        }
        7 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 8);
            }
        }
        8 => {
            let p = to_get_icon_tex_adrs(c);
            swap_start_read(c, 0xe, p);
            c.set_int(st, 9);
        }
        9 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 10);
            }
        }
        10 => {
            let p = to_get_clut_pack_adrs(c);
            swap_start_read(c, 8, p);
            c.set_int(st, 11);
        }
        11 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 12);
            }
        }
        12 => {
            swap_start_read(c, 6, g_TOChangeMacroBuf);
            c.set_int(st, 13);
        }
        13 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 14);
            }
        }
        14 => {
            let p = call::<u32>(c, F_TOGetFFXToAlbhedTblAdrs, &[]);
            swap_start_read(c, 5, p);
            c.set_int(st, 15);
        }
        15 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 16);
            }
        }
        16 => {
            swap_start_read(c, 7, g_TOSjisConvTable);
            c.set_int(st, 17);
        }
        17 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 18);
            }
        }
        18 | 19 => {
            if s == 18 {
                call::<()>(c, F_TOSeqInitAllScene, &[2i32.into()]);
                c.set_int(st, 19);
            }
            swap_start_read(c, 0x16, g_TOSeqBattleData);
            c.set_int(st, 20);
        }
        20 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 21);
            }
        }
        21 => {
            call::<()>(c, F_TkMenuSetSceneDataAdrs, &[2i32.into(), g_TOSeqBattleData.into()]);
            to_seq_init_param(c);
            c.set_int(st, 22);
        }
        22 => {
            c.set_int(st, 23);
            c.set_int(g_TOSwapEnvBattleReadIdx, 0);
        }
        23 => {
            let idx = c.int(g_TOSwapEnvBattleReadIdx);
            if call::<i32>(c, F_MsBattleReadDataNB, &[idx.into()]) != 0 {
                c.set_int(st, 24);
            } else {
                c.set_int(st, 26);
            }
        }
        24 => {
            let cd = call::<u32>(c, F_GetCD, &[]);
            let f8 = c.word(cd + sys::F8);
            if call::<i32>(c, f8, &[1i32.into()]) == 0 {
                c.set_int(st, 25);
            }
        }
        25 => {
            c.set_int(st, 23);
            let idx = c.int(g_TOSwapEnvBattleReadIdx);
            c.set_int(g_TOSwapEnvBattleReadIdx, idx.wrapping_add(1));
        }
        26 => c.set_int(st, 27),
        27 => c.set_int(st, 28),
        28 => {
            c.set_int(g_TOSwapEnvDone, 1);
            c.set_int(g_TOSwapEnvExecFlag, 0);
        }
        _ => {}
    }
    if c.i8(g_TODebugPrintFlag) != 0 {
        call::<()>(c, F_TODapsSetPos, &[0x1ei32.into(), 0x1ei32.into()]);
        let state = c.int(st);
        call::<()>(c, F_TODapsPrintf, &[g_TOSwapEnvReadStateFmt.into(), state.into()]);
        let idx = c.int(g_TOSwapEnvBattleReadIdx);
        call::<()>(c, F_TODapsPrintf, &[g_TOSwapEnvCountFmt.into(), idx.into()]);
    }
    c.int(g_TOSwapEnvDone)
}

pub fn to_get_swap_env_exec_flag(c: &mut Ctx) -> i32 {
    c.int(g_TOSwapEnvExecFlag)
}

pub fn to_get_menu_lang_file_group(c: &mut Ctx) -> i32 {
    let r = to_get_ffx_lang_swap_flag(c);
    if r == 1 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == r {
        return 4;
    }
    0x12
}

pub fn to_swap_international_env_init_menu(c: &mut Ctx, a: i32) {
    call::<()>(c, F_MsSetSaveConfigEnglish, &[a.into()]);
    c.set_int(g_TOSwapEnvMenuState, 0);
    let lang = if a == 1 { 4 } else { 0x12 };
    c.set_int(g_TOSwapEnvMenuLanguage, lang);
    c.set_int(g_TOSwapEnvMenuDone, 0);
}

pub fn to_swap_international_env_exec_menu(c: &mut Ctx) -> i32 {
    let st = g_TOSwapEnvMenuState;
    let s = c.int(st);
    match s {
        0 => c.set_int(st, 1),
        1 => c.set_int(st, 2),
        2 => {
            let lang = c.int(g_TOSwapEnvMenuLanguage);
            call::<()>(c, F_TODVDFileStartRead, &[lang.into(), 0xdi32.into(), 0x01d3_eb00u32.into()]);
            c.set_int(st, 3);
        }
        3 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(st, 6);
            }
        }
        6 => c.set_int(g_TOSwapEnvMenuDone, 1),
        _ => {}
    }
    c.int(g_TOSwapEnvMenuDone)
}

game! {
    F_TOClearWindowSlot => to_clear_window_slot(i32);
    F_TOSetExeWindowArea => to_set_exe_window_area(i32);
    F_TOSnapWindowRect => to_snap_window_rect(u32);
    F_TOGetWindowStructAdrs => to_get_window_struct_adrs(i32) -> u32;
    F_TOOpenWindow => to_open_window(i32);
    F_TOControlWindow => to_control_window(i32) -> i32;
    F_TOCloseWindow => to_close_window(i32);
    F_TOGetWindowType => to_get_window_type(i32) -> i16;
    F_TODrawWindow => to_draw_window(i32);
    F_TOSetWindowStatus => to_set_window_status(i32, i16) -> i32;
    F_TOGetWindowStatus => to_get_window_status(i32) -> i32;
    F_TOSetWindowKind => to_set_window_kind(i32, i32);
    F_TOSetWindowRect => to_set_window_rect(i32, i32, i32, i32, i32);
    F__TOGetWindowRect => _to_get_window_rect(i32, u32, u32, u32, u32);
    F_TOSetWindowRGBA => to_set_window_rgba(i32, u8, u8, u8, u8);
    F_TOInit => to_init();
    F_TOReset1 => to_reset1();
    F_TOReset2 => to_reset2();
    F_TOSeqInitParam => to_seq_init_param();
    F_TOSetExeMessageWindowArea => to_set_exe_message_window_area(i32);
    F_func_0020A758 => func_0020a758();
    F_TOGetInternationalBaseDicType => to_get_international_base_dic_type() -> i32;
    F_TOGetExeMessageWindowArea => to_get_exe_message_window_area() -> i32;
    F_TOStoreExeMessageWindowArea => to_store_exe_message_window_area(i32);
    F_TOInitSceneMessageWindow => to_init_scene_message_window();
    F_TOTermNop => to_term_nop();
    F_TOInitMessageWindow => to_init_message_window(i32);
    F_TOOpenMessageWindow => to_open_message_window(i32);
    F_TOCloseMessageWindow => to_close_message_window(i32);
    F_TOClearMessageSlot => to_clear_message_slot(i32);
    F_TOControlMessageWindow => to_control_message_window();
    F_TODrawMessageWindow => to_draw_message_window();
    F_TOControlMessageWindowForMenu => to_control_message_window_for_menu();
    F_TODrawMessageWindowForMenu => to_draw_message_window_for_menu();
    F_TOAllCloseMessageWindow => to_all_close_message_window();
    F_TOAllClearMessageWindow => to_all_clear_message_window();
    F_TOSetMessageWindowType => to_set_message_window_type(i32, i32, i32);
    F_TOSetMessageWindowPosition => to_set_message_window_position(i32, i32, i32, i32);
    F_TOSetMessageWindowPositionRect => to_set_message_window_position_rect(i32, i32, i32, i32, i32, i32);
    F_TOGetMessageWindowWH => to_get_message_window_wh(i32, u32) -> i32;
    F_TOPlaceMessageWindow => to_place_message_window(i32, i32, i32, i32, i32);
    F_TOSetSelectMessageWindow => to_set_select_message_window(i32, i32, i32, i32);
    F_TOSetInputValueMessageWindow => to_set_input_value_message_window(i32, i32, i32, i32);
    F_TOSetMessageWindowPriority => to_set_message_window_priority(i32, i32);
    F_TOSortMessageWindowPriority => to_sort_message_window_priority(u32);
    F_TOSetMessageWindowFocus => to_set_message_window_focus(i32);
    F_TOSetMessageWindowMode => to_set_message_window_mode(i32);
    F_TOGetMessageWindowMode => to_get_message_window_mode() -> i32;
    F_TOInitLanguage => to_init_language();
    F_TOGetFFXLang => to_get_ffx_lang() -> i32;
    F_TOGetFFXLangSwapFlag => to_get_ffx_lang_swap_flag() -> i32;
    F_TOGetFFXVideoMode => to_get_ffx_video_mode() -> i32;
    F_TOGetFontImageAdrs => to_get_font_image_adrs(i32) -> u32;
    F_TOGetFontWidthTblAdrs => to_get_font_width_tbl_adrs(i32) -> u32;
    F_TOGetMenuTexAdrs => to_get_menu_tex_adrs() -> u32;
    F_TOGetBtlMenuTexAdrs => to_get_btl_menu_tex_adrs() -> u32;
    F_TOGetStrTexAdrs => to_get_str_tex_adrs() -> u32;
    F_TOGetIconTexAdrs => to_get_icon_tex_adrs() -> u32;
    F_TOGetClutPackAdrs => to_get_clut_pack_adrs() -> u32;
    F_TOGetSeqSysAdrs => to_get_seq_sys_adrs() -> u32;
    F_TOGetSeqMenuAdrs => to_get_seq_menu_adrs() -> u32;
    F_TOGetSeqBattleAdrs => to_get_seq_battle_adrs() -> u32;
    F_TOSwapInternationalEnvInit => to_swap_international_env_init(i32);
    F_TOSwapInternationalEnvExec => to_swap_international_env_exec() -> i32;
    F_TOSwapInternationalEnvExecNonBlock => to_swap_international_env_exec_non_block() -> i32;
    F_TOGetSwapEnvExecFlag => to_get_swap_env_exec_flag() -> i32;
    F_TOGetMenuLangFileGroup => to_get_menu_lang_file_group() -> i32;
    F_TOSwapInternationalEnvInitMenu => to_swap_international_env_init_menu(i32);
    F_TOSwapInternationalEnvExecMenu => to_swap_international_env_exec_menu() -> i32;
}
