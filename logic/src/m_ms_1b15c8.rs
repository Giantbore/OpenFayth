//! Script actor registry and request handling of the battle: registers the Atel scripts, finds the targets of requests, runs and cancels them, and sets up the camera and system requests.
use crate::prelude::*;

mod registry {
    pub const COUNT: u32 = 0x0;
    pub const ACTOR_WORK: u32 = 0x4;
    pub const ACTOR_BYTES: u32 = 0x8;
    pub const LOCAL_WORK: u32 = 0xc;
    pub const LOCAL_BYTES: u32 = 0x10;
    pub const SCRIPTS: u32 = 0x14;
    pub const SCRIPT_FLAGS: u32 = 0x34;
    pub const SIZE: u32 = 0x54;
}
mod candidate {
    pub const CONTROLLER: u32 = 0x0;
    pub const SOURCE: u32 = 0x2;
    pub const TAG: u32 = 0x4;
    pub const INDEX: u32 = 0x6;
    pub const SIZE: u32 = 0x8;
}
mod target {
    pub const ACTOR: u32 = 0x0;
}
mod bank {
    pub const ACTOR_COUNT: u32 = 0x0;
    pub const REQUESTS: u32 = 0x10;
    pub const SCENE: u32 = 0x1c;
    pub const SIZE: u32 = 0x20;
}
mod game_state {
    pub const CAMERA_STATE: u32 = 0x14;
    pub const SCENE_BANKS: u32 = 0xb4;
    pub const CAMERA_REQUESTS_OFF: u32 = 0x2e;
    pub const UNDERWATER: u32 = 0x20fe;
    pub const EFFECT_CAMERA_ON: u32 = 0x2107;
}
mod scene_config {
    pub const FLAGS: u32 = 0x0;
}
mod btl_chr {
    pub const FILE_BUFFER: u32 = 0x48;
    pub const SCRIPT_BIN: u32 = 0xab5;
    pub const SCRIPT_ACTOR_COUNT: u32 = 0xab6;
    pub const REQUESTS: u32 = 0xc3c;
}
mod signal {
    pub const SENDER: u32 = 0x0;
    pub const RECEIVER: u32 = 0x4;
    pub const KIND: u32 = 0x8;
    pub const LEVEL: u32 = 0xc;
    pub const ENTRY: u32 = 0x10;
    pub const CONTROLLER: u32 = 0x14;
    pub const BIN: u32 = 0x18;
    pub const INDEX: u32 = 0x1c;
    pub const SIZE: u32 = 0x20;
}
mod effect_script {
    pub const SCRIPT_OFFSET: u32 = 0x4;
    pub const REQUEST_TABLE_OFFSET: u32 = 0x8;
}

/// Address of the battle scene bank `b` (`btl.sceneBanks[b]`).
fn bank(b: u32) -> u32 {
    btl + game_state::SCENE_BANKS + b.wrapping_mul(bank::SIZE)
}

/// `MsAtelFindTarget` with its `int *out` in memory: `val` is read before and written after the call.
fn find_target(c: &mut Ctx, table: u32, idx: i32, val: &mut i32) -> u32 {
    with_stack(c, 4, |c, out| {
        c.set_int(out, *val);
        let r: u32 = call(c, F_MsAtelFindTarget, &[table.into(), idx.into(), out.into()]);
        *val = c.int(out);
        r
    })
}

/// `MsAtelGetHandler` with its `int off` local: returns the target and the offset.
fn handler_and_offset(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32) -> (u32, i32) {
    with_stack(c, 4, |c, off| {
        let p = ms_atel_get_handler(c, ctrl, sub, tag, off);
        (p, c.int(off))
    })
}

fn decode_signals(c: &mut Ctx, n: i32) {
    for i in 0..n {
        call::<()>(c, F_AtelDecodeSignal, &[i.into(), (-1i32).into()]);
    }
}

fn decode_commands(c: &mut Ctx, n: i32) {
    for i in 0..n {
        call::<i32>(c, F_AtelDecodeCommand, &[i.into(), 0i32.into()]);
    }
}

fn set_handler_id(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32, value: i32) {
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        let adrs = call::<u32>(c, F_AtelGetBattleIdAdrs, &[id.into()]);
        c.set_u8(adrs, value as u8);
    }
}

