//! Sphere Grid low level: display buffers, screen and switch flags, frame counters and the main loop.
use crate::prelude::*;

// Original functions named by their address in the header, absent from addr.txt.
#[allow(non_upper_case_globals)]
const F_func_20318A8: u32 = 0x020318A8;
#[allow(non_upper_case_globals)]
const F_func_20318C8: u32 = 0x020318C8;
#[allow(non_upper_case_globals)]
const F_func_2031620: u32 = 0x02031620;
#[allow(non_upper_case_globals)]
const F_func_202C7C8: u32 = 0x0202C7C8;
#[allow(non_upper_case_globals)]
const F_func_202A528: u32 = 0x0202A528;

/// SgDispEnv: 0x28 bytes, DISPFB at 0x10.
mod disp_env {
    pub const SIZE: u32 = 0x28;
    pub const DISPFB: u32 = 0x10;
}

/// SgDBuffDc: two SgDispEnv, then two pages of 0x170 bytes.
mod dbuff {
    pub const DISP: u32 = 0x00;
    pub const PAGE: u32 = 0x50;
    pub const PAGE_SIZE: u32 = 0x170;
}

/// One page: SgGifTag at 0, then two SgDrawEnv of 0x80 bytes.
mod page {
    pub const TAG: u32 = 0x00;
    pub const DRAW: u32 = 0x10;
    pub const DRAW_SIZE: u32 = 0x80;
}

/// SgDrawEnv: the frame register at 0, the zbuf register at 0x10.
mod draw {
    pub const FRAME: u32 = 0x00;
    pub const ZBUF: u32 = 0x10;
}

/// SgTimer: 14 counters of 4 bytes.
mod timer {
    pub const COUNTERS: u32 = 0x00;
}

/// SgGifTag: the first 64-bit word at 0, the second at 8.
mod gif_tag {
    pub const WORD0: u32 = 0x00;
    pub const WORD1: u32 = 0x08;
}

/// Counter read through the Counters_Flush call.
fn flush(c: &mut Ctx, i: i32) {
    let _ = call::<i32>(c, F_Counters_Flush, &[i.into()]);
}

/// Writes a bit field: `width` bits at bit `lo` of the 64-bit word at `a`, the other bits kept.
fn put_bits(c: &mut Ctx, a: u32, lo: u32, width: u32, v: u64) {
    let mask = ((1u64 << width) - 1) << lo;
    let old = c.long(a);
    c.set_long(a, (old & !mask) | ((v << lo) & mask));
}

/// Sets an on/off flag to `v & 1` and returns its old value.
fn switch_set(c: &mut Ctx, a: u32, v: i32) -> i8 {
    let old = c.i8(a);
    c.set_u8(a, (v & 1) as u8);
    old
}

pub fn sg_get_dbuff_dc(c: &mut Ctx, p: u32) -> u32 {
    if p != 0 {
        let frame = c.int(g_SgFrameCount);
        c.set_int(p, frame);
    }
    g_SgDBuffDc
}

pub fn sg_get_screen_width(c: &mut Ctx) -> i32 {
    c.int(g_SgScreenWidth)
}

pub fn sg_get_screen_height(c: &mut Ctx) -> i32 {
    c.int(g_SgScreenHeight)
}

pub fn sg_get_disp_mode(c: &mut Ctx) -> i8 {
    c.i8(g_SgDispMode)
}

pub fn sg_set_screen_wh(c: &mut Ctx, a: i32, b: i32) {
    c.set_int(g_SgScreenWidth, a);
    c.set_int(g_SgScreenHeight, b);
}

pub fn sg_set_disp_mode(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgDispMode, v as u8);
}

pub fn sg_set_disp_mode_bef(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgDispModeBef, v as u8);
}

pub fn sg_set_movie_gomi_avoid(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgMovieGomiAvoid, v as u8);
}

