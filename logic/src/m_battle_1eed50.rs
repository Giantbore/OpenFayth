//! Battle: returns the number of frames since the last action, as a float (camera count native).
use crate::prelude::*;

pub fn native_70f0_btl_get_camera_count(c: &mut Ctx) -> f32 {
    c.int(g_BtlFramesSinceAction) as f32
}

game! {
    F_Native_70f0_btlGetCameraCount => native_70f0_btl_get_camera_count() -> f32;
}