pub fn ms_atel_regist_init(c: &mut Ctx) {
    for i in 0..2u32 {
        let r = g_MsAtelRegistry + i * registry::SIZE;
        c.set_int(r + registry::COUNT, 0);
        c.set_word(r + registry::ACTOR_WORK, 0);
        c.set_int(r + registry::ACTOR_BYTES, 0);
        c.set_word(r + registry::LOCAL_WORK, 0);
        c.set_int(r + registry::LOCAL_BYTES, 0);
    }
    call::<()>(c, F_MsStructClear, &[g_MsAtelBattleWorkBuf.into(), 0x1000i32.into()]);
    call::<()>(c, F_MsStructClear, &[g_MsAtelActorWorkBuf.into(), 0x800i32.into()]);
    ms_atel_request_init(c);
}

pub fn ms_atel_regist_free(c: &mut Ctx) {
    for i in 0..2u32 {
        let r = g_MsAtelRegistry + i * registry::SIZE;
        let actor_work = c.word(r + registry::ACTOR_WORK);
        if actor_work != 0 {
            call::<()>(c, F_user_free, &[actor_work.into(), 5i32.into()]);
        }
        let local_work = c.word(r + registry::LOCAL_WORK);
        if local_work != 0 {
            call::<()>(c, F_user_free, &[local_work.into(), 5i32.into()]);
        }
    }
    ms_atel_cam_free(c);
    call::<()>(c, F_AtelCtrlRemove, &[2i32.into()]);
    call::<()>(c, F_AtelCtrlRemove, &[3i32.into()]);
    ms_atel_regist_init(c);
}

pub fn ms_atel_regist(c: &mut Ctx, a: i32, _name: u32, script: u32) -> i32 {
    let r = g_MsAtelRegistry + (a as u32).wrapping_mul(registry::SIZE);
    let n = c.int(r + registry::COUNT);
    if n < 8 {
        c.set_int(r + registry::COUNT, n.wrapping_add(1));
        let k = (n as u32).wrapping_mul(4);
        c.set_int(r + registry::SCRIPT_FLAGS + k, 0);
        c.set_word(r + registry::SCRIPTS + k, script);
        return 0;
    }
    -1
}

pub fn ms_atel_set_up(c: &mut Ctx, n: i32) {
    let r = g_MsAtelRegistry + (n as u32).wrapping_mul(registry::SIZE);
    let mut i: i32 = 0;
    while i < c.int(r + registry::COUNT) {
        let script = c.word(r + registry::SCRIPTS + (i as u32).wrapping_mul(4));
        let a = call::<i32>(c, F_AtelGetActorBufferSize, &[script.into()]);
        let v = c.int(r + registry::ACTOR_BYTES).wrapping_add(a);
        c.set_int(r + registry::ACTOR_BYTES, v);
        let l = call::<i32>(c, F_AtelGetMyBufferSize, &[script.into()]);
        let w = c.int(r + registry::LOCAL_BYTES).wrapping_add(l);
        c.set_int(r + registry::LOCAL_BYTES, w);
        i += 1;
    }
    if n != 2 {
        let actor_bytes = c.int(r + registry::ACTOR_BYTES);
        let actor_work = call::<u32>(c, F_user_malloc, &[actor_bytes.into(), 5i32.into(), g_MsAtelActorWorkMemLabel.into(), (-1i32).into()]);
        c.set_word(r + registry::ACTOR_WORK, actor_work);
        let local_bytes = c.int(r + registry::LOCAL_BYTES);
        let local_work = call::<u32>(c, F_user_malloc, &[local_bytes.into(), 5i32.into(), g_MsAtelLocalWorkMemLabel.into(), (-1i32).into()]);
        c.set_word(r + registry::LOCAL_WORK, local_work);
    } else {
        let r2 = g_MsAtelRegistry + 2 * registry::SIZE;
        c.set_word(r2 + registry::ACTOR_WORK, g_MsAtelActorWorkBuf);
        let work = c.int(r2 + registry::ACTOR_BYTES).wrapping_add(15) / 16 * 16;
        c.set_word(r2 + registry::LOCAL_WORK, g_MsAtelActorWorkBuf.wrapping_add(work as u32));
        let local = c.int(r2 + registry::LOCAL_BYTES).wrapping_add(15) / 16 * 16;
        if work.wrapping_add(local) > 0x800 {
            call::<()>(c, F_MsBattleError, &[g_MsAtelCamWorkErrMsg.into()]);
        }
    }
    let (kind, cb): (i32, u32) = match n {
        0 => (2, F_MsAtelUpdate0),
        1 => (3, F_MsAtelUpdate1),
        2 => (4, F_MsAtelUpdate2),
        _ => (0, 0),
    };
    if cb != 0 {
        let bins = r + registry::SCRIPTS;
        let flags = r + registry::SCRIPT_FLAGS;
        let count = c.int(r + registry::COUNT);
        let local_work = c.word(r + registry::LOCAL_WORK);
        let actor_work = c.word(r + registry::ACTOR_WORK);
        call::<()>(c, F_AtelBattleSetUp, &[bins.into(), flags.into(), count.into(), g_MsAtelBattleWorkBuf.into(), local_work.into(), actor_work.into(), kind.into(), cb.into()]);
    }
}

