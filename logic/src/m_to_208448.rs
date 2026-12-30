//! Menu/window slide animation callbacks (MenuSlot) and message-to-SJIS conversion.
use crate::prelude::*;

mod menu_slot {
    pub const ACTIVE: u32 = 0x0;
    pub const STYLE: u32 = 0x4;
    pub const PROGRESS: u32 = 0x6;
    pub const STATE: u32 = 0x8;
    pub const TIMER: u32 = 0xc;
    pub const DURATION: u32 = 0xe;
    pub const WIDTH: u32 = 0x10;
    pub const START: u32 = 0x16;
    pub const TARGET: u32 = 0x1e;
    pub const STEP_X: u32 = 0x26;
    pub const STEP_Y: u32 = 0x28;
    pub const CUR: u32 = 0x2e;
    pub const COLOR: u32 = 0x36;
    pub const INIT: u32 = 0x40;
    pub const OPENING: u32 = 0x44;
    pub const ON_OPEN: u32 = 0x48;
    pub const CLOSING: u32 = 0x4c;
    pub const ON_CLOSE: u32 = 0x50;
    pub const UPDATE: u32 = 0x54;
    pub const DRAW: u32 = 0x58;
}

mod window_callbacks {
    pub const INIT: u32 = 0x0;
    pub const OPENING: u32 = 0x4;
    pub const ON_OPEN: u32 = 0x8;
    pub const CLOSING: u32 = 0xc;
    pub const ON_CLOSE: u32 = 0x10;
    pub const DRAW: u32 = 0x14;
    pub const SIZE: u32 = 0x18;
}

pub fn to_get_change_macro_table_ptr(c: &mut Ctx) -> u32 {
    c.word(g_TOChangeMacroTablePtr)
}

pub fn to_mes_to_sjis(c: &mut Ctx, src: u32, dst: u32) {
    let mut src = src;
    let mut dst = dst;
    if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
        while c.u8(src) != 0 {
            let first = c.u8(src) as i32;
            let index = if first >= 0x30 {
                first.wrapping_sub(0x30).wrapping_mul(2)
            } else {
                let second = c.u8(src.wrapping_add(1)) as i32;
                first.wrapping_sub(0x2B).wrapping_mul(0x1A0).wrapping_add(second.wrapping_sub(0x30).wrapping_mul(2))
            };
            let b0 = c.u8(g_TOSjisConvTable.wrapping_add(index as u32));
            c.set_u8(dst, b0);
            dst = dst.wrapping_add(1);
            let b1 = c.u8(g_TOSjisConvTable.wrapping_add(index.wrapping_add(1) as u32));
            c.set_u8(dst, b1);
            dst = dst.wrapping_add(1);
            src = call::<u32>(c, F_TOSkipCode, &[src.into()]);
        }
    } else {
        while c.u8(src) != 0 {
            let first = c.u8(src) as i32;
            let index = first.wrapping_sub(0x30).wrapping_mul(2);
            let b0 = c.u8(g_TOSjisConvTable.wrapping_add(index as u32));
            c.set_u8(dst, b0);
            dst = dst.wrapping_add(1);
            let b1 = c.u8(g_TOSjisConvTable.wrapping_add(index.wrapping_add(1) as u32));
            c.set_u8(dst, b1);
            dst = dst.wrapping_add(1);
            src = call::<u32>(c, F_TOSkipCode, &[src.into()]);
        }
    }
    c.set_u8(dst, 0);
}

pub fn to_init_window_call_back(c: &mut Ctx, s: u32) {
    let style = c.i16(s + menu_slot::STYLE) as i32;
    let callbacks = g_TOWindowCallbacks.wrapping_add((style as u32).wrapping_mul(window_callbacks::SIZE));
    let v = c.word(callbacks + window_callbacks::INIT);
    c.set_word(s + menu_slot::INIT, v);
    let v = c.word(callbacks + window_callbacks::OPENING);
    c.set_word(s + menu_slot::OPENING, v);
    let v = c.word(callbacks + window_callbacks::ON_OPEN);
    c.set_word(s + menu_slot::ON_OPEN, v);
    let v = c.word(callbacks + window_callbacks::CLOSING);
    c.set_word(s + menu_slot::CLOSING, v);
    let v = c.word(callbacks + window_callbacks::ON_CLOSE);
    c.set_word(s + menu_slot::ON_CLOSE, v);
    let v = c.word(callbacks + window_callbacks::DRAW);
    c.set_word(s + menu_slot::DRAW, v);
}

