//! Summon menu: status window, Aeon growth windows, summon command list and the summon screen layout.
use crate::prelude::*;

const SYS_TBL: u32 = 0x01D5_7300;

mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CONTROL_STEP: u32 = 0x1c;
    pub const CONTROL_CHECK: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const FIRST_ROW: u32 = 0x32;
    pub const TARGET_ROW: u32 = 0x34;
    pub const GROUP: u32 = 0x36;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const EXTENT: u32 = 0x3a;
    pub const LAYER: u32 = 0x3e;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const TRANSITION: u32 = 0x46;
    pub const SELECTION: u32 = 0x48;
    pub const OPEN_RATIO: u32 = 0x52;
    pub const OPEN_STEP: u32 = 0x54;
}

mod flag_rec {
    pub const RECT0: u32 = 0x0;
    pub const RECT1: u32 = 0x2;
    pub const RECT2: u32 = 0x4;
    pub const RECT3: u32 = 0x6;
    pub const X08: u32 = 0x8;
    pub const X0C: u32 = 0xc;
    pub const SIZE: u32 = 0x18;
}

mod aeon {
    pub const HELP_ID: u32 = 0x4;
    pub const NAME_ID: u32 = 0x8;
    pub const CURRENT_OFFSET: u32 = 0xc;
    pub const BASE_OFFSET: u32 = 0xe;
    pub const WIDTH: u32 = 0x10;
    pub const LIMIT: u32 = 0x14;
    pub const MATERIAL_COST: u32 = 0x18;
    pub const SIZE: u32 = 0x1c;
}

mod battle_upgrade {
    pub const MATERIAL_ID: u32 = 0x4;
    pub const AMOUNT: u32 = 0x6;
    pub const SIZE: u32 = 0x8;
}

mod list_row {
    pub const ID: u32 = 0x0;
    pub const B2: u32 = 0x2;
    pub const B3: u32 = 0x3;
    pub const SIZE: u32 = 0x4;
}

mod party {
    pub const RECOVERY_BATTLES: u32 = 0x3d;
}

// ---- helpers ----

fn play_se(c: &mut Ctx, handle: u32) {
    call::<()>(c, F_SndSepPlaySimple, &[handle.into()]);
}

fn seq_start(c: &mut Ctx, scene: u32) {
    call::<()>(c, F_TkMn2SeqStartScene, &[scene.into()]);
}

fn seq_stop(c: &mut Ctx, scene: u32) {
    call::<()>(c, F_TkMn2SeqStopScene, &[scene.into()]);
}

fn seq_get_pos(c: &mut Ctx, name: u32, out: u32) {
    call::<()>(c, F_TkMn2SeqGetPos, &[name.into(), out.into()]);
}

fn seq_get_rect(c: &mut Ctx, name: u32, out: u32) {
    call::<()>(c, F_TkMn2SeqGetRect, &[name.into(), out.into()]);
}

fn current_summon(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkMenuGetCurrentSummon, &[])
}

fn current_summon_pos(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkMenuGetCurrentSummonPos, &[])
}

fn summon_mes(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_TkMenuSummonMes, &[id.into()])
}

fn summon_help(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_TkMenuSummonHelp, &[id.into()])
}

fn status_mes(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_TkMenuStatusMes, &[id.into()])
}

/// The face slide values set when a summon window opens.
fn reset_face_slide(c: &mut Ctx) {
    c.set_int(g_TkMenuFaceSlideRatio, 0);
    let from = current_summon_pos(c);
    c.set_int(g_TkMenuFaceSlideFromPos, from);
    let to = current_summon_pos(c);
    c.set_int(g_TkMenuFaceSlideToPos, to);
    let player = current_summon_pos(c);
    c.set_int(g_TkMenuFacePlayerPos, player);
}

/// TkMenuInitWindow: the setup shared by the list windows (static inline in the headers).
fn menu_init_window(c: &mut Ctx, t: u32, update: u32, draw: u32, can_close: u32, layer: i32) {
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::UPDATE, update);
    c.set_word(t + task::DRAW, draw);
    c.set_word(t + task::CAN_CLOSE, can_close);
    c.set_u8(t + task::LAYER, layer as u8);
}

/// TkMenuSetWindowGroup (static in this file).
fn menu_set_window_group(c: &mut Ctx, t: u32, group: i32, extent: i32) {
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u8(t + task::GROUP, group as u8);
    c.set_u16(t + task::EXTENT, extent as u16);
}

fn open_status_page(c: &mut Ctx, idx: i32, a2: i32) {
    call::<u32>(c, F_TkMenuOpenStatusPageWindow, &[1i32.into(), idx.into(), a2.into(), 0i32.into()]);
}

fn close_status_page(c: &mut Ctx, idx: i32) {
    call::<()>(c, F_TkMenuCloseStatusPageWindow, &[idx.into()]);
}

/// Address of the AeonStat `idx` in g_TkMenuSummonGrowStats.
fn stat_at(idx: i32) -> u32 {
    g_TkMenuSummonGrowStats.wrapping_add((idx as u32).wrapping_mul(aeon::SIZE))
}

/// Address of the MenuListRow `idx` in SYS_TBL.
fn list_row_at(idx: i32) -> u32 {
    SYS_TBL.wrapping_add((idx as u32).wrapping_mul(list_row::SIZE))
}

/// Address of the BattleUpgrade `idx` of TkMn2GetSummonGrow().
fn grow_at(c: &mut Ctx, idx: u32) -> u32 {
    let base = call::<u32>(c, F_TkMn2GetSummonGrow, &[]);
    base.wrapping_add(idx.wrapping_mul(battle_upgrade::SIZE))
}

fn math_clamp1_to_99(_c: &mut Ctx, x: i32) -> i32 {
    let mut x = x;
    if x < 1 {
        x = 1;
    }
    if x > 99 {
        x = 99;
    }
    x
}

// ---- layout ----

