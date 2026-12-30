//! Atel actors and control works: signal free lists, crossing-line tables, message windows, user control (UC) state.
use crate::prelude::*;

/// Actor work (struct Actor), byte offsets.
mod actor {
    pub const HDR: u32 = 0x00;
    pub const BLOB: u32 = 0x04;
    pub const W8: u32 = 0x08;
    pub const DEBUG_BUFFERS: u32 = 0x0c;
    pub const ID: u32 = 0x2e;
    pub const SLOT_IDX: u32 = 0x32;
    pub const EVENT_LINK_FLAGS: u32 = 0x33;
    pub const FLAGS34: u32 = 0x34;
    pub const FLAGS38: u32 = 0x38;
    pub const CAMERA_HANDLE: u32 = 0x3c;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const SYSTEM_ENTRIES: u32 = 0x44;
    pub const INT_REGS: u32 = 0x48;
    pub const FLOAT_REGS: u32 = 0x58;
    pub const SIGNALS_FIRST: u32 = 0x80;
    pub const SIGNALS_PREV: u32 = 0x84;
    pub const FREE_SIGNALS: u32 = 0x88;
    pub const ACTIVE_SIGNAL: u32 = 0x90;
    pub const FRAME_SCALE: u32 = 0x94;
    pub const FRAME_ACCUMULATOR: u32 = 0x98;
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_ID: u32 = 0xa8;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const SYSTEM_EVENT_MASK: u32 = 0xab;
    pub const CONFIG: u32 = 0xac;
    pub const CONFIG_BAD: u32 = 0xad;
    pub const CONFIG_CONTROLLER_BIN: u32 = 0xae;
    pub const SOUND_ID: u32 = 0xaf;
    pub const LOCAL_VARS: u32 = 0xb8;
    pub const GUIDE_MAP_FLAGS: u32 = 0xbc;
    pub const BATTLE_CHARACTER_ID: u32 = 0xc0;
    pub const STACK: u32 = 0xc4;
    pub const COMPACT_SIGNAL_NODES: u32 = 0x1c4;
    pub const COMPACT_EXTRA_POOL: u32 = 0x2e4;
    pub const SIGNAL_NODES: u32 = 0x3d8;
    pub const SCRIPT_ARGS: u32 = 0xae0;
    pub const SCRIPT_SCALAR: u32 = 0xaf0;
    pub const ATTACH_CHARACTERS: u32 = 0xaf4;
    pub const ATTACH_ELEMENT_IDS: u32 = 0xafc;
    pub const MODEL_IDS: u32 = 0xb04;
    pub const CLIP_FLAGS: u32 = 0xb08;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
    pub const MOVEMENT_DELAY_FRAMES: u32 = 0xb16;
    pub const PARTICLES: u32 = 0xb18;
}

/// ActorHdr offsets.
mod actor_hdr {
    pub const TYPE: u32 = 0x00;
    pub const LOCAL_BYTES: u32 = 0x10;
    pub const LOCALS_OFFSET: u32 = 0x2c;
}

/// ScrBlobQ offsets.
mod scr_blob {
    pub const H18: u32 = 0x18;
}

/// CamInfo offsets.
mod cam_info {
    pub const H06: u32 = 0x06;
}

/// SaveData offsets.
mod save {
    pub const EVENT_VARS: u32 = 0x1ec;
}

/// AtelDbgWork: count, then entries of 12 bytes (buffer first).
mod dbg {
    pub const COUNT: u32 = 0x00;
    pub const ENTRIES: u32 = 0x04;
    pub const ENTRY_SIZE: u32 = 0x0c;
}

/// AtelExtraSignalPool offsets.
mod line_pool {
    pub const TARGETS: u32 = 0x00;
    pub const NODES: u32 = 0x40;
}

/// AtelCrossingTarget: 8 bytes each.
mod target {
    pub const ACTOR_ID: u32 = 0x00;
    pub const SIGNAL_ENTRY: u32 = 0x02;
    pub const SIDE: u32 = 0x04;
    pub const SIZE: u32 = 0x08;
}

/// AtelSignal offsets (inside a signal node).
mod signal {
    pub const ENTRY: u32 = 0x08;
}

/// Size of an AtelSignalNode.
const NODE_SIZE: u32 = 0x18;

/// ActorBind offsets (size 0x4c).
mod bind {
    pub const INDEX: u32 = 0x3c;
    pub const BIN: u32 = 0x3e;
    pub const CONTROLLER: u32 = 0x40;
}

/// ActorState offsets (position of an actor).
mod state {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x04;
    pub const Z: u32 = 0x08;
    pub const SPEED: u32 = 0x0c;
    pub const PX: u32 = 0x10;
    pub const PY: u32 = 0x14;
    pub const PZ: u32 = 0x18;
    pub const HALF_HEIGHT: u32 = 0x1c;
    pub const MOVE_YAW: u32 = 0x20;
    pub const MOVE_PITCH: u32 = 0x24;
    pub const TARGET_ACTOR: u32 = 0x28;
    pub const INTERACTION_HALF_HEIGHT: u32 = 0x2c;
    pub const ROT_PITCH: u32 = 0x30;
    pub const ROT_YAW: u32 = 0x34;
    pub const ROT_ROLL: u32 = 0x38;
    pub const FACING_ANGLE: u32 = 0x3c;
    pub const RADIUS: u32 = 0x40;
    pub const F44: u32 = 0x44;
    pub const CONTACT_RADIUS: u32 = 0x48;
    pub const F4C: u32 = 0x4c;
}

/// EvGameState (control work) offsets.
mod ctrl {
    pub const FLAGS: u32 = 0x00;
    pub const H4: u32 = 0x04;
    pub const H6: u32 = 0x06;
    pub const B08: u32 = 0x08;
    pub const CONTROLLED_ACTOR_ID: u32 = 0x0a;
    pub const ACTOR_COUNT: u32 = 0x0c;
    pub const SAVED_ACTOR_ID: u32 = 0x0e;
    pub const NAMESPACE_COUNT: u32 = 0x10;
    pub const H12: u32 = 0x12;
    pub const LINE_COUNT: u32 = 0x14;
    pub const BACKGROUND_COUNT: u32 = 0x16;
    pub const EVENT_LINE_COUNT: u32 = 0x18;
    pub const CONTROLLER_ID: u32 = 0x1a;
    pub const ACTOR_WORK: u32 = 0x1c;
    pub const GET_ACTOR: u32 = 0x20;
    pub const ACTOR_WORK_SIZE: u32 = 0x24;
    pub const ON_OPCODE: u32 = 0x28;
    pub const SAVE_VARS: u32 = 0x2c;
    pub const EXTERNAL_VARS: u32 = 0x30;
    pub const MESSAGES: u32 = 0x34;
    pub const RUMBLE_BANK: u32 = 0x44;
    pub const SCRIPT: u32 = 0x48;
    pub const ON_EVENT: u32 = 0x4c;
    pub const ON_INIT: u32 = 0x50;
    pub const RESOLVE_LOCAL: u32 = 0x54;
    pub const BEFORE_EXEC: u32 = 0x58;
    pub const AFTER_EXEC: u32 = 0x5c;
    pub const ALLOW_SIGNAL: u32 = 0x60;
    pub const BREAKPOINTS: u32 = 0x64;
    pub const SUB_A4: u32 = 0xa4;
    pub const PAIRS_1A4: u32 = 0x1a4;
    pub const INTERACTION_ACTIVE: u32 = 0x1e4;
    pub const LAST_LOVE_PARAM_ID: u32 = 0x1e7;
    pub const INTERACTION_ACTOR_ID: u32 = 0x1e8;
    pub const B1EA: u32 = 0x1ea;
    pub const INTERACTION_SCORE: u32 = 0x1ec;
    pub const INTERACTION_RADIUS_BONUS: u32 = 0x1f0;
    pub const ACTIVE_FRAMES: u32 = 0x1f4;
    pub const SCRIPTS: u32 = 0x1f8;
    pub const SCRIPT_FLAGS: u32 = 0x1fc;
    pub const W200: u32 = 0x200;
    pub const SEP_HEADER: u32 = 0x204;
    pub const F208: u32 = 0x208;
    pub const W20C: u32 = 0x20c;
    pub const F210: u32 = 0x210;
    pub const W214: u32 = 0x214;
    pub const MOTION_CURRENT: u32 = 0x218;
    pub const MOTION_PREVIOUS: u32 = 0x228;
}