pub fn to_win_no_update(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_grow_right_init(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::PROGRESS, 0);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::CUR + 2, v as u16);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR + 4, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::CUR + 6, v as u16);
    0
}

pub fn to_win_grow_right_open(c: &mut Ctx, w: u32) -> i32 {
    let mut progress = (c.i16(w + menu_slot::PROGRESS) as i32).wrapping_add(0x2AA) as i16 as i32;
    c.set_u16(w + menu_slot::PROGRESS, progress as u16);
    if progress >= 0x1000 {
        progress = 0x1000;
        c.set_u16(w + menu_slot::PROGRESS, progress as u16);
    }
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let width = c.i16(w + menu_slot::WIDTH) as i32;
    let cur2 = target0.wrapping_add(progress.wrapping_mul(width).wrapping_div(4096)) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 4, cur2 as u16);
    let target2 = c.i16(w + menu_slot::TARGET + 4) as i32;
    if cur2 >= target2 {
        c.set_u16(w + menu_slot::STATE, 2);
        c.set_word(w + menu_slot::UPDATE, F_TOWinGrowRightIdle);
        return 1;
    }
    0
}

pub fn to_win_grow_right_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_grow_right_close(c: &mut Ctx, w: u32) -> i32 {
    let mut progress = (c.i16(w + menu_slot::PROGRESS) as i32).wrapping_sub(0x2AA) as i16 as i32;
    c.set_u16(w + menu_slot::PROGRESS, progress as u16);
    if progress <= 0 {
        progress = 0;
        c.set_u16(w + menu_slot::PROGRESS, progress as u16);
    }
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let width = c.i16(w + menu_slot::WIDTH) as i32;
    let cur2 = target0.wrapping_add(progress.wrapping_mul(width).wrapping_div(4096)) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 4, cur2 as u16);
    if cur2 <= target0 {
        c.set_u16(w + menu_slot::STATE, 4);
        c.set_word(w + menu_slot::UPDATE, F_TOWinGrowRightEnd);
        return 1;
    }
    0
}

pub fn to_win_grow_right_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_u16(s + menu_slot::STATE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn to_win_grow_right_draw(c: &mut Ctx, w: u32) -> i32 {
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    let cur0 = c.i16(w + menu_slot::CUR) as i32;
    let cur1 = c.i16(w + menu_slot::CUR + 2) as i32;
    let cur2 = c.i16(w + menu_slot::CUR + 4) as i32;
    let cur3 = c.i16(w + menu_slot::CUR + 6) as i32;
    call::<()>(c, F_TOMkpWindowPlain, &[cur0.into(), cur1.into(), cur2.wrapping_sub(cur0).into(), cur3.wrapping_sub(cur1).into()]);
    let cur0 = c.i16(w + menu_slot::CUR) as i32;
    let cur1 = c.i16(w + menu_slot::CUR + 2) as i32;
    let cur2 = c.i16(w + menu_slot::CUR + 4) as i32;
    let cur3 = c.i16(w + menu_slot::CUR + 6) as i32;
    call::<()>(c, F_TODrawScissorXY2, &[cur0.wrapping_add(12).into(), cur1.wrapping_add(4).into(), cur2.wrapping_sub(12).into(), cur3.wrapping_sub(4).into()]);
    0
}

pub fn to_win_instant_init(c: &mut Ctx, w: u32) -> i32 {
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::CUR + 2, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::CUR + 4, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::CUR + 6, v as u16);
    c.set_u16(w + menu_slot::TIMER, 0);
    c.set_u16(w + menu_slot::DURATION, 0);
    0
}

