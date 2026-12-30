//! Camera handles used by the battle and event scripts: three slots for each of four kinds, reset, freed and bound to actors.
use crate::prelude::*;

pub fn ms_atel_camera_init(c: &mut Ctx) {
    for i in 0..3u32 {
        c.set_int(g_MsAtelCameraIdKind1 + i * 4, 0);
        c.set_int(g_MsAtelCameraIdKind0 + i * 4, 0);
        c.set_int(g_MsAtelCameraIdKind2 + i * 4, 0);
        c.set_int(g_MsAtelCameraIdKind3 + i * 4, 0);
    }
}

pub fn ms_atel_get_camera_id(c: &mut Ctx, a: i32, kind: i32, i: u32) -> i32 {
    let mut h = 0;
    if i < 3 {
        match kind {
            0 => {
                let p = g_MsAtelCameraIdKind0 + i * 4;
                if c.int(p) == 0 {
                    let v = call::<i32>(c, F_MsCameraGet, &[a.into(), (i as i32).into(), 3i32.into()]);
                    c.set_int(p, v);
                }
                h = c.int(p);
            }
            1 => {
                let p = g_MsAtelCameraIdKind1 + i * 4;
                if c.int(p) == 0 {
                    let v = call::<i32>(c, F_MsCameraGet, &[a.into(), (i as i32).into(), 1i32.into()]);
                    c.set_int(p, v);
                }
                h = c.int(p);
            }
            2 => {
                let p = g_MsAtelCameraIdKind2 + i * 4;
                if c.int(p) == 0 {
                    let v = call::<i32>(c, F_MsCameraGet, &[a.into(), (i as i32).into(), 5i32.into()]);
                    c.set_int(p, v);
                }
                h = c.int(p);
            }
            3 => {
                let p = g_MsAtelCameraIdKind3 + i * 4;
                if c.int(p) == 0 {
                    let v = call::<i32>(c, F_MsCameraGet, &[a.into(), (i as i32).into(), 7i32.into()]);
                    c.set_int(p, v);
                }
                h = c.int(p);
            }
            _ => {}
        }
    }
    h
}

pub fn ms_atel_free_camera_id(c: &mut Ctx, kind: i32, i: u32) {
    if i < 3 {
        match kind {
            0 => {
                let p = g_MsAtelCameraIdKind0 + i * 4;
                let h = c.int(p);
                call::<i32>(c, F_MsCameraFree, &[h.into()]);
                c.set_int(p, 0);
            }
            1 => {
                let p = g_MsAtelCameraIdKind1 + i * 4;
                let h = c.int(p);
                call::<i32>(c, F_MsCameraFree, &[h.into()]);
                c.set_int(p, 0);
            }
            2 => {
                let p = g_MsAtelCameraIdKind2 + i * 4;
                let h = c.int(p);
                call::<i32>(c, F_MsCameraFree, &[h.into()]);
                c.set_int(p, 0);
            }
            3 => {
                let p = g_MsAtelCameraIdKind3 + i * 4;
                let h = c.int(p);
                call::<i32>(c, F_MsCameraFree, &[h.into()]);
                c.set_int(p, 0);
            }
            _ => {}
        }
    }
}

pub fn ms_atel_reset_move_camera_id(c: &mut Ctx, kind: i32) {
    let base = match kind {
        0 => g_MsAtelCameraIdKind0,
        1 => g_MsAtelCameraIdKind1,
        2 => g_MsAtelCameraIdKind2,
        3 => g_MsAtelCameraIdKind3,
        _ => return,
    };
    for i in 0..3u32 {
        let h = c.int(base + i * 4);
        call::<i32>(c, F_MsCameraResetMove, &[h.into(), 0i32.into()]);
        let h = c.int(base + i * 4);
        call::<i32>(c, F_MsCameraResetMove, &[h.into(), 1i32.into()]);
    }
}

pub fn ms_atel_get_camera(c: &mut Ctx, a: u32, kind: i32, i: i32) -> i32 {
    let h = call::<u32>(c, F_AtelGetCameraWorkAdrs, &[a.into()]);
    if c.int(h) == 0 {
        let mut kind = kind;
        if kind == 0 {
            let map_id = call::<i32>(c, F_AtelGetEventMapCameraId, &[]);
            let actor_id = call::<i32>(c, F_AtelGetActorId, &[a.into()]);
            kind = (map_id == actor_id) as i32;
        }
        let v = ms_atel_get_camera_id(c, 5, kind, i as u32);
        c.set_int(h, v);
    }
    c.int(h)
}

pub fn ms_bind_camera(c: &mut Ctx, a: u32, kind: i32, i: i32) -> i32 {
    let mut r = 0;
    match kind {
        0 | 1 | 2 | 3 => {
            r = ms_atel_get_camera(c, a, kind, i);
        }
        _ => {}
    }
    r
}

pub fn ms_bind_off_camera(c: &mut Ctx, a: u32) {
    let w = call::<u32>(c, F_AtelGetCameraWorkAdrs, &[a.into()]);
    let h = c.int(w);
    if h != 0 {
        for i in 0..3u32 {
            if h == c.int(g_MsAtelCameraIdKind1 + i * 4) {
                c.set_int(g_MsAtelCameraIdKind1 + i * 4, 0);
            }
            if h == c.int(g_MsAtelCameraIdKind0 + i * 4) {
                c.set_int(g_MsAtelCameraIdKind0 + i * 4, 0);
            }
            if h == c.int(g_MsAtelCameraIdKind2 + i * 4) {
                c.set_int(g_MsAtelCameraIdKind2 + i * 4, 0);
            }
            if h == c.int(g_MsAtelCameraIdKind3 + i * 4) {
                c.set_int(g_MsAtelCameraIdKind3 + i * 4, 0);
            }
        }
        call::<i32>(c, F_MsCameraFree, &[h.into()]);
        c.set_int(w, 0);
    }
}

pub fn ms_battle_camera_free(c: &mut Ctx) {
    for i in 0..3u32 {
        ms_atel_free_camera_id(c, 2, i);
        ms_atel_free_camera_id(c, 3, i);
    }
    call::<()>(c, F_MsScreenFocusReset, &[]);
}

game! {
    F_MsAtelCameraInit => ms_atel_camera_init();
    F_MsAtelGetCameraID => ms_atel_get_camera_id(i32, i32, u32) -> i32;
    F_MsAtelFreeCameraID => ms_atel_free_camera_id(i32, u32);
    F_MsAtelResetMoveCameraID => ms_atel_reset_move_camera_id(i32);
    F_MsAtelGetCamera => ms_atel_get_camera(u32, i32, i32) -> i32;
    F_MsBindCamera => ms_bind_camera(u32, i32, i32) -> i32;
    F_MsBindOffCamera => ms_bind_off_camera(u32);
    F_MsBattleCameraFree => ms_battle_camera_free();
}
