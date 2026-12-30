//! Native ATEL script commands (tu_064): event save/load, config flags, map, sound, character position, battle end.
use crate::prelude::*;

mod actor {
    pub const CHARACTER: u32 = 0x9c;
}

// Not in addr.txt: these functions are named after their address.
const FUNC_2058460: u32 = 0x0205_8460;
const FUNC_2058538: u32 = 0x0205_8538;
const FUNC_20585B8: u32 = 0x0205_85b8;
const FUNC_20585F0: u32 = 0x0205_85f0;
const FUNC_2058630: u32 = 0x0205_8630;
const FUNC_2058698: u32 = 0x0205_8698;

pub fn atel_get_build_date_string_b(_c: &mut Ctx) -> u32 {
    g_AtelBuildDateStringB
}

pub fn native_c008_var_address_drop_one(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (v as u32).into()]);
    1
}

pub fn native_c000_save_event_to_host(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        let rec = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let h = call::<i32>(c, FUNC_2058538, &[g_AtelSaveEventHostPath.into()]);
        if h >= 0 {
            call::<()>(c, FUNC_20585F0, &[h.into(), rec.into(), 0x21ec_i32.into()]);
            call::<()>(c, FUNC_2058698, &[h.into()]);
            return 1;
        }
    }
    0
}

pub fn native_c001_save_event_from_host(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        let rec = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let h = call::<i32>(c, FUNC_2058460, &[g_AtelSaveEventHostPath.into()]);
        if h >= 0 {
            call::<()>(c, FUNC_20585B8, &[h.into(), rec.into(), 0x21ec_i32.into()]);
            call::<()>(c, FUNC_2058698, &[h.into()]);
            return 1;
        }
    }
    0
}

pub fn native_c002_set_config_hiragana(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsSetSaveConfigHiragana, &[((v != 0) as i32).into()]);
    0
}

pub fn native_c003_map_load(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelMapLoad, &[v.into()]);
    0
}

pub fn native_c031_map_load_btl(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelMapLoadBtl, &[v.into()]);
    0
}

pub fn native_c019_map_load_no_cache(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelMapLoadNoCache, &[v.into()]);
    0
}

pub fn native_c004_capture_enable_kari(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_Sg_CaptureEnable_Kari, &[y.into(), x.into()]);
    }
    1
}

pub fn native_c005_capture_enable_kari_on(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_Sg_CaptureEnable_KariOn, &[v.into()]);
    }
    1
}

pub fn native_c006_capture_enable_kari_off(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<()>(c, F_Sg_CaptureEnable_KariOff, &[]);
    }
    1
}

pub fn native_c007_set_start_map_index(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_TkSetStartMapIndex, &[y.into(), x.into()]);
    y
}

pub fn native_c009_set_event_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetEventMode, &[v.into()]);
    v
}

pub fn native_c00c_load_field_particle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<i32>(c, F_printf, &[g_AtelMsgLoadFieldParticleWarn.into()]);
        /* The loader leaves -1 in $v0. */
        return call::<i32>(c, F_yiLoadFieldParticleNo, &[v.into()]);
    }
    1
}

pub fn native_c00b_load_btl_field_particle(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        call::<i32>(c, F_printf, &[g_AtelMsgLoadBtlFieldParticleWarn.into()]);
        /* The loader leaves -1 in $v0. */
        return call::<i32>(c, F_yiLoadBattleFieldParticleNo, &[v.into()]);
    }
    1
}

pub fn native_c00d_set_config_credit_name(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;
    call::<()>(c, F_MsSetSaveConfigCreditName, &[on.into()]);
    on
}

pub fn native_c00e_sqs_se_play(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let q = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let s = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_SqsSePlay, &[s.into(), r.into(), q.into(), p.into()]);
    s
}

pub fn native_c00f_var_address_drop_zero(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (v as u32).into()]);
    0
}

pub fn native_c010_stream_standby(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndStandbyStream, &[v.into()]);
    1
}

pub fn native_c011_stream_start(c: &mut Ctx) -> i32 {
    call::<()>(c, F_SndStartStream, &[]);
    1
}

pub fn native_c012_stream_get_state(c: &mut Ctx) -> i32 {
    (call::<i32>(c, F_SndGetStreamState, &[]) != 0) as i32
}

