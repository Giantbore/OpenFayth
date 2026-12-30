//! Gear customization menu (Kaizou): weapon list and item list windows, their drawing, and the menu state machine.
use crate::prelude::*;

/// SYS_TBL: table of menu rows (MenuListRow, 4 bytes each).
const SYS_TBL: u32 = 0x01d5_7300;

mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    /// control.step, and control.check (same offset, union).
    pub const CONTROL: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const FIRST_ROW: u32 = 0x32;
    pub const TARGET_ROW: u32 = 0x34;
    pub const GROUP: u32 = 0x36;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const EXTENT: u32 = 0x3a;
    pub const LAYER: u32 = 0x3e;
    pub const OWNER: u32 = 0x3f;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const TRANSITION: u32 = 0x46;
    pub const SELECTION: u32 = 0x48;
    /// MENU_RAW(t)->words[0]
    pub const MENU_WORDS: u32 = 0x58;
}

mod save_equipment {
    pub const OCCUPIED: u32 = 0x02;
    pub const FLAGS: u32 = 0x03;
    pub const OWNER: u32 = 0x04;
    pub const SLOTS: u32 = 0x0b;
    pub const ABILITIES: u32 = 0x0e;
}

mod list_row {
    pub const ID: u32 = 0x00;
    pub const B2: u32 = 0x02;
    pub const B3: u32 = 0x03;
}

mod upgrade {
    pub const MATERIAL_ID: u32 = 0x04;
    pub const AMOUNT: u32 = 0x06;
    pub const SIZE: u32 = 0x08;
}

mod flag_rec {
    pub const RECT: u32 = 0x00;
}

mod pt16s {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x02;
}

pub fn tk_menu_kaizou_load_layout(c: &mut Ctx) {
    call::<()>(c, F_TkMn2GetCommonPlate, &[g_TkMn2KaizouItemPlate.into(), g_TkMenuKaizouSeqRectKbackplt.into(), g_TkMenuKaizouSeqColShohiplt0.into(), g_TkMenuKaizouSeqColShohiplt1.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKzonmplt.into(), g_TkMenuKaizouIconPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuKaizouSeqRectKmojiplt1.into(), g_TkMenuKaizouFrameRectA.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuKaizouSeqRectKmojiplt2.into(), g_TkMenuKaizouFrameRectB.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKabplt.into(), g_TkMenuKaizouAbilityPos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKsobiplt.into(), g_TkMenuKaizouRowsPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuKaizouSeqRectKscrol.into(), g_TkMenuKaizouScrollBarRect.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuKaizouSeqRectKmojiplt3.into(), g_TkMenuKaizouMojiPlate3Rect.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKbackplt.into(), g_TkMn2KaizouReqFrameOfs.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKitmplt.into(), g_TkMn2KaizouReqItemOfs.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuKaizouSeqRectKmojiplt4.into(), g_TkMn2KaizouReqMojiPlate4Rect.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKmaru.into(), g_TkMn2KaizouReqIconOfs.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKlshohi.into(), g_TkMn2KaizouReqValueOfs.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKrshohi.into(), g_TkMn2KaizouReqRemainValueOfs.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuKaizouSeqPosKsobiplt2.into(), g_TkMenuKaizouWeaponTitlePos.into()]);
}

/// Index `i` of g_MenuKaizouWeaponList (u16 entries).
fn weapon_id(c: &Ctx, i: i32) -> i32 {
    let list = c.word(g_MenuKaizouWeaponList);
    c.u16(list.wrapping_add((i as u32).wrapping_mul(2))) as i32
}

/// MsGetSaveWeapon(id, &name): returns the SaveEquipment pointer and the name pointer.
fn save_weapon(c: &mut Ctx, id: i32) -> (u32, u32) {
    with_stack(c, 4, |c, slot| {
        let p = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), slot.into()]);
        (p, c.word(slot))
    })
}

pub fn menu_kaizou_add_ability(c: &mut Ctx, r: u32, id: i32) {
    let mut i = 0i32;
    while i < c.u8(r + save_equipment::SLOTS) as i32 {
        let addr = r + save_equipment::ABILITIES + (i as u32).wrapping_mul(2);
        let v = c.u16(addr);
        if v == 0 || v == 0xff {
            c.set_u16(addr, id as u16);
            break;
        }
        i += 1;
    }
    call::<()>(c, F_TkMsSetSaveParamAll, &[]);
}

pub fn menu_kaizou_build_item_list(c: &mut Ctx, a0: i32) {
    let id = weapon_id(c, a0);
    let (p, _) = save_weapon(c, id);
    call::<()>(c, F_TkMn2BuildItemList_thunk, &[5i32.into(), p.into()]);
}

