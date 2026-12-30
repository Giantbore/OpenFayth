//! Screenshot capture control and capture-to-file helpers (tu_036, 0x11f8d0-0x11fc58).
use crate::prelude::*;

// Globals not listed in addr.txt.
const G_SG_CAPTURE_FRAMES_LEFT: u32 = 0x00307fe0;
const D_02004A1C: u32 = 0x02004a1c;
const D_02004A20: u32 = 0x02004a20;
const D_02004A24: u32 = 0x02004a24;
const D_02004A28: u32 = 0x02004a28;
const D_02004A2C: u32 = 0x02004a2c;

// Function not listed in addr.txt (name gives address 0x00202CF08).
const F_FUNC_202CF08: u32 = 0x00202cf08;

pub fn sg_capture_get_gui_hide(c: &mut Ctx) -> i32 {
    let mut r: i32 = 0;
    if c.int(G_SG_CAPTURE_FRAMES_LEFT) != 0 {
        r = (c.int(g_SgCaptureGuiHide) != 0) as i32;
    }
    r
}

pub fn sg_capture_enable(c: &mut Ctx) {
    c.set_int(G_SG_CAPTURE_FRAMES_LEFT, 1);
    let gui = c.i8(g_SgCaptureGui) as i32;
    c.set_int(g_SgCaptureGuiHide, 1i32.wrapping_sub(gui & 1));
    c.set_int(g_SgCaptureDelay, 3);
    c.set_int(g_SgCaptureId, 0);
    c.set_int(g_SgCaptureContinuous, 0);
    c.set_u8(g_SgCaptureTimestamp + 0, c.u8(D_02004A28));
    c.set_u8(g_SgCaptureTimestamp + 1, c.u8(D_02004A2C));
    c.set_u8(g_SgCaptureTimestamp + 2, c.u8(D_02004A1C));
    c.set_u8(g_SgCaptureTimestamp + 3, c.u8(D_02004A20));
    c.set_u8(g_SgCaptureTimestamp + 4, c.u8(D_02004A24));
}

pub fn sg_capture_enable_kari(c: &mut Ctx, a: i32, b: i32) {
    if b != 0 {
        c.set_int(g_SgCaptureId, a);
        c.set_int(G_SG_CAPTURE_FRAMES_LEFT, b);
        c.set_int(g_SgCaptureGuiHide, 1);
        c.set_int(g_SgCaptureDelay, 3);
        c.set_int(g_SgCaptureContinuous, 0);
        c.set_int(g_SgCaptureCounter, 0);
        c.set_u8(g_SgCaptureTimestamp + 0, c.u8(D_02004A28));
        c.set_u8(g_SgCaptureTimestamp + 1, c.u8(D_02004A2C));
        c.set_u8(g_SgCaptureTimestamp + 2, c.u8(D_02004A1C));
        c.set_u8(g_SgCaptureTimestamp + 3, c.u8(D_02004A20));
        c.set_u8(g_SgCaptureTimestamp + 4, c.u8(D_02004A24));
    }
}

pub fn sg_capture_enable_kari_on(c: &mut Ctx, v: i32) {
    c.set_int(g_SgCaptureId, v);
    c.set_int(G_SG_CAPTURE_FRAMES_LEFT, 1);
    c.set_int(g_SgCaptureGuiHide, 1);
    c.set_int(g_SgCaptureContinuous, 1);
    c.set_int(g_SgCaptureCounter, 0);
    c.set_u8(g_SgCaptureTimestamp + 0, c.u8(D_02004A28));
    c.set_u8(g_SgCaptureTimestamp + 1, c.u8(D_02004A2C));
    c.set_u8(g_SgCaptureTimestamp + 2, c.u8(D_02004A1C));
    c.set_u8(g_SgCaptureTimestamp + 3, c.u8(D_02004A20));
    c.set_u8(g_SgCaptureTimestamp + 4, c.u8(D_02004A24));
}

pub fn sg_capture_enable_kari_off(c: &mut Ctx) {
    c.set_int(G_SG_CAPTURE_FRAMES_LEFT, 0);
}

