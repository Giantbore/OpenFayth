//! Equipment menu: weapon and armor list, equip screen state machine, and refresh of the characters' arm models.
use crate::prelude::*;

mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CONTROL_STEP: u32 = 0x1c;
    pub const CONTROL_CHECK: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const RESULTS: u32 = 0x2c;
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
    pub const X: u32 = 0x4a;
    pub const Y: u32 = 0x4c;
}

mod save {
    pub const SLOTS: u32 = 0x0b;
    pub const ABILITIES: u32 = 0x0e;
}

mod row {
    pub const ID: u32 = 0x00;
}

mod actor {
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_ID: u32 = 0xa8;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const CHARACTERS: u32 = 0xaf4;
    pub const ELEMENT_IDS: u32 = 0xafc;
    pub const MODEL_IDS: u32 = 0xb04;
    pub const CLIP_FLAGS: u32 = 0xb08;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
}

const ATEL_BIND_CHARACTER: u8 = 1;
const ROW_SIZE: u32 = 4;
const SYS_TBL: u32 = 0x01D5_7300;

pub fn tk_menu_equip_load_layout(c: &mut Ctx) {
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuEquipSeqRectSomojiplt.into(), g_TkMenuEquipFrameRectA.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuEquipSeqPosSobiplt.into(), g_TkMenuEquipListPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuEquipSeqRectSomojiplt2.into(), g_TkMenuEquipFrameRectB.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuEquipSeqPosSoabplt.into(), g_TkMenuEquipAbilityPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuEquipSeqRectSoscrol.into(), g_TkMenuEquipScrollBarRect.into()]);
}

pub fn menu_weapon_build_kind_list(c: &mut Ctx, _a: i32, b: i32) {
    call::<()>(c, F_TkMn2BuildItemList_thunk, &[0x14i32.into(), b.into()]);
    let count = call::<i32>(c, F_TkMn2GetListMax, &[]);
    c.set_int(g_TkMenuWeaponKindCount, count);
}

pub fn menu_equip_draw_weapon_abilities(c: &mut Ctx) {
    let gear = c.int(g_TkMenuEquipAbilityGear);
    if gear != 0xFF {
        with_stack(c, 4, |c, buf| {
            let w = call::<u32>(c, F_MsGetSaveWeapon, &[gear.into(), buf.into()]);
            let mut x = c.i16(g_TkMenuEquipAbilityPos) as i32;
            let mut y = c.i16(g_TkMenuEquipAbilityPos + 2) as i32;
            let mut i = 0i32;
            while i < c.u8(w + save::SLOTS) as i32 {
                call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0x10i32.into()]);
                let sx = x + c.i16(g_TkMenuWeaponAbilityIconOfs) as i32 + 0x58;
                let sy = y + c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
                call::<()>(c, F_TkMn2DrawShapeXY, &[sx.into(), sy.into(), 0xD7i32.into()]);
                i += 1;
                y += 0x20;
            }
            x = c.i16(g_TkMenuEquipAbilityPos) as i32;
            y = c.i16(g_TkMenuEquipAbilityPos + 2) as i32;
            let mut k = 0u32;
            while k < 4 {
                let id = c.u16(w + save::ABILITIES + k * 2) as i32;
                if id != 0 && id != 0xFF {
                    call::<()>(c, F_TkMenuDrawMenuAbility, &[id.into(), x.into(), y.into(), 0i32.into()]);
                }
                k += 1;
                y += 0x20;
            }
        });
    }
}

pub fn tk_menu_equip_draw_cursor(c: &mut Ctx) -> i32 {
    // On EE, NO_RESULT is a bare return: v0 keeps the last comparison result (1 when the fade is below 0x1000).
    if c.int(g_TkMenuEquipFade) < 0x1000 {
        return 1;
    }
    with_stack(c, 4, |c, v| {
        let is_armor = c.int(g_TkMenuEquipIsArmor);
        call::<()>(c, F_TkMn2GetStatusWeaponMesPos, &[v.into(), is_armor.into()]);
        let x = c.i16(v) as i32;
        let y = c.i16(v + 2) as i32;
        let open = c.int(g_TkMenuEquipListOpen);
        call::<()>(c, F_TkMn2DrawHandCursor, &[x.into(), y.into(), open.into()]);
    });
    0
}