pub fn sg_set_dbuff_dc(c: &mut Ctx, side: i32) {
    let mut ztest: i32 = 3;
    let mut dy: i32 = 0xE;
    if call::<i32>(c, F_FFXGetVideoMode, &[]) == 1 {
        dy = 0x34;
    }
    let mode = c.i8(g_SgDispMode) as i32;
    let table = g_SgScreenSizeTable.wrapping_add((mode.wrapping_mul(2) as u32).wrapping_mul(2));
    let sw = c.i16(table) as i32;
    let sh = c.i16(table.wrapping_add(2)) as i32;
    sg_set_screen_wh(c, sw, sh);
    if c.i8(g_SgDispMode) != 0 {
        ztest = 0;
    }
    let w = c.int(g_SgScreenWidth);
    let h = c.int(g_SgScreenHeight);
    let fbp0: i32;
    let fbp: i32 = w.wrapping_mul(h) / 2048;
    if ztest != 0 {
        fbp0 = 0;
    } else {
        let t = (dy & 1) as u32;
        let cbit = (t > 1) as i32;
        fbp0 = cbit.wrapping_neg();
    }
    let odd = side & 1;
    if odd != 0 {
        let disp0 = g_SgDBuffDc + dbuff::DISP;
        call::<()>(
            c,
            F_sceGsSetDefDispEnv,
            &[disp0.into(), 1i16.into(), (w as i16).into(), (h as i16).into(), 0i16.into(), (dy as i16).into()],
        );
        put_bits(c, disp0 + disp_env::DISPFB, 0, 9, fbp0 as u64);
    } else {
        let disp1 = g_SgDBuffDc + dbuff::DISP + disp_env::SIZE;
        call::<()>(
            c,
            F_sceGsSetDefDispEnv,
            &[disp1.into(), 1i16.into(), (w as i16).into(), (h as i16).into(), 0i16.into(), (dy as i16).into()],
        );
        put_bits(c, disp1 + disp_env::DISPFB, 0, 9, fbp as u64);
    }
    let index: u32 = if odd != 0 { 0 } else { 1 };
    let pg = g_SgDBuffDc + dbuff::PAGE + index * dbuff::PAGE_SIZE;
    let draw0 = pg + page::DRAW;
    let draw1 = draw0 + page::DRAW_SIZE;
    put_bits(c, pg + page::TAG + gif_tag::WORD0, 0, 15, 16); // NLOOP
    put_bits(c, pg + page::TAG + gif_tag::WORD0, 15, 1, 1); // EOP
    put_bits(c, pg + page::TAG + gif_tag::WORD0, 60, 4, 1); // NREG
    put_bits(c, pg + page::TAG + gif_tag::WORD0, 46, 1, 0); // PRE
    put_bits(c, pg + page::TAG + gif_tag::WORD1, 0, 4, 0xE); // REGS0
    call::<i32>(
        c,
        F_sceGsSetDefDrawEnv,
        &[draw0.into(), 1i16.into(), (w as i16).into(), (h as i16).into(), (ztest as i16).into(), 0x31i16.into()],
    );
    call::<i32>(
        c,
        F_sceGsSetDefDrawEnv2,
        &[draw1.into(), 1i16.into(), (w as i16).into(), (h as i16).into(), (ztest as i16).into(), 0x31i16.into()],
    );
    let fb: i32 = if odd != 0 { 0 } else { fbp };
    put_bits(c, draw1 + draw::FRAME, 0, 9, fb as u64);
    put_bits(c, draw0 + draw::FRAME, 0, 9, fb as u64);
    let zbp = (call::<i32>(c, F_Sg_VramGetAddrZ, &[]) / 2048) as u16;
    put_bits(c, draw1 + draw::ZBUF, 0, 9, zbp as u64);
    put_bits(c, draw0 + draw::ZBUF, 0, 9, zbp as u64);
}

pub fn sg_enable_calc_map(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableCalcMap, v)
}

pub fn sg_enable_get_calc_map(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableCalcMap)
}

pub fn sg_enable_calc_chr(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableCalcChr, v)
}

pub fn sg_enable_get_calc_chr(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableCalcChr)
}

pub fn sg_enable_calc_cam(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableCalcCam, v)
}

pub fn sg_enable_get_calc_cam(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableCalcCam)
}

pub fn sg_enable_draw_map(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableDrawMap, v)
}

pub fn sg_enable_get_draw_map(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableDrawMap)
}

pub fn sg_enable_draw_chr(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableDrawChr, v)
}

pub fn sg_enable_get_draw_chr(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableDrawChr)
}

pub fn sg_enable_draw_gui(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableDrawGui, v)
}

pub fn sg_enable_get_draw_gui(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableDrawGui)
}

pub fn sg_enable_draw_menu(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgEnableDrawMenu, v)
}

pub fn sg_enable_get_draw_menu(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableDrawMenu)
}

pub fn func_0011aa80(_c: &mut Ctx) {}

pub fn sg_get_main_screen_index(c: &mut Ctx) -> i8 {
    c.i8(g_SgMainScreenIndex)
}

pub fn sg_set_map_alpha_fast(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgMapAlphaFast, v as u8);
}

pub fn sg_get_map_alpha_fast(c: &mut Ctx) -> i8 {
    c.i8(g_SgMapAlphaFast)
}

pub fn sg_set_resource9(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgResource9, (v & 0x1) as u8);
}

pub fn sg_get_resource9(c: &mut Ctx) -> i8 {
    c.i8(g_SgResource9)
}