pub fn menu_equip_is_selectable(c: &mut Ctx, id: i32, b: i32) -> i32 {
    let (p, _) = save_weapon(c, id);
    if c.u8(p + save_equipment::OCCUPIED) == 0 {
        return 0;
    }
    let flags = c.u8(p + save_equipment::FLAGS);
    if ((flags >> 1) & 1) != 0 {
        return 0;
    }
    if b != 0 {
        return 1;
    }
    if ((flags >> 2) & 1) != 0 {
        return 0;
    }
    if ((flags >> 3) & 1) != 0 {
        return 0;
    }
    call::<i32>(c, F_TkMn2IsLastAbilitySlotFree, &[p.into()])
}

fn menu_kaizou_select_weapon(c: &mut Ctx, t: u32) -> i32 {
    let sel = c.i16(t + task::SELECTION) as i32;
    let id = weapon_id(c, sel);
    if menu_equip_is_selectable(c, id, 0) != 0 {
        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
        return 5;
    }
    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
    let (p, _) = save_weapon(c, id);
    let flags = c.u8(p + save_equipment::FLAGS);
    let mes = if ((flags >> 2) & 1) != 0 || ((flags >> 3) & 1) != 0 {
        call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Ai32.into()])
    } else {
        call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Bi32.into()])
    };
    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[mes.into(), 0i32.into(), 0i32.into()]);
    let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
    c.set_u8(yn + task::LAYER, 4);
    3
}

fn menu_kaizou_select_item(c: &mut Ctx) -> i32 {
    let win = c.word(g_MenuKaizouItemWindow);
    let sel = c.i16(win + task::SELECTION) as i32;
    let slot = SYS_TBL.wrapping_add((sel as u32).wrapping_mul(4));
    let row_id = c.u16(slot + list_row::ID) as i32;
    let b2 = c.u8(slot + list_row::B2);
    call::<()>(c, F_TkMn2SetMacroParam, &[1i32.into(), 0x35i32.into(), row_id.into()]);
    let mes = match b2 {
        0x0b => {
            call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
            return 0xb;
        }
        0x0e => call::<u32>(c, F_TOMenuGetSummonMes, &[6i32.into()]),
        0x0f => call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Di32.into()]),
        0x10 => call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Bi32.into()]),
        _ => call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Ci32.into()]),
    };
    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[mes.into(), 0i32.into(), 0i32.into()]);
    let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
    c.set_u8(yn + task::LAYER, 4);
    9
}