pub fn ms_atel_update0(c: &mut Ctx, ctrl: u32) {
    let n = call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[ctrl.into()]);
    decode_signals(c, n);
    decode_commands(c, n);
    call::<()>(c, F_MsMotionProcess, &[]);
    call::<()>(c, F_MsBattleSpecial, &[]);
    decode_signals(c, n);
}

pub fn ms_atel_update1(c: &mut Ctx, ctrl: u32) {
    let n = call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[ctrl.into()]);
    decode_signals(c, n);
    decode_commands(c, n);
    decode_signals(c, n);
}

pub fn ms_atel_update2(c: &mut Ctx, ctrl: u32) {
    let n = call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[ctrl.into()]);
    decode_signals(c, n);
    decode_commands(c, n);
    decode_signals(c, n);
}

pub fn ms_atel_request_init(c: &mut Ctx) {
    c.set_int(g_MsAtelRequestCount, 0);
}

pub fn ms_atel_request_add(c: &mut Ctx, controller: i32, source: i32, tag: i32, index: i32) {
    let n = c.int(g_MsAtelRequestCount);
    if n < 16 {
        let e = g_MsAtelRequestCandidates + (n as u32).wrapping_mul(candidate::SIZE);
        c.set_u16(e + candidate::CONTROLLER, controller as u16);
        c.set_u16(e + candidate::SOURCE, source as u16);
        c.set_u16(e + candidate::TAG, tag as u16);
        c.set_u16(e + candidate::INDEX, index as u16);
        c.set_int(g_MsAtelRequestCount, n + 1);
    }
}

pub fn ms_atel_get_handler(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32, out: u32) -> u32 {
    let mut res: u32 = 0;
    let mut off: i32 = 0;
    let mut sp0: i32 = 0;
    match ctrl {
        2 => {
            if (sub as u32) >= 2 {
                return 0;
            }
            let table = c.word(bank(sub as u32) + bank::REQUESTS);
            res = find_target(c, table, tag, &mut sp0);
            for i in 0..sub {
                off = off.wrapping_add(c.i8(bank(i as u32) + bank::ACTOR_COUNT) as i32);
            }
        }
        3 => {
            if c.u8(g_BtlChrScriptsReady) == 0 {
                return 0;
            }
            let chr = call::<u32>(c, F_MsGetChr, &[sub.into()]);
            let num = call::<i32>(c, F_MsBtlChrNumCheck, &[sub.into()]);
            if num == 0 || c.word(chr + btl_chr::FILE_BUFFER) == 0 {
                return 0;
            }
            let table = c.word(chr + btl_chr::REQUESTS);
            res = find_target(c, table, tag, &mut sp0);
            for i in 0..sub {
                let p = call::<u32>(c, F_MsGetChr, &[i.into()]);
                off = off.wrapping_add(c.i8(p + btl_chr::SCRIPT_ACTOR_COUNT) as i32);
            }
        }
        4 => {
            if sub != 0 || c.i8(g_MsAtelCamActive) == 0 {
                return 0;
            }
            off = 0;
            let table = c.word(g_MsAtelCamRequestTable);
            res = find_target(c, table, tag, &mut sp0);
        }
        _ => {}
    }
    if out != 0 {
        c.set_int(out, off);
    }
    res
}