pub fn tk_menu_summon_load_layout(c: &mut Ctx) {
    call::<()>(c, F_TkMn2GetCommonPlate, &[g_TkMn2SummonBattleCountPlate.into(), g_TkMenuSummonSeqRectSnoplt.into(), g_TkMenuSummonSeqColSnoplt0.into(), g_TkMenuSummonSeqColSnoplt1.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TkMn2GetCommonPlate, &[g_TkMn2SummonItemPlate.into(), g_TkMenuSummonSeqRectShohiplt.into(), g_TkMenuSummonSeqColShohiplt0.into(), g_TkMenuSummonSeqColShohiplt1.into(), 0i32.into(), 0i32.into()]);
    seq_get_pos(c, g_TkMenuSummonSeqPosShiplt, g_TkMn2SummonReqCellOfs);
    seq_get_pos(c, g_TkMenuSummonSeqPosShshape, g_TkMn2SummonReqIconOfs);
    seq_get_pos(c, g_TkMenuSummonSeqPosLshohi, g_TkMn2SummonReqValueOfs);
    seq_get_pos(c, g_TkMenuSummonSeqPosRshohi, g_TkMn2SummonReqRemainValueOfs);
    seq_get_rect(c, g_TkMenuSummonSeqRectShabscroll, g_TkMenuSummonScrollBarRect);
    seq_get_rect(c, g_TkMenuSummonSeqRectShmojiplt1, g_TkMenuSummonWindowFrameRectA);
    seq_get_rect(c, g_TkMenuSummonSeqRectShmojiplt2, g_TkMenuSummonWindowFrameRectB);
    seq_get_pos(c, g_TkMenuSummonSeqPosShs, g_TkMenuSummonGrowValuePos);
    seq_get_pos(c, g_TkMenuSummonSeqPosSnoplt, g_TkMn2SummonCountPlatePos);
    seq_get_pos(c, g_TkMenuSummonSeqPosSnomoji, g_TkMn2SummonCountPosA);
    seq_get_pos(c, g_TkMenuSummonSeqPosSno2moji, g_TkMn2SummonCountPosB);
    seq_get_pos(c, g_TkMenuSummonSeqPos5nameplt, g_TkMenuSummonListPos);
    seq_get_pos(c, g_TkMenuSummonSeqPosNamestr, g_TkMenuSummonListCursorPos);
    seq_get_pos(c, g_TkMenuSummonSeqPosShabplt, g_TkMenuSummonGrowRowsPos);
    let n = call::<i32>(c, F_TkMn2SeqGetNum, &[g_TkMenuSummonSeqNum5nameplt.into()]);
    c.set_int(g_TkMenuSummonListRowOffsetY, n);
}

// ---- status window ----

pub fn menu_summon_status_window_ctrl(c: &mut Ctx, o: u32) {
    let state = o + task::STATE;
    let pad = call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    call::<()>(c, F_Menu_CursorEase, &[1i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into()]);
    call::<i32>(c, F_TkMn2CalcStatusBGRatio, &[]);
    let n = current_summon(c);
    match c.int(state) {
        0 => {
            c.set_int(state, 1);
            c.set_int(state, 2);
            c.set_int(state, 4);
        }
        1 => {
            c.set_int(state, 2);
            c.set_int(state, 4);
        }
        2 => c.set_int(state, 4),
        3 => {
            call::<i32>(c, F_TMn2SetStatusBGDiff, &[(-0x155i32).into()]);
            seq_stop(c, g_TkMenuSummonSeqScene24);
            c.set_int(state, 4);
        }
        4 => {
            if !(0xE..=0x11).contains(&n) && (trg & 0x20) != 0 {
                play_se(c, 0x8000_0001);
                c.set_int(state, 7);
                return;
            }
            if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                c.set_int(state, 0xF);
            }
            if call::<i32>(c, F_TkMenuGetSummonListMax, &[]) >= 2 && call::<i32>(c, F_TkMenuGetPlayerSwitchEnabled, &[]) != 0 {
                if (rep & 4) != 0 && pad == 4 {
                    play_se(c, 0x8000_0004);
                    call::<()>(c, F_TkMenuSetPrevSummon, &[]);
                    let cur = current_summon(c);
                    call::<()>(c, F_TkMenuFlushSummonCommand, &[cur.into()]);
                    return;
                } else if (rep & 8) != 0 && pad == 8 {
                    play_se(c, 0x8000_0004);
                    call::<()>(c, F_TkMenuSetNextSummon, &[]);
                    let cur = current_summon(c);
                    call::<()>(c, F_TkMenuFlushSummonCommand, &[cur.into()]);
                    return;
                }
            }
        }
        5 => c.set_int(state, 6),
        6 | 16 => {}
        7 => {
            call::<i32>(c, F_TMn2SetStatusBGDiff, &[0x155i32.into()]);
            seq_start(c, g_TkMenuSummonSeqScene24);
            open_status_page(c, 1, 0x42);
            c.set_int(state, 8);
        }
        8 => {
            if (trg & 0x20) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 1);
                c.set_int(state, 9);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 1);
                c.set_int(state, 3);
            }
        }
        9 => {
            open_status_page(c, 2, 0x43);
            c.set_int(state, 10);
        }
        10 => {
            if (trg & 0x20) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 2);
                c.set_int(state, 11);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 2);
                c.set_int(state, 3);
            }
        }
        11 => {
            open_status_page(c, 3, 0x47);
            c.set_int(state, 12);
        }
        12 => {
            if (trg & 0x20) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 3);
                c.set_int(state, 13);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 3);
                c.set_int(state, 3);
            }
        }
        13 => {
            open_status_page(c, 4, 0x46);
            c.set_int(state, 14);
        }
        14 => {
            let se = if (trg & 0x20) != 0 {
                Some(0x8000_0001u32)
            } else if (trg & 0x40) != 0 {
                Some(0x8000_0004u32)
            } else {
                None
            };
            if let Some(se) = se {
                play_se(c, se);
                close_status_page(c, 4);
                c.set_int(state, 3);
            }
        }
        15 => {
            c.set_u8(o + task::SELECTION_STEP, 0xFF);
            c.set_int(state, 16);
        }
        _ => {}
    }
}

pub fn menu_summon_status_window_draw(c: &mut Ctx) {
    let k = current_summon(c);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    call::<i32>(c, F_MenuStatus_DrawPage, &[0i32.into(), 0i32.into(), k.into(), 1i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into(), 0x1000i32.into()]);
    call::<()>(c, F_TkMn2MainStatusPlayerStatus, &[0i32.into(), 0i32.into(), k.into(), 0x1000i32.into()]);
    call::<()>(c, F_MenuStatus_DrawSummonPlate, &[0i32.into(), 0i32.into(), k.into(), 1i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into()]);
    let bg = call::<i16>(c, F_TkMn2GetStatusBG, &[]);
    call::<i32>(c, F_TkMn2DrawStatusBG, &[bg.into(), 1i32.into()]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_summon_status_window_can_close(_c: &mut Ctx) -> i32 {
    1
}

pub fn menu_summon_open_status_window(c: &mut Ctx) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TkMenuSummonStatusWindow, t);
    c.set_word(t + task::UPDATE, F_MenuSummon_StatusWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuSummon_StatusWindowDraw);
    c.set_word(t + task::CAN_CLOSE, F_MenuSummon_StatusWindowCanClose);
    c.set_u8(t + task::GROUP, 3);
    c.set_u8(t + task::SELECTION_STEP, 0);
    reset_face_slide(c);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    let cur = current_summon(c);
    call::<()>(c, F_TkMenuFlushSummonCommand, &[cur.into()]);
    call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    seq_stop(c, g_TkMenuSummonSeqScene15);
    seq_start(c, g_TkMenuSummonSeqScene11);
}

pub fn menu_summon_close_status_window(c: &mut Ctx) {
    if c.word(g_TkMenuSummonStatusWindow) != 0 {
        call::<i32>(c, F_TkMn2InitStatusBG, &[]);
        let w = c.word(g_TkMenuSummonStatusWindow);
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuSummonStatusWindow, 0);
        seq_stop(c, g_TkMenuSummonSeqScene11);
    }
}

// ---- growth list ----

pub fn menu_summon_draw_grow_item_row(c: &mut Ctx, t: u32, x: i32, y: i32, i: i32, b: i32) {
    let mut y = y;
    if b == 0 {
        y = y.wrapping_sub(c.i16(t + task::TRANSITION) as i32 / 128);
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if i >= 0 && i < count {
        call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0x10i32.into()]);
        let ox = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
        let oy = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
        call::<()>(c, F_TkMn2DrawShapeXY, &[x.wrapping_add(ox).wrapping_add(0x58).into(), y.wrapping_add(oy).into(), 0xD7i32.into()]);
        let e = list_row_at(i);
        if c.u8(e + list_row::B2) != 0 {
            let id = c.u16(e + list_row::ID) as i32;
            let not_four = (c.u8(e + list_row::B2) != 4) as i32;
            call::<()>(c, F_TkMenuDrawMenuCommand, &[id.into(), x.into(), y.into(), not_four.into()]);
        }
    }
}

pub fn menu_summon_draw_grow_item_rows(c: &mut Ctx, t: u32, b: i32, base_row: i32, x: i32, y: i32) {
    let x = x.wrapping_add(c.i16(g_TkMenuSummonGrowRowsPos) as i32);
    let mut y = y.wrapping_add(c.i16(g_TkMenuSummonGrowRowsPos + 2) as i32);
    for i in -1i32..10 {
        menu_summon_draw_grow_item_row(c, t, x, y, i.wrapping_add(base_row), b);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y = y.wrapping_add(0x20);
    }
}

pub fn menu_summon_draw_grow_cursor(c: &mut Ctx, o: u32, a1: i32, a2: i32) {
    let sel = c.i16(o + task::SELECTION) as i32;
    let first = c.i16(o + task::FIRST_ROW) as i32;
    let off = sel.wrapping_sub(first).wrapping_shl(5);
    call::<()>(c, F_TkMn2DrawHandCursor, &[a1.into(), a2.wrapping_add(off).into(), 0i32.into()]);
}

fn draw_rows(c: &mut Ctx, t: u32, items: bool, mode: i32, row: i32, y: i32) {
    if items {
        menu_summon_draw_grow_item_rows(c, t, mode, row, 0, y);
    } else {
        menu_summon_draw_grow_rows(c, t, mode, row, 0, y);
    }
}