pub fn to_win_instant_open(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::STATE, 2);
    let v = c.word(w + menu_slot::ON_OPEN);
    c.set_word(w + menu_slot::UPDATE, v);
    1
}

pub fn to_win_instant_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_instant_close(c: &mut Ctx, w: u32) -> i32 {
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        c.set_u16(w + menu_slot::STATE, 4);
        let v = c.word(w + menu_slot::ON_CLOSE);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_instant_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn to_win_instant_draw(c: &mut Ctx, w: u32) -> i32 {
    let x0 = c.i16(w + menu_slot::CUR) as i32;
    let y0 = c.i16(w + menu_slot::CUR + 2) as i32;
    let x1 = c.i16(w + menu_slot::CUR + 4) as i32;
    let y1 = c.i16(w + menu_slot::CUR + 6) as i32;
    call::<()>(c, F_TOMakePktScissor, &[x0.into(), y0.into(), x1.into(), y1.into()]);
    0
}

pub fn to_win_slide_from_top_init(c: &mut Ctx, w: u32) -> i32 {
    let target1 = c.i16(w + menu_slot::TARGET + 2) as i32;
    let target3 = (c.i16(w + menu_slot::TARGET + 6) as i32).wrapping_add(target1) as i16 as i32;
    c.set_u16(w + menu_slot::TARGET + 6, target3 as u16);
    c.set_u16(w + menu_slot::START + 6, 0);
    c.set_u16(w + menu_slot::START + 2, 0);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::START, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::START + 4, v as u16);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR, v as u16);
    c.set_u16(w + menu_slot::CUR + 2, 0);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::CUR + 4, v as u16);
    c.set_u16(w + menu_slot::CUR + 6, 0);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target3 = c.i16(w + menu_slot::TARGET + 6) as i32;
    let target1 = c.i16(w + menu_slot::TARGET + 2) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_y = target3.wrapping_sub(target1).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_Y, step_y as u16);
    0
}

pub fn to_win_slide_from_top_full_init(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::TARGET + 2, 0);
    c.set_u16(w + menu_slot::TARGET + 6, 0x19F);
    c.set_u16(w + menu_slot::START + 6, 0);
    c.set_u16(w + menu_slot::START + 2, 0);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::START, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::START + 4, v as u16);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR, v as u16);
    c.set_u16(w + menu_slot::CUR + 2, 0);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::CUR + 4, v as u16);
    c.set_u16(w + menu_slot::CUR + 6, 0);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target3 = c.i16(w + menu_slot::TARGET + 6) as i32;
    let target1 = c.i16(w + menu_slot::TARGET + 2) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_y = target3.wrapping_sub(target1).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_Y, step_y as u16);
    0
}

pub fn to_win_slide_from_top_open(c: &mut Ctx, w: u32) -> i32 {
    let step_y = c.i16(w + menu_slot::STEP_Y) as i32;
    let cur3 = (c.i16(w + menu_slot::CUR + 6) as i32).wrapping_add(step_y) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 6, cur3 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        let duration = c.i16(w + menu_slot::DURATION);
        c.set_u16(w + menu_slot::TIMER, duration as u16);
        c.set_u16(w + menu_slot::STATE, 2);
        let v = c.word(w + menu_slot::ON_OPEN);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_top_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_slide_from_top_close(c: &mut Ctx, w: u32) -> i32 {
    let step_y = c.i16(w + menu_slot::STEP_Y) as i32;
    let cur3 = (c.i16(w + menu_slot::CUR + 6) as i32).wrapping_sub(step_y) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 6, cur3 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        c.set_u16(w + menu_slot::STATE, 4);
        let v = c.word(w + menu_slot::ON_CLOSE);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_top_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn to_win_slide_from_top_draw(c: &mut Ctx, w: u32) -> i32 {
    let x0 = c.i16(w + menu_slot::CUR) as i32;
    let y0 = c.i16(w + menu_slot::CUR + 2) as i32;
    let x1 = c.i16(w + menu_slot::CUR + 4) as i32;
    let y1 = c.i16(w + menu_slot::CUR + 6) as i32;
    let _col = c.word(w + menu_slot::COLOR);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TOMkpWindowPlain, &[x0.into(), y0.into(), x1.wrapping_sub(x0).into(), y1.wrapping_sub(y0).into()]);
    call::<()>(c, F_TODrawScissorXY2, &[x0.wrapping_add(12).into(), y0.wrapping_add(4).into(), x1.wrapping_sub(12).into(), y1.wrapping_sub(4).into()]);
    0
}

pub fn to_win_slide_from_bottom_init(c: &mut Ctx, w: u32) -> i32 {
    let target3 = c.i16(w + menu_slot::TARGET + 6) as i32;
    let target1 = (c.i16(w + menu_slot::TARGET + 2) as i32).wrapping_add(target3.wrapping_sub(0x19F)) as i16 as i32;
    c.set_u16(w + menu_slot::TARGET + 2, target1 as u16);
    c.set_u16(w + menu_slot::START + 6, 0x19F);
    c.set_u16(w + menu_slot::START + 2, 0x19F);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::START, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::START + 4, v as u16);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR, v as u16);
    c.set_u16(w + menu_slot::CUR + 2, 0x19F);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::CUR + 4, v as u16);
    c.set_u16(w + menu_slot::CUR + 6, 0x19F);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target3 = c.i16(w + menu_slot::TARGET + 6) as i32;
    let target1 = c.i16(w + menu_slot::TARGET + 2) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_y = target3.wrapping_sub(target1).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_Y, step_y as u16);
    0
}

