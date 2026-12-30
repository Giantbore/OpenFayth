//! Battle command windows of the TO module: init, control and draw of the battle menu, command and target
//! selection, pad handling of the windows, and the cursor memory.
use crate::prelude::*;

/// Offsets in `BattleMenuWindow` (0xcc bytes each, the array `g_TOBtlMenuWindowStack`).
mod win {
    pub const SIZE: u32 = 0xcc;
    pub const STATE: u32 = 0x01;
    pub const IS_TARGET: u32 = 0x02;
    pub const KIND: u32 = 0x06;
    pub const OWNER: u32 = 0x08;
    pub const SELECTION_COUNT: u32 = 0x0a;
    pub const SELECTION_INDEX: u32 = 0x0b;
    pub const COMMAND_ID: u32 = 0x0c;
    pub const SELECTED_ROWS: u32 = 0x0e;
    pub const SELECTED_ITEMS: u32 = 0x16;
    pub const H1E: u32 = 0x1e;
    pub const ITEMS: u32 = 0x20;
    pub const COUNT: u32 = 0x24;
    pub const NFIELDS: u32 = 0x28;
    pub const FIELDS: u32 = 0x2c;
    pub const COLS: u32 = 0x38;
    pub const ROWS: u32 = 0x3a;
    pub const TOP: u32 = 0x40;
    pub const CURSOR: u32 = 0x42;
    pub const H44: u32 = 0x44;
    pub const COL_WIDTH: u32 = 0x62;
    pub const H64: u32 = 0x64;
    pub const NAME_WIDTH: u32 = 0x66;
    pub const DRAW: u32 = 0x78;
    pub const RENDER: u32 = 0x80;
    pub const INITIALIZE: u32 = 0x84;
    pub const OPEN: u32 = 0x88;
    pub const UPDATE: u32 = 0x8c;
    pub const CLOSE: u32 = 0x90;
    pub const H94: u32 = 0x94;
    pub const H96: u32 = 0x96;
    pub const NLABELS: u32 = 0xa0;
    pub const LABEL: u32 = 0xa4;
    pub const TARGET_MASK: u32 = 0xc8;
}

/// Offsets in `BattleCursorSave` (0x24 bytes; the table is `g_TOBtlCursorSaveTable[18][10]`).
mod save {
    pub const SIZE: u32 = 0x24;
    pub const SELECTED_ITEMS: u32 = 0x0c;
    pub const COMMAND_ID: u32 = 0x14;
    pub const TARGET_MASK: u32 = 0x1c;
}

/// Offsets in `BattleCommand` (`g_TOBtlPendingCommand`) and its `BattleAction` elements.
mod pending {
    pub const SIZE: u32 = 0x48;
    pub const ID: u32 = 0x00;
    pub const ACTION_COUNT: u32 = 0x03;
    pub const ACTIONS: u32 = 0x08;
    pub const ACTION_SIZE: u32 = 0x10;
    pub const COMMAND_IDS: u32 = 0x00;
    pub const TARGETS: u32 = 0x08;
}

/// Offsets in `BattleTargetSelection` (`toTarget`).
mod tgt {
    pub const SIZE: u32 = 0x134;
    pub const PARTICIPANT_MASK: u32 = 0x0c;
    pub const GROUP_MODE: u32 = 0x10;
    pub const CURSOR_MASK: u32 = 0x84;
    pub const EVENT0_MASK: u32 = 0x8c;
    pub const ALIVE_MASK: u32 = 0x98;
    pub const SELECTED_MASK: u32 = 0xa8;
    pub const ALLY_COUNT: u32 = 0xac;
    pub const ALLY_GROUPS: u32 = 0xb0;
    pub const SELECTED_ID: u32 = 0x124;
    pub const GROUP_COUNT: u32 = 0x126;
    pub const ACTIVE_GROUPS: u32 = 0x128;
    pub const CURSOR: u32 = 0x12c;
    pub const CAN_SWITCH_SIDE: u32 = 0x12e;
    pub const SIDE: u32 = 0x130;
}

/// Offsets in `PadBlock` (`toPad`).
mod pad {
    pub const HOLD: u32 = 0x12;
    pub const TRIGGER: u32 = 0x14;
    pub const REPEAT: u32 = 0x16;
}

/// Offsets in `BattleActionData`, as returned by `MsGetComData`.
mod action_data {
    pub const NAME_OFFSET: u32 = 0x00;
    pub const MENU_FLAGS: u32 = 0x16;
    pub const SUBMENU: u32 = 0x17;
    pub const TARGETING: u32 = 0x1a;
}

/// Offsets in `U3Rect`.
mod rect {
    pub const X0: u32 = 0;
    pub const Y0: u32 = 2;
    pub const X1: u32 = 4;
    pub const Y1: u32 = 6;
}

/// Data named after its address in the decompilation (D_xxxxxxxx).
const D_00690678: u32 = 0x0069_0678;
const D_00690698: u32 = 0x0069_0698;
const D_00692040: u32 = 0x0069_2040;
const D_003249A8: u32 = 0x0032_49a8;

/// Bytes of a `BattleCursorSave` row: 10 entries.
const SAVE_ROW: u32 = 10 * save::SIZE;

/// Element `idx` of an array of `size`-byte elements at `base` (C indexing; `idx` may be negative).
fn elem(base: u32, idx: i32, size: u32) -> u32 {
    base.wrapping_add((idx as u32).wrapping_mul(size))
}

/// `&g_TOBtlMenuWindowStack[i]`.
fn menu(i: i32) -> u32 {
    elem(g_TOBtlMenuWindowStack, i, win::SIZE)
}

/// `&g_TOBtlCursorSaveTable[i][j]`.
fn cursor_save(i: u32, j: u32) -> u32 {
    g_TOBtlCursorSaveTable + i * SAVE_ROW + j * save::SIZE
}

/// `&g_TOBtlPendingCommand.actions[n]`.
fn action(n: i32) -> u32 {
    elem(g_TOBtlPendingCommand + pending::ACTIONS, n, pending::ACTION_SIZE)
}

/// `&w->selectedItems[idx]`.
fn sel_items(w: u32, idx: i32) -> u32 {
    elem(w + win::SELECTED_ITEMS, idx, 2)
}

/// `&w->selectedRows[idx]`.
fn sel_rows(w: u32, idx: i32) -> u32 {
    elem(w + win::SELECTED_ROWS, idx, 2)
}

/// `w->items[idx]` (s16).
fn item_at(c: &Ctx, w: u32, idx: i32) -> i32 {
    c.i16(elem(c.word(w + win::ITEMS), idx, 2)) as i32
}

fn rd16(c: &Ctx, p: u32) -> i32 {
    c.i16(p) as i32
}

fn rdu16(c: &Ctx, p: u32) -> i32 {
    c.u16(p) as i32
}

fn rdu8(c: &Ctx, p: u32) -> i32 {
    c.u8(p) as i32
}

fn rd8s(c: &Ctx, p: u32) -> i32 {
    c.i8(p) as i32
}

fn rd32(c: &Ctx, p: u32) -> i32 {
    c.int(p)
}

fn wr16(c: &mut Ctx, p: u32, v: i32) {
    c.set_u16(p, v as u16)
}

fn wr8(c: &mut Ctx, p: u32, v: i32) {
    c.set_u8(p, v as u8)
}

fn wr32(c: &mut Ctx, p: u32, v: i32) {
    c.set_int(p, v)
}

/// `g_BtlActionDepth` (s8).
fn depth(c: &Ctx) -> i32 {
    c.i8(g_BtlActionDepth) as i32
}