pub fn update_gear_customization_menu_state(c: &mut Ctx, t: u32) {
    call::<i32>(c, F_TkMn2CalcStatusBGRatio, &[]);
    let state = g_MenuKaizouState;
    let mut st = c.int(state);
    loop {
        match st {
            0 => {
                c.set_int(state, 2);
                st = 2;
                continue;
            }
            1 => {
                let help = call::<u32>(c, F_TkMenuMainHelp, &[7i32.into()]);
                call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
                call::<i32>(c, F_TkMenuRestartSelFileWindow, &[t.into()]);
                call::<i32>(c, F_TMn2SetStatusBGDiff, &[(-0x155i32).into()]);
                c.set_int(state, 2);
                st = 2;
                continue;
            }
            2 => {
                call::<()>(c, F_TkMenuCtrlSelFileWindow, &[t.into()]);
                if c.i8(t + task::SELECTION_STEP) > 0 {
                    st = menu_kaizou_select_weapon(c, t);
                    continue;
                }
                break;
            }
            3 => {
                c.set_int(state, 4);
                break;
            }
            4 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if yn != 0 && c.i8(yn + task::SELECTION_STEP) != 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(state, 1);
                }
                break;
            }
            5 => {
                call::<i32>(c, F_TMn2SetStatusBGDiff, &[0x155i32.into()]);
                let sel = c.i16(t + task::SELECTION) as i32;
                menu_kaizou_open_list_window(c, sel);
                c.set_int(state, 7);
                break;
            }
            6 => {
                menu_kaizou_restart_item_list(c);
                let sel = c.i16(t + task::SELECTION) as i32;
                menu_kaizou_build_item_list(c, sel);
                c.set_int(state, 7);
                break;
            }
            7 => {
                let win = c.word(g_MenuKaizouItemWindow);
                let step = c.i8(win + task::SELECTION_STEP);
                if step < 0 {
                    c.set_int(state, 8);
                    break;
                }
                if step != 0 {
                    st = menu_kaizou_select_item(c);
                    continue;
                }
                break;
            }
            8 => {
                call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuKaizouSeqScene23.into()]);
                tk_menu_kaizou_close_window2(c);
                call::<i32>(c, F_TkMn2InitStatusBG, &[]);
                c.set_int(state, 1);
                break;
            }
            9 => {
                c.set_int(state, 0xa);
                break;
            }
            0xa => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if yn != 0 && c.i8(yn + task::SELECTION_STEP) != 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(state, 6);
                }
                break;
            }
            0xb => {
                let m0 = call::<u32>(c, F_TOMenuGetSummonMes, &[0x21i32.into()]);
                let m1 = call::<u32>(c, F_TOMenuGetSummonMes, &[0xBi32.into()]);
                let m2 = call::<u32>(c, F_TOMenuGetSummonMes, &[0xCi32.into()]);
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[m0.into(), m1.into(), m2.into()]);
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                c.set_u8(yn + task::LAYER, 4);
                c.set_u8(yn + task::PLAY_SOUND, 0);
                c.set_int(state, 0xc);
                break;
            }
            0xc => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                let step = c.i8(yn + task::SELECTION_STEP) as i32;
                if step < 0 {
                    call::<i32>(c, F_printf, &[g_TkMenuKaizouCloseMsg.into()]);
                    call::<i32>(c, F_printf, &[g_TkMenuKaizouSelCounterFmt.into(), step.into()]);
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(state, 6);
                } else if step != 0 {
                    call::<i32>(c, F_printf, &[g_TkMenuKaizouSelCounterFmt.into(), step.into()]);
                    let sel = c.i16(yn + task::SELECTION) as i32;
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    if sel == 0 {
                        st = 0xd;
                        continue;
                    }
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    call::<i32>(c, F_printf, &[g_TkMenuKaizouOkCancelMsg.into()]);
                    c.set_int(state, 6);
                }
                break;
            }
            0xd => {
                let item_win = c.word(g_MenuKaizouItemWindow);
                let isel = c.i16(item_win + task::SELECTION) as i32;
                let row = SYS_TBL.wrapping_add((isel as u32).wrapping_mul(4));
                let b3 = c.u8(row + list_row::B3) as u32;
                let base = call::<u32>(c, F_TkMn2GetKaizou, &[]);
                let tbl = base.wrapping_add(b3.wrapping_mul(upgrade::SIZE));
                let weapon_win = c.word(g_MenuKaizouWeaponWindow);
                let wsel = c.i16(weapon_win + task::SELECTION) as i32;
                let wid = weapon_id(c, wsel);
                let (w, name) = save_weapon(c, wid);
                call::<u32>(c, F_strcpy, &[g_TkMenuKaizouNameBufA.into(), name.into()]);
                let ability = c.u16(row + list_row::ID) as i32;
                menu_kaizou_add_ability(c, w, ability);
                call::<()>(c, F_MsSetWeaponName, &[w.into()]);
                let material = c.u16(tbl + upgrade::MATERIAL_ID) as i32;
                let amount = c.u8(tbl + upgrade::AMOUNT) as i32;
                call::<i32>(c, F_MsSaveItemUse, &[material.into(), 0i32.wrapping_sub(amount).into()]);
                call::<i32>(c, F_printf, &[g_TkMenuKaizouSndMsg.into()]);
                call::<()>(c, F_SndSepPlaySimple, &[0x8000_0063u32.into()]);
                let wid2 = weapon_id(c, wsel);
                let (_, name2) = save_weapon(c, wid2);
                call::<u32>(c, F_strcpy, &[g_TkMenuKaizouNameBufB.into(), name2.into()]);
                let cmp = call::<i32>(c, F_strcmp, &[g_TkMenuKaizouNameBufB.into(), g_TkMenuKaizouNameBufA.into()]);
                let mes = if cmp == 0 {
                    call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Ei32.into()])
                } else {
                    call::<u32>(c, F_TOMenuGetSummonMes, &[0x1Fi32.into()])
                };
                call::<()>(c, F_TkMn2SetMacroParam, &[0i32.into(), 0i32.into(), g_TkMenuKaizouNameBufA.into()]);
                call::<()>(c, F_TkMn2SetMacroParam, &[2i32.into(), 0i32.into(), g_TkMenuKaizouNameBufB.into()]);
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[mes.into(), 0i32.into(), 0i32.into()]);
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                c.set_u8(yn + task::LAYER, 4);
                c.set_int(state, 0xa);
                break;
            }
            _ => break,
        }
    }
}

pub fn menu_kaizou_weapon_byte4(c: &mut Ctx, t: u32) -> i32 {
    let sel = c.i16(t + task::SELECTION) as i32;
    let id = weapon_id(c, sel);
    let (p, _) = save_weapon(c, id);
    if c.u8(p + save_equipment::OCCUPIED) == 0 {
        return -1;
    }
    c.u8(p + save_equipment::OWNER) as i32
}

pub fn menu_kaizou_draw_status_bg(c: &mut Ctx, level: i32) {
    let alpha = (level >> 5).wrapping_shl(24);
    if alpha != 0 {
        let col0 = c.int(g_TkMn2StatusBGColor0);
        let col1 = c.int(g_TkMn2StatusBGColor1);
        let c0 = ((col0 & 0xff_ffff) | alpha) as u32;
        let c1 = ((col1 & 0xff_ffff) | alpha) as u32;
        let y = c.i16(g_TkMenuKaizouIconPosY) as i32;
        let h = 0x1a0i32.wrapping_sub(y);
        call::<()>(c, F_TkMn2DrawRect, &[0i32.into(), y.into(), 0x200i32.into(), h.into(), c0.into(), c1.into()]);
    }
}

