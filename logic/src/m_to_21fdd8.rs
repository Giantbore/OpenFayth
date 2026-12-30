//! In-game menu (TO layer): pad input reading and repeat logic, menu draw loop, double buffer swap, ATEL control hookup, and the two signal queues.
use crate::prelude::*;

/// Global `s8` at this address (its name is the address).
const D_00692C3C: u32 = 0x0069_2C3C;

/// PadBlock (toPad) field offsets.
mod pad {
    pub const REPEAT_TIMER: u32 = 0x02;
    pub const HOLD: u32 = 0x12;
    pub const TRIGGER: u32 = 0x14;
    pub const REPEAT: u32 = 0x16;
    pub const HOLD2: u32 = 0x18;
    pub const TRIGGER2: u32 = 0x1a;
    pub const REPEAT2: u32 = 0x1c;
    pub const LEFT_X: u32 = 0x1e;
    pub const LEFT_Y: u32 = 0x1f;
    pub const B20: u32 = 0x20;
    pub const B21: u32 = 0x21;
    pub const STICK_HOLD: u32 = 0x22;
    pub const STICK_TRIGGER: u32 = 0x24;
    pub const STICK_REPEAT: u32 = 0x26;
}

/// ReqQueue field offsets (size 0x1c).
mod queue {
    pub const COUNT: u32 = 0x0;
    pub const H: u32 = 0x4;
    pub const W: u32 = 0xc;
}

pub fn to_menu_init(c: &mut Ctx) {
    c.set_int(g_TOMenuOpenFlag, 0);
    c.set_int(g_TkMenuTutoActive, 0);
    c.set_int(g_TOMenuOpenParam, 0);
    c.set_u16(g_TOMenuQueueA + queue::COUNT, 0);
    c.set_u16(g_TOMenuQueueB + queue::COUNT, 0);
    to_menu_clear_control_pad_buff(c);
}

pub fn to_menu_open(c: &mut Ctx, a: i32) -> i32 {
    // The original reserves a 0x90-byte frame (unused local `pad`): keep the same stack layout.
    with_stack(c, 0x90, |c, _pad| {
        let hyouka = call::<i32>(c, F_AtelGetHyoukaMenuEnable, &[]);
        if hyouka != 1 && a == 0 {
            return 1;
        }
        if call::<i32>(c, F_MsBattleGetStatus, &[]) as i8 != 0 {
            return 1;
        }
        let english = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        c.set_int(g_TOMenuOpenEnglish, english);
        c.set_int(g_TOMenuOpenFlag, 1);
        to_menu_clear_control_pad_buff(c);
        call::<()>(c, F_TOSetExeMessageWindowArea, &[2i32.into()]);
        c.set_int(g_TOMenuOpenParam, a);
        call::<()>(c, F_TOTransTextureMenu, &[]);
        call::<()>(c, F_TOSeqBuffFlashScene, &[1i32.into()]);
        call::<()>(c, F_TkMenuStart, &[a.into()]);
        to_menu_clear_control_pad_buff(c);
        call::<()>(c, F_TOSetExeMessageWindowArea, &[0i32.into()]);
        let saved = c.int(g_TOMenuOpenEnglish);
        let now = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        if saved != now {
            call::<()>(c, F_TOSwapInternationalMessageWindow, &[]);
        }
        c.set_int(g_TOMenuOpenFlag, 0);
        0
    })
}

pub fn func_0021fed8(c: &mut Ctx) {}