pub fn to_win_slide_from_bottom_full_init(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::TARGET + 6, 0x19F);
    c.set_u16(w + menu_slot::TARGET + 2, 0);
    c.set_u16(w + menu_slot::START + 6, 0x19F);
    c.set_u16(w + menu_slot::START + 2, 0x19F);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::START, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::START + 4, v as u16);
    let v = c.i16(w + menu_slot::TARGET);
    c.set_u16(w + menu_slot::CUR, v as u16);
    c.set_u16(w + menu_slot::CUR + 2, 0x19F);
    let v = c.i16(w + menu_slot::TARGET + 4);
    c.set_u16(w + menu_slot::CUR + 4, v as u16);
    c.set_u16(w + menu_slot::CUR + 6, 0x19F);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target3 = c.i16(w + menu_slot::TARGET + 6) as i32;
    let target1 = c.i16(w + menu_slot::TARGET + 2) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_y = target3.wrapping_sub(target1).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_Y, step_y as u16);
    0
}

pub fn to_win_slide_from_bottom_open(c: &mut Ctx, w: u32) -> i32 {
    let step_y = c.i16(w + menu_slot::STEP_Y) as i32;
    let cur1 = (c.i16(w + menu_slot::CUR + 2) as i32).wrapping_sub(step_y) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 2, cur1 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        let duration = c.i16(w + menu_slot::DURATION);
        c.set_u16(w + menu_slot::TIMER, duration as u16);
        c.set_u16(w + menu_slot::STATE, 2);
        let v = c.word(w + menu_slot::ON_OPEN);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_bottom_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_slide_from_bottom_close(c: &mut Ctx, w: u32) -> i32 {
    let step_y = c.i16(w + menu_slot::STEP_Y) as i32;
    let cur1 = (c.i16(w + menu_slot::CUR + 2) as i32).wrapping_add(step_y) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 2, cur1 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        c.set_u16(w + menu_slot::STATE, 4);
        let v = c.word(w + menu_slot::ON_CLOSE);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_bottom_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn to_win_slide_from_bottom_draw(c: &mut Ctx, w: u32) -> i32 {
    let x0 = c.i16(w + menu_slot::CUR) as i32;
    let y0 = c.i16(w + menu_slot::CUR + 2) as i32;
    let x1 = c.i16(w + menu_slot::CUR + 4) as i32;
    let y1 = c.i16(w + menu_slot::CUR + 6) as i32;
    let _col = c.word(w + menu_slot::COLOR);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TOMkpWindowPlain, &[x0.into(), y0.into(), x1.wrapping_sub(x0).into(), y1.wrapping_sub(y0).into()]);
    call::<()>(c, F_TODrawScissorXY2, &[x0.wrapping_add(12).into(), y0.wrapping_add(4).into(), x1.wrapping_sub(12).into(), y1.wrapping_sub(4).into()]);
    0
}

pub fn to_win_slide_from_left_init(c: &mut Ctx, w: u32) -> i32 {
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let target2 = (c.i16(w + menu_slot::TARGET + 4) as i32).wrapping_add(target0) as i16 as i32;
    c.set_u16(w + menu_slot::TARGET + 4, target2 as u16);
    c.set_u16(w + menu_slot::START + 4, 0);
    c.set_u16(w + menu_slot::START, 0);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::START + 2, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::START + 6, v as u16);
    c.set_u16(w + menu_slot::CUR, 0);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::CUR + 2, v as u16);
    c.set_u16(w + menu_slot::CUR + 4, 0);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::CUR + 6, v as u16);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target2 = c.i16(w + menu_slot::TARGET + 4) as i32;
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_x = target2.wrapping_sub(target0).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_X, step_x as u16);
    0
}

