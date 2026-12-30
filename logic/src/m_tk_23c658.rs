//! Tutorial menu: reads the tutorial save state from disc, opens the requested menu, then restores the player's saves.
use crate::prelude::*;

mod save_data {
    pub const ALTERNATE_PORTRAIT: u32 = 0xd1;
}

mod save_file {
    pub const BODY: u32 = 0x40;
}

mod task {
    pub const STEP: u32 = 0x1c;
}

mod tuto_entry {
    pub const W0: u32 = 0x0;
    pub const W4: u32 = 0x4;
    pub const W8: u32 = 0x8;
    pub const WC: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

/// Size of SaveData, also of the aligned copy made of it.
const SAVE_DATA_SIZE: u32 = 0x64b8;

/// Copies a whole SaveData from `src` to `dst`. Both in-memory copies use doubleword transfers.
fn copy_save(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..SAVE_DATA_SIZE {
        let v = c.u8(src + k);
        c.set_u8(dst + k, v);
    }
}

/// Address of the current entry of the tutorial table.
fn current_tuto_entry(c: &Ctx) -> u32 {
    g_TkMenuTutoTable.wrapping_add((c.int(g_TkMenuTutoIndex) as u32).wrapping_mul(tuto_entry::SIZE))
}

pub fn menu_tuto_restore_names(c: &mut Ctx) {
    let rec = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let bak = c.word(g_MenuTutoSaveBackupPtr);
    for i in 0i32..18 {
        let name = call::<u32>(c, F_MsGetSaveChrName, &[i.into()]);
        let ofs = name.wrapping_sub(g_SaveData) as i32;
        let src = c.word(g_MenuTutoSaveBackupPtr).wrapping_add(ofs as u32);
        call::<u32>(c, F_strcpy, &[name.into(), src.into()]);
    }
    let portrait = c.u8(bak + save_data::ALTERNATE_PORTRAIT);
    c.set_u8(rec + save_data::ALTERNATE_PORTRAIT, portrait);
}

pub fn tk_menu_ctrl_tuto(c: &mut Ctx, o: u32) {
    let last = call::<i32>(c, F_TkGetLastSyncVCounter, &[]);
    let mut i = last.wrapping_sub(1).wrapping_neg();
    while i <= 0 {
        call::<u16>(c, F_TkGetControlerTrigHist, &[0i32.into(), 0i32.into(), i.into()]);
        i = i.wrapping_add(1);
    }
    let st = o + task::STEP;
    match c.int(st) {
        0 => {
            call::<()>(c, F_TkMenuSetDummyControlerFlag, &[1i32.into()]);
            c.set_int(st, 1);
        }
        1 => {
            c.set_int(st, 2);
        }
        2 => {
            if call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]) != 0 {
                c.set_int(st, 3);
            }
        }
        3 => {
            let buffer = call::<u32>(c, F_TOMenuGetAbilitymapWorkAdrs_thunk, &[]);
            c.set_word(g_TkMenuTutoBuffer, buffer);
            c.set_word(g_MenuTutoSaveBackupPtr, g_TkMenuTutoSaveDataBackup);
            copy_save(c, g_TkMenuTutoSaveDataBackup, g_SaveData);
            let e = current_tuto_entry(c);
            let file = c.int(e + tuto_entry::W8);
            let index = c.int(e + tuto_entry::WC);
            call::<()>(c, F_TkCdReadNB, &[file.into(), index.into(), buffer.into()]);
            c.set_int(st, 4);
        }
        4 => {
            let cfg = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
            if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
                return;
            }
            call::<i32>(c, F_printf, &[g_TkMenuTutoSaveReadDoneMsg.into()]);
            let buffer = c.word(g_TkMenuTutoBuffer);
            copy_save(c, g_SaveData, buffer + save_file::BODY);
            call::<()>(c, F_MsSetSaveConfigEnglish, &[cfg.into()]);
            menu_tuto_restore_names(c);
            call::<()>(c, F_TkMenuRefreshPartyList, &[]);
            call::<()>(c, F_TkMenuUpdateAllPara, &[]);
            call::<()>(c, F_TkMsSetSaveParamAll, &[]);
            c.set_int(st, 5);
        }
        5 => {
            let e = current_tuto_entry(c);
            let w4 = c.int(e + tuto_entry::W4);
            call::<()>(c, F_TOMenuAtelReq, &[1i32.into(), 0i32.into(), w4.into()]);
            let index = c.int(g_TkMenuTutoIndex);
            let e = current_tuto_entry(c);
            let w4 = c.int(e + tuto_entry::W4);
            call::<i32>(c, F_printf, &[g_TkMenuTutoRequestFmt.into(), index.into(), w4.into()]);
            call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[(-16i32).into()]);
            let e = current_tuto_entry(c);
            let w0 = c.int(e + tuto_entry::W0);
            call::<()>(c, F_TkMenuMainActiveMenu, &[w0.into(), 0i32.into()]);
            let e = current_tuto_entry(c);
            let w0 = c.int(e + tuto_entry::W0);
            call::<i32>(c, F_printf, &[g_TkMenuTutoOpenMenuFmt.into(), w0.into()]);
            let players = call::<i32>(c, F_TkMenuGetPlayerListMax, &[]);
            call::<i32>(c, F_printf, &[g_TkMenuTutoPlayerCountFmt.into(), players.into()]);
            let summons = call::<i32>(c, F_TkMenuGetSummonListMax, &[]);
            call::<i32>(c, F_printf, &[g_TkMenuTutoSummonCountFmt.into(), summons.into()]);
            c.set_int(st, 6);
        }
        6 | 7 => {
            let mask = call::<i32>(c, F_TkMenuMainGetMenuActiveMask, &[]);
            let e = current_tuto_entry(c);
            let w0 = c.int(e + tuto_entry::W0);
            if (mask.wrapping_shr(w0 as u32) & 1) == 0 {
                c.set_int(st, 8);
            }
        }
        8 => {
            call::<()>(c, F_SndSepLock, &[0i32.into()]);
            call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[16i32.into()]);
            let mask = call::<i32>(c, F_TkMenuMainGetMenuActiveMask, &[]);
            call::<i32>(c, F_printf, &[g_TkMenuTutoTermMsg.into()]);
            call::<i32>(c, F_printf, &[g_TkMenuTutoMaskFmt.into(), mask.into()]);
            c.set_int(st, 9);
        }
        9 => {
            c.set_int(st, 10);
            menu_tuto_finish(c);
        }
        10 => {
            menu_tuto_finish(c);
        }
        _ => {}
    }
}