/// The scissored list of rows, then the cursor and the scroll bar (shared by the two grow windows).
fn draw_grow_list(c: &mut Ctx, t: u32, items: bool) {
    let y = c.i16(g_TkMenuSummonGrowRowsPos + 2) as i32;
    if c.i16(t + task::FIRST_ROW) == c.i16(t + task::TARGET_ROW) {
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 0i32.into(), tr.into()]);
        let row = c.i16(t + task::FIRST_ROW) as i32;
        draw_rows(c, t, items, 0, row, -0x20);
    } else {
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 1i32.into(), tr.into()]);
        let row = c.i16(t + task::FIRST_ROW) as i32;
        draw_rows(c, t, items, 1, row, -0x20);
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 2i32.into(), tr.into()]);
        let target = c.i16(t + task::TARGET_ROW) as i32;
        let tr = c.i16(t + task::TRANSITION) as i32;
        let yy = 0i32.wrapping_sub(tr.wrapping_mul(0x120)) / 0x1000 - 0x20;
        draw_rows(c, t, items, 2, target, yy);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let cx = (c.i16(g_TkMenuSummonGrowRowsPos) as i32).wrapping_add(0xC);
    let cy = (c.i16(g_TkMenuSummonGrowRowsPos + 2) as i32).wrapping_add(1);
    menu_summon_draw_grow_cursor(c, t, cx, cy);
    let bar0 = c.i16(g_TkMenuSummonScrollBarRect) as i32;
    let bar1 = c.i16(g_TkMenuSummonScrollBarRect + 2) as i32;
    let bar2 = c.i16(g_TkMenuSummonScrollBarRect + 4) as i32;
    let bar3 = c.i16(g_TkMenuSummonScrollBarRect + 6) as i32;
    let top = c.i16(t + task::FIRST_ROW) as i32;
    let extent = c.u16(t + task::EXTENT) as i32;
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    call::<()>(c, F_TkMn2DrawVertBar, &[bar0.into(), bar1.into(), bar2.into(), bar3.into(), top.into(), extent.into(), count.into()]);
}

pub fn menu_summon_grow_window_draw(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    let chr = current_summon(c);
    let sel = c.i16(t + task::SELECTION) as i32;
    let e = list_row_at(sel);
    let (item, cnt) = if c.u8(e + list_row::B2) != 0 {
        let b3 = c.u8(e + list_row::B3) as u32;
        let g = grow_at(c, b3);
        (c.u16(g + battle_upgrade::MATERIAL_ID) as i32, c.u8(g + battle_upgrade::AMOUNT))
    } else {
        (-1, 0u8)
    };
    if item >= 0 {
        let x = c.i16(g_TkMn2SummonItemPlate + flag_rec::RECT0) as i32;
        let y = c.i16(g_TkMn2SummonItemPlate + flag_rec::RECT1) as i32;
        call::<()>(c, F_TkMn2ItemRequireWindow, &[x.into(), y.into(), item.into(), cnt.into(), 0i32.into()]);
    }
    call::<i32>(c, F_MenuStatus_DrawPage, &[0i32.into(), 0i32.into(), chr.into(), 3i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into(), 0x1000i32.into()]);
    call::<()>(c, F_MenuStatus_DrawSummonPlate, &[0i32.into(), 0i32.into(), chr.into(), 3i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into()]);
    let ax = c.i16(g_TkMenuSummonWindowFrameRectA) as i32;
    let ay = c.i16(g_TkMenuSummonWindowFrameRectA + 2) as i32;
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ax.into(), ay.into(), 0xFi32.into()]);
    if item >= 0 {
        let bx = c.i16(g_TkMenuSummonWindowFrameRectB) as i32;
        let by = c.i16(g_TkMenuSummonWindowFrameRectB + 2) as i32;
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[bx.into(), by.into(), 0x10i32.into()]);
    }
    draw_grow_list(c, t, true);
    with_stack(c, flag_rec::SIZE, |c, bx| {
        let width = {
            let mes = summon_mes(c, 5);
            call::<u16>(c, F_TkMn2StringWidth, &[mes.into()])
        };
        let mut x = 0x1E0i32.wrapping_sub(width as i32);
        x = x.wrapping_sub(c.i16(g_TkMn2StatusLabelOfs) as i32);
        let plate = g_TkMn2StatusCommonPlate;
        let r1 = c.i16(plate + flag_rec::RECT1);
        let r3 = c.i16(plate + flag_rec::RECT3);
        let x08 = c.int(plate + flag_rec::X08);
        let x0c = c.int(plate + flag_rec::X0C);
        c.set_u16(bx + flag_rec::RECT1, r1 as u16);
        c.set_u16(bx + flag_rec::RECT3, r3 as u16);
        c.set_u16(bx + flag_rec::RECT2, 0x200i32.wrapping_sub(x) as u16);
        c.set_int(bx + flag_rec::X08, x08);
        c.set_int(bx + flag_rec::X0C, x0c);
        c.set_u16(bx + flag_rec::RECT0, x as u16);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[bx.into()]);
        let ix = (c.i16(bx + flag_rec::RECT0) as i32).wrapping_add(c.i16(g_TkMn2StatusIconOfs) as i32);
        let iy = (c.i16(bx + flag_rec::RECT1) as i32).wrapping_add(c.i16(g_TkMn2StatusIconOfs + 2) as i32);
        call::<()>(c, F_TkMn2DrawShapeXY, &[ix.into(), iy.into(), 0xF3i32.into()]);
        let lx = (c.i16(bx + flag_rec::RECT0) as i32).wrapping_add(c.i16(g_TkMn2StatusLabelOfs) as i32);
        let ly = (c.i16(bx + flag_rec::RECT1) as i32).wrapping_add(c.i16(g_TkMn2StatusLabelOfs + 2) as i32);
        let mes = summon_mes(c, 5);
        call::<()>(c, F_TkMn2DrawMesL, &[lx.into(), ly.into(), mes.into(), 0i32.into()]);
        let bg = call::<i16>(c, F_TkMn2GetStatusBG, &[]);
        call::<i32>(c, F_TkMn2DrawStatusBG, &[bg.into(), 1i32.into()]);
        call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
    });
}

pub fn menu_summon_grow_selection_filled(c: &mut Ctx, t: u32) -> i32 {
    let sel = c.i16(t + task::SELECTION) as i32;
    let e = list_row_at(sel);
    (c.u8(e + list_row::B2) != 0) as i32
}

pub fn menu_summon_grow_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_summon_grow_window_ctrl(c: &mut Ctx, t: u32) {
    let hold = call::<u16>(c, F_TOMenuGetControlPad, &[]) as i32;
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as i32;
    call::<i32>(c, F_TkMn2CalcStatusBGRatio, &[]);
    let st = g_TkMenuSummonGrowState;
    let mut s = c.int(st);
    if s == 0 {
        c.set_int(st, 2);
        s = 2;
    }
    if s == 1 {
        call::<i32>(c, F_TMn2SetStatusBGDiff, &[(-0x155i32).into()]);
        c.set_int(st, 2);
        s = 2;
    }
    match s {
        2 => {
            call::<()>(c, F_TkMenuCtrlSelFileWindow, &[t.into()]);
            let step = c.i8(t + task::SELECTION_STEP) as i32;
            let sel = c.i16(t + task::SELECTION) as i32;
            let count = c.u16(t + task::ITEM_COUNT) as i32;
            if step == 0 && (trg & 0x10) != 0 && hold == 0x10 {
                play_se(c, 0x8000_0001);
                call::<()>(c, F_TkMenuSetHelpMessage, &[0u32.into()]);
                c.set_int(st, 3);
                return;
            }
            if sel < count && step == 0 {
                call::<()>(c, F_TkMn2DrawSelItemsHelp, &[t.into()]);
                return;
            }
        }
        3 => {
            call::<i32>(c, F_TMn2SetStatusBGDiff, &[0x155i32.into()]);
            open_status_page(c, 1, 0x42);
            c.set_int(st, 4);
        }
        4 => {
            if (trg & 0x10) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 1);
                c.set_int(st, 5);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 1);
                c.set_int(st, 1);
            }
        }
        5 => {
            open_status_page(c, 2, 0x43);
            c.set_int(st, 6);
        }
        6 => {
            if (trg & 0x10) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 2);
                c.set_int(st, 7);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 2);
                c.set_int(st, 1);
            }
        }
        7 => {
            open_status_page(c, 3, 0x47);
            c.set_int(st, 8);
        }
        8 => {
            if (trg & 0x10) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 3);
                c.set_int(st, 9);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 3);
                c.set_int(st, 1);
            }
        }
        9 => {
            open_status_page(c, 4, 0x46);
            c.set_int(st, 10);
        }
        10 => {
            if (trg & 0x10) != 0 {
                play_se(c, 0x8000_0001);
                close_status_page(c, 4);
                c.set_int(st, 1);
            } else if (trg & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                close_status_page(c, 4);
                c.set_int(st, 1);
            }
        }
        _ => {}
    }
}

pub fn menu_summon_grow_window_init(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkMn2RefreshList, &[3i32.into()]);
    c.set_int(g_TkMenuSummonGrowState, 0);
    let n = call::<i32>(c, F_TkMn2GetListCount, &[]);
    c.set_u16(t + task::ITEM_COUNT, n as u16);
}

