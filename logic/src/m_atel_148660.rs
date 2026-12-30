//! Event-side accessors of the ATEL script system: save data (place, battle group, dictionary names),
//! the current event control context, and the per-actor attachments, bindings and flags.
use crate::prelude::*;

mod save {
    pub const LOCATION_AREA: u32 = 0x0e;
    pub const CONTROL10: u32 = 0x10;
    pub const AREA_OVERRIDE: u32 = 0xd4;
    pub const HAS_AREA_OVERRIDE: u32 = 0xd6;
}

mod ev {
    pub const SCRIPT: u32 = 0x48;
}

mod scr {
    pub const H1E: u32 = 0x1e;
    pub const DICTIONARY_OFFSET: u32 = 0x28;
}

mod actor {
    pub const EVENT_LINK_FLAGS: u32 = 0x33;
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_ID: u32 = 0xa8;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const ELEMENT_IDS: u32 = 0xafc;
    pub const MODEL_IDS: u32 = 0xb04;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
}

const ATEL_BIND_CHARACTER: u8 = 1;

pub fn tk_set_vibrate_mask(c: &mut Ctx, v: i32) {
    call::<()>(c, F_TkSetVibrateMaskBit, &[1i32.into(), v.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[2i32.into(), v.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[3i32.into(), v.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[4i32.into(), v.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[5i32.into(), v.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[6i32.into(), v.into()]);
    call::<()>(c, F_TkSetVibrateMaskBit, &[7i32.into(), v.into()]);
}

pub fn atel_recover_from_menu_callback(c: &mut Ctx) {
    call::<()>(c, F_AtelSetMenuExecStatus, &[0i32.into()]);
    call::<()>(c, F_Yn_GuideMapSetDispProg, &[1i32.into()]);
    atel_clear_force_place_id(c);
    tk_set_vibrate_mask(c, 1);
    call::<()>(c, F_AtelSetOverlayStatus, &[6u8.into()]);
}

pub fn atel_enter_menu_callback(c: &mut Ctx, _unused_mode: i32) {
    call::<()>(c, F_Yn_GuideMapSetDispProg, &[0i32.into()]);
    tk_set_vibrate_mask(c, 0);
    call::<i32>(c, F_MsEventEffectFree, &[]);
    call::<()>(c, F_AtelSetMenuExecStatus, &[1i32.into()]);
    call::<()>(c, F_Atel_ResetMsgWindowBank, &[1i32.into()]);
    call::<()>(c, F_TkMenuInitDummyControler, &[]);
    call::<()>(c, F_AtelSetOverlayStatus, &[3u8.into()]);
}

pub fn atel_set_save_location_area(c: &mut Ctx, v: i32) {
    let save = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.set_u16(save + save::LOCATION_AREA, v as u16);
}

pub fn atel_set_force_place_id(c: &mut Ctx, v: u16) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.set_u16(r + save::AREA_OVERRIDE, v);
    c.set_u8(r + save::HAS_AREA_OVERRIDE, 1);
}

pub fn atel_clear_force_place_id(c: &mut Ctx) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.set_u8(r + save::HAS_AREA_OVERRIDE, 0);
}

pub fn atel_get_place_id(c: &mut Ctx) -> u16 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    if c.u8(r + save::HAS_AREA_OVERRIDE) != 0 {
        return c.u16(r + save::AREA_OVERRIDE);
    }
    c.u16(r + save::LOCATION_AREA)
}

pub fn atel_get_save_dic_name(c: &mut Ctx, idx: i32, b: i32) -> u32 {
    let lang = (call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0) as i32;
    let p = call::<u32>(c, F_MacroDic_SaveDicSection, &[b.into()]);
    let mut idx = idx;
    if idx >= (c.u16(p) >> 2) as i32 {
        idx = 0;
    }
    let entry = p.wrapping_add((idx.wrapping_mul(2).wrapping_add(lang) as u32).wrapping_mul(2));
    p.wrapping_add(c.u16(entry) as u32)
}

pub fn atel_get_battle_scene_group(c: &mut Ctx) -> u8 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.u8(r + save::CONTROL10)
}

pub fn atel_set_battle_scene_group(c: &mut Ctx, v: i32) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.set_u8(r + save::CONTROL10, v as u8);
}