/// AtelMessageWindow offsets (size 0x2c).
mod win {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x02;
    pub const WIDTH: u32 = 0x04;
    pub const HEIGHT: u32 = 0x06;
    pub const MESSAGE: u32 = 0x08;
    pub const COL: u32 = 0x10;
    pub const STATUS: u32 = 0x14;
    pub const OPTIONS: u32 = 0x16;
    pub const ALIGNMENT: u32 = 0x1c;
    pub const FLAGS: u32 = 0x1d;
    pub const INITIAL_CHOICE: u32 = 0x1e;
    pub const CANCEL_CHOICE: u32 = 0x1f;
    pub const EXTRA_TYPE_FLAGS: u32 = 0x28;
}

/// AtelBreakpoint: 16 bytes, key first.
const BREAKPOINT_SIZE: u32 = 0x10;

/// Writes `v` (truncated to `width` bits) into the bit field at `shift` of the 32-bit word at `p`.
fn put(c: &mut Ctx, p: u32, shift: u32, width: u32, v: u32) {
    let mask = ((1u32 << width) - 1) << shift;
    let w = c.word(p);
    c.set_word(p, (w & !mask) | ((v << shift) & mask));
}

/// Reads the bit field at `shift` of `width` bits of the 32-bit word at `p`.
fn get(c: &Ctx, p: u32, shift: u32, width: u32) -> u32 {
    (c.word(p) >> shift) & ((1u32 << width) - 1)
}

/// Links `count` nodes starting at `first` onto the free list of the actor (C do-while loop).
fn push_free_nodes(c: &mut Ctx, a: u32, first: u32, count: i32) {
    let head = a + actor::FREE_SIGNALS;
    let mut node = first;
    let mut remaining = count - 1;
    loop {
        let next = c.word(a + actor::FREE_SIGNALS);
        if next != 0 {
            c.set_word(next + 4, node);
        }
        c.set_word(a + actor::FREE_SIGNALS, node);
        remaining -= 1;
        c.set_word(node, next);
        c.set_word(node + 4, head);
        node += NODE_SIZE;
        if remaining < 0 {
            break;
        }
    }
}

pub fn atel_clear_ctrl_break_pointers(c: &mut Ctx, id: i32) {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[id.into()]);
    for i in (0..4u32).rev() {
        let cur = c.word(g_AtelCurCtrlWork);
        c.set_int(cur + ctrl::BREAKPOINTS + BREAKPOINT_SIZE * i, -1);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

pub fn atel_get_my_work_size(c: &mut Ctx, id: i32) -> i32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let hdr = c.word(a + actor::HDR);
    let local_bytes = c.int(hdr + actor_hdr::LOCAL_BYTES);
    (local_bytes.wrapping_add(15) / 16).wrapping_mul(16)
}

pub fn atel_clear_actor_local_vars(c: &mut Ctx, a: u32) {
    let hdr = c.word(a + actor::HDR);
    let mut p: u32 = 0;
    let mut n: i32 = 0;
    if c.int(hdr + actor_hdr::LOCALS_OFFSET) != 0 {
        let offset = c.int(hdr + actor_hdr::LOCALS_OFFSET);
        p = c.word(a + actor::BLOB).wrapping_add(offset as u32);
        n = c.int(hdr + actor_hdr::LOCAL_BYTES);
    }
    if c.word(a + actor::LOCAL_VARS) != 0 {
        n = c.int(hdr + actor_hdr::LOCAL_BYTES);
        p = c.word(a + actor::LOCAL_VARS);
    }
    if p != 0 && n != 0 && n > 0 {
        for k in 0..n as u32 {
            c.set_u8(p.wrapping_add(k), 0);
        }
    }
}

pub fn atel_set_my_work_adrs(c: &mut Ctx, id: i32, vars: u32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    c.set_word(a + actor::LOCAL_VARS, vars);
    atel_clear_actor_local_vars(c, a);
}

pub fn atel_init_internal_actor_work(c: &mut Ctx, id: i32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    for i in (0..4u32).rev() {
        c.set_int(a + actor::INT_REGS + 4 * i, 0);
    }
    for i in (0..10u32).rev() {
        c.set_float(a + actor::FLOAT_REGS + 4 * i, 0.0);
    }
}

pub fn atel_get_event_map_camera_id(c: &mut Ctx) -> i32 {
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let cur = c.word(g_AtelCurCtrlWork);
    let script = c.word(cur + ctrl::SCRIPT);
    let r = c.u16(script + scr_blob::H18) as i32;
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
    r
}

pub fn atel_request_map_camera(c: &mut Ctx, a: u32) -> i32 {
    let x = c.u16(a + scr_blob::H18) as i32;
    let mut r: i32 = 0;
    if x != 0xFFFF {
        let cam = call::<u32>(c, F_AtelGetBinHdrCamInfo, &[a.into(), (-1i32).into()]);
        let t = c.i16(cam + cam_info::H06) as i32;
        if t != 0 {
            call::<i32>(c, F_AtelRegistSignal, &[0xFFFFi32.into(), x.into(), 0i32.into(), 1i32.into(), t.into()]);
            r = 1;
        }
    }
    r
}

pub fn atel_free_line_signals(c: &mut Ctx, a: u32) {
    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    if ty < 7 && ty >= 5 {
        let pool = c.word(a + actor::COMPACT_EXTRA_POOL);
        if pool != 0 {
            push_free_nodes(c, a, pool + line_pool::NODES, 16);
        }
    }
}

pub fn atel_reset_line_table(c: &mut Ctx, a: u32) {
    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    if ty < 7 && ty >= 5 {
        let pool = c.word(a + actor::COMPACT_EXTRA_POOL);
        if pool != 0 {
            for index in 0..8u32 {
                let t = pool + line_pool::TARGETS + index * target::SIZE;
                c.set_u16(t + target::ACTOR_ID, 0xFFFF);
                c.set_u16(t + target::SIGNAL_ENTRY, 0);
                c.set_u8(t + target::SIDE, 3);
            }
        }
    }
}

pub fn script_line_actor_side(c: &mut Ctx, a: u32, id: i32) -> i32 {
    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    let mut res: i32 = -1;
    if ty < 7 && ty >= 5 {
        let pool = c.word(a + actor::COMPACT_EXTRA_POOL);
        let signal = c.word(a + actor::ACTIVE_SIGNAL);
        if pool != 0 && signal != 0 {
            let signal_entry = c.u16(signal + signal::ENTRY);
            if id >= 0 {
                for i in 0..8u32 {
                    let t = pool + line_pool::TARGETS + i * target::SIZE;
                    if c.u16(t + target::SIGNAL_ENTRY) == signal_entry && c.u16(t + target::ACTOR_ID) as i32 == id {
                        res = c.u8(t + target::SIDE) as i32;
                        break;
                    }
                }
            } else {
                for i in 0..8u32 {
                    let t = pool + line_pool::TARGETS + i * target::SIZE;
                    if c.u16(t + target::SIGNAL_ENTRY) == signal_entry {
                        res = c.u8(t + target::SIDE) as i32;
                        break;
                    }
                }
            }
        }
    }
    if res == 3 {
        res = -1;
    }
    res
}