pub fn to_win_slide_from_left_full_init(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::TARGET, 0);
    c.set_u16(w + menu_slot::TARGET + 4, 0x1FF);
    c.set_u16(w + menu_slot::START + 4, 0);
    c.set_u16(w + menu_slot::START, 0);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::START + 2, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::START + 6, v as u16);
    c.set_u16(w + menu_slot::CUR, 0);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::CUR + 2, v as u16);
    c.set_u16(w + menu_slot::CUR + 4, 0);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::CUR + 6, v as u16);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target2 = c.i16(w + menu_slot::TARGET + 4) as i32;
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_x = target2.wrapping_sub(target0).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_X, step_x as u16);
    0
}

pub fn to_win_slide_from_left_open(c: &mut Ctx, w: u32) -> i32 {
    let step_x = c.i16(w + menu_slot::STEP_X) as i32;
    let cur2 = (c.i16(w + menu_slot::CUR + 4) as i32).wrapping_add(step_x) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 4, cur2 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        let duration = c.i16(w + menu_slot::DURATION);
        c.set_u16(w + menu_slot::TIMER, duration as u16);
        c.set_u16(w + menu_slot::STATE, 2);
        let v = c.word(w + menu_slot::ON_OPEN);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_left_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_slide_from_left_close(c: &mut Ctx, w: u32) -> i32 {
    let step_x = c.i16(w + menu_slot::STEP_X) as i32;
    let cur2 = (c.i16(w + menu_slot::CUR + 4) as i32).wrapping_sub(step_x) as i16 as i32;
    c.set_u16(w + menu_slot::CUR + 4, cur2 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        c.set_u16(w + menu_slot::STATE, 4);
        let v = c.word(w + menu_slot::ON_CLOSE);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_left_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn to_win_slide_from_left_draw(c: &mut Ctx, w: u32) -> i32 {
    let x0 = c.i16(w + menu_slot::CUR) as i32;
    let y0 = c.i16(w + menu_slot::CUR + 2) as i32;
    let x1 = c.i16(w + menu_slot::CUR + 4) as i32;
    let y1 = c.i16(w + menu_slot::CUR + 6) as i32;
    let _col = c.word(w + menu_slot::COLOR);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TOMkpWindowPlain, &[x0.into(), y0.into(), x1.wrapping_sub(x0).into(), y1.wrapping_sub(y0).into()]);
    call::<()>(c, F_TODrawScissorXY2, &[x0.wrapping_add(12).into(), y0.wrapping_add(4).into(), x1.wrapping_sub(12).into(), y1.wrapping_sub(4).into()]);
    0
}

pub fn to_win_slide_from_right_init(c: &mut Ctx, w: u32) -> i32 {
    let target2 = c.i16(w + menu_slot::TARGET + 4) as i32;
    let target0 = (c.i16(w + menu_slot::TARGET) as i32).wrapping_add(target2.wrapping_sub(0x1FF)) as i16 as i32;
    c.set_u16(w + menu_slot::TARGET, target0 as u16);
    c.set_u16(w + menu_slot::START + 4, 0x1FF);
    c.set_u16(w + menu_slot::START, 0x1FF);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::START + 2, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::START + 6, v as u16);
    c.set_u16(w + menu_slot::CUR, 0x1FF);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::CUR + 2, v as u16);
    c.set_u16(w + menu_slot::CUR + 4, 0x1FF);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::CUR + 6, v as u16);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target2 = c.i16(w + menu_slot::TARGET + 4) as i32;
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_x = target2.wrapping_sub(target0).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_X, step_x as u16);
    0
}

