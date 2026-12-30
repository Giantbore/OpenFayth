//! Sound 3D slots and the camera matrices used to place sounds (ATEL, 0x135e88 area).
use crate::prelude::*;

const SOUND_SLOTS: i32 = 16;

mod snd3d_work {
    pub const SIZE: u32 = 0x24;
    pub const SEP: u32 = 0x0;
    pub const PARAM: u32 = 0x4;
    pub const PAN: u32 = 0x20;
    pub const VOLUME: u32 = 0x21;
}

mod ev_game_state {
    pub const CONTROLLED_ACTOR_ID: u32 = 0xa;
}

mod actor_state {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
}

/// Copies the camera matrix, then computes the inverse matrix relative to the controlled actor.
pub fn atel_set_snd_camera_pos(c: &mut Ctx) {
    call::<()>(c, F_MsCopyCameraMatrix, &[g_AtelSndCameraMatrix.into()]);
    c.set_int(g_AtelSndVu0MatrixKind, -1);
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0u32.into()]);
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let controlled = c.u16(ctrl + ev_game_state::CONTROLLED_ACTOR_ID);
    if controlled != 0xFFFF {
        with_stack(c, 64, |c, mat| {
            call::<()>(c, F_sceVu0InversMatrix, &[mat.into(), g_AtelSndCameraMatrix.into()]);
            let basic = call::<u32>(c, F_AtelGetBasicWork, &[controlled.into()]);
            let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[basic.into()]);
            let x = c.float(st + actor_state::X);
            let y = c.float(st + actor_state::Y);
            let z = c.float(st + actor_state::Z);
            c.set_float(mat + 48, x);
            c.set_float(mat + 52, y);
            c.set_float(mat + 56, z);
            call::<()>(c, F_sceVu0InversMatrix, &[g_AtelSndActorCameraMatrix.into(), mat.into()]);
        });
    } else {
        call::<()>(c, F_sceVu0CopyMatrix, &[g_AtelSndActorCameraMatrix.into(), g_AtelSndCameraMatrix.into()]);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

pub fn atel_clear_camera_matrix_flag(c: &mut Ctx) {
    c.set_int(g_AtelSndVu0MatrixKind, -1);
}

pub fn atel_calc_sound(c: &mut Ctx, a: u32, b: i32) {
    call::<()>(c, F_Snd3dFootRequest, &[a.into(), b.into(), 0x100i32.into()]);
}

pub fn atel_set_snd3d_volume_total_ratio(c: &mut Ctx, v: f32) {
    c.set_float(g_AtelSnd3dVolumeTotalRatio, v);
}

pub fn atel_set_snd3d_volume_diff_ratio(c: &mut Ctx, v: f32) {
    c.set_float(g_AtelSnd3dVolumeDiffRatio, v);
}

/// Updates the volume ratio, places the camera, then runs the foot request on every slot.
pub fn atel_exec_sound(c: &mut Ctx) {
    let value = fadd(c.float(g_AtelSnd3dVolumeTotalRatio), c.float(g_AtelSnd3dVolumeDiffRatio));
    c.set_float(g_AtelSnd3dVolumeTotalRatio, value);
    if flt(value, 0.0) {
        c.set_float(g_AtelSnd3dVolumeTotalRatio, 0.0);
    }
    if flt(1.0, c.float(g_AtelSnd3dVolumeTotalRatio)) {
        c.set_float(g_AtelSnd3dVolumeTotalRatio, 1.0);
    }
    atel_set_snd_camera_pos(c);
    for i in 0..SOUND_SLOTS {
        let entry = g_AtelSnd3dWork.wrapping_add((i as u32).wrapping_mul(snd3d_work::SIZE));
        call::<()>(c, F_Snd3dFootRequest, &[entry.into(), 0i32.into(), 0x100i32.into()]);
    }
}

pub fn atel_get_snd3d_work(_c: &mut Ctx, id: i32) -> u32 {
    let n = if id >= 0 {
        if id >= SOUND_SLOTS { SOUND_SLOTS - 1 } else { id }
    } else {
        0
    };
    g_AtelSnd3dWork.wrapping_add((n as u32).wrapping_mul(snd3d_work::SIZE))
}

pub fn atel_clear_snd3d_work(c: &mut Ctx, i: i32) {
    let e = atel_get_snd3d_work(c, i);
    c.set_int(e + snd3d_work::SEP, 0);
    c.set_word(e + snd3d_work::PARAM, 0);
    c.set_u8(e + snd3d_work::PAN, 0);
    c.set_u8(e + snd3d_work::VOLUME, 0);
}

pub fn atel_clear_snd3d_work_all(c: &mut Ctx) {
    for i in 0..SOUND_SLOTS {
        atel_clear_snd3d_work(c, i);
    }
    c.set_float(g_AtelSnd3dVolumeTotalRatio, 0.0);
    c.set_float(g_AtelSnd3dVolumeDiffRatio, 0.0);
}

game! {
    F_AtelSetSndCameraPos => atel_set_snd_camera_pos();
    F_AtelClearCameraMatrixFlag => atel_clear_camera_matrix_flag();
    F_AtelCalcSound => atel_calc_sound(u32, i32);
    F_AtelSetSnd3dVolumeTotalRatio => atel_set_snd3d_volume_total_ratio(f32);
    F_AtelSetSnd3dVolumeDiffRatio => atel_set_snd3d_volume_diff_ratio(f32);
    F_AtelExecSound => atel_exec_sound();
    F_AtelGetSnd3dWork => atel_get_snd3d_work(i32) -> u32;
    F_AtelClearSnd3dWork => atel_clear_snd3d_work(i32);
    F_AtelClearSnd3dWorkAll => atel_clear_snd3d_work_all();
}
