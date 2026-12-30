//! World map menu window: its control task (fade in, sound, scene start and close) and its drawing.
use crate::prelude::*;

mod task {
    pub const ON_REGISTER: u32 = 0x8;
    pub const UPDATE: u32 = 0xc;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const STEP: u32 = 0x1c;
    pub const LAYER: u32 = 0x3e;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const DATA: u32 = 0x58;
}

/// Fields of `data.map` (MENU_MAP), relative to the start of `data`.
mod map {
    pub const COLOR: u32 = 0x0;
    pub const ALPHA: u32 = 0xc;
    pub const ALPHA_STEP: u32 = 0x10;
}

/// MENU_MAP(window): the map data of a window task.
fn map_of(window: u32) -> u32 {
    window + task::DATA
}

pub fn tk_menu_ctrl_world_map(c: &mut Ctx, o: u32) {
    let state = o + task::STEP;
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trig = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    match c.int(state) {
        0 => c.set_int(state, 1),
        1 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                c.set_int(state, 2);
            }
        }
        2 => {
            call::<()>(c, F_TODVDFileStartRead, &[0x12i32.into(), 0x17i32.into(), 0x80_0000u32.into()]);
            c.set_int(state, 3);
        }
        3 => {
            if call::<i32>(c, F_TODVDFileReadPoll, &[]) == 0 {
                call::<()>(
                    c,
                    F_TOTransImageHL,
                    &[
                        0x80_0000u32.into(),
                        0x3800i32.into(),
                        0x13i32.into(),
                        0i32.into(),
                        0i32.into(),
                        0x200i32.into(),
                        0x1a0i32.into(),
                    ],
                );
                c.set_int(state, 4);
            }
        }
        4 => {
            to_menu_open_world_map_window(c);
            c.set_int(state, 5);
        }
        5 => {
            if tk_menu_world_map_window_word64(c) == 0x80 {
                c.set_int(state, 6);
            }
        }
        6 => c.set_int(state, 7),
        7 => {
            if (trig & 0x40) != 0 {
                call::<()>(c, F_SndSepPlaySimple, &[(0x8000_0004u32 as i32).into()]);
                c.set_int(state, 8);
            }
        }
        8 => {
            call::<i32>(c, F_TOSeqStopScene, &[1i32.into(), g_TOMenuWorldMapSeqScene30.into()]);
            tk_menu_world_map_window_set_word68(c, -6);
            c.set_int(state, 9);
        }
        9 => {
            if tk_menu_world_map_window_word64(c) == 0 {
                c.set_int(state, 10);
            }
        }
        10 => {
            menu_world_map_close_window(c);
            call::<()>(c, F_TkMenuMainSleepMenu, &[0x17i32.into()]);
        }
        _ => {}
    }
}

pub fn menu_world_map_draw_nop(_c: &mut Ctx) {}

pub fn menu_world_map_regist_nop(_c: &mut Ctx) {}

pub fn menu_world_map_reset_step(c: &mut Ctx, o: u32) {
    c.set_int(o + task::STEP, 0);
}

pub fn menu_world_map_sleep_nop(_c: &mut Ctx) {}

pub fn menu_world_map_remove_nop(_c: &mut Ctx) {}

pub fn to_menu_open_world_map_window(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TOMenuWorldMapTask, t);
    c.set_word(t + task::CAN_CLOSE, 0);
    c.set_int(t + task::STEP, 0);
    let m = map_of(t);
    c.set_int(m + map::ALPHA, 0);
    c.set_word(t + task::ON_REGISTER, F_MenuWorldMap_WindowInitNop);
    c.set_word(t + task::UPDATE, F_Menu_FadeStep);
    c.set_word(t + task::DRAW, F_TOMenuDrawWorldMapWindow);
    c.set_u8(t + task::LAYER, 0x7);
    c.set_int(m + map::COLOR, 0x80);
    c.set_int(m + map::COLOR + 4, 0x80);
    c.set_int(m + map::COLOR + 8, 0x80);
    c.set_int(m + map::ALPHA_STEP, 0x6);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_world_map_close_window(c: &mut Ctx) {
    let t = c.word(g_TOMenuWorldMapTask);
    if t != 0 {
        c.set_u8(t + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TOMenuWorldMapTask, 0);
    }
}

pub fn menu_world_map_window_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_fade_step(c: &mut Ctx, o: u32) {
    let m = map_of(o);
    let alpha = c.int(m + map::ALPHA).wrapping_add(c.int(m + map::ALPHA_STEP));
    c.set_int(m + map::ALPHA, alpha);
    if c.int(m + map::ALPHA) < 0 {
        c.set_int(m + map::ALPHA, 0);
    }
    if c.int(m + map::ALPHA) > 0x80 {
        c.set_int(m + map::ALPHA, 0x80);
    }
}