pub fn to_win_slide_from_right_full_init(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::TARGET + 4, 0x1FF);
    c.set_u16(w + menu_slot::TARGET, 0);
    c.set_u16(w + menu_slot::START + 4, 0x1FF);
    c.set_u16(w + menu_slot::START, 0x1FF);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::START + 2, v as u16);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::START + 6, v as u16);
    c.set_u16(w + menu_slot::CUR, 0x1FF);
    let v = c.i16(w + menu_slot::TARGET + 2);
    c.set_u16(w + menu_slot::CUR + 2, v as u16);
    c.set_u16(w + menu_slot::CUR + 4, 0x1FF);
    let v = c.i16(w + menu_slot::TARGET + 6);
    c.set_u16(w + menu_slot::CUR + 6, v as u16);
    c.set_u16(w + menu_slot::TIMER, 6);
    c.set_u16(w + menu_slot::DURATION, 6);
    let target2 = c.i16(w + menu_slot::TARGET + 4) as i32;
    let target0 = c.i16(w + menu_slot::TARGET) as i32;
    let duration = c.i16(w + menu_slot::DURATION) as i32;
    let step_x = target2.wrapping_sub(target0).wrapping_div(duration);
    c.set_u16(w + menu_slot::STEP_X, step_x as u16);
    0
}

pub fn to_win_slide_from_right_open(c: &mut Ctx, w: u32) -> i32 {
    let step_x = c.i16(w + menu_slot::STEP_X) as i32;
    let cur0 = (c.i16(w + menu_slot::CUR) as i32).wrapping_sub(step_x) as i16 as i32;
    c.set_u16(w + menu_slot::CUR, cur0 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        let duration = c.i16(w + menu_slot::DURATION);
        c.set_u16(w + menu_slot::TIMER, duration as u16);
        c.set_u16(w + menu_slot::STATE, 2);
        let v = c.word(w + menu_slot::ON_OPEN);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_right_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_slide_from_right_close(c: &mut Ctx, w: u32) -> i32 {
    let step_x = c.i16(w + menu_slot::STEP_X) as i32;
    let cur0 = (c.i16(w + menu_slot::CUR) as i32).wrapping_add(step_x) as i16 as i32;
    c.set_u16(w + menu_slot::CUR, cur0 as u16);
    let timer = (c.i16(w + menu_slot::TIMER) as i32).wrapping_sub(1) as i16 as i32;
    c.set_u16(w + menu_slot::TIMER, timer as u16);
    if timer <= 0 {
        c.set_u16(w + menu_slot::STATE, 4);
        let v = c.word(w + menu_slot::ON_CLOSE);
        c.set_word(w + menu_slot::UPDATE, v);
        return 1;
    }
    0
}

pub fn to_win_slide_from_right_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn to_win_slide_from_right_draw(c: &mut Ctx, w: u32) -> i32 {
    let x0 = c.i16(w + menu_slot::CUR) as i32;
    let y0 = c.i16(w + menu_slot::CUR + 2) as i32;
    let x1 = c.i16(w + menu_slot::CUR + 4) as i32;
    let y1 = c.i16(w + menu_slot::CUR + 6) as i32;
    let _col = c.word(w + menu_slot::COLOR);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TOMkpWindowPlain, &[x0.into(), y0.into(), x1.wrapping_sub(x0).into(), y1.wrapping_sub(y0).into()]);
    call::<()>(c, F_TODrawScissorXY2, &[x0.wrapping_add(12).into(), y0.wrapping_add(4).into(), x1.wrapping_sub(12).into(), y1.wrapping_sub(4).into()]);
    0
}

pub fn to_win_strip_init(c: &mut Ctx, w: u32) -> i32 {
    c.set_u16(w + menu_slot::CUR + 2, 8);
    c.set_u16(w + menu_slot::CUR + 4, 0x1FF);
    c.set_u16(w + menu_slot::CUR + 6, 0x1C);
    c.set_u16(w + menu_slot::CUR, 0);
    c.set_u8(w + menu_slot::COLOR, 0x80);
    c.set_u8(w + menu_slot::COLOR + 1, 0x80);
    c.set_u8(w + menu_slot::COLOR + 2, 0x80);
    c.set_u8(w + menu_slot::COLOR + 3, 0x80);
    0
}

pub fn to_win_strip_open(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::STATE, 2);
    c.set_word(s + menu_slot::UPDATE, F_TOWinGrowRightIdle);
    1
}

