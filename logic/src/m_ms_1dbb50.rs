//! Battle menu support: text tables loaded from the disc, character status queries for the menus, and the title windows.
use crate::prelude::*;

/// BattleExcelFile, one record per text table (12 bytes each in g_BtlMenuText).
mod excel {
    pub const SIZE: u32 = 0xc;
    pub const LOADING: u32 = 0x0;
    pub const FILE_SIZE: u32 = 0x4;
    pub const DATA: u32 = 0x8;
}

/// BattleText: name and help pairs of offsets (each pair holds two BattleTextOffset).
mod battle_text {
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
}

/// BtlChr fields used here.
mod btl_chr {
    pub const PARAMS: u32 = 0x200;
    pub const DEATH: u32 = 0xa8c;
    pub const MOTION_PLAYING: u32 = 0xf2;
    pub const INFO_INDEX: u32 = 0xc34;
    pub const DETAIL_INDEX: u32 = 0xc35;
    pub const MONSTER_DATA: u32 = 0xc40;
}

/// BattleChrParams fields, relative to the params of the character.
mod chr_params {
    pub const ABILITY_FLAGS: u32 = 0x17c;
    pub const SPECIAL_FLAGS: u32 = 0x78;
    pub const OVERDRIVE: u32 = 0x7c;
    pub const MAX_OVERDRIVE: u32 = 0x7d;
    pub const ELEMENT_ABSORB: u32 = 0x9a;
    pub const ELEMENT_NULL: u32 = 0x9b;
    pub const ELEMENT_RESIST: u32 = 0x9c;
    pub const ELEMENT_WEAK: u32 = 0x9d;
    pub const STATUS_FLAGS: u32 = 0xc6;
    pub const STATUS_TURNS: u32 = 0xc8;
    pub const STATUS_FLAGS2: u32 = 0xd6;
    pub const STATUS_RESIST: u32 = 0x101;
    pub const EXTRA_STATUS_RESIST: u32 = 0x11a;
    pub const SKIP_COMMAND: u32 = 0x188;
}

/// MonsterData fields.
mod monster {
    pub const INFO: u32 = 0x4;
    pub const DETAIL: u32 = 0xc;
    pub const TEXT: u32 = 0x80;
}

/// BtlPlyWin: size and the left command list.
mod ply_win {
    pub const SIZE: u32 = 0x478;
    pub const LEFT: u32 = 0x28;
}

/// BattleActionData fields.
mod action {
    pub const OVERDRIVE_COST: u32 = 0x26;
}

/// CdReadRequest: user.battle.id.
mod cd_request {
    pub const ID: u32 = 0xc;
}

/// CdReadArgs fields and size.
mod cd_args {
    pub const KEY: u32 = 0xc;
    pub const SIZE: u32 = 0x20;
}

/// GameState btl fields.
mod game_state {
    pub const DEBUG_NO_COST: u32 = 0x3c;
    pub const MENU_SKIP_ALL: u32 = 0x52;
    pub const MENU_SKIP_ON: u32 = 0x2130;
    pub const TITLE_FRAMES: u32 = 0x2101;
    pub const TITLE_DURATION: u32 = 0x2102;
}

/// Address of the text record of a kind.
fn rec(i: u32) -> u32 {
    g_BtlMenuText.wrapping_add(i.wrapping_mul(excel::SIZE))
}

/// Address of a character in the battle, by its id.
fn chr(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetChr, &[id.into()])
}

/// Text of an excel table: the name or the help of a record, in hiragana or katakana.
fn excel_text(c: &mut Ctx, id: i32, table: u32, field: u32, hira: i32) -> u32 {
    with_stack(c, 4, |c, p| {
        let t = call::<u32>(c, F_MsGetExcelData, &[id.into(), table.into(), p.into()]);
        let pos = c.word(p);
        pos.wrapping_add(c.u16(t + field + ((hira & 1) as u32) * 4) as u32)
    })
}