pub fn sg_capture(c: &mut Ctx) -> i32 {
    with_stack(c, 0x200, |c, buf| {
        if c.int(G_SG_CAPTURE_FRAMES_LEFT) == 0 {
            return 0i32;
        }
        let user_name: u32 = call(c, F_Sg_GetUserName, &[]);
        if user_name != 0 {
            if c.int(g_SgCaptureNeedMkdir) != 0 {
                let user_name2: u32 = call(c, F_Sg_GetUserName, &[]);
                call::<i32>(c, F_sprintf, &[buf.into(), g_SgCaptureMkdirCmdFmt.into(), user_name2.into()]);
                call::<()>(c, F_FUNC_202CF08, &[buf.into(), buf.into()]);
                let user_name3: u32 = call(c, F_Sg_GetUserName, &[]);
                call::<i32>(c, F_sprintf, &[buf.into(), g_SgCaptureChmodCmdFmt.into(), user_name3.into()]);
                call::<()>(c, F_FUNC_202CF08, &[buf.into(), buf.into()]);
                c.set_int(g_SgCaptureNeedMkdir, 0);
            }
            let user_name4: u32 = call(c, F_Sg_GetUserName, &[]);
            let id = c.int(g_SgCaptureId);
            let t0 = c.i8(g_SgCaptureTimestamp + 0) as i32;
            let t1 = c.i8(g_SgCaptureTimestamp + 1) as i32;
            let t2 = c.i8(g_SgCaptureTimestamp + 2) as i32;
            let t3 = c.i8(g_SgCaptureTimestamp + 3) as i32;
            let t4 = c.i8(g_SgCaptureTimestamp + 4) as i32;
            let counter = c.int(g_SgCaptureCounter);
            call::<i32>(
                c,
                F_sprintf,
                &[
                    buf.into(),
                    g_SgCaptureUserPathFmt.into(),
                    user_name4.into(),
                    id.into(),
                    t0.into(),
                    t1.into(),
                    t2.into(),
                    t3.into(),
                    t4.into(),
                    counter.into(),
                ],
            );
        } else {
            let id = c.int(g_SgCaptureId);
            let t0 = c.i8(g_SgCaptureTimestamp + 0) as i32;
            let t1 = c.i8(g_SgCaptureTimestamp + 1) as i32;
            let t2 = c.i8(g_SgCaptureTimestamp + 2) as i32;
            let t3 = c.i8(g_SgCaptureTimestamp + 3) as i32;
            let t4 = c.i8(g_SgCaptureTimestamp + 4) as i32;
            let counter = c.int(g_SgCaptureCounter);
            call::<i32>(
                c,
                F_sprintf,
                &[
                    buf.into(),
                    g_SgCapturePathFmt.into(),
                    id.into(),
                    t0.into(),
                    t1.into(),
                    t2.into(),
                    t3.into(),
                    t4.into(),
                    counter.into(),
                ],
            );
        }
        if c.int(g_SgCaptureContinuous) != 0 {
            call::<()>(c, F_Sg_CaptureToFile, &[buf.into()]);
            let counter = c.int(g_SgCaptureCounter);
            c.set_int(g_SgCaptureCounter, counter.wrapping_add(1));
        } else if c.int(g_SgCaptureDelay) == 0 {
            call::<()>(c, F_Sg_CaptureToFile, &[buf.into()]);
            let counter = c.int(g_SgCaptureCounter);
            c.set_int(g_SgCaptureCounter, counter.wrapping_add(1));
            let frames_left = c.int(G_SG_CAPTURE_FRAMES_LEFT);
            c.set_int(G_SG_CAPTURE_FRAMES_LEFT, frames_left.wrapping_sub(1));
        } else {
            let delay = c.int(g_SgCaptureDelay);
            c.set_int(g_SgCaptureDelay, delay.wrapping_sub(1));
        }
        1i32
    })
}

game! {
    F_Sg_CaptureGetGuiHide => sg_capture_get_gui_hide() -> i32;
    F_Sg_CaptureEnable => sg_capture_enable();
    F_Sg_CaptureEnable_Kari => sg_capture_enable_kari(i32, i32);
    F_Sg_CaptureEnable_KariOn => sg_capture_enable_kari_on(i32);
    F_Sg_CaptureEnable_KariOff => sg_capture_enable_kari_off();
    F_Sg_Capture => sg_capture() -> i32;
}
