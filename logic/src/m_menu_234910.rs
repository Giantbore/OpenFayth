//! Menu name entry: draws an empty packet, opens the name entry window (setting the default name for character 11), and starts or stops the name entry scenes.
use crate::prelude::*;

mod u4_id4 {
    pub const ID: u32 = 0;
    pub const STRIDE: u32 = 4;
}

pub fn menu_name_entry_draw_empty_packet(c: &mut Ctx) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_name_entry_regist_nop(c: &mut Ctx) {
}

pub fn tk_menu_open_name_entry(c: &mut Ctx, _a: i32, b: i32) {
    if b == 11 {
        let name: u32 = call::<u32>(c, F_MsGetSaveChrName, &[11.into()]);
        if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
            let addr = g_TkMenuNameEntryCharInfoJp.wrapping_add(11 * u4_id4::STRIDE + u4_id4::ID);
            let id = c.u16(addr);
            let src: u32 = call::<u32>(c, F_TOMenuGetNameMes, &[id.into()]);
            call::<()>(c, F_Atel_NameToLang1, &[src.into(), name.into()]);
        } else {
            let addr = g_TkMenuNameEntryCharInfoIntl.wrapping_add(11 * u4_id4::STRIDE + u4_id4::ID);
            let id = c.u16(addr);
            let src: u32 = call::<u32>(c, F_TOMenuGetNameMes, &[id.into()]);
            call::<u32>(c, F_strcpy, &[name.into(), src.into()]);
        }
    }
    call::<()>(c, F_TkMenuOpenNameEntryWindow, &[0.into(), b.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuNameEntrySeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuNameEntrySeqScene22.into()]);
}

pub fn menu_name_entry_stop_scenes(c: &mut Ctx) {
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuNameEntrySeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuNameEntrySeqScene22.into()]);
}

pub fn menu_name_entry_remove_nop(c: &mut Ctx) {
}

game! {
    F_MenuNameEntry_DrawEmptyPacket => menu_name_entry_draw_empty_packet();
    F_MenuNameEntry_RegistNop => menu_name_entry_regist_nop();
    F_TkMenuOpenNameEntry => tk_menu_open_name_entry(i32, i32);
    F_MenuNameEntry_StopScenes => menu_name_entry_stop_scenes();
    F_MenuNameEntry_RemoveNop => menu_name_entry_remove_nop();
}