/// Shared by MsMenuGetText and MsMenuGetHelp: `help` selects the help text, but kind 0 always takes the name.
fn menu_text(c: &mut Ctx, kind: i32, id: i32, hira: i32, help: bool) -> u32 {
    let id = id & 0xFFF;
    let mut res = 0u32;
    let mut r = rec(kind as u32);
    if c.word(r + excel::DATA) != 0 && c.i8(r + excel::LOADING) == 0 {
        let field = if help && kind != 0 { battle_text::HELP } else { battle_text::NAME };
        match kind {
            3 | 16 | 7 | 14 | 9 | 15 => {
                if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 1 {
                    let group = match kind {
                        3 | 16 => 16,
                        7 | 14 => 14,
                        _ => 15,
                    };
                    r = rec(group);
                }
                if c.word(r + excel::DATA) != 0 && c.i8(r + excel::LOADING) == 0 {
                    let table = c.word(r + excel::DATA);
                    res = excel_text(c, id, table, field, hira);
                }
            }
            0 | 1 | 2 | 4 | 5 | 6 | 8 | 10 | 11 | 12 | 13 => {
                let table = c.word(r + excel::DATA);
                res = excel_text(c, id, table, field, hira);
            }
            _ => res = 0,
        }
    }
    res
}

pub fn ms_payment_process(c: &mut Ctx, ch: u32) -> i32 {
    (c.i8(ch + btl_chr::MOTION_PLAYING) == 0) as i32
}

pub fn ms_menu_read_text_done(c: &mut Ctx, req: u32) {
    let i = c.word(req + cd_request::ID);
    if i < 0x11 {
        c.set_u8(rec(i) + excel::LOADING, 0);
    }
}

pub fn ms_menu_init_text(c: &mut Ctx) {
    for i in 0..17u32 {
        call::<()>(c, F_MsStructClear, &[rec(i).into(), 0xCu32.into()]);
    }
}

pub fn ms_menu_read_text(c: &mut Ctx, i: i32, flag: i32) -> i32 {
    if (i as u32) < 0x11 {
        let r = rec(i as u32);
        c.set_u8(r + excel::LOADING, 1);
        let kind = if flag != 0 { 9 } else { 0x27 };
        let size = call::<i32>(c, F_MsGetFileSize, &[0x27i32.into(), kind.into(), i.into()]);
        c.set_int(r + excel::FILE_SIZE, size);
        if c.word(r + excel::DATA) == 0 {
            call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
            let data = call::<u32>(c, F_user_malloc, &[size.into(), 5i32.into(), g_MsMenuTextMemLabel.into(), i.into()]);
            c.set_word(r + excel::DATA, data);
            call::<()>(c, F_MsMemCheckRegist, &[data.into(), size.into()]);
        }
        let data = c.word(r + excel::DATA);
        with_stack(c, cd_args::SIZE, |c, args| {
            for off in (0..cd_args::SIZE).step_by(4) {
                c.set_int(args + off, 0);
            }
            c.set_int(args + cd_args::KEY, i);
            let cd = call::<u32>(c, F_GetCD, &[]);
            let read_file = c.word(cd);
            call::<i32>(c, read_file, &[i.into(), data.into(), F_MsMenuReadTextDone.into(), args.into()]);
        });
        return 0;
    }
    -1
}

pub fn ms_menu_free_text(c: &mut Ctx, i: u32) -> i32 {
    if i <= 16 {
        let r = rec(i);
        if c.word(r + excel::DATA) != 0 {
            if c.i8(r + excel::LOADING) != 0 {
                return -1;
            }
            let data = c.word(r + excel::DATA);
            call::<()>(c, F_user_free, &[data.into(), 5i32.into()]);
            // C clears the local pointer `r` (its address on the stack), not the record.
            with_stack(c, 12, |c, p| {
                c.set_word(p, r);
                call::<()>(c, F_MsStructClear, &[p.into(), 0xCu32.into()]);
            });
            return 0;
        }
    }
    -1
}

pub fn ms_menu_get_text_status(c: &mut Ctx, i: u32) -> i32 {
    if i < 0x11 {
        let r = rec(i);
        if c.word(r + excel::DATA) != 0 {
            return c.i8(r + excel::LOADING) as i32;
        }
    }
    0
}

pub fn ms_menu_get_text(c: &mut Ctx, kind: i32, id: i32, hira: i32) -> u32 {
    menu_text(c, kind, id, hira, false)
}

pub fn ms_menu_get_help(c: &mut Ctx, kind: i32, id: i32, hira: i32) -> u32 {
    menu_text(c, kind, id, hira, true)
}