pub fn script_op7a(c: &mut Ctx, a: u32, id: i32, signal_entry: i32) -> i32 {
    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    let mut idx: i32 = -1;
    if ty < 7 && ty >= 5 {
        let pool = c.word(a + actor::COMPACT_EXTRA_POOL);
        if pool != 0 {
            for i in 0..8u32 {
                let t = pool + line_pool::TARGETS + i * target::SIZE;
                if c.u16(t + target::ACTOR_ID) as i32 == id {
                    idx = i as i32;
                }
            }
            if idx < 0 {
                for i in 0..8u32 {
                    let t = pool + line_pool::TARGETS + i * target::SIZE;
                    if c.u16(t + target::ACTOR_ID) == 0xFFFF || c.u16(t + target::SIGNAL_ENTRY) == 0 {
                        idx = i as i32;
                    }
                }
            }
            if idx >= 0 {
                let t = pool + line_pool::TARGETS + (idx as u32) * target::SIZE;
                c.set_u16(t + target::ACTOR_ID, id as u16);
                c.set_u16(t + target::SIGNAL_ENTRY, signal_entry as u16);
                c.set_u8(t + target::SIDE, 3);
            }
        }
    }
    if idx >= 0 {
        1
    } else {
        0
    }
}

pub fn atel_set_line_table(c: &mut Ctx, a: u32, v: u32) {
    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    if ty < 7 && ty >= 5 {
        c.set_word(a + actor::COMPACT_EXTRA_POOL, v);
    }
    atel_free_line_signals(c, a);
    atel_reset_line_table(c, a);
}

pub fn atel_init_free_signals(c: &mut Ctx, a: u32) {
    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    if ty < 7 && ty >= 5 {
        c.set_word(a + actor::COMPACT_EXTRA_POOL, 0);
        push_free_nodes(c, a, a + actor::COMPACT_SIGNAL_NODES, 8);
        return;
    }
    push_free_nodes(c, a, a + actor::SIGNAL_NODES, 16);
}

pub fn atel_get_battle_id_adrs2(_c: &mut Ctx, a: u32) -> u32 {
    a + actor::BATTLE_CHARACTER_ID
}

pub fn atel_get_battle_id_adrs(c: &mut Ctx, id: i32) -> u32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    atel_get_battle_id_adrs2(c, a)
}

/// Sets the three flags and the position of one actor for its type (C switch, types 1 to 6).
fn reset_position(c: &mut Ctx, a: u32, pos: u32, ty: i32) {
    c.set_u16(pos + state::TARGET_ACTOR, 0xFFFF);
    c.set_float(pos + state::X, 0.0);
    c.set_float(pos + state::Y, 0.0);
    c.set_float(pos + state::Z, 0.0);
    c.set_float(pos + state::SPEED, 0.0);
    c.set_float(pos + state::HALF_HEIGHT, 0.0);
    c.set_float(pos + state::PX, 0.0);
    c.set_float(pos + state::PY, 0.0);
    c.set_float(pos + state::PZ, 0.0);
    c.set_float(pos + state::INTERACTION_HALF_HEIGHT, -1.0);
    c.set_float(pos + state::MOVE_YAW, 0.0);
    c.set_float(pos + state::MOVE_PITCH, 0.0);
    c.set_float(pos + state::ROT_PITCH, 0.0);
    c.set_float(pos + state::ROT_YAW, 0.0);
    c.set_float(pos + state::ROT_ROLL, 0.0);
    c.set_float(pos + state::FACING_ANGLE, 1.0471976f32);
    c.set_float(pos + state::F4C, 1.0471976f32);
    if ty == 1 {
        c.set_float(pos + state::F44, 1.0);
        c.set_float(pos + state::RADIUS, 2.0);
        c.set_float(pos + state::CONTACT_RADIUS, 1.5);
        c.set_float(pos + state::HALF_HEIGHT, 5.0);
        c.set_u16(a + actor::MOVEMENT_DELAY_FRAMES, 10);
        for i in (0..4u32).rev() {
            c.set_int(a + actor::SCRIPT_ARGS + 4 * i, 0);
        }
        c.set_int(a + actor::SCRIPT_SCALAR, 0);
    } else {
        c.set_float(pos + state::HALF_HEIGHT, -1.0);
        c.set_float(pos + state::CONTACT_RADIUS, 1.0);
        c.set_float(pos + state::RADIUS, 0.0);
        c.set_float(pos + state::F44, 0.0);
    }
}

