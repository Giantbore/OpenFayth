//! Native script commands c025 to c041: save character name, music standby, debug flags, turn angle,
//! water level, CD reads, macro text, effect flags and sound settings.
use crate::prelude::*;

mod actor {
    pub const SLOT_IDX: u32 = 0x32;
    pub const ROTATIONS: u32 = 0x864;
}
mod rotation {
    pub const TARGET_YAW: u32 = 0x20;
    pub const SIZE: u32 = 0x44;
}
mod pos_work {
    pub const POSE_YAW: u32 = 0x34;
}
mod ctrl {
    pub const FLAGS: u32 = 0x0;
    pub const ACTIVE_FRAMES: u32 = 0x1f4;
    pub const F208: u32 = 0x208;
}
mod sysvt {
    pub const READ_FILE: u32 = 0x0;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
}

/// Function at address 0x02059B48 (named func_2059B48 in the C file; not in addr.txt).
const FUNC_02059B48: u32 = 0x0205_9b48;

pub fn native_c025_set_chr_name(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut ok = 0;
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let s = call::<u32>(c, F_Msg_Text, &[v.into()]);
    let room = call::<i32>(c, F_MsGetSaveChrNameSize, &[0i32.into()]);
    let len = call::<i32>(c, F_strlen, &[s.into()]);

    if (len as u32) < (room as u32) {
        let r = call::<u32>(c, F_MsGetSaveChrName, &[0i32.into()]);
        if r != 0 {
            call::<u32>(c, F_strcpy, &[r.into(), s.into()]);
            ok = 1;
        }
    }
    ok
}

pub fn native_c026_music_standby(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let music = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), y.into()]);
    call::<()>(c, F_SndMusicStandby, &[music.into(), x.into()]);
    1
}

pub fn native_c027_debug_collect_bits(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_TOSetAlbhedFlg, &[(-1i32).into()]);
        for i in 0..0x1Ai32 {
            let id: i32 = i + 0xA004;
            call::<()>(c, F_TkMsImportantClear, &[id.into()]);
        }
    }
    0
}

pub fn native_c028_important_set_all(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        for i in 0..0x1Ai32 {
            let id: i32 = i + 0xA004;
            call::<()>(c, F_TkMsImportantSet, &[id.into()]);
        }
    }
    1
}

pub fn native_c029_turn_select_angle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let s = a + actor::ROTATIONS + slot * rotation::SIZE;
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let flags = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    let diff = fsub(c.float(s + rotation::TARGET_YAW), c.float(st + pos_work::POSE_YAW));
    call::<f32>(c, F_Math_WrapAngle, &[diff.into()]);
    if (flags & 2) != 0 {
        return x;
    }
    y
}

pub fn native_c02a_output_encount_start(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_TkSetOutputEncount, &[v.into()]);
        if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
            if v != 0 {
                call::<()>(c, FUNC_02059B48, &[]);
            }
        }
    }
    v
}

pub fn native_c02b_no_op(_c: &mut Ctx) -> i32 {
    0
}

pub fn native_c02c_echo(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

pub fn native_c02f_set_camera_water_level(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let on = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;

    c.set_float(g + ctrl::F208, f);
    let w = c.word(g + ctrl::FLAGS);
    c.set_word(g + ctrl::FLAGS, (w & !(1 << 16)) | (((on as u32) & 1) << 16));
    on
}

pub fn native_c030_ctrl_get_remove_clears_debug(c: &mut Ctx) -> i32 {
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    call::<i32>(c, F_TkIsDebug, &[]);
    c.int(g + ctrl::ACTIVE_FRAMES)
}

pub fn native_c032_always_true(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let slot = c.u8(a + actor::SLOT_IDX);
    call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot.into()]);
    1
}

pub fn native_c033_enable_get_texture(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_Ch_EnableGetTexture, &[]) as i8 as i32
}

pub fn native_c034_enable_set_texture(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<i32>(c, F_Ch_EnableSetTexture, &[1i32.into()]);
    }
    1
}

pub fn native_c035_get_bind_pc_chr(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<u32>(c, F_AtelGetCharHandleFromBindPC, &[v.into()]) as i32
}

pub fn native_c036_fp_set_disp(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;
    call::<()>(c, F_pppFpSetDisp, &[on.into()]);
    on
}

pub fn native_c037_change_macro_text(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let t = call::<u32>(c, F_TOGetChangeMacroTablePtr, &[]);
    let mut i = v.wrapping_mul(2);

    if call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0 {
        i = i.wrapping_add(1);
    }
    let entry = t.wrapping_add((i as u32).wrapping_mul(2));
    let off = c.u16(entry) as i32;
    (t as i32).wrapping_add(off)
}