/// `w->cursor += d` (s16).
fn cur_add(c: &mut Ctx, w: u32, d: i32) {
    let v = rd16(c, w + win::CURSOR) + d;
    wr16(c, w + win::CURSOR, v);
}

/// `w->cursor = v` (s16).
fn cur_set(c: &mut Ctx, w: u32, v: i32) {
    wr16(c, w + win::CURSOR, v);
}

/// memset to zero.
fn zero_bytes(c: &mut Ctx, p: u32, n: u32) {
    for k in 0..n {
        c.set_u8(p + k, 0);
    }
}

/// memcpy between non-overlapping areas.
fn copy_bytes(c: &mut Ctx, dst: u32, src: u32, n: u32) {
    for k in 0..n {
        let v = c.u8(src + k);
        c.set_u8(dst + k, v);
    }
}

/// Calls a game function without arguments and without result.
fn run(c: &mut Ctx, f: u32) {
    call::<()>(c, f, &[]);
}

/// `SndPlayClick(n)`.
fn click(c: &mut Ctx, n: u32) {
    call::<()>(c, F_SndPlayClick, &[n.into()]);
}

/// `MsBattleGetStatus()` (s8).
fn battle_status(c: &mut Ctx) -> i8 {
    call::<i32>(c, F_MsBattleGetStatus, &[]) as i8
}

/// `1 << n` (int).
fn bit(n: i32) -> i32 {
    1i32.wrapping_shl(n as u32)
}

/// C integer division. The game never divides by zero (the compiler checks it), so 0 is used for that case.
fn div(a: i32, b: i32) -> i32 {
    if b == 0 {
        0
    } else {
        a.wrapping_div(b)
    }
}

/// `v > max ? max : v >= 0 ? v : 0`.
fn clamp_to(v: i32, max: i32) -> i32 {
    if v > max {
        max
    } else if v >= 0 {
        v
    } else {
        0
    }
}

/// `MsGetComData(id, &base)`: the command data and its text base.
fn com_data(c: &mut Ctx, id: i32) -> (u32, u32) {
    with_stack(c, 4, |c, slot| {
        let com = call::<u32>(c, F_MsGetComData, &[id.into(), slot.into()]);
        (com, c.word(slot))
    })
}

/// `w->state++` (s8).
fn bump_state(c: &mut Ctx, w: u32) {
    let s = c.i8(w + win::STATE);
    c.set_u8(w + win::STATE, s.wrapping_add(1) as u8);
}

/// TOBtlInit: clears the cursor memory flags and the saved cursor table.
pub fn to_btl_init(c: &mut Ctx) {
    for i in 0..18 {
        c.set_u8(g_TOBtlCursorMemorySetFlags + i, 0);
    }
    for i in 0..18u32 {
        for j in 0..10u32 {
            let e = cursor_save(i, j);
            zero_bytes(c, e, save::SIZE);
            for k in 0..4u32 {
                c.set_u16(e + save::SELECTED_ITEMS + k * 2, 0xFF);
            }
            c.set_u16(e + save::COMMAND_ID, 0xFF);
        }
    }
}

/// TOInitBtlWindow: prepares the battle window and all its sub-windows.
pub fn to_init_btl_window(c: &mut Ctx) {
    run(c, F_TOInitPadData);
    wr32(c, g_TOBtlWindowActive, 1);
    wr32(c, g_TOBtlTwoSelectMode, 0);
    run(c, F_TOBtlInitActiveChrCursor);
    call::<()>(
        c,
        F_TOSeqGetNum,
        &[2i32.into(), g_TOBtlWindowSeqDumm79.into(), g_TOBtlWindowMinWidth.into()],
    );
    call::<()>(c, F_TOSetExeMessageWindowArea, &[1i32.into()]);
    zero_bytes(c, g_TOBtlMenuWindowStack, 0x660);
    zero_bytes(c, toTarget, tgt::SIZE);
    for i in 0..18u32 {
        for j in 0..10u32 {
            wr32(c, cursor_save(i, j) + save::TARGET_MASK, 0);
        }
    }
    c.set_u16(g_TOBtlActiveChrIdx, 0xFF);
    c.set_u8(g_TOBtlStatusWinDisp, 1);
    wr32(c, g_TOBtlActiveChrMask, 0);
    c.set_u16(g_TOBtlDamageGlyphCount, 0);
    run(c, F_TOBtlInitChrNum);
    run(c, F_TOBtlInitStatusWin);
    run(c, F_TOBtlInitEnemyLimit);
    run(c, F_TOBtlInitInfoWin);
    run(c, F_TOBtlInitInfoWinMes);
    run(c, F_TOBtlClearHelpText);
    call::<()>(c, F_TOBtlInitSimpleHelpMes, &[0i32.into()]);
    call::<()>(c, F_TOBtlInitSimpleHelpMes, &[1i32.into()]);
    run(c, F_TOBtlInitLimitTimer);
    run(c, F_TOBtlResetCursorQueue);
    call::<()>(c, F_TOSeqInitAllScene, &[2i32.into()]);
}

/// TOControlBtlWindow: one frame of the battle window (sub-windows state machine and commands).
pub fn to_control_btl_window(c: &mut Ctx) {
    call::<()>(c, F_TOSeqCtrl, &[2i32.into()]);
    run(c, F_TOBtlLoadTargetLists);
    call::<()>(c, F_TOBtlCtrlSimpleHelpMesNop, &[0i32.into()]);
    call::<()>(c, F_TOBtlCtrlSimpleHelpMesNop, &[1i32.into()]);
    run(c, F_TOBtlCtrlStatusWin);
    run(c, F_TOBtlCtrlEnemyLimit);
    run(c, F_TOBtlCtrlLibraWindow);
    run(c, F_TOBtlCtrlLimitTimer);
    run(c, F_TOBtlCtrlAuronLimitWindow);
    run(c, F_TOBtlCtrlTidusLimitWindow);
    run(c, F_TOBtlCtrlLuluLimitWindow);
    if battle_status(c) == 1 && rd32(c, g_TOBtlActiveChrMask) != 0 {
        run(c, F_TOBtlCtrlActiveChrCursor);
        run(c, F_TOBtlResetCursorQueue);
        for i in 0..8 {
            let r = menu(i);
            match c.i8(r + win::STATE) {
                0 => {}
                2 => {
                    let f = c.word(r + win::INITIALIZE);
                    if f != 0 {
                        call::<i32>(c, f, &[r.into()]);
                    }
                    bump_state(c, r);
                }
                3 => {
                    let f = c.word(r + win::OPEN);
                    if call::<i32>(c, f, &[r.into()]) == 1 {
                        bump_state(c, r);
                    }
                }
                4 => {
                    let f = c.word(r + win::UPDATE);
                    call::<i32>(c, f, &[r.into()]);
                }
                1 | 5 => bump_state(c, r),
                6 => {
                    let f = c.word(r + win::CLOSE);
                    if call::<i32>(c, f, &[r.into()]) == 1 {
                        c.set_u8(r + win::STATE, 0);
                    }
                }
                _ => {}
            }
        }
        run(c, F_TOBtlCtrlHelpWin);
        run(c, F_TOBtlCtrlInfoWin);
        run(c, F_TOBtlCtrlInfoWinMes);
        to_control_ms_set_menu_command(c);
    }
}