pub fn tk_mn2_open_summon_grow_window(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(t + task::ON_REGISTER, F_MenuSummon_GrowWindowInit);
    menu_init_window(c, t, F_MenuSummon_GrowWindowCtrl, F_MenuSummon_GrowWindowDraw, F_MenuSummon_GrowWindowCanClose, 2);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let max = call::<i32>(c, F_TkMn2GetSummonGrowMax, &[]);
    c.set_u16(t + task::ITEM_COUNT, max as u16);
    menu_set_window_group(c, t, 3, 9);
    c.set_u16(t + task::OPEN_STEP, 0xAA);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_word(g_TkMenuSummonGrowWindow, t);
    call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    seq_stop(c, g_TkMenuSummonSeqScene15);
    seq_start(c, g_TkMenuSummonSeqScene16);
    t
}

pub fn tk_mn2_restart_summon_grow_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuSummonGrowWindow);
    if w != 0 {
        call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
    }
}

pub fn tk_mn2_close_summon_grow_window(c: &mut Ctx) {
    let t = c.word(g_TkMenuSummonGrowWindow);
    if t != 0 {
        c.set_u8(t + task::CLOSE_REQUESTED, 1);
        seq_stop(c, g_TkMenuSummonSeqScene16);
    }
}

pub fn menu_summon_window_ctrl(c: &mut Ctx, t: u32) {
    call::<i32>(c, F_TkMn2CalcStatusBGRatio, &[]);
    call::<()>(c, F_TkMenuCtrlSelFileWindow, &[t.into()]);
    let sel = c.i16(t + task::SELECTION) as i32;
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if sel < count && c.i8(t + task::SELECTION_STEP) == 0 {
        let help_id = c.int(stat_at(sel) + aeon::HELP_ID);
        let text = call::<u32>(c, F_TOMenuGetSummonHelp, &[help_id.into()]);
        call::<()>(c, F_TkMenuSetHelpMessage, &[text.into()]);
    }
}

pub fn menu_summon_get_stat(c: &mut Ctx, player: u32, d: u32, current: i32) -> i32 {
    let off: u32 = if current != 0 {
        c.u16(d + aeon::CURRENT_OFFSET) as u32
    } else {
        c.u16(d + aeon::BASE_OFFSET) as u32
    };
    if c.int(d + aeon::WIDTH) == 4 {
        c.int(player + off)
    } else {
        c.u8(player + off) as i32
    }
}

fn draw_grow_row_at(c: &mut Ctx, t: u32, x: i32, y: i32, idx: i32, flg: i32) {
    let mut y = y;
    if flg == 0 {
        y = y.wrapping_sub(c.i16(t + task::TRANSITION) as i32 / 0x80);
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if idx < 0 || idx >= count {
        return;
    }
    call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0x10i32.into()]);
    let ox = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
    let oy = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
    call::<()>(c, F_TkMn2DrawShapeXY, &[x.wrapping_add(ox).wrapping_add(0x58).into(), y.wrapping_add(oy).into(), 0xD7i32.into()]);
    let mask = c.int(g_TkMenuSummonGrowUsableMask);
    let dis = (mask.wrapping_shr(idx as u32) & 1) ^ 1;
    let stat = stat_at(idx);
    let help = c.int(stat + aeon::HELP_ID);
    let mes = summon_mes(c, help);
    call::<()>(c, F_TkMn2DrawMesL, &[x.wrapping_add(0x1D).into(), y.wrapping_add(1).into(), mes.into(), dis.into()]);
    let summon = current_summon(c);
    let player = call::<u32>(c, F_MsGetSavePlayerPtr, &[summon.into()]);
    let val = menu_summon_get_stat(c, player, stat, 1);
    let vx = x.wrapping_add(c.i16(g_TkMenuSummonGrowValuePos) as i32);
    let vy = y.wrapping_add(c.i16(g_TkMenuSummonGrowValuePos + 2) as i32);
    call::<()>(c, F_TkMn2DrawValueMR, &[vx.into(), vy.into(), val.into(), dis.into()]);
}

pub fn menu_summon_draw_grow_row(c: &mut Ctx, t: u32, x: i32, y: i32, idx: i32, flg: i32) {
    draw_grow_row_at(c, t, x, y, idx, flg);
}

pub fn menu_summon_draw_grow_rows(c: &mut Ctx, t: u32, b: i32, base_row: i32, x: i32, y: i32) {
    let x = x.wrapping_add(c.i16(g_TkMenuSummonGrowRowsPos) as i32);
    let mut y = y.wrapping_add(c.i16(g_TkMenuSummonGrowRowsPos + 2) as i32);
    for i in -1i32..10 {
        draw_grow_row_at(c, t, x, y, i.wrapping_add(base_row), b);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y = y.wrapping_add(0x20);
    }
}

pub fn menu_summon_set_stat(c: &mut Ctx, player: u32, d: u32, current: i32, v: i32) {
    let off: u32 = if current != 0 {
        c.u16(d + aeon::CURRENT_OFFSET) as u32
    } else {
        c.u16(d + aeon::BASE_OFFSET) as u32
    };
    if c.int(d + aeon::WIDTH) == 4 {
        c.set_int(player + off, v);
    } else {
        c.set_u8(player + off, v as u8);
    }
}

pub fn menu_summon_grow_entry(c: &mut Ctx, a0: i32) -> u32 {
    let base = grow_at(c, a0 as u32);
    let max = call::<i32>(c, F_TkMn2GetSummonGrowMax, &[]);
    base.wrapping_add((max as u32).wrapping_mul(battle_upgrade::SIZE))
}

pub fn menu_summon_grow_stat(c: &mut Ctx, stat_index: i32, aeon_id: i32) {
    let chr = call::<u32>(c, F_MsGetSavePlayerPtr, &[aeon_id.into()]);
    if stat_index < 10 {
        let upgrade = menu_summon_grow_entry(c, stat_index);
        let stat = stat_at(stat_index);
        let value = menu_summon_get_stat(c, chr, stat, 1);
        let cost_fn = c.word(stat + aeon::MATERIAL_COST);
        let raw = call::<i32>(c, cost_fn, &[aeon_id.into(), value.into()]);
        let cost = math_clamp1_to_99(c, raw);
        let material = c.u16(upgrade + battle_upgrade::MATERIAL_ID) as i32;
        call::<i32>(c, F_MsSaveItemUse, &[material.into(), 0i32.wrapping_sub(cost).into()]);
        let base = menu_summon_get_stat(c, chr, stat, 0);
        let amount = c.u8(upgrade + battle_upgrade::AMOUNT) as u32;
        let mut val = (base as u32).wrapping_add(amount);
        let limit = c.int(stat + aeon::LIMIT) as u32;
        if val > limit {
            val = limit;
        }
        menu_summon_set_stat(c, chr, stat, 0, val as i32);
    }
    call::<()>(c, F_TkMsSetSaveParam, &[aeon_id.into()]);
}

pub fn menu_summon_grow_info(c: &mut Ctx, stat_index: i32, aeon_id: i32, material_id: u32, cost: u32) -> i32 {
    let mut can_raise = 0;
    c.set_int(material_id, -1);
    c.set_int(cost, 0);
    let player = call::<u32>(c, F_MsGetSavePlayerPtr, &[aeon_id.into()]);
    if stat_index < 0xA {
        let upgrade = menu_summon_grow_entry(c, stat_index);
        let stat = stat_at(stat_index);
        let item = c.u16(upgrade + battle_upgrade::MATERIAL_ID) as i32;
        c.set_int(material_id, item);
        let value = menu_summon_get_stat(c, player, stat, 1);
        if value < c.int(stat + aeon::LIMIT) {
            can_raise = 1;
            let cost_fn = c.word(stat + aeon::MATERIAL_COST);
            let raw = call::<i32>(c, cost_fn, &[aeon_id.into(), value.into()]);
            let clamped = math_clamp1_to_99(c, raw);
            c.set_int(cost, clamped);
        } else {
            c.set_int(cost, 0);
        }
    }
    can_raise
}