pub fn native_c038_cd_call_pair(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let buf = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), x.into()]);
    let vt = call::<u32>(c, F_GetCD, &[]);

    let f10 = c.word(vt + sysvt::F10);
    call::<i32>(c, f10, &[z.into()]);
    let read_file = c.word(vt + sysvt::READ_FILE);
    call::<i32>(c, read_file, &[y.into(), buf.into(), 0u32.into(), 0u32.into()]);
    1
}

pub fn native_c039_cd_call8(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let f8 = c.word(vt + sysvt::F8);
    call::<i32>(c, f8, &[v.into()])
}

pub fn native_c03a_shout_stream_start(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndStartShoutStream, &[z.into(), y.into(), x.into()]);
    1
}

pub fn native_c03b_full_item(c: &mut Ctx) -> i32 {
    call::<()>(c, F_MsDebugFullItem, &[]);
    1
}

pub fn native_c03c_full_command(c: &mut Ctx) -> i32 {
    call::<()>(c, F_MsDebugFullCommand, &[]);
    1
}

pub fn native_c03d_set_effect_flag(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let flag = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    if flag != 0 {
        call::<()>(c, F_AtelSetEffectFlag, &[v.into()]);
    } else {
        call::<()>(c, F_AtelClearEffectFlag, &[v.into()]);
    }
    flag
}

pub fn native_c03e_sep_is_playing(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_SndIsSepPlay, &[h.into()])
}

pub fn native_c03f_set_sound_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let m = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSetSoundMode, &[m.into()]);
    m
}

pub fn native_c040_get_sound_mode(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_SndGetSoundMode, &[]) as u8 as i32
}

pub fn native_c041_set_sound_type(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let m = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSetSoundType, &[m.into()]);
    m
}

game! {
    F_Native_c025_SetChrName => native_c025_set_chr_name(u32, u32, u32) -> i32;
    F_Native_c026_MusicStandby => native_c026_music_standby(u32, u32, u32) -> i32;
    F_Native_c027_DebugCollectBits => native_c027_debug_collect_bits() -> i32;
    F_Native_c028_ImportantSetAll => native_c028_important_set_all() -> i32;
    F_Native_c029_TurnSelectAngle => native_c029_turn_select_angle(u32, u32, u32) -> i32;
    F_Native_c02a_OutputEncountStart => native_c02a_output_encount_start(u32, u32, u32) -> i32;
    F_Native_c02b_NoOp => native_c02b_no_op() -> i32;
    F_Native_c02c_Echo => native_c02c_echo(u32, u32, u32) -> i32;
    F_Native_c02f_SetCameraWaterLevel => native_c02f_set_camera_water_level(u32, u32, u32) -> i32;
    F_Native_c030_CtrlGetRemoveClearsDebug => native_c030_ctrl_get_remove_clears_debug() -> i32;
    F_Native_c032_AlwaysTrue => native_c032_always_true(u32, u32, u32) -> i32;
    F_Native_c033_EnableGetTexture => native_c033_enable_get_texture() -> i32;
    F_Native_c034_EnableSetTexture => native_c034_enable_set_texture(u32, u32, u32) -> i32;
    F_Native_c035_GetBindPcChr => native_c035_get_bind_pc_chr(u32, u32, u32) -> i32;
    F_Native_c036_FpSetDisp => native_c036_fp_set_disp(u32, u32, u32) -> i32;
    F_Native_c037_ChangeMacroText => native_c037_change_macro_text(u32, u32, u32) -> i32;
    F_Native_c038_CdCallPair => native_c038_cd_call_pair(u32, u32, u32) -> i32;
    F_Native_c039_CdCall8 => native_c039_cd_call8(u32, u32, u32) -> i32;
    F_Native_c03a_ShoutStreamStart => native_c03a_shout_stream_start(u32, u32, u32) -> i32;
    F_Native_c03b_FullItem => native_c03b_full_item() -> i32;
    F_Native_c03c_FullCommand => native_c03c_full_command() -> i32;
    F_Native_c03d_SetEffectFlag => native_c03d_set_effect_flag(u32, u32, u32) -> i32;
    F_Native_c03e_SepIsPlaying => native_c03e_sep_is_playing(u32, u32, u32) -> i32;
    F_Native_c03f_SetSoundMode => native_c03f_set_sound_mode(u32, u32, u32) -> i32;
    F_Native_c040_GetSoundMode => native_c040_get_sound_mode() -> i32;
    F_Native_c041_SetSoundType => native_c041_set_sound_type(u32, u32, u32) -> i32;
}
