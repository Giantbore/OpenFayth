//! Sg viewer-mode and user-name helpers (tu_028, 0x11a428-0x11a538).
use crate::prelude::*;

// Globals not listed in addr.txt: g_SgUserName (sptr, at 0x00307f08) and
// the s8 at 0x00580822.
const SG_USER_NAME: u32 = 0x00307f08;
const D_00580822_ADDR: u32 = 0x00580822;

pub fn func_0011a428(c: &mut Ctx) -> i8 {
    c.i8(D_00580822_ADDR)
}

pub fn sg_set_user_name(c: &mut Ctx, s: u32) {
    let dup: u32 = call(c, F_Sg_StrDupD, &[s.into()]);
    c.set_word(SG_USER_NAME, dup);
}

pub fn sg_get_viewer_mode(c: &mut Ctx) -> i8 {
    c.i8(g_SgViewerMode)
}

pub fn sg_get_user_name(c: &mut Ctx) -> u32 {
    c.word(SG_USER_NAME)
}

pub fn sg_get_user_name2(c: &mut Ctx) -> u32 {
    if sg_get_viewer_mode(c) != 0 {
        g_SgViewerUserName
    } else {
        c.word(SG_USER_NAME)
    }
}

pub fn sg_init_viewer_args(c: &mut Ctx, argc: i32, argv: u32) {
    let _: i32 = call(c, F_Sg_SetLRButtonMode, &[0i32.into()]);
    c.set_u8(D_00580822_ADDR, (-1i8) as u8);
    c.set_u8(g_SgEffectMatrix, 0);
    c.set_u8(g_SgViewerMode, 0);
    if c.i8(ffx_debugmode) != 0 && argc >= 2 {
        let name: u32 = c.word(argv.wrapping_add(4));
        sg_set_user_name(c, name);
    }
}

game! {
    F_func_0011A428 => func_0011a428() -> i8;
    F_Sg_SetUserName => sg_set_user_name(u32);
    F_Sg_GetViewerMode => sg_get_viewer_mode() -> i8;
    F_Sg_GetUserName => sg_get_user_name() -> u32;
    F_Sg_GetUserName2 => sg_get_user_name2() -> u32;
    F_Sg_InitViewerArgs => sg_init_viewer_args(i32, u32);
}
