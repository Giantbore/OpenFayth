//! Field-script opcode handlers: event effects, sound effects and sound separate-channel playback.
use crate::prelude::*;

mod actor {
    pub const BLOB: u32 = 0x4;
    pub const ID: u32 = 0x2e;
}

mod atel_op {
    pub const ARGS_V0: u32 = 0x0;
}

mod save_data {
    pub const EFFECT_MODE: u32 = 0x28;
}

pub fn native_00db_event_effect_read(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(op + atel_op::ARGS_V0, v);
    call::<()>(c, F_AtelAllClearEffectFlag, &[]);
    call::<()>(c, F_AtelSetEffectState, &[1i32.into()]);
    call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
}

pub fn native_00db_event_effect_read_poll(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = (a, ctx);
    let mut r = 0;
    let v = c.int(op);
    call::<i32>(c, F_AtelEventEffectRead, &[v.into()]);
    if call::<i32>(c, F_MsEventEffectGetStat, &[]) as i8 == 1 {
        call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
        r = 5;
    }
    r
}

pub fn native_00dc_event_effect_start(_c: &mut Ctx) {
}

pub fn native_00dc_event_effect_start_poll(c: &mut Ctx, a: u32) -> i32 {
    let id = c.u16(a + actor::ID) as i32;
    let v = call::<i32>(c, F_AtelCheckEventEffectStart, &[id.into()]);
    if v & 1 != 0 {
        call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    }
    v
}

pub fn native_00dd_event_effect_get_stat(c: &mut Ctx) -> i32 {
    let mut r = call::<i32>(c, F_MsEventEffectGetStat, &[]) as i8 as i32;
    match r {
        0 | 6 => r = 0,
        1 | 3 | 5 => r = 1,
        _ => {}
    }
    r
}

pub fn native_00de_event_effect_wait_end(c: &mut Ctx, a: u32) -> i32 {
    let id = c.u16(a + actor::ID) as i32;
    call::<i32>(c, F_Atel_EffectEndPoll, &[id.into()])
}

pub fn native_00df_sfx_play(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepPlaySimple, &[v.into()]);
    v
}

pub fn native_0193_snd_track_request(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_SndIsSepPlay, &[v.into()]) == 0 {
        call::<()>(c, F_SndSepPlaySimple, &[v.into()]);
    } else {
        let mut flag: i32 = 0;
        let save = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let b28 = c.u8(save + save_data::EFFECT_MODE);
        let mut i: i32 = 0;
        let blob = c.word(a + actor::BLOB);
        let n = call::<i32>(c, F_Atel_BinTableCount, &[blob.into()]);
        while i < n {
            let blob = c.word(a + actor::BLOB);
            let x = call::<i32>(c, F_Atel_BinTableEntryA, &[blob.into(), i.into()]);
            let blob = c.word(a + actor::BLOB);
            let y = call::<i32>(c, F_Atel_BinTableEntryB, &[blob.into(), i.into()]);
            if x == v {
                flag = y;
                break;
            }
            i += 1;
        }
        let mut vol: i32 = 0x7F;
        if b28 != 0 {
            vol = 0x3F;
        }
        if flag & 0x40 == 0 {
            call::<()>(c, F_SndSepVolumeTranslate, &[v.into(), 0xCi32.into(), vol.into()]);
        }
    }
    v
}

pub fn native_01a0_snd_sep_play(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut vol = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let pan = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_SndIsSepPlay, &[v.into()]) == 0 {
        call::<()>(c, F_SndSepPlay, &[v.into(), pan.into(), vol.into()]);
    } else {
        let mut flag: i32 = 0;
        let save = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let b28 = c.u8(save + save_data::EFFECT_MODE);
        let mut i: i32 = 0;
        let blob = c.word(a + actor::BLOB);
        let n = call::<i32>(c, F_Atel_BinTableCount, &[blob.into()]);
        while i < n {
            let blob = c.word(a + actor::BLOB);
            let x = call::<i32>(c, F_Atel_BinTableEntryA, &[blob.into(), i.into()]);
            let blob = c.word(a + actor::BLOB);
            let y = call::<i32>(c, F_Atel_BinTableEntryB, &[blob.into(), i.into()]);
            if x == v {
                flag = y;
                break;
            }
            i += 1;
        }
        if b28 != 0 {
            vol /= 2;
        }
        if flag & 0x40 == 0 {
            call::<()>(c, F_SndSepVolumeTranslate, &[v.into(), 0xCi32.into(), vol.into()]);
            call::<()>(c, F_SndSepPanTranslate, &[v.into(), 0xCi32.into(), pan.into()]);
        }
    }
    v
}

pub fn native_00fd_sfx_play_ex(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepPlay, &[z.into(), y.into(), x.into()]);
    z
}

pub fn native_00fe_snd_sep_volume_direct(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepVolumeDirect, &[y.into(), x.into()]);
    x
}

pub fn native_00ff_snd_sep_pan_direct(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepPanDirect, &[y.into(), x.into()]);
    x
}

pub fn native_0100_snd_sep_volume_translate(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepVolumeTranslate, &[z.into(), y.into(), x.into()]);
    x
}

pub fn native_0101_snd_sep_pan_translate(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepPanTranslate, &[z.into(), y.into(), x.into()]);
    x
}

pub fn native_00e0_snd_sep_stop(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepStop, &[v.into()]);
    v
}

game! {
    F_Native_00db_EventEffectRead => native_00db_event_effect_read(u32, u32, u32);
    F_Native_00db_EventEffectRead_Poll => native_00db_event_effect_read_poll(u32, u32, u32) -> i32;
    F_Native_00dc_EventEffectStart => native_00dc_event_effect_start();
    F_Native_00dc_EventEffectStart_Poll => native_00dc_event_effect_start_poll(u32) -> i32;
    F_Native_00dd_EventEffectGetStat => native_00dd_event_effect_get_stat() -> i32;
    F_Native_00de_EventEffectWaitEnd => native_00de_event_effect_wait_end(u32) -> i32;
    F_Native_00df_SfxPlay => native_00df_sfx_play(u32, u32, u32) -> i32;
    F_Native_0193_SndTrackRequest => native_0193_snd_track_request(u32, u32, u32) -> i32;
    F_Native_01a0_SndSepPlay => native_01a0_snd_sep_play(u32, u32, u32) -> i32;
    F_Native_00fd_SfxPlayEx => native_00fd_sfx_play_ex(u32, u32, u32) -> i32;
    F_Native_00fe_SndSepVolumeDirect => native_00fe_snd_sep_volume_direct(u32, u32, u32) -> i32;
    F_Native_00ff_SndSepPanDirect => native_00ff_snd_sep_pan_direct(u32, u32, u32) -> i32;
    F_Native_0100_SndSepVolumeTranslate => native_0100_snd_sep_volume_translate(u32, u32, u32) -> i32;
    F_Native_0101_SndSepPanTranslate => native_0101_snd_sep_pan_translate(u32, u32, u32) -> i32;
    F_Native_00e0_SndSepStop => native_00e0_snd_sep_stop(u32, u32, u32) -> i32;
}