pub fn menu_weapon_draw_row(c: &mut Ctx, t: u32, x: i32, y: i32, i: i32, b: i32) {
    let mut y = y;
    if b == 0 {
        y -= c.i16(t + task::TRANSITION) as i32 / 128;
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if i >= 0 && i < count {
        let e = SYS_TBL.wrapping_add((i as u32).wrapping_mul(ROW_SIZE));
        call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0i32.into()]);
        let sx = x + c.i16(g_TkMenuWeaponAbilityIconOfs) as i32 + 0x58;
        let sy = y + c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
        call::<()>(c, F_TkMn2DrawShapeXY, &[sx.into(), sy.into(), 0xD7i32.into()]);
        if c.u16(e + row::ID) != 0 {
            let id = c.u16(e + row::ID);
            with_stack(c, 4, |c, buf| {
                call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), buf.into()]);
            });
            let id = c.u16(e + row::ID);
            call::<()>(c, F_TkMn2DrawMenuWeapon, &[id.into(), x.into(), y.into(), 0i32.into()]);
        }
    }
}

pub fn menu_weapon_draw_list_cursor(c: &mut Ctx, o: u32, a1: i32, a2: i32) {
    let rows = c.i16(o + task::SELECTION) as i32 - c.i16(o + task::FIRST_ROW) as i32;
    let y = a2 + rows.wrapping_shl(5);
    call::<()>(c, F_TkMn2DrawHandCursor, &[a1.into(), y.into(), 0i32.into()]);
}

pub fn menu_weapon_draw_rows(c: &mut Ctx, t: u32, b: i32, first_row: i32, x: i32, y: i32) {
    let x = x + c.i16(g_TkMenuEquipListPos) as i32;
    let mut y = y + c.i16(g_TkMenuEquipListPos + 2) as i32;
    for i in -1..6 {
        menu_weapon_draw_row(c, t, x, y, i + first_row, b);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y += 0x20;
    }
}

pub fn menu_weapon_draw_list(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    if c.i16(t + task::FIRST_ROW) == c.i16(t + task::TARGET_ROW) {
        let y = c.i16(g_TkMenuEquipListPos + 2) as i32;
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0xA0i32.into(), 0i32.into(), tr.into()]);
        let first = c.i16(t + task::FIRST_ROW) as i32;
        menu_weapon_draw_rows(c, t, 0, first, 0, -0x20);
    } else {
        let y = c.i16(g_TkMenuEquipListPos + 2) as i32;
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0xA0i32.into(), 1i32.into(), tr.into()]);
        let first = c.i16(t + task::FIRST_ROW) as i32;
        menu_weapon_draw_rows(c, t, 1, first, 0, -0x20);
        let y = c.i16(g_TkMenuEquipListPos + 2) as i32;
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0xA0i32.into(), 2i32.into(), tr.into()]);
        let target = c.i16(t + task::TARGET_ROW) as i32;
        let tr = c.i16(t + task::TRANSITION) as i32;
        menu_weapon_draw_rows(c, t, 2, target, 0, (-(tr * 0xA0)) / 4096 - 0x20);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let px = c.i16(g_TkMenuEquipListPos) as i32 + 0xC;
    let py = c.i16(g_TkMenuEquipListPos + 2) as i32 + 1;
    menu_weapon_draw_list_cursor(c, t, px, py);
    let r0 = c.i16(g_TkMenuEquipScrollBarRect) as i32;
    let r1 = c.i16(g_TkMenuEquipScrollBarRect + 2) as i32;
    let r2 = c.i16(g_TkMenuEquipScrollBarRect + 4) as i32;
    let r3 = c.i16(g_TkMenuEquipScrollBarRect + 6) as i32;
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let extent = c.u16(t + task::EXTENT) as i32;
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    call::<()>(c, F_TkMn2DrawVertBar, &[r0.into(), r1.into(), r2.into(), r3.into(), first.into(), extent.into(), count.into()]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_equip_weapon_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_equip_weapon_window_init(c: &mut Ctx, o: u32) {
    c.set_int(o + task::STATE, 0);
}

pub fn menu_equip_weapon_selection_check(_c: &mut Ctx, _window: u32, _index: i32, _action: i32) -> i32 {
    1
}

pub fn menu_equip_open_weapon_window(c: &mut Ctx, a: i32, b: i32) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    menu_weapon_build_kind_list(c, a, b);
    c.set_u8(t + task::OWNER, 2);
    c.set_u8(t + task::LAYER, 1);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_word(t + task::UPDATE, F_TkMenuCtrlSelFileWindow);
    c.set_word(t + task::DRAW, F_MenuWeapon_DrawList);
    c.set_word(t + task::CAN_CLOSE, F_MenuEquip_WeaponWindowCanClose);
    c.set_word(t + task::CONTROL_CHECK, F_MenuEquip_WeaponSelectionCheck);
    c.set_word(t + task::ON_REGISTER, F_MenuEquip_WeaponWindowInit);
    let count = c.int(g_TkMenuWeaponKindCount);
    c.set_u16(t + task::ITEM_COUNT, count as u16);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_u8(t + task::GROUP, 3);
    c.set_u16(t + task::EXTENT, 5);
    c.set_u16(t + task::X, 0x1D);
    c.set_u16(t + task::Y, 0x32);
    c.set_u8(t + task::PLAY_SOUND, 0);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_word(g_TkMenuEquipWeaponWindow, t);
}

