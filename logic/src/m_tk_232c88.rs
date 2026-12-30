//! Name entry window of the Tk menu: layout, key grid, typed name, window callbacks and their control.
use crate::prelude::*;

/// Offsets in a menu window (Task).
mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CONTROL_CHECK: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const LAYER: u32 = 0x3e;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const SELECTION: u32 = 0x48;
    pub const RAW: u32 = 0x58;
    pub const STATUS_MODE: u32 = 0x58;
    pub const STATUS_COLOR: u32 = 0x5c;
    pub const STATUS_BACKGROUND: u32 = 0x60;
    pub const STATUS_PANEL: u32 = 0x64;
}

/// Offsets in a FlagRec.
mod flag_rec {
    pub const RECT_X: u32 = 0x0;
    pub const RECT_Y: u32 = 0x2;
    pub const SIZE: u32 = 0x18;
}

mod pt16 {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const SIZE: u32 = 0x4;
}

mod pt16s {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
}

mod flag4 {
    pub const ON: u32 = 0x0;
    pub const B1: u32 = 0x1;
    pub const B2: u32 = 0x2;
    pub const SIZE: u32 = 0x4;
}

mod u4id4 {
    pub const ID: u32 = 0x0;
    pub const LEN: u32 = 0x2;
    pub const SIZE: u32 = 0x4;
}

/// Address of element `index` of an array whose elements are `size` bytes.
fn at(base: u32, index: i32, size: u32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(size))
}

/// Address of the name character slot `i` (Flag4 array).
fn chars(i: i32) -> u32 {
    at(g_TkMenuNameEntryChars, i, flag4::SIZE)
}

fn play_se(c: &mut Ctx, handle: u32) {
    call::<()>(c, F_SndSepPlaySimple, &[handle.into()]);
}

/// TOGetFFXLang() == 0
fn lang_zero(c: &mut Ctx) -> bool {
    call::<i32>(c, F_TOGetFFXLang, &[]) == 0
}

/// MsGetSaveConfigEnglish() == 0
fn config_zero(c: &mut Ctx) -> bool {
    call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0
}

fn copy_flag_rec(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..6u32 {
        let v = c.word(src + k * 4);
        c.set_word(dst + k * 4, v);
    }
}

/// Address of the key-block offset (s16 pair) for a block 0, 1 or 2.
fn block_pos(k: i32) -> Option<u32> {
    match k {
        0 => Some(g_TkMenuNameEntryKeyBlockPos0),
        1 => Some(g_TkMenuNameEntryKeyBlockPos1),
        2 => Some(g_TkMenuNameEntryKeyBlockPos2),
        _ => None,
    }
}

/// Zero-terminated id list of the keys shown for the current language and page.
fn key_list(c: &mut Ctx) -> u32 {
    if lang_zero(c) {
        if config_zero(c) {
            if c.int(g_TkMenuNameEntryChrId) < 0 {
                let page = c.int(g_TkMenuNameEntryPage);
                c.word(at(g_TkMenuNameEntryKeyPageTable, page, 4))
            } else {
                g_TkMenuNameEntryKeyPage2
            }
        } else {
            g_TkMenuNameEntryKeysJpEnglish
        }
    } else {
        g_TkMenuNameEntryKeysIntl
    }
}

fn face_pos(c: &mut Ctx) -> (i32, i32) {
    let x = c.i16(g_TkMenuNameEntryFacePos) as i32;
    let y = c.i16(g_TkMenuNameEntryFacePos + 2) as i32;
    (x, y)
}

pub fn menu_name_entry_get_char_info(c: &mut Ctx) -> u32 {
    if c.int(g_TkMenuNameEntryChrId) < 0 {
        if lang_zero(c) {
            if config_zero(c) {
                return g_TkMenuNameEntryNoCharInfoJp;
            }
            return g_TkMenuNameEntryNoCharInfoIntl;
        }
        return g_TkMenuNameEntryNoCharInfoIntl;
    }
    if lang_zero(c) {
        if config_zero(c) {
            return at(g_TkMenuNameEntryCharInfoJp, c.int(g_TkMenuNameEntryChrId), u4id4::SIZE);
        }
        return at(g_TkMenuNameEntryCharInfoJp, c.int(g_TkMenuNameEntryChrId), u4id4::SIZE);
    }
    at(g_TkMenuNameEntryCharInfoIntl, c.int(g_TkMenuNameEntryChrId), u4id4::SIZE)
}

pub fn menu_name_entry_cursor_table(c: &mut Ctx) -> u32 {
    if lang_zero(c) {
        if config_zero(c) {
            if c.int(g_TkMenuNameEntryChrId) < 0 {
                return g_TkMenuNameEntryCursorTableNoCharJp;
            }
            return g_TkMenuNameEntryCursorTableJp;
        }
        if c.int(g_TkMenuNameEntryChrId) < 0 {
            return g_TkMenuNameEntryCursorTableNoCharIntl;
        }
        return g_TkMenuNameEntryCursorTableIntl;
    }
    if c.int(g_TkMenuNameEntryChrId) < 0 {
        return g_TkMenuNameEntryCursorTableNoCharIntl;
    }
    g_TkMenuNameEntryCursorTableIntl
}