pub fn to_draw_menu(c: &mut Ctx) {
    call::<()>(c, F_TOSetAddPkt, &[]);
    call::<()>(c, F_TOOpenPktbuff, &[]);
    let mode = c.i16(g_TODrawMenuMode) as i32;
    let entry = c.word(g_TODrawMenuFuncTable.wrapping_add((mode as u32).wrapping_mul(4)));
    call::<()>(c, entry, &[]);
    call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
    call::<()>(c, F_TOClosePktbuff, &[]);
    call::<()>(c, F_TODrawKick, &[]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    call::<()>(c, F_TOInitAddPkt, &[]);
}

pub fn to_init_menu_graph(c: &mut Ctx) {
    let dc = call::<u32>(c, F_Sg_GetDBuffDC, &[g_TOMenuDrawBuffIdx.into()]);
    c.set_word(g_TOMenuDBuffDc, dc);
}

pub fn to_swap_menu_draw_buff(c: &mut Ctx) {
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let dc = c.word(g_TOMenuDBuffDc);
    let side = c.int(g_TOMenuDrawBuffIdx);
    call::<i32>(c, F_sceGsSwapDBuffDc, &[dc.into(), side.into()]);
    let next = side.wrapping_add(1);
    c.set_int(g_TOMenuDrawBuffIdx, next);
}

pub fn to_menu_get_pad_status(c: &mut Ctx) {
    let prev = c.u16(toPad + pad::STICK_HOLD);
    c.set_u16(toPad + pad::HOLD, 0);
    c.set_u16(toPad + pad::TRIGGER, 0);
    c.set_u16(toPad + pad::REPEAT, 0);
    c.set_u16(toPad + pad::STICK_HOLD, 0);
    c.set_u16(toPad + pad::STICK_TRIGGER, 0);
    c.set_u16(toPad + pad::STICK_REPEAT, 0);
    if call::<i32>(c, F_TkMenuGetDummyControlerFlag, &[]) == 1 {
        call::<()>(c, F_TkMenuFlushDummyControler, &[]);
    }
    if call::<i32>(c, F_TkMenuGetDummyControlerFlag, &[]) == 1 {
        let hold = call::<i32>(c, F_TkMenuGetDummyControler, &[]) as u16;
        c.set_u16(toPad + pad::HOLD, hold);
        let hold2 = call::<i32>(c, F_TkMenuGetDummyControler, &[]) as u16;
        c.set_u16(toPad + pad::HOLD2, hold2);
        let trigger = call::<i32>(c, F_TkMenuGetDummyControlerT, &[]) as u16;
        c.set_u16(toPad + pad::TRIGGER, trigger);
        let trigger2 = call::<i32>(c, F_TkMenuGetDummyControlerT, &[]) as u16;
        c.set_u16(toPad + pad::TRIGGER2, trigger2);
        let repeat = call::<i32>(c, F_TkMenuGetDummyControlerR, &[]) as u16;
        c.set_u16(toPad + pad::REPEAT, repeat);
        let repeat2 = call::<i32>(c, F_TkMenuGetDummyControlerR, &[]) as u16;
        c.set_u16(toPad + pad::REPEAT2, repeat2);
        let left_x = call::<i32>(c, F_TOMenuGetDummyAnalogControler, &[2i32.into()]) as u8;
        c.set_u8(toPad + pad::LEFT_X, left_x);
        let left_y = call::<i32>(c, F_TOMenuGetDummyAnalogControler, &[3i32.into()]) as u8;
        c.set_u8(toPad + pad::LEFT_Y, left_y);
    } else {
        let hold = call::<i32>(c, F_TkGetControlerHist, &[0i32.into(), 0i32.into(), 0i32.into()]) as u16;
        c.set_u16(toPad + pad::HOLD, hold);
        let trigger = call::<u16>(c, F_TkGetControlerTrigHist, &[0i32.into(), 0i32.into(), 0i32.into()]);
        c.set_u16(toPad + pad::TRIGGER, trigger);
        let repeat = call::<u16>(c, F_TkGetControlerReptHist, &[0i32.into(), 0i32.into(), 0i32.into()]);
        c.set_u16(toPad + pad::REPEAT, repeat);
        let hold2 = call::<i32>(c, F_TkGetControlerHist, &[0i32.into(), 0i32.into(), 0i32.into()]) as u16;
        c.set_u16(toPad + pad::HOLD2, hold2);
        let hold2_b = call::<i32>(c, F_TkGetControlerHist, &[0i32.into(), 0i32.into(), (-1i32).into()]) as u16;
        let v = c.u16(toPad + pad::HOLD2) | hold2_b;
        c.set_u16(toPad + pad::HOLD2, v);
        let trigger2 = call::<u16>(c, F_TkGetControlerTrigHist, &[0i32.into(), 0i32.into(), 0i32.into()]);
        c.set_u16(toPad + pad::TRIGGER2, trigger2);
        let trigger2_b = call::<u16>(c, F_TkGetControlerTrigHist, &[0i32.into(), 0i32.into(), (-1i32).into()]);
        let v = c.u16(toPad + pad::TRIGGER2) | trigger2_b;
        c.set_u16(toPad + pad::TRIGGER2, v);
        let repeat2 = call::<u16>(c, F_TkGetControlerReptHist, &[0i32.into(), 0i32.into(), 0i32.into()]);
        c.set_u16(toPad + pad::REPEAT2, repeat2);
        let repeat2_b = call::<u16>(c, F_TkGetControlerReptHist, &[0i32.into(), 0i32.into(), (-1i32).into()]);
        let v = c.u16(toPad + pad::REPEAT2) | repeat2_b;
        c.set_u16(toPad + pad::REPEAT2, v);
        let left_x = call::<u8>(c, F_TkGetControlerAnalogHist, &[0i32.into(), 0i32.into(), 2i32.into(), 0i32.into()]);
        c.set_u8(toPad + pad::LEFT_X, left_x);
        let left_y = call::<u8>(c, F_TkGetControlerAnalogHist, &[0i32.into(), 0i32.into(), 3i32.into(), 0i32.into()]);
        c.set_u8(toPad + pad::LEFT_Y, left_y);

        let mut stick_hold = c.u16(toPad + pad::HOLD) & 0xfff;
        if c.u8(toPad + pad::LEFT_Y) < 0x18 {
            stick_hold |= 0x1000;
        }
        if c.u8(toPad + pad::LEFT_Y) >= 0xe9 {
            stick_hold |= 0x4000;
        }
        if c.u8(toPad + pad::LEFT_X) < 0x18 {
            stick_hold |= 0x8000;
        }
        if c.u8(toPad + pad::LEFT_X) >= 0xe9 {
            stick_hold |= 0x2000;
        }
        c.set_u16(toPad + pad::STICK_HOLD, stick_hold);
        let stick_trigger = stick_hold & (prev ^ stick_hold);
        c.set_u16(toPad + pad::STICK_TRIGGER, stick_trigger);
        for i in 0u32..16 {
            let bit: u16 = 1 << i;
            if bit == 0x800 || bit == 0x100 {
                continue;
            }
            let timer = toPad + pad::REPEAT_TIMER + i;
            if stick_trigger & bit != 0 {
                if c.i8(timer) == 0 {
                    let v = c.u16(toPad + pad::STICK_REPEAT) | bit;
                    c.set_u16(toPad + pad::STICK_REPEAT, v);
                }
            } else {
                let t = c.i8(timer).wrapping_add(1);
                c.set_u8(timer, t as u8);
            }
            if stick_hold & bit == 0 {
                c.set_u8(timer, 0);
            }
            if c.i8(timer) == 14 {
                let v = c.u16(toPad + pad::STICK_REPEAT) | bit;
                c.set_u16(toPad + pad::STICK_REPEAT, v);
                c.set_u8(timer, 9);
            }
        }
    }
}

pub fn to_menu_clear_control_pad_buff(c: &mut Ctx) {
    call::<u32>(c, F_memset, &[toPad.into(), 0i32.into(), 0x40i32.into()]);
    c.set_u8(toPad + pad::LEFT_X, 0x80);
    c.set_u8(toPad + pad::LEFT_Y, 0x80);
    c.set_u8(toPad + pad::B20, 0x80);
    c.set_u8(toPad + pad::B21, 0x80);
}

pub fn to_menu_get_control_pad(c: &mut Ctx) -> u16 {
    if call::<i32>(c, F_TkMenuGetDummyControlerFlag, &[]) == 1 {
        return c.u16(g_TOMenuPadHold);
    }
    if (c.u16(toPad + pad::HOLD) & 0xf000) != 0 {
        return c.u16(toPad + pad::HOLD);
    }
    c.u16(toPad + pad::STICK_HOLD)
}

pub fn to_menu_get_control_pad_trg(c: &mut Ctx) -> u16 {
    if call::<i32>(c, F_TkMenuGetDummyControlerFlag, &[]) == 1 {
        return c.u16(g_TOMenuPadTrigger);
    }
    if (c.u16(toPad + pad::HOLD) & 0xf000) != 0 {
        return c.u16(toPad + pad::TRIGGER);
    }
    c.u16(toPad + pad::STICK_TRIGGER)
}

pub fn to_menu_get_control_pad_rep(c: &mut Ctx) -> u16 {
    if call::<i32>(c, F_TkMenuGetDummyControlerFlag, &[]) == 1 {
        return c.u16(g_TOMenuPadRepeat);
    }
    if (c.u16(toPad + pad::HOLD) & 0xf000) != 0 {
        return c.u16(toPad + pad::REPEAT);
    }
    c.u16(toPad + pad::STICK_REPEAT)
}

pub fn to_menu_get_simple_control_pad(c: &mut Ctx) -> u16 {
    c.u16(g_TOMenuPadHold)
}

pub fn to_menu_get_simple_control_pad_trg(c: &mut Ctx) -> u16 {
    c.u16(g_TOMenuPadTrigger)
}

pub fn to_menu_get_simple_control_pad_rep(c: &mut Ctx) -> u16 {
    c.u16(g_TOMenuPadRepeat)
}

pub fn to_menu_get_control_pad2(c: &mut Ctx) -> u16 {
    c.u16(g_TOMenuPadHold2)
}

pub fn to_menu_get_control_pad_trg2(c: &mut Ctx) -> u16 {
    c.u16(g_TOMenuPadTrigger2)
}

pub fn to_menu_get_control_pad_rep2(c: &mut Ctx) -> u16 {
    c.u16(g_TOMenuPadRepeat2)
}

pub fn to_menu_get_control_pad_analog_hist(c: &mut Ctx, a: i32, b: i32, idx: i32, d: i32) -> i32 {
    if call::<i32>(c, F_TkMenuGetDummyControlerFlag, &[]) == 1 {
        return call::<i32>(c, F_TOMenuGetDummyAnalogControler, &[idx.into()]) & 0xff;
    }
    call::<u8>(c, F_TkGetControlerAnalogHist, &[a.into(), b.into(), idx.into(), d.into()]) as i32
}

pub fn to_draw_menu_env_only(c: &mut Ctx) {
    call::<()>(c, F_TOMkpSetEnvScreenScissor, &[]);
}

pub fn to_get_main_menu_data_p(c: &mut Ctx) {
    if (c.u16(toPad + pad::TRIGGER) & 0x40) != 0 {
        c.set_int(g_TOMenuOpenParam, 0);
        call::<()>(c, F_SndPlayClick, &[4u32.into()]);
    }
    if (c.u16(toPad + pad::TRIGGER) & 1) != 0 {
        call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        c.set_u8(D_00692C3C, 1);
        call::<()>(c, F_TOInitMessageWindow, &[7i32.into()]);
        c.set_u16(g_TODrawMenuMode, 2);
    } else {
        if (to_menu_get_control_pad_rep(c) & 0x1000) != 0 {
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        }
        if (to_menu_get_control_pad_rep(c) & 0x4000) != 0 {
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        }
    }
}

pub fn to_draw_menu_back(c: &mut Ctx) {
    call::<()>(c, F_TOOpenPktbuff, &[]);
    call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
    call::<()>(c, F_TOClosePktbuff, &[]);
    call::<()>(c, F_TODrawKick, &[]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
}

pub fn to_draw_menu_mode6_nop(c: &mut Ctx) {}

pub fn to_draw_menu_mode2_nop(c: &mut Ctx) {}

pub fn to_draw_menu_reset_on_zero(c: &mut Ctx, a: i32) {
    if a == 0 {
        c.set_u8(D_00692C3C, 0);
        c.set_u16(g_TODrawMenuMode, 0);
    }
}

pub fn to_menu_atel_start(c: &mut Ctx) {
    call::<()>(
        c,
        F_AtelCommonSetUp,
        &[
            6i32.into(),
            0x01D3_4B00u32.into(),
            0x01D3_6B00u32.into(),
            0x01D3_EB00u32.into(),
            0i32.into(),
            0u32.into(),
        ],
    );
    c.set_u8(g_TOMenuAtelActiveFlag, 1);
}

pub fn to_menu_atel_free(c: &mut Ctx) {
    if c.u8(g_TOMenuAtelActiveFlag) != 0 {
        call::<()>(c, F_AtelCtrlRemove, &[6i32.into()]);
        c.set_u8(g_TOMenuAtelActiveFlag, 0);
    }
}

pub fn to_menu_atel_req(c: &mut Ctx, a: i32, b: i32, third: i32) {
    let h = call::<u32>(c, F_AtelChangeCurrentCtrl, &[6i32.into()]);
    call::<i32>(
        c,
        F_AtelRegistSignalWithoutSameTag,
        &[0xffffi32.into(), b.into(), 0i32.into(), a.into(), third.into()],
    );
    call::<u32>(c, F_AtelSetCurrentCtrl, &[h.into()]);
}

pub fn to_menu_get_open_param(c: &mut Ctx) -> i32 {
    c.int(g_TOMenuOpenParam)
}

pub fn to_menu_toggle_open_param_high(c: &mut Ctx, v: i32) {
    let cur = c.int(g_TOMenuOpenParam);
    c.set_int(g_TOMenuOpenParam, (v ^ cur) & (0xffff_0000u32 as i32));
}

pub fn to_menu_queue_push_a(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let q = g_TOMenuQueueA;
    let n = c.i16(q + queue::COUNT) as i32;
    if n >= 4 {
        return 0;
    }
    c.set_u16(q + queue::H + (n as u32).wrapping_mul(2), b as u16);
    c.set_int(q + queue::W + (n as u32).wrapping_mul(4), a);
    c.set_u16(q + queue::COUNT, (n + 1) as u16);
    1
}

pub fn to_menu_queue_push_b(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let q = g_TOMenuQueueB;
    let n = c.i16(q + queue::COUNT) as i32;
    if n >= 4 {
        return 0;
    }
    c.set_u16(q + queue::H + (n as u32).wrapping_mul(2), b as u16);
    c.set_int(q + queue::W + (n as u32).wrapping_mul(4), a);
    c.set_u16(q + queue::COUNT, (n + 1) as u16);
    1
}

game! {
    F_TOMenuInit => to_menu_init();
    F_TOMenuOpen => to_menu_open(i32) -> i32;
    F_func_0021FED8 => func_0021fed8();
    F_TODrawMenu => to_draw_menu();
    F_TOInitMenuGraph => to_init_menu_graph();
    F_TOSwapMenuDrawBuff => to_swap_menu_draw_buff();
    F_TOMenuGetPadStatus => to_menu_get_pad_status();
    F_TOMenuClearControlPadBuff => to_menu_clear_control_pad_buff();
    F_TOMenuGetControlPad => to_menu_get_control_pad() -> u16;
    F_TOMenuGetControlPadTrg => to_menu_get_control_pad_trg() -> u16;
    F_TOMenuGetControlPadRep => to_menu_get_control_pad_rep() -> u16;
    F_TOMenuGetSimpleControlPad => to_menu_get_simple_control_pad() -> u16;
    F_TOMenuGetSimpleControlPadTrg => to_menu_get_simple_control_pad_trg() -> u16;
    F_TOMenuGetSimpleControlPadRep => to_menu_get_simple_control_pad_rep() -> u16;
    F_TOMenuGetControlPad2 => to_menu_get_control_pad2() -> u16;
    F_TOMenuGetControlPadTrg2 => to_menu_get_control_pad_trg2() -> u16;
    F_TOMenuGetControlPadRep2 => to_menu_get_control_pad_rep2() -> u16;
    F_TOMenuGetControlPadAnalogHist => to_menu_get_control_pad_analog_hist(i32, i32, i32, i32) -> i32;
    F_TODrawMenuEnvOnly => to_draw_menu_env_only();
    F_TOGetMainMenuDataP => to_get_main_menu_data_p();
    F_TODrawMenuBack => to_draw_menu_back();
    F_TODrawMenuMode6Nop => to_draw_menu_mode6_nop();
    F_TODrawMenuMode2Nop => to_draw_menu_mode2_nop();
    F_TODrawMenuResetOnZero => to_draw_menu_reset_on_zero(i32);
    F_TOMenuAtelStart => to_menu_atel_start();
    F_TOMenuAtelFree => to_menu_atel_free();
    F_TOMenuAtelReq => to_menu_atel_req(i32, i32, i32);
    F_TOMenuGetOpenParam => to_menu_get_open_param() -> i32;
    F_TOMenuToggleOpenParamHigh => to_menu_toggle_open_param_high(i32);
    F_TOMenuQueuePushA => to_menu_queue_push_a(i32, i32) -> i32;
    F_TOMenuQueuePushB => to_menu_queue_push_b(i32, i32) -> i32;
}