pub fn atel_init_basic_work(c: &mut Ctx, arg: u32, clear_my_work: i32) {
    let flag = c.int(arg);
    let id = c.int(arg + 4);
    let p2 = c.int(arg + 8);
    let p3 = c.int(arg + 12);
    let p4 = c.int(arg + 16);
    let hdr = c.word(arg + 20);
    let blob = c.word(arg + 24);
    let w1c = c.int(arg + 28);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    c.set_word(a + actor::BLOB, blob);
    c.set_int(a + actor::W8, w1c);
    c.set_word(a + actor::HDR, hdr);
    c.set_u16(a + actor::ID, id as u16);
    for i in (0..8u32).rev() {
        c.set_word(a + actor::DEBUG_BUFFERS + 4 * i, 0);
    }
    if flag == 0 {
        return;
    }
    // config.origin.controller (low nibble) and config.origin.bin (high nibble) of byte 0xae
    let b = c.u8(a + actor::CONFIG_CONTROLLER_BIN);
    c.set_u8(a + actor::CONFIG_CONTROLLER_BIN, (b & 0xF0) | ((p2 as u8) & 0x0F));
    let b = c.u8(a + actor::CONFIG_CONTROLLER_BIN);
    c.set_u8(a + actor::CONFIG_CONTROLLER_BIN, (b & 0x0F) | (((p3 as u8) & 0x0F) << 4));
    c.set_word(a + actor::LOCAL_VARS, 0);
    call::<()>(c, F_AtelClearStack, &[(a + actor::STACK).into()]);
    let h = c.word(a + actor::HDR);
    for i in (0..4u32).rev() {
        c.set_int(a + actor::INT_REGS + 4 * i, 0);
    }
    for i in (0..10u32).rev() {
        c.set_float(a + actor::FLOAT_REGS + 4 * i, 0.0);
    }
    let ty = c.u8(h);
    if ty == 5 || ty == 6 {
        for j in 0..2i32 {
            let b = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), j.into()]);
            c.set_u16(b + bind::CONTROLLER, p2 as u16);
            c.set_u16(b + bind::BIN, p3 as u16);
            c.set_u16(b + bind::INDEX, p4 as u16);
            call::<()>(c, F_AtelResetLevel, &[a.into(), j.into()]);
        }
    } else {
        for j in 0..9i32 {
            let b = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), j.into()]);
            c.set_u16(b + bind::CONTROLLER, p2 as u16);
            c.set_u16(b + bind::BIN, p3 as u16);
            c.set_u16(b + bind::INDEX, p4 as u16);
            call::<()>(c, F_AtelResetLevel, &[a.into(), j.into()]);
            let t = c.u8(c.word(a + actor::HDR));
            if t == 1 {
                call::<()>(c, F_AtelInitLevelMoveParams, &[a.into(), b.into(), j.into()]);
            }
        }
    }
    call::<()>(c, F_AtelSetActorSpeed, &[id.into(), 1.0f32.into()]);

    let f34 = a + actor::FLAGS34;
    put(c, f34, 1, 1, 1); // enabled
    put(c, f34, 2, 1, 1); // battleResumed
    put(c, f34, 3, 1, 1); // acceptsSignals
    put(c, f34, 4, 1, 0); // initDone
    put(c, f34, 5, 1, 0); // userControlled
    put(c, f34, 6, 1, 0); // touching
    put(c, f34, 7, 1, 0); // triggerEnabled
    put(c, f34, 8, 1, 0); // insideBox
    put(c, f34, 0, 1, 0); // b0
    put(c, f34, 9, 1, 0); // ucEnabled
    put(c, f34, 19, 1, 0); // ucCtrlCharEnabled
    put(c, f34, 10, 3, 1); // execState
    put(c, f34, 13, 2, 0); // triggerMode
    put(c, f34, 15, 1, 0); // b15
    put(c, f34, 16, 1, 0); // triggerDirty
    put(c, f34, 17, 2, 3); // crossingSide
    put(c, f34, 20, 1, 0); // cameraAttached
    put(c, f34, 21, 1, 0); // b21

    let f38 = a + actor::FLAGS38;
    put(c, f38, 0, 1, 0);
    put(c, f38, 1, 1, 0);
    put(c, f38, 2, 1, 0);
    put(c, f38, 3, 1, 0);
    put(c, f38, 4, 1, 0);
    put(c, f38, 5, 1, 1);
    put(c, f38, 6, 1, 0);
    put(c, f38, 7, 1, 0);
    put(c, f38, 8, 1, 0);
    put(c, f38, 9, 1, 0);
    put(c, f38, 10, 1, 0);
    put(c, f38, 11, 1, 0);
    put(c, f38, 12, 1, 0);

    c.set_u8(a + actor::EVENT_LINK_FLAGS, 0);
    c.set_u8(a + actor::SLOT_IDX, 0);
    c.set_word(a + actor::SIGNALS_PREV, 0);
    c.set_word(a + actor::SIGNALS_FIRST, 0);
    c.set_word(a + actor::FREE_SIGNALS + 4, 0);
    c.set_word(a + actor::FREE_SIGNALS, 0);
    c.set_word(a + actor::ACTIVE_SIGNAL, 0);
    c.set_word(a + actor::GUIDE_MAP_FLAGS, 0);

    let cur = c.word(g_AtelCurCtrlWork);
    if c.u16(cur + ctrl::CONTROLLER_ID) < 2 {
        put(c, f34, 22, 1, 0);
    } else {
        put(c, f34, 22, 1, 1);
    }
    put(c, f34, 23, 2, 0); // activeCycles
    put(c, f34, 25, 2, 0); // queuedCycles
    put(c, f34, 27, 1, 1); // minimapVisible
    put(c, f34, 28, 1, 0); // propagateCycle
    put(c, f34, 29, 2, 0); // savedMotionGroups
    put(c, f34, 31, 1, 0); // runInBattleEnd

    c.set_u8(a + actor::SOUND_ID, 0xF);
    c.set_word(a + actor::BOUND_PC_ID, 0xFFFF_FFFF);
    c.set_float(a + actor::FRAME_SCALE, 1.0);
    c.set_word(a + actor::SYSTEM_ENTRIES, 0);
    c.set_u8(a + actor::BINDING_TYPE, 0);
    c.set_u16(a + actor::BINDING_ID, 0);
    c.set_word(a + actor::CHARACTER, 0);
    c.set_float(a + actor::FRAME_ACCUMULATOR, 0.0);
    c.set_int(a + actor::CAMERA_HANDLE, 0);
    c.set_u8(a + actor::CONFIG_BAD, 0);

    let ty = c.u8(c.word(a + actor::HDR)) as i32;
    let pos = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    match ty {
        4 => put(c, f34, 7, 1, 1),
        1 => {
            for i in 0..2u32 {
                c.set_word(a + actor::ATTACH_CHARACTERS + 4 * i, 0);
                c.set_word(a + actor::ATTACH_ELEMENT_IDS + 4 * i, 0);
                c.set_u16(a + actor::MODEL_IDS + 2 * i, 0);
                let clip = a + actor::CLIP_FLAGS + 4 * i;
                put(c, clip, 0, 1, 1); // enabled
                put(c, clip, 1, 1, 0); // mode
                put(c, clip, 2, 30, 0); // rest
            }
            c.set_u16(a + actor::ATTACHMENT_MASK, 0);
            put(c, f34, 7, 1, 1);
            for i in 0..4u32 {
                let p = a + actor::PARTICLES + 16 * i;
                c.set_float(p + 4, 0.0);
                c.set_float(p + 8, 0.0);
                c.set_u16(p, 0);
                c.set_u16(p + 2, 0);
                c.set_float(p + 12, 0.0);
            }
            reset_position(c, a, pos, ty);
        }
        2 | 3 | 5 | 6 => reset_position(c, a, pos, ty),
        _ => {}
    }

    let ht = c.u8(hdr);
    match ht {
        1 => c.set_u8(a + actor::SYSTEM_EVENT_MASK, 0xF7),
        4 => c.set_u8(a + actor::SYSTEM_EVENT_MASK, 0),
        2 | 3 | 5 | 6 => c.set_u8(a + actor::SYSTEM_EVENT_MASK, 0xFF),
        _ => {}
    }
    atel_init_free_signals(c, a);
    if clear_my_work != 0 {
        atel_clear_actor_local_vars(c, a);
    }
    let b0 = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), 0i32.into()]);
    let controller = c.u16(b0 + bind::CONTROLLER) as i32;
    let bin = c.u16(b0 + bind::BIN) as i32;
    let index = c.u16(b0 + bind::INDEX) as i32;
    with_stack(c, 0x20, |c, sig| {
        c.set_int(sig, 0xFFFF);
        c.set_int(sig + 0x14, controller);
        c.set_int(sig + 0x18, bin);
        c.set_int(sig + 0x1c, index);
        c.set_int(sig + 0x0c, 7);
        c.set_int(sig + 0x04, id);
        c.set_int(sig + 0x08, 0);
        c.set_int(sig + 0x10, 0);
        call::<i32>(c, F_AtelRegistSignal2, &[sig.into()]);
        c.set_int(sig + 0x0c, 0);
        c.set_int(sig + 0x10, 1);
        call::<i32>(c, F_AtelRegistSignal2, &[sig.into()]);
    });
    call::<()>(c, F_AtelDecodeSignal, &[id.into(), 10i32.into()]);
}

pub fn atel_get_my_buffer_size(c: &mut Ctx, bin: u32) -> i32 {
    let count = call::<i32>(c, F_AtelGetActorNumber, &[bin.into()]);
    let mut size: i32 = 0;
    for i in 0..count {
        let hdr = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), i.into()]);
        let local_bytes = c.int(hdr + actor_hdr::LOCAL_BYTES);
        size = size.wrapping_add((local_bytes.wrapping_add(15) / 16).wrapping_mul(16));
    }
    size
}

pub fn atel_init_source_code_debug_work(c: &mut Ctx, id: i32, src: u32) {
    if src != 0 {
        let x = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let count = c.int(src + dbg::COUNT);
        let mut i = count.wrapping_sub(1);
        i = if i >= 0 {
            if i < 8 {
                i
            } else {
                7
            }
        } else {
            0
        };
        while i >= 0 {
            let buffer = c.word(src + dbg::ENTRIES + (i as u32) * dbg::ENTRY_SIZE);
            c.set_word(x + actor::DEBUG_BUFFERS + 4 * (i as u32), buffer);
            i -= 1;
        }
    }
}

pub fn atel_remove_ctrl_work(c: &mut Ctx, i: i32) {
    let r = call::<u32>(c, F_AtelGetCtrlWork, &[i.into()]);
    let w = c.word(r + ctrl::FLAGS);
    c.set_word(r + ctrl::FLAGS, w & !1u32);
    c.set_word(r + ctrl::SCRIPT, 0);
}

