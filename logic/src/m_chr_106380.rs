//! Camera and screen matrices of the character system: 64-byte blocks copied in and out of the game's memory, and their addresses.
use crate::prelude::*;

/// Copies one 64-byte matrix block (Blk64) from `src` to `dst`, eight 64-bit words in order.
fn copy_blk64(c: &mut Ctx, dst: u32, src: u32) {
    for i in 0..8 {
        let v = c.long(src + i * 8);
        c.set_long(dst + i * 8, v);
    }
}

pub fn ch_sys_set_camera_matrix(c: &mut Ctx, src: u32) {
    copy_blk64(c, g_ChrCameraMatrix, src);
}

pub fn ch_sys_set_screen_matrix(c: &mut Ctx, src: u32) {
    copy_blk64(c, g_ChrScreenMatrix, src);
}

pub fn ch_sys_get_screen_matrix_ptr(_c: &mut Ctx) -> u32 {
    g_ChrScreenMatrix
}

pub fn ch_sys_get_camera_matrix_ptr(_c: &mut Ctx) -> u32 {
    g_ChrCameraMatrix
}

game! {
    F_Ch_SysSetCameraMatrix => ch_sys_set_camera_matrix(u32);
    F_Ch_SysSetScreenMatrix => ch_sys_set_screen_matrix(u32);
    F_Ch_SysGetScreenMatrixPtr => ch_sys_get_screen_matrix_ptr() -> u32;
    F_Ch_SysGetCameraMatrixPtr => ch_sys_get_camera_matrix_ptr() -> u32;
}