pub fn ms_atel_request_exe(c: &mut Ctx, controller: i32, source: i32, tag: i32, flags: i32, caller: u32, out_same: u32) -> i32 {
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[controller.into()]);
    let (ent, off) = handler_and_offset(c, controller, source, tag);
    let mut res: i32 = -1;
    let mut kind: i32 = 0;
    let mut same: i32 = 0;
    let mut found: u32 = 0;
    let mut bin: i32 = 0;
    let mut req_val: i32 = 0;
    let mut i: i32 = 0;
    if ent != 0 {
        while i < c.int(g_MsAtelRequestCount) {
            let cand = g_MsAtelRequestCandidates + (i as u32).wrapping_mul(candidate::SIZE);
            req_val = c.i16(cand + candidate::INDEX) as i32;
            match c.i16(cand + candidate::CONTROLLER) as i32 {
                2 => {
                    bin = c.i16(cand + candidate::SOURCE) as i32;
                    kind = 0;
                    let table = c.word(bank(bin as u32) + bank::REQUESTS);
                    let t = c.i16(cand + candidate::TAG) as i32;
                    found = find_target(c, table, t, &mut req_val);
                }
                3 => {
                    kind = 1;
                    let src = c.i16(cand + candidate::SOURCE) as i32;
                    let chr = call::<u32>(c, F_MsGetChr, &[src.into()]);
                    bin = c.i8(chr + btl_chr::SCRIPT_BIN) as i32;
                    let table = c.word(chr + btl_chr::REQUESTS);
                    let t = c.i16(cand + candidate::TAG) as i32;
                    found = find_target(c, table, t, &mut req_val);
                }
                4 => {
                    kind = 2;
                    bin = 0;
                    let table = c.word(g_MsAtelCamRequestTable);
                    let t = c.i16(cand + candidate::TAG) as i32;
                    found = find_target(c, table, t, &mut req_val);
                }
                _ => {}
            }
            if found != 0 && req_val >= 0 {
                break;
            }
            i += 1;
        }
        if found != 0 && req_val >= 0 {
            let mut mode = flags & 3;
            if caller != 0 {
                let c0 = call::<i32>(c, F_AtelGetActorController, &[caller.into()]);
                let c1 = call::<i32>(c, F_AtelGetActorId, &[caller.into()]);
                if controller == c0 {
                    let id = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
                    same = (id == c1) as i32;
                }
            }
            if mode == 2 {
                mode = if same == 1 { 0 } else { 1 };
            }
            res = kind;
            let id = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
            let adrs = call::<u32>(c, F_AtelGetBattleIdAdrs, &[id.into()]);
            c.set_u8(adrs + 1, 0);
            let id = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
            call::<()>(c, F_AtelSkipReqLevel2, &[id.into(), 0i32.into()]);
            let id2 = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
            call::<()>(c, F_AtelExecReturn2, &[id2.into(), 0i32.into(), 0i32.into()]);
            let receiver = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
            let cand = g_MsAtelRequestCandidates + (i as u32).wrapping_mul(candidate::SIZE);
            let cand_controller = c.i16(cand + candidate::CONTROLLER) as i32;
            let index = c.u8(found + target::ACTOR) as i32;
            let req_entry = req_val;
            with_stack(c, signal::SIZE, |c, s| {
                c.set_int(s + signal::SENDER, 0xFFFF);
                c.set_int(s + signal::RECEIVER, receiver);
                c.set_int(s + signal::KIND, 0);
                c.set_int(s + signal::LEVEL, 7);
                c.set_int(s + signal::ENTRY, req_entry);
                c.set_int(s + signal::CONTROLLER, cand_controller);
                c.set_int(s + signal::BIN, bin);
                c.set_int(s + signal::INDEX, index);
                call::<i32>(c, F_AtelRegistSignal2, &[s.into()]);
            });
            if (flags & 4) != 0 {
                ms_atel_blur(c);
            }
            if mode == 1 {
                let id = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
                call::<()>(c, F_AtelDecodeSignal, &[id.into(), (-1i32).into()]);
                let id = (c.u8(ent + target::ACTOR) as i32).wrapping_add(off);
                call::<i32>(c, F_AtelDecodeCommand, &[id.into(), 0i32.into()]);
            }
        }
    }
    if out_same != 0 {
        c.set_int(out_same, same);
    }
    ms_atel_request_init(c);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
    res
}

pub fn ms_atel_parse_sys_tag(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32) -> i32 {
    let mut r: i32 = -1;
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl.into()]);
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        loop {
            call::<i32>(c, F_AtelDecodeCommand, &[id.into(), 0i32.into()]);
            call::<()>(c, F_AtelDecodeSignal, &[id.into(), (-1i32).into()]);
            let level = call::<i32>(c, F_AtelGetRequestLevel, &[id.into()]);
            if level < 7 {
                break;
            }
        }
        r = 0;
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
    r
}

pub fn ms_atel_get_sys_req(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32) -> i32 {
    let mut r: i32 = -1;
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl.into()]);
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        if call::<i32>(c, F_AtelGetRequestLevel, &[id.into()]) == 7 {
            r = 0;
        }
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
    r
}

pub fn ms_atel_get_id(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32) -> u32 {
    let mut r: u32 = 0;
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl.into()]);
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        r = call::<u32>(c, F_AtelGetBattleIdAdrs, &[id.into()]);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
    r
}

pub fn ms_atel_set_handler_byte(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32, v: i32) -> i32 {
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        let adrs = call::<u32>(c, F_AtelGetBattleIdAdrs, &[id.into()]);
        c.set_u8(adrs, v as u8);
        return 1;
    }
    0
}