/// Body of step 10: gives back the player's saves and closes the menu.
fn menu_tuto_finish(c: &mut Ctx) {
    call::<()>(c, F_TkMenuSetDummyControlerFlag, &[0i32.into()]);
    let backup = c.word(g_MenuTutoSaveBackupPtr);
    copy_save(c, g_SaveData, backup);
    call::<()>(c, F_TkMenuRefreshPartyList, &[]);
    call::<()>(c, F_TkMenuUpdateAllPara, &[]);
    call::<()>(c, F_TkMsSetSaveParamAll, &[]);
    call::<()>(c, F_TkMenuMainRemoveMenu, &[0x16i32.into()]);
}

pub fn menu_tuto_draw_nop(_c: &mut Ctx) {}

pub fn menu_tuto_reset_step(c: &mut Ctx, o: u32) {
    c.set_int(o + task::STEP, 0);
}

pub fn menu_tuto_set_choice(c: &mut Ctx, _a: i32, b: i32) {
    c.set_int(g_TkMenuTutoActive, 1);
    c.set_int(g_TkMenuTutoIndex, b);
}

pub fn menu_tuto_sleep_nop(_c: &mut Ctx) {}

pub fn menu_tuto_clear_chosen(c: &mut Ctx) {
    c.set_int(g_TkMenuTutoActive, 0);
}

game! {
    F_MenuTuto_RestoreNames => menu_tuto_restore_names();
    F_TkMenuCtrlTuto => tk_menu_ctrl_tuto(u32);
    F_MenuTuto_DrawNop => menu_tuto_draw_nop();
    F_MenuTuto_ResetStep => menu_tuto_reset_step(u32);
    F_MenuTuto_SetChoice => menu_tuto_set_choice(i32, i32);
    F_MenuTuto_SleepNop => menu_tuto_sleep_nop();
    F_MenuTuto_ClearChosen => menu_tuto_clear_chosen();
}