/// TODrawBtlWindow: draws the battle window.
pub fn to_draw_btl_window(c: &mut Ctx) {
    if rd32(c, g_TOBtlWindowActive) == 0 {
        return;
    }
    run(c, F_MsBattleCursorCalc);
    run(c, F_TOMkpSetEnvBtlWindow);
    call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TOSeqDraw, &[2i32.into(), 0i32.into()]);
    run(c, F_TOBtlDrawDamageValue2);
    call::<()>(c, F_TOBtlDrawSimpleHelpMes, &[0i32.into()]);
    call::<()>(c, F_TOBtlDrawSimpleHelpMes, &[1i32.into()]);
    if battle_status(c) != 2 && battle_status(c) != 1 {
        return;
    }
    if c.i8(g_TOBtlStatusWinDisp) == 1 {
        run(c, F_TOBtlDrawStatusWin);
    }
    run(c, F_TOBtlDrawEnemyLimit);
    run(c, F_TOBtlDrawLibraWindow);
    run(c, F_TOBtlDrawAuronLimitWindow);
    run(c, F_TOBtlDrawTidusLimitWindow);
    run(c, F_TOBtlDrawLuluLimitWindow);
    run(c, F_TOBtlDrawLimitTimer);
    if rd32(c, g_TOBtlActiveChrMask) != 0 {
        let idx = rd16(c, g_TOBtlActiveChrIdx);
        call::<()>(c, F_TOBtlDrawActiveChrCursor, &[idx.into()]);
        let x = rd16(c, g_TOBtlCtbWindowX);
        let y = rd16(c, g_TOBtlCtbWindowY);
        call::<()>(c, F_TOBtlDrawCtbWindow, &[x.into(), y.into()]);
        for i in 0..8 {
            let r = menu(i);
            if c.i8(r + win::STATE) >= 3 {
                let f = c.word(r + win::RENDER);
                if f != 0 {
                    call::<i32>(c, f, &[r.into()]);
                }
            }
        }
        run(c, F_TOBtlDrawHelpWin);
        let sid = rdu16(c, toTarget + tgt::SELECTED_ID);
        call::<()>(c, F_TOBtlDrawInfoWin, &[sid.into(), 0x14i32.into(), 0x46i32.into()]);
        let sid2 = rdu16(c, toTarget + tgt::SELECTED_ID);
        call::<()>(c, F_TOBtlDrawInfoWinMes, &[sid2.into()]);
    }
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TOSeqDraw, &[2i32.into(), 1i32.into()]);
    run(c, F_TOBtlDrawCursorQueue);
}

/// TOClearBtlWindow: closes the battle window.
pub fn to_clear_btl_window(c: &mut Ctx) {
    run(c, F_TOBtlStopLimitTimer);
    run(c, F_TOInitPadData);
    call::<()>(c, F_TOSetExeMessageWindowArea, &[0i32.into()]);
    wr32(c, g_TOBtlWindowActive, 0);
}

/// TOSetBtlActiveChr: makes character `id` the active one and starts its first action.
pub fn to_set_btl_active_chr(c: &mut Ctx, id: i32) {
    if battle_status(c) == 1 && rd32(c, g_TOBtlActiveChrMask) == 0 {
        zero_bytes(c, D_00690678, 0x20);
        wr32(c, D_00690698, 0);
        wr32(c, g_TOBtlTwoSelectMode, 0);
        wr32(c, g_TOBtlGilInputAmount, 0);
        zero_bytes(c, g_TOBtlMenuWindowStack, 0x660);
        c.set_u8(g_BtlActionDepth, 0xFF);
        zero_bytes(c, D_00692040, 8);
        zero_bytes(c, g_TOBtlPendingCommand, pending::SIZE);
        run(c, F_TOBtlInitAnm);
        run(c, F_TOBtlInitCtbWindow);
        run(c, F_TOBtlInitChrNum);
        run(c, F_TOBtlInitStatusWin);
        run(c, F_TOBtlClearHelpText);
        call::<()>(c, F_TOBtlInitSimpleHelpMes, &[0i32.into()]);
        call::<()>(c, F_TOBtlInitSimpleHelpMes, &[1i32.into()]);
        run(c, F_TOBtlInitInfoWin);
        run(c, F_TOBtlInitInfoWinMes);
        run(c, F_TOBtlInitLimitTimer);
        let mask = rd32(c, g_TOBtlActiveChrMask) | bit(id);
        wr32(c, g_TOBtlActiveChrMask, mask);
        wr16(c, g_TOBtlActiveChrIdx, id);
        to_btl_set_next_action(c, id, 0xFE);
    }
}

/// TOBtlSetNextAction: pushes a new command (or target selection) on the window stack.
pub fn to_btl_set_next_action(c: &mut Ctx, id: i32, cmd_arg: i32) -> i32 {
    let mut cmd = cmd_arg;
    let d = depth(c);
    if c.i8(menu(d) + win::IS_TARGET) == 1 {
        if rd16(c, menu(d) + win::H96) >= rd16(c, menu(d) + win::H94) {
            to_btl_finish_command(c);
            return 1;
        }
        cmd = 0x3115;
        copy_bytes(c, g_TOBtlSavedTargetSelection, toTarget, tgt::SIZE);
        if rd32(c, g_TOBtlTwoSelectMode) == 0x10000 {
            let cid = rdu16(c, menu(d) + win::COMMAND_ID);
            let (com, _buf) = com_data(c, cid);
            let owner = rd16(c, menu(d) + win::OWNER);
            let mp = call::<i32>(c, F_MsGetCommandMP, &[owner.into(), com.into()]);
            wr16(c, D_00692040 + 6, mp);
        }
    }

    let res: i32 = match cmd {
        0xFFFE => 0xD,
        0xFFFF => 0xC,
        _ => {
            let r = to_check_btl_command_use(c, id, cmd);
            if r < 0 {
                return 0;
            }
            r
        }
    };

    if res == 0xFF {
        to_btl_finish_command(c);
        return 1;
    }

    let d = depth(c);
    if d >= 0 {
        let sel = rd8s(c, menu(d) + win::SELECTION_INDEX);
        wr8(c, menu(d) + win::STATE, 6);
        c.set_u16(sel_items(menu(d), sel), cmd as u16);
    }
    let nd = (depth(c) as i8).wrapping_add(1);
    c.set_u8(g_BtlActionDepth, nd as u8);
    let d = nd as i32;
    zero_bytes(c, menu(d), win::SIZE);
    c.set_u16(sel_items(menu(d), 0), 0xFF);
    c.set_u16(menu(d) + win::OWNER, id as u16);
    c.set_u16(menu(d) + win::COMMAND_ID, cmd as u16);
    if d == 0 {
        wr16(c, menu(d) + win::H96, 0);
        wr16(c, menu(d) + win::H94, 1);
    } else {
        let prev = menu(d - 1);
        let h94 = rd16(c, prev + win::H94);
        wr16(c, menu(d) + win::H94, h94);
        let h96 = rd16(c, prev + win::H96);
        wr16(c, menu(d) + win::H96, h96);
    }
    wr8(c, menu(d) + win::STATE, 1);
    if res < 0x81 {
        to_btl_set_command(c, d, id, cmd);
    }
    if res == 0xFE {
        to_btl_set_target(c, d, id, cmd);
    }

    if call::<i32>(c, F_MsGetSaveConfigCursorSave, &[]) == 1 {
        let idx = rd16(c, g_TOBtlActiveChrIdx);
        let flag = rd8s(c, elem(g_TOBtlCursorMemorySetFlags, idx, 1));
        let cid = rdu16(c, menu(1) + win::COMMAND_ID);
        if flag == 1 && ((cid + 2) as u16) >= 2 {
            let window = menu(depth(c));
            if rd16(c, window + win::OWNER) < 0x12 {
                call::<()>(c, F_TOBtlSetDefaultCursorPos, &[window.into()]);
            }
        }
    }

    if c.i8(menu(d) + win::IS_TARGET) == 1 {
        if c.word(toTarget + tgt::ALIVE_MASK) == 0xFFFF_FFFF && rd32(c, toTarget + tgt::GROUP_MODE) == 0 {
            let mut i: i32 = 0;
            while i < rd32(c, g_TOBtlAllyCount) {
                let ally = rdu16(c, elem(g_TOBtlAllyIds, i, 2));
                if call::<i32>(c, F_MsGetChrStatDeath, &[ally.into()]) == 1 {
                    let cnt = rd16(c, toTarget + tgt::ALLY_COUNT);
                    wr16(c, toTarget + tgt::GROUP_COUNT, cnt);
                    let ally2 = rdu16(c, elem(g_TOBtlAllyIds, i, 2));
                    wr16(c, toTarget + tgt::SELECTED_ID, ally2);
                    c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
                    wr16(c, toTarget + tgt::SIDE, 0);
                    wr16(c, toTarget + tgt::CURSOR, i);
                    let m = rd32(c, toTarget + tgt::ALLY_GROUPS + (i as u32) * 4);
                    wr32(c, toTarget + tgt::SELECTED_MASK, m);
                    break;
                }
                i += 1;
            }
        }
    }
    1
}