pub fn sg_set_enable_ch_draw_main(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgEnableChDrawMain, v as u8);
}

pub fn sg_get_enable_ch_draw_main(c: &mut Ctx) -> i8 {
    c.i8(g_SgEnableChDrawMain)
}

pub fn sg_toggle_resource9(c: &mut Ctx) -> i32 {
    let next = ((c.i8(g_SgResource9) as i32) + 1) & 1;
    c.set_u8(g_SgResource9, next as u8);
    let stored = c.i8(g_SgResource9) as i32;
    call::<()>(c, F_Sg_RegStoreResource9, &[stored.into()]);
    1 - (c.i8(g_SgResource9) as i32)
}

pub fn sg_toggle_tk_anti(c: &mut Ctx) {
    let next = ((c.u8(g_SgTkAnti) as u32 + 1) & 1) as u8;
    c.set_u8(g_SgTkAnti, next);
}

pub fn sg_enable_get_tk_anti(c: &mut Ctx) -> i8 {
    c.i8(g_SgTkAnti)
}

pub fn sg_enable_tk_anti(c: &mut Ctx, v: i32) -> i8 {
    switch_set(c, g_SgTkAnti, v)
}

pub fn sg_effect_routine_enable(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgEffectRoutineEnable, v as u8);
}

pub fn sg_toggle_effect_matrix(c: &mut Ctx) {
    let next = ((c.u8(g_SgEffectMatrix) as u32 + 1) & 1) as u8;
    c.set_u8(g_SgEffectMatrix, next);
}

pub fn sg_set_pause(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgPause, v as u8);
}

pub fn sg_get_pause(c: &mut Ctx) -> i8 {
    c.i8(g_SgPause)
}

pub fn sg_get_fuka_total(c: &mut Ctx) -> i32 {
    c.int(g_SgCountersSnapshot + timer::COUNTERS)
}

pub fn sg_get_vif1_intr_time(c: &mut Ctx) -> i32 {
    c.int(g_SgVif1IntrTime)
}

pub fn sg_get_fuka(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_SgCountersSnapshot + timer::COUNTERS + (i as u32).wrapping_mul(4))
}

pub fn sg_set_keep_fps(c: &mut Ctx, v: i32) -> i32 {
    let old = c.i8(g_SgKeepFps) as i32;
    c.set_u8(g_SgKeepFps, v as u8);
    old
}

pub fn sg_get_keep_fps(c: &mut Ctx) -> i8 {
    c.i8(g_SgKeepFps)
}

pub fn sg_get_frame_step_scale(c: &mut Ctx) -> f32 {
    c.float(g_SgFrameStepScale)
}

pub fn sg_get_frame_step_fixed(c: &mut Ctx) -> i32 {
    c.int(g_SgFrameStepFixed)
}

pub fn sg_sync_v_callback(c: &mut Ctx) {
    let vcount = c.int(g_SgVCount).wrapping_add(1);
    c.set_int(g_SgVCount, vcount);
    let vcount2 = c.int(g_SgVCount2).wrapping_add(1);
    c.set_int(g_SgVCount2, vcount2);
    call::<()>(c, F_TkScanControler, &[]);
    if c.i8(ffx_debugmode) != 0 {
        call::<()>(c, F_func_20318A8, &[]);
    }
}

