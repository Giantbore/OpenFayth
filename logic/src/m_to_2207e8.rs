//! Menu and TO (help, text, packet buffer) memory-area getters and small helpers for the menu subsystem.
use crate::prelude::*;

/// EE RAM buffer addresses, sizes, and GS VRAM block pointers for menu/TO subsystem.
const TO_BUF_MAIN_ADDR: u32 = 0x1C80000;
const TO_BUF_MAIN_SIZE: u32 = 0x100000;
const TO_BUF_WORK_ADDR: u32 = 0x800000;
const TO_BUF_WORK_SIZE: u32 = 0x200000;
const TO_BUF_PKT_TMP_ADDR: u32 = 0x1D80000;
const TO_BUF_PKT_TMP_SIZE: u32 = 0x80000;
const TO_BUF_TK_MENU_ADDR: u32 = 0x1E00000;
const TO_BUF_TK_MENU_SIZE: u32 = 0x100000;
const TO_BUF_CMD_REC_ADDR: u32 = 0x1F00000;
const TO_BUF_CMD_REC_SIZE: u32 = 0x100000;
const TO_BUF_SUB0_ADDR: u32 = 0x1C80000;
const TO_BUF_SUB0_SIZE: u32 = 0x20000;
const TO_VRAM_TBP0: u32 = 0x2ED0;
const TO_BUF_SUB1_ADDR: u32 = 0x1CA0000;
const TO_BUF_SUB1_SIZE: u32 = 0x20000;
const TO_VRAM_TBP1: u32 = 0x2ED4;

/// BattleTextPair: `parts[2]` of BattleTextOffset { u16 offset; u16 metadata }, 4 bytes each.
/// KeyItemData: name at 0x0, help at 0x8. PlayerCommandData: action at 0x0, so action.name / action.help are the same.
mod text_pair {
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
    pub const PART_SIZE: u32 = 0x4;
}

fn menu_text(c: &mut Ctx, kind: i32, id: i32) -> u32 {
    let hiragana = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetText, &[kind.into(), id.into(), hiragana.into()])
}

fn menu_help(c: &mut Ctx, kind: i32, id: i32) -> u32 {
    let hiragana = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    call::<u32>(c, F_MsMenuGetHelp, &[kind.into(), id.into(), hiragana.into()])
}

/// Looks up a record with `lookup(id, &pos)`, then adds the offset of the text chosen by the language.
fn pointed_text(c: &mut Ctx, lookup: u32, id: i32, field: u32) -> u32 {
    let sel = u32::from(call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0);
    with_stack(c, 4, |c, slot| {
        let t = call::<u32>(c, lookup, &[id.into(), slot.into()]);
        let pos = c.word(slot);
        pos.wrapping_add(c.u16(t + field + sel * text_pair::PART_SIZE) as u32)
    })
}

pub fn func_002207e8(_c: &mut Ctx) {}

pub fn func_002207f0(_c: &mut Ctx) -> u32 {
    TO_BUF_MAIN_ADDR
}

pub fn func_002207f8(_c: &mut Ctx) -> u32 {
    TO_BUF_MAIN_SIZE
}

pub fn to_menu_get_help_work_adrs(_c: &mut Ctx) -> u32 {
    TO_BUF_WORK_ADDR
}

pub fn to_menu_get_help_work_size(_c: &mut Ctx) -> u32 {
    TO_BUF_WORK_SIZE
}

pub fn to_menu_get_packet_buff_tmp_adrs(_c: &mut Ctx) -> u32 {
    TO_BUF_PKT_TMP_ADDR
}

pub fn to_menu_get_packet_buff_tmp_size(_c: &mut Ctx) -> u32 {
    TO_BUF_PKT_TMP_SIZE
}

pub fn to_menu_get_abilitymap_work_adrs(_c: &mut Ctx) -> u32 {
    TO_BUF_TK_MENU_ADDR
}

pub fn to_menu_get_abilitymap_work_size(_c: &mut Ctx) -> u32 {
    TO_BUF_TK_MENU_SIZE
}

pub fn to_menu_get_packet_buff_adrs(_c: &mut Ctx) -> u32 {
    TO_BUF_CMD_REC_ADDR
}

pub fn to_menu_get_packet_buff_size(_c: &mut Ctx) -> u32 {
    TO_BUF_CMD_REC_SIZE
}