/// TOBtlSetPrevAction: pops the last command of the window stack.
pub fn to_btl_set_prev_action(c: &mut Ctx) -> i32 {
    let d = depth(c);
    if d <= 0 {
        return 0;
    }
    let rec = menu(d);
    wr8(c, rec + win::STATE, 5);
    let owner = rd16(c, g_TOBtlActiveChrIdx);
    wr16(c, rec + win::OWNER, owner);
    c.set_u16(sel_items(rec, 0), 0xFF);
    if rdu16(c, rec + win::COMMAND_ID) == 0x311E {
        wr32(c, g_TOBtlTwoSelectMode, 0);
    }
    if rdu16(c, rec + win::COMMAND_ID) == 0x3029 {
        wr32(c, g_TOBtlTwoSelectMode, 0);
    }
    if c.i8(rec + win::IS_TARGET) == 1 {
        let h96 = rd16(c, menu(d - 1) + win::H96);
        wr16(c, rec + win::H96, h96);
    }
    let nd = (d as i8).wrapping_sub(1);
    c.set_u8(g_BtlActionDepth, nd as u8);
    let prev = menu(nd as i32);
    wr8(c, prev + win::STATE, 2);
    let si = rd8s(c, prev + win::SELECTION_INDEX);
    let sc = rd8s(c, prev + win::SELECTION_COUNT);
    if si >= sc && si > 0 {
        wr8(c, prev + win::SELECTION_INDEX, si - 1);
    }
    if c.i8(menu(nd as i32) + win::IS_TARGET) == 1 {
        copy_bytes(c, toTarget, g_TOBtlSavedTargetSelection, tgt::SIZE);
        c.set_u16(D_00692040 + 6, 0);
    }
    1
}

/// TOClearBtlActiveChr: no character is active any more.
pub fn to_clear_btl_active_chr(c: &mut Ctx, _unused: i32) {
    wr32(c, g_TOBtlActiveChrMask, 0);
    zero_bytes(c, D_00690678, 0x20);
    wr32(c, D_00690698, 0);
}

/// TOControlMsSetMenuCommand: builds the pending command from the window stack and sends it.
pub fn to_control_ms_set_menu_command(c: &mut Ctx) {
    for i in 0..3 {
        let a = action(i);
        c.set_u16(a + pending::COMMAND_IDS, 0xFF);
        c.set_u16(a + pending::COMMAND_IDS + 2, 0xFF);
        wr32(c, a + pending::TARGETS, 0);
    }
    let mut cnt: i32 = 0;
    let mut sub: i32 = 0;
    let last = depth(c);
    for i in 0..=last {
        let h = rdu16(c, sel_items(menu(i), 0));
        if h == 0xFFFF || h == 0xFFFE {
            continue;
        }
        if c.i8(menu(i) + win::IS_TARGET) == 0 {
            if sub >= 2 {
                let v = c.u16(action(cnt) + pending::COMMAND_IDS + 2);
                c.set_u16(action(cnt) + pending::COMMAND_IDS, v);
                sub -= 1;
            }
            c.set_u16(action(cnt) + pending::COMMAND_IDS + (sub as u32) * 2, h as u16);
            sub += 1;
        } else {
            let tm = rd32(c, menu(i) + win::TARGET_MASK);
            wr32(c, action(cnt) + pending::TARGETS, tm);
            cnt += 1;
            sub = 0;
        }
    }
    if rd32(c, g_TOBtlTwoSelectMode) == 0x100 {
        c.set_u16(action(0) + pending::COMMAND_IDS, 0x311E);
        let v1 = rdu16(c, sel_items(menu(2), 0));
        c.set_u16(action(0) + pending::COMMAND_IDS + 2, v1 as u16);
        let v2 = rdu16(c, sel_items(menu(2), 1));
        c.set_u16(action(1) + pending::COMMAND_IDS, v2 as u16);
        cnt = 2;
    }
    if cnt == 0 {
        cnt = 1;
    }
    let owner = rd16(c, menu(0) + win::OWNER);
    c.set_u8(g_TOBtlPendingCommand + pending::ID, owner as u8);
    c.set_u8(g_TOBtlPendingCommand + pending::ACTION_COUNT, cnt as u8);
    call::<()>(c, F_MsSetMenuCommand, &[g_TOBtlPendingCommand.into()]);
    let d = depth(c);
    let mask: i32 = if c.i8(menu(d) + win::IS_TARGET) == 0 {
        bit(rd16(c, menu(d) + win::OWNER))
    } else {
        rd32(c, toTarget + tgt::SELECTED_MASK)
    };
    let second = rdu16(c, action(0) + pending::COMMAND_IDS + 2);
    if second == 0xFF {
        let a = rd16(c, action(0) + pending::COMMAND_IDS);
        call::<()>(c, F_TOBtlCtrlCtbWindow, &[a.into(), mask.into()]);
    } else {
        let a = rd16(c, action(0) + pending::COMMAND_IDS + 2);
        call::<()>(c, F_TOBtlCtrlCtbWindow, &[a.into(), mask.into()]);
    }
}

/// TOBtlFinishCommand: sends the pending command and leaves the active character.
pub fn to_btl_finish_command(c: &mut Ctx) {
    to_control_ms_set_menu_command(c);
    let gil = rd32(c, g_TOBtlGilInputAmount);
    call::<i32>(c, F_MsSetBtlCommand, &[g_TOBtlPendingCommand.into(), gil.into(), 0i32.into()]);
    if call::<i32>(c, F_MsGetSaveConfigCursorSave, &[]) == 1 && c.u8(g_TOBtlPendingCommand + pending::ID) < 0x12 {
        run(c, F_TOBtlMemoryCursorPos);
    }
    run(c, F_TOBtlCloseHelpWin);
    let idx = rd16(c, g_TOBtlActiveChrIdx);
    to_clear_btl_active_chr(c, idx);
    call::<()>(c, F_TOSeqInitAllScene, &[2i32.into()]);
    c.set_u16(g_TOBtlActiveChrIdx, 0xFF);
}