pub fn ms_atel_chr_init(c: &mut Ctx, ctrl: i32) -> i32 {
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl.into()]);
    let total = call::<i32>(c, F_AtelGetCurrentActorTotal, &[]);
    for i in 0..total {
        let adrs = call::<u32>(c, F_AtelGetBattleIdAdrs, &[i.into()]);
        c.set_u8(adrs, 0xFF);
    }
    match ctrl {
        2 => {
            call::<()>(c, F_MsSetCameraMatrix, &[0.0f32.into(), 0i32.into(), 0u32.into(), 0u32.into(), 0u32.into(), 0u32.into()]);
            ms_atel_bind_camera(c, 0, 2, 1, 0x3E);
            ms_atel_bind_camera(c, 0, 2, 0, 0);
            for i in 0x29..0x38 {
                set_handler_id(c, ctrl, 1, i, i - 0x29);
            }
            for i in 5..0x21 {
                set_handler_id(c, ctrl, 0, i, i - 5);
            }
            for i in 0x4F..0x6B {
                set_handler_id(c, ctrl, 0, i, i - 0x4F);
            }
            for i in 0x6D..0x89 {
                set_handler_id(c, ctrl, 0, i, i - 0x6D);
            }
            ms_atel_set_handler_byte(c, ctrl, 0, 0x21, 0x1C);
            ms_atel_set_handler_byte(c, ctrl, 0, 0x22, 0x1D);
            ms_atel_set_handler_byte(c, ctrl, 0, 0x23, 0x1E);
            ms_atel_set_handler_byte(c, ctrl, 0, 0x25, 0x0E);
            ms_atel_set_handler_byte(c, ctrl, 0, 0x26, 0x0F);
            ms_atel_set_handler_byte(c, ctrl, 0, 0x27, 0x10);
            ms_atel_set_handler_byte(c, ctrl, 0, 0x28, 0x11);
        }
        3 => {
            for i in 0..8 {
                set_handler_id(c, ctrl, i + 0x14, 0x3D, i + 0x14);
            }
            for i in 0..8 {
                set_handler_id(c, ctrl, i + 0x14, 4, i + 0x14);
            }
            for i in 0..8 {
                set_handler_id(c, ctrl, i + 0x14, 0x40, i + 0x14);
            }
        }
        _ => {}
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
    total
}

pub fn ms_atel_chr_info_one(c: &mut Ctx, arg: i32, kind: i32, out: u32) {
    let id = arg as u8 as i32;
    with_stack(c, 12, |c, v| {
        c.set_float(v, 0.0);
        c.set_float(v + 4, 0.0);
        c.set_float(v + 8, 0.0);
        match kind {
            1 | 8 | 9 => call::<()>(c, F_Atel_GetEventActorPos, &[id.into(), v.into(), (v + 4).into(), (v + 8).into()]),
            2 => {
                let yaw = call::<f32>(c, F_AtelGetRotYawFromID, &[id.into()]);
                c.set_float(v, yaw);
            }
            7 => {
                let yaw = call::<f32>(c, F_AtelGetRotYawFromID, &[id.into()]);
                c.set_float(v, fadd(yaw, 3.14159274f32));
            }
            3 | 10 => c.set_float(v, 18.0),
            4 | 11 => c.set_float(v, 10.0),
            _ => {}
        }
        if out != 0 {
            for k in 0..3u32 {
                let o = out + k * 4;
                let sum = fadd(c.float(o), c.float(v + k * 4));
                c.set_float(o, sum);
            }
        }
    });
}

pub fn ms_atel_chr_info(c: &mut Ctx, id: i32, kind: i32, out: u32) -> i32 {
    with_stack(c, 12, |c, sp0| {
        let mut id = id;
        let total = call::<i32>(c, F_AtelGetTotalActorNumber2, &[]);
        let mut res: i32 = 0;
        let mut count: i32 = 0;
        c.set_float(sp0, 0.0);
        c.set_float(sp0 + 4, 0.0);
        c.set_float(sp0 + 8, 0.0);
        match id {
            -21 | -5 => {
                let mut k: i32 = 0;
                while k < total {
                    if call::<i32>(c, F_AtelIsBind, &[k.into()]) != 0 {
                        ms_atel_chr_info_one(c, k, kind, sp0);
                        count += 1;
                    }
                    k += 1;
                }
                id = total;
            }
            -2 => {
                id = call::<i32>(c, F_AtelGetNowCtrlTopId, &[]);
                if id >= 0 && id < total {
                    ms_atel_chr_info_one(c, id, kind, sp0);
                    count = 1;
                }
            }
            _ => {
                if id >= 0 && id < total {
                    ms_atel_chr_info_one(c, id, kind, sp0);
                    count = 1;
                }
            }
        }
        if count > 0 && out != 0 {
            res = 1;
            let n = count as f32;
            for k in 0..3u32 {
                let avg = fdiv(c.float(sp0 + k * 4), n);
                c.set_float(out + k * 4, avg);
            }
            c.set_float(out + 12, 0.0);
        }
        res
    })
}

