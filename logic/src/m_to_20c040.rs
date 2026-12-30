//! Swaps message window active layout between native and international settings.

use crate::prelude::*;

mod swap_message {
    pub const STATE: u32 = 0x2c;
    pub const X: u32 = 0x30;
    pub const Y: u32 = 0x32;
    pub const W: u32 = 0x38;
    pub const H: u32 = 0x3a;
    pub const CW: u32 = 0x3c;
    pub const CH: u32 = 0x3e;
    pub const RECT: u32 = 0x40;
    pub const NATIVE: u32 = 0x4c;
    pub const INTERNATIONAL: u32 = 0x64;
    pub const ACTIVE: u32 = 0x80;
}

mod swap_window {
    pub const X: u32 = 0x08;
    pub const Y: u32 = 0x0a;
    pub const Z: u32 = 0x0c;
    pub const WIDGET: u32 = 0x10;
    pub const MESSAGE: u32 = 0x14;
}

fn set_active(c: &mut Ctx, m: u32, a: i32, b: i32, d: i32) {
    c.set_int(m + swap_message::ACTIVE, a);
    c.set_int(m + swap_message::ACTIVE + 4, b);
    c.set_int(m + swap_message::ACTIVE + 8, d);
}

pub fn to_swap_international_message_window(c: &mut Ctx) {
    let mut i: i32 = 0;
    while i < 8 {
        let window = c.word(g_TOMessageWindows + (i as u32) * 4);
        let m = c.word(window + swap_window::MESSAGE);
        let state = c.u16(m + swap_message::STATE) as u32;
        let active1 = c.int(m + swap_message::ACTIVE + 4);
        if state.wrapping_sub(1) < 3 && active1 != 0 {
            if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
                let msg = c.word(window + swap_window::MESSAGE);
                let n0 = c.int(msg + swap_message::NATIVE);
                let n1 = c.int(msg + swap_message::NATIVE + 4);
                let n2 = c.int(msg + swap_message::NATIVE + 8);
                set_active(c, msg, n0, n1, n2);
            } else {
                let msg = c.word(window + swap_window::MESSAGE);
                let n0 = c.int(msg + swap_message::INTERNATIONAL);
                let n1 = c.int(msg + swap_message::INTERNATIONAL + 4);
                let n2 = c.int(msg + swap_message::INTERNATIONAL + 8);
                set_active(c, msg, n0, n1, n2);
            }
            let msg2 = c.word(window + swap_window::MESSAGE);
            call::<i32>(c, F_TOSwapRenewMessage, &[msg2.into()]);

            let z = c.i16(window + swap_window::Z) as i32;
            let x = c.i16(window + swap_window::X) as i32;
            let y = c.i16(window + swap_window::Y) as i32;
            call::<()>(
                c,
                F_TOSetMessageWindowPosition,
                &[i.into(), z.into(), x.into(), y.into()],
            );

            let widget = c.word(window + swap_window::WIDGET);
            call::<()>(c, F_TOSnapWindowRect, &[widget.into()]);

            let layout = c.word(window + swap_window::MESSAGE);
            let lx = c.u16(layout + swap_message::X) as i32;
            let ly = c.u16(layout + swap_message::Y) as i32;
            let lw = c.i16(layout + swap_message::W) as i32;
            let lh = c.i16(layout + swap_message::H) as i32;
            let cw = c.i16(layout + swap_message::CW) as i32;
            let ch = c.i16(layout + swap_message::CH) as i32;
            let rx = (lx + ((lw - cw) / 2)) as i16 as i32;
            let ry = (ly + ((lh - ch) / 2)) as i16 as i32;
            let rect = layout + swap_message::RECT;
            call::<()>(
                c,
                F_TOSetRectDirect,
                &[rect.into(), rx.into(), ry.into(), cw.into(), ch.into()],
            );
        }
        i += 1;
    }
}

game! {
    F_TOSwapInternationalMessageWindow => to_swap_international_message_window();
}