pub fn menu_kaizou_draw_row(c: &mut Ctx, t: u32, x: i32, y: i32, i: i32, b: i32) {
    let mut y = y;
    if b == 0 {
        let tr = c.i16(t + task::TRANSITION) as i32;
        y = y.wrapping_sub(tr / 128);
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if i < 0 || i >= count {
        return;
    }
    call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0i32.into()]);
    let ofs_x = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
    let ofs_y = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
    call::<()>(c, F_TkMn2DrawShapeXY, &[x.wrapping_add(ofs_x).wrapping_add(0x58).into(), y.wrapping_add(ofs_y).into(), 0xd7i32.into()]);
    let id = weapon_id(c, i);
    let (p, _) = save_weapon(c, id);
    if c.u8(p + save_equipment::OCCUPIED) == 0 {
        return;
    }
    let flags = c.u8(p + save_equipment::FLAGS);
    if ((flags >> 1) & 1) != 0 {
        return;
    }
    let b = (menu_equip_is_selectable(c, id, 0) == 0) as i32;
    call::<()>(c, F_TkMn2DrawMenuWeapon, &[id.into(), x.into(), y.into(), b.into()]);
}

pub fn menu_kaizou_draw_rows(c: &mut Ctx, t: u32, b: i32, cur: i32, x: i32, y: i32) {
    let x = x.wrapping_add(c.i16(g_TkMenuKaizouRowsPos + pt16s::X) as i32);
    let mut y = y.wrapping_add(c.i16(g_TkMenuKaizouRowsPos + pt16s::Y) as i32);
    for i in -1i32..10 {
        menu_kaizou_draw_row(c, t, x, y, i.wrapping_add(cur), b);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y = y.wrapping_add(32);
    }
}

pub fn menu_kaizou_draw_weapon_abilities(c: &mut Ctx, i: i32) {
    let id = weapon_id(c, i);
    let (p, _) = save_weapon(c, id);
    if c.u8(p + save_equipment::OCCUPIED) == 0 {
        return;
    }
    let mut x = c.i16(g_TkMenuKaizouAbilityPos) as i32;
    let mut y = c.i16(g_TkMenuKaizouAbilityPos + 2) as i32;
    let mut j = 0i32;
    while j < c.u8(p + save_equipment::SLOTS) as i32 {
        call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0x10i32.into()]);
        let ofs_x = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
        let ofs_y = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
        call::<()>(c, F_TkMn2DrawShapeXY, &[x.wrapping_add(ofs_x).wrapping_add(0x58).into(), y.wrapping_add(ofs_y).into(), 0xd7i32.into()]);
        j += 1;
        y = y.wrapping_add(0x20);
    }
    x = c.i16(g_TkMenuKaizouAbilityPos) as i32;
    y = c.i16(g_TkMenuKaizouAbilityPos + 2) as i32;
    j = 0;
    while j < 4 {
        let ability = c.u16(p + save_equipment::ABILITIES + (j as u32).wrapping_mul(2));
        if ability != 0 && ability != 0xff {
            call::<()>(c, F_TkMenuDrawMenuAbility, &[(ability as i32).into(), x.into(), y.into(), 0i32.into()]);
        }
        j += 1;
        y = y.wrapping_add(0x20);
    }
}

pub fn menu_kaizou_draw_cursor(c: &mut Ctx, o: u32, a1: i32, a2: i32) {
    let sel = c.i16(o + task::SELECTION) as i32;
    let first = c.i16(o + task::FIRST_ROW) as i32;
    let yy = a2.wrapping_add(sel.wrapping_sub(first).wrapping_shl(5));
    call::<()>(c, F_TkMn2DrawHandCursor, &[a1.into(), yy.into(), 0i32.into()]);
}