pub fn to_menu_draw_world_map_window(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
    let m = map_of(t);
    let alpha = c.int(m + map::ALPHA);
    let col = (alpha << 24) | 0x0080_8080;
    call::<()>(c, F_TOMkpUIPicture, &[0i32.into(), 0i32.into(), col.into(), col.into()]);
    if alpha == 0x80 {
        let mut mx = call::<u16>(c, F_AtelGetItemMapX, &[]) as i32;
        let mut my = call::<u16>(c, F_AtelGetItemMapY, &[]) as i32;
        if mx != 0 || my != 0 {
            mx /= 2;
            my = my / 2 - 0x10;
            call::<i32>(c, F_TOSeqStartScene, &[1i32.into(), g_TOMenuWorldMapSeqScene30.into()]);
            call::<()>(
                c,
                F_TOSeqSetScenePosByName,
                &[1i32.into(), g_TOMenuWorldMapSeqScene30.into(), mx.into(), my.into()],
            );
        }
        let ax = c.i16(g_TkMenuMainPlateAX) as i32;
        let ay = c.i16(g_TkMenuMainPlateAY) as i32;
        let aw = c.i16(g_TkMenuMainPlateAW) as i32;
        let bx = c.i16(g_TkMenuMainPlateBX) as i32;
        let by = c.i16(g_TkMenuMainPlateBY) as i32;
        let bw = c.i16(g_TkMenuMainPlateBW) as i32;
        let minx0 = if ax < bx { ax } else { bx };
        let r1 = ax + aw;
        let r2 = bx + bw;
        let minx = (0x200 - ((if r1 < r2 { r1 } else { r2 }) - minx0)) / 2 - minx0;
        let a_c0 = c.int(g_TkMenuMainPlateAColor0);
        let a_c1 = c.int(g_TkMenuMainPlateAColor1);
        call::<()>(
            c,
            F_TOMkpShapePair,
            &[0xD2i32.into(), 0xD3i32.into(), (ax + minx).into(), ay.into(), aw.into(), a_c0.into(), a_c1.into()],
        );
        let b_c0 = c.int(g_TkMenuMainPlateBColor0);
        let b_c1 = c.int(g_TkMenuMainPlateBColor1);
        call::<()>(
            c,
            F_TOMkpShapePair,
            &[0xD8i32.into(), 0xD9i32.into(), (bx + minx).into(), by.into(), bw.into(), b_c0.into(), b_c1.into()],
        );
        let icon_x = c.i16(g_TkMenuMainPlateBIconOfsX) as i32;
        let icon_y = c.i16(g_TkMenuMainPlateBIconOfsY) as i32;
        call::<()>(
            c,
            F_TOMkpShapeXY,
            &[0xEFi32.into(), (bx + icon_x + minx).into(), (by + icon_y).into()],
        );
        let a = call::<u16>(c, F_AtelGetPlaceId, &[]) as i32;
        let cfg = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        let name = call::<u32>(c, F_AtelGetSaveDicName, &[a.into(), cfg.into()]);
        let text_x = c.i16(g_TkMenuMainPlateBTextOfsX) as i32;
        let text_y = c.i16(g_TkMenuMainPlateBTextOfsY) as i32;
        call::<()>(
            c,
            F_TODrawPlainTextDefault,
            &[name.into(), (bx + text_x + minx).into(), (by + text_y).into()],
        );
    }
    call::<()>(c, F_TOMenuDrawKickTmp, &[]);
}

pub fn tk_menu_world_map_window_word64(c: &mut Ctx) -> i32 {
    let t = c.word(g_TOMenuWorldMapTask);
    c.int(map_of(t) + map::ALPHA)
}

pub fn tk_menu_world_map_window_set_word68(c: &mut Ctx, v: i32) {
    let t = c.word(g_TOMenuWorldMapTask);
    c.set_int(map_of(t) + map::ALPHA_STEP, v);
}

game! {
    F_TkMenuCtrlWorldMap => tk_menu_ctrl_world_map(u32);
    F_MenuWorldMap_DrawNop => menu_world_map_draw_nop();
    F_MenuWorldMap_RegistNop => menu_world_map_regist_nop();
    F_MenuWorldMap_ResetStep => menu_world_map_reset_step(u32);
    F_MenuWorldMap_SleepNop => menu_world_map_sleep_nop();
    F_MenuWorldMap_RemoveNop => menu_world_map_remove_nop();
    F_TOMenuOpenWorldMapWindow => to_menu_open_world_map_window() -> u32;
    F_MenuWorldMap_CloseWindow => menu_world_map_close_window();
    F_MenuWorldMap_WindowInitNop => menu_world_map_window_init_nop(u32);
    F_Menu_FadeStep => menu_fade_step(u32);
    F_TOMenuDrawWorldMapWindow => to_menu_draw_world_map_window(u32);
    F_TkMenuWorldMapWindowWord64 => tk_menu_world_map_window_word64() -> i32;
    F_TkMenuWorldMapWindowSetWord68 => tk_menu_world_map_window_set_word68(i32);
}