pub fn event_set_player(c: &mut Ctx, id: i32) {
    let cur = c.word(g_AtelCurCtrlWork);
    c.set_u16(cur + ctrl::CONTROLLED_ACTOR_ID, id as u16);
    if id != 0xFFFF {
        let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
        let s = c.word(g_AtelCurCtrlWork);
        let x = c.float(st + state::X);
        let y = c.float(st + state::Y);
        let z = c.float(st + state::Z);
        c.set_float(s + ctrl::MOTION_PREVIOUS, x);
        c.set_float(s + ctrl::MOTION_PREVIOUS + 4, y);
        c.set_float(s + ctrl::MOTION_PREVIOUS + 8, z);
        c.set_float(s + ctrl::MOTION_CURRENT, x);
        c.set_float(s + ctrl::MOTION_CURRENT + 4, y);
        c.set_float(s + ctrl::MOTION_CURRENT + 8, z);
    }
}

pub fn atel_reset_msg_window_bank(c: &mut Ctx, mode: i32) {
    let old = call::<i32>(c, F_AtelGetMenuExecStatus, &[]);
    call::<()>(c, F_AtelSetMenuExecStatus, &[mode.into()]);
    for i in 0..8i32 {
        let w = call::<u32>(c, F_AtelGetMesWinWork, &[i.into()]);
        c.set_u16(w + win::X, 0);
        c.set_u16(w + win::Y, 0);
        c.set_u16(w + win::WIDTH, 0x200);
        c.set_u16(w + win::HEIGHT, 0x1A0);
        c.set_word(w + win::COL, 0x5000_0080);
        c.set_int(w + win::EXTRA_TYPE_FLAGS, 0);
        c.set_word(w + win::MESSAGE, g_AtelEmptyMessage);
        c.set_u16(w + win::STATUS, 0);
        c.set_u16(w + win::OPTIONS, 0);
        c.set_u8(w + win::ALIGNMENT, 0);
        c.set_u8(w + win::FLAGS, 0);
        c.set_u8(w + win::INITIAL_CHOICE, 0);
        c.set_u8(w + win::CANCEL_CHOICE, 0);
    }
    call::<()>(c, F_AtelSetMenuExecStatus, &[old.into()]);
}

pub fn atel_reset_msg_window_banks(c: &mut Ctx) {
    for i in 0..2i32 {
        atel_reset_msg_window_bank(c, i);
    }
}

pub fn atel_get_window_status(c: &mut Ctx, id: i32) -> i32 {
    let w = call::<u32>(c, F_AtelGetMesWinWork, &[id.into()]);
    c.u16(w + win::STATUS) as i32
}

pub fn atel_update_window_status(c: &mut Ctx) {
    let mut active_window: i32 = 0;
    let mut refresh: i32 = 0;
    let mut has_selection: i32 = 0;
    for i in 0..8i32 {
        let w = call::<u32>(c, F_AtelGetMesWinWork, &[i.into()]);
        let st = call::<i32>(c, F_TOGetWindowStatus, &[i.into()]) as u16;
        c.set_u16(w + win::STATUS, st);
        if c.u16(w + win::STATUS) == 4 {
            c.set_u16(w + win::STATUS, 0);
        }
        if c.u16(w + win::STATUS) != 0 && (c.u8(w + win::FLAGS) & 2) != 0 {
            has_selection = 1;
        }
        if c.u16(w + win::STATUS) == 2 && (c.u8(w + win::FLAGS) & 0x32) != 0 {
            active_window = i;
        }
    }
    let cur = c.word(g_AtelCurCtrlWork);
    if c.u16(cur + ctrl::CONTROLLER_ID) == 0 {
        if c.u8(cur + ctrl::B1EA) != 0
            && (call::<i32>(c, F_AtelCheckMenuOtakaraFlag, &[]) as i8) == 0
            && call::<i32>(c, F_AtelGetMenuExecStatus, &[]) == 0
            && call::<i32>(c, F_MsBattleCheck_thunk, &[]) == 0
        {
            let cur = c.word(g_AtelCurCtrlWork);
            let mut cnt = c.u8(cur + ctrl::B1EA) as i32;
            cnt -= 1;
            if cnt == 0 {
                put(c, cur + ctrl::FLAGS, 31, 1, 0);
                refresh = 1;
            }
            if cnt < 0 {
                cnt = 0;
            }
            c.set_u8(cur + ctrl::B1EA, cnt as u8);
        }
        let cur = c.word(g_AtelCurCtrlWork);
        if get(c, cur + ctrl::FLAGS, 10, 1) != has_selection as u32 {
            if (c.word(cur + ctrl::FLAGS) & 0x800) == 0 {
                put(c, cur + ctrl::FLAGS, 10, 1, 0);
            } else {
                put(c, cur + ctrl::FLAGS, 10, 1, has_selection as u32);
            }
            refresh = 1;
        }
        if refresh != 0 {
            atel_uc_restore(c);
        }
        let cur = c.word(g_AtelCurCtrlWork);
        let v = ((c.word(cur + ctrl::FLAGS) & 0x402) != 2) as u32;
        put(c, cur + ctrl::FLAGS, 28, 1, v);
    }
    call::<()>(c, F_TOSetMessageWindowFocus, &[active_window.into()]);
}

pub fn atel_windows_busy(c: &mut Ctx) -> i32 {
    for i in 0..8i32 {
        let w = call::<u32>(c, F_AtelGetMesWinWork, &[i.into()]);
        let s = c.u16(w + win::STATUS) as i32 - 1;
        if (s as u32) < 2 {
            let flags = c.u8(w + win::FLAGS);
            if flags & 0x22 != 0 {
                return 2;
            }
            if c.u16(w + win::OPTIONS) != 0 {
                return 1;
            }
            if flags & 0x10 != 0 {
                return 1;
            }
        }
    }
    0
}

pub fn atel_set_vibrate_stream_ext(c: &mut Ctx, v: u32) {
    let cur = c.word(g_AtelCurCtrlWork);
    c.set_word(cur + ctrl::RUMBLE_BANK, v);
}