pub fn native_c013_save_config_hiragana(c: &mut Ctx) -> i32 {
    let v = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    if v != 1 {
        0
    } else {
        v
    }
}

pub fn native_c014_get_config_credit_name(c: &mut Ctx) -> i32 {
    (call::<i32>(c, F_MsGetSaveConfigCreditName, &[]) != 0) as i32
}

pub fn native_c015_sep_trans_from_host(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let path = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (v as u32).into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        let handle = call::<i32>(c, FUNC_2058460, &[path.into()]);
        if handle >= 0 {
            let size = call::<i32>(c, FUNC_2058630, &[handle.into()]);
            let buffer = call::<u32>(c, F_TkMalloc, &[size.wrapping_add(0x40).into()]);
            let data = call::<u32>(c, F_Math_RoundUp, &[buffer.into(), 0x40u32.into()]);
            call::<()>(c, FUNC_20585B8, &[handle.into(), data.into(), size.into()]);
            call::<()>(c, FUNC_2058698, &[handle.into()]);
            call::<()>(c, F_SndSepTrans, &[data.into(), size.into()]);
            call::<()>(c, F_TkFree, &[buffer.into()]);
        }
    }
    1
}

pub fn native_c016_sep_play_simple(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepPlaySimple, &[v.into()]);
    1
}

pub fn native_c017_sep_stop(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndSepStop, &[v.into()]);
    1
}

pub fn native_c018_sqs_set_project_base(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let r = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (v as u32).into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        return call::<i32>(c, F_SqsSetProjectBase, &[r.into()]);
    }
    1
}

pub fn native_c01a_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[1i32.into(), z.into(), y.into(), x.into()]);
    1
}

pub fn native_c01b_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[0i32.into(), z.into(), y.into(), x.into()]);
    1
}

pub fn native_c01c_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[5i32.into(), y.into(), x.into(), 0i32.into()]);
    1
}

pub fn native_c01d_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[2i32.into(), z.into(), y.into(), x.into()]);
    1
}

pub fn native_c01e_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[3i32.into(), z.into(), y.into(), x.into()]);
    1
}

pub fn native_c01f_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[4i32.into(), z.into(), y.into(), x.into()]);
    1
}

pub fn native_c02d_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[6i32.into(), v.into(), 0i32.into(), 0i32.into()]);
    1
}

pub fn native_c02e_snd_kick_foot(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_SndKickFoot, &[7i32.into(), v.into(), 0i32.into(), 0i32.into()]);
    1
}

pub fn native_c020_echo(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

pub fn native_c021_echo(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

pub fn native_c022_enable_draw_gui(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if call::<i32>(c, F_TkIsDebug, &[]) != 0 {
        return call::<i32>(c, F_Sg_EnableDrawGui, &[v.into()]) as i8 as i32;
    }
    1
}

pub fn native_c023_chr_get_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let vx_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let vy_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let vz_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let joint = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    let vz_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (vz_id as u32).into()]);
    let vy_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (vy_id as u32).into()]);
    let vx_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (vx_id as u32).into()]);
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let chr = c.word(work + actor::CHARACTER);
    if chr == 0 {
        c.set_float(vz_real, 0.0);
        c.set_float(vy_real, 0.0);
        c.set_float(vx_real, 0.0);
    } else {
        /* 4x4 matrix, translation at [12..14] */
        with_stack(c, 64, |c, m| {
            call::<()>(c, F_Ch_ElemGetMatrix, &[chr.into(), joint.into(), m.into()]);
            let z = c.float(m + 48);
            let y = c.float(m + 52);
            let x = c.float(m + 56);
            c.set_float(vz_real, z);
            c.set_float(vy_real, y);
            c.set_float(vx_real, x);
        });
    }
    1
}

pub fn native_c024_btl_end(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let jump = call::<i32>(c, F_AtelGetNowEventJumpMapNo, &[]);
    call::<()>(c, F_AtelEventSetUpForBattle, &[jump.into()]);
    let jump = call::<i32>(c, F_AtelGetNowEventJumpMapNo, &[]);
    call::<()>(c, F_AtelEventRemoveForBattle, &[jump.into()]);
    let jump = call::<i32>(c, F_AtelGetNowEventJumpMapNo, &[]);
    call::<i32>(c, F_AtelBattleEndCallback, &[1i32.into(), v.into(), jump.into(), 0i32.into()]);
}