pub fn tk_menu_equip_clear_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuEquipWeaponWindow);
    if w != 0 {
        c.set_u8(w + task::SELECTION_STEP, 0);
        c.set_int(w + task::STATE, 0);
    }
}

pub fn tk_menu_equip_close_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuEquipWeaponWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuEquipWeaponWindow, 0);
    }
}

pub fn menu_equip_is_armor_mode(c: &mut Ctx) -> i32 {
    (c.int(g_TkMenuEquipIsArmor) != 0) as i32
}

pub fn menu_equip_pick_item(c: &mut Ctx) {
    let w = c.word(g_TkMenuEquipWeaponWindow);
    let sel = c.i16(w + task::SELECTION) as i32;
    let e = SYS_TBL.wrapping_add((sel as u32).wrapping_mul(ROW_SIZE));
    if c.u16(e + row::ID) != 0 {
        let id = c.u16(e + row::ID) as i32;
        c.set_int(g_TkMenuEquipAbilityGear, id);
    } else {
        c.set_int(g_TkMenuEquipAbilityGear, 0xFF);
    }
}

pub fn tk_mn2_arms_refresh_arms(c: &mut Ctx, stp: u32) -> i32 {
    let mut ret = 0;
    let prev_ctrl = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let total = call::<i32>(c, F_AtelGetTotalActorNumber2, &[]);
    let mut st = c.int(stp);
    loop {
        match st {
            0 => {
                c.set_int(g_TkMn2ArmsRefreshIndex, -1);
                c.set_int(stp, 9);
                st = 9;
                continue;
            }
            1 => {
                c.set_int(stp, 9);
                st = 9;
                continue;
            }
            9 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex).wrapping_add(1);
                c.set_int(g_TkMn2ArmsRefreshIndex, index);
                if index < total {
                    let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                    let id = call::<i32>(c, F_AtelGetBoundPcId, &[w.into()]);
                    let mut ok = false;
                    if c.u8(w + actor::BINDING_TYPE) == ATEL_BIND_CHARACTER && c.word(w + actor::CHARACTER) != 0 {
                        ok = true;
                        if (id as u32) >= 7 {
                            ok = false;
                        }
                    }
                    if ok {
                        c.set_int(stp, 2);
                        st = 2;
                    } else {
                        st = 9;
                    }
                    continue;
                } else {
                    st = 10;
                    continue;
                }
            }
            2 => {
                st = 3;
                continue;
            }
            3 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex);
                let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                let id = call::<i32>(c, F_AtelGetBoundPcId, &[w.into()]);
                let mask = c.u16(w + actor::ATTACHMENT_MASK);
                let same_weapon = if (mask & 1) == 0 {
                    true
                } else {
                    let cur = c.int(g_TkMenuEquipCharWeaponIds.wrapping_add((id as u32).wrapping_mul(4)));
                    let got = call::<i32>(c, F_TkMenuGetWeapon, &[id.into()]);
                    cur == got
                };
                if same_weapon {
                    st = 6;
                    continue;
                }
                let ch0 = c.word(w + actor::CHARACTERS);
                if ch0 != 0 {
                    call::<()>(c, F_TkCh_Dispose, &[ch0.into()]);
                }
                let model0 = c.u16(w + actor::MODEL_IDS);
                call::<i32>(c, F_ChN_DataDispose, &[model0.into(), 0i32.into()]);
                c.set_word(w + actor::CHARACTERS, 0);
                let weapon_model = call::<i32>(c, F_MsGetSaveChrWeaponModel, &[id.into()]);
                c.set_u16(w + actor::MODEL_IDS, weapon_model as u16);
                let model0 = c.u16(w + actor::MODEL_IDS);
                call::<i32>(c, F_Ch_DataRead, &[model0.into()]);
                c.set_int(stp, 4);
                st = 4;
                continue;
            }
            4 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex);
                let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                let model0 = c.u16(w + actor::MODEL_IDS);
                if call::<i32>(c, F_Ch_DataReadSync, &[model0.into()]) == 1 {
                    break;
                }
                st = 5;
                continue;
            }
            5 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex);
                let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                let model0 = c.u16(w + actor::MODEL_IDS);
                let ch = call::<u32>(c, F_TkCh_Allocate, &[model0.into()]);
                c.set_word(w + actor::CHARACTERS, ch);
                call::<()>(c, F_Ch_SoundSetId, &[ch.into(), 0xFi32.into()]);
                let bid = c.u16(w + actor::BINDING_ID) as i32;
                let character = c.word(w + actor::CHARACTER);
                let elem = c.int(w + actor::ELEMENT_IDS);
                call::<()>(c, F_TkCh_BindToElem, &[bid.into(), ch.into(), character.into(), elem.into(), 0i32.into()]);
                let enabled = (c.word(w + actor::CLIP_FLAGS) & 1) as i32;
                call::<i32>(c, F_Ch_EnClip, &[ch.into(), enabled.into()]);
                let mode = ((c.word(w + actor::CLIP_FLAGS) >> 1) & 1) as i32;
                call::<()>(c, F_Ch_Vu1SetClipmode, &[ch.into(), mode.into()]);
                st = 6;
                continue;
            }
            6 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex);
                let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                let id = call::<i32>(c, F_AtelGetBoundPcId, &[w.into()]);
                let mask = c.u16(w + actor::ATTACHMENT_MASK);
                if (mask & 2) != 0 {
                    let cur = c.int(g_TkMenuEquipCharArmorIds.wrapping_add((id as u32).wrapping_mul(4)));
                    let got = call::<i32>(c, F_TkMenuGetArmor, &[id.into()]);
                    if cur != got {
                        let ch1 = c.word(w + actor::CHARACTERS + 4);
                        if ch1 != 0 {
                            call::<()>(c, F_TkCh_Dispose, &[ch1.into()]);
                        }
                        let m1 = c.u16(w + actor::MODEL_IDS + 2);
                        if m1 != 0 {
                            call::<i32>(c, F_ChN_DataDispose, &[m1.into(), 0i32.into()]);
                        }
                        c.set_word(w + actor::CHARACTERS + 4, 0);
                        let armor_model = call::<i32>(c, F_MsGetSaveChrArmorModel, &[id.into()]);
                        c.set_u16(w + actor::MODEL_IDS + 2, armor_model as u16);
                        let m1 = c.u16(w + actor::MODEL_IDS + 2);
                        if m1 != 0 {
                            call::<i32>(c, F_Ch_DataRead, &[m1.into()]);
                            c.set_int(stp, 7);
                            break;
                        }
                        st = 9;
                        continue;
                    }
                    st = 9;
                    continue;
                }
                st = 9;
                continue;
            }
            7 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex);
                let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                let m1 = c.u16(w + actor::MODEL_IDS + 2);
                if call::<i32>(c, F_Ch_DataReadSync, &[m1.into()]) == 1 {
                    break;
                }
                st = 8;
                continue;
            }
            8 => {
                let index = c.int(g_TkMn2ArmsRefreshIndex);
                let w = call::<u32>(c, F_AtelGetBasicWork, &[index.into()]);
                let m1 = c.u16(w + actor::MODEL_IDS + 2);
                let ch = call::<u32>(c, F_TkCh_Allocate, &[m1.into()]);
                c.set_word(w + actor::CHARACTERS + 4, ch);
                call::<()>(c, F_Ch_SoundSetId, &[ch.into(), 0xFi32.into()]);
                let bid = c.u16(w + actor::BINDING_ID) as i32;
                let character = c.word(w + actor::CHARACTER);
                let elem = c.int(w + actor::ELEMENT_IDS + 4);
                call::<()>(c, F_TkCh_BindToElem, &[bid.into(), ch.into(), character.into(), elem.into(), 1i32.into()]);
                let enabled = (c.word(w + actor::CLIP_FLAGS + 4) & 1) as i32;
                call::<i32>(c, F_Ch_EnClip, &[ch.into(), enabled.into()]);
                let mode = ((c.word(w + actor::CLIP_FLAGS + 4) >> 1) & 1) as i32;
                call::<()>(c, F_Ch_Vu1SetClipmode, &[ch.into(), mode.into()]);
                st = 9;
                continue;
            }
            10 => {
                ret = 1;
                break;
            }
            _ => break,
        }
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[prev_ctrl.into()]);
    ret
}

