//! Advances the text reveal of a message window by one frame: scrolling by the message speed, then whole words shown.
use crate::prelude::*;

mod msg {
    pub const SHOWN_WORDS: u32 = 0x90;
    pub const SPEED: u32 = 0x9c;
    pub const REVEAL_TIME: u32 = 0xa0;
    pub const WAIT: u32 = 0xa4;
}

pub fn text_scroll_tick(c: &mut Ctx, m: u32) {
    if c.int(m + msg::WAIT) == 0 {
        let reveal = c.int(m + msg::REVEAL_TIME);
        let speed = c.int(m + msg::SPEED);
        let english = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        let rate = call::<f32>(c, F_TkGetMessageSpeed, &[english.into()]);
        let sum = fadd(reveal as f32, fmul(speed as f32, rate));
        c.set_int(m + msg::REVEAL_TIME, ftoi(sum));

        // 30 lines per word in the standard video mode, 25 otherwise.
        let video = call::<i32>(c, F_TOGetFFXVideoMode, &[]);
        let per_word = if video == 0 { 30 } else { 25 };
        let reveal = c.int(m + msg::REVEAL_TIME);
        if reveal >= per_word {
            let shown = c.int(m + msg::SHOWN_WORDS);
            c.set_int(m + msg::SHOWN_WORDS, shown.wrapping_add(reveal.wrapping_div(per_word)));
            c.set_int(m + msg::REVEAL_TIME, reveal.wrapping_rem(per_word));
        }
    } else {
        let wait = c.int(m + msg::WAIT);
        c.set_int(m + msg::WAIT, wait.wrapping_sub(1));
    }
}

game! {
    F_TOTextScrollTick => text_scroll_tick(u32);
}