/// Resets a control work and returns it.
pub fn atel_require_ctrl_work(c: &mut Ctx, a0: i32, a1: u32, actor_work: u32, actor_work_size: i32) -> u32 {
    let r = call::<u32>(c, F_AtelGetCtrlWork, &[a0.into()]);
    let fl = r + ctrl::FLAGS;
    put(c, fl, 0, 1, 0); // b0
    put(c, fl, 2, 1, 0); // b2
    put(c, fl, 3, 1, 0); // b3
    put(c, fl, 7, 1, 1); // b7
    put(c, fl, 21, 1, 0); // b21
    put(c, fl, 4, 1, 0); // b4
    put(c, fl, 8, 1, 0); // b8
    put(c, fl, 9, 1, 0); // b9
    put(c, fl, 14, 1, 0); // b14
    put(c, fl, 15, 1, 1); // b15
    put(c, fl, 10, 1, 0); // b10
    put(c, fl, 26, 1, 0); // b26
    put(c, fl, 31, 1, 0); // b31
    put(c, fl, 11, 1, 1); // b11
    put(c, fl, 24, 2, 0); // b24_25
    put(c, fl, 22, 1, 1); // b22
    put(c, fl, 1, 1, 0); // b1
    put(c, fl, 5, 1, 0); // b5
    put(c, fl, 6, 1, 0); // b6
    put(c, fl, 12, 1, 1); // b12
    put(c, fl, 13, 1, 0); // b13
    put(c, fl, 16, 1, 0); // b16
    put(c, fl, 17, 1, 0); // b17
    put(c, fl, 18, 1, 0); // b18
    put(c, fl, 19, 1, 1); // b19
    put(c, fl, 23, 1, 1); // b23
    put(c, fl, 27, 1, 0); // b27
    let f210 = r + ctrl::F210;
    put(c, f210, 0, 1, 1);
    put(c, f210, 1, 1, 0);
    put(c, f210, 2, 1, 0);
    put(c, f210, 3, 1, 1);
    put(c, f210, 4, 1, 0);
    put(c, f210, 5, 1, 0);
    c.set_word(r + ctrl::ACTOR_WORK, actor_work);
    c.set_int(r + ctrl::ACTOR_WORK_SIZE, actor_work_size);
    c.set_word(r + ctrl::ON_INIT, F_AtelExecInitFunc);
    c.set_u16(r + ctrl::H4, 4);
    c.set_u16(r + ctrl::H6, 2);
    c.set_u8(r + ctrl::LAST_LOVE_PARAM_ID, 0xFF);
    c.set_int(r + ctrl::W20C, 0);
    c.set_word(r + ctrl::GET_ACTOR, 0);
    c.set_word(r + ctrl::ON_OPCODE, 0);
    c.set_word(r + ctrl::SAVE_VARS, 0);
    c.set_word(r + ctrl::EXTERNAL_VARS, 0);
    c.set_word(r + ctrl::ON_EVENT, 0);
    c.set_word(r + ctrl::BEFORE_EXEC, 0);
    c.set_word(r + ctrl::AFTER_EXEC, 0);
    c.set_word(r + ctrl::ALLOW_SIGNAL, 0);
    c.set_word(r + ctrl::MESSAGES, 0);
    c.set_u16(r + ctrl::CONTROLLER_ID, a0 as u16);
    c.set_word(r + ctrl::RUMBLE_BANK, 0);
    c.set_u8(r + ctrl::B1EA, 0);
    c.set_int(r + ctrl::W200, 0);
    c.set_word(r + ctrl::SEP_HEADER, 0);
    c.set_word(r + ctrl::SCRIPTS, 0);
    c.set_word(r + ctrl::SCRIPT_FLAGS, 0);
    c.set_word(r + ctrl::ACTIVE_FRAMES, 0);
    c.set_word(r + ctrl::RESOLVE_LOCAL, 0);
    c.set_u8(r + ctrl::B08, 0);
    c.set_u16(r + ctrl::CONTROLLED_ACTOR_ID, 0xFFFF);
    c.set_word(r + ctrl::SCRIPT, a1);
    c.set_float(r + ctrl::MOTION_PREVIOUS, 0.0);
    c.set_float(r + ctrl::MOTION_PREVIOUS + 4, 0.0);
    c.set_float(r + ctrl::MOTION_PREVIOUS + 8, 0.0);
    c.set_float(r + ctrl::MOTION_PREVIOUS + 12, 1.0);
    c.set_float(r + ctrl::MOTION_CURRENT + 12, 1.0);
    c.set_u16(r + ctrl::INTERACTION_ACTOR_ID, 0xFFFF);
    put(c, fl, 28, 1, 1);
    put(c, fl, 29, 1, 1);
    put(c, fl, 30, 1, 0);
    put(c, f210, 6, 1, 1);
    c.set_int(r + ctrl::W214, -1);
    c.set_float(r + ctrl::MOTION_CURRENT, 0.0);
    c.set_float(r + ctrl::MOTION_CURRENT + 4, 0.0);
    c.set_float(r + ctrl::MOTION_CURRENT + 8, 0.0);
    c.set_u8(r + ctrl::INTERACTION_ACTIVE, 0);
    c.set_float(r + ctrl::INTERACTION_SCORE, 0.0);
    c.set_float(r + ctrl::INTERACTION_RADIUS_BONUS, 0.0);
    c.set_float(r + ctrl::F208, 0.0);
    if a1 != 0 {
        let n = call::<i32>(c, F_AtelGetActorNumber, &[a1.into()]);
        c.set_u16(r + ctrl::ACTOR_COUNT, n as u16);
        let ns = call::<i32>(c, F_AtelGetNamespaceNumber, &[a1.into()]);
        c.set_u16(r + ctrl::NAMESPACE_COUNT, ns as u16);
        let ac = c.u16(r + ctrl::ACTOR_COUNT);
        c.set_u16(r + ctrl::H12, ac);
        let ln = call::<i32>(c, F_AtelGetLineNumber, &[a1.into()]);
        c.set_u16(r + ctrl::LINE_COUNT, ln as u16);
        let el = call::<i32>(c, F_AtelGetELineNumber, &[a1.into()]);
        c.set_u16(r + ctrl::EVENT_LINE_COUNT, el as u16);
        let bg = call::<i32>(c, F_AtelGetBgNumber, &[a1.into()]);
        c.set_u16(r + ctrl::BACKGROUND_COUNT, bg as u16);
    } else {
        c.set_u16(r + ctrl::ACTOR_COUNT, 0);
        c.set_u16(r + ctrl::NAMESPACE_COUNT, 0);
        c.set_u16(r + ctrl::H12, 0);
        c.set_u16(r + ctrl::LINE_COUNT, 0);
        c.set_u16(r + ctrl::EVENT_LINE_COUNT, 0);
        c.set_u16(r + ctrl::BACKGROUND_COUNT, 0);
    }
    atel_clear_ctrl_break_pointers(c, a0);
    for i in 0..32u32 {
        c.set_u8(r + ctrl::SUB_A4 + 8 * i, 0);
        c.set_u8(r + ctrl::SUB_A4 + 8 * i + 1, 0);
    }
    for i in (0..8u32).rev() {
        c.set_word(r + ctrl::PAIRS_1A4 + 8 * i, 0);
    }
    call::<()>(c, F_AtelClearBasicWorkCache, &[]);
    r
}

pub fn atel_set_up_ctrl_work(c: &mut Ctx, i: i32) {
    let w = call::<u32>(c, F_AtelGetCtrlWork, &[i.into()]);
    let f = c.word(w + ctrl::FLAGS);
    c.set_word(w + ctrl::FLAGS, f | 1);
    if c.word(w + ctrl::ACTOR_WORK) == 0 {
        call::<i32>(c, F_AtelReportError, &[0u32.into(), 8i32.into()]);
    }
    if c.word(w + ctrl::GET_ACTOR) == 0 {
        c.set_word(w + ctrl::GET_ACTOR, F_AtelGetBasicWork);
    }
    if c.word(w + ctrl::SAVE_VARS) == 0 {
        let ev = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        c.set_word(w + ctrl::SAVE_VARS, ev + save::EVENT_VARS);
    }
    if c.word(w + ctrl::ON_EVENT) == 0 {
        c.set_word(w + ctrl::ON_EVENT, F_Atel_CtrlExec);
    }
    if c.word(w + ctrl::BEFORE_EXEC) == 0 {
        c.set_word(w + ctrl::BEFORE_EXEC, F_Atel_WorkerPlaceChr);
    }
    if c.word(w + ctrl::AFTER_EXEC) == 0 {
        c.set_word(w + ctrl::AFTER_EXEC, F_Atel_WorkerFrame);
    }
    if c.word(w + ctrl::ALLOW_SIGNAL) == 0 {
        c.set_word(w + ctrl::ALLOW_SIGNAL, F_AtelAllowSignalDefault);
    }
}

pub fn atel_clear_ctrl_work_active(c: &mut Ctx, id: i32) {
    call::<()>(c, F_AtelClearBasicWorkCache, &[]);
    let r = call::<u32>(c, F_AtelGetCtrlWork, &[id.into()]);
    c.set_word(r + ctrl::ACTIVE_FRAMES, 0);
    let w = c.word(r + ctrl::FLAGS);
    c.set_word(r + ctrl::FLAGS, w & !1u32);
}