pub fn tk_menu_ctrl_equip(c: &mut Ctx, t: u32) {
    let pad0 = call::<u16>(c, F_TOMenuGetControlPad, &[]) as i32;
    let pad_rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]) as i32;
    let pad_trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as i32;
    call::<()>(c, F_Menu_CursorEase, &[0i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into()]);
    let fade = c.int(g_TkMenuEquipFade).wrapping_add(c.int(g_TkMenuEquipFadeStep));
    let fade = if fade > 0x1000 { 0x1000 } else { fade };
    let fade = if fade < 0 { 0 } else { fade };
    c.set_int(g_TkMenuEquipFade, fade);

    let stp = t + task::CONTROL_STEP;
    let mut st = c.int(stp);
    loop {
        match st {
            0 => {
                let cur = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                let gear = if c.int(g_TkMenuEquipIsArmor) != 0 {
                    call::<i32>(c, F_TkMenuGetArmor, &[cur.into()])
                } else {
                    call::<i32>(c, F_TkMenuGetWeapon, &[cur.into()])
                };
                c.set_int(g_TkMenuEquipAbilityGear, gear);
                st = 1;
                continue;
            }
            1 => {
                if c.int(g_TkMenuEquipFade) < 0x1000 {
                    break;
                }
                c.set_int(stp, 2);
                break;
            }
            2 => {
                if call::<i32>(c, F_AtelCheckCallbackQue, &[0i32.into()]) != 0 {
                    break;
                }
                c.set_int(stp, 3);
                st = 3;
                continue;
            }
            3 => {
                c.set_int(stp, 5);
                break;
            }
            4 => {
                call::<()>(c, F_TkMenuRestartSubCmdWindow2, &[]);
                c.set_int(stp, 5);
                break;
            }
            5 => {
                c.set_int(stp, 6);
                break;
            }
            6 => {
                c.set_int(stp, 8);
                break;
            }
            7 => {
                let m = call::<u32>(c, F_TkMenuMainHelp, &[2i32.into()]);
                call::<()>(c, F_TkMenuSetHelpMessage, &[m.into()]);
                c.set_int(stp, 8);
                break;
            }
            8 => {
                c.set_int(stp, 9);
                break;
            }
            9 => {
                c.set_int(stp, 10);
                break;
            }
            10 => {
                let cur = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                let gear = if c.int(g_TkMenuEquipIsArmor) != 0 {
                    call::<i32>(c, F_TkMenuGetArmor, &[cur.into()])
                } else {
                    call::<i32>(c, F_TkMenuGetWeapon, &[cur.into()])
                };
                c.set_int(g_TkMenuEquipAbilityGear, gear);
                if (pad_trg & 0x40) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000004u32.into()]);
                    c.set_int(stp, 13);
                    break;
                }
                if (pad_trg & 0x20) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000001u32.into()]);
                    c.set_int(stp, 11);
                    break;
                }
                if (pad_rep & 0x5000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000001u32.into()]);
                    let armor = c.int(g_TkMenuEquipIsArmor);
                    c.set_int(g_TkMenuEquipIsArmor, (armor == 0) as i32);
                    break;
                }
                if call::<i32>(c, F_TkMenuGetPlayerListMax, &[]) < 2 {
                    break;
                }
                if call::<i32>(c, F_TkMenuGetPlayerSwitchEnabled, &[]) == 0 {
                    break;
                }
                if (pad_rep & 4) != 0 && pad0 == 4 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000004u32.into()]);
                    call::<()>(c, F_TkMenuSetPrevPlayer, &[]);
                    break;
                }
                if (pad_rep & 8) != 0 && pad0 == 8 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000004u32.into()]);
                    call::<()>(c, F_TkMenuSetNextPlayer, &[]);
                    break;
                }
                break;
            }
            11 => {
                c.set_int(stp, 12);
                c.set_int(stp, 15);
                break;
            }
            12 => {
                c.set_int(stp, 15);
                break;
            }
            13 => {
                c.set_int(stp, 14);
                break;
            }
            14 => {
                c.set_int(stp, 28);
                break;
            }
            15 => {
                let ty = menu_equip_is_armor_mode(c);
                let cur = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                menu_equip_open_weapon_window(c, cur, ty);
                c.set_int(g_TkMenuEquipListOpen, 1);
                c.set_int(stp, 17);
                break;
            }
            16 => {
                tk_menu_equip_clear_window(c);
                c.set_int(stp, 17);
                break;
            }
            17 => {
                c.set_int(stp, 18);
                break;
            }
            18 => {
                c.set_int(stp, 19);
                break;
            }
            19 => {
                menu_equip_pick_item(c);
                let w = c.word(g_TkMenuEquipWeaponWindow);
                let sel = c.i8(w + task::SELECTION_STEP) as i32;
                if sel > 0 {
                    c.set_int(stp, 20);
                    break;
                }
                if sel < 0 {
                    c.set_int(stp, 26);
                }
                break;
            }
            20 => {
                let chr = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                match c.int(g_TkMenuEquipIsArmor) {
                    0 => {
                        let v = call::<i32>(c, F_TkMenuGetWeapon, &[chr.into()]);
                        c.set_int(g_TkMenuEquipOldGear, v);
                    }
                    1 => {
                        let v = call::<i32>(c, F_TkMenuGetArmor, &[chr.into()]);
                        c.set_int(g_TkMenuEquipOldGear, v);
                    }
                    _ => {}
                }
                let ty = menu_equip_is_armor_mode(c);
                let win = c.word(g_TkMenuEquipWeaponWindow);
                let e = SYS_TBL.wrapping_add((c.i16(win + task::RESULTS) as i32 as u32).wrapping_mul(ROW_SIZE));
                let item = {
                    let id = c.u16(e + row::ID) as i32;
                    if id != 0 { id } else { 0xFF }
                };
                call::<()>(c, F_MsEquipSaveWeapon, &[chr.into(), ty.into(), item.into()]);
                call::<()>(c, F_TkMsSetSaveParam, &[chr.into()]);
                let idx = (chr as u32).wrapping_mul(4);
                let kept_hp = c.int(g_TkMenuEquipKeptHP.wrapping_add(idx));
                call::<i32>(c, F_printf, &[g_TkMenuEquipKeepHpFmt.into(), kept_hp.into()]);
                let hp = call::<i32>(c, F_TkMenuGetHP, &[chr.into()]);
                call::<i32>(c, F_printf, &[g_TkMenuEquipNowHpFmt.into(), hp.into()]);
                let mut flag = 0i32;
                let kept_hp2 = c.int(g_TkMenuEquipKeptHP.wrapping_add(idx));
                let hp2 = call::<i32>(c, F_TkMenuGetHP, &[chr.into()]);
                if kept_hp2 > hp2 {
                    flag |= 1;
                }
                let kept_mp = c.int(g_TkMenuEquipKeptMP.wrapping_add(idx));
                let mp = call::<i32>(c, F_TkMenuGetMP, &[chr.into()]);
                if kept_mp > mp {
                    flag |= 2;
                }
                call::<i32>(c, F_printf, &[g_TkMenuEquipMaskFmt.into(), flag.into()]);
                let s_yes = call::<u32>(c, F_TkMn2ArmsMes, &[0x11i32.into()]);
                let s_no = call::<u32>(c, F_TkMn2ArmsMes, &[0x12i32.into()]);
                let s_msg = match flag {
                    1 => call::<u32>(c, F_TkMn2ArmsMes, &[0xEi32.into()]),
                    2 => call::<u32>(c, F_TkMn2ArmsMes, &[0xFi32.into()]),
                    3 => call::<u32>(c, F_TkMn2ArmsMes, &[0x10i32.into()]),
                    _ => {
                        st = 23;
                        continue;
                    }
                };
                let old = c.int(g_TkMenuEquipOldGear);
                call::<()>(c, F_MsEquipSaveWeapon, &[chr.into(), ty.into(), old.into()]);
                call::<()>(c, F_TkMsSetSaveParam, &[chr.into()]);
                let set_hp = c.int(g_TkMenuEquipKeptHP.wrapping_add(idx));
                call::<()>(c, F_TkMenuSetHP, &[chr.into(), set_hp.into()]);
                let set_mp = c.int(g_TkMenuEquipKeptMP.wrapping_add(idx));
                call::<()>(c, F_TkMenuSetMP, &[chr.into(), set_mp.into()]);
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[s_msg.into(), s_yes.into(), s_no.into()]);
                st = 21;
                continue;
            }
            21 => {
                c.set_int(stp, 22);
                st = 22;
                continue;
            }
            22 => {
                let w = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if w != 0 {
                    let step = c.i8(w + task::SELECTION_STEP) as i32;
                    if step < 0 {
                        call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                        st = 16;
                        continue;
                    }
                    if step != 0 {
                        let sel = c.i16(w + task::RESULTS) as i32;
                        call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                        match sel {
                            0 => {
                                st = 23;
                                continue;
                            }
                            1 => {
                                st = 16;
                                continue;
                            }
                            _ => {}
                        }
                    }
                    break;
                }
                call::<i32>(c, F_printf, &[g_TkMenuEquipNoWindowMsg.into()]);
                break;
            }
            23 => {
                let chr = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                let ty = menu_equip_is_armor_mode(c);
                let win = c.word(g_TkMenuEquipWeaponWindow);
                let e = SYS_TBL.wrapping_add((c.i16(win + task::RESULTS) as i32 as u32).wrapping_mul(ROW_SIZE));
                let item = {
                    let id = c.u16(e + row::ID) as i32;
                    if id != 0 { id } else { 0xFF }
                };
                call::<()>(c, F_MsEquipSaveWeapon, &[chr.into(), ty.into(), item.into()]);
                call::<()>(c, F_TkMsSetSaveParam, &[chr.into()]);
                let idx = (chr as u32).wrapping_mul(4);
                let hp = call::<i32>(c, F_TkMenuGetHP, &[chr.into()]);
                c.set_int(g_TkMenuEquipKeptHP.wrapping_add(idx), hp);
                let mp = call::<i32>(c, F_TkMenuGetMP, &[chr.into()]);
                c.set_int(g_TkMenuEquipKeptMP.wrapping_add(idx), mp);
                st = 24;
                continue;
            }
            24 => {
                call::<()>(c, F_SndSepPlaySimple, &[0x80000038u32.into()]);
                tk_menu_equip_close_window(c);
                c.set_int(stp, 25);
                break;
            }
            25 => {
                c.set_int(g_TkMenuEquipListOpen, 0);
                c.set_int(stp, 7);
                break;
            }
            26 => {
                tk_menu_equip_close_window(c);
                c.set_int(stp, 27);
                break;
            }
            27 => {
                c.set_int(g_TkMenuEquipListOpen, 0);
                c.set_int(stp, 7);
                break;
            }
            28 => {
                c.set_int(stp, 29);
                break;
            }
            29 => {
                c.set_int(stp, 30);
                break;
            }
            30 => {
                call::<()>(c, F_TkMsSetSaveParamAll, &[]);
                call::<()>(c, F_AtelRegistCallbackQue2, &[0i32.into(), F_TkMn2ArmsRefreshArms.into(), g_TkMenuEquipModelQueueName.into()]);
                call::<()>(c, F_TkMenuMainSleepMenu, &[4i32.into()]);
                call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
                break;
            }
            _ => break,
        }
    }
}