pub fn atel_set_save_dic_index(c: &mut Ctx, idx: i32) {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let ctrl = c.word(g_AtelCurCtrlWork);
    let p = c.word(ctrl + ev::SCRIPT);
    if p != 0 {
        let mut v = c.u16(p + scr::H1E);
        let mut idx = idx;
        if v & 0x8000 != 0 {
            v &= 0x7fff;
            if idx >= v as i32 {
                idx = 0;
            }
            let off = c.int(p + scr::DICTIONARY_OFFSET);
            v = c.u16(p.wrapping_add(off as u32).wrapping_add((idx as u32).wrapping_mul(2)));
        }
        atel_set_save_location_area(c, v as i32);
    } else {
        atel_set_save_location_area(c, 0);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

pub fn atel_get_event_actor_link_work(c: &mut Ctx, id: i32) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    c.u8(a + actor::EVENT_LINK_FLAGS) as i32
}

pub fn atel_set_event_actor_link_work(c: &mut Ctx, id: i32, v: u8) {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    c.set_u8(a + actor::EVENT_LINK_FLAGS, v);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

pub fn atel_get_event_actor_total(c: &mut Ctx) -> i32 {
    let v1 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let v2 = call::<i32>(c, F_AtelGetCurrentActorTotal, &[]);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[v1.into()]);
    v2
}

pub fn atel_get_event_actor_type(c: &mut Ctx, a: i32) -> i32 {
    let v1 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let v2 = call::<i32>(c, F_AtelGetActorType, &[a.into()]);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[v1.into()]);
    v2
}

pub fn atel_get_event_char_handle_from_id(c: &mut Ctx, id: i32) -> u32 {
    let v1 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[basic.into()]);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[v1.into()]);
    chr
}

pub fn atel_get_event_elem_handle_from_id(c: &mut Ctx, id: i32, i: i32) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let r = call::<i32>(c, F_AtelGetElemHandle, &[basic.into(), i.into()]);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    r
}

pub fn atel_get_event_elem_status(c: &mut Ctx, id: i32, bit: i32) -> i32 {
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let status = (c.u16(a + actor::ATTACHMENT_MASK) as i32) & 1i32.wrapping_shl(bit as u32);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    if status == 0 {
        return 0;
    }
    1
}

pub fn atel_set_event_elem_status(c: &mut Ctx, id: i32, bit: i32, on: i32) {
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let mask = c.u16(a + actor::ATTACHMENT_MASK) as i32;
    let bitv = 1i32.wrapping_shl(bit as u32);
    let flags = if on != 0 { mask | bitv } else { mask & !bitv };
    c.set_u16(a + actor::ATTACHMENT_MASK, flags as u16);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
}

pub fn atel_set_event_elem_handle_from_id(c: &mut Ctx, a: i32, b: i32, value: i32) {
    let v1 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[a.into()]);
    call::<()>(c, F_AtelSetElemHandle, &[basic.into(), b.into(), value.into()]);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[v1.into()]);
}

pub fn atel_get_event_elem_pos_from_id(c: &mut Ctx, arg0: i32, arg1: i32) -> i32 {
    let temp_17_2 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[arg0.into()]);
    let temp_17 = c.int(a + actor::ELEMENT_IDS + (arg1 as u32).wrapping_mul(4));
    call::<u32>(c, F_AtelSetCurrentCtrl, &[temp_17_2.into()]);
    temp_17
}

pub fn atel_set_event_elem_pos_from_id(c: &mut Ctx, id: i32, index: i32, value: i32) {
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    c.set_int(a + actor::ELEMENT_IDS + (index as u32).wrapping_mul(4), value);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
}