pub fn to_win_strip_idle(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_win_strip_close(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::STATE, 4);
    c.set_word(s + menu_slot::UPDATE, F_TOWinGrowRightEnd);
    1
}

pub fn to_win_strip_end(c: &mut Ctx, s: u32) -> i32 {
    c.set_u16(s + menu_slot::ACTIVE, 0);
    c.set_u16(s + menu_slot::STATE, 0);
    c.set_word(s + menu_slot::UPDATE, F_TOWinNoUpdate);
    1
}

pub fn _to_draw_window_help(c: &mut Ctx, w: u32) -> i32 {
    let _x0 = c.i16(w + menu_slot::CUR) as i32;
    let _y0 = c.i16(w + menu_slot::CUR + 2) as i32;
    let _x1 = c.i16(w + menu_slot::CUR + 4) as i32;
    let _y1 = c.i16(w + menu_slot::CUR + 6) as i32;
    let _col = c.word(w + menu_slot::COLOR);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    let win_x = c.i16(g_TOHelpWinX) as i32;
    let win_y = c.i16(g_TOHelpWinY) as i32;
    let win_w = c.i16(g_TOHelpWinW) as i32;
    let color0 = c.int(g_TOHelpWinColor0) as u32;
    let color1 = c.int(g_TOHelpWinColor1) as u32;
    call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[0x10Di32.into(), 0x10Ei32.into(), win_x.into(), win_y.into(), win_w.into(), color0.into(), color1.into()]);
    let plate_x = c.i16(g_TOHelpPlateX) as i32;
    let plate_y = c.i16(g_TOHelpPlateY) as i32;
    let plate_w = c.i16(g_TOHelpPlateW) as i32;
    call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[0xCEi32.into(), 0xCFi32.into(), plate_x.into(), plate_y.into(), plate_w.into(), 0x40000000u32.into(), 0x40000000u32.into()]);
    let win_x = c.i16(g_TOHelpWinX) as i32;
    let win_y = c.i16(g_TOHelpWinY) as i32;
    call::<()>(c, F_TOMkpShapeXY, &[0x106i32.into(), win_x.wrapping_add(0x50).into(), win_y.into()]);
    call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 8i32.into(), 0x1FFi32.into(), 0x1Ci32.into()]);
    0
}

pub fn to_win_get_build_date_string(_c: &mut Ctx) -> u32 {
    g_TOWinBuildDateString
}

