//! Tk menu text/help lookup helpers.
use crate::prelude::*;

mod battle_text_offset {
    pub const OFFSET: u32 = 0x0;
    pub const STRIDE: u32 = 4;
}

mod key_item_data {
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
}

mod battle_action_data {
    pub const NAME: u32 = 0x0;
}

mod player_command_data {
    pub const ACTION: u32 = 0x0;
}

pub fn tk_menu_main_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[9i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_menu1_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[1i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_menu2_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[2i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_save_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[3i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_build_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[6i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_config_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[7i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_item_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[8i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_name_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[10i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_status_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[11i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_summon_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[12i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_arms_mes(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[5i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_main_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[9i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_menu1_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[1i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_menu2_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[2i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_save_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[3i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_build_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[6i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_config_help(c: &mut Ctx, a0: i32) -> u32 {
    let v = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
        return call::<u32>(c, F_MsMenuGetHelp, &[7i32.into(), a0.into(), v.into()]);
    }
    call::<u32>(c, F_MsMenuGetHelp, &[0xEi32.into(), a0.into(), v.into()])
}

pub fn tk_menu_item_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[8i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_name_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[10i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_status_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[11i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_summon_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[12i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_arms_help(c: &mut Ctx, a0: i32) -> u32 {
    let lang = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[5i32.into(), a0.into(), lang.into()])
}

pub fn tk_menu_get_important_help(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_ptr| {
        let sel = if call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0 {
            1u32
        } else {
            0u32
        };
        let t = call::<u32>(c, F_MsImportantPtr, &[id.into(), pos_ptr.into()]);
        let pos = c.word(pos_ptr);
        let off = c.u16(t + key_item_data::HELP + sel * battle_text_offset::STRIDE + battle_text_offset::OFFSET) as u32;
        pos.wrapping_add(off)
    })
}

pub fn tk_menu_get_important_name(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_ptr| {
        let sel = if call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0 {
            1u32
        } else {
            0u32
        };
        let t = call::<u32>(c, F_MsImportantPtr, &[id.into(), pos_ptr.into()]);
        let pos = c.word(pos_ptr);
        let off = c.u16(t + key_item_data::NAME + sel * battle_text_offset::STRIDE + battle_text_offset::OFFSET) as u32;
        pos.wrapping_add(off)
    })
}

pub fn tk_menu_get_command_name(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 4, |c, pos_ptr| {
        let sel = if call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0 {
            1u32
        } else {
            0u32
        };
        let t = call::<u32>(c, F_MsGetRomPlyCommand, &[id.into(), pos_ptr.into()]);
        let pos = c.word(pos_ptr);
        let off = c.u16(
            t + player_command_data::ACTION
                + battle_action_data::NAME
                + sel * battle_text_offset::STRIDE
                + battle_text_offset::OFFSET,
        ) as u32;
        pos.wrapping_add(off)
    })
}

game! {
    F_TkMenuMainMes => tk_menu_main_mes(i32) -> u32;
    F_TkMenuMenu1Mes => tk_menu_menu1_mes(i32) -> u32;
    F_TkMenuMenu2Mes => tk_menu_menu2_mes(i32) -> u32;
    F_TkMenuSaveMes => tk_menu_save_mes(i32) -> u32;
    F_TkMenuBuildMes => tk_menu_build_mes(i32) -> u32;
    F_TkMenuConfigMes => tk_menu_config_mes(i32) -> u32;
    F_TkMenuItemMes => tk_menu_item_mes(i32) -> u32;
    F_TkMenuNameMes => tk_menu_name_mes(i32) -> u32;
    F_TkMenuStatusMes => tk_menu_status_mes(i32) -> u32;
    F_TkMenuSummonMes => tk_menu_summon_mes(i32) -> u32;
    F_TkMenuArmsMes => tk_menu_arms_mes(i32) -> u32;
    F_TkMenuMainHelp => tk_menu_main_help(i32) -> u32;
    F_TkMenuMenu1Help => tk_menu_menu1_help(i32) -> u32;
    F_TkMenuMenu2Help => tk_menu_menu2_help(i32) -> u32;
    F_TkMenuSaveHelp => tk_menu_save_help(i32) -> u32;
    F_TkMenuBuildHelp => tk_menu_build_help(i32) -> u32;
    F_TkMenuConfigHelp => tk_menu_config_help(i32) -> u32;
    F_TkMenuItemHelp => tk_menu_item_help(i32) -> u32;
    F_TkMenuNameHelp => tk_menu_name_help(i32) -> u32;
    F_TkMenuStatusHelp => tk_menu_status_help(i32) -> u32;
    F_TkMenuSummonHelp => tk_menu_summon_help(i32) -> u32;
    F_TkMenuArmsHelp => tk_menu_arms_help(i32) -> u32;
    F_TkMenuGetImportantHelp => tk_menu_get_important_help(i32) -> u32;
    F_TkMenuGetImportantName => tk_menu_get_important_name(i32) -> u32;
    F_TkMenuGetCommandName => tk_menu_get_command_name(i32) -> u32;
}
