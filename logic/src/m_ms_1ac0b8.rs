//! Camera and screen shake checks, and the random number generators (LCG, clock seed, table based).
use crate::prelude::*;

mod shake {
    pub const MODE: u32 = 0x0;
    pub const SIZE: u32 = 0x24;
}

mod camera_track {
    pub const SHAKE: u32 = 0x5b0;
    pub const SIZE: u32 = 0x620;
}

mod camera_state {
    pub const REC: u32 = 0x30;
    pub const SIZE: u32 = 0xda0;
}

mod screen {
    pub const SHAKE: u32 = 0x16c;
    pub const SIZE: u32 = 0x1c0;
}

pub fn ms_camera_check_shake(c: &mut Ctx, id: i32, which: i32) -> i32 {
    let mut r = 0;
    let which = (which & 1) as u32;
    let u = g_MsCameras + ((id & 0xFF) as u32).wrapping_mul(camera_state::SIZE);
    let rec = u + camera_state::REC + which * camera_track::SIZE;
    for i in 0..3u32 {
        if c.u8(rec + camera_track::SHAKE + i * shake::SIZE + shake::MODE) != 0 {
            r = -1;
            break;
        }
    }
    r
}

pub fn ms_screen_check_shake(c: &mut Ctx, i: u32) -> i32 {
    let mut r = 0;
    if i < 3 {
        let p = ms_screen + i * screen::SIZE;
        for j in 0..2u32 {
            if c.u8(p + screen::SHAKE + j * shake::SIZE + shake::MODE) != 0 {
                r = -1;
                break;
            }
        }
    }
    r
}

pub fn rng_clock_seed(c: &mut Ctx) -> i32 {
    with_stack(c, 8, |c, b| {
        let _: i32 = call(c, F_sceCdReadClock, &[b.into()]);
        let mut x: i32 = 0;
        for k in 0..8u32 {
            x ^= c.u8(b + k) as i32;
        }
        x + 1
    })
}

pub fn ms_rand_mize(c: &mut Ctx, arg0: i32) {
    let mut remaining: i32 = 0x43;
    let mut seed = rng_clock_seed(c);
    seed = seed.wrapping_mul(arg0.wrapping_add(1));
    let rnd_seed = seed.wrapping_mul(0x420C56D7).wrapping_add(0x2E0A);
    c.set_int(g_MsRndSeed, rnd_seed);
    let clock_seed = seed.wrapping_mul(0x599E67E6).wrapping_add(0x301D);
    c.set_int(g_MsRndSeedClock, clock_seed);
    ms_rnd(c);
    let mut output = g_MsRandState;
    loop {
        remaining -= 1;
        let v = ms_rnd(c);
        c.set_int(output, v);
        output = output.wrapping_add(4);
        if remaining < 0 {
            break;
        }
    }
}

/// Random number generator: LCG with multiplier 0x5D588B65 on the seed g_MsRndSeed.
pub fn ms_rnd(c: &mut Ctx) -> i32 {
    let seed = c.int(g_MsRndSeed).wrapping_mul(0x5D588B65).wrapping_add(0x3C35);
    let next = (seed >> 16).wrapping_add(seed << 16);
    c.set_int(g_MsRndSeed, next);
    next & 0x7FFF_FFFF
}

pub fn frnd(c: &mut Ctx) -> f32 {
    let bits = ((ms_rnd(c) as u32) & 0x7F_FFFF) | 0x3F80_0000;
    f32::from_bits(bits)
}

pub fn ms_rnd_clock(c: &mut Ctx) -> i32 {
    let seed = c.int(g_MsRndSeedClock).wrapping_mul(0x6C078965);
    let t = call::<i64>(c, F_TkGetTotalSyncVCounter, &[]) as i32;
    let v = seed.wrapping_add(t).wrapping_add(0x4F07);
    let next = (v >> 16).wrapping_add(v << 16);
    c.set_int(g_MsRndSeedClock, next);
    next & 0x7FFF_FFFF
}

pub fn brnd(c: &mut Ctx, i: i32) -> i32 {
    let idx = i as u32;
    let state_addr = g_MsRandState + idx * 4;
    let mut state = c.int(state_addr).wrapping_mul(c.int(g_BrndMulTable + idx * 4));
    state ^= c.u16(g_BrndXorTable + idx * 2) as i32;
    c.set_int(state_addr, state);
    let next = (state >> 16).wrapping_add(state << 16);
    c.set_int(state_addr, next);
    next & 0x7FFF_FFFF
}

pub fn ms_get_vector_build_date_string(_c: &mut Ctx) -> u32 {
    g_MsVectorBuildDateString
}

game! {
    F_MsCameraCheckShake => ms_camera_check_shake(i32, i32) -> i32;
    F_MsScreenCheckShake => ms_screen_check_shake(u32) -> i32;
    F_Rng_ClockSeed => rng_clock_seed() -> i32;
    F_MsRandMize => ms_rand_mize(i32);
    F_MsRnd => ms_rnd() -> i32;
    F_frnd => frnd() -> f32;
    F_MsRndClock => ms_rnd_clock() -> i32;
    F_brnd => brnd(i32) -> i32;
    F_MsGetVectorBuildDateString => ms_get_vector_build_date_string() -> u32;
}