pub fn menu_kaizou_draw(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    let y = c.i16(g_TkMenuKaizouRowsPos + pt16s::Y) as i32;
    let first = c.i16(t + task::FIRST_ROW);
    let target = c.i16(t + task::TARGET_ROW);
    let tr = c.i16(t + task::TRANSITION) as i32;
    if first == target {
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 0i32.into(), tr.into()]);
        menu_kaizou_draw_rows(c, t, 0, first as i32, 0, -0x20);
    } else {
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 1i32.into(), tr.into()]);
        menu_kaizou_draw_rows(c, t, 1, first as i32, 0, -0x20);
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 2i32.into(), tr.into()]);
        let ofs = 0i32.wrapping_sub(tr.wrapping_mul(0x120)) / 0x1000 - 0x20;
        menu_kaizou_draw_rows(c, t, 2, target as i32, 0, ofs);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let rx = c.i16(g_TkMenuKaizouRowsPos + pt16s::X) as i32;
    let ry = c.i16(g_TkMenuKaizouRowsPos + pt16s::Y) as i32;
    menu_kaizou_draw_cursor(c, t, rx.wrapping_add(0xc), ry.wrapping_add(1));
    let r0 = c.i16(g_TkMenuKaizouScrollBarRect) as i32;
    let r1 = c.i16(g_TkMenuKaizouScrollBarRect + 2) as i32;
    let r2 = c.i16(g_TkMenuKaizouScrollBarRect + 4) as i32;
    let r3 = c.i16(g_TkMenuKaizouScrollBarRect + 6) as i32;
    let extent = c.u16(t + task::EXTENT);
    let count = c.u16(t + task::ITEM_COUNT);
    call::<()>(c, F_TkMn2DrawVertBar, &[r0.into(), r1.into(), r2.into(), r3.into(), (first as i32).into(), extent.into(), count.into()]);
    let bx = c.i16(g_TkMenuKaizouFrameRectB) as i32;
    let by = c.i16(g_TkMenuKaizouFrameRectB + 2) as i32;
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[bx.into(), by.into(), 7i32.into()]);
    let ax = c.i16(g_TkMenuKaizouFrameRectA) as i32;
    let ay = c.i16(g_TkMenuKaizouFrameRectA + 2) as i32;
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ax.into(), ay.into(), 6i32.into()]);
    let level = call::<i16>(c, F_TkMn2GetStatusBG, &[]);
    menu_kaizou_draw_status_bg(c, level as i32);
    let sel = c.i16(t + task::SELECTION) as i32;
    menu_kaizou_draw_weapon_abilities(c, sel);
    let ix = c.i16(g_TkMenuKaizouIconPos) as i32;
    let iy = c.i16(g_TkMenuKaizouIconPos + 2) as i32;
    let byte4 = menu_kaizou_weapon_byte4(c, t);
    call::<()>(c, F_TkMn2DrawChrStatusPlate, &[ix.into(), iy.into(), byte4.into()]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_kaizou_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_kaizou_reset_state(c: &mut Ctx, _window: u32) {
    c.set_int(g_MenuKaizouState, 0);
}

pub fn menu_kaizou_is_selectable(c: &mut Ctx, _window: u32, i: i32, _action: i32) -> i32 {
    let id = weapon_id(c, i);
    (menu_equip_is_selectable(c, id, 1) != 0) as i32
}

pub fn menu_kaizou_open_window(c: &mut Ctx) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_u8(t + task::LAYER, 1);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::ON_REGISTER, F_MenuKaizou_ResetState);
    c.set_word(t + task::UPDATE, F_UpdateGearCustomizationMenuState);
    c.set_word(t + task::DRAW, F_MenuKaizou_Draw);
    c.set_word(t + task::CAN_CLOSE, F_MenuKaizou_WindowCanClose);
    c.set_word(t + task::CONTROL, F_MenuKaizou_IsSelectable);
    c.set_u8(t + task::OWNER, 1);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let count = c.int(g_MenuKaizouWeaponCount);
    c.set_u16(t + task::ITEM_COUNT, count as u16);
    c.set_u8(t + task::GROUP, 3);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u16(t + task::EXTENT, 9);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_word(g_MenuKaizouWeaponWindow, t);
}

pub fn menu_kaizou_restart_weapon_list(c: &mut Ctx) {
    let w = c.word(g_MenuKaizouWeaponWindow);
    if w != 0 {
        call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
    }
}

pub fn tk_menu_kaizou_close_window(c: &mut Ctx) {
    let w = c.word(g_MenuKaizouWeaponWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_MenuKaizouWeaponWindow, 0);
    }
}

pub fn menu_kaizou_list_window_ctrl(c: &mut Ctx, o: u32) {
    call::<()>(c, F_TkMenuCtrlSelFileWindow, &[o.into()]);
    call::<()>(c, F_TkMn2DrawSelItemsHelp, &[o.into()]);
}

pub fn menu_kaizou_item_usable(c: &mut Ctx, _window: u32, idx: i32, _action: i32) -> i32 {
    let e = SYS_TBL.wrapping_add((idx as u32).wrapping_mul(4));
    (c.u8(e + list_row::B3) != 0xff) as i32
}

pub fn menu_kaizou_draw_weapon_title(c: &mut Ctx, x: i32, y: i32, i: i32) {
    let id = weapon_id(c, i);
    let (_, name) = save_weapon(c, id);
    call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0i32.into()]);
    let ofs_x = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
    let ofs_y = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
    call::<()>(c, F_TkMn2DrawShapeXY, &[x.wrapping_add(ofs_x).wrapping_add(0x58).into(), y.wrapping_add(ofs_y).into(), 0xd7i32.into()]);
    call::<()>(c, F_TkMn2DrawMesL, &[x.wrapping_add(0x1d).into(), y.wrapping_add(1).into(), name.into(), 0i32.into()]);
}