/// TOMakeClampedRect: sets a rectangle from a corner and a size, clamped to the screen (512 x 416).
pub fn to_make_clamped_rect(c: &mut Ctx, r: u32, x: i32, y: i32, w: i32, h: i32) {
    wr16(c, r + rect::X1, x.wrapping_add(w));
    wr16(c, r + rect::X0, x);
    wr16(c, r + rect::Y0, y);
    wr16(c, r + rect::Y1, y.wrapping_add(h));
    let v = clamp_to(rd16(c, r + rect::X0), 0x1FF);
    wr16(c, r + rect::X0, v);
    let v = clamp_to(rd16(c, r + rect::Y0), 0x19F);
    wr16(c, r + rect::Y0, v);
    let v = clamp_to(rd16(c, r + rect::X1), 0x1FF);
    wr16(c, r + rect::X1, v);
    let v = clamp_to(rd16(c, r + rect::Y1), 0x19F);
    wr16(c, r + rect::Y1, v);
}

pub fn func_002156b0(c: &mut Ctx, v: i16) {
    c.set_u16(D_003249A8, v as u16);
}

/// TOBtlSetStatusWinDisp: shows or hides the status window (value 1 shows it).
pub fn to_btl_set_status_win_disp(c: &mut Ctx, v: i8) {
    c.set_u8(g_TOBtlStatusWinDisp, v as u8);
}

/// TOCheckBtlCommandUse: 0 when the item needs no target, -1/-2/-3/-4 when it cannot be used,
/// the submenu number, 0xFE (target needed) or 0xFF (use at once).
pub fn to_check_btl_command_use(c: &mut Ctx, owner: i32, item: i32) -> i32 {
    if item == 0xFE {
        return 0;
    }
    if item == 0xFF {
        return -2;
    }
    with_stack(c, 8, |c, out| {
        let cmd = call::<u32>(c, F_MsGetComData, &[item.into(), out.into()]);
        if call::<i32>(c, F_MsGetCommandUse, &[owner.into(), item.into()]) == 1 {
            return -1;
        }
        let reserved = rdu16(c, g_TOBtlReservedMp);
        if call::<i32>(c, F_MsCheckUseCommand, &[owner.into(), cmd.into(), reserved.into()]) == -1 {
            return -2;
        }
        let kind = rdu8(c, cmd + action_data::MENU_FLAGS) & 0xF8;
        if kind == 8 || kind == 16 {
            let submenu = rdu8(c, cmd + action_data::SUBMENU);
            get_save_window(c, owner, submenu, out + 4);
            if rd32(c, out + 4) == 0 {
                return if kind != 8 { -3 } else { -4 };
            }
            return rdu8(c, cmd + action_data::SUBMENU);
        }
        if rdu16(c, cmd + action_data::TARGETING) & 1 != 0 {
            return 0xFE;
        }
        if rd32(c, g_TOBtlTwoSelectMode) == 0x100 {
            0xFE
        } else {
            0xFF
        }
    })
}

/// TOCheckBtlCommandTarget: fills `toTarget` for the command of `a`/`b`.
pub fn to_check_btl_command_target(c: &mut Ctx, a: i32, b: i32) -> i32 {
    call::<()>(c, F_TOBtlInitTargetWork, &[a.into(), b.into()]);
    call::<i32>(c, F_TOBtlMakeTargetListBit, &[]);
    run(c, F_TOBtlMakeTargetGroupBit);
    run(c, F_TOBtlMakeTargetChrStatusBit);
    run(c, F_TOBtlMakeTargetCommandBit);
    call::<i32>(c, F_TOBtlMakeTargetTargetBit, &[]);
    if rd32(c, g_TOBtlTwoSelectMode) == 0x100 {
        wr16(c, toTarget + tgt::CAN_SWITCH_SIDE, 0);
        wr16(c, toTarget + tgt::SIDE, 0);
        wr16(c, toTarget + tgt::GROUP_COUNT, 1);
        wr32(c, toTarget + tgt::GROUP_MODE, 2);
        c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
        let temp = rd32(c, toTarget + tgt::PARTICIPANT_MASK)
            & (c.word(toTarget + tgt::CURSOR_MASK) as i32)
            & rd32(c, toTarget + tgt::EVENT0_MASK);
        wr16(c, toTarget + tgt::ALLY_COUNT, 1);
        wr16(c, toTarget + tgt::CURSOR, 0);
        wr32(c, toTarget + tgt::ALLY_GROUPS, temp);
        wr32(c, toTarget + tgt::SELECTED_MASK, temp);
        wr16(c, toTarget + tgt::SELECTED_ID, 0xFF);
    }
    1
}

/// TOGetSaveWindow: the item list of a window; `out` receives its count (trailing 0xFF entries removed).
pub fn get_save_window(c: &mut Ctx, id: i32, mode: i32, out: u32) -> u32 {
    with_stack(c, 4, |c, np| {
        wr32(c, np, 0);
        let buf = call::<u32>(c, F_MsGetSaveWindow, &[id.into(), mode.into(), np.into()]);
        let mut n = rd32(c, np);
        match mode {
            6 | 17 | 20 => wr32(c, out, n),
            7 | 15 => {
                while n > 0 && c.u16(buf.wrapping_add((n as u32 - 1).wrapping_mul(2))) == 0xFF {
                    n -= 1;
                }
                wr32(c, out, n);
                if n <= 0 {
                    wr32(c, out, 1);
                }
            }
            _ => {
                while n > 0 && c.u16(buf.wrapping_add((n as u32 - 1).wrapping_mul(2))) == 0xFF {
                    n -= 1;
                }
                wr32(c, out, n);
            }
        }
        buf
    })
}

/// TOBtlSetCommand: sets the kind, selection and items of window `idx` for the command `cmd`.
pub fn to_btl_set_command(c: &mut Ctx, idx: i32, _a1: i32, cmd: i32) {
    let r = menu(idx);
    wr8(c, r + win::IS_TARGET, 0);
    match cmd {
        0xFE => {
            wr8(c, r + win::SELECTION_INDEX, 0);
            wr16(c, r + win::KIND, 0);
            wr8(c, r + win::SELECTION_COUNT, 1);
        }
        0xFFFE => {
            wr16(c, r + win::KIND, 0xD);
            wr8(c, r + win::SELECTION_COUNT, 1);
            wr8(c, r + win::SELECTION_INDEX, 0);
        }
        0xFFFF => {
            wr16(c, r + win::KIND, 0xC);
            wr8(c, r + win::SELECTION_COUNT, 1);
            wr8(c, r + win::SELECTION_INDEX, 0);
        }
        _ => {
            let (com, _buf) = com_data(c, cmd);
            let submenu = rdu8(c, com + action_data::SUBMENU);
            wr16(c, menu(idx) + win::KIND, submenu);
            wr8(c, menu(idx) + win::SELECTION_INDEX, 0);
            wr8(c, menu(idx) + win::SELECTION_COUNT, 1);
            let d = depth(c);
            if rdu16(c, menu(d) + win::COMMAND_ID) == 0x311E {
                wr32(c, g_TOBtlTwoSelectMode, 0x100);
                wr8(c, menu(d) + win::SELECTION_COUNT, 2);
            }
            if rdu16(c, menu(d) + win::COMMAND_ID) == 0x3029 {
                wr32(c, g_TOBtlTwoSelectMode, 0x10000);
                wr16(c, menu(d) + win::H94, 2);
            }
        }
    }
    let r3 = menu(idx);
    let kind = rd16(c, r3 + win::KIND);
    to_btl_set_window_items(c, r3, kind);
    call::<()>(c, F_TOBtlSetWindowLayout, &[r3.into()]);
    call::<()>(c, F_TOBtlSetCallback, &[r3.into()]);
}