pub fn sg_main_init(c: &mut Ctx) {
    call::<()>(c, F_sceDevVif0Reset, &[]);
    call::<()>(c, F_sceDevVu0Reset, &[]);
    call::<()>(c, F_sceDevVu1Reset, &[]);
    call::<()>(c, F_sceVpu0Reset, &[]);
    call::<i32>(c, F_sceDmaReset, &[1i32.into()]);
    call::<()>(c, F_MsBattleMemInit, &[]);
    call::<()>(c, F_MsDebugInfoRead, &[]);
    let video = call::<i32>(c, F_FFXGetVideoMode, &[]);
    let temp16: i32 = if video != 1 { 2 } else { 3 };
    call::<()>(c, F_sceGsResetGraph, &[0i32.into(), 1i32.into(), temp16.into(), 0i32.into()]);
    call::<()>(c, F_sceGsResetPath, &[]);
    let gif = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    c.set_word(dmaGif, gif);
    let vif0 = call::<u32>(c, F_sceDmaGetChan, &[0i32.into()]);
    c.set_word(g_SgDmaVif0Chan, vif0);
    let vif1 = call::<u32>(c, F_sceDmaGetChan, &[1i32.into()]);
    c.set_word(dmaVif1, vif1);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    sg_set_disp_mode(c, 0);
    call::<()>(c, F_sceGsResetGraph, &[0i32.into(), 1i32.into(), temp16.into(), 0i32.into()]);
    sg_set_dbuff_dc(c, 1);
    sg_set_dbuff_dc(c, 0);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<i32>(c, F_sceGsSwapDBuffDc, &[g_SgDBuffDc.into(), 0i32.into()]);
    call::<()>(c, F_Sg_DebugFill, &[(-1i32).into()]);
    call::<()>(c, F_TkSg_IOPInit, &[]);
    call::<i32>(c, F_SsInitIopSound, &[0i32.into()]);
    call::<()>(c, F_Cache_Init, &[]);
    call::<i32>(c, F_scePadInit, &[0i32.into()]);
    call::<()>(c, F_MovieSysInit, &[]);
    call::<()>(c, F_TkInit, &[]);
    call::<()>(c, F_Sg_InitAll, &[]);
    call::<()>(c, F_Ch_InitAll, &[]);
    call::<()>(c, F_Sg_MapInitAll, &[]);
    call::<()>(c, F_yiInit, &[]);
    call::<()>(c, F_MsScreenInit, &[0x200i32.into(), 0x1A0i32.into()]);
    call::<()>(c, F_MsCameraInit, &[]);
    if c.i8(ffx_debugmode) != 0 {
        call::<()>(c, F_func_2031620, &[]);
        call::<()>(c, F_func_202C7C8, &[]);
    }
    call::<()>(c, F_Sg_IdInitAll, &[]);
    call::<()>(c, F_Sg_PlayerInitAll, &[]);
    call::<()>(c, F_MsBattleInit, &[]);
    call::<()>(c, F_pppOtListInit, &[]);
    call::<()>(c, F_op_init_ffx, &[]);
    call::<()>(c, F_op_loop_ffx_before, &[]);
    call::<()>(c, F_op_loop_ffx_after, &[]);
    call::<()>(c, F_MsEffectInit, &[]);
    call::<()>(c, F_Ch_ChrMemHeapSet, &[]);
    call::<()>(c, F_Sg_SetExecSpecialSpeed, &[6i8.into()]);
    call::<i8>(c, F_Sg_SetTkAntiEnable, &[1i32.into()]);
    sg_enable_draw_map(c, 1);
    sg_enable_draw_chr(c, 1);
    sg_enable_calc_map(c, 1);
    sg_enable_calc_chr(c, 1);
    sg_enable_calc_cam(c, 1);
    sg_enable_draw_gui(c, 1);
    sg_enable_draw_menu(c, 1);
    call::<()>(c, F_Sg_SetMouseCameraEnable, &[1i32.into()]);
    sg_effect_routine_enable(c, 1);
    sg_enable_tk_anti(c, 1);
    func_0011aa80(c);
    sg_set_resource9(c, 1);
    sg_set_enable_ch_draw_main(c, 1);
    call::<()>(c, F_Sg_GuiSetTextureAnim, &[1i8.into()]);
    sg_set_pause(c, 0);
    sg_menu_set_reserve(c, -1);
    call::<()>(c, F_TkSetSyncVCallback, &[1i32.into(), F_Sg_SyncVCallback.into()]);
    sg_set_movie_gomi_avoid(c, 0);
    let vcount = c.int(g_SgVCount);
    c.set_int(g_SgMainPrevCount, vcount);
    c.set_int(g_SgFrameCount, 0);
    let scene: i32 = if c.i8(ffx_debugmode) != 0 { 0 } else { 0x17 };
    call::<()>(c, F_TkSetupScene, &[scene.into()]);
    call::<()>(c, F_Sg_SetScreenCenter, &[0x100i32.into(), 0xD0i32.into()]);
    call::<()>(c, F_Sg_CalcScreenMatrix, &[]);
}

pub fn sg_menu_set_reserve(c: &mut Ctx, a: i32) {
    c.set_int(g_SgMenuPendingId, a);
    c.set_int(g_SgMenuResult, -1);
}

pub fn sg_menu_get_result(c: &mut Ctx) -> i32 {
    c.int(g_SgMenuResult)
}

pub fn sg_main_check_menu(c: &mut Ctx) -> i32 {
    let mut result = 0;
    if c.int(g_SgMenuPendingId) != -1 {
        let count = c.int(g_SgVCount);
        let id = c.int(g_SgMenuPendingId);
        let r = call::<i32>(c, F_TOMenuOpen, &[id.into()]);
        c.set_int(g_SgMenuResult, r);
        if c.int(g_SgMenuResult) == 0 {
            let next = count.wrapping_add(1);
            c.set_int(g_SgVCount, next);
            c.set_int(g_SgMainPrevCount, next);
            result = 1;
        }
        c.set_int(g_SgMenuPendingId, -1);
    }
    if (c.int(g_SgPadPressed) & 0x10) != 0 {
        sg_menu_set_reserve(c, 0);
    }
    result
}