pub fn menu_summon_refresh_grow_masks(c: &mut Ctx, a0: i32) {
    c.set_int(g_TkMenuSummonGrowUsableMask, 0);
    c.set_int(g_TkMenuSummonGrowHasItemsMask, 0);
    with_stack(c, 8, |c, sp| {
        let sp4 = sp + 4;
        for i in 0..10 {
            let ok = menu_summon_grow_info(c, i, a0, sp, sp4);
            let held = c.int(sp);
            let num = call::<i32>(c, F_MsGetSaveItemNum, &[held.into()]);
            let need = c.int(sp4);
            if num >= need {
                let has = c.int(g_TkMenuSummonGrowHasItemsMask);
                c.set_int(g_TkMenuSummonGrowHasItemsMask, has | 1i32.wrapping_shl(i as u32));
                if ok != 0 {
                    let usable = c.int(g_TkMenuSummonGrowUsableMask);
                    c.set_int(g_TkMenuSummonGrowUsableMask, usable | 1i32.wrapping_shl(i as u32));
                }
            }
        }
    });
}

pub fn menu_summon_window2_draw(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    let chr = current_summon(c);
    let sel = c.i16(t + task::SELECTION) as i32;
    with_stack(c, 8, |c, p| {
        menu_summon_grow_info(c, sel, chr, p, p + 4);
        let item = c.int(p);
        let cnt = c.int(p + 4);
        if item >= 0 {
            let x = c.i16(g_TkMn2SummonItemPlate + flag_rec::RECT0) as i32;
            let y = c.i16(g_TkMn2SummonItemPlate + flag_rec::RECT1) as i32;
            call::<()>(c, F_TkMn2ItemRequireWindow, &[x.into(), y.into(), item.into(), cnt.into(), 0i32.into()]);
        }
        call::<i32>(c, F_MenuStatus_DrawPage, &[0i32.into(), 0i32.into(), chr.into(), 3i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into(), 0x1000i32.into()]);
        call::<()>(c, F_MenuStatus_DrawSummonPlate, &[0i32.into(), 0i32.into(), chr.into(), 3i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into()]);
        let ax = c.i16(g_TkMenuSummonWindowFrameRectA) as i32;
        let ay = c.i16(g_TkMenuSummonWindowFrameRectA + 2) as i32;
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ax.into(), ay.into(), 0x11i32.into()]);
        if item >= 0 {
            let bx = c.i16(g_TkMenuSummonWindowFrameRectB) as i32;
            let by = c.i16(g_TkMenuSummonWindowFrameRectB + 2) as i32;
            call::<()>(c, F_TkMn2DrawSheetCellPlate, &[bx.into(), by.into(), 0x10i32.into()]);
        }
        draw_grow_list(c, t, false);
        let bg = call::<i16>(c, F_TkMn2GetStatusBG, &[]);
        call::<i32>(c, F_TkMn2DrawStatusBG, &[bg.into(), 1i32.into()]);
        call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
    });
}

pub fn menu_summon_window2_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_summon_window2_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_summon_window2_selection_check(_c: &mut Ctx, _window: u32, _index: i32, _action: i32) -> i32 {
    1
}

pub fn menu_summon_open_window2(c: &mut Ctx) -> u32 {
    let k = current_summon(c);
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(t + task::ON_REGISTER, F_MenuSummon_Window2InitNop);
    menu_init_window(c, t, F_MenuSummon_WindowCtrl, F_MenuSummon_Window2Draw, F_MenuSummon_Window2CanClose, 2);
    c.set_word(t + task::CONTROL_CHECK, F_MenuSummon_Window2SelectionCheck);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_u16(t + task::ITEM_COUNT, 10);
    c.set_u8(t + task::GROUP, 3);
    c.set_u16(t + task::EXTENT, 9);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u8(t + task::SELECTION_STEP, 0);
    c.set_u16(t + task::OPEN_STEP, 0xAA);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_word(g_TkMenuSummonWindow2, t);
    call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    menu_summon_refresh_grow_masks(c, k);
    seq_stop(c, g_TkMenuSummonSeqScene15);
    seq_start(c, g_TkMenuSummonSeqScene16);
    t
}

pub fn tk_menu_summon_close_window2(c: &mut Ctx) {
    let t = c.word(g_TkMenuSummonWindow2);
    if t != 0 {
        c.set_u8(t + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuSummonWindow2, 0);
        seq_stop(c, g_TkMenuSummonSeqScene16);
    }
}

pub fn menu_summon_restart_window2(c: &mut Ctx) {
    let w = c.word(g_TkMenuSummonWindow2);
    if w != 0 {
        call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
    }
}

/// The yes/no dialog for an Aeon command that is about to be learned.
fn open_grow_dialog(c: &mut Ctx, st: u32) {
    let w = c.word(g_TkMenuSummonGrowWindow);
    let sel = c.i16(w + task::SELECTION) as i32;
    let row = list_row_at(sel);
    let summon = current_summon(c);
    call::<()>(c, F_TkMn2SetMacroParam, &[0i32.into(), 0x13i32.into(), summon.into()]);
    let id = c.u16(row + list_row::ID) as i32;
    call::<()>(c, F_TkMn2SetMacroParam, &[1i32.into(), 0x35i32.into(), id.into()]);
    let b2 = c.u8(row + list_row::B2);
    match b2 {
        4 => {
            let message = summon_mes(c, 0xA);
            let yes = summon_mes(c, 0xB);
            let no = summon_mes(c, 0xC);
            call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[message.into(), yes.into(), no.into()]);
            let dialog = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
            c.set_u8(dialog + task::LAYER, 3);
            c.set_u8(dialog + task::PLAY_SOUND, 0);
            play_se(c, 0x8000_0001);
            c.set_int(st, 0x15);
            return;
        }
        _ => {}
    }
    let message = match b2 {
        5 => summon_mes(c, 8),
        7 => summon_mes(c, 6),
        _ => summon_mes(c, 7),
    };
    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[message.into(), 0u32.into(), 0u32.into()]);
    let dialog = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
    c.set_u8(dialog + task::LAYER, 3);
    play_se(c, 0x8000_0003);
    c.set_int(st, 0x14);
}