pub fn menu_kaizou_item_draw_row(c: &mut Ctx, t: u32, x: i32, y: i32, index: i32, page: i32) {
    let mut y = y;
    if page == 0 {
        let tr = c.i16(t + task::TRANSITION) as i32;
        y = y.wrapping_sub(tr / 128);
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if index >= 0 && index < count {
        let entry = SYS_TBL.wrapping_add((index as u32).wrapping_mul(4));
        call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0x10i32.into()]);
        let ofs_x = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
        let ofs_y = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
        call::<()>(c, F_TkMn2DrawShapeXY, &[x.wrapping_add(ofs_x).wrapping_add(0x58).into(), y.wrapping_add(ofs_y).into(), 0xd7i32.into()]);
        if c.u8(entry + list_row::B3) != 0xff {
            let ty = c.u8(entry + list_row::B2) as i32;
            let mut mode = 1i32;
            if ty >= 9 {
                mode = 0;
                if ty != 11 {
                    mode = 1;
                }
            }
            let id = c.u16(entry + list_row::ID) as i32;
            call::<()>(c, F_TkMenuDrawMenuAbility, &[id.into(), x.into(), y.into(), mode.into()]);
        }
    }
}

pub fn menu_kaizou_item_draw_cursor(c: &mut Ctx, o: u32, a1: i32, a2: i32) {
    menu_kaizou_draw_cursor(c, o, a1, a2);
}

pub fn menu_kaizou_item_draw_rows(c: &mut Ctx, t: u32, arg1: i32, arg2: i32, arg3: i32, arg4: i32) {
    let mut row = -1i32;
    let x = arg3.wrapping_add(c.i16(g_TkMenuKaizouRowsPos + pt16s::X) as i32);
    let mut y = arg4.wrapping_add(c.i16(g_TkMenuKaizouRowsPos + pt16s::Y) as i32);
    loop {
        let temp = row.wrapping_add(arg2);
        menu_kaizou_item_draw_row(c, t, x, y, temp, arg1);
        row += 1;
        y = y.wrapping_add(0x20);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        if row >= 10 {
            break;
        }
    }
}

pub fn draw_gear_customization_menu(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let sel = c.i16(t + task::SELECTION) as i32;
    let row = SYS_TBL.wrapping_add((sel as u32).wrapping_mul(4));
    let (item, cost) = if c.u8(row + list_row::B3) != 0xff {
        let b3 = c.u8(row + list_row::B3) as u32;
        let base = call::<u32>(c, F_TkMn2GetKaizou, &[]);
        let tbl = base.wrapping_add(b3.wrapping_mul(upgrade::SIZE));
        let material = c.u16(tbl + upgrade::MATERIAL_ID) as i32;
        let amount = c.u8(tbl + upgrade::AMOUNT) as i32;
        (material, amount)
    } else {
        (-1, 100)
    };
    if item >= 0 {
        let px = c.i16(g_TkMn2KaizouItemPlate + flag_rec::RECT) as i32;
        let py = c.i16(g_TkMn2KaizouItemPlate + flag_rec::RECT + 2) as i32;
        call::<()>(c, F_TkMn2ItemRequireWindow, &[px.into(), py.into(), item.into(), cost.into(), 0i32.into()]);
        let mx = c.i16(g_TkMenuKaizouMojiPlate3Rect) as i32;
        let my = c.i16(g_TkMenuKaizouMojiPlate3Rect + 2) as i32;
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[mx.into(), my.into(), 0x10i32.into()]);
    }
    call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    let ax = c.i16(g_TkMenuKaizouFrameRectA) as i32;
    let ay = c.i16(g_TkMenuKaizouFrameRectA + 2) as i32;
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ax.into(), ay.into(), 7i32.into()]);
    let y = c.i16(g_TkMenuKaizouRowsPos + pt16s::Y) as i32;
    let first = c.i16(t + task::FIRST_ROW);
    let target = c.i16(t + task::TARGET_ROW);
    let tr = c.i16(t + task::TRANSITION) as i32;
    if first == target {
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 0i32.into(), tr.into()]);
        menu_kaizou_item_draw_rows(c, t, 0, first as i32, 0, -0x20);
    } else {
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 1i32.into(), tr.into()]);
        menu_kaizou_item_draw_rows(c, t, 1, first as i32, 0, -0x20);
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), 2i32.into(), tr.into()]);
        let ofs = 0i32.wrapping_sub(tr.wrapping_mul(0x120)) / 0x1000 - 0x20;
        menu_kaizou_item_draw_rows(c, t, 2, target as i32, 0, ofs);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let rx = c.i16(g_TkMenuKaizouRowsPos + pt16s::X) as i32;
    let ry = c.i16(g_TkMenuKaizouRowsPos + pt16s::Y) as i32;
    menu_kaizou_item_draw_cursor(c, t, rx.wrapping_add(0xc), ry.wrapping_add(1));
    let r0 = c.i16(g_TkMenuKaizouScrollBarRect) as i32;
    let r1 = c.i16(g_TkMenuKaizouScrollBarRect + 2) as i32;
    let r2 = c.i16(g_TkMenuKaizouScrollBarRect + 4) as i32;
    let r3 = c.i16(g_TkMenuKaizouScrollBarRect + 6) as i32;
    let extent = c.u16(t + task::EXTENT);
    let count = c.u16(t + task::ITEM_COUNT);
    call::<()>(c, F_TkMn2DrawVertBar, &[r0.into(), r1.into(), r2.into(), r3.into(), (first as i32).into(), extent.into(), count.into()]);
    let tx = c.i16(g_TkMenuKaizouWeaponTitlePos) as i32;
    let ty = c.i16(g_TkMenuKaizouWeaponTitlePos + 2) as i32;
    let weapon_win = c.word(g_MenuKaizouWeaponWindow);
    let wsel = c.i16(weapon_win + task::SELECTION) as i32;
    menu_kaizou_draw_weapon_title(c, tx, ty, wsel);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_kaizou_list_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_kaizou_list_window_init(c: &mut Ctx, o: u32) {
    c.set_int(o + task::STATE, 0);
}