game! {
    F_TOGetChangeMacroTablePtr => to_get_change_macro_table_ptr() -> u32;
    F_TOMesToSjis => to_mes_to_sjis(u32, u32);
    F_TOInitWindowCallBack => to_init_window_call_back(u32);
    F_TOWinNoUpdate => to_win_no_update(u32) -> i32;
    F_TOWinGrowRightInit => to_win_grow_right_init(u32) -> i32;
    F_TOWinGrowRightOpen => to_win_grow_right_open(u32) -> i32;
    F_TOWinGrowRightIdle => to_win_grow_right_idle(u32) -> i32;
    F_TOWinGrowRightClose => to_win_grow_right_close(u32) -> i32;
    F_TOWinGrowRightEnd => to_win_grow_right_end(u32) -> i32;
    F_TOWinGrowRightDraw => to_win_grow_right_draw(u32) -> i32;
    F_TOWinInstantInit => to_win_instant_init(u32) -> i32;
    F_TOWinInstantOpen => to_win_instant_open(u32) -> i32;
    F_TOWinInstantIdle => to_win_instant_idle(u32) -> i32;
    F_TOWinInstantClose => to_win_instant_close(u32) -> i32;
    F_TOWinInstantEnd => to_win_instant_end(u32) -> i32;
    F_TOWinInstantDraw => to_win_instant_draw(u32) -> i32;
    F_TOWinSlideFromTopInit => to_win_slide_from_top_init(u32) -> i32;
    F_TOWinSlideFromTopFullInit => to_win_slide_from_top_full_init(u32) -> i32;
    F_TOWinSlideFromTopOpen => to_win_slide_from_top_open(u32) -> i32;
    F_TOWinSlideFromTopIdle => to_win_slide_from_top_idle(u32) -> i32;
    F_TOWinSlideFromTopClose => to_win_slide_from_top_close(u32) -> i32;
    F_TOWinSlideFromTopEnd => to_win_slide_from_top_end(u32) -> i32;
    F_TOWinSlideFromTopDraw => to_win_slide_from_top_draw(u32) -> i32;
    F_TOWinSlideFromBottomInit => to_win_slide_from_bottom_init(u32) -> i32;
    F_TOWinSlideFromBottomFullInit => to_win_slide_from_bottom_full_init(u32) -> i32;
    F_TOWinSlideFromBottomOpen => to_win_slide_from_bottom_open(u32) -> i32;
    F_TOWinSlideFromBottomIdle => to_win_slide_from_bottom_idle(u32) -> i32;
    F_TOWinSlideFromBottomClose => to_win_slide_from_bottom_close(u32) -> i32;
    F_TOWinSlideFromBottomEnd => to_win_slide_from_bottom_end(u32) -> i32;
    F_TOWinSlideFromBottomDraw => to_win_slide_from_bottom_draw(u32) -> i32;
    F_TOWinSlideFromLeftInit => to_win_slide_from_left_init(u32) -> i32;
    F_TOWinSlideFromLeftFullInit => to_win_slide_from_left_full_init(u32) -> i32;
    F_TOWinSlideFromLeftOpen => to_win_slide_from_left_open(u32) -> i32;
    F_TOWinSlideFromLeftIdle => to_win_slide_from_left_idle(u32) -> i32;
    F_TOWinSlideFromLeftClose => to_win_slide_from_left_close(u32) -> i32;
    F_TOWinSlideFromLeftEnd => to_win_slide_from_left_end(u32) -> i32;
    F_TOWinSlideFromLeftDraw => to_win_slide_from_left_draw(u32) -> i32;
    F_TOWinSlideFromRightInit => to_win_slide_from_right_init(u32) -> i32;
    F_TOWinSlideFromRightFullInit => to_win_slide_from_right_full_init(u32) -> i32;
    F_TOWinSlideFromRightOpen => to_win_slide_from_right_open(u32) -> i32;
    F_TOWinSlideFromRightIdle => to_win_slide_from_right_idle(u32) -> i32;
    F_TOWinSlideFromRightClose => to_win_slide_from_right_close(u32) -> i32;
    F_TOWinSlideFromRightEnd => to_win_slide_from_right_end(u32) -> i32;
    F_TOWinSlideFromRightDraw => to_win_slide_from_right_draw(u32) -> i32;
    F_TOWinStripInit => to_win_strip_init(u32) -> i32;
    F_TOWinStripOpen => to_win_strip_open(u32) -> i32;
    F_TOWinStripIdle => to_win_strip_idle(u32) -> i32;
    F_TOWinStripClose => to_win_strip_close(u32) -> i32;
    F_TOWinStripEnd => to_win_strip_end(u32) -> i32;
    F__TODrawWindowHelp => _to_draw_window_help(u32) -> i32;
    F_TOWinGetBuildDateString => to_win_get_build_date_string() -> u32;
}
