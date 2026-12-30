//! Battle magic effects: effect ids, per-character effect states, motions, and camera and overlay hooks.
use crate::prelude::*;

const EFFECT_BEFORE_CAMERA: i32 = 0;
const EFFECT_DRAW_PASS: i32 = 1;

/// BtlChr fields (byte offsets).
pub mod chr {
    pub const CHR: u32 = 0x000;
    pub const ID: u32 = 0x00c;
    pub const WEAPON_EFFECT_ON: u32 = 0x035;
    pub const MOTION_READY: u32 = 0x038;
    pub const EFFECT_RESOURCE: u32 = 0x04c;
    pub const BIND_EFFECT_ACTIVE: u32 = 0x01f;
    pub const SYSTEM_MOTION_TYPE: u32 = 0x020;
    pub const MOTION_SPEED: u32 = 0x0bc;
    pub const CURRENT_MOTION: u32 = 0x0b0;
    pub const NEXT_MOTION: u32 = 0x0b2;
    pub const MOTION_DISABLED: u32 = 0x0b3;
    pub const DEATH_EFFECT_ACTIVE: u32 = 0x0b7;
    pub const MOTION_SPEED_NORMAL: u32 = 0x0c0;
    pub const EFFECT_MOTION_SPEED: u32 = 0x0c2;
    pub const EFFECT_MOTION_SPEED_ON: u32 = 0x0c4;
    pub const MOTION_SPEED_NORMAL_START: u32 = 0x0c5;
    pub const ATTACK_RETURN_FLAG: u32 = 0x0ca;
    pub const MOVE_FLAG: u32 = 0x0d2;
    pub const FD3: u32 = 0x0d3;
    pub const FD4: u32 = 0x0d4;
    pub const DIRECTION_FIX_FLAG: u32 = 0x0db;
    pub const DIRECTION_CHANGE_FLAG: u32 = 0x0dc;
    pub const MOTION_SIGNAL_COUNT: u32 = 0x0e9;
    pub const MOTION_PLAYING: u32 = 0x0f2;
    pub const FF4: u32 = 0x0f4;
    pub const DYING: u32 = 0x0f6;
    pub const WAIT_MOTION_FLAG: u32 = 0x108;
    pub const F109: u32 = 0x109;
    pub const WEAK_MOTION: u32 = 0x10f;
    pub const WEAK_MOTION_OFF: u32 = 0x110;
    pub const ADJUST_POS: u32 = 0x1c8;
    pub const HEIGHT_ON: u32 = 0x1cd;
    pub const FLAGS: u32 = 0x16c;
    pub const PRESENTATION: u32 = 0xac0;
    pub const ACTION_KIND: u32 = 0xaaa;
    pub const EFFECT_STATE: u32 = 0xabb;
    pub const SPECIAL_WEAPON_MOTION_PENDING: u32 = 0xabc;
    pub const READ_PENDING: u32 = 0xabd;
    pub const MAGIC_CAMERA_STATE: u32 = 0xabe;
    pub const FAB2: u32 = 0xab2;
    pub const REFLECT_DONE: u32 = 0xacd;
    pub const NORMAL_EFFECT_COUNT: u32 = 0xad2;
    pub const HIT_EFFECT_COUNT: u32 = 0xad3;
    pub const DEFER_EFFECT_CAMERA: u32 = 0xad4;
    pub const STONE_EFFECT_DONE: u32 = 0xad7;
    pub const MAGIC_EFFECT_SERIAL: u32 = 0xadc;
    pub const TARGETS: u32 = 0xa80;
    pub const CONDITION_STONE: u32 = 0xa8e;
    pub const REFLECT_EFFECT_KEY: u32 = 0xb64;
    pub const AFTERIMAGE_ID: u32 = 0xb68;
    pub const CURRENT_COMMAND_ID: u32 = 0xc1c;
    pub const DAMAGE_FLAGS: u32 = 0xc1e;
    pub const WEAPON_READ_SLOT: u32 = 0xc24;
    pub const WEAPON_FADE_FRAMES: u32 = 0xc25;
    pub const WEAPON_READ_ITEM: u32 = 0xc26;
    pub const MAGIC_SOUND: u32 = 0xc36;
    pub const EFFECT_OVERLAY: u32 = 0xc4c;
}

/// GameState `btl` fields.
pub mod gstate {
    pub const CAMERA_STATE: u32 = 0x014;
    pub const SYSTEM_REQUEST_IS_VOICE: u32 = 0x015;
    pub const DEBUG_CAMERA_SLEEP_ON: u32 = 0x02c;
    pub const SAVED_CAMERA_SLEEP_ON: u32 = 0x02d;
    pub const FORCE_EVENT_EFFECT_ZERO: u32 = 0x033;
    pub const HOLD_EFFECT_START: u32 = 0x04c;
    pub const EFFECT_CAMERA_KEY: u32 = 0x020;
    pub const ENCOUNT_EFFECT_KEY: u32 = 0x1754;
    pub const EFFECT_TITLE: u32 = 0x2008;
    pub const LAST_MAGIC2: u32 = 0x2018;
    pub const READ_EFFECT_ID: u32 = 0x201c;
    pub const NEXT_EFFECT_COUNT: u32 = 0x2028;
    pub const EFFECT_WAIT: u32 = 0x2106;
    pub const EFFECT_CAMERA_ON: u32 = 0x2107;
    pub const EFFECT_ACTOR: u32 = 0x2111;
    pub const EFFECT_FADE_STEP: u32 = 0x2137;
    pub const EFFECTS_ACTOR_ID: u32 = 0x2138;
    pub const EFFECTS_EFFECT_ID: u32 = 0x2139;
    pub const EFFECT_STONE_ACTIVE: u32 = 0x213c;
    pub const WAIT_PARTY_DYING: u32 = 0x2144;
}

/// BattleEffectOverlay fields.
pub mod ov {
    pub const START: u32 = 0x0;
    pub const RELEASE: u32 = 0x4;
    pub const BEFORE_CAMERA: u32 = 0xc;
    pub const DRAW_PASS: u32 = 0x10;
    pub const SCRIPT: u32 = 0x1c;
}