pub fn atel_get_ctrl_work_status(c: &mut Ctx, id: i32) -> i32 {
    let r = call::<u32>(c, F_AtelGetCtrlWork, &[id.into()]);
    (c.u8(r + ctrl::FLAGS) & 1) as i32
}

pub fn atel_uc_off(c: &mut Ctx) {
    let cur = c.word(g_AtelCurCtrlWork);
    let total = call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[cur.into()]);
    for i in 0..total {
        let ty = call::<i32>(c, F_AtelGetActorType, &[i.into()]);
        if ty == 1 {
            let a = call::<u32>(c, F_AtelGetBasicWork, &[i.into()]);
            let pos = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
            if c.u8(a + actor::BINDING_TYPE) as i32 == ty && (c.word(a + actor::FLAGS34) & 0x20) != 0 {
                put(c, a + actor::FLAGS34, 5, 1, 0);
                c.set_float(pos + state::SPEED, 0.0);
                let chr = c.word(a + actor::CHARACTER);
                if chr != 0 {
                    call::<()>(c, F_Ch_SetSp, &[chr.into(), 0.0f32.into()]);
                }
            }
        }
    }
    call::<()>(c, F_Sg_SetPlayer, &[0u32.into()]);
    let cur = c.word(g_AtelCurCtrlWork);
    put(c, cur + ctrl::FLAGS, 1, 1, 0);
}

pub fn atel_uc_on(c: &mut Ctx) {
    let mut set: i32 = 0;
    let cur = c.word(g_AtelCurCtrlWork);
    let total = call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[cur.into()]);
    if (c.word(cur + ctrl::FLAGS) & 0x84000400) == 0 {
        for i in 0..total {
            if call::<i32>(c, F_AtelGetActorType, &[i.into()]) == 1 {
                let a = call::<u32>(c, F_AtelGetBasicWork, &[i.into()]);
                let cur2 = c.word(g_AtelCurCtrlWork);
                let flags34 = c.word(a + actor::FLAGS34);
                let ok = if (c.word(cur2 + ctrl::FLAGS) & 0x20) != 0 {
                    (flags34 >> 19) & 1
                } else {
                    (flags34 >> 9) & 1
                };
                if c.u8(a + actor::BINDING_TYPE) == 1 && c.word(a + actor::BOUND_PC_ID) != 0xFFFF_FFFF && ok != 0 {
                    put(c, a + actor::FLAGS34, 5, 1, 1);
                    let cur3 = c.word(g_AtelCurCtrlWork);
                    if c.u16(a + actor::ID) == c.u16(cur3 + ctrl::CONTROLLED_ACTOR_ID) && c.word(a + actor::CHARACTER) != 0 {
                        let chr = c.word(a + actor::CHARACTER);
                        call::<()>(c, F_Sg_SetPlayer, &[chr.into()]);
                        set = 1;
                    }
                }
            }
        }
    }
    if set == 0 {
        call::<()>(c, F_Sg_SetPlayer, &[0u32.into()]);
    }
    let cur = c.word(g_AtelCurCtrlWork);
    put(c, cur + ctrl::FLAGS, 1, 1, 1);
}

pub fn atel_uc_resume(c: &mut Ctx) {
    let cur = c.word(g_AtelCurCtrlWork);
    let f = (c.word(cur + ctrl::FLAGS) & 0x22) != 0;
    atel_uc_off(c);
    let cur = c.word(g_AtelCurCtrlWork);
    if (c.word(cur + ctrl::FLAGS) & 0x84000400) == 0 && f {
        atel_uc_on(c);
    }
}

pub fn atel_uc_restore(c: &mut Ctx) {
    let cur = c.word(g_AtelCurCtrlWork);
    let f = (c.word(cur + ctrl::FLAGS) >> 1) & 1;
    atel_uc_resume(c);
    let cur = c.word(g_AtelCurCtrlWork);
    put(c, cur + ctrl::FLAGS, 1, 1, f);
}

pub fn atel_set_actor_uc_enable(c: &mut Ctx, a: u32, on: i32) -> i32 {
    put(c, a + actor::FLAGS34, 9, 1, if on != 0 { 1 } else { 0 });
    get(c, a + actor::FLAGS34, 9, 1) as i32
}

pub fn atel_set_actor_uc_enable_ctrl_char(c: &mut Ctx, a: u32, on: i32) -> i32 {
    put(c, a + actor::FLAGS34, 19, 1, if on != 0 { 1 } else { 0 });
    get(c, a + actor::FLAGS34, 19, 1) as i32
}

pub fn atel_get_now_ctrl_top_id(c: &mut Ctx) -> i32 {
    let cur = c.word(g_AtelCurCtrlWork);
    let mut h = c.u16(cur + ctrl::CONTROLLED_ACTOR_ID) as i32;
    if h == 0xFFFF {
        h = -1;
    }
    h
}

pub fn atel_event_get_now_ctrl_top_id(c: &mut Ctx) -> i32 {
    let a = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let r = atel_get_now_ctrl_top_id(c);
    call::<u32>(c, F_AtelSetCurrentCtrl, &[a.into()]);
    r
}

pub fn atel_get_total_actor_number(c: &mut Ctx) -> i32 {
    let cur = c.word(g_AtelCurCtrlWork);
    call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[cur.into()]);
    let cur = c.word(g_AtelCurCtrlWork);
    c.u16(cur + ctrl::ACTOR_COUNT) as i32
}

pub fn atel_get_total_actor_number2(c: &mut Ctx) -> i32 {
    let s = c.word(g_AtelCurCtrlWork);
    let a = c.u16(s + ctrl::LINE_COUNT) as i32;
    let cc = c.u16(s + ctrl::BACKGROUND_COUNT) as i32;
    let b = c.u16(s + ctrl::EVENT_LINE_COUNT) as i32;
    let total = call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[s.into()]);
    total.wrapping_sub(a.wrapping_add(b).wrapping_add(cc))
}

pub fn atel_get_actor_id(c: &mut Ctx, a: u32) -> i32 {
    c.u16(a + actor::ID) as i32
}

pub fn atel_get_actor_controller(c: &mut Ctx, a: u32) -> i32 {
    (c.u16(a + actor::CONFIG_CONTROLLER_BIN) & 0xF) as i32
}

pub fn atel_get_actor_bin(c: &mut Ctx, a: u32) -> i32 {
    ((c.word(a + actor::CONFIG) >> 20) & 0xF) as i32
}

pub fn atel_set_ctrl_char(c: &mut Ctx, v: i32) {
    let mut v = v;
    let cur = c.word(g_AtelCurCtrlWork);
    if v >= 0 {
        if (c.word(cur + ctrl::FLAGS) & 0x40) == 0 {
            let w = c.word(cur + ctrl::FLAGS);
            c.set_word(cur + ctrl::FLAGS, w | 0x40);
            let sel = c.u16(cur + ctrl::CONTROLLED_ACTOR_ID);
            c.set_u16(cur + ctrl::SAVED_ACTOR_ID, sel);
        }
    } else if (c.word(cur + ctrl::FLAGS) & 0x40) != 0 {
        v = c.u16(cur + ctrl::SAVED_ACTOR_ID) as i32;
        let w = c.word(cur + ctrl::FLAGS);
        c.set_word(cur + ctrl::FLAGS, w & !0x40u32);
    } else {
        v = -1;
    }
    let cur = c.word(g_AtelCurCtrlWork);
    if c.u16(cur + ctrl::CONTROLLED_ACTOR_ID) != 0xFFFF {
        let sel = c.u16(cur + ctrl::CONTROLLED_ACTOR_ID) as i32;
        let a = call::<u32>(c, F_AtelGetBasicWork, &[sel.into()]);
        atel_set_actor_uc_enable_ctrl_char(c, a, 0);
        atel_uc_restore(c);
    }
    if v >= 0 && v != 0xFFFF {
        event_set_player(c, v);
        let a = call::<u32>(c, F_AtelGetBasicWork, &[v.into()]);
        atel_set_actor_uc_enable_ctrl_char(c, a, 1);
        let cur = c.word(g_AtelCurCtrlWork);
        let w = c.word(cur + ctrl::FLAGS);
        c.set_word(cur + ctrl::FLAGS, w | 0x20);
    } else {
        let cur = c.word(g_AtelCurCtrlWork);
        let w = c.word(cur + ctrl::FLAGS);
        c.set_word(cur + ctrl::FLAGS, w & !0x20u32);
    }
    atel_uc_restore(c);
}