pub fn sg_main_calc_rate(c: &mut Ctx) {
    let vcount = c.int(g_SgVCount);
    let prev = c.int(g_SgMainPrevCount);
    let diff: u32 = (vcount.wrapping_sub(prev) as u32) << 7;
    c.set_int(g_SgFrameStepFixed, diff as i32);
    let scale = fmul(diff as f32, 1.0f32 / 256.0);
    c.set_float(g_SgFrameStepScale, scale);
    let vcount2 = c.int(g_SgVCount);
    c.set_int(g_SgMainPrevCount, vcount2);
    if call::<i32>(c, F_Sg_GetCurExecFrames, &[]) != 1 {
        c.set_int(g_SgFrameStepFixed, 0x100);
        c.set_float(g_SgFrameStepScale, 1.0);
    }
}

pub fn sg_main_debug(c: &mut Ctx, _dummy: i32) {
    call::<()>(c, F_Sg_IdDrawMain, &[]);
    flush(c, 4);
    if c.i8(ffx_debugmode) != 0 {
        call::<()>(c, F_Sg_DbDraw, &[]);
        let hide = call::<i32>(c, F_Sg_CaptureGetGuiHide, &[]);
        if hide == 0 && c.i8(g_SgEnableDrawGui) != 0 {
            let dma = c.word(dmaGif);
            let packet = call::<u32>(c, F_Sg_PacketGetPtr, &[]);
            call::<()>(c, F_func_20318C8, &[dma.into(), packet.into()]);
            call::<()>(c, F_Sg_RegUpdate, &[]);
        }
        call::<()>(c, F_func_202A528, &[]);
        if call::<i32>(c, F_Sg_Capture, &[]) != 0 {
            call::<()>(c, F_Sg_SetTkAntiXYB, &[0i32.into(), 1i32.into(), 0x80i32.into()]);
        }
    }
}