/// TOBtlSetTarget: window `i` selects a target for the command `a`/`b`.
pub fn to_btl_set_target(c: &mut Ctx, i: i32, a: i32, b: i32) {
    let r = menu(i);
    wr8(c, r + win::IS_TARGET, 1);
    to_check_btl_command_target(c, a, b);
    let cur = rd16(c, toTarget + tgt::CURSOR);
    wr16(c, r + win::CURSOR, cur);
    let m = rd32(c, toTarget + tgt::SELECTED_MASK);
    wr32(c, r + win::TARGET_MASK, m);
    let h = rd16(c, r + win::H96) + 1;
    wr16(c, r + win::H96, h);
    call::<()>(c, F_TOBtlSetTargetCallback, &[r.into()]);
}

/// TOBtlSetWindowItems: fills the item list of window `o` for the kind `b`.
pub fn to_btl_set_window_items(c: &mut Ctx, o: u32, b: i32) {
    let owner = rd16(c, o + win::OWNER);
    let items = get_save_window(c, owner, b, o + win::COUNT);
    c.set_word(o + win::ITEMS, items);
    c.set_word(o + win::DRAW, F_TOBtlPadScrollNop);
}

/// TOBtlScanCommandWH: measures the widest label and the column width of window `o`.
pub fn to_btl_scan_command_wh(c: &mut Ctx, o: u32) {
    with_stack(c, 16, |c, s| {
        let (w0p, h0p, w1p, h1p, cntp, basep) = (s, s + 2, s + 4, s + 6, s + 8, s + 12);
        let mut max_w: i32 = 0;
        let mut i: i32 = 0;
        while i < rd32(c, o + win::COUNT) {
            let cmd = rd16(c, elem(c.word(o + win::ITEMS), i, 2));
            if cmd != 0xFF {
                let com = call::<u32>(c, F_MsGetComData, &[cmd.into(), basep.into()]);
                let flags = rdu8(c, com + action_data::MENU_FLAGS) & 0xF8;
                let mut skip = false;
                if flags == 8 {
                    let owner = rd16(c, o + win::OWNER);
                    let sub = rdu8(c, com + action_data::SUBMENU);
                    get_save_window(c, owner, sub, cntp);
                    skip = rd32(c, cntp) == 0;
                }
                if !skip {
                    let text = c.word(basep).wrapping_add(rdu16(c, com + action_data::NAME_OFFSET) as u32);
                    call::<u32>(
                        c,
                        F__TOGetMessageWH,
                        &[(-1i32).into(), text.into(), w0p.into(), h0p.into(), 0i32.into(), 0i32.into()],
                    );
                    let w = rd16(c, w0p);
                    if max_w < w {
                        max_w = w;
                    }
                }
            }
            i += 1;
        }
        let mut w0: i16 = max_w as i16;
        i = 0;
        if rd16(c, o + win::NFIELDS) > 0 {
            loop {
                let entry = c.u16(elem(o + win::FIELDS, i, 2));
                let param = (entry & 0xFF) as i32;
                match entry >> 8 {
                    3 => w0 = w0.wrapping_add(12),
                    2 | 4 => {
                        let t = (w0 as u16 as i32) + param * 12;
                        w0 = t.wrapping_add(5) as i16;
                    }
                    1 | 7 => w0 = w0.wrapping_add(20),
                    17 => {
                        i = 0;
                        let mut t: u16;
                        if rd32(c, o + win::NLABELS) > 0 {
                            loop {
                                let lbl = c.word(elem(o + win::LABEL, i, 4));
                                call::<u32>(
                                    c,
                                    F__TOGetMessageWH,
                                    &[(-1i32).into(), lbl.into(), w1p.into(), h1p.into(), 0i32.into(), 0i32.into()],
                                );
                                t = c.i16(w1p) as u16;
                                i += 1;
                                if !(i < rd32(c, o + win::NLABELS)) {
                                    break;
                                }
                            }
                        } else {
                            t = c.i16(w1p) as u16;
                        }
                        let x = w0 as u16;
                        w0 = x.wrapping_add(t) as i16;
                    }
                    5 | 6 | 18 => w0 = ((w0 as i32) + param * 12) as i16,
                    _ => {}
                }
                i += 1;
                if !(i < rd16(c, o + win::NFIELDS)) {
                    break;
                }
            }
        }
        wr16(c, o + win::NAME_WIDTH, max_w);
        wr16(c, o + win::COL_WIDTH, w0 as i32);
        wr16(c, o + win::H64, 18);
    });
}

/// Keeps the cursor inside the visible rows and clamps the first visible item.
fn scroll_window(c: &mut Ctx, wk: u32) {
    if rd16(c, wk + win::CURSOR) < rd16(c, wk + win::TOP) {
        let cols = rd16(c, wk + win::COLS);
        let top = rd16(c, wk + win::TOP) - cols;
        wr16(c, wk + win::TOP, top);
        c.set_word(wk + win::DRAW, F_TOBtlPadScrollDown);
    }
    if rd16(c, wk + win::CURSOR) >= rd16(c, wk + win::TOP) + rd16(c, wk + win::ROWS) * rd16(c, wk + win::COLS) {
        let cols = rd16(c, wk + win::COLS);
        let top = rd16(c, wk + win::TOP) + cols;
        wr16(c, wk + win::TOP, top);
        c.set_word(wk + win::DRAW, F_TOBtlPadScrollUp);
    }
    let cols = rd16(c, wk + win::COLS);
    let rows = rd16(c, wk + win::ROWS);
    let h44 = rd16(c, wk + win::H44);
    if rows * cols < h44 {
        let win_cnt = (div(h44 + cols - 1, cols) - rows) * cols;
        let top = rd16(c, wk + win::TOP);
        let v = if top > win_cnt {
            win_cnt
        } else if top < 0 {
            0
        } else {
            top
        };
        wr16(c, wk + win::TOP, v);
    } else {
        wr16(c, wk + win::TOP, 0);
    }
}

/// The trigger 0x40 action of the pad handlers: goes back one selection, or to the previous action.
fn pad_back(c: &mut Ctx, wk: u32) {
    let sel = rd8s(c, wk + win::SELECTION_INDEX);
    if sel > 0 {
        c.set_u16(sel_items(wk, sel), 0xFF);
        c.set_u16(sel_rows(wk, sel), 0xFF);
        let ni = sel - 1;
        wr8(c, wk + win::SELECTION_INDEX, ni);
        let row = rdu16(c, sel_rows(wk, ni));
        wr16(c, wk + win::CURSOR, row);
        let item = rdu16(c, sel_items(wk, ni));
        c.set_u16(wk + win::H1E, item as u16);
        call::<()>(c, F_MsSetUseItem, &[0i32.into()]);
        click(c, 4);
        return;
    }
    if depth(c) > 0 {
        to_btl_set_prev_action(c);
        let st = rd8s(c, wk + win::STATE);
        wr8(c, wk + win::STATE, st + 1);
        click(c, 4);
    }
}