pub fn ms_menu_get_btl_end_text(c: &mut Ctx, a: i32, b: i32) -> u32 {
    ms_menu_get_text(c, 4, a, b)
}

pub fn ms_get_rom_btl_text(c: &mut Ctx, a: i32, b: i32) -> u32 {
    ms_menu_get_text(c, 0, a, b)
}

pub fn ms_menu_status_num(c: &mut Ctx, a: i32, b: u32) -> u32 {
    let table = c.word(g_StatusRom);
    call::<u32>(c, F_MsGetExcelData, &[a.into(), table.into(), b.into()])
}

pub fn ms_menu_status_num_size(c: &mut Ctx) -> i32 {
    let table = c.word(g_StatusRom);
    call::<i32>(c, F_MsGetExcelDataNum, &[table.into(), 0i32.into()])
}

pub fn ms_menu_check_look(c: &mut Ctx) -> i32 {
    if c.i8(g_BtlDebugLookAll) != 0 {
        return -1;
    }
    for i in 0..18i32 {
        let ch = chr(c, i);
        let ability = c.u16(ch + btl_chr::PARAMS + chr_params::ABILITY_FLAGS);
        if (ability & 1) != 0 && c.i8(ch + btl_chr::DEATH) == 0 && call::<i32>(c, F_MsAutoCommandStatusCheck, &[ch.into(), 1i32.into(), 1i32.into(), 0i32.into()]) != 0 {
            return -1;
        }
    }
    0
}

pub fn ms_menu_check_chr_look(c: &mut Ctx, id: i32) -> i32 {
    if c.i8(g_BtlDebugLookAll) == 0 {
        let id = id & 0xFF;
        let ch = chr(c, id);
        let ram = call::<i32>(c, F_MsGetRamChrMonster, &[id.into()]);
        let special = c.u16(ch + btl_chr::PARAMS + chr_params::SPECIAL_FLAGS) as i32;
        if ram == 0 || ((special >> 3) & 1) != 0 {
            return 0;
        }
    }
    1
}

pub fn ms_menu_check_chr_live(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    (c.u16(ch + btl_chr::PARAMS + chr_params::STATUS_FLAGS2) & 1) as i32
}

pub fn ms_menu_abs_element(c: &mut Ctx, arg: i32) -> u8 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    c.u8(ch + btl_chr::PARAMS + chr_params::ELEMENT_ABSORB)
}

pub fn ms_menu_inv_element(c: &mut Ctx, arg: i32) -> u8 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    c.u8(ch + btl_chr::PARAMS + chr_params::ELEMENT_NULL)
}

pub fn ms_menu_half_element(c: &mut Ctx, arg: i32) -> u8 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    c.u8(ch + btl_chr::PARAMS + chr_params::ELEMENT_RESIST)
}

pub fn ms_menu_weak_element(c: &mut Ctx, arg: i32) -> u8 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    c.u8(ch + btl_chr::PARAMS + chr_params::ELEMENT_WEAK)
}

pub fn ms_menu_bit_status(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    c.u16(ch + btl_chr::PARAMS + chr_params::STATUS_FLAGS) as i32
}

pub fn ms_menu_count_status(c: &mut Ctx, arg: i32) -> u32 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    ch + btl_chr::PARAMS + chr_params::STATUS_TURNS
}

pub fn ms_menu_bit_status2(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let ch = chr(c, id as i32);
    c.u16(ch + btl_chr::PARAMS + chr_params::STATUS_FLAGS2) as i32
}

pub fn ms_menu_def_bit_status(c: &mut Ctx, id: i32) -> u32 {
    let id = id as u8;
    let ch = chr(c, id as i32);
    ch + btl_chr::PARAMS + chr_params::STATUS_RESIST
}

pub fn ms_menu_def_count_status(c: &mut Ctx, id: i32) -> u32 {
    let id = id as u8;
    let ch = chr(c, id as i32);
    ch + btl_chr::PARAMS + chr_params::STATUS_RESIST + 12
}

pub fn ms_menu_def_bit_status2(c: &mut Ctx, id: i32) -> u16 {
    let id = id as u8;
    let ch = chr(c, id as i32);
    c.u16(ch + btl_chr::PARAMS + chr_params::EXTRA_STATUS_RESIST)
}