pub fn sg_main_loop(c: &mut Ctx) {
    // Local arrays whose addresses are given to other functions: m1 at 0, m0 at 0x40, v at 0x80.
    with_stack(c, 144, |c, s| {
        let m1 = s;
        let m0 = s + 64;
        let v = s + 128;
        c.set_float(v + 8, 10.0);
        c.set_float(v + 4, 10.0);
        c.set_float(v, 10.0);
        call::<()>(c, F_Sg_ControlMain, &[]);
        if sg_main_check_menu(c) == 0 {
            sg_main_calc_rate(c);
            call::<()>(c, F_Sg_ClearCounters, &[]);
            call::<()>(c, F_Ch_AllClearFlags24, &[]);
            let mut i: i32 = 0;
            while i < call::<i32>(c, F_Sg_GetCurExecFrames, &[]) {
                call::<()>(c, F_Sg_ControlPlayer, &[]);
                call::<()>(c, F_MsBattleProcess, &[]);
                call::<()>(c, F_TkCtrl, &[]);
                call::<()>(c, F_TOControlMessageWindow, &[]);
                flush(c, 5);
                if c.i8(g_SgDispMode) == 0 {
                    call::<()>(c, F_op_loop_ffx_before, &[]);
                    call::<()>(c, F_MsEffectProcess, &[0i32.into()]);
                    flush(c, 0xB);
                }
                call::<()>(c, F_MsCameraProcess, &[]);
                if c.i8(g_SgDispMode) == 0 {
                    call::<()>(c, F_Yn_FieldProc, &[]);
                    flush(c, 5);
                }
                if c.i8(g_SgEnableCalcChr) != 0 {
                    call::<()>(c, F_Ch_CalcMain, &[]);
                }
                flush(c, 2);
                call::<()>(c, F_Sg_CameraSetPlayer, &[]);
                i += 1;
            }
            if call::<i32>(c, F_Sg_GetCurExecFrames, &[]) == 0 {
                call::<()>(c, F_MsEffectProcess, &[0i32.into()]);
                if c.i8(g_SgEnableCalcCam) != 0 {
                    call::<()>(c, F_Sg_CameraSetPlayer, &[]);
                    call::<()>(c, F_MsCameraProcess, &[]);
                }
            }
            flush(c, 5);
            if c.i8(g_SgEnableCalcChr) != 0 {
                call::<()>(c, F_Ch_CalcMiddle_Batch, &[]);
                flush(c, 2);
            }
            if c.i8(g_SgEnableDrawMap) != 0 && c.i8(g_SgResource9) != 0 {
                call::<()>(c, F_yiAnimMain, &[]);
                flush(c, 4);
            }
            let mode = c.u8(g_SgDispMode);
            c.set_u8(g_SgDispModeBef, mode);
            call::<()>(c, F_MovieMainUpdate, &[]);
            flush(c, 7);
            let frame = c.int(g_SgFrameCount);
            sg_set_dbuff_dc(c, frame);
            if c.i8(g_SgDispMode) != 0 {
                call::<i32>(c, F_Sg_DrawSetEnvironmentInitMovie, &[]);
            }
            if c.i8(g_SgDispMode) == 0 {
                call::<()>(c, F_Sg_DrawSetEnvironmentInit, &[]);
                call::<()>(c, F_Yn_SetChadist, &[]);
                call::<()>(c, F_Sg_MFIFOReset, &[]);
                call::<()>(c, F_Sg_CalcCameraMatrix, &[]);
                let mut pass: i32 = 0;
                while pass < 2 {
                    let mut i: i32 = 0;
                    loop {
                        let ret = call::<i32>(c, F_MsScreenProcess, &[i.into()]);
                        if ret > 0 {
                            break;
                        }
                        'body: {
                            if ret != 0 {
                                break 'body;
                            }
                            let d = call::<i32>(
                                c,
                                F_MsGetScreenData,
                                &[0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()],
                            );
                            if d == 0 && pass == 0 {
                                break 'body;
                            }
                            if d == 1 && pass != 0 {
                                break 'body;
                            }
                            if d == 0 {
                                c.set_u8(g_SgMainScreenIndex, i as u8);
                            }
                            if c.i8(g_SgEffectMatrix) != 0 {
                                call::<()>(c, F_pppEffectMatrixHookStub, &[m1.into(), m0.into()]);
                            } else {
                                call::<()>(c, F_MsCopyCameraMatrix, &[m1.into()]);
                                call::<()>(c, F_MsCopyScreenMatrix, &[m0.into()]);
                                call::<()>(c, F_pppCameraMatrixHookStub, &[m1.into(), m0.into()]);
                            }
                            call::<()>(c, F_yiSetScaleFactor, &[v.into()]);
                            call::<()>(c, F_yiSetScreenMatrix, &[m0.into()]);
                            call::<()>(c, F_yiSetCameraMatrix, &[m1.into()]);
                            call::<()>(c, F_Ch_SysSetCameraMatrix, &[m0.into()]);
                            call::<()>(c, F_Ch_SysSetScreenMatrix, &[m1.into()]);
                            call::<()>(c, F_Sg_DrawSetEnvironment, &[i.into()]);
                            flush(c, 3);
                            call::<()>(c, F_Sg_AccSetFrameMap, &[]);
                            if c.i8(g_SgEnableDrawMap) != 0 && c.i8(g_SgResource9) != 0 {
                                call::<()>(c, F_Sg_AccSetFrameChr, &[]);
                                call::<()>(c, F_yiDisp, &[]);
                                flush(c, 4);
                            }
                            if c.i8(g_SgMapAlphaFast) != 0 {
                                if c.i8(g_SgEnableDrawMap) != 0 && c.i8(g_SgResource9) != 0 {
                                    call::<()>(c, F_yiDisp2, &[]);
                                    flush(c, 4);
                                }
                                if c.i8(g_SgEnableDrawChr) != 0 && c.i8(g_SgEnableChDrawMain) != 0 {
                                    call::<()>(c, F_Sg_AccDrawBG, &[]);
                                    call::<()>(c, F_Ch_DrawMain, &[]);
                                    flush(c, 2);
                                }
                            } else {
                                if c.i8(g_SgEnableDrawChr) != 0 && c.i8(g_SgEnableChDrawMain) != 0 {
                                    call::<()>(c, F_Sg_AccDrawBG, &[]);
                                    call::<()>(c, F_Ch_DrawMain, &[]);
                                    flush(c, 2);
                                }
                                if c.i8(g_SgEnableDrawMap) != 0 && c.i8(g_SgResource9) != 0 {
                                    call::<()>(c, F_Sg_AccSetFrameChr, &[]);
                                    call::<()>(c, F_yiDisp2, &[]);
                                    flush(c, 4);
                                }
                            }
                        }
                        i += 1;
                    }
                    pass += 1;
                }
                let main_first = c.i8(g_SgMainScreenIndex);
                call::<i32>(c, F_MsScreenProcess, &[main_first.into()]);
                let main_again = c.i8(g_SgMainScreenIndex);
                call::<()>(c, F_Sg_DrawSetEnvironment, &[main_again.into()]);
                call::<()>(c, F_Sg_MFIFOEnd, &[]);
                call::<()>(c, F_Sg_MFIFOSpadSync, &[]);
                call::<()>(c, F_Sg_MFIFOSync, &[]);
                flush(c, 8);
                if c.i8(g_SgEffectRoutineEnable) != 0 && c.i8(g_SgDispModeBef) == 0 && c.i8(g_SgMovieGomiAvoid) == 0 {
                    let mut i: i32 = 0;
                    loop {
                        let n = call::<i32>(c, F_Sg_GetCurExecFrames, &[]);
                        let more = if n != 0 { i < n } else { i < 1 };
                        if !more {
                            break;
                        }
                        call::<()>(c, F_op_loop_ffx_after, &[]);
                        flush(c, 0xB);
                        if i == 0 {
                            call::<()>(c, F_MsBattleDraw, &[]);
                            call::<()>(c, F_TkDrawNoTrans, &[]);
                            flush(c, 3);
                            if c.i8(g_SgEnableDrawMap) != 0 && c.i8(g_SgResource9) != 0 {
                                call::<()>(c, F_Yn_DrawScene, &[]);
                                if call::<i32>(c, F_Ch_IsShadowDrawDeferred, &[]) != 0 {
                                    call::<()>(c, F_Ch_DrawShadow, &[0i32.into()]);
                                }
                                flush(c, 4);
                            }
                        }
                        call::<()>(c, F_op_gs1_transfer, &[]);
                        if c.i8(g_SgTkAnti) != 0 {
                            call::<()>(c, F_yiCallFieldParticle, &[]);
                        }
                        call::<()>(c, F_MsEffectProcess, &[1i32.into()]);
                        call::<()>(c, F_func_00293168, &[]);
                        flush(c, 0xB);
                        call::<()>(c, F_Sg_MFIFOSync, &[]);
                        flush(c, 8);
                        call::<()>(c, F_op_ot_draw, &[]);
                        flush(c, 0xC);
                        i += 1;
                    }
                }
            }
            call::<()>(c, F_Sg_MFIFOSync, &[]);
            flush(c, 8);
            call::<()>(c, F_MovieDrawMemFrame, &[]);
            flush(c, 7);
            call::<()>(c, F_Sg_DrawFilter, &[]);
            call::<()>(c, F_sg_AccSetCurrent, &[]);
            if c.i8(g_SgDispMode) == 0 {
                if c.i8(g_SgEnableDrawMap) != 0 && c.i8(g_SgResource9) != 0 {
                    call::<i32>(c, F_yiScreff_entryIfEnabled, &[]);
                }
                call::<()>(c, F_AtelDrawSemiTrans_thunk, &[]);
                if c.i8(g_SgEnableDrawMenu) != 0 {
                    call::<()>(c, F_TODrawMessageWindow, &[]);
                }
                call::<()>(c, F_TkDrawDebug, &[]);
                flush(c, 3);
                if c.i8(g_SgEffectRoutineEnable) != 0 && c.i8(ffx_debugmode) != 0 {
                    call::<()>(c, F_func_002B4340, &[]);
                }
                flush(c, 0xB);
                sg_main_debug(c, 0);
                flush(c, 1);
                call::<()>(c, F_op_loop_end_ffx, &[]);
                flush(c, 0xB);
            }
        }
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<i32>(c, F_Cache_SweepBG, &[1i32.into()]);
        call::<i32>(c, F_Ch_MemMove, &[]);
        flush(c, 3);
        call::<()>(c, F_Counters_Snapshot, &[]);
        call::<i32>(c, F_TkSyncV, &[2i32.into()]);
        let next_frame = c.int(g_SgFrameCount).wrapping_add(1);
        c.set_int(g_SgFrameCount, next_frame);
        let swap_side = c.int(g_SgFrameCount);
        call::<i32>(c, F_sceGsSwapDBuffDc, &[g_SgDBuffDc.into(), swap_side.into()]);
        call::<()>(c, F_Sg_SetTkAntiXYB, &[0i32.into(), 1i32.into(), 0x80i32.into()]);
        let tk_frame = c.int(g_SgFrameCount);
        let disp = g_SgDBuffDc + dbuff::DISP + ((tk_frame & 1) as u32) * disp_env::SIZE;
        call::<()>(c, F_Sg_SetDispTkAnti, &[disp.into()]);
        if call::<i8>(c, F_MovieGetFrameOutFlag, &[]) != 0 {
            call::<()>(c, F_TOSetEnvMovieMessage, &[]);
        }
    });
}