/// SysVt fields (the CD driver, from GetCD()).
pub mod sysvt {
    pub const READ_FILE: u32 = 0x0;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

pub fn ms_get_eff_id(c: &mut Ctx, serial: i32, kind: i32, actor_id: i32) -> u32 {
    let actor = actor_id as u8 as u32;
    let kind = kind as u8 as u32;
    let serial = (serial & 0xfff) as u16 as u32;
    actor | (kind << 8) | (serial << 16)
}

pub fn ms_effect_env_init(c: &mut Ctx) {
    c.set_word(g_MsDebugEffectScript, 0);
}

pub fn ms_effect_env_free(c: &mut Ctx) {
    if c.word(g_MsDebugEffectScript) != 0 {
        let p = c.word(g_MsDebugEffectScript);
        call::<()>(c, F_user_free, &[p.into(), 5i32.into()]);
        c.set_word(g_MsDebugEffectScript, 0);
    }
}

pub fn ms_effect_weapon_init(c: &mut Ctx, a: u32, b: i32) {
    let bc = call::<u32>(c, F_MsGetChr, &[b.into()]);
    c.set_u8(bc + chr::WEAPON_EFFECT_ON, 1);
    call::<()>(c, F_op_et_weapon_init, &[a.into(), b.into()]);
}

pub fn ms_effect_weapon_free(c: &mut Ctx, id: i32) {
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if c.word(bc + chr::EFFECT_RESOURCE) != 0 {
        if c.i8(bc + chr::WEAPON_EFFECT_ON) != 0 {
            let res = c.word(bc + chr::EFFECT_RESOURCE);
            call::<()>(c, F_op_et_weapon_free, &[res.into()]);
            c.set_word(bc + chr::EFFECT_RESOURCE, 0);
            c.set_u8(bc + chr::WEAPON_EFFECT_ON, 0);
        }
    }
}

pub fn ms_effect_read_done(c: &mut Ctx, req: u32) {
    let id = c.u8(req + 0xc);
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(bc + chr::READ_PENDING, 0);
    c.set_u8(g_BtlEffectOverlayBusy, 0);
}

pub fn ms_effect_file_number(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let mut result: i32 = -1;
    if a < 0x400 {
        let b = b.wrapping_add(1);
        let entry = c.word(g_BtlEffectFiles).wrapping_add((a as u32).wrapping_mul(2));
        let start = c.u16(entry);
        let span = c.u16(entry + 2) as i32 - start as i32;
        if b < span {
            result = (start as i32).wrapping_add(b);
        }
    }
    result
}

pub fn ms_effect_start(c: &mut Ctx) {
    for i in 0..31i32 {
        let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let st = c.i8(bc + chr::EFFECT_STATE) as i32;
        // case 3 falls through into case 11 only when its state became 11.
        let st = if st == 3 {
            'case3: {
                if c.i8(bc + chr::READ_PENDING) == 0 {
                    let targets = c.int(bc + chr::TARGETS);
                    if call::<i32>(c, F_MsCheckStartEffect, &[i.into(), targets.into()]) == 0
                        && c.i8(btl + gstate::EFFECT_WAIT) == 0
                        && call::<i32>(c, F_SndIsReadStatus, &[]) == 0
                        && call::<i32>(c, F_SndGetStreamState, &[]) == 0
                        && call::<i32>(c, F_MsSystemMessageCheck, &[]) == 0
                        && c.i8(btl + gstate::HOLD_EFFECT_START) == 0
                    {
                        if c.i8(btl + gstate::CAMERA_STATE) != 0 && c.i8(btl + gstate::SYSTEM_REQUEST_IS_VOICE) == 1 {
                            break 'case3;
                        }
                        let next = call::<i32>(c, F_MsEffectLimitCheck, &[i.into(), bc.into()]);
                        c.set_u8(bc + chr::EFFECT_STATE, next as u8);
                        ms_effect_cam_regist(c, bc);
                    }
                }
            }
            if c.i8(bc + chr::EFFECT_STATE) == 11 { 11 } else { -1 }
        } else {
            st
        };
        match st {
            1 => {
                let mut ok: i32 = -1;
                match c.i8(bc + chr::ACTION_KIND) as i32 {
                    1 => {
                        if call::<i32>(c, F_MsCheckChrMotionAll, &[1i32.into()]) != 0 {
                            ok = 0;
                        } else {
                            call::<()>(c, F_MsExchangeParty, &[]);
                        }
                    }
                    2 | 3 => c.set_u8(btl + gstate::WAIT_PARTY_DYING, 1),
                    8 => {
                        if call::<i32>(c, F_MsCheckChrMotionAll, &[1i32.into()]) != 0 {
                            ok = 0;
                        } else {
                            call::<()>(c, F_MsSetLimitParty, &[i.into(), bc.into()]);
                        }
                    }
                    _ => {}
                }
                let ff4 = c.word(bc + chr::FF4) & 0xFFFF00;
                if ok != 0 && c.i8(bc + chr::ADJUST_POS) == 0 && ff4 == 0 {
                    call::<i32>(c, F_MsActionRequest, &[i.into(), 0xFFi32.into(), 7i32.into(), 0i32.into(), 2i32.into(), 0u32.into()]);
                    call::<i32>(c, F_MsSetVoiceCheck, &[i.into(), 9i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
                    let title = c.int(btl + gstate::EFFECT_TITLE);
                    call::<()>(c, F_MsMenuOpenTitleWindow, &[title.into(), 0x3Ci32.into()]);
                    c.set_u8(bc + chr::EFFECT_STATE, 2);
                    let k = c.u8(bc + chr::PRESENTATION);
                    c.set_u8(bc + chr::NEXT_MOTION, 0xFF);
                    if c.u8(bc + chr::FD3) != 0 {
                        call::<i32>(c, F_MsSetChrWeak, &[i.into(), 0i32.into()]);
                        let targets = c.int(bc + chr::TARGETS);
                        if (1i32 << i) != targets {
                            c.set_u8(bc + chr::WEAK_MOTION_OFF, 1);
                        }
                    }
                    if c.i8(bc + chr::SPECIAL_WEAPON_MOTION_PENDING) != 0 {
                        c.set_u8(bc + chr::SPECIAL_WEAPON_MOTION_PENDING, 0);
                        let w = call::<u32>(c, F_MsGetWeaponSpecial, &[i.into(), 0i32.into()]);
                        if w != 0 {
                            let wid = c.u8(w + chr::ID) as i32;
                            call::<i32>(c, F_MsSetMotion, &[wid.into(), 8i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
                        }
                    }
                    if k == 0xFF {
                        c.set_u8(bc + chr::EFFECT_STATE, 3);
                    } else {
                        call::<i32>(c, F_MsSetMotion, &[i.into(), (k as i32).into(), 1i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
                    }
                    if c.word(bc + chr::EFFECT_OVERLAY) != 0 {
                        let cam0 = c.u16(bc + chr::PRESENTATION + 4) as i32;
                        let arg0 = c.u16(bc + chr::PRESENTATION + 8) as i32;
                        call::<i32>(c, F_MsAtelRequestCamera, &[0i32.into(), i.into(), cam0.into(), arg0.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
                    }
                }
            }
            11 => {
                if c.word(bc + chr::EFFECT_OVERLAY) == 0 {
                    let mode = (c.u8(bc + chr::FD3) != 0) as i32;
                    ms_effect_end(c, bc, 0, mode, 0);
                    c.set_u8(bc + chr::EFFECT_STATE, 6);
                } else {
                    c.set_u8(bc + chr::EFFECT_STATE, 4);
                    c.set_u8(btl + gstate::EFFECT_ACTOR, i as u8);
                    let dbg = c.u8(btl + gstate::DEBUG_CAMERA_SLEEP_ON);
                    c.set_u8(btl + gstate::SAVED_CAMERA_SLEEP_ON, dbg);
                    c.set_u8(btl + gstate::DEBUG_CAMERA_SLEEP_ON, 0);
                    let fx = c.word(bc + chr::EFFECT_OVERLAY);
                    let serial = c.u16(bc + chr::MAGIC_EFFECT_SERIAL) as i32;
                    let eff_id = ms_get_eff_id(c, serial, 2, i);
                    let ser = c.u16(bc + chr::MAGIC_EFFECT_SERIAL);
                    c.set_u16(bc + chr::MAGIC_EFFECT_SERIAL, ser.wrapping_add(1));
                    let fd3 = c.u8(bc + chr::FD3) as i32;
                    call::<()>(c, F_MsSetChrMoveFlagAll, &[fd3.into()]);
                    call::<i32>(c, F_MsMagicEffectEnd, &[i.into()]);
                    call::<()>(c, F_FlushCache, &[0i32.into()]);
                    call::<()>(c, F_FlushCache, &[2i32.into()]);
                    let start = c.word(fx + ov::START);
                    call::<i32>(c, start, &[eff_id.into()]);
                    call::<()>(c, F_Sg_EffectRoutineEnable, &[1i32.into()]);
                }
            }
            12 => {
                if call::<i32>(c, F_MsEffectLimitSync, &[i.into()]) < 0 {
                    let fade = c.i8(btl + gstate::EFFECT_FADE_STEP) as i32;
                    if fade < 6 {
                        c.set_u8(btl + gstate::EFFECT_FADE_STEP, (fade + 1) as u8);
                    }
                    let fade = c.i8(btl + gstate::EFFECT_FADE_STEP) as i32;
                    let v = 0x80 - (fade << 3);
                    call::<()>(c, F_Sg_FilterSub, &[0i32.into(), 0i32.into(), 0i32.into(), v.into()]);
                } else {
                    c.set_u8(bc + chr::EFFECT_STATE, 13);
                }
            }
            13 => {
                let fade = c.i8(btl + gstate::EFFECT_FADE_STEP);
                if fade > 0 {
                    c.set_u8(btl + gstate::EFFECT_FADE_STEP, (fade - 1) as u8);
                    let fade = c.i8(btl + gstate::EFFECT_FADE_STEP) as i32;
                    let v = 0x80 - (fade << 3);
                    call::<()>(c, F_Sg_FilterSub, &[0i32.into(), 0i32.into(), 0i32.into(), v.into()]);
                } else {
                    call::<()>(c, F_Sg_FilterReset, &[]);
                    c.set_u8(bc + chr::EFFECT_STATE, 11);
                }
            }
            5 => ms_effect_reflect(c, i, bc),
            14 => {
                c.set_u8(bc + chr::EFFECT_STATE, 0);
                let read_id = c.int(btl + gstate::READ_EFFECT_ID);
                call::<i32>(c, F_MsEffectRead, &[i.into(), read_id.into()]);
            }
            15 => {
                if ms_effect_motion_done(c, i, bc) != 0 {
                    c.set_u8(bc + chr::EFFECT_STATE, 0);
                    ms_effect_back_to_idle(c, i, bc);
                }
            }
            7 | 8 => {
                if ms_effect_motion_done(c, i, bc) != 0 {
                    if c.i8(bc + chr::EFFECT_STATE) == 7 {
                        c.set_u8(bc + chr::EFFECT_STATE, 0);
                        c.set_u8(bc + chr::MOTION_SPEED_NORMAL_START, 1);
                    } else {
                        c.set_u8(bc + chr::EFFECT_STATE, 9);
                    }
                    ms_effect_back_to_idle(c, i, bc);
                }
            }
            9 => {
                let frames = c.u8(bc + chr::WEAPON_FADE_FRAMES);
                if frames != 0 {
                    c.set_u8(bc + chr::WEAPON_FADE_FRAMES, frames - 1);
                } else if c.i8(bc + chr::MOTION_PLAYING) == 0 {
                    let slot = c.u8(bc + chr::WEAPON_READ_SLOT) as i32;
                    let item = c.u16(bc + chr::WEAPON_READ_ITEM) as i32;
                    call::<()>(c, F_MsWeaponRead, &[i.into(), slot.into(), item.into()]);
                }
            }
            10 => {
                if c.i8(bc + chr::READ_PENDING) == 0 {
                    ms_effect_end(c, bc, 1, 1, 0);
                    c.set_u8(bc + chr::EFFECT_STATE, 6);
                }
            }
            _ => {}
        }
    }
}

pub fn ms_effect_motion_done(c: &mut Ctx, unused: i32, bc: u32) -> i32 {
    let _ = unused;
    let mut r = 1;
    let id = c.u8(bc + chr::CURRENT_MOTION) as i32;
    if c.i8(bc + chr::ADJUST_POS) != 0 || c.i8(bc + chr::DYING) != 0 {
        r = 0;
    } else if id == call::<i32>(c, F_ms_motion_trans, &[bc.into(), 12i32.into()])
        || id == call::<i32>(c, F_ms_motion_trans, &[bc.into(), 13i32.into()])
        || id == call::<i32>(c, F_ms_motion_trans, &[bc.into(), 2i32.into()])
        || id == call::<i32>(c, F_ms_motion_trans, &[bc.into(), 3i32.into()])
        || id == call::<i32>(c, F_ms_motion_trans, &[bc.into(), 4i32.into()])
        || id == call::<i32>(c, F_ms_motion_trans, &[bc.into(), 5i32.into()])
    {
        r = 0;
    }
    r
}

pub fn ms_effect_back_to_idle(c: &mut Ctx, a: i32, bc: u32) {
    call::<i32>(c, F_MsActionRequest, &[a.into(), 0xFFi32.into(), 7i32.into(), 0i32.into(), 2i32.into(), 0u32.into()]);
    call::<()>(c, F_MsPopBtlPos, &[bc.into()]);
    let parsed = c.int(g_BtlParsedCommand);
    call::<()>(c, F_MsMenuOpenTitleWindow, &[parsed.into(), 0x3Ci32.into()]);
    let k = c.u8(bc + chr::PRESENTATION);
    c.set_u8(bc + chr::NEXT_MOTION, 0xFF);
    call::<i32>(c, F_MsSetMotion, &[a.into(), (k as i32).into(), 1i32.into(), 1i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
    let cmd = c.u16(bc + chr::CURRENT_COMMAND_ID) as i32;
    let cam0 = c.u16(bc + chr::PRESENTATION + 4) as i32;
    let arg0 = c.u16(bc + chr::PRESENTATION + 8) as i32;
    call::<i32>(c, F_MsAtelRequestMagicCamera, &[0i32.into(), a.into(), cmd.into(), cam0.into(), arg0.into(), 1i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
}

pub fn ms_effect_process(c: &mut Ctx, mode: i32) {
    match mode {
        EFFECT_BEFORE_CAMERA => {
            let f = c.word(g_OpusCallbacks + ov::BEFORE_CAMERA);
            call::<()>(c, f, &[0i32.into()]);
        }
        EFFECT_DRAW_PASS => {
            let f = c.word(g_OpusCallbacks + ov::DRAW_PASS);
            call::<()>(c, f, &[0i32.into()]);
        }
        _ => {}
    }
    let top = call::<u32>(c, F_MsGetChrTop, &[]);
    if top != 0 {
        for i in 0..0x1Fi32 {
            let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
            let st = c.u8(bc + chr::EFFECT_STATE);
            if st == 4 || st == 5 {
                let obj = c.word(bc + chr::EFFECT_OVERLAY);
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                if mode != EFFECT_BEFORE_CAMERA {
                    if mode == EFFECT_DRAW_PASS {
                        let f = c.word(obj + ov::DRAW_PASS);
                        call::<()>(c, f, &[0i32.into()]);
                    }
                } else {
                    let f = c.word(obj + ov::BEFORE_CAMERA);
                    call::<()>(c, f, &[0i32.into()]);
                }
            }
        }
    }
    let es = c.u8(g_MsEventEffectState);
    if es == 4 || es == 5 {
        let obj = c.word(g_MsEventEffectOverlay);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        if mode != EFFECT_BEFORE_CAMERA {
            if mode == EFFECT_DRAW_PASS {
                let f = c.word(obj + ov::DRAW_PASS);
                call::<()>(c, f, &[0i32.into()]);
            }
        } else {
            let f = c.word(obj + ov::BEFORE_CAMERA);
            call::<()>(c, f, &[0i32.into()]);
        }
    }
}

pub fn ms_effect_free(c: &mut Ctx, id: i32) {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.i8(bc + chr::EFFECT_STATE) == 6 {
            c.set_u8(btl + gstate::EFFECT_ACTOR, 0xFF);
            c.set_int(btl + gstate::READ_EFFECT_ID, -1);
            if c.i8(bc + chr::MAGIC_CAMERA_STATE) == 2 {
                call::<i32>(c, F_MsAtelRequestCancel, &[2i32.into(), 0i32.into(), 0i32.into()]);
                call::<i32>(c, F_MsAtelRequestCancel, &[2i32.into(), 0i32.into(), 1i32.into()]);
                call::<i32>(c, F_MsAtelRequestCancel, &[2i32.into(), 0i32.into(), 2i32.into()]);
                c.set_u8(bc + chr::MAGIC_CAMERA_STATE, 0);
            }
            call::<()>(c, F_MsAtelCamFree, &[]);
            if c.word(g_MsDebugEffectScript) != 0 {
                let p = c.word(g_MsDebugEffectScript);
                call::<()>(c, F_user_free, &[p.into(), 5i32.into()]);
                c.set_word(g_MsDebugEffectScript, 0);
            }
            if c.word(bc + chr::EFFECT_OVERLAY) != 0 {
                let saved = c.u8(btl + gstate::SAVED_CAMERA_SLEEP_ON);
                c.set_u8(btl + gstate::DEBUG_CAMERA_SLEEP_ON, saved);
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                let fx = c.word(bc + chr::EFFECT_OVERLAY);
                let release = c.word(fx + ov::RELEASE);
                call::<i32>(c, release, &[0i32.into()]);
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                call::<()>(c, F_op_ovl_effect_free, &[]);
                call::<()>(c, F_SndStopBattleStream, &[]);
                c.set_word(bc + chr::EFFECT_OVERLAY, 0);
            }
            c.set_u8(bc + chr::EFFECT_STATE, 0);
        }
    }
}

pub fn ms_effect_cam_regist(c: &mut Ctx, o: u32) {
    let p = c.word(o + chr::EFFECT_OVERLAY);
    if c.word(g_MsDebugEffectScript) != 0 {
        let script = c.word(g_MsDebugEffectScript);
        call::<i32>(c, F_MsAtelCamRegist, &[script.into()]);
    } else if p != 0 && c.word(p + ov::SCRIPT) != 0 {
        let script = c.word(p + ov::SCRIPT);
        call::<i32>(c, F_MsAtelCamRegist, &[script.into()]);
    }
}

pub fn ms_effect_camera_end2(c: &mut Ctx, a: i32, bc: u32) {
    if c.word(bc + chr::EFFECT_OVERLAY) != 0 {
        let cmd = c.u16(bc + chr::CURRENT_COMMAND_ID) as i32;
        let cam1 = c.u16(bc + chr::PRESENTATION + 6) as i32;
        let arg1 = c.u16(bc + chr::PRESENTATION + 10) as i32;
        let r = call::<i32>(c, F_MsAtelRequestMagicCamera, &[0i32.into(), a.into(), cmd.into(), cam1.into(), arg1.into(), 1i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
        c.set_u8(bc + chr::MAGIC_CAMERA_STATE, r as u8);
    }
    ms_effect_camera_call(c, -1, 1);
}

pub fn ms_effect_reflect(c: &mut Ctx, id: i32, bc: u32) {
    if c.i8(bc + chr::REFLECT_DONE) == 0 {
        let cmd = call::<u32>(c, F_MsGetChrCommand, &[id.into()]);
        let index = c.u8(cmd + 2) as u32;
        let mask = c.int(cmd + 8 + index * 16 + 12);
        let mut flag = 0;
        if c.i8(bc + chr::MOTION_PLAYING) == 0 || c.u8(bc + chr::MOTION_SIGNAL_COUNT) != 0 {
            flag = 1;
        }
        if flag != 0 {
            if mask != 0 {
                match c.u8(cmd + 5) {
                    0 => {
                        for i in 0..0x1Fi32 {
                            if ((mask >> i) & 1) != 0 {
                                let t = call::<u32>(c, F_MsGetChr, &[i.into()]);
                                call::<i32>(c, F_msResetHeadTarget, &[t.into()]);
                                call::<i32>(c, F_MsLimitTypeStatusCheck, &[id.into(), bc.into(), i.into(), t.into(), 0i32.into(), 2i32.into()]);
                                call::<i32>(c, F_MsStatusEffectReflect, &[i.into()]);
                                call::<u32>(c, F_MsRegSEplay2, &[i.into(), 0x3Bu32.into()]);
                            }
                        }
                        c.set_u8(cmd + 5, 1);
                    }
                    1 => {
                        let mut count = 0;
                        for i in 0..0x1Fi32 {
                            if ((mask >> i) & 1) != 0 {
                                let t = call::<u32>(c, F_MsGetChr, &[i.into()]);
                                if c.int(t + chr::REFLECT_EFFECT_KEY) != 0 {
                                    count += 1;
                                }
                            }
                        }
                        if count == 0 {
                            c.set_u8(cmd + 5, 2);
                            c.set_u8(bc + chr::REFLECT_DONE, 1);
                            if c.u8(bc + chr::DEFER_EFFECT_CAMERA) == 0 {
                                ms_effect_camera_end2(c, id, bc);
                            }
                        }
                    }
                    _ => {}
                }
            } else {
                c.set_u8(bc + chr::REFLECT_DONE, 1);
                if c.u8(bc + chr::DEFER_EFFECT_CAMERA) == 0 {
                    ms_effect_camera_end2(c, id, bc);
                }
            }
        }
    }
}

pub fn ms_effect_motion_level(c: &mut Ctx, arg: i32) -> i32 {
    let mut r = 0;
    let id = ((arg >> 0) & 0xff) as u32;
    let kind = ((arg >> 8) & 0xff) as u32;
    match kind {
        0x80 => r = 1,
        2 | 4 | 7 => {
            let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
            r = c.i8(bc + chr::REFLECT_DONE) as i32;
        }
        _ => {}
    }
    r
}

pub fn ms_effect_end(c: &mut Ctx, bc: u32, target: i32, mode: i32, flag: i32) {
    let id = c.u8(bc + chr::ID) as i32;
    call::<()>(c, F_MsPopBtlPos, &[bc.into()]);
    let command = c.u8(bc + chr::PRESENTATION + 1);
    c.set_u8(bc + chr::MOTION_SPEED_NORMAL_START, flag as u8);
    if mode == 1 {
        if command != 0xFF {
            call::<i32>(c, F_MsSetMotion, &[id.into(), (command as i32).into(), 1i32.into(), target.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
        }
    } else {
        call::<i32>(c, F_MsSetMotion, &[id.into(), 0x33i32.into(), 1i32.into(), target.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
    }
    ms_effect_reflect(c, id, bc);
    if c.u8(bc + chr::FD3) == 0 {
        c.set_u8(bc + chr::FD4, 1);
    }
    if c.u8(bc + chr::DEFER_EFFECT_CAMERA) != 0 {
        ms_effect_camera_end2(c, id, bc);
    }
    let sound = c.u16(bc + chr::MAGIC_SOUND) as u32;
    call::<i32>(c, F_MsRegSEfade, &[id.into(), sound.into(), 0x14i32.into()]);
}

pub fn ms_effect_ready(c: &mut Ctx, arg: i32, v: i32) {
    let id = ((arg >> 0) & 0xff) as u32;
    let kind = ((arg >> 8) & 0xff) as u32;
    match kind {
        2 => {
            let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
            if c.i8(bc + chr::EFFECT_STATE) == 4 {
                let target = (c.u8(bc + chr::FD3) == 0) as i32;
                ms_effect_end(c, bc, target, v, 0);
                ms_effect_camera_call(c, arg, 0);
                c.set_u8(bc + chr::EFFECT_STATE, 5);
            }
        }
        4 | 7 => {}
        0x80 => {
            if c.i8(g_MsEventEffectState) == 4 {
                c.set_u8(g_MsEventEffectState, 5);
            }
        }
        _ => {}
    }
}

pub fn ms_effect_play_end_motion(c: &mut Ctx, arg: i32) {
    let id = ((arg >> 0) & 0xff) as u32;
    let kind = ((arg >> 8) & 0xff) as u32;
    if kind == 2 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + chr::MOTION_SPEED_NORMAL_START, 0);
        let k = c.u8(bc + chr::PRESENTATION + 1);
        ms_effect_reset_motion_disable(c, bc);
        if k != 0xFF {
            let s = c.u8(bc + chr::DIRECTION_FIX_FLAG);
            c.set_u8(bc + chr::DIRECTION_FIX_FLAG, 1);
            call::<i32>(c, F_MsSetMotion, &[(id as i32).into(), (k as i32).into(), 1i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
            c.set_u8(bc + chr::DIRECTION_FIX_FLAG, s);
        }
    }
}

pub fn ms_effect_terminate(c: &mut Ctx, arg: i32) {
    let id = ((arg >> 0) & 0xff) as u32;
    let kind = ((arg >> 8) & 0xff) as u32;
    let top = call::<u32>(c, F_MsGetChrTop, &[]);
    let bc = if top != 0 { call::<u32>(c, F_MsGetChr, &[id.into()]) } else { 0 };
    match kind {
        2 => {
            if c.i8(bc + chr::EFFECT_STATE) != 5 {
                call::<()>(c, F_MsBattleError, &[g_MsEffectNotReadyErrMsg.into()]);
            } else {
                c.set_u8(bc + chr::EFFECT_STATE, 6);
            }
        }
        0x80 => c.set_u8(g_MsEventEffectState, 6),
        4 => {
            if c.u8(bc + chr::DEATH_EFFECT_ACTIVE) != 0 && c.i8(bc + chr::DYING) != 0 {
                c.set_u8(bc + chr::DEATH_EFFECT_ACTIVE, 0);
                c.set_u8(bc + chr::DYING, 0);
            }
        }
        7 => {
            let n = c.u8(bc + chr::NORMAL_EFFECT_COUNT);
            if n != 0 {
                c.set_u8(bc + chr::NORMAL_EFFECT_COUNT, n - 1);
            }
        }
        8 => {
            let n = c.u8(bc + chr::HIT_EFFECT_COUNT);
            if n != 0 {
                c.set_u8(bc + chr::HIT_EFFECT_COUNT, n - 1);
            }
        }
        9 => {
            if arg == c.int(bc + chr::REFLECT_EFFECT_KEY) {
                c.set_int(bc + chr::REFLECT_EFFECT_KEY, 0);
            }
        }
        10 => {
            if c.int(btl + gstate::ENCOUNT_EFFECT_KEY) != 0 {
                c.set_int(btl + gstate::ENCOUNT_EFFECT_KEY, 0);
            }
        }
        14 => {
            let n = c.int(btl + gstate::NEXT_EFFECT_COUNT);
            if n != 0 {
                c.set_int(btl + gstate::NEXT_EFFECT_COUNT, n.wrapping_sub(1));
            }
        }
        15 => {
            if c.u8(bc + chr::DEATH_EFFECT_ACTIVE) != 0 && c.i8(bc + chr::DYING) != 0 {
                let stone = c.i8(btl + gstate::EFFECT_STONE_ACTIVE);
                if stone != 0 {
                    c.set_u8(btl + gstate::EFFECT_STONE_ACTIVE, stone.wrapping_sub(1) as u8);
                }
                c.set_u8(bc + chr::DEATH_EFFECT_ACTIVE, 0);
                c.set_u8(bc + chr::STONE_EFFECT_DONE, 1);
                c.set_u8(bc + chr::DYING, 0);
            }
        }
        _ => {}
    }
    if c.i8(btl + gstate::EFFECT_CAMERA_ON) != 0 && c.int(btl + gstate::EFFECT_CAMERA_KEY) == arg {
        c.set_u8(btl + gstate::EFFECT_CAMERA_ON, 0);
    }
}

pub fn ms_effect_check(c: &mut Ctx) -> i32 {
    let mut n = 0;
    for i in 0..0x1Fi32 {
        let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.i8(bc + chr::EFFECT_STATE) != 0 {
            n += 1;
        }
    }
    n
}

pub fn ms_get_eff2_chr(c: &mut Ctx, x_arg: i32) -> i32 {
    (x_arg as u8) as i32
}

pub fn ms_effect_set_motion(c: &mut Ctx, id: i32, b: i32) -> i32 {
    let mut res = 0;
    let id = id & 0xff;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let chr_p = c.word(bc + chr::CHR);
    if chr_p != 0 && c.i8(bc + chr::MOTION_READY) != 0 && c.i8(bc + chr::CONDITION_STONE) == 0 {
        let flag = b & 0x8000;
        let b = b & (0xFFFF_7FFFu32 as i32);
        c.set_u8(bc + chr::WEAK_MOTION, 0);
        c.set_u8(bc + chr::MOTION_DISABLED, 1);
        c.set_u8(bc + chr::MOTION_PLAYING, 1);
        c.set_u8(bc + chr::HEIGHT_ON, 0);
        c.set_u8(bc + chr::ATTACK_RETURN_FLAG, 0);
        c.set_u8(bc + chr::WAIT_MOTION_FLAG, 0);
        c.set_u8(bc + chr::MOTION_SIGNAL_COUNT, 0);
        if c.u8(bc + chr::EFFECT_MOTION_SPEED_ON) == 0 {
            let speed = c.u16(bc + chr::MOTION_SPEED) as i32;
            ms_effect_set_speed(c, id, speed);
        }
        call::<()>(c, F_Ch_ResetMotion, &[chr_p.into()]);
        let sys = c.i8(bc + chr::SYSTEM_MOTION_TYPE) as i32;
        call::<()>(c, F_Ch_SetSysMotion, &[chr_p.into(), sys.into(), b.into()]);
        if flag != 0 {
            call::<()>(c, F_Ch_MotionSetNextHokan, &[chr_p.into(), 0i32.into()]);
            call::<()>(c, F_Ch_MotionSetHokan, &[chr_p.into(), 0i32.into()]);
        } else {
            if (c.word(bc + chr::FLAGS) & 0x80) == 0 {
                call::<()>(c, F_Ch_MotionSetNextHokan, &[chr_p.into(), 0i32.into()]);
            }
            let cur = c.u8(bc + chr::CURRENT_MOTION) as i32;
            let frame = call::<i32>(c, F_MsMotBinFrame, &[id.into(), bc.into(), b.into(), cur.into()]);
            call::<()>(c, F_Ch_MotionSetHokan, &[chr_p.into(), frame.into()]);
        }
        c.set_u8(bc + chr::CURRENT_MOTION, b as u8);
        res = call::<i32>(c, F_Ch_GetSeqFrame, &[chr_p.into()]);
        if res <= 0 {
            c.set_u8(bc + chr::FF4, 1);
        } else {
            c.set_u8(bc + chr::FF4, 0);
        }
    }
    res
}

pub fn ms_effect_check_motion(c: &mut Ctx, arg: i32) -> i32 {
    let id = (arg as u8) as u32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if c.word(bc + chr::CHR) == 0 || c.u16(bc + chr::MOTION_SPEED_NORMAL) == 0 {
        return -1;
    }
    let chr_p = c.word(bc + chr::CHR);
    if (call::<i32>(c, F_Ch_GetWaitMotion, &[chr_p.into()]) as i8) != 0 {
        let cur = c.u8(bc + chr::CURRENT_MOTION);
        c.set_u8(btl + gstate::EFFECTS_ACTOR_ID, id as u8);
        c.set_u8(btl + gstate::EFFECTS_EFFECT_ID, cur);
        return 0;
    }
    -1
}

pub fn ms_effect_check_motion2(c: &mut Ctx, arg: i32) -> i32 {
    let id = (arg as u8) as u32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if c.word(bc + chr::CHR) == 0 || c.u16(bc + chr::MOTION_SPEED_NORMAL) == 0 {
        return -1;
    }
    let chr_p = c.word(bc + chr::CHR);
    if (call::<i32>(c, F_Ch_GetWaitMotion, &[chr_p.into()]) as i8) == 0 {
        return -1;
    }
    if c.i8(bc + chr::FF4) != 0 {
        return -1;
    }
    let cur = c.u8(bc + chr::CURRENT_MOTION);
    c.set_u8(btl + gstate::EFFECTS_ACTOR_ID, id as u8);
    c.set_u8(btl + gstate::EFFECTS_EFFECT_ID, cur);
    0
}

pub fn ms_effect_reset_motion_disable(c: &mut Ctx, bc: u32) -> i32 {
    if c.i8(bc + chr::MOTION_DISABLED) != 0 {
        c.set_u8(bc + chr::NEXT_MOTION, 0xFF);
        c.set_u8(bc + chr::MOTION_DISABLED, 0);
        let flags = c.u8(bc + chr::DAMAGE_FLAGS) & 0xFD;
        c.set_u8(bc + chr::DAMAGE_FLAGS, flags);
        c.set_u8(bc + chr::FAB2, 0);
        call::<()>(c, F_MsTerminateMotion, &[bc.into()]);
        1
    } else {
        0
    }
}

pub fn ms_effect_end_motion(c: &mut Ctx, id: i32, a: i32) {
    let ch = id & 0xff;
    let bc = call::<u32>(c, F_MsGetChr, &[ch.into()]);
    if ms_effect_reset_motion_disable(c, bc) != 0 {
        if a != 3 {
            call::<i32>(c, F_MsSetChrMoveFlag, &[ch.into(), 0i32.into()]);
        }
        let mut run = 0;
        let mut arg = 0;
        match a {
            5 => {
                run = 1;
                c.set_u8(bc + chr::WEAK_MOTION, 3);
            }
            4 => {
                let summon = call::<i32>(c, F_MsGetRamChrSummon, &[ch.into()]);
                if summon != 0 {
                    c.set_u8(bc + chr::WEAK_MOTION, 1);
                } else {
                    c.set_u8(bc + chr::WEAK_MOTION, 2);
                }
                run = 1;
            }
            0 | 3 => run = 1,
            1 | 6 => {
                c.set_u8(bc + chr::F109, a as u8);
                c.set_u8(bc + chr::DIRECTION_CHANGE_FLAG, 0);
            }
            _ => {}
        }
        c.set_u8(bc + chr::WEAK_MOTION_OFF, 0);
        if c.i8(bc + chr::DYING) != 0 {
            run = 1;
            arg = 8;
        }
        call::<i32>(c, F_MsSetChrWeak, &[ch.into(), (-1i32).into()]);
        if run != 0 {
            call::<i32>(c, F_MsSetMotion, &[ch.into(), arg.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
        }
    }
}

pub fn ms_effect_set_speed(c: &mut Ctx, id: i32, v: i32) {
    let bc = call::<u32>(c, F_MsGetChr, &[(id as u8).into()]);
    if v < 0 {
        c.set_u8(bc + chr::EFFECT_MOTION_SPEED_ON, 0);
    } else {
        c.set_u16(bc + chr::EFFECT_MOTION_SPEED, v as u16);
        c.set_u8(bc + chr::EFFECT_MOTION_SPEED_ON, 1);
    }
    call::<i32>(c, F_MsCalcMotionSpeed, &[bc.into()]);
}

pub fn ms_reset_bind_effect(c: &mut Ctx, id: i32) {
    let bc = call::<u32>(c, F_MsGetChr, &[(id as u8).into()]);
    let p = c.word(bc + chr::CHR);
    if p != 0 {
        c.set_u8(bc + chr::BIND_EFFECT_ACTIVE, 0);
        call::<()>(c, F_Ch_EffectSetEffectLevel, &[p.into(), 0i32.into()]);
        call::<()>(c, F_op_et_bindeff_off_signal, &[p.into()]);
    }
}

pub fn ms_reset_after_image(c: &mut Ctx, p: u32) {
    if c.int(p + chr::AFTERIMAGE_ID) != 0 {
        let id = c.int(p + chr::AFTERIMAGE_ID);
        call::<()>(c, F_op_et_weapon_afterimage_fade, &[id.into()]);
        c.set_int(p + chr::AFTERIMAGE_ID, 0);
    }
}

pub fn ms_effect_set_motion_flag(c: &mut Ctx, arg: i32) {
    let id = (arg as u8) as i32;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + chr::MOTION_DISABLED, 1);
        c.set_u8(bc + chr::CURRENT_MOTION, 0xFF);
    }
}

pub fn ms_set_chr_move_flag_all(c: &mut Ctx, flag: i32) {
    for i in 0..0x1Fi32 {
        let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        c.set_u8(bc + chr::MOVE_FLAG, flag as u8);
        c.set_u8(bc + chr::EFFECT_MOTION_SPEED_ON, 0);
        call::<i32>(c, F_MsSetChrSpecular, &[i.into(), 0.0f32.into(), 0x1Ei32.into()]);
        if flag != 0 {
            call::<u32>(c, F_msSetChrBodyHit, &[bc.into(), 2i32.into(), 0i32.into()]);
        }
    }
}

pub fn ms_effect_wait_flag(c: &mut Ctx, flag: i32) {
    c.set_u8(g_BtlEffectWaitFlag, (flag & 1) as u8);
}

pub fn ms_event_effect_init(c: &mut Ctx) {
    c.set_u8(g_MsEventEffectState, 0);
    c.set_word(g_MsEventEffectOverlay, 0);
    c.set_int(g_MsEventEffectId, 0);
}

pub fn ms_event_effect_read_done(c: &mut Ctx, req: u32) {
    let _ = req;
    if c.word(g_MsEventEffectOverlay) != 0 && c.i8(g_MsEventEffectState) == 1 {
        c.set_u8(g_MsEventEffectState, 3);
    }
}

pub fn ms_event_effect_read(c: &mut Ctx, a: i32) -> i32 {
    let mut a = a;
    if c.i8(g_MsEventEffectState) == 0 {
        c.set_int(btl + gstate::LAST_MAGIC2, a);
        if c.i8(btl + gstate::FORCE_EVENT_EFFECT_ZERO) != 0 {
            a = 0;
        }
        let cd = call::<u32>(c, F_GetCD, &[]);
        let f10 = c.word(cd + sysvt::F10);
        call::<i32>(c, f10, &[0x11i32.into()]);
        a = ms_effect_file_number(c, a, -1);
        let cd = call::<u32>(c, F_GetCD, &[]);
        let f14 = c.word(cd + sysvt::F14);
        if call::<i32>(c, f14, &[a.into()]) > 0 {
            c.set_u8(g_MsEventEffectState, 1);
            c.set_word(g_MsEventEffectOverlay, 0x01B00000);
            call::<()>(c, F_op_ovl_effect_init, &[]);
            let cd = call::<u32>(c, F_GetCD, &[]);
            let read_file = c.word(cd + sysvt::READ_FILE);
            call::<i32>(c, read_file, &[a.into(), 0x01B00000u32.into(), F_MsEventEffectReadDone.into(), 0u32.into()]);
        }
    } else {
        call::<()>(c, F_MsBattleError, &[g_MsEffectReadErrMsg.into()]);
    }
    c.i8(g_MsEventEffectState) as i32
}

pub fn ms_event_effect_process(c: &mut Ctx) {
    if c.i8(g_MsEventEffectState) == 6 && c.word(g_MsEventEffectOverlay) != 0 {
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let overlay = c.word(g_MsEventEffectOverlay);
        let release = c.word(overlay + ov::RELEASE);
        call::<i32>(c, release, &[0i32.into()]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<()>(c, F_MsEffectCameraEnd, &[1i32.into()]);
        call::<()>(c, F_op_ovl_effect_free, &[]);
        c.set_u8(g_MsEventEffectState, 0);
        c.set_word(g_MsEventEffectOverlay, 0);
        let fps = c.i8(g_BtlKeepFps) as i32;
        call::<i32>(c, F_Sg_SetKeepFps, &[fps.into()]);
    }
}

pub fn ms_event_effect_free(c: &mut Ctx) -> i32 {
    if c.i8(g_MsEventEffectState) != 0 {
        let id = c.int(g_MsEventEffectId);
        call::<()>(c, F_yiAssert, &[1i32.into(), g_MsEventEffectSyncAssertName.into(), g_MsEventEffectIdFmt.into(), id.into()]);
        c.set_u8(g_MsEventEffectState, 6);
        ms_event_effect_process(c);
        return 1;
    }
    0
}

pub fn ms_event_effect_get_stat(c: &mut Ctx) -> i8 {
    c.i8(g_MsEventEffectState)
}

pub fn ms_event_effect_start(c: &mut Ctx, a: i32) -> i32 {
    if c.i8(g_MsEventEffectState) == 3 {
        let kept = call::<i32>(c, F_Sg_SetKeepFps, &[0i32.into()]);
        c.set_u8(g_BtlKeepFps, kept as u8);
        let counter = c.int(g_MsEventEffectCounter);
        let id = ms_get_eff_id(c, counter, 0x80, a);
        c.set_word(g_MsEventEffectId, id);
        c.set_u8(g_MsEventEffectState, 4);
        let cb = c.word(g_MsEventEffectOverlay);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<()>(c, F_FlushCache, &[2i32.into()]);
        let start = c.word(cb + ov::START);
        call::<i32>(c, start, &[id.into()]);
        let counter = c.int(g_MsEventEffectCounter);
        c.set_int(g_MsEventEffectCounter, counter.wrapping_add(1));
    }
    c.i8(g_MsEventEffectState) as i32
}

pub fn ms_effect_camera_call(c: &mut Ctx, v: i32, b: i32) {
    if v >= 0 {
        c.set_int(btl + gstate::EFFECT_CAMERA_KEY, v);
    }
    c.set_u8(btl + gstate::EFFECT_CAMERA_ON, b as u8);
}

game! {
    F_MsGetEffID => ms_get_eff_id(i32, i32, i32) -> u32;
    F_MsEffectEnvInit => ms_effect_env_init();
    F_MsEffectEnvFree => ms_effect_env_free();
    F_MsEffectWeaponInit => ms_effect_weapon_init(u32, i32);
    F_MsEffectWeaponFree => ms_effect_weapon_free(i32);
    F_MsEffectReadDone => ms_effect_read_done(u32);
    F_MsEffectFileNumber => ms_effect_file_number(i32, i32) -> i32;
    F_MsEffectStart => ms_effect_start();
    F_MsEffectMotionDone => ms_effect_motion_done(i32, u32) -> i32;
    F_MsEffectBackToIdle => ms_effect_back_to_idle(i32, u32);
    F_MsEffectProcess => ms_effect_process(i32);
    F_MsEffectFree => ms_effect_free(i32);
    F_MsEffectCamRegist => ms_effect_cam_regist(u32);
    F_MsEffectCameraEnd2 => ms_effect_camera_end2(i32, u32);
    F_MsEffectReflect => ms_effect_reflect(i32, u32);
    F_MsEffectMotionLevel => ms_effect_motion_level(i32) -> i32;
    F_MsEffectEnd => ms_effect_end(u32, i32, i32, i32);
    F_MsEffectReady => ms_effect_ready(i32, i32);
    F_MsEffectPlayEndMotion => ms_effect_play_end_motion(i32);
    F_MsEffectTerminate => ms_effect_terminate(i32);
    F_MsEffectCheck => ms_effect_check() -> i32;
    F_MsGetEff2Chr => ms_get_eff2_chr(i32) -> i32;
    F_MsEffectSetMotion => ms_effect_set_motion(i32, i32) -> i32;
    F_MsEffectCheckMotion => ms_effect_check_motion(i32) -> i32;
    F_MsEffectCheckMotion2 => ms_effect_check_motion2(i32) -> i32;
    F_MsEffectResetMotionDisable => ms_effect_reset_motion_disable(u32) -> i32;
    F_MsEffectEndMotion => ms_effect_end_motion(i32, i32);
    F_MsEffectSetSpeed => ms_effect_set_speed(i32, i32);
    F_MsResetBindEffect => ms_reset_bind_effect(i32);
    F_MsResetAfterImage => ms_reset_after_image(u32);
    F_MsEffectSetMotionFlag => ms_effect_set_motion_flag(i32);
    F_MsSetChrMoveFlagAll => ms_set_chr_move_flag_all(i32);
    F_MsEffectWaitFlag => ms_effect_wait_flag(i32);
    F_MsEventEffectInit => ms_event_effect_init();
    F_MsEventEffectReadDone => ms_event_effect_read_done(u32);
    F_MsEventEffectRead => ms_event_effect_read(i32) -> i32;
    F_MsEventEffectProcess => ms_event_effect_process();
    F_MsEventEffectFree => ms_event_effect_free() -> i32;
    F_MsEventEffectGetStat => ms_event_effect_get_stat() -> i8;
    F_MsEventEffectStart => ms_event_effect_start(i32) -> i32;
    F_MsEffectCameraCall => ms_effect_camera_call(i32, i32);
}