pub fn ms_atel_blur(c: &mut Ctx) {
    call::<()>(c, F_Sg_Blur, &[0i32.into()]);
    let h = call::<u32>(c, F_AtelChangeCurrentCtrl, &[2i32.into()]);
    ms_atel_camera_priority(c, 2, 1, 0x3E, 0);
    ms_atel_camera_priority(c, 2, 0, 0, 0);
    ms_atel_camera_priority(c, 2, 0, 1, 0);
    ms_atel_camera_priority(c, 2, 0, 2, 0);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[h.into()]);
}

pub fn ms_atel_request_camera(c: &mut Ctx, tag: i32, chr: i32, first: i32, second: i32, return_visible: i32, flags: i32, actor: u32, out_same: u32) -> i32 {
    if c.i8(btl + game_state::CAMERA_REQUESTS_OFF) != 0 || (actor == 0 && (c.i8(btl + game_state::CAMERA_STATE) == 2 || c.i8(btl + game_state::EFFECT_CAMERA_ON) != 0)) {
        return -1;
    }
    if return_visible != 0 {
        call::<()>(c, F_MsReturnCameraVisible, &[]);
    }
    ms_atel_request_init(c);
    if first != 0xFFFF {
        ms_atel_request_add(c, 2, 1, tag, first);
    }
    if second != 0xFFFF {
        ms_atel_request_add(c, 2, 1, tag, second);
    }
    if chr != 0xFF {
        let monster = call::<i32>(c, F_MsGetRamChrMonster, &[chr.into()]);
        if monster != 0 {
            if first != 0xFFFF {
                ms_atel_request_add(c, 3, chr, tag, first);
            }
            if second != 0xFFFF {
                ms_atel_request_add(c, 3, chr, tag, second);
            }
        }
    }
    if first != 0xFFFF {
        ms_atel_request_add(c, 2, 0, tag, first);
    }
    if second != 0xFFFF {
        ms_atel_request_add(c, 2, 0, tag, second);
    }
    ms_atel_request_exe(c, 2, 0, tag, flags | 4, actor, out_same)
}

pub fn ms_atel_request_magic_camera(c: &mut Ctx, tag: i32, chr: i32, magic: i32, first: i32, second: i32, return_visible: i32, flags: i32, actor: u32, out_same: u32) -> i32 {
    if c.i8(btl + game_state::CAMERA_REQUESTS_OFF) != 0 || (actor == 0 && (c.i8(btl + game_state::CAMERA_STATE) == 2 || c.i8(btl + game_state::EFFECT_CAMERA_ON) != 0)) {
        return -1;
    }
    if return_visible != 0 {
        call::<()>(c, F_MsReturnCameraVisible, &[]);
    }
    let id = magic & 0xFFF;
    let ty = magic >> 12;
    let mut base: i32 = 0xFF;
    match ty {
        2 => base = 0x44,
        3 => base = 0x41,
        4 => base = 0x47,
        6 => base = 0x4A,
        _ => {}
    }
    ms_atel_request_init(c);
    if base != 0xFF {
        ms_atel_request_add(c, 2, 1, base.wrapping_add(tag), id);
    }
    if first != 0xFFFF {
        ms_atel_request_add(c, 2, 1, tag, first);
    }
    if second != 0xFFFF {
        ms_atel_request_add(c, 2, 1, tag, second);
    }
    if chr != 0xFF {
        let monster = call::<i32>(c, F_MsGetRamChrMonster, &[chr.into()]);
        if monster != 0 {
            if base != 0xFF {
                ms_atel_request_add(c, 3, chr, base.wrapping_add(tag), id);
            }
            if first != 0xFFFF {
                ms_atel_request_add(c, 3, chr, tag, first);
            }
            if second != 0xFFFF {
                ms_atel_request_add(c, 3, chr, tag, second);
            }
        }
    }
    if first != 0xFFFF {
        ms_atel_request_add(c, 4, 0, tag, first);
    }
    if second != 0xFFFF {
        ms_atel_request_add(c, 4, 0, tag, second);
    }
    if base != 0xFF {
        ms_atel_request_add(c, 2, 0, base.wrapping_add(tag), id);
    }
    if first != 0xFFFF {
        ms_atel_request_add(c, 2, 0, tag, first);
    }
    if second != 0xFFFF {
        ms_atel_request_add(c, 2, 0, tag, second);
    }
    ms_atel_request_exe(c, 2, 0, tag, flags | 4, actor, out_same)
}