pub fn menu_name_entry_load_layout(c: &mut Ctx) {
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMenuNameEntrySidePlate.into(),
            g_TkMenuNameEntrySeqRectFchplt.into(),
            g_TkMenuNameEntrySeqColFchplt.into(),
            g_TkMenuNameEntrySeqColFchplt.into(),
            0xDAi32.into(),
            0xDBi32.into(),
        ],
    );
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMenuNameEntryFramePlate.into(),
            g_TkMenuNameEntrySeqRectNmfwnd.into(),
            g_TkMenuNameEntrySeqColNmfwnd0.into(),
            g_TkMenuNameEntrySeqColNmfwnd1.into(),
            0i32.into(),
            0i32.into(),
        ],
    );
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMenuNameEntryKeyUsePlate.into(),
            g_TkMenuNameEntrySeqRectNmnplt.into(),
            g_TkMenuNameEntrySeqColNmnplt.into(),
            g_TkMenuNameEntrySeqColNmnplt.into(),
            0i32.into(),
            0i32.into(),
        ],
    );
    let v = call::<i32>(c, F_TkMn2SeqGetNum, &[g_TkMenuNameEntrySeqNumFchplt.into()]);
    c.set_int(g_TkMenuNameEntrySideNameStepY, v);
    let v = call::<i32>(c, F_TkMn2SeqGetNum, &[g_TkMenuNameEntrySeqNumName1.into()]);
    c.set_int(g_TkMenuNameEntryKeyColWidth, v);
    let v = call::<i32>(c, F_TkMn2SeqGetNum, &[g_TkMenuNameEntrySeqNumName2.into()]);
    c.set_int(g_TkMenuNameEntryKeyRowHeight, v);
    let v = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMenuNameEntrySeqColNmline.into()]);
    c.set_int(g_TkMenuNameEntryKeyUseColor, v);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosNface.into(), g_TkMenuNameEntryFacePos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosFchfont.into(), g_TkMenuNameEntrySideNamePos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosNmline.into(), g_TkMenuNameEntryKeyUsePosA.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosName.into(), g_TkMenuNameEntryKeyUsePosB.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosKanaa.into(), g_TkMenuNameEntryKeyBlockPos0.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosKanama.into(), g_TkMenuNameEntryKeyBlockPos1.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosKanaga.into(), g_TkMenuNameEntryKeyBlockPos2.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuNameEntrySeqPosAce.into(), g_TkMenuNameEntryAcePos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuNameEntrySeqRectNmline.into(), g_TkMenuNameEntryKeyUseCellRect.into()]);
}

pub fn menu_name_entry_commit(c: &mut Ctx) {
    with_stack(c, 4, |c, buf| {
        let chr = c.int(g_TkMenuNameEntryChrId);
        let mut p = if chr >= 0 {
            call::<u32>(c, F_MsGetSaveChrName, &[chr.into()])
        } else {
            call::<u32>(c, F_TkGetSaveEventAddress, &[]).wrapping_add(0xEC)
        };
        let mut i: i32 = 0;
        let mut ch = c.u8(chars(0)) as i32;
        while ch != 0 {
            if c.int(g_TkMenuNameEntryChrId) >= 0 && lang_zero(c) && config_zero(c) {
                c.set_int(buf, 0);
                call::<()>(c, F_Atel_NameToLang1, &[chars(i).into(), buf.into()]);
                i += 1;
                let b = c.u8(buf);
                c.set_u8(p, b);
                p = p.wrapping_add(1);
            } else {
                c.set_u8(p, ch as u8);
                p = p.wrapping_add(1);
                if ch >= 6 && ch <= 47 {
                    let b1 = c.u8(chars(i) + flag4::B1);
                    c.set_u8(p, b1);
                    p = p.wrapping_add(1);
                }
                i += 1;
            }
            ch = c.u8(chars(i)) as i32;
        }
        c.set_u8(p, 0);
    });
}

pub fn menu_name_entry_parse_name(c: &mut Ctx, s: u32) {
    let mut s = s;
    let mut i: i32 = 0;
    let mut ch = c.u8(s) as i32;
    s += 1;
    while ch != 0 {
        if ch >= 6 && ch <= 46 {
            c.set_u8(chars(i) + flag4::ON, ch as u8);
            let b1 = c.u8(s);
            s += 1;
            c.set_u8(chars(i) + flag4::B1, b1);
            c.set_u8(chars(i) + flag4::B2, 0);
        } else {
            c.set_u8(chars(i) + flag4::ON, ch as u8);
            c.set_u8(chars(i) + flag4::B1, 0);
        }
        ch = c.u8(s) as i32;
        s += 1;
        i += 1;
    }
    while i < 32 {
        c.set_u8(chars(i) + flag4::ON, 0);
        i += 1;
    }
}

pub fn menu_name_entry_load_default_name(c: &mut Ctx, i: i32) {
    if i >= 0 {
        if lang_zero(c) {
            let id = c.u16(at(g_TkMenuNameEntryCharInfoJp, i, u4id4::SIZE) + u4id4::ID);
            let msg = call::<u32>(c, F_TOMenuGetNameMes, &[id.into()]);
            menu_name_entry_parse_name(c, msg);
        } else {
            let id = c.u16(at(g_TkMenuNameEntryCharInfoIntl, i, u4id4::SIZE) + u4id4::ID);
            let msg = call::<u32>(c, F_TOMenuGetNameMes, &[id.into()]);
            menu_name_entry_parse_name(c, msg);
        }
    }
}