pub fn menu_equip_draw(c: &mut Ctx) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let player = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    let fade = c.int(g_TkMenuEquipFade);
    call::<i32>(c, F_MenuStatus_DrawPage, &[0i32.into(), 0i32.into(), player.into(), 0i32.into(), g_TkMenuFaceSlideRatio.into(), g_TkMenuFaceSlideFromPos.into(), g_TkMenuFaceSlideToPos.into(), g_TkMenuFacePlayerPos.into(), fade.into()]);
    let ax = c.i16(g_TkMenuEquipFrameRectA) as i32;
    let ay = c.i16(g_TkMenuEquipFrameRectA + 2) as i32;
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ax.into(), ay.into(), 6i32.into()]);
    let bx = c.i16(g_TkMenuEquipFrameRectB) as i32;
    let by = c.i16(g_TkMenuEquipFrameRectB + 2) as i32;
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[bx.into(), by.into(), 7i32.into()]);
    tk_menu_equip_draw_cursor(c);
    menu_equip_draw_weapon_abilities(c);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn tk_menu_equip_init_scene(c: &mut Ctx) {
    tk_menu_equip_load_layout(c);
}

pub fn menu_equip_open(c: &mut Ctx, t: u32) {
    c.set_int(t + task::CONTROL_STEP, 0);
    c.set_int(g_TkMenuEquipListOpen, 0);
    c.set_int(g_TkMenuEquipAbilityGear, 0xFF);
    c.set_int(g_TkMenuFaceSlideRatio, 0);
    let p = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
    c.set_int(g_TkMenuFaceSlideFromPos, p);
    let p = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
    c.set_int(g_TkMenuFaceSlideToPos, p);
    let p = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
    c.set_int(g_TkMenuFacePlayerPos, p);
    for i in 0..7i32 {
        let off = (i as u32).wrapping_mul(4);
        let armor = call::<i32>(c, F_TkMenuGetArmor, &[i.into()]);
        c.set_int(g_TkMenuEquipCharArmorIds.wrapping_add(off), armor);
        let weapon = call::<i32>(c, F_TkMenuGetWeapon, &[i.into()]);
        c.set_int(g_TkMenuEquipCharWeaponIds.wrapping_add(off), weapon);
        let hp = call::<i32>(c, F_TkMenuGetHP, &[i.into()]);
        c.set_int(g_TkMenuEquipKeptHP.wrapping_add(off), hp);
        let mp = call::<i32>(c, F_TkMenuGetMP, &[i.into()]);
        c.set_int(g_TkMenuEquipKeptMP.wrapping_add(off), mp);
    }
    c.set_int(g_TkMenuEquipIsArmor, 0);
    let p = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    let mode = menu_equip_is_armor_mode(c);
    menu_weapon_build_kind_list(c, p, mode);
    c.set_int(g_TkMenuEquipFadeStep, 0x155);
    c.set_int(g_TkMenuEquipFade, 0);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuEquipSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuEquipSeqScene11.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuEquipSeqScene20.into()]);
}