pub fn to_menu_get_face_ply_tex_adrs(_c: &mut Ctx) -> u32 {
    TO_BUF_SUB0_ADDR
}

pub fn to_menu_get_face_ply_tex_size(_c: &mut Ctx) -> u32 {
    TO_BUF_SUB0_SIZE
}

pub fn to_menu_get_face_ply_tex_cbp(_c: &mut Ctx) -> u32 {
    TO_VRAM_TBP0
}

pub fn to_menu_get_face_smn_tex_adrs(_c: &mut Ctx) -> u32 {
    TO_BUF_SUB1_ADDR
}

pub fn to_menu_get_face_smn_tex_size(_c: &mut Ctx) -> u32 {
    TO_BUF_SUB1_SIZE
}

pub fn to_menu_get_face_smn_tex_cbp(_c: &mut Ctx) -> u32 {
    TO_VRAM_TBP1
}

pub fn to_menu_open_pkt_buff_tmp(c: &mut Ctx) {
    call::<()>(
        c,
        F_TOSetPktBuffAdrs,
        &[TO_BUF_PKT_TMP_ADDR.into(), TO_BUF_PKT_TMP_SIZE.into(), 0x75300u32.into()],
    );
    call::<()>(c, F_TOOpenPktbuff, &[]);
}

pub fn to_menu_draw_kick_tmp(c: &mut Ctx) {
    call::<()>(c, F_TOClosePktbuff, &[]);
    call::<()>(c, F_TODrawKick, &[]);
}

pub fn to_menu_get_main_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 9, id)
}

pub fn to_menu_get_menu1_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 1, id)
}

pub fn to_menu_get_menu2_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 2, id)
}

pub fn to_menu_get_save_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 3, id)
}

pub fn to_menu_get_build_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 6, id)
}

pub fn to_menu_get_config_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 7, id)
}

pub fn to_menu_get_item_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 8, id)
}

pub fn to_menu_get_name_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 10, id)
}

pub fn to_menu_get_status_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 11, id)
}

pub fn to_menu_get_summon_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 12, id)
}

pub fn to_menu_get_arms_mes(c: &mut Ctx, id: i32) -> u32 {
    menu_text(c, 5, id)
}

pub fn to_menu_get_main_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 9, id)
}

pub fn to_menu_get_menu1_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 1, id)
}

pub fn to_menu_get_menu2_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 2, id)
}

pub fn to_menu_get_save_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 3, id)
}

pub fn to_menu_get_build_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 6, id)
}

pub fn to_menu_get_config_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 7, id)
}

pub fn to_menu_get_item_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 8, id)
}

pub fn to_menu_get_name_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 10, id)
}

pub fn to_menu_get_status_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 11, id)
}

pub fn to_menu_get_summon_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 12, id)
}

pub fn to_menu_get_arms_help(c: &mut Ctx, id: i32) -> u32 {
    menu_help(c, 5, id)
}

pub fn to_menu_get_get_important_help(c: &mut Ctx, id: i32) -> u32 {
    pointed_text(c, F_MsImportantPtr, id, text_pair::HELP)
}

pub fn to_menu_get_get_important_name(c: &mut Ctx, id: i32) -> u32 {
    pointed_text(c, F_MsImportantPtr, id, text_pair::NAME)
}

pub fn to_menu_get_get_command_name(c: &mut Ctx, id: i32) -> u32 {
    pointed_text(c, F_MsGetRomPlyCommand, id, text_pair::NAME)
}

pub fn to_menu_get_get_command_help(c: &mut Ctx, id: i32) -> u32 {
    pointed_text(c, F_MsGetRomPlyCommand, id, text_pair::HELP)
}

pub fn to_menu_help_set_ext_mode(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_TOMenuHelpExtMode, a);
    c.set_int(g_TOMenuHelpExtArg, b);
}

pub fn to_menu_help_get_ext_mode(c: &mut Ctx) -> i32 {
    c.int(g_TOMenuHelpExtMode)
}

pub fn to_menu_help_get_ext_arg(c: &mut Ctx) -> i32 {
    c.int(g_TOMenuHelpExtArg)
}