pub fn menu_name_entry_char_window_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_name_entry_char_window_ctrl_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_name_entry_draw_target_face(c: &mut Ctx, _window: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let bg = call::<i16>(c, F_TkMn2GetStatusBG, &[]);
    call::<i32>(c, F_TkMn2DrawStatusBG, &[bg.into(), 4i32.into()]);
    let chr = c.int(g_TkMenuNameEntryChrId);
    if chr >= 0 {
        if chr < 8 {
            call::<i32>(c, F_TkMn2TransFaceTex, &[0i32.into()]);
            let (fx, fy) = face_pos(c);
            let ratio = c.int(g_TkMenuFaceSlideRatio);
            let from = c.int(g_TkMenuFaceSlideFromPos);
            let to = c.int(g_TkMenuFaceSlideToPos);
            call::<()>(c, F_MenuPlayer_DrawFaceSlide, &[fx.into(), fy.into(), ratio.into(), from.into(), to.into()]);
        } else {
            call::<i32>(c, F_TkMn2TransFaceTex, &[1i32.into()]);
            let (fx, fy) = face_pos(c);
            let ratio = c.int(g_TkMenuFaceSlideRatio);
            let from = c.int(g_TkMenuFaceSlideFromPos);
            let to = c.int(g_TkMenuFaceSlideToPos);
            call::<()>(
                c,
                F_MenuNameEntry_DrawSummonFaceSlide,
                &[fx.into(), fy.into(), ratio.into(), from.into(), to.into()],
            );
        }
    }
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_name_entry_char_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_name_entry_open_char_window(c: &mut Ctx, a: i32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(t + task::ON_REGISTER, F_MenuNameEntry_CharWindowInitNop);
    c.set_word(t + task::UPDATE, F_MenuNameEntry_CharWindowCtrlNop);
    c.set_word(t + task::DRAW, F_MenuNameEntry_DrawTargetFace);
    c.set_word(t + task::CAN_CLOSE, F_MenuNameEntry_CharWindowCanClose);
    c.set_u8(t + task::LAYER, 3);
    c.set_int(t + task::RAW, a);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_int(g_TkMenuFaceSlideFromPos, a);
    c.set_int(g_TkMenuFaceSlideToPos, a);
    c.set_int(g_TkMenuFacePlayerPos, a);
    c.set_int(g_TkMenuFaceSlideRatio, 0);
    t
}

pub fn menu_name_entry_side_window_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_name_entry_side_window_ctrl_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_name_entry_draw_side_cursor(c: &mut Ctx, _a: u32, x: i32, y: i32) {
    if c.int(g_TkMenuNameEntryInSide) == 1 {
        let x = x.wrapping_add(c.i16(g_TkMenuNameEntrySidePlate + flag_rec::RECT_X) as i32);
        let y = y.wrapping_add(c.i16(g_TkMenuNameEntrySidePlate + flag_rec::RECT_Y) as i32);
        let px = c.i16(g_TkMenuNameEntrySideNamePos + pt16s::X) as i32;
        let py = c.i16(g_TkMenuNameEntrySideNamePos + pt16s::Y) as i32;
        let cur = c.int(g_TkMenuNameEntrySideCursor);
        let step = c.int(g_TkMenuNameEntrySideNameStepY);
        call::<()>(
            c,
            F_TkMn2DrawHandCursor,
            &[
                x.wrapping_add(px).into(),
                y.wrapping_add(py).wrapping_add(cur.wrapping_mul(step)).into(),
                0i32.into(),
            ],
        );
    }
}

pub fn menu_name_entry_draw_side_names(c: &mut Ctx, a: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let x = c.i16(g_TkMenuNameEntrySidePlate + flag_rec::RECT_X) as i32;
    let mut y = c.i16(g_TkMenuNameEntrySidePlate + flag_rec::RECT_Y) as i32;
    with_stack(c, flag_rec::SIZE, |c, bx| {
        copy_flag_rec(c, bx, g_TkMenuNameEntrySidePlate);
        let mut p = menu_name_entry_cursor_table(c);
        while c.u16(p + pt16::X) != 0 {
            c.set_u16(bx + flag_rec::RECT_X, x as u16);
            c.set_u16(bx + flag_rec::RECT_Y, y as u16);
            call::<()>(c, F_TkMn2DrawCommonPlateL, &[bx.into()]);
            let tx = x.wrapping_add(c.i16(g_TkMenuNameEntrySideNamePos + pt16s::X) as i32);
            let ty = y.wrapping_add(c.i16(g_TkMenuNameEntrySideNamePos + pt16s::Y) as i32);
            let msg_id = c.u16(p + pt16::X);
            let msg = call::<u32>(c, F_TOMenuGetNameMes, &[msg_id.into()]);
            let w = call::<u16>(c, F_TkMn2StringWidth, &[msg.into()]) as i32;
            call::<()>(c, F_TkMn2DrawMesL, &[tx.into(), ty.into(), msg.into(), 0i32.into()]);
            let sel = c.u16(p + pt16::Y) as i32;
            if sel == c.int(g_TkMenuNameEntryLastSide) {
                call::<()>(c, F_TkMn2DrawEntryBar, &[0i32.into(), tx.into(), ty.into(), w.into()]);
            }
            let step = c.int(g_TkMenuNameEntrySideNameStepY);
            y = y.wrapping_add(step);
            p = p.wrapping_add(pt16::SIZE);
        }
    });
    menu_name_entry_draw_side_cursor(c, a, 0, 0);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_name_entry_side_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_name_entry_side_selection_check(c: &mut Ctx, _window: u32, a1: i32, _action: i32) -> i32 {
    if a1 == 4 {
        return (c.u8(chars(0)) != 0) as i32;
    } else if a1 == 3 {
        if c.int(g_TkMenuNameEntryChrId) < 0 {
            return 1;
        }
        return (c.u8(chars(0)) != 0) as i32;
    }
    1
}

pub fn menu_name_entry_regist_window(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(t + task::ON_REGISTER, F_MenuNameEntry_SideWindowInitNop);
    c.set_word(t + task::UPDATE, F_MenuNameEntry_SideWindowCtrlNop);
    c.set_word(t + task::DRAW, F_MenuNameEntry_DrawSideNames);
    c.set_word(t + task::CAN_CLOSE, F_MenuNameEntry_SideWindowCanClose);
    c.set_word(t + task::CONTROL_CHECK, F_MenuNameEntry_SideSelectionCheck);
    c.set_u8(t + task::LAYER, 3);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_name_entry_window_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_name_entry_key_row_count(c: &mut Ctx) -> i32 {
    let mut p = key_list(c);
    let mut n: i32 = 0;
    while c.u16(p) != 0 {
        n += 1;
        p = p.wrapping_add(2);
    }
    n / 3
}

pub fn menu_name_entry_cursor_count(c: &mut Ctx) -> i32 {
    let mut p = menu_name_entry_cursor_table(c);
    let mut n: i32 = 0;
    while c.u16(p + pt16::X) != 0 {
        n += 1;
        p = p.wrapping_add(pt16::SIZE);
    }
    n
}

pub fn menu_name_entry_set_cell(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_TkMenuNameEntryKeyCell, a.wrapping_add(b.wrapping_mul(15)));
}

pub fn menu_name_entry_type_key(c: &mut Ctx) {
    let info = menu_name_entry_get_char_info(c);
    let tbl = key_list(c);
    let cell = c.int(g_TkMenuNameEntryKeyCell);
    let mut col = cell % 5;
    let id = c.u16(at(tbl, cell / 5, 2));
    let mut s = call::<u32>(c, F_TOMenuGetNameMes, &[id.into()]);
    while col > 0 {
        let ch = c.u8(s) as i32;
        s = s.wrapping_add(1);
        if (ch.wrapping_sub(6) as u8) < 0x2A {
            s = s.wrapping_add(1);
        }
        col -= 1;
    }
    let mut len: i32 = 0;
    loop {
        if c.u8(chars(len)) == 0 {
            break;
        }
        len += 1;
    }
    let max = c.u16(info + u4id4::LEN) as i32;
    if len >= max {
        len = max - 1;
    }
    let ch = c.u8(s) as i32;
    s = s.wrapping_add(1);
    c.set_u8(chars(len) + flag4::ON, ch as u8);
    if ch >= 6 && ch <= 0x2F {
        let b1 = c.u8(s);
        c.set_u8(chars(len) + flag4::B1, b1);
        c.set_u8(chars(len) + flag4::B2, 0);
    } else {
        c.set_u8(chars(len) + flag4::B1, 0);
    }
    c.set_u8(chars(len + 1) + flag4::ON, 0);
}

pub fn menu_name_entry_delete_key(c: &mut Ctx) {
    let mut i: i32 = 0;
    loop {
        if c.u8(chars(i)) == 0 {
            break;
        }
        i += 1;
    }
    if i != 0 {
        i -= 1;
        c.set_u8(chars(i) + flag4::ON, 0);
    }
}

/// Pad input while the cursor is in the side column (pages, default name, delete, confirm).
/// Returns 1 if the name was confirmed or the cursor moved.
fn menu_name_entry_ctrl_side_column(c: &mut Ctx, state: u32, rep: u32, trg: u32, menu_cnt: i32) -> i32 {
    if (trg & 0x20) != 0 {
        let tbl = menu_name_entry_cursor_table(c);
        let side = c.int(g_TkMenuNameEntrySideCursor);
        let id = c.u16(at(tbl, side, pt16::SIZE) + pt16::Y);

        match id {
            0 | 1 | 2 => {
                let v = c.int(g_TkMenuNameEntryKeyCell) / 15;
                menu_name_entry_set_cell(c, 0, v);
                c.set_int(g_TkMenuNameEntryInSide, 0);
                play_se(c, 0x8000_0001);
                c.set_int(g_TkMenuNameEntryPage, id as i32);
                c.set_int(g_TkMenuNameEntryLastSide, id as i32);
            }
            3 => {
                c.set_int(g_TkMenuNameEntryLastSide, id as i32);
                if c.int(g_TkMenuNameEntryChrId) < 0 {
                    play_se(c, 0x8000_0001);
                    c.set_int(state, 5);
                } else if c.u8(chars(0)) != 0 {
                    play_se(c, 0x8000_0001);
                    c.set_int(state, 7);
                    return 1;
                } else {
                    play_se(c, 0x8000_0003);
                }
            }
            5 => {
                c.set_int(g_TkMenuNameEntryLastSide, id as i32);
                play_se(c, 0x8000_0001);
                let chr = c.int(g_TkMenuNameEntryChrId);
                menu_name_entry_load_default_name(c, chr);
            }
            4 => {
                c.set_int(g_TkMenuNameEntryLastSide, id as i32);
                if c.u8(chars(0)) != 0 {
                    play_se(c, 0x8000_0004);
                    menu_name_entry_delete_key(c);
                } else {
                    play_se(c, 0x8000_0003);
                }
            }
            _ => {}
        }
    }
    if (rep & 0x1000) != 0 {
        let mut side = c.int(g_TkMenuNameEntrySideCursor) - 1;
        if side < 0 {
            side = menu_cnt - 1;
        }
        c.set_int(g_TkMenuNameEntrySideCursor, side);
        play_se(c, 0x8000_0001);
        return 1;
    } else if (rep & 0x4000) != 0 {
        let mut side = c.int(g_TkMenuNameEntrySideCursor) + 1;
        if side >= menu_cnt {
            side = 0;
        }
        c.set_int(g_TkMenuNameEntrySideCursor, side);
        play_se(c, 0x8000_0001);
        return 1;
    } else if (rep & 0x2000) != 0 {
        let page = c.int(g_TkMenuNameEntryPage);
        c.set_int(g_TkMenuNameEntrySideCursor, page);
        c.set_int(g_TkMenuNameEntryLastSide, page);
        if c.int(g_TkMenuNameEntrySideFlag) == 0 {
            let v = c.int(g_TkMenuNameEntryKeyCell) / 15;
            menu_name_entry_set_cell(c, 0, v);
        }
        c.set_int(g_TkMenuNameEntryInSide, 0);
        play_se(c, 0x8000_0001);
        return 1;
    } else if (rep & 0x8000) != 0 {
        let page = c.int(g_TkMenuNameEntryPage);
        c.set_int(g_TkMenuNameEntrySideCursor, page);
        c.set_int(g_TkMenuNameEntryLastSide, page);
        if c.int(g_TkMenuNameEntrySideFlag) == 0 {
            let v = c.int(g_TkMenuNameEntryKeyCell) / 15;
            menu_name_entry_set_cell(c, 14, v);
        }
        c.set_int(g_TkMenuNameEntryInSide, 0);
        play_se(c, 0x8000_0001);
        return 1;
    }
    0
}

/// The `case 4` part of the window control: the name is being edited.
/// Returns the row count, which the caller uses afterwards.
fn menu_name_entry_ctrl_edit(c: &mut Ctx, state: u32, rep: u32, trg: u32, menu_cnt: i32, rows: i32) -> i32 {
    if lang_zero(c) && config_zero(c) && c.int(g_TkMenuNameEntryChrId) < 0 {
        if (trg & 4) != 0 || (trg & 1) != 0 {
            play_se(c, 0x8000_0004);
            let mut page = c.int(g_TkMenuNameEntryPage) - 1;
            if page < 0 {
                page = 2;
            }
            c.set_int(g_TkMenuNameEntryPage, page);
            c.set_int(g_TkMenuNameEntrySideCursor, page);
            c.set_int(g_TkMenuNameEntryLastSide, page);
            return menu_name_entry_key_row_count(c);
        } else if (trg & 0xA) != 0 {
            play_se(c, 0x8000_0004);
            let mut page = c.int(g_TkMenuNameEntryPage) + 1;
            if page >= 3 {
                page = 0;
            }
            c.set_int(g_TkMenuNameEntryPage, page);
            c.set_int(g_TkMenuNameEntrySideCursor, page);
            c.set_int(g_TkMenuNameEntryLastSide, page);
            return menu_name_entry_key_row_count(c);
        }
    }
    if (trg & 0x800) != 0 {
        menu_name_entry_cursor_table(c);
        play_se(c, 0x8000_0001);
        if c.int(g_TkMenuNameEntryInSide) != 1 {
            c.set_int(g_TkMenuNameEntryInSide, 1);
            c.set_int(g_TkMenuNameEntrySideFlag, 1);
            let cur = if lang_zero(c) {
                if config_zero(c) {
                    if c.int(g_TkMenuNameEntryChrId) < 0 {
                        3
                    } else {
                        1
                    }
                } else {
                    1
                }
            } else {
                1
            };
            c.set_int(g_TkMenuNameEntrySideCursor, cur);
        } else {
            c.set_int(g_TkMenuNameEntryInSide, 0);
            c.set_int(g_TkMenuNameEntrySideFlag, 1);
        }
        return rows;
    }
    if (trg & 0x100) != 0 {
        menu_name_entry_cursor_table(c);
        play_se(c, 0x8000_0001);
        if c.int(g_TkMenuNameEntryInSide) != 1 {
            c.set_int(g_TkMenuNameEntryInSide, 1);
            c.set_int(g_TkMenuNameEntrySideFlag, 1);
        } else {
            c.set_int(g_TkMenuNameEntryInSide, 0);
            c.set_int(g_TkMenuNameEntrySideFlag, 1);
        }
        return rows;
    }
    if c.int(g_TkMenuNameEntryInSide) != 0 {
        menu_name_entry_ctrl_side_column(c, state, rep, trg, menu_cnt);
    } else {
        let cell = c.int(g_TkMenuNameEntryKeyCell);
        let mut col = cell % 15;
        let row = cell / 15;

        if (trg & 0x20) != 0 {
            play_se(c, 0x8000_0001);
            menu_name_entry_type_key(c);
        } else if (trg & 0x40) != 0 {
            if c.u8(chars(0)) != 0 {
                play_se(c, 0x8000_0004);
                menu_name_entry_delete_key(c);
            } else {
                play_se(c, 0x8000_0003);
            }
        } else if (rep & 0x1000) != 0 {
            let mut r = row - 1;
            if r < 0 {
                r = rows - 1;
            }
            play_se(c, 0x8000_0001);
            menu_name_entry_set_cell(c, col, r);
        } else if (rep & 0x4000) != 0 {
            let mut r = row + 1;
            if r >= rows {
                r = 0;
            }
            play_se(c, 0x8000_0001);
            menu_name_entry_set_cell(c, col, r);
        } else if (rep & 0x8000) != 0 {
            if col == 0 {
                c.set_int(g_TkMenuNameEntrySideFlag, 0);
                c.set_int(g_TkMenuNameEntryInSide, 1);
            } else {
                col -= 1;
            }
            play_se(c, 0x8000_0001);
            menu_name_entry_set_cell(c, col, row);
        } else if (rep & 0x2000) != 0 {
            if col < 14 {
                col += 1;
            } else {
                c.set_int(g_TkMenuNameEntrySideFlag, 0);
                c.set_int(g_TkMenuNameEntryInSide, 1);
            }
            play_se(c, 0x8000_0001);
            menu_name_entry_set_cell(c, col, row);
        }
    }
    rows
}

/// End of the window control, when the menu closes (states 9 and 10 of the C switch).
fn menu_name_entry_ctrl_close(c: &mut Ctx, t: u32, state: u32) {
    if (call::<i32>(c, F_TkMenuMainGetMenuActiveMask, &[]) & 8) != 0
        || call::<i32>(c, F_TkMn2GetMainFrameRatio, &[]) >= 0x80
    {
        let bg = c.word(t + task::STATUS_BACKGROUND);
        if bg != 0 {
            c.set_u8(bg + task::CLOSE_REQUESTED, 1);
        }
        let panel = c.word(t + task::STATUS_PANEL);
        c.set_u8(panel + task::CLOSE_REQUESTED, 1);
        c.set_u16(t + task::ITEM_COUNT, 1);
        c.set_int(state, 11);
    }
}

fn clamp_key_cell(c: &mut Ctx, rows: i32) {
    while c.int(g_TkMenuNameEntryKeyCell) >= rows.wrapping_mul(15) {
        let v = c.int(g_TkMenuNameEntryKeyCell).wrapping_sub(15);
        c.set_int(g_TkMenuNameEntryKeyCell, v);
    }
}

pub fn menu_name_entry_window_ctrl(c: &mut Ctx, t: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]) as u32;
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as u32;
    call::<i32>(c, F_TkMn2CalcStatusBGRatio, &[]);
    let mut rows = menu_name_entry_key_row_count(c);
    let menu_cnt = menu_name_entry_cursor_count(c);
    clamp_key_cell(c, rows);

    let state = t + task::STATE;
    let st = c.int(state);
    match st {
        0 => {
            let h = c.word(g_TkMenuNameEntryHelp);
            call::<()>(c, F_TkMenuSetHelpMessage, &[h.into()]);
            c.set_int(state, 1);
            let h = c.word(g_TkMenuNameEntryHelp);
            call::<()>(c, F_TkMenuSetHelpMessage, &[h.into()]);
            if call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]) != 0 {
                c.set_int(state, 2);
            }
        }
        1 => {
            let h = c.word(g_TkMenuNameEntryHelp);
            call::<()>(c, F_TkMenuSetHelpMessage, &[h.into()]);
            if call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]) != 0 {
                c.set_int(state, 2);
            }
        }
        2 => {
            call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[(-0x10i32).into()]);
            c.set_int(state, 4);
            rows = menu_name_entry_ctrl_edit(c, state, rep, trg, menu_cnt, rows);
        }
        3 => {
            c.set_int(state, 4);
            rows = menu_name_entry_ctrl_edit(c, state, rep, trg, menu_cnt, rows);
        }
        4 => {
            rows = menu_name_entry_ctrl_edit(c, state, rep, trg, menu_cnt, rows);
        }
        5 => {
            menu_name_entry_commit(c);
            c.set_int(state, 6);
        }
        6 => {
            c.set_int(state, 9);
        }
        7 => {
            let m0 = call::<u32>(c, F_TOMenuGetNameMes, &[0x2008i32.into()]);
            let m1 = call::<u32>(c, F_TOMenuGetNameMes, &[0x2009i32.into()]);
            let m2 = call::<u32>(c, F_TOMenuGetNameMes, &[0x200Ai32.into()]);
            call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[m0.into(), m1.into(), m2.into()]);
            let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
            c.set_u8(yn + task::LAYER, 5);
            c.set_int(state, 8);
        }
        8 => {
            let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
            if yn != 0 {
                if c.i8(yn + task::SELECTION_STEP) < 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(state, 3);
                } else if c.i8(yn + task::SELECTION_STEP) != 0 {
                    let sel = c.i16(yn + task::SELECTION) as i32;
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    match sel {
                        0 => c.set_int(state, 5),
                        1 => c.set_int(state, 3),
                        _ => {}
                    }
                }
            }
        }
        9 => {
            if (call::<i32>(c, F_TkMenuMainGetMenuActiveMask, &[]) & 8) == 0 {
                call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[0x10i32.into()]);
            }
            c.set_int(state, 10);
            menu_name_entry_ctrl_close(c, t, state);
        }
        10 => {
            menu_name_entry_ctrl_close(c, t, state);
        }
        _ => {}
    }
    clamp_key_cell(c, rows);
}