pub fn tk_menu_ctrl_summon(c: &mut Ctx, t: u32) {
    let st = t + task::CONTROL_STEP;
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let mut s = c.int(st);
    'again: loop {
        match s {
            0 => c.set_int(st, 1),
            1 => c.set_int(st, 9),
            2 | 3 => {
                call::<()>(c, F_TkMenuRestartSubCmdWindow2, &[]);
                c.set_int(st, 4);
            }
            4 => c.set_int(st, 5),
            5 => c.set_int(st, 6),
            6 => {
                let sub = c.word(g_TkMenuSubCmdWindow0);
                if c.i8(sub + task::SELECTION_STEP) < 0 {
                    c.set_int(st, 0x22);
                }
                let sub = c.word(g_TkMenuSubCmdWindow0);
                if c.i8(sub + task::SELECTION_STEP) > 0 {
                    c.set_int(st, 0xA);
                }
            }
            7 => c.set_int(st, 8),
            9 => {
                menu_summon_open_window(c);
                c.set_int(st, 0xB);
            }
            10 => {
                menu_summon_restart_window(c);
                c.set_int(st, 0xB);
            }
            11 => c.set_int(st, 0xC),
            12 => c.set_int(st, 0xD),
            13 => {
                let w = c.word(g_TkMenuSummonWindow);
                let step = c.i8(w + task::SELECTION_STEP) as i32;
                if step < 0 {
                    play_se(c, 0x8000_0004);
                    if c.int(g_TkMenuSummonCmdCount) >= 2 {
                        c.set_int(st, 3);
                    } else {
                        c.set_int(st, 0x22);
                    }
                } else if step > 0 {
                    let chr = current_summon(c);
                    let mut sel = 0i32;
                    let sub = c.word(g_TkMenuSubCmdWindow0);
                    if sub != 0 {
                        let idx = c.i16(sub + task::SELECTION) as i32 as u32;
                        sel = c.u8(g_TkMenuSummonCmdKinds.wrapping_add(idx)) as i32;
                    }
                    match sel {
                        0 => {
                            play_se(c, 0x8000_0001);
                            tk_menu_summon_close_window(c);
                            s = 0xE;
                            continue 'again;
                        }
                        1 => {
                            if chr < 0xE {
                                play_se(c, 0x8000_0001);
                                tk_menu_summon_close_window(c);
                                s = 0x10;
                                continue 'again;
                            }
                            play_se(c, 0x8000_0003);
                        }
                        2 => {
                            play_se(c, 0x8000_0001);
                            tk_menu_summon_close_window(c);
                            s = 0x18;
                            continue 'again;
                        }
                        _ => {}
                    }
                }
            }
            14 => {
                menu_summon_open_status_window(c);
                c.set_int(st, 0xF);
            }
            15 => {
                let w = c.word(g_TkMenuSummonStatusWindow);
                if c.i8(w + task::SELECTION_STEP) < 0 {
                    menu_summon_close_status_window(c);
                    c.set_int(st, 9);
                    s = 9;
                    continue 'again;
                }
            }
            16 => {
                tk_mn2_open_summon_grow_window(c);
                c.set_int(st, 0x12);
            }
            17 => {
                tk_mn2_restart_summon_grow_window(c);
                c.set_int(st, 0x12);
            }
            18 => {
                let w = c.word(g_TkMenuSummonGrowWindow);
                if w != 0 {
                    if c.i8(w + task::SELECTION_STEP) < 0 {
                        tk_mn2_close_summon_grow_window(c);
                        c.set_int(st, 9);
                        s = 9;
                        continue 'again;
                    }
                    let w = c.word(g_TkMenuSummonGrowWindow);
                    if c.i8(w + task::SELECTION_STEP) != 0 {
                        call::<i32>(c, F_TkMn2InitStatusBG, &[]);
                        s = 0x13;
                        continue 'again;
                    }
                }
            }
            19 => open_grow_dialog(c, st),
            21 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if c.i8(yn + task::SELECTION_STEP) < 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st, 0x11);
                } else if c.i8(yn + task::SELECTION_STEP) != 0 {
                    let sel = c.i16(yn + task::SELECTION) as i32;
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    match sel {
                        0 => {
                            let w = c.word(g_TkMenuSummonGrowWindow);
                            let row = list_row_at(c.i16(w + task::SELECTION) as i32);
                            let chr = current_summon(c);
                            let g = grow_at(c, c.u8(row + list_row::B3) as u32);
                            let id = c.u16(row + list_row::ID) as i32;
                            let r = call::<i32>(c, F_MsSetSaveCommand, &[chr.into(), id.into(), 1i32.into()]);
                            let material = c.u16(g + battle_upgrade::MATERIAL_ID) as i32;
                            let amount = c.u8(g + battle_upgrade::AMOUNT) as i32;
                            call::<i32>(c, F_MsSaveItemUse, &[material.into(), 0i32.wrapping_sub(amount).into()]);
                            let id2 = c.u16(row + list_row::ID) as i32;
                            call::<i32>(c, F_printf, &[g_TkMenuSummonLearnFmt.into(), chr.into(), id2.into(), id2.into(), r.into()]);
                            call::<i32>(c, F_printf, &[g_TkMenuSummonSnd102Msg.into()]);
                            play_se(c, 0x8000_0066);
                            call::<()>(c, F_TkMn2RefreshList, &[3i32.into()]);
                            s = 0x16;
                            continue 'again;
                        }
                        1 => {
                            play_se(c, 0x8000_0001);
                            c.set_int(st, 0x11);
                        }
                        _ => {}
                    }
                }
            }
            22 => {
                let m = summon_mes(c, 0xD);
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[m.into(), 0u32.into(), 0u32.into()]);
                c.set_int(st, 0x17);
            }
            20 | 23 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if yn != 0 && c.i8(yn + task::SELECTION_STEP) != 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st, 0x11);
                }
            }
            24 => {
                menu_summon_open_window2(c);
                c.set_int(st, 0x1A);
            }
            25 => {
                menu_summon_restart_window2(c);
                c.set_int(st, 0x1A);
            }
            26 => {
                let w = c.word(g_TkMenuSummonWindow2);
                if c.i8(w + task::SELECTION_STEP) < 0 {
                    tk_menu_summon_close_window2(c);
                    c.set_int(st, 9);
                    s = 9;
                    continue 'again;
                }
                let w = c.word(g_TkMenuSummonWindow2);
                if c.i8(w + task::SELECTION_STEP) != 0 {
                    c.set_int(st, 0x1B);
                }
            }
            27 => {
                let idx = c.i16(c.word(g_TkMenuSummonWindow2) + task::SELECTION) as i32;
                let p = menu_summon_grow_entry(c, idx);
                let chr = current_summon(c);
                call::<()>(c, F_TkMn2SetMacroParam, &[0i32.into(), 0x13i32.into(), chr.into()]);
                let name_id = c.int(stat_at(idx) + aeon::NAME_ID);
                let name = call::<u32>(c, F_TOMenuGetStatusMes, &[name_id.into()]);
                call::<()>(c, F_TkMn2SetMacroParam, &[1i32.into(), 0i32.into(), (name as i32).into()]);
                let amount = c.u8(p + battle_upgrade::AMOUNT) as i32;
                call::<()>(c, F_TkMn2SetMacroParam, &[2i32.into(), 1i32.into(), amount.into()]);
                if (c.int(g_TkMenuSummonGrowUsableMask).wrapping_shr(idx as u32) & 1) != 0 {
                    let m0 = summon_mes(c, 0xE);
                    let m1 = summon_mes(c, 0xB);
                    let m2 = summon_mes(c, 0xC);
                    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[m0.into(), m1.into(), m2.into()]);
                    let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                    c.set_u8(yn + task::LAYER, 3);
                    c.set_u8(yn + task::PLAY_SOUND, 0);
                    play_se(c, 0x8000_0001);
                    c.set_int(st, 0x1D);
                } else {
                    let m0 = if (c.int(g_TkMenuSummonGrowHasItemsMask).wrapping_shr(idx as u32) & 1) != 0 {
                        summon_mes(c, 9)
                    } else {
                        summon_mes(c, 6)
                    };
                    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[m0.into(), 0u32.into(), 0u32.into()]);
                    let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                    c.set_u8(yn + task::LAYER, 3);
                    play_se(c, 0x8000_0003);
                    c.set_int(st, 0x1C);
                }
            }
            29 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if c.i8(yn + task::SELECTION_STEP) < 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st, 0x19);
                } else if c.i8(yn + task::SELECTION_STEP) != 0 {
                    let sel = c.i16(yn + task::SELECTION) as i32;
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    if sel == 0 {
                        let w = c.word(g_TkMenuSummonWindow2);
                        let idx = c.i16(w + task::SELECTION) as i32;
                        let chr = current_summon(c);
                        menu_summon_grow_stat(c, idx, chr);
                        call::<i32>(c, F_printf, &[g_TkMenuSummonSnd103Msg.into()]);
                        play_se(c, 0x8000_0067);
                        let chr2 = current_summon(c);
                        menu_summon_refresh_grow_masks(c, chr2);
                        c.set_int(st, 0x1E);
                    } else {
                        play_se(c, 0x8000_0001);
                        c.set_int(st, 0x19);
                    }
                }
            }
            30 => {
                let idx = c.i16(c.word(g_TkMenuSummonWindow2) + task::SELECTION) as i32;
                let p = menu_summon_grow_entry(c, idx);
                let chr = current_summon(c);
                call::<()>(c, F_TkMn2SetMacroParam, &[0i32.into(), 0x13i32.into(), chr.into()]);
                let name_id = c.int(stat_at(idx) + aeon::NAME_ID);
                let name = call::<u32>(c, F_TOMenuGetStatusMes, &[name_id.into()]);
                call::<()>(c, F_TkMn2SetMacroParam, &[1i32.into(), 0i32.into(), (name as i32).into()]);
                let amount = c.u8(p + battle_upgrade::AMOUNT) as i32;
                call::<()>(c, F_TkMn2SetMacroParam, &[2i32.into(), 1i32.into(), amount.into()]);
                let m = summon_mes(c, 0xF);
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[m.into(), 0u32.into(), 0u32.into()]);
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                c.set_u8(yn + task::LAYER, 4);
                c.set_int(st, 0x1F);
            }
            28 | 31 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if yn != 0 && c.i8(yn + task::SELECTION_STEP) != 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st, 0x19);
                }
            }
            32 => c.set_int(st, 0x21),
            34 => c.set_int(st, 0x23),
            35 => c.set_int(st, 0x24),
            36 => {
                call::<()>(c, F_TkMenuMainSleepMenu, &[7i32.into()]);
                call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
            }
            _ => {}
        }
        break;
    }
}

pub fn menu_summon_draw_nop(_c: &mut Ctx) {}

pub fn menu_summon_init_scene(c: &mut Ctx) {
    tk_menu_summon_load_layout(c);
}

pub fn menu_summon_sub_cmd_selection_check(_c: &mut Ctx, _window: u32, _index: i32, _action: i32) -> i32 {
    1
}