game! {
    F_func_002207E8 => func_002207e8();
    F_func_002207F0 => func_002207f0() -> u32;
    F_func_002207F8 => func_002207f8() -> u32;
    F_TOMenuGetHelpWorkAdrs => to_menu_get_help_work_adrs() -> u32;
    F_TOMenuGetHelpWorkSize => to_menu_get_help_work_size() -> u32;
    F_TOMenuGetPacketBuffTmpAdrs => to_menu_get_packet_buff_tmp_adrs() -> u32;
    F_TOMenuGetPacketBuffTmpSize => to_menu_get_packet_buff_tmp_size() -> u32;
    F_TOMenuGetAbilitymapWorkAdrs => to_menu_get_abilitymap_work_adrs() -> u32;
    F_TOMenuGetAbilitymapWorkSize => to_menu_get_abilitymap_work_size() -> u32;
    F_TOMenuGetPacketBuffAdrs => to_menu_get_packet_buff_adrs() -> u32;
    F_TOMenuGetPacketBuffSize => to_menu_get_packet_buff_size() -> u32;
    F_TOMenuGetFacePlyTexAdrs => to_menu_get_face_ply_tex_adrs() -> u32;
    F_TOMenuGetFacePlyTexSize => to_menu_get_face_ply_tex_size() -> u32;
    F_TOMenuGetFacePlyTexCbp => to_menu_get_face_ply_tex_cbp() -> u32;
    F_TOMenuGetFaceSmnTexAdrs => to_menu_get_face_smn_tex_adrs() -> u32;
    F_TOMenuGetFaceSmnTexSize => to_menu_get_face_smn_tex_size() -> u32;
    F_TOMenuGetFaceSmnTexCbp => to_menu_get_face_smn_tex_cbp() -> u32;
    F_TOMenuOpenPktBuffTmp => to_menu_open_pkt_buff_tmp();
    F_TOMenuDrawKickTmp => to_menu_draw_kick_tmp();
    F_TOMenuGetMainMes => to_menu_get_main_mes(i32) -> u32;
    F_TOMenuGetMenu1Mes => to_menu_get_menu1_mes(i32) -> u32;
    F_TOMenuGetMenu2Mes => to_menu_get_menu2_mes(i32) -> u32;
    F_TOMenuGetSaveMes => to_menu_get_save_mes(i32) -> u32;
    F_TOMenuGetBuildMes => to_menu_get_build_mes(i32) -> u32;
    F_TOMenuGetConfigMes => to_menu_get_config_mes(i32) -> u32;
    F_TOMenuGetItemMes => to_menu_get_item_mes(i32) -> u32;
    F_TOMenuGetNameMes => to_menu_get_name_mes(i32) -> u32;
    F_TOMenuGetStatusMes => to_menu_get_status_mes(i32) -> u32;
    F_TOMenuGetSummonMes => to_menu_get_summon_mes(i32) -> u32;
    F_TOMenuGetArmsMes => to_menu_get_arms_mes(i32) -> u32;
    F_TOMenuGetMainHelp => to_menu_get_main_help(i32) -> u32;
    F_TOMenuGetMenu1Help => to_menu_get_menu1_help(i32) -> u32;
    F_TOMenuGetMenu2Help => to_menu_get_menu2_help(i32) -> u32;
    F_TOMenuGetSaveHelp => to_menu_get_save_help(i32) -> u32;
    F_TOMenuGetBuildHelp => to_menu_get_build_help(i32) -> u32;
    F_TOMenuGetConfigHelp => to_menu_get_config_help(i32) -> u32;
    F_TOMenuGetItemHelp => to_menu_get_item_help(i32) -> u32;
    F_TOMenuGetNameHelp => to_menu_get_name_help(i32) -> u32;
    F_TOMenuGetStatusHelp => to_menu_get_status_help(i32) -> u32;
    F_TOMenuGetSummonHelp => to_menu_get_summon_help(i32) -> u32;
    F_TOMenuGetArmsHelp => to_menu_get_arms_help(i32) -> u32;
    F_TOMenuGetGetImportantHelp => to_menu_get_get_important_help(i32) -> u32;
    F_TOMenuGetGetImportantName => to_menu_get_get_important_name(i32) -> u32;
    F_TOMenuGetGetCommandName => to_menu_get_get_command_name(i32) -> u32;
    F_TOMenuGetGetCommandHelp => to_menu_get_get_command_help(i32) -> u32;
    F_TOMenuHelpSetExtMode => to_menu_help_set_ext_mode(i32, i32);
    F_TOMenuHelpGetExtMode => to_menu_help_get_ext_mode() -> i32;
    F_TOMenuHelpGetExtArg => to_menu_help_get_ext_arg() -> i32;
}