pub fn menu_name_entry_draw_key_cursor(c: &mut Ctx, _unused: u32, a1: i32, a2: i32) {
    let idx = c.int(g_TkMenuNameEntryKeyCell);
    let col = idx % 15;
    let mut x = a1.wrapping_add((col % 5).wrapping_mul(c.int(g_TkMenuNameEntryKeyColWidth)));
    let mut y = a2.wrapping_add((idx / 15).wrapping_mul(c.int(g_TkMenuNameEntryKeyRowHeight)));
    if let Some(bp) = block_pos(col / 5) {
        x = x.wrapping_add(c.i16(bp + pt16s::X) as i32);
        y = y.wrapping_add(c.i16(bp + pt16s::Y) as i32);
    }
    let flag = (c.int(g_TkMenuNameEntryInSide) != 0) as i32;
    if flag == 0 {
        call::<()>(c, F_TkMn2DrawHandCursor, &[x.into(), y.into(), flag.into()]);
    }
}

pub fn menu_name_entry_draw_keys(c: &mut Ctx, _unused: u32) {
    let mut tbl = key_list(c);
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    with_stack(c, 4, |c, ch| {
        let mut idx: i32 = 0;
        loop {
            if let Some(bp) = block_pos(idx % 3) {
                x = c.i16(bp + pt16s::X) as i32;
                y = c.i16(bp + pt16s::Y) as i32;
            }
            y = y.wrapping_add(c.int(g_TkMenuNameEntryKeyRowHeight).wrapping_mul(idx / 3));
            let id = c.u16(tbl);
            tbl = tbl.wrapping_add(2);
            if id == 0 {
                break;
            }
            let mut s = call::<u32>(c, F_TOMenuGetNameMes, &[id.into()]);
            let mut sx = x;
            loop {
                let v = c.u8(s) as i32;
                s = s.wrapping_add(1);
                if v == 0 {
                    break;
                }
                if v >= 6 && v <= 0x2F {
                    c.set_u8(ch, v as u8);
                    let b = c.u8(s);
                    s = s.wrapping_add(1);
                    c.set_u8(ch + 1, b);
                    c.set_u8(ch + 2, 0);
                } else {
                    c.set_u8(ch, v as u8);
                    c.set_u8(ch + 1, 0);
                }
                call::<()>(c, F_TkMn2DrawMesL, &[sx.into(), y.into(), ch.into(), 0i32.into()]);
                sx = sx.wrapping_add(c.int(g_TkMenuNameEntryKeyColWidth));
            }
            idx += 1;
        }
    });
}

