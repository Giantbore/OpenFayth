//! Battle cursor above the active character: sets up its geometry and colours, spins it, and draws it on screen.
use crate::prelude::*;

/// Writes four floats in order.
fn set_vec(c: &mut Ctx, base: u32, v: [f32; 4]) {
    for (i, x) in v.iter().enumerate() {
        c.set_float(base + 4 * i as u32, *x);
    }
}

/// Sets the cursor vertices, then gets its four colours from the sequence data.
pub fn to_btl_init_active_chr_cursor(c: &mut Ctx) {
    set_vec(c, g_TOBtlActiveChrCursorVtxTop, [0.0, -0.3, 0.0, 1.0]);
    set_vec(c, g_TOBtlActiveChrCursorVtxLeft, [-1.0, -2.3, 0.0, 1.0]);
    set_vec(c, g_TOBtlActiveChrCursorVtxRight, [1.0, -2.3, 0.0, 1.0]);
    set_vec(c, g_TOBtlActiveChrCursorVtx2Top, [0.0, 0.0, 0.1, 1.0]);
    set_vec(c, g_TOBtlActiveChrCursorVtx2Left, [-1.1, -2.2, 0.1, 1.0]);
    set_vec(c, g_TOBtlActiveChrCursorVtx2Right, [1.1, -2.2, 0.1, 1.0]);
    call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOBtlActiveChrCursorSeqDum75.into(), g_TOBtlActiveChrCursorColorA.into()]);
    call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOBtlActiveChrCursorSeqDum76.into(), g_TOBtlActiveChrCursorColorB.into()]);
    call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOBtlActiveChrCursorSeqDum77.into(), g_TOBtlActiveChrCursorColorC.into()]);
    call::<()>(c, F_TOSeqGetColor, &[2i32.into(), g_TOBtlActiveChrCursorSeqDum78.into(), g_TOBtlActiveChrCursorColorD.into()]);
}

/// Turns the cursor by 6 degrees per frame, kept within plus or minus pi.
pub fn to_btl_ctrl_active_chr_cursor(c: &mut Ctx) {
    let a = g_TOBtlActiveChrCursorAng + 4;
    let v = fadd(c.float(a), 0.10471976f32);
    c.set_float(a, v);
    if flt(3.1415927f32, c.float(a)) {
        let v = fsub(c.float(a), 6.2831855f32);
        c.set_float(a, v);
    }
}

/// Projects the cursor triangle on screen and draws it when all its corners are visible.
pub fn to_btl_draw_active_chr_cursor(c: &mut Ctx, character: i32) {
    let mut x = [0i32; 3];
    let mut y = [0i32; 3];

    call::<()>(c, F_MsGetChrHeadPos, &[character.into(), g_TOBtlActiveChrHeadPos.into()]);
    call::<()>(c, F_MsCopyScreenMatrix, &[g_TOBtlScreenMtx.into()]);
    call::<()>(c, F_MsCopyCameraMatrix, &[g_TOBtlCameraMtx.into()]);
    call::<()>(c, F_sceVu0UnitMatrix, &[g_TOBtlActiveChrCursorUnitMtx.into()]);
    call::<()>(c, F_sceVu0RotMatrix, &[
        g_TOBtlActiveChrCursorWorldMtx.into(),
        g_TOBtlActiveChrCursorUnitMtx.into(),
        g_TOBtlActiveChrCursorAng.into(),
    ]);
    call::<()>(c, F_sceVu0TransMatrix, &[
        g_TOBtlActiveChrCursorWorldMtx.into(),
        g_TOBtlActiveChrCursorWorldMtx.into(),
        g_TOBtlActiveChrHeadPos.into(),
    ]);
    call::<()>(c, F_sceVu0MulMatrix, &[
        g_TOBtlActiveChrCursorViewMtx.into(),
        g_TOBtlCameraMtx.into(),
        g_TOBtlActiveChrCursorWorldMtx.into(),
    ]);
    call::<()>(c, F_sceVu0MulMatrix, &[
        g_TOBtlActiveChrCursorScreenMtx.into(),
        g_TOBtlScreenMtx.into(),
        g_TOBtlActiveChrCursorViewMtx.into(),
    ]);
    let top = call::<f32>(c, F_MsRotTransPers, &[
        g_TOBtlActiveChrCursorScrTop.into(),
        g_TOBtlActiveChrCursorScreenMtx.into(),
        g_TOBtlActiveChrCursorVtxTop.into(),
        1i32.into(),
    ]);
    if fle(top, 0.0) {
        return;
    }
    let left = call::<f32>(c, F_MsRotTransPers, &[
        g_TOBtlActiveChrCursorScrLeft.into(),
        g_TOBtlActiveChrCursorScreenMtx.into(),
        g_TOBtlActiveChrCursorVtxLeft.into(),
        1i32.into(),
    ]);
    if fle(left, 0.0) {
        return;
    }
    let right = call::<f32>(c, F_MsRotTransPers, &[
        g_TOBtlActiveChrCursorScrRight.into(),
        g_TOBtlActiveChrCursorScreenMtx.into(),
        g_TOBtlActiveChrCursorVtxRight.into(),
        1i32.into(),
    ]);
    if fle(right, 0.0) {
        return;
    }
    let idx = c.i16(g_TOBtlActiveChrIdx) as i32;
    let flag = call::<i32>(c, F_MsGetActiveCursorFlag, &[idx.into()]) as i8;
    if flag == 1 {
        return;
    }

    x[0] = (c.int(g_TOBtlActiveChrCursorScrTop) >> 4).wrapping_sub(0x700);
    x[1] = (c.int(g_TOBtlActiveChrCursorScrLeft) >> 4).wrapping_sub(0x700);
    x[2] = (c.int(g_TOBtlActiveChrCursorScrRight) >> 4).wrapping_sub(0x700);
    y[0] = (c.int(g_TOBtlActiveChrCursorScrTop + 4) >> 4).wrapping_sub(0x730);
    y[1] = (c.int(g_TOBtlActiveChrCursorScrLeft + 4) >> 4).wrapping_sub(0x730);
    y[2] = (c.int(g_TOBtlActiveChrCursorScrRight + 4) >> 4).wrapping_sub(0x730);
    for i in 0..3 {
        if (x[i].wrapping_sub(1) as u32) >= 0x1FE {
            return;
        }
        if (y[i].wrapping_sub(1) as u32) >= 0x19F {
            return;
        }
    }

    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    let color_a = c.int(g_TOBtlActiveChrCursorColorA) as u32;
    let color_b = c.int(g_TOBtlActiveChrCursorColorB) as u32;
    call::<()>(c, F_TOMkpActiveChrCursor, &[
        x[0].into(), y[0].into(),
        x[1].into(), y[1].into(),
        x[2].into(), y[2].into(),
        color_a.into(), color_b.into(),
    ]);
}

game! {
    F_TOBtlInitActiveChrCursor => to_btl_init_active_chr_cursor();
    F_TOBtlCtrlActiveChrCursor => to_btl_ctrl_active_chr_cursor();
    F_TOBtlDrawActiveChrCursor => to_btl_draw_active_chr_cursor(i32);
}