pub fn menu_kaizou_open_list_window(c: &mut Ctx, a: i32) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    menu_kaizou_build_item_list(c, a);
    c.set_int(t + task::MENU_WORDS, a);
    c.set_u8(t + task::LAYER, 3);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::ON_REGISTER, F_MenuKaizou_ListWindowInit);
    c.set_word(t + task::UPDATE, F_MenuKaizou_ListWindowCtrl);
    c.set_word(t + task::DRAW, F_DrawGearCustomizationMenu);
    c.set_word(t + task::CAN_CLOSE, F_MenuKaizou_ListWindowCanClose);
    c.set_word(t + task::CONTROL, F_MenuKaizou_ItemUsable);
    c.set_u8(t + task::OWNER, 2);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let n = call::<i32>(c, F_TkMn2GetListCount, &[]);
    c.set_u16(t + task::ITEM_COUNT, n as u16);
    c.set_u8(t + task::GROUP, 3);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u16(t + task::EXTENT, 9);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuKaizouSeqScene23.into()]);
    c.set_word(g_MenuKaizouItemWindow, t);
}

pub fn menu_kaizou_restart_item_list(c: &mut Ctx) {
    let w = c.word(g_MenuKaizouItemWindow);
    if w != 0 {
        call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
    }
}

pub fn tk_menu_kaizou_close_window2(c: &mut Ctx) {
    let w = c.word(g_MenuKaizouItemWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_MenuKaizouItemWindow, 0);
    }
}

pub fn tk_menu_ctrl_kaizou(c: &mut Ctx, o: u32) {
    let state = o + task::CONTROL;
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let s = c.int(state);
    // Cases 0 and 1 fall through; cases 2 and 3 fall through into case 4.
    match s {
        0 => {
            menu_kaizou_open_window(c);
            c.set_int(state, 1);
            let win = c.word(g_MenuKaizouWeaponWindow);
            if c.i8(win + task::SELECTION_STEP) < 0 {
                c.set_int(state, 2);
            }
        }
        1 => {
            let win = c.word(g_MenuKaizouWeaponWindow);
            if c.i8(win + task::SELECTION_STEP) < 0 {
                c.set_int(state, 2);
            }
        }
        2 => {
            c.set_int(state, 3);
            c.set_int(state, 4);
            call::<()>(c, F_TkMenuMainSleepMenu, &[9i32.into()]);
            call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
        }
        3 => {
            c.set_int(state, 4);
            call::<()>(c, F_TkMenuMainSleepMenu, &[9i32.into()]);
            call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
        }
        4 => {
            call::<()>(c, F_TkMenuMainSleepMenu, &[9i32.into()]);
            call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
        }
        _ => {}
    }
}

pub fn menu_kaizou_draw_empty_packet(c: &mut Ctx) {
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_kaizou_init_scene(c: &mut Ctx) {
    tk_menu_kaizou_load_layout(c);
}

pub fn menu_kaizou_init_list(c: &mut Ctx, o: u32) {
    c.set_int(o + task::CONTROL, 0);
    let (list, count) = with_stack(c, 4, |c, cnt| {
        let l = call::<u32>(c, F_MsGetSaveWeaponList, &[(-1i32).into(), (-1i32).into(), 0i32.into(), cnt.into()]);
        (l, c.int(cnt))
    });
    c.set_word(g_MenuKaizouWeaponList, list);
    let mut i = count.wrapping_sub(1);
    while i > 0 {
        let id = weapon_id(c, i);
        let (p, _) = save_weapon(c, id);
        if c.u8(p + save_equipment::OCCUPIED) != 0 {
            i = i.wrapping_add(1);
            break;
        }
        i -= 1;
    }
    c.set_int(g_MenuKaizouWeaponCount, i);
    call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuKaizouSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuKaizouSeqScene21.into()]);
}

