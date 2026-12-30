//! Character texture animation: sets the animation number and the timer of the texture animation slot of a character.
use crate::prelude::*;

/// Fields of the character structure used by this file.
mod chr {
    pub const TEXTURE_ANIM: u32 = 0x708;
    pub const TEXTURE_ANIM_SLOT: u32 = 0x70c;
}

pub fn ch_texture_set_anim(c: &mut Ctx, chr: u32, group: i32, index: i32) {
    if c.word(chr + chr::TEXTURE_ANIM) != 0 {
        let slot = c.int(chr + chr::TEXTURE_ANIM_SLOT);
        call::<()>(c, F_tex_anim_no_set, &[slot.into(), group.into(), index.into()]);
    }
}

pub fn ch_texture_set_anim_timer(c: &mut Ctx, chr: u32, value: i32) {
    if c.word(chr + chr::TEXTURE_ANIM) != 0 {
        let slot = c.int(chr + chr::TEXTURE_ANIM_SLOT);
        call::<()>(c, F_tex_anim_timer, &[slot.into(), value.into()]);
    }
}

game! {
    F_Ch_TextureSetAnim => ch_texture_set_anim(u32, i32, i32);
    F_Ch_TextureSetAnimTimer => ch_texture_set_anim_timer(u32, i32);
}