pub fn menu_name_entry_draw(c: &mut Ctx, a: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    with_stack(c, flag_rec::SIZE, |c, bx| {
        copy_flag_rec(c, bx, g_TkMenuNameEntryFramePlate);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[bx.into()]);
    });
    call::<()>(c, F_MenuNameEntry_DrawTypedName, &[a.into()]);
    menu_name_entry_draw_keys(c, a);
    menu_name_entry_draw_key_cursor(c, a, 0, 0);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_name_entry_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn tk_menu_open_name_entry_window(c: &mut Ctx, a0: i32, a1: i32) -> u32 {
    let mut a0 = a0;
    let mut a1 = a1;
    if (a1 as u32) >= 0x12 {
        a1 = -1;
        a0 = 1;
    }
    c.set_word(g_TkMenuNameEntryHelp, 0);
    let help = if a1 < 0 {
        call::<u32>(c, F_TOMenuGetNameMes, &[0x200Ci32.into()])
    } else if (call::<i32>(c, F_TkMn2GetMenuMode, &[]) & 0x80000) != 0 && a1 >= 8 {
        call::<u32>(c, F_TOMenuGetNameMes, &[0x204Ei32.into()])
    } else {
        call::<u32>(c, F_TOMenuGetNameMes, &[0x200Bi32.into()])
    };
    c.set_word(g_TkMenuNameEntryHelp, help);
    call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    call::<i32>(c, F_TMn2SetStatusBGDiff, &[0x155i32.into()]);
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_int(t + task::STATUS_MODE, a0);
    c.set_int(t + task::STATUS_COLOR, a1);
    c.set_word(t + task::ON_REGISTER, F_MenuNameEntry_WindowInitNop);
    c.set_word(t + task::UPDATE, F_MenuNameEntry_WindowCtrl);
    c.set_word(t + task::DRAW, F_MenuNameEntry_Draw);
    c.set_word(t + task::CAN_CLOSE, F_MenuNameEntry_WindowCanClose);
    c.set_u8(t + task::LAYER, 4);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_int(g_TkMenuNameEntryChrId, a1);
    if lang_zero(c) && config_zero(c) && c.int(g_TkMenuNameEntryChrId) >= 0 {
        c.set_int(g_TkMenuNameEntryPage, 2);
    } else {
        c.set_int(g_TkMenuNameEntryPage, 0);
    }
    let page = c.int(g_TkMenuNameEntryPage);
    c.set_int(g_TkMenuNameEntryLastSide, page);
    c.set_int(g_TkMenuNameEntryKeyCell, 0);
    if a0 == 0 {
        let bg = menu_name_entry_open_char_window(c, a1);
        c.set_word(t + task::STATUS_BACKGROUND, bg);
        c.set_int(g_TkMenuNameEntryInSide, 1);
        let cur = if lang_zero(c) {
            if config_zero(c) {
                if c.int(g_TkMenuNameEntryChrId) < 0 {
                    0
                } else {
                    1
                }
            } else {
                1
            }
        } else {
            1
        };
        c.set_int(g_TkMenuNameEntrySideCursor, cur);
    } else {
        c.set_word(t + task::STATUS_BACKGROUND, 0);
        c.set_int(g_TkMenuNameEntryInSide, 0);
        c.set_int(g_TkMenuNameEntrySideCursor, 0);
    }
    menu_name_entry_load_layout(c);
    call::<()>(c, F_TkMn2GetStatusPos, &[]);
    let panel = menu_name_entry_regist_window(c);
    c.set_word(t + task::STATUS_PANEL, panel);
    if a1 >= 0 {
        let name = call::<u32>(c, F_TOGetSaveChrName, &[a1.into()]);
        menu_name_entry_parse_name(c, name);
    } else {
        call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        menu_name_entry_parse_name(c, g_TkMenuNameEntryEmptyName);
    }
    c.set_word(g_TkMenuNameEntryWindow, t);
    t
}