pub fn ms_check_left_window(c: &mut Ctx, id: i32) -> i32 {
    let mut ret = 0i32;
    let ch = chr(c, id);
    for i in 0..8u32 {
        let win = c.word(btl_ply_win);
        let cmd = c.u16(win + (id as u32).wrapping_mul(ply_win::SIZE) + ply_win::LEFT + i * 2);
        if cmd != 0xFF {
            let com = call::<u32>(c, F_MsGetComData, &[(cmd as i32).into(), 0u32.into()]);
            if call::<i32>(c, F_MsGetCommandUse, &[id.into(), (cmd as i32).into()]) == 0 {
                if c.u8(com + action::OVERDRIVE_COST) != 0 {
                    let over = c.u8(ch + btl_chr::PARAMS + chr_params::OVERDRIVE);
                    let max = c.u8(ch + btl_chr::PARAMS + chr_params::MAX_OVERDRIVE);
                    if over >= max || c.i8(btl + game_state::DEBUG_NO_COST) != 0 {
                        ret |= 2;
                    }
                } else {
                    ret |= 1;
                }
            }
        }
    }
    ret
}

pub fn ms_get_menu_chr_info(c: &mut Ctx, id: i32, kind: i32) -> u32 {
    let mut result = 0u32;
    let hira = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    if (id >> 12) != 0 {
        return with_stack(c, 4, |c, p| {
            c.set_word(p, 0);
            let com = call::<u32>(c, F_MsGetComData, &[id.into(), p.into()]);
            c.word(p).wrapping_add(c.word(com + battle_text::HELP + (hira as u32).wrapping_mul(4)))
        });
    }
    let mut ch = 0u32;
    if call::<u32>(c, F_MsGetChrTop, &[]) != 0 {
        ch = chr(c, id);
        let tbl = c.word(g_BtlFileText);
        let mut idx: u32 = 0xFF;
        match kind {
            1 => idx = c.u8(ch + btl_chr::INFO_INDEX) as u32,
            2 => idx = c.u8(ch + btl_chr::DETAIL_INDEX) as u32,
            _ => {}
        }
        if idx != 0xFF && tbl != 0 {
            let slot = idx.wrapping_mul(2).wrapping_add(hira as u32).wrapping_mul(4);
            result = tbl.wrapping_add(c.u16(tbl.wrapping_add(slot)) as u32);
        }
    }
    if result != 0 {
        return result;
    }
    if call::<i32>(c, F_MsGetRamChrMonster, &[id.into()]) == 0 {
        let table = c.word(g_MsPlayerDataTable);
        return with_stack(c, 4, |c, base| {
            let p = call::<u32>(c, F_MsGetExcelData, &[id.into(), table.into(), base.into()]);
            let b = c.word(base);
            match kind {
                0 => b.wrapping_add(c.u16(p + battle_text::NAME + (hira as u32).wrapping_mul(4)) as u32),
                1 | 2 => b.wrapping_add(c.u16(p + battle_text::HELP + (hira as u32).wrapping_mul(4)) as u32),
                _ => 0,
            }
        });
    } else if ch != 0 {
        let english = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        let tbl = c.word(ch + btl_chr::MONSTER_DATA + (english as u32).wrapping_mul(4));
        match kind {
            1 => {
                return (tbl + monster::TEXT).wrapping_add(c.u16(tbl + monster::INFO + (hira as u32).wrapping_mul(4)) as u32);
            }
            2 => {
                return (tbl + monster::TEXT).wrapping_add(c.u16(tbl + monster::DETAIL + (hira as u32).wrapping_mul(4)) as u32);
            }
            _ => {}
        }
    }
    result
}

pub fn ms_menu_get_chr_skip_command(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    if c.i8(btl + game_state::MENU_SKIP_ALL) != 0 {
        r = 0xFF;
    } else if c.i8(btl + game_state::MENU_SKIP_ON) != 0 {
        let ch = chr(c, id);
        r = c.u16(ch + btl_chr::PARAMS + chr_params::SKIP_COMMAND) as i32;
    }
    r
}