pub fn native_c024_btl_end_poll(_c: &mut Ctx) -> i32 {
    1
}

game! {
    F_AtelGetBuildDateStringB => atel_get_build_date_string_b() -> u32;
    F_Native_c008_VarAddressDropOne => native_c008_var_address_drop_one(u32, u32, u32) -> i32;
    F_Native_c000_SaveEventToHost => native_c000_save_event_to_host() -> i32;
    F_Native_c001_SaveEventFromHost => native_c001_save_event_from_host() -> i32;
    F_Native_c002_SetConfigHiragana => native_c002_set_config_hiragana(u32, u32, u32) -> i32;
    F_Native_c003_MapLoad => native_c003_map_load(u32, u32, u32) -> i32;
    F_Native_c031_MapLoadBtl => native_c031_map_load_btl(u32, u32, u32) -> i32;
    F_Native_c019_MapLoadNoCache => native_c019_map_load_no_cache(u32, u32, u32) -> i32;
    F_Native_c004_CaptureEnableKari => native_c004_capture_enable_kari(u32, u32, u32) -> i32;
    F_Native_c005_CaptureEnableKariOn => native_c005_capture_enable_kari_on(u32, u32, u32) -> i32;
    F_Native_c006_CaptureEnableKariOff => native_c006_capture_enable_kari_off() -> i32;
    F_Native_c007_SetStartMapIndex => native_c007_set_start_map_index(u32, u32, u32) -> i32;
    F_Native_c009_SetEventMode => native_c009_set_event_mode(u32, u32, u32) -> i32;
    F_Native_c00c_LoadFieldParticle => native_c00c_load_field_particle(u32, u32, u32) -> i32;
    F_Native_c00b_LoadBtlFieldParticle => native_c00b_load_btl_field_particle(u32, u32, u32) -> i32;
    F_Native_c00d_SetConfigCreditName => native_c00d_set_config_credit_name(u32, u32, u32) -> i32;
    F_Native_c00e_SqsSePlay => native_c00e_sqs_se_play(u32, u32, u32) -> i32;
    F_Native_c00f_VarAddressDropZero => native_c00f_var_address_drop_zero(u32, u32, u32) -> i32;
    F_Native_c010_StreamStandby => native_c010_stream_standby(u32, u32, u32) -> i32;
    F_Native_c011_StreamStart => native_c011_stream_start() -> i32;
    F_Native_c012_StreamGetState => native_c012_stream_get_state() -> i32;
    F_Native_c013_SaveConfigHiragana => native_c013_save_config_hiragana() -> i32;
    F_Native_c014_GetConfigCreditName => native_c014_get_config_credit_name() -> i32;
    F_Native_c015_SepTransFromHost => native_c015_sep_trans_from_host(u32, u32, u32) -> i32;
    F_Native_c016_SepPlaySimple => native_c016_sep_play_simple(u32, u32, u32) -> i32;
    F_Native_c017_SepStop => native_c017_sep_stop(u32, u32, u32) -> i32;
    F_Native_c018_SqsSetProjectBase => native_c018_sqs_set_project_base(u32, u32, u32) -> i32;
    F_Native_c01a_SndKickFoot => native_c01a_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c01b_SndKickFoot => native_c01b_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c01c_SndKickFoot => native_c01c_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c01d_SndKickFoot => native_c01d_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c01e_SndKickFoot => native_c01e_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c01f_SndKickFoot => native_c01f_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c02d_SndKickFoot => native_c02d_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c02e_SndKickFoot => native_c02e_snd_kick_foot(u32, u32, u32) -> i32;
    F_Native_c020_Echo => native_c020_echo(u32, u32, u32) -> i32;
    F_Native_c021_Echo => native_c021_echo(u32, u32, u32) -> i32;
    F_Native_c022_EnableDrawGui => native_c022_enable_draw_gui(u32, u32, u32) -> i32;
    F_Native_c023_ChrGetPos => native_c023_chr_get_pos(u32, u32, u32) -> i32;
    F_Native_c024_BtlEnd => native_c024_btl_end(u32, u32, u32);
    F_Native_c024_BtlEnd_Poll => native_c024_btl_end_poll() -> i32;
}