pub fn menu_summon_open(c: &mut Ctx, t: u32) {
    c.set_int(t + task::CONTROL_STEP, 0);
    with_stack(c, 16, |c, labels| {
        with_stack(c, 16, |c, help| {
            let mut n: i32 = 1;
            let m = summon_mes(c, 0);
            c.set_word(labels, m);
            let h = summon_help(c, 0);
            c.set_word(help, h);
            c.set_u8(g_TkMenuSummonCmdKinds, 0);
            let first = call::<i32>(c, F_MsImportantGet, &[0xA01Eu32.into()]) != 0;
            if first || call::<i32>(c, F_MsImportantGet, &[0xA022u32.into()]) != 0 {
                let m = summon_mes(c, 1);
                c.set_word(labels + 4 * n as u32, m);
                let h = summon_help(c, 1);
                c.set_word(help + 4 * n as u32, h);
                c.set_u8(g_TkMenuSummonCmdKinds + n as u32, 1);
                n += 1;
            }
            if call::<i32>(c, F_MsImportantGet, &[0xA01Fu32.into()]) != 0 {
                let m = summon_mes(c, 2);
                c.set_word(labels + 4 * n as u32, m);
                let h = summon_help(c, 2);
                c.set_word(help + 4 * n as u32, h);
                c.set_u8(g_TkMenuSummonCmdKinds + n as u32, 2);
                n += 1;
            }
            c.set_int(g_TkMenuSummonCmdCount, n);
            if n >= 2 {
                call::<()>(c, F_TkMenuOpenSubCmdWindowStdWidth, &[F_MenuSummon_SubCmdSelectionCheck.into(), labels.into(), help.into(), n.into(), 1i32.into()]);
                call::<()>(c, F_MenuSubCmd_CenterOpen, &[]);
                call::<()>(c, F_TkMenuSetSubCmdWindowCursor, &[0i32.into()]);
            }
            reset_face_slide(c);
        });
    });
}

pub fn menu_summon_close_all(c: &mut Ctx) {
    if c.int(g_TkMenuSummonCmdCount) >= 2 {
        call::<()>(c, F_TkMenuCloseSubCmdWindow, &[]);
    }
    tk_menu_summon_close_window(c);
    seq_stop(c, g_TkMenuSummonSeqScene0);
    seq_stop(c, g_TkMenuSummonSeqScene11);
    seq_stop(c, g_TkMenuSummonSeqScene15);
    seq_stop(c, g_TkMenuSummonSeqScene16);
}

pub fn menu_summon_remove_nop(_c: &mut Ctx) {}

pub fn menu_summon_cmd_window_ctrl(c: &mut Ctx, o: u32) {
    let pad = call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    call::<()>(c, F_TkMenuWindowStepFade, &[o.into()]);
    call::<()>(c, F_Menu_CursorEase, &[1i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into()]);
    let state = o + task::STATE;
    let s0 = c.int(state);
    let mut s = s0;
    if s == 0 {
        call::<i32>(c, F_TkMenuRefreshSubCmdHelp, &[]);
        c.set_u16(o + task::OPEN_STEP, 0x155);
        c.set_int(state, 1);
        s = 1;
    }
    if s == 1 {
        if c.i16(o + task::OPEN_RATIO) as i32 >= 0x1000 && call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]) != 0 {
            c.set_int(state, 2);
        }
        s = 2;
    }
    match s {
        2 => c.set_int(state, 3),
        3 => {
            if (trg & 0x20) != 0 {
                let check = c.word(o + task::CONTROL_CHECK);
                if check != 0 {
                    let sel = c.i16(o + task::SELECTION) as i32;
                    let step = c.i8(o + task::SELECTION_STEP) as i32;
                    let r = call::<i32>(c, check, &[o.into(), sel.into(), step.into()]);
                    if r == 0 {
                        play_se(c, 0x8000_0003);
                        return;
                    }
                }
                c.set_int(state, 4);
            } else if (trg & 0x40) != 0 {
                c.set_int(state, 6);
            } else if call::<i32>(c, F_TkMenuGetSummonListMax, &[]) >= 2 {
                if (rep & 0x1000) != 0 || ((rep & 4) != 0 && pad == 4) {
                    play_se(c, 0x8000_0001);
                    call::<()>(c, F_TkMenuSetPrevSummon, &[]);
                    return;
                } else if (rep & 0x4000) != 0 || ((rep & 8) != 0 && pad == 8) {
                    play_se(c, 0x8000_0001);
                    call::<()>(c, F_TkMenuSetNextSummon, &[]);
                    return;
                }
            }
        }
        4 => {
            c.set_u8(o + task::SELECTION_STEP, 1);
            c.set_u16(o + task::OPEN_STEP, (-0x155i32) as u16);
            c.set_int(state, 5);
        }
        6 => {
            c.set_u8(o + task::SELECTION_STEP, (-2i32) as u8);
            c.set_u16(o + task::OPEN_STEP, (-0x155i32) as u16);
            c.set_int(state, 7);
        }
        _ => {}
    }
}

pub fn tk_mn2_draw_cross_summon_battle_count_plate(c: &mut Ctx, x: i32, y: i32, id: i32) {
    let p = call::<u32>(c, F_MsGetSavePlayerPtr, &[id.into()]);
    with_stack(c, flag_rec::SIZE, |c, bx| {
        for k in 0..6u32 {
            let v = c.word(g_TkMn2SummonBattleCountPlate + 4 * k);
            c.set_word(bx + 4 * k, v);
        }
        let px = (c.i16(g_TkMn2SummonCountPlatePos) as i32).wrapping_add(x);
        let py = (c.i16(g_TkMn2SummonCountPlatePos + 2) as i32).wrapping_add(y);
        c.set_u16(bx + flag_rec::RECT0, px as u16);
        c.set_u16(bx + flag_rec::RECT1, py as u16);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[bx.into()]);
        let dx = (c.i16(g_TkMn2SummonCountPosA) as i32).wrapping_add(c.i16(bx + flag_rec::RECT0) as i32);
        let dy = (c.i16(g_TkMn2SummonCountPosA + 2) as i32).wrapping_add(c.i16(bx + flag_rec::RECT1) as i32);
        let mes = status_mes(c, 0x18);
        call::<()>(c, F_TkMn2DrawMesL, &[dx.into(), dy.into(), mes.into(), 0x53i32.into()]);
        let dx2 = (c.i16(g_TkMn2SummonCountPosB) as i32).wrapping_add(c.i16(bx + flag_rec::RECT0) as i32);
        let dy2 = (c.i16(g_TkMn2SummonCountPosB + 2) as i32).wrapping_add(c.i16(bx + flag_rec::RECT1) as i32);
        let recovery = c.u8(p + party::RECOVERY_BATTLES) as i32;
        call::<()>(c, F_TkMn2SetMacroParam, &[4i32.into(), 1i32.into(), recovery.into()]);
        let mes2 = status_mes(c, 0x19);
        call::<()>(c, F_TkMn2DrawMesExtL, &[dx2.into(), dy2.into(), mes2.into(), 0i32.into()]);
    });
}

pub fn tk_mn2_draw_summon_plate_check_hp(c: &mut Ctx, x: i32, y: i32, id: i32) {
    let hp = call::<i32>(c, F_TkMenuGetHP, &[id.into()]);
    let mut st = call::<i32>(c, F_MenuPlayer_DamageClass, &[id.into()]);
    let mut flag = 0;
    let sub = c.word(g_TkMenuSubCmdWindow0);
    if sub != 0 {
        let idx = c.i16(sub + task::SELECTION) as i32 as u32;
        if c.u8(g_TkMenuSummonCmdKinds.wrapping_add(idx)) == 1 && id >= 14 {
            st = 1;
            flag = 1;
        }
    }
    if hp > 0 {
        call::<()>(c, F_TkMn2DrawChrHpMpPlate, &[x.into(), y.into(), id.into(), st.into()]);
    } else {
        let mode = if flag != 0 { st } else { 0x53 };
        call::<()>(c, F_TkMn2DrawChrNamePlate, &[x.into(), y.into(), id.into(), mode.into()]);
        tk_mn2_draw_cross_summon_battle_count_plate(c, x, y, id);
    }
}