pub fn ms_get_voice_event_flag(c: &mut Ctx) -> i32 {
    let scene = c.word(bank(1) + bank::SCENE);
    if c.i8(scene + scene_config::FLAGS) != 0 && c.i8(btl + game_state::UNDERWATER) == 0 {
        return 1;
    }
    0
}

pub fn ms_atel_request_system(c: &mut Ctx, id: i32, flags: i32, actor: u32, out_same: u32) -> i32 {
    let mut res: i32 = -1;
    if (id as u32) < 8 {
        c.set_u8(g_BtlSystemRequestIsVoice, 0);
        ms_atel_request_init(c);
        ms_atel_request_add(c, 2, 1, 0x3E, id);
        res = ms_atel_request_exe(c, 2, 1, 0x3E, flags, actor, out_same);
    } else if (id.wrapping_sub(8) as u32) < 16 {
        c.set_u8(g_BtlSystemRequestIsVoice, 1);
        if ms_get_voice_event_flag(c) != 0 {
            ms_atel_request_init(c);
            ms_atel_request_add(c, 2, 1, 0x3F, id);
            ms_atel_request_add(c, 2, 0, 0x3F, id);
            res = ms_atel_request_exe(c, 2, 0, 0x3F, flags, actor, out_same);
        } else {
            ms_atel_request_init(c);
            ms_atel_request_add(c, 2, 1, 0x3F, id);
            res = ms_atel_request_exe(c, 2, 1, 0x3F, flags, actor, out_same);
        }
    }
    res
}

pub fn ms_atel_request_system_check_exe(c: &mut Ctx, arg0: i32, arg1: i32, arg2: u32, arg3: u32) -> i32 {
    ms_atel_request_init(c);
    ms_atel_request_add(c, 2, 1, 0x6C, arg0);
    if ms_atel_request_exe(c, 2, 1, 0x6C, arg1, arg2, arg3) >= 0 {
        ms_atel_parse_sys_tag(c, 2, 1, 0x6C);
    }
    let state0: i32;
    if ms_get_voice_event_flag(c) != 0 {
        ms_atel_request_init(c);
        ms_atel_request_add(c, 2, 1, 0x89, arg0);
        ms_atel_request_add(c, 2, 0, 0x89, arg0);
        state0 = ms_atel_request_exe(c, 2, 0, 0x89, arg1, arg2, arg3);
        if state0 >= 0 {
            ms_atel_parse_sys_tag(c, 2, 0, 0x89);
        }
    } else {
        ms_atel_request_init(c);
        ms_atel_request_add(c, 2, 1, 0x89, arg0);
        state0 = ms_atel_request_exe(c, 2, 1, 0x89, arg1, arg2, arg3);
        if state0 >= 0 {
            ms_atel_parse_sys_tag(c, 2, 1, 0x89);
        }
    }
    state0
}

pub fn ms_atel_actor_work_init(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32) {
    let save = call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl.into()]);
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        call::<()>(c, F_AtelInitInternalActorWork, &[id.into()]);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[save.into()]);
}

pub fn ms_atel_bind_camera(c: &mut Ctx, _unused: i32, ctrl: i32, sub: i32, tag: i32) {
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        call::<i32>(c, F_MsBindCamera, &[basic.into(), 2i32.into(), 0i32.into()]);
    }
}

pub fn ms_atel_camera_priority(c: &mut Ctx, ctrl: i32, sub: i32, tag: i32, v: i32) {
    let (p, off) = handler_and_offset(c, ctrl, sub, tag);
    if p != 0 {
        let id = (c.u8(p + target::ACTOR) as i32).wrapping_add(off);
        let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let q = call::<u32>(c, F_AtelGetCameraWorkAdrs, &[basic.into()]);
        let qv = c.int(q);
        if qv != 0 {
            call::<()>(c, F_MsCameraPriority, &[qv.into(), v.into()]);
        }
    }
}