pub fn menu_kaizou_exit(c: &mut Ctx) {
    call::<()>(c, F_TkMsSetSaveParamAll, &[]);
    tk_menu_kaizou_close_window(c);
    call::<()>(c, F_AtelRegistCallbackQue2, &[0i32.into(), F_TkMn2ArmsRefreshArms.into(), g_TkMenuKaizouModelQueueName.into()]);
    call::<i32>(c, F_TkMn2InitStatusBG, &[]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuKaizouSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuKaizouSeqScene21.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuKaizouSeqScene23.into()]);
}

pub fn menu_kaizou_remove_nop(_c: &mut Ctx) {}

pub fn func_00232c80(_c: &mut Ctx) -> i32 {
    1
}

game! {
    F_TkMenuKaizouLoadLayout => tk_menu_kaizou_load_layout();
    F_MenuKaizou_AddAbility => menu_kaizou_add_ability(u32, i32);
    F_MenuKaizou_BuildItemList => menu_kaizou_build_item_list(i32);
    F_MenuEquip_IsSelectable => menu_equip_is_selectable(i32, i32) -> i32;
    F_UpdateGearCustomizationMenuState => update_gear_customization_menu_state(u32);
    F_MenuKaizou_WeaponByte4 => menu_kaizou_weapon_byte4(u32) -> i32;
    F_MenuKaizou_DrawStatusBG => menu_kaizou_draw_status_bg(i32);
    F_MenuKaizou_DrawRow => menu_kaizou_draw_row(u32, i32, i32, i32, i32);
    F_MenuKaizou_DrawRows => menu_kaizou_draw_rows(u32, i32, i32, i32, i32);
    F_MenuKaizou_DrawWeaponAbilities => menu_kaizou_draw_weapon_abilities(i32);
    F_MenuKaizou_DrawCursor => menu_kaizou_draw_cursor(u32, i32, i32);
    F_MenuKaizou_Draw => menu_kaizou_draw(u32);
    F_MenuKaizou_WindowCanClose => menu_kaizou_window_can_close(u32) -> i32;
    F_MenuKaizou_ResetState => menu_kaizou_reset_state(u32);
    F_MenuKaizou_IsSelectable => menu_kaizou_is_selectable(u32, i32, i32) -> i32;
    F_MenuKaizou_OpenWindow => menu_kaizou_open_window();
    F_MenuKaizou_RestartWeaponList => menu_kaizou_restart_weapon_list();
    F_TkMenuKaizouCloseWindow => tk_menu_kaizou_close_window();
    F_MenuKaizou_ListWindowCtrl => menu_kaizou_list_window_ctrl(u32);
    F_MenuKaizou_ItemUsable => menu_kaizou_item_usable(u32, i32, i32) -> i32;
    F_MenuKaizou_DrawWeaponTitle => menu_kaizou_draw_weapon_title(i32, i32, i32);
    F_MenuKaizouItem_DrawRow => menu_kaizou_item_draw_row(u32, i32, i32, i32, i32);
    F_MenuKaizouItem_DrawCursor => menu_kaizou_item_draw_cursor(u32, i32, i32);
    F_MenuKaizouItem_DrawRows => menu_kaizou_item_draw_rows(u32, i32, i32, i32, i32);
    F_DrawGearCustomizationMenu => draw_gear_customization_menu(u32);
    F_MenuKaizou_ListWindowCanClose => menu_kaizou_list_window_can_close(u32) -> i32;
    F_MenuKaizou_ListWindowInit => menu_kaizou_list_window_init(u32);
    F_MenuKaizou_OpenListWindow => menu_kaizou_open_list_window(i32);
    F_MenuKaizou_RestartItemList => menu_kaizou_restart_item_list();
    F_TkMenuKaizouCloseWindow2 => tk_menu_kaizou_close_window2();
    F_TkMenuCtrlKaizou => tk_menu_ctrl_kaizou(u32);
    F_MenuKaizou_DrawEmptyPacket => menu_kaizou_draw_empty_packet();
    F_MenuKaizou_InitScene => menu_kaizou_init_scene();
    F_MenuKaizou_InitList => menu_kaizou_init_list(u32);
    F_MenuKaizou_Exit => menu_kaizou_exit();
    F_MenuKaizou_RemoveNop => menu_kaizou_remove_nop();
    F_func_00232C80 => func_00232c80() -> i32;
}