pub fn menu_summon_draw_list(c: &mut Ctx, v: i32, _a: i32, b: i32) {
    let mut i = 0;
    let max = call::<i32>(c, F_TkMenuGetSummonListMax, &[]);
    let x = (c.i16(g_TkMenuSummonListPos) as i32).wrapping_add(v);
    let mut y = c.i16(g_TkMenuSummonListPos + 2) as i32;
    while i < max {
        let summon = call::<u8>(c, F_TkMenuGetSummonFromIndex, &[i.into()]);
        tk_mn2_draw_summon_plate_check_hp(c, x, y, summon as i32);
        let cur = call::<i32>(c, F_TkMenuGetCurrentSummonPos, &[]);
        if i == cur {
            let cx = x.wrapping_add(c.i16(g_TkMenuSummonListCursorPos) as i32);
            let cy = y.wrapping_add(c.i16(g_TkMenuSummonListCursorPos + 2) as i32);
            if b >= 0 {
                call::<()>(c, F_TkMn2DrawHandCursor, &[cx.into(), cy.into(), 0i32.into()]);
            } else if b == -1 {
                call::<()>(c, F_TkMn2DrawHandCursor, &[cx.into(), cy.into(), 1i32.into()]);
            }
        }
        let row_off = c.int(g_TkMenuSummonListRowOffsetY);
        y = y.wrapping_add(row_off);
        i += 1;
    }
}

pub fn menu_summon_window_draw(c: &mut Ctx, t: u32) {
    let _ = current_summon(c);
    let open_ratio = c.i16(t + task::OPEN_RATIO) as i32;
    let open_step = c.i16(t + task::OPEN_STEP) as i32;
    let eased = call::<i32>(c, F_MenuMn2_Ease, &[open_ratio.into(), open_step.into()]);
    let mut v = eased.wrapping_mul(0x180) / 4096;
    if (c.i16(t + task::OPEN_STEP) as i32) < 0 {
        v = 0;
    }
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    call::<i32>(c, F_TkMn2TransFaceTex, &[1i32.into()]);
    let ox = c.i16(g_TkMn2FaceSlideOfs) as i32;
    let oy = c.i16(g_TkMn2FaceSlideOfs + 2) as i32;
    call::<()>(c, F_MenuSummon_DrawFaceSlide, &[ox.into(), oy.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into()]);
    let sel_step = c.i8(t + task::SELECTION_STEP) as i32;
    menu_summon_draw_list(c, v, 0, sel_step);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_summon_window_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_summon_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_summon_cmd_selection_check(c: &mut Ctx, _window: u32, _index: i32, _action: i32) -> i32 {
    let mut k: u8 = 0;
    let sub = c.word(g_TkMenuSubCmdWindow0);
    if sub != 0 {
        let idx = c.i16(sub + task::SELECTION) as i32 as u32;
        k = c.u8(g_TkMenuSummonCmdKinds.wrapping_add(idx));
    }
    let r = current_summon(c);
    let mut ret = 1;
    if k == 1 && r >= 14 {
        ret = 0;
    }
    ret
}

pub fn menu_summon_open_window(c: &mut Ctx) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(t + task::ON_REGISTER, F_MenuSummon_WindowInitNop);
    c.set_word(g_TkMenuSummonWindow, t);
    c.set_word(t + task::UPDATE, F_MenuSummon_CmdWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuSummon_WindowDraw);
    c.set_word(t + task::CAN_CLOSE, F_MenuSummon_WindowCanClose);
    c.set_word(t + task::CONTROL_CHECK, F_MenuSummon_CmdSelectionCheck);
    c.set_u16(t + task::OPEN_STEP, 0x155);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    seq_start(c, g_TkMenuSummonSeqScene0);
    seq_start(c, g_TkMenuSummonSeqScene15);
}

pub fn menu_summon_restart_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuSummonWindow);
    if w != 0 {
        let cnt = c.int(g_TkMenuSummonCmdCount);
        c.set_int(w + task::STATE, if cnt >= 2 { 2 } else { 0 });
        c.set_u8(w + task::SELECTION_STEP, 0);
        call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    }
}

pub fn tk_menu_summon_close_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuSummonWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuSummonWindow, 0);
    }
}

game! {
    F_TkMenuSummonLoadLayout => tk_menu_summon_load_layout();
    F_MenuSummon_StatusWindowCtrl => menu_summon_status_window_ctrl(u32);
    F_MenuSummon_StatusWindowDraw => menu_summon_status_window_draw();
    F_MenuSummon_StatusWindowCanClose => menu_summon_status_window_can_close() -> i32;
    F_MenuSummon_OpenStatusWindow => menu_summon_open_status_window();
    F_MenuSummon_CloseStatusWindow => menu_summon_close_status_window();
    F_MenuSummon_DrawGrowItemRow => menu_summon_draw_grow_item_row(u32, i32, i32, i32, i32);
    F_MenuSummon_DrawGrowItemRows => menu_summon_draw_grow_item_rows(u32, i32, i32, i32, i32);
    F_MenuSummon_DrawGrowCursor => menu_summon_draw_grow_cursor(u32, i32, i32);
    F_MenuSummon_GrowWindowDraw => menu_summon_grow_window_draw(u32);
    F_MenuSummon_GrowSelectionFilled => menu_summon_grow_selection_filled(u32) -> i32;
    F_MenuSummon_GrowWindowCanClose => menu_summon_grow_window_can_close(u32) -> i32;
    F_MenuSummon_GrowWindowCtrl => menu_summon_grow_window_ctrl(u32);
    F_MenuSummon_GrowWindowInit => menu_summon_grow_window_init(u32);
    F_TkMn2OpenSummonGrowWindow => tk_mn2_open_summon_grow_window() -> u32;
    F_TkMn2RestartSummonGrowWindow => tk_mn2_restart_summon_grow_window();
    F_TkMn2CloseSummonGrowWindow => tk_mn2_close_summon_grow_window();
    F_MenuSummon_WindowCtrl => menu_summon_window_ctrl(u32);
    F_MenuSummon_GetStat => menu_summon_get_stat(u32, u32, i32) -> i32;
    F_MenuSummon_DrawGrowRow => menu_summon_draw_grow_row(u32, i32, i32, i32, i32);
    F_MenuSummon_DrawGrowRows => menu_summon_draw_grow_rows(u32, i32, i32, i32, i32);
    F_MenuSummon_SetStat => menu_summon_set_stat(u32, u32, i32, i32);
    F_MenuSummon_GrowEntry => menu_summon_grow_entry(i32) -> u32;
    F_Math_Clamp1To99 => math_clamp1_to_99(i32) -> i32;
    F_MenuSummon_GrowStat => menu_summon_grow_stat(i32, i32);
    F_MenuSummon_GrowInfo => menu_summon_grow_info(i32, i32, u32, u32) -> i32;
    F_MenuSummon_RefreshGrowMasks => menu_summon_refresh_grow_masks(i32);
    F_MenuSummon_Window2Draw => menu_summon_window2_draw(u32);
    F_MenuSummon_Window2InitNop => menu_summon_window2_init_nop(u32);
    F_MenuSummon_Window2CanClose => menu_summon_window2_can_close(u32) -> i32;
    F_MenuSummon_Window2SelectionCheck => menu_summon_window2_selection_check(u32, i32, i32) -> i32;
    F_MenuSummon_OpenWindow2 => menu_summon_open_window2() -> u32;
    F_TkMenuSummonCloseWindow2 => tk_menu_summon_close_window2();
    F_MenuSummon_RestartWindow2 => menu_summon_restart_window2();
    F_TkMenuCtrlSummon => tk_menu_ctrl_summon(u32);
    F_MenuSummon_DrawNop => menu_summon_draw_nop();
    F_MenuSummon_InitScene => menu_summon_init_scene();
    F_MenuSummon_SubCmdSelectionCheck => menu_summon_sub_cmd_selection_check(u32, i32, i32) -> i32;
    F_MenuSummon_Open => menu_summon_open(u32);
    F_MenuSummon_CloseAll => menu_summon_close_all();
    F_MenuSummon_RemoveNop => menu_summon_remove_nop();
    F_MenuSummon_CmdWindowCtrl => menu_summon_cmd_window_ctrl(u32);
    F_TkMn2DrawCrossSummonBattleCountPlate => tk_mn2_draw_cross_summon_battle_count_plate(i32, i32, i32);
    F_TkMn2DrawSummonPlateCheckHP => tk_mn2_draw_summon_plate_check_hp(i32, i32, i32);
    F_MenuSummon_DrawList => menu_summon_draw_list(i32, i32, i32);
    F_MenuSummon_WindowDraw => menu_summon_window_draw(u32);
    F_MenuSummon_WindowInitNop => menu_summon_window_init_nop(u32);
    F_MenuSummon_WindowCanClose => menu_summon_window_can_close(u32) -> i32;
    F_MenuSummon_CmdSelectionCheck => menu_summon_cmd_selection_check(u32, i32, i32) -> i32;
    F_MenuSummon_OpenWindow => menu_summon_open_window();
    F_MenuSummon_RestartWindow => menu_summon_restart_window();
    F_TkMenuSummonCloseWindow => tk_menu_summon_close_window();
}