pub fn atel_exec_ctrl_works(c: &mut Ctx, from: i32, to: i32) {
    let saved = c.word(g_AtelCurCtrlWork);
    call::<()>(c, F_AtelUpdatePadState, &[]);
    for i in from..to {
        call::<u32>(c, F_AtelChangeCurrentCtrl, &[i.into()]);
        c.set_int(g_AtelCtrlWorkIndex, i);
        let cur = c.word(g_AtelCurCtrlWork);
        if c.u8(cur + ctrl::B08) < 3 {
            let cur = c.word(g_AtelCurCtrlWork);
            if (c.word(cur + ctrl::FLAGS) & 1) != 0 {
                let f = c.word(cur + ctrl::ON_EVENT);
                call::<()>(c, f, &[cur.into()]);
                let cur = c.word(g_AtelCurCtrlWork);
                if (c.word(cur + ctrl::FLAGS) & 8) != 0 {
                    let frames = c.word(cur + ctrl::ACTIVE_FRAMES);
                    c.set_word(cur + ctrl::ACTIVE_FRAMES, frames.wrapping_add(1));
                }
            }
            let cur = c.word(g_AtelCurCtrlWork);
            let b = c.u8(cur + ctrl::B08);
            if b == 1 || b == 2 {
                c.set_u8(cur + ctrl::B08, 3);
            }
        }
    }
    c.set_word(g_AtelCurCtrlWork, saved);
    atel_update_window_status(c);
}

pub fn atel_exec(c: &mut Ctx) {
    atel_exec_ctrl_works(c, 0, 6);
}

pub fn atel_menu_exec(c: &mut Ctx) {
    atel_exec_ctrl_works(c, 6, 7);
}

pub fn atel_init_actor(c: &mut Ctx) {
    let cur = c.word(g_AtelCurCtrlWork);
    let f = c.word(cur + ctrl::ON_INIT);
    if f != 0 {
        call::<()>(c, f, &[cur.into()]);
    }
}

pub fn atel_remove_total(c: &mut Ctx) {
    call::<()>(c, F_AtelRemoveActorBuffer, &[]);
}

pub fn atel_bind_actor_header(c: &mut Ctx, id: i32, bin: u32, aux: i32, index: i32) {
    let x = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let hdr = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), index.into()]);
    c.set_word(x + actor::BLOB, bin);
    c.set_int(x + actor::W8, aux);
    c.set_word(x + actor::HDR, hdr);
    for i in (0..8u32).rev() {
        c.set_word(x + actor::DEBUG_BUFFERS + 4 * i, 0);
    }
}

game! {
    F_AtelClearCtrlBreakPointers => atel_clear_ctrl_break_pointers(i32);
    F_AtelGetMyWorkSize => atel_get_my_work_size(i32) -> i32;
    F_AtelClearActorLocalVars => atel_clear_actor_local_vars(u32);
    F_AtelSetMyWorkAdrs => atel_set_my_work_adrs(i32, u32);
    F_AtelInitInternalActorWork => atel_init_internal_actor_work(i32);
    F_AtelGetEventMapCameraId => atel_get_event_map_camera_id() -> i32;
    F_AtelRequestMapCamera => atel_request_map_camera(u32) -> i32;
    F_Atel_FreeLineSignals => atel_free_line_signals(u32);
    F_Atel_ResetLineTable => atel_reset_line_table(u32);
    F_Script_LineActorSide => script_line_actor_side(u32, i32) -> i32;
    F_Script_Op7a => script_op7a(u32, i32, i32) -> i32;
    F_Atel_SetLineTable => atel_set_line_table(u32, u32);
    F_Atel_InitFreeSignals => atel_init_free_signals(u32);
    F_AtelGetBattleIdAdrs2 => atel_get_battle_id_adrs2(u32) -> u32;
    F_AtelGetBattleIdAdrs => atel_get_battle_id_adrs(i32) -> u32;
    F_AtelInitBasicWork => atel_init_basic_work(u32, i32);
    F_AtelGetMyBufferSize => atel_get_my_buffer_size(u32) -> i32;
    F_AtelInitSourceCodeDebugWork => atel_init_source_code_debug_work(i32, u32);
    F_AtelRemoveCtrlWork => atel_remove_ctrl_work(i32);
    F_Event_SetPlayer => event_set_player(i32);
    F_Atel_ResetMsgWindowBank => atel_reset_msg_window_bank(i32);
    F_AtelResetMsgWindowBanks => atel_reset_msg_window_banks();
    F_Atel_GetWindowStatus => atel_get_window_status(i32) -> i32;
    F_AtelUpdateWindowStatus => atel_update_window_status();
    F_Atel_WindowsBusy => atel_windows_busy() -> i32;
    F_AtelSetVibrateStreamExt => atel_set_vibrate_stream_ext(u32);
    F_AtelRequireCtrlWork => atel_require_ctrl_work(i32, u32, u32, i32) -> u32;
    F_AtelSetUpCtrlWork => atel_set_up_ctrl_work(i32);
    F_AtelClearCtrlWorkActive => atel_clear_ctrl_work_active(i32);
    F_AtelGetCtrlWorkStatus => atel_get_ctrl_work_status(i32) -> i32;
    F_AtelUcOff => atel_uc_off();
    F_AtelUcOn => atel_uc_on();
    F_Atel_UcResume => atel_uc_resume();
    F_Atel_UcRestore => atel_uc_restore();
    F_AtelSetActorUcEnable => atel_set_actor_uc_enable(u32, i32) -> i32;
    F_AtelSetActorUcEnableCtrlChar => atel_set_actor_uc_enable_ctrl_char(u32, i32) -> i32;
    F_AtelGetNowCtrlTopId => atel_get_now_ctrl_top_id() -> i32;
    F_AtelEventGetNowCtrlTopId => atel_event_get_now_ctrl_top_id() -> i32;
    F_AtelGetTotalActorNumber => atel_get_total_actor_number() -> i32;
    F_AtelGetTotalActorNumber2 => atel_get_total_actor_number2() -> i32;
    F_AtelGetActorId => atel_get_actor_id(u32) -> i32;
    F_AtelGetActorController => atel_get_actor_controller(u32) -> i32;
    F_AtelGetActorBin => atel_get_actor_bin(u32) -> i32;
    F_AtelSetCtrlChar => atel_set_ctrl_char(i32);
    F_Atel_ExecCtrlWorks => atel_exec_ctrl_works(i32, i32);
    F_AtelExec => atel_exec();
    F_AtelMenuExec => atel_menu_exec();
    F_AtelInitActor => atel_init_actor();
    F_AtelRemoveTotal => atel_remove_total();
    F_AtelBindActorHeader => atel_bind_actor_header(i32, u32, i32, i32);
}