/// The trigger 0x20 action of the pad handlers: confirms the item under the cursor.
/// `from_selected`: the check uses the selected item instead of the one under the cursor.
fn pad_confirm(c: &mut Ctx, wk: u32, from_selected: bool) {
    let owner = rd16(c, wk + win::OWNER);
    let sel = rd8s(c, wk + win::SELECTION_INDEX);
    let check = if from_selected {
        rdu16(c, sel_items(wk, sel))
    } else {
        item_at(c, wk, rd16(c, wk + win::CURSOR))
    };
    if to_check_btl_command_use(c, owner, check) < 0 {
        click(c, 3);
        return;
    }
    let it = item_at(c, wk, rd16(c, wk + win::CURSOR));
    let cur = rd16(c, wk + win::CURSOR);
    c.set_u16(sel_items(wk, sel), it as u16);
    c.set_u16(sel_rows(wk, sel), cur as u16);
    let ni = sel + 1;
    wr8(c, wk + win::SELECTION_INDEX, ni);
    if ni < rd8s(c, wk + win::SELECTION_COUNT) {
        let first = rdu16(c, sel_items(wk, 0));
        call::<()>(c, F_MsSetUseItem, &[first.into()]);
        click(c, 1);
        return;
    }
    let owner2 = rd16(c, wk + win::OWNER);
    let next = item_at(c, wk, rd16(c, wk + win::CURSOR));
    if to_btl_set_next_action(c, owner2, next) == 1 {
        click(c, 1);
        return;
    }
    click(c, 3);
}

/// The trigger 0x10 action on a window: skips the command of the character.
fn skip_chr_command(c: &mut Ctx, wk: u32, skip: i32) {
    let owner = rd16(c, wk + win::OWNER);
    c.set_u8(g_TOBtlPendingCommand + pending::ID, owner as u8);
    c.set_u8(g_TOBtlPendingCommand + pending::ACTION_COUNT, 1);
    c.set_u16(action(0) + pending::COMMAND_IDS, skip as u16);
    c.set_u16(action(0) + pending::COMMAND_IDS + 2, 0xFF);
    let m = bit(owner);
    wr32(c, toTarget + tgt::SELECTED_MASK, m);
    wr32(c, action(0) + pending::TARGETS, m);
    call::<i32>(c, F_MsSetBtlCommand, &[g_TOBtlPendingCommand.into(), 0i32.into(), 0i32.into()]);
    let idx = rd16(c, g_TOBtlActiveChrIdx);
    to_clear_btl_active_chr(c, idx);
    run(c, F_TOBtlCloseHelpWin);
    call::<()>(c, F_TOSeqInitAllScene, &[2i32.into()]);
    c.set_u16(g_TOBtlActiveChrIdx, 0xFF);
}

/// Cursor moves of the standard pad handlers (held direction, then repeat).
fn std_cursor(c: &mut Ctx, wk: u32) {
    let hold = rdu16(c, toPad + pad::HOLD);
    if (hold & 0x9000) != 0x9000 && (hold & 0x3000) != 0x3000 && (hold & 0xC000) != 0xC000 && (hold & 0x6000) != 0x6000 {
        let rep = rdu16(c, toPad + pad::REPEAT);
        if rep == 0x1000 {
            let cols = rd16(c, wk + win::COLS);
            cur_add(c, wk, -cols);
        }
        if rep == 0x4000 {
            let cols = rd16(c, wk + win::COLS);
            cur_add(c, wk, cols);
        }
        if rep == 0x8000 {
            cur_add(c, wk, -1);
        }
        if rep == 0x2000 {
            cur_add(c, wk, 1);
        }
        if rep == 0x1000 || rep == 0x4000 {
            if rd16(c, wk + win::CURSOR) < 0 {
                let cols = rd16(c, wk + win::COLS);
                cur_add(c, wk, cols);
            }
            if rd16(c, wk + win::CURSOR) >= rd16(c, wk + win::H44) {
                let cols = rd16(c, wk + win::COLS);
                let h44 = rd16(c, wk + win::H44);
                if div(rd16(c, wk + win::CURSOR), cols) > div(h44 - 1, cols) {
                    cur_add(c, wk, -cols);
                } else {
                    cur_set(c, wk, h44 - 1);
                }
            }
        }
        if rep == 0x8000 || rep == 0x2000 {
            if rd16(c, wk + win::CURSOR) < 0 {
                cur_set(c, wk, 0);
            }
            if rd16(c, wk + win::CURSOR) >= rd16(c, wk + win::H44) {
                let h44 = rd16(c, wk + win::H44);
                cur_set(c, wk, h44 - 1);
            }
        }
    }
}

/// Stores the item under the cursor in the selection of the window.
fn select_under_cursor(c: &mut Ctx, wk: u32) {
    let sel = rd8s(c, wk + win::SELECTION_INDEX);
    let cur = rd16(c, wk + win::CURSOR);
    let it = item_at(c, wk, cur);
    c.set_u16(sel_items(wk, sel), it as u16);
    c.set_u16(sel_rows(wk, sel), cur as u16);
}

/// _TOBtlGetMainPad: pad handling of a battle command window (main menu).
pub fn _to_btl_get_main_pad(c: &mut Ctx, wk: u32) {
    if rd32(c, g_TOBtlActiveChrMask) == 0 {
        return;
    }
    if c.word(wk + win::DRAW) != F_TOBtlPadScrollNop {
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x10) != 0 {
        let owner = rd16(c, wk + win::OWNER);
        let skip = call::<i32>(c, F_MsMenuGetChrSkipCommand, &[owner.into()]);
        if skip != 0 {
            skip_chr_command(c, wk, skip);
            click(c, 1);
            return;
        }
        click(c, 3);
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 4) != 0 {
        let owner = rd16(c, wk + win::OWNER);
        if call::<i32>(c, F_MsGetSaveChrSummon, &[owner.into()]) != 0 {
            click(c, 3);
            return;
        }
        if to_btl_set_next_action(c, owner, 0x3002) == 1 {
            click(c, 1);
            return;
        }
        click(c, 3);
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x8000) != 0 {
        let owner = rd16(c, wk + win::OWNER);
        if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) > 0 {
            to_btl_set_next_action(c, owner, 0xFFFF);
            click(c, 1);
            return;
        }
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x2000) != 0 {
        let owner = rd16(c, wk + win::OWNER);
        let win_cnt = with_stack(c, 4, |c, p| {
            get_save_window(c, owner, 0xD, p);
            rd32(c, p)
        });
        if win_cnt == 0 {
            click(c, 3);
            return;
        }
        to_btl_set_next_action(c, owner, 0xFFFE);
        click(c, 1);
        return;
    }

    let old_cur = rd16(c, wk + win::CURSOR);
    let rep = rdu16(c, toPad + pad::REPEAT);
    if rep & 0x1000 != 0 {
        let cols = rd16(c, wk + win::COLS);
        cur_add(c, wk, -cols);
    }
    if rep & 0x4000 != 0 {
        let cols = rd16(c, wk + win::COLS);
        cur_add(c, wk, cols);
    }
    if rd16(c, wk + win::CURSOR) < 0 {
        let cols = rd16(c, wk + win::COLS);
        cur_add(c, wk, cols);
    }
    if rd16(c, wk + win::CURSOR) >= rd16(c, wk + win::H44) {
        let cols = rd16(c, wk + win::COLS);
        let h44 = rd16(c, wk + win::H44);
        if div(rd16(c, wk + win::CURSOR), cols) > div(h44 - 1, cols) {
            cur_add(c, wk, -cols);
        } else {
            cur_set(c, wk, h44 - 1);
        }
    }
    select_under_cursor(c, wk);

    if (rdu16(c, toPad + pad::TRIGGER) & 0x40) != 0 {
        pad_back(c, wk);
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x20) != 0 {
        pad_confirm(c, wk, true);
        return;
    }

    scroll_window(c, wk);
    let cur = rd16(c, wk + win::CURSOR);
    if cur != old_cur {
        let it = item_at(c, wk, cur);
        c.set_u16(wk + win::H1E, it as u16);
        let sel = rd8s(c, wk + win::SELECTION_INDEX);
        c.set_u16(sel_rows(wk, sel), cur as u16);
        c.set_u16(sel_items(wk, sel), it as u16);
        click(c, 1);
    }
}

