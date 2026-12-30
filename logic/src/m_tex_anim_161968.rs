//! Texture animation: resets the channels of an animation slot and sets the animation of a slot.
use crate::prelude::*;

/// TexAnimSlot, 0x30 bytes each, in g_TexAnimSlots.
mod slot {
    pub const HEADER: u32 = 0x00;
    pub const WORK: u32 = 0x04;
    pub const ANIMATION: u32 = 0x08;
    pub const FLAGS: u32 = 0x0f;
    pub const SIZE: u32 = 0x30;
}

/// TexAnimChannels / TexAnimWorkNew: the channels follow the count and owner.
mod work {
    pub const ENT: u32 = 0x08;
    pub const FLAGS: u32 = 0xd08;
}

/// TexAnimChannel, 0x34 bytes each.
mod chan {
    pub const KEY_INDEX: u32 = 0x04;
    pub const ELAPSED: u32 = 0x14;
    pub const EXTRA_DURATION: u32 = 0x16;
    pub const TIMER: u32 = 0x18;
    pub const PHASE: u32 = 0x1a;
    pub const STEP_X: u32 = 0x24;
    pub const STEP_Y: u32 = 0x28;
    pub const OFFSET_X: u32 = 0x2c;
    pub const OFFSET_Y: u32 = 0x30;
    pub const SIZE: u32 = 0x34;
}

fn slot_addr(slot: i32) -> u32 {
    g_TexAnimSlots.wrapping_add((slot as u32).wrapping_mul(slot::SIZE))
}

fn set_channel_value(c: &mut Ctx, entry: u32, value: i32) {
    c.set_int(entry + chan::KEY_INDEX, value);
    c.set_u16(entry + chan::ELAPSED, 0);
    c.set_u16(entry + chan::EXTRA_DURATION, 0);
    c.set_float(entry + chan::STEP_X, 0.0);
    c.set_float(entry + chan::STEP_Y, 0.0);
    c.set_float(entry + chan::OFFSET_X, 0.0);
    c.set_float(entry + chan::OFFSET_Y, 0.0);
    c.set_u16(entry + chan::TIMER, 0);
    c.set_u16(entry + chan::PHASE, 0);
}

pub fn tex_anim_reset_pos(c: &mut Ctx, slot: i32, channel: i32, value: i32) {
    let r = slot_addr(slot);
    if c.word(r + slot::HEADER) != 0 {
        let work_addr = c.word(r + slot::WORK);
        if channel == 1 {
            for i in 0..64u32 {
                if c.i8(work_addr + work::FLAGS + i) as i32 == 1 {
                    let entry = work_addr + work::ENT + i * chan::SIZE;
                    set_channel_value(c, entry, value);
                }
            }
        } else {
            let entry = work_addr
                .wrapping_add(work::ENT)
                .wrapping_add((channel as u32).wrapping_mul(chan::SIZE));
            set_channel_value(c, entry, value);
        }
    }
}

pub fn tex_anim_no_set_new(c: &mut Ctx, a0: i32, a1: i32, a2: i32, a3: i32) {
    if a1 == 4 {
        let r = slot_addr(a0);
        if c.word(r + slot::HEADER) != 0 {
            c.set_u8(r + slot::FLAGS + a2 as u32, a3 as u8);
            if c.int(r + slot::ANIMATION) == 0 || c.int(r + slot::ANIMATION) != a2 {
                let ent_base = c.word(r + slot::WORK) + work::ENT;
                c.set_int(r + slot::ANIMATION, a2);
                for i in 0..64u32 {
                    let ent = ent_base + i * chan::SIZE;
                    c.set_int(ent + chan::KEY_INDEX, 0);
                    c.set_u16(ent + chan::ELAPSED, 0);
                    c.set_u16(ent + chan::EXTRA_DURATION, 0);
                    c.set_u16(ent + chan::TIMER, 0);
                    c.set_float(ent + chan::OFFSET_X, 0.0);
                    c.set_float(ent + chan::OFFSET_Y, 0.0);
                    c.set_u16(ent + chan::PHASE, 0);
                }
            }
        }
    }
}

game! {
    F_TexAnim_ResetPos => tex_anim_reset_pos(i32, i32, i32);
    F_tex_anim_no_set_new => tex_anim_no_set_new(i32, i32, i32, i32);
}