pub fn ms_menu_open_title_window(c: &mut Ctx, a: i32, v: i32) {
    if call::<i32>(c, F_TOBtlOpenSignWindow, &[(a as u16).into()]) != 0 {
        c.set_u8(btl + game_state::TITLE_FRAMES, v as u8);
        c.set_u8(btl + game_state::TITLE_DURATION, v as u8);
    }
}

pub fn ms_menu_close_title_window(c: &mut Ctx, keep: i32) {
    let frames = c.i8(btl + game_state::TITLE_FRAMES) as i32;
    let duration = c.i8(btl + game_state::TITLE_DURATION) as i32;
    if keep != 0 && frames > duration - 45 {
        c.set_u8(btl + game_state::TITLE_FRAMES, (45 - (duration - frames)) as u8);
        return;
    }
    c.set_u8(btl + game_state::TITLE_FRAMES, 0);
    c.set_u8(btl + game_state::TITLE_DURATION, 0);
    call::<()>(c, F_TOBtlCloseSignWindow, &[]);
}

pub fn ms_set_btl_set_command_flag(c: &mut Ctx, v: u8) {
    c.set_u8(g_BtlSetCommandFlag, v);
}

pub fn ms_menu_get_menu1_text(c: &mut Ctx, a: i32, b: i32) -> u32 {
    ms_menu_get_text(c, 1, a, b)
}

game! {
    F_MsPaymentProcess => ms_payment_process(u32) -> i32;
    F_MsMenuReadTextDone => ms_menu_read_text_done(u32);
    F_MsMenuInitText => ms_menu_init_text();
    F_MsMenuReadText => ms_menu_read_text(i32, i32) -> i32;
    F_MsMenuFreeText => ms_menu_free_text(u32) -> i32;
    F_MsMenuGetTextStatus => ms_menu_get_text_status(u32) -> i32;
    F_MsMenuGetText => ms_menu_get_text(i32, i32, i32) -> u32;
    F_MsMenuGetHelp => ms_menu_get_help(i32, i32, i32) -> u32;
    F_MsMenuGetBtlEndText => ms_menu_get_btl_end_text(i32, i32) -> u32;
    F_MsGetRomBtlText => ms_get_rom_btl_text(i32, i32) -> u32;
    F_MsMenuStatusNum => ms_menu_status_num(i32, u32) -> u32;
    F_MsMenuStatusNumSize => ms_menu_status_num_size() -> i32;
    F_MsMenuCheckLook => ms_menu_check_look() -> i32;
    F_MsMenuCheckChrLook => ms_menu_check_chr_look(i32) -> i32;
    F_MsMenuCheckChrLive => ms_menu_check_chr_live(i32) -> i32;
    F_MsMenuAbsElement => ms_menu_abs_element(i32) -> u8;
    F_MsMenuInvElement => ms_menu_inv_element(i32) -> u8;
    F_MsMenuHalfElement => ms_menu_half_element(i32) -> u8;
    F_MsMenuWeakElement => ms_menu_weak_element(i32) -> u8;
    F_MsMenuBitStatus => ms_menu_bit_status(i32) -> i32;
    F_MsMenuCountStatus => ms_menu_count_status(i32) -> u32;
    F_MsMenuBitStatus2 => ms_menu_bit_status2(i32) -> i32;
    F_MsMenuDefBitStatus => ms_menu_def_bit_status(i32) -> u32;
    F_MsMenuDefCountStatus => ms_menu_def_count_status(i32) -> u32;
    F_MsMenuDefBitStatus2 => ms_menu_def_bit_status2(i32) -> u16;
    F_MsCheckLeftWindow => ms_check_left_window(i32) -> i32;
    F_MsGetMenuChrInfo => ms_get_menu_chr_info(i32, i32) -> u32;
    F_MsMenuGetChrSkipCommand => ms_menu_get_chr_skip_command(i32) -> i32;
    F_MsMenuOpenTitleWindow => ms_menu_open_title_window(i32, i32);
    F_MsMenuCloseTitleWindow => ms_menu_close_title_window(i32);
    F_MsSetBtlSetCommandFlag => ms_set_btl_set_command_flag(u8);
    F_MsMenuGetMenu1Text => ms_menu_get_menu1_text(i32, i32) -> u32;
}