pub fn ms_atel_request_cancel(c: &mut Ctx, a: i32, b: i32, tag: i32) -> i32 {
    let mut result: i32 = -1;
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[a.into()]);
    let (entry, base) = handler_and_offset(c, a, b, tag);
    if entry != 0 {
        result = 0;
        let id = (c.u8(entry + target::ACTOR) as i32).wrapping_add(base);
        call::<()>(c, F_AtelSkipReqLevel2, &[id.into(), 0i32.into()]);
        let id = (c.u8(entry + target::ACTOR) as i32).wrapping_add(base);
        call::<()>(c, F_AtelExecReturn2, &[id.into(), 0i32.into(), 0i32.into()]);
        let id = (c.u8(entry + target::ACTOR) as i32).wrapping_add(base);
        call::<()>(c, F_AtelDecodeSignal, &[id.into(), (-1i32).into()]);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    result
}

pub fn ms_atel_cam_regist(c: &mut Ctx, o: u32) -> i32 {
    if o != 0 {
        ms_atel_actor_work_init(c, 2, 0, 0);
        ms_atel_actor_work_init(c, 2, 0, 1);
        ms_atel_actor_work_init(c, 2, 0, 2);
        let script_offset = c.int(o + effect_script::SCRIPT_OFFSET);
        c.set_word(g_MsAtelCamScript, o.wrapping_add(script_offset as u32));
        let table_offset = c.int(o + effect_script::REQUEST_TABLE_OFFSET);
        c.set_word(g_MsAtelCamRequestTable, o.wrapping_add(table_offset as u32));
        let script = c.word(g_MsAtelCamScript);
        ms_atel_regist(c, 2, 0, script);
        ms_atel_set_up(c, 2);
        c.set_u8(g_MsAtelCamActive, 0xFF);
        return -1;
    }
    0
}

pub fn ms_atel_cam_free(c: &mut Ctx) {
    if c.i8(g_MsAtelCamActive) != 0 {
        call::<()>(c, F_MsAtelCamInit, &[]);
        call::<()>(c, F_AtelCtrlRemove, &[4i32.into()]);
    }
}

game! {
    F_MsAtelRegistInit => ms_atel_regist_init();
    F_MsAtelRegistFree => ms_atel_regist_free();
    F_MsAtelRegist => ms_atel_regist(i32, u32, u32) -> i32;
    F_MsAtelSetUp => ms_atel_set_up(i32);
    F_MsAtelUpdate0 => ms_atel_update0(u32);
    F_MsAtelUpdate1 => ms_atel_update1(u32);
    F_MsAtelUpdate2 => ms_atel_update2(u32);
    F_MsAtelRequestInit => ms_atel_request_init();
    F_MsAtelRequestAdd => ms_atel_request_add(i32, i32, i32, i32);
    F_MsAtelGetHandler => ms_atel_get_handler(i32, i32, i32, u32) -> u32;
    F_MsAtelRequestExe => ms_atel_request_exe(i32, i32, i32, i32, u32, u32) -> i32;
    F_MsAtelParseSysTag => ms_atel_parse_sys_tag(i32, i32, i32) -> i32;
    F_MsAtelGetSysReq => ms_atel_get_sys_req(i32, i32, i32) -> i32;
    F_MsAtelGetID => ms_atel_get_id(i32, i32, i32) -> u32;
    F_MsAtelSetHandlerByte => ms_atel_set_handler_byte(i32, i32, i32, i32) -> i32;
    F_MsAtelChrInit => ms_atel_chr_init(i32) -> i32;
    F_MsAtelChrInfoOne => ms_atel_chr_info_one(i32, i32, u32);
    F_MsAtelChrInfo => ms_atel_chr_info(i32, i32, u32) -> i32;
    F_MsAtelBlur => ms_atel_blur();
    F_MsAtelRequestCamera => ms_atel_request_camera(i32, i32, i32, i32, i32, i32, u32, u32) -> i32;
    F_MsAtelRequestMagicCamera => ms_atel_request_magic_camera(i32, i32, i32, i32, i32, i32, i32, u32, u32) -> i32;
    F_MsGetVoiceEventFlag => ms_get_voice_event_flag() -> i32;
    F_MsAtelRequestSystem => ms_atel_request_system(i32, i32, u32, u32) -> i32;
    F_MsAtelRequestSystemCheckExe => ms_atel_request_system_check_exe(i32, i32, u32, u32) -> i32;
    F_MsAtelActorWorkInit => ms_atel_actor_work_init(i32, i32, i32);
    F_MsAtelBindCamera => ms_atel_bind_camera(i32, i32, i32, i32);
    F_MsAtelCameraPriority => ms_atel_camera_priority(i32, i32, i32, i32);
    F_MsAtelRequestCancel => ms_atel_request_cancel(i32, i32, i32) -> i32;
    F_MsAtelCamRegist => ms_atel_cam_regist(u32) -> i32;
    F_MsAtelCamFree => ms_atel_cam_free();
}