/// Program entry after crt0: init, then run the main loop forever.
pub fn sg_main(c: &mut Ctx, argc: i32, argv: u32) {
    call::<()>(c, F___main, &[]);
    call::<()>(c, F_Sg_MemSetup, &[]);
    call::<()>(c, F_Sg_InitViewerArgs, &[argc.into(), argv.into()]);
    sg_main_init(c);
    loop {
        sg_main_loop(c);
    }
}

game! {
    F_Sg_GetDBuffDC => sg_get_dbuff_dc(u32) -> u32;
    F_Sg_GetScreenWidth => sg_get_screen_width() -> i32;
    F_Sg_GetScreenHeight => sg_get_screen_height() -> i32;
    F_Sg_GetDispMode => sg_get_disp_mode() -> i8;
    F_Sg_SetScreenWH => sg_set_screen_wh(i32, i32);
    F_Sg_SetDispMode => sg_set_disp_mode(i8);
    F_Sg_SetDispModeBef => sg_set_disp_mode_bef(i8);
    F_Sg_SetMovieGomiAvoid => sg_set_movie_gomi_avoid(i32);
    F_Sg_SetDBuffDc => sg_set_dbuff_dc(i32);
    F_Sg_EnableCalcMap => sg_enable_calc_map(i32) -> i8;
    F_Sg_EnableGetCalcMap => sg_enable_get_calc_map() -> i8;
    F_Sg_EnableCalcChr => sg_enable_calc_chr(i32) -> i8;
    F_Sg_EnableGetCalcChr => sg_enable_get_calc_chr() -> i8;
    F_Sg_EnableCalcCam => sg_enable_calc_cam(i32) -> i8;
    F_Sg_EnableGetCalcCam => sg_enable_get_calc_cam() -> i8;
    F_Sg_EnableDrawMap => sg_enable_draw_map(i32) -> i8;
    F_Sg_EnableGetDrawMap => sg_enable_get_draw_map() -> i8;
    F_Sg_EnableDrawChr => sg_enable_draw_chr(i32) -> i8;
    F_Sg_EnableGetDrawChr => sg_enable_get_draw_chr() -> i8;
    F_Sg_EnableDrawGui => sg_enable_draw_gui(i32) -> i8;
    F_Sg_EnableGetDrawGui => sg_enable_get_draw_gui() -> i8;
    F_Sg_EnableDrawMenu => sg_enable_draw_menu(i32) -> i8;
    F_Sg_EnableGetDrawMenu => sg_enable_get_draw_menu() -> i8;
    F_func_0011AA80 => func_0011aa80();
    F_Sg_GetMainScreenIndex => sg_get_main_screen_index() -> i8;
    F_Sg_SetMapAlphaFast => sg_set_map_alpha_fast(i32);
    F_Sg_GetMapAlphaFast => sg_get_map_alpha_fast() -> i8;
    F_Sg_SetResource9 => sg_set_resource9(i32);
    F_Sg_GetResource9 => sg_get_resource9() -> i8;
    F_Sg_SetEnableChDrawMain => sg_set_enable_ch_draw_main(i8);
    F_Sg_GetEnableChDrawMain => sg_get_enable_ch_draw_main() -> i8;
    F_Sg_ToggleResource9 => sg_toggle_resource9() -> i32;
    F_Sg_ToggleTkAnti => sg_toggle_tk_anti();
    F_Sg_EnableGetTkAnti => sg_enable_get_tk_anti() -> i8;
    F_Sg_EnableTkAnti => sg_enable_tk_anti(i32) -> i8;
    F_Sg_EffectRoutineEnable => sg_effect_routine_enable(i8);
    F_Sg_ToggleEffectMatrix => sg_toggle_effect_matrix();
    F_Sg_SetPause => sg_set_pause(i8);
    F_Sg_GetPause => sg_get_pause() -> i8;
    F_Sg_GetFukaTotal => sg_get_fuka_total() -> i32;
    F_Sg_GetVif1IntrTime => sg_get_vif1_intr_time() -> i32;
    F_Sg_GetFuka => sg_get_fuka(i32) -> i32;
    F_Sg_SetKeepFps => sg_set_keep_fps(i32) -> i32;
    F_Sg_GetKeepFps => sg_get_keep_fps() -> i8;
    F_Sg_GetFrameStepScale => sg_get_frame_step_scale() -> f32;
    F_Sg_GetFrameStepFixed => sg_get_frame_step_fixed() -> i32;
    F_Sg_SyncVCallback => sg_sync_v_callback();
    F_Sg_MainInit => sg_main_init();
    F_Sg_MenuSetReserve => sg_menu_set_reserve(i32);
    F_Sg_MenuGetResult => sg_menu_get_result() -> i32;
    F_Sg_MainCheckMenu => sg_main_check_menu() -> i32;
    F_Sg_MainCalcRate => sg_main_calc_rate();
    F_Sg_MainDebug => sg_main_debug(i32);
    F_Sg_MainLoop => sg_main_loop();
    F_Sg_Main => sg_main(i32, u32);
}