/// _TOBtlGetStdPad: pad handling of a battle command window (standard).
pub fn _to_btl_get_std_pad(c: &mut Ctx, wk: u32) {
    if rd32(c, g_TOBtlActiveChrMask) == 0 {
        return;
    }
    if c.word(wk + win::DRAW) != F_TOBtlPadScrollNop {
        return;
    }
    if depth(c) == 0 && (rdu16(c, toPad + pad::TRIGGER) & 0x10) != 0 {
        let owner = rd16(c, wk + win::OWNER);
        let skip = call::<i32>(c, F_MsMenuGetChrSkipCommand, &[owner.into()]);
        if skip != 0 {
            click(c, 1);
            skip_chr_command(c, wk, skip);
            return;
        }
        click(c, 3);
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 4) != 0 {
        if depth(c) != 0 {
            click(c, 3);
            return;
        }
        let owner = rd16(c, wk + win::OWNER);
        if call::<i32>(c, F_MsGetSaveChrSummon, &[owner.into()]) != 0 {
            click(c, 3);
            return;
        }
        if to_btl_set_next_action(c, owner, 0x3002) == 1 {
            click(c, 1);
            return;
        }
        click(c, 3);
        return;
    }
    if depth(c) == 0 {
        if (rdu16(c, toPad + pad::TRIGGER) & 0x8000) != 0 {
            let owner = rd16(c, wk + win::OWNER);
            if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) > 0 {
                to_btl_set_next_action(c, owner, 0xFFFF);
                click(c, 1);
                return;
            }
        }
        if (rdu16(c, toPad + pad::TRIGGER) & 0x2000) != 0 {
            let owner = rd16(c, wk + win::OWNER);
            let win_cnt = with_stack(c, 4, |c, p| {
                get_save_window(c, owner, 0xD, p);
                rd32(c, p)
            });
            if win_cnt == 0 {
                click(c, 3);
                return;
            }
            to_btl_set_next_action(c, owner, 0xFFFE);
            click(c, 1);
            return;
        }
    }

    let old_cur = rd16(c, wk + win::CURSOR);
    std_cursor(c, wk);
    select_under_cursor(c, wk);

    if (rdu16(c, toPad + pad::TRIGGER) & 0x40) != 0 {
        pad_back(c, wk);
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x20) != 0 {
        pad_confirm(c, wk, true);
        return;
    }

    scroll_window(c, wk);
    let cur = rd16(c, wk + win::CURSOR);
    if cur != old_cur {
        let it = item_at(c, wk, cur);
        c.set_u16(wk + win::H1E, it as u16);
        let sel = rd8s(c, wk + win::SELECTION_INDEX);
        c.set_u16(sel_rows(wk, sel), cur as u16);
        c.set_u16(sel_items(wk, sel), it as u16);
        click(c, 1);
    }
}

/// _TOGetPadStatusPrepare: pad handling of the status choice window.
pub fn _to_get_pad_status_prepare(c: &mut Ctx, wk: u32) {
    if rd32(c, g_TOBtlActiveChrMask) == 0 {
        return;
    }
    if c.word(wk + win::DRAW) != F_TOBtlPadScrollNop {
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x40) != 0 {
        pad_back(c, wk);
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 0x20) != 0 {
        pad_confirm(c, wk, false);
        return;
    }
    if (rdu16(c, toPad + pad::TRIGGER) & 4) != 0 {
        click(c, 3);
        return;
    }

    let old_cur = rd16(c, wk + win::CURSOR);
    std_cursor(c, wk);
    select_under_cursor(c, wk);
    scroll_window(c, wk);
    let cur = rd16(c, wk + win::CURSOR);
    if cur != old_cur {
        let it = item_at(c, wk, cur);
        c.set_u16(wk + win::H1E, it as u16);
        click(c, 1);
    }
}

/// Empty function of the original file.
pub fn func_00216ee8(_c: &mut Ctx) {}

/// Empty function of the original file.
pub fn func_00216ef0(_c: &mut Ctx) {}

/// _TOBtlDrawTargetCursor: draws a cursor on each selected target.
pub fn _to_btl_draw_target_cursor(c: &mut Ctx) {
    for i in 0..28i32 {
        if (rd32(c, toTarget + tgt::SELECTED_MASK) >> i) & 1 != 0 {
            with_stack(c, 8, |c, p| {
                call::<()>(c, F_MsGetChrTargetPos, &[i.into(), p.into(), (p + 4).into()]);
                let x = c.int(p);
                let y = c.int(p + 4);
                run(c, F_TOMkpSetEnvWindowSheet);
                if i < 20 {
                    call::<()>(c, F_TOMakePktShapeCursor, &[4i32.into(), x.into(), y.into()]);
                } else {
                    call::<()>(c, F_TOMakePktShapeCursor, &[5i32.into(), x.into(), y.into()]);
                }
            });
        }
    }
}

game! {
    F_TOBtlInit => to_btl_init();
    F_TOInitBtlWindow => to_init_btl_window();
    F_TOControlBtlWindow => to_control_btl_window();
    F_TODrawBtlWindow => to_draw_btl_window();
    F_TOClearBtlWindow => to_clear_btl_window();
    F_TOSetBtlActiveChr => to_set_btl_active_chr(i32);
    F_TOBtlSetNextAction => to_btl_set_next_action(i32, i32) -> i32;
    F_TOBtlSetPrevAction => to_btl_set_prev_action() -> i32;
    F_TOClearBtlActiveChr => to_clear_btl_active_chr(i32);
    F_TOControlMsSetMenuCommand => to_control_ms_set_menu_command();
    F_TOBtlFinishCommand => to_btl_finish_command();
    F_TOMakeClampedRect => to_make_clamped_rect(u32, i32, i32, i32, i32);
    F_func_002156B0 => func_002156b0(i16);
    F_TOBtlSetStatusWinDisp => to_btl_set_status_win_disp(i8);
    F_TOCheckBtlCommandUse => to_check_btl_command_use(i32, i32) -> i32;
    F_TOCheckBtlCommandTarget => to_check_btl_command_target(i32, i32) -> i32;
    F_TOGetSaveWindow => get_save_window(i32, i32, u32) -> u32;
    F_TOBtlSetCommand => to_btl_set_command(i32, i32, i32);
    F_TOBtlSetTarget => to_btl_set_target(i32, i32, i32);
    F_TOBtlSetWindowItems => to_btl_set_window_items(u32, i32);
    F_TOBtlScanCommandWH => to_btl_scan_command_wh(u32);
    F__TOBtlGetMainPad => _to_btl_get_main_pad(u32);
    F__TOBtlGetStdPad => _to_btl_get_std_pad(u32);
    F__TOGetPadStatusPrepare => _to_get_pad_status_prepare(u32);
    F_func_00216EE8 => func_00216ee8();
    F_func_00216EF0 => func_00216ef0();
    F__TOBtlDrawTargetCursor => _to_btl_draw_target_cursor();
}