pub fn menu_name_entry_sleep_when_done(c: &mut Ctx) {
    let w = c.word(g_TkMenuNameEntryWindow);
    if c.u16(w + task::ITEM_COUNT) != 0 {
        call::<()>(c, F_TkMenuMainSleepMenu, &[0xEi32.into()]);
        call::<()>(c, F_TOClearAllEntries, &[]);
    }
}

game! {
    F_MenuNameEntry_GetCharInfo => menu_name_entry_get_char_info() -> u32;
    F_MenuNameEntry_CursorTable => menu_name_entry_cursor_table() -> u32;
    F_MenuNameEntry_LoadLayout => menu_name_entry_load_layout();
    F_MenuNameEntry_Commit => menu_name_entry_commit();
    F_MenuNameEntry_ParseName => menu_name_entry_parse_name(u32);
    F_MenuNameEntry_LoadDefaultName => menu_name_entry_load_default_name(i32);
    F_MenuNameEntry_CharWindowInitNop => menu_name_entry_char_window_init_nop(u32);
    F_MenuNameEntry_CharWindowCtrlNop => menu_name_entry_char_window_ctrl_nop(u32);
    F_MenuNameEntry_DrawTargetFace => menu_name_entry_draw_target_face(u32);
    F_MenuNameEntry_CharWindowCanClose => menu_name_entry_char_window_can_close(u32) -> i32;
    F_MenuNameEntry_OpenCharWindow => menu_name_entry_open_char_window(i32) -> u32;
    F_MenuNameEntry_SideWindowInitNop => menu_name_entry_side_window_init_nop(u32);
    F_MenuNameEntry_SideWindowCtrlNop => menu_name_entry_side_window_ctrl_nop(u32);
    F_MenuNameEntry_DrawSideCursor => menu_name_entry_draw_side_cursor(u32, i32, i32);
    F_MenuNameEntry_DrawSideNames => menu_name_entry_draw_side_names(u32);
    F_MenuNameEntry_SideWindowCanClose => menu_name_entry_side_window_can_close(u32) -> i32;
    F_MenuNameEntry_SideSelectionCheck => menu_name_entry_side_selection_check(u32, i32, i32) -> i32;
    F_MenuNameEntry_RegistWindow => menu_name_entry_regist_window() -> u32;
    F_MenuNameEntry_WindowInitNop => menu_name_entry_window_init_nop(u32);
    F_MenuNameEntry_KeyRowCount => menu_name_entry_key_row_count() -> i32;
    F_MenuNameEntry_CursorCount => menu_name_entry_cursor_count() -> i32;
    F_MenuNameEntry_SetCell => menu_name_entry_set_cell(i32, i32);
    F_MenuNameEntry_TypeKey => menu_name_entry_type_key();
    F_MenuNameEntry_DeleteKey => menu_name_entry_delete_key();
    F_MenuNameEntry_WindowCtrl => menu_name_entry_window_ctrl(u32);
    F_MenuNameEntry_DrawKeyCursor => menu_name_entry_draw_key_cursor(u32, i32, i32);
    F_MenuNameEntry_DrawKeys => menu_name_entry_draw_keys(u32);
    F_MenuNameEntry_Draw => menu_name_entry_draw(u32);
    F_MenuNameEntry_WindowCanClose => menu_name_entry_window_can_close(u32) -> i32;
    F_TkMenuOpenNameEntryWindow => tk_menu_open_name_entry_window(i32, i32) -> u32;
    F_MenuNameEntry_SleepWhenDone => menu_name_entry_sleep_when_done();
}