pub fn atel_get_event_elem_char_id_from_id(c: &mut Ctx, arg0: i32, arg1: i32) -> u16 {
    let temp_17_2 = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[arg0.into()]);
    let temp_17 = c.u16(a + actor::MODEL_IDS + (arg1 as u32).wrapping_mul(2));
    call::<u32>(c, F_AtelSetCurrentCtrl, &[temp_17_2.into()]);
    temp_17
}

pub fn atel_set_event_elem_char_id_from_id(c: &mut Ctx, id: i32, idx: i32, val: i32) {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    c.set_u16(a + actor::MODEL_IDS + (idx as u32).wrapping_mul(2), val as u16);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

pub fn atel_get_event_bind_id_from_id(c: &mut Ctx, id: i32) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let v = c.u8(a + actor::BINDING_TYPE) as i32;
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    v
}

pub fn atel_get_event_char_id_from_id(c: &mut Ctx, id: i32) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let v = c.u16(a + actor::BINDING_ID) as i32;
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    v
}

pub fn atel_set_event_char_handle_from_id(c: &mut Ctx, id: i32, chr: u32) {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    if c.u8(a + actor::BINDING_TYPE) == ATEL_BIND_CHARACTER {
        c.set_word(a + actor::CHARACTER, chr);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

game! {
    F_TkSetVibrateMask => tk_set_vibrate_mask(i32);
    F_AtelRecoverFromMenuCallback => atel_recover_from_menu_callback();
    F_AtelEnterMenuCallback => atel_enter_menu_callback(i32);
    F_AtelSetSaveLocationArea => atel_set_save_location_area(i32);
    F_AtelSetForcePlaceId => atel_set_force_place_id(u16);
    F_AtelClearForcePlaceId => atel_clear_force_place_id();
    F_AtelGetPlaceId => atel_get_place_id() -> u16;
    F_AtelGetSaveDicName => atel_get_save_dic_name(i32, i32) -> u32;
    F_AtelGetBattleSceneGroup => atel_get_battle_scene_group() -> u8;
    F_AtelSetBattleSceneGroup => atel_set_battle_scene_group(i32);
    F_AtelSetSaveDicIndex => atel_set_save_dic_index(i32);
    F_AtelGetEventActorLinkWork => atel_get_event_actor_link_work(i32) -> i32;
    F_AtelSetEventActorLinkWork => atel_set_event_actor_link_work(i32, u8);
    F_AtelGetEventActorTotal => atel_get_event_actor_total() -> i32;
    F_AtelGetEventActorType => atel_get_event_actor_type(i32) -> i32;
    F_AtelGetEventCharHandleFromID => atel_get_event_char_handle_from_id(i32) -> u32;
    F_AtelGetEventElemHandleFromID => atel_get_event_elem_handle_from_id(i32, i32) -> i32;
    F_AtelGetEventElemStatus => atel_get_event_elem_status(i32, i32) -> i32;
    F_AtelSetEventElemStatus => atel_set_event_elem_status(i32, i32, i32);
    F_AtelSetEventElemHandleFromID => atel_set_event_elem_handle_from_id(i32, i32, i32);
    F_AtelGetEventElemPosFromID => atel_get_event_elem_pos_from_id(i32, i32) -> i32;
    F_AtelSetEventElemPosFromID => atel_set_event_elem_pos_from_id(i32, i32, i32);
    F_AtelGetEventElemCharIDFromID => atel_get_event_elem_char_id_from_id(i32, i32) -> u16;
    F_AtelSetEventElemCharIDFromID => atel_set_event_elem_char_id_from_id(i32, i32, i32);
    F_AtelGetEventBindIdFromID => atel_get_event_bind_id_from_id(i32) -> i32;
    F_AtelGetEventCharIDFromID => atel_get_event_char_id_from_id(i32) -> i32;
    F_AtelSetEventCharHandleFromID => atel_set_event_char_handle_from_id(i32, u32);
}