pub fn tk_menu_equip_stop_scenes(c: &mut Ctx) {
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuEquipSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuEquipSeqScene11.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuEquipSeqScene20.into()]);
}

pub fn menu_equip_remove_nop(_c: &mut Ctx) {}

game! {
    F_TkMenuEquipLoadLayout => tk_menu_equip_load_layout();
    F_MenuWeapon_BuildKindList => menu_weapon_build_kind_list(i32, i32);
    F_MenuEquip_DrawWeaponAbilities => menu_equip_draw_weapon_abilities();
    F_TkMenuEquip_DrawCursor => tk_menu_equip_draw_cursor() -> i32;
    F_MenuWeapon_DrawRow => menu_weapon_draw_row(u32, i32, i32, i32, i32);
    F_MenuWeapon_DrawListCursor => menu_weapon_draw_list_cursor(u32, i32, i32);
    F_MenuWeapon_DrawRows => menu_weapon_draw_rows(u32, i32, i32, i32, i32);
    F_MenuWeapon_DrawList => menu_weapon_draw_list(u32);
    F_MenuEquip_WeaponWindowCanClose => menu_equip_weapon_window_can_close(u32) -> i32;
    F_MenuEquip_WeaponWindowInit => menu_equip_weapon_window_init(u32);
    F_MenuEquip_WeaponSelectionCheck => menu_equip_weapon_selection_check(u32, i32, i32) -> i32;
    F_MenuEquip_OpenWeaponWindow => menu_equip_open_weapon_window(i32, i32);
    F_TkMenuEquipClearWindow => tk_menu_equip_clear_window();
    F_TkMenuEquipCloseWindow => tk_menu_equip_close_window();
    F_MenuEquip_IsArmorMode => menu_equip_is_armor_mode() -> i32;
    F_MenuEquip_PickItem => menu_equip_pick_item();
    F_TkMn2ArmsRefreshArms => tk_mn2_arms_refresh_arms(u32) -> i32;
    F_TkMenuCtrlEquip => tk_menu_ctrl_equip(u32);
    F_MenuEquip_Draw => menu_equip_draw();
    F_TkMenuEquipInitScene => tk_menu_equip_init_scene();
    F_MenuEquip_Open => menu_equip_open(u32);
    F_TkMenuEquipStopScenes => tk_menu_equip_stop_scenes();
    F_MenuEquip_RemoveNop => menu_equip_remove_nop();
}
