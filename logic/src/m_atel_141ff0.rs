//! Atel signal queues, actor script bindings, level movement setup and event-actor accessors.
use crate::prelude::*;

/// Actor fields (struct Actor).
mod actor {
    pub const HDR: u32 = 0x00;
    pub const SIGNAL_ENTRY: u32 = 0x2c;
    pub const ID: u32 = 0x2e;
    pub const SLOT_IDX: u32 = 0x32;
    pub const FLAGS34: u32 = 0x34;
    pub const SIGNALS_FIRST: u32 = 0x80;
    pub const FREE_NEXT: u32 = 0x88;
    pub const ACTIVE_SIGNAL: u32 = 0x90;
    pub const MOVEMENTS: u32 = 0x5b8;
    pub const ROTATIONS: u32 = 0x864;
}

/// ActorHdr fields.
mod actor_hdr {
    pub const TYPE: u32 = 0x00;
}

/// AtelSignalLink and the next/prev pointers of AtelSignal.
mod link {
    pub const NEXT: u32 = 0x00;
    pub const PREV: u32 = 0x04;
}

/// AtelSignal fields. `META` is the 32-bit word of the bitfields: level 16-19, receiver 0-15,
/// state 20-22, fresh 23, kind 24-31.
mod signal {
    pub const ENTRY: u32 = 0x08;
    pub const SENDER: u32 = 0x0a;
    pub const META: u32 = 0x0c;
    pub const FLAGS: u32 = 0x0e;
    pub const INDEX: u32 = 0x10;
    pub const BIN: u32 = 0x12;
    pub const CONTROLLER: u32 = 0x14;
}

/// AtelSignalRequest fields (AtelScriptSignal adds controller, bin, index after them).
mod req {
    pub const SENDER: u32 = 0x00;
    pub const RECEIVER: u32 = 0x04;
    pub const KIND: u32 = 0x08;
    pub const LEVEL: u32 = 0x0c;
    pub const ENTRY: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
    pub const SCRIPT_CONTROLLER: u32 = 0x14;
    pub const SCRIPT_BIN: u32 = 0x18;
    pub const SCRIPT_INDEX: u32 = 0x1c;
}

/// ActorBind fields.
mod bind {
    pub const CALL_DEPTH: u32 = 0x1d;
    pub const WAIT_KIND: u32 = 0x1f;
    pub const FLOAT_REG: u32 = 0x28;
    pub const INDEX: u32 = 0x3c;
    pub const BIN: u32 = 0x3e;
    pub const CONTROLLER: u32 = 0x40;
    pub const MOVEMENT: u32 = 0x44;
    pub const ROTATION: u32 = 0x48;
}

/// ActorMovement fields (size 0x4c).
mod mov {
    pub const SIZE: u32 = 0x4c;
    pub const TARGET_ACTOR: u32 = 0x00;
    pub const FLAGS: u32 = 0x02;
    pub const FRAME_LIMIT: u32 = 0x04;
    pub const ELAPSED: u32 = 0x06;
    pub const PROGRESS: u32 = 0x08;
    pub const DURATION: u32 = 0x0c;
    pub const SPEED: u32 = 0x10;
    pub const SPLINE: u32 = 0x14;
    pub const F18: u32 = 0x18;
    pub const START: u32 = 0x1c;
    pub const TARGET: u32 = 0x28;
    pub const ACCELERATION: u32 = 0x34;
    pub const ARRIVAL_RADIUS: u32 = 0x38;
    pub const YAW_STEP: u32 = 0x3c;
    pub const PITCH_STEP: u32 = 0x40;
    pub const F44: u32 = 0x44;
    pub const F48: u32 = 0x48;
}

/// ActorRotation fields (size 0x44).
mod rot {
    pub const SIZE: u32 = 0x44;
    pub const TARGET_ACTOR: u32 = 0x00;
    pub const FLAGS: u32 = 0x02;
    pub const FRAME_LIMIT: u32 = 0x04;
    pub const ELAPSED: u32 = 0x06;
    pub const SPEED: u32 = 0x10;
    pub const ALTERNATE_SPEED: u32 = 0x14;
    pub const PITCH_STEP: u32 = 0x18;
    pub const ROLL_STEP: u32 = 0x1c;
    pub const TARGET_YAW: u32 = 0x20;
    pub const TARGET_PITCH: u32 = 0x24;
    pub const TARGET_ROLL: u32 = 0x28;
    pub const DELTA_YAW: u32 = 0x2c;
    pub const DELTA_PITCH: u32 = 0x30;
    pub const DELTA_ROLL: u32 = 0x34;
}

/// ActorState fields: position, then the rotation of the pose.
mod state {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x04;
    pub const Z: u32 = 0x08;
    pub const PITCH: u32 = 0x30;
    pub const YAW: u32 = 0x34;
    pub const ROLL: u32 = 0x38;
}

/// EvGameState fields (the controller work).
mod ctrl {
    pub const FLAGS: u32 = 0x00;
    pub const CONTROLLED_ACTOR_ID: u32 = 0x0a;
    pub const CONTROLLER_ID: u32 = 0x1a;
    pub const ACTIVE_FRAMES: u32 = 0x1f4;
    pub const SCRIPTS: u32 = 0x1f8;
    pub const SCRIPT_FLAGS: u32 = 0x1fc;
    pub const F208: u32 = 0x208;
    pub const F210: u32 = 0x210;
    pub const MOTION_CURRENT: u32 = 0x218;
    pub const MOTION_PREVIOUS: u32 = 0x228;
}

/// SaveData fields.
mod save {
    pub const CONTROL10: u32 = 0x10;
    pub const X29: u32 = 0x29;
}

/// SysVt fields: f8 is a function pointer taking an int.
mod sysvt {
    pub const F8: u32 = 0x08;
}

const ATEL_PROPAGATE_CYCLE: u32 = 1 << 28;
const ATEL_COMPACT_SLOTS: i32 = 2;

/// Bits `width` wide at bit `shift` of the word at `a`.
fn bits_get(c: &Ctx, a: u32, shift: u32, width: u32) -> u32 {
    (c.word(a) >> shift) & ((1u32 << width) - 1)
}

/// Stores `v` in the bits `width` wide at bit `shift` of the word at `a`, the other bits kept.
fn bits_put(c: &mut Ctx, a: u32, shift: u32, width: u32, v: u32) {
    let mask = ((1u32 << width) - 1) << shift;
    let w = c.word(a);
    c.set_word(a, (w & !mask) | ((v << shift) & mask));
}

fn cur_ctrl(c: &Ctx) -> u32 {
    c.word(g_AtelCurCtrlWork)
}

fn ctrl_flags(c: &Ctx) -> u32 {
    c.word(cur_ctrl(c) + ctrl::FLAGS)
}

fn change_ctrl(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()])
}

fn restore_ctrl(c: &mut Ctx, old: u32) {
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

/// The id is an actor of the current controller.
fn actor_id_ok(c: &mut Ctx, id: i32) -> bool {
    if id < 0 {
        return false;
    }
    let ctrl_work = cur_ctrl(c);
    id < call::<i32>(c, F_AtelGetCtrlworkActorTotal, &[ctrl_work.into()])
}

/// AtelGetPosWorkAdrs(AtelGetBasicWork(id)), with the current actor when the id is not valid.
fn pos_work_of(c: &mut Ctx, id: i32) -> u32 {
    let mut id = id;
    if !actor_id_ok(c, id) {
        id = c.int(g_AtelCurActorIndex);
    }
    let actor_work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    call::<u32>(c, F_AtelGetPosWorkAdrs, &[actor_work.into()])
}

pub fn atel_change_binary_header(c: &mut Ctx, a: u32, s: u32) {
    let controller = c.u16(s + bind::CONTROLLER) as i32;
    let res = call::<u32>(c, F_AtelGetCtrlWork, &[controller.into()]);
    let tab = c.word(res + ctrl::SCRIPTS);
    if tab != 0 {
        let bin = c.u16(s + bind::BIN) as u32;
        let first = c.word(tab + bin * 4);
        let flags = c.word(res + ctrl::SCRIPT_FLAGS);
        let second = if flags != 0 { c.int(flags + bin * 4) } else { 0 };
        let id = c.u16(a + actor::ID) as i32;
        let index = c.u16(s + bind::INDEX) as i32;
        call::<()>(c, F_AtelBindActorHeader, &[id.into(), first.into(), second.into(), index.into()]);
    }
}

pub fn atel_start_signal(c: &mut Ctx, a: u32, n: u32) {
    if n != 0 {
        let slot = (c.u16(n + signal::FLAGS) as i32) & 0xF;
        let w = c.u16(n + signal::ENTRY) as i32;
        let s = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot.into()]);
        c.set_u8(a + actor::SLOT_IDX, slot as u8);
        c.set_u16(a + actor::SIGNAL_ENTRY, w as u16);
        let s_again = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot.into()]);
        c.set_u8(s_again + bind::CALL_DEPTH, 0);
        let bin = c.u16(n + signal::BIN);
        c.set_u16(s + bind::BIN, bin);
        let index = c.u16(n + signal::INDEX);
        c.set_u16(s + bind::INDEX, index);
        let controller = c.u16(n + signal::CONTROLLER);
        c.set_u16(s + bind::CONTROLLER, controller);
        atel_init_level_move(c, a, s, slot);
        atel_change_binary_header(c, a, s);
        let entry = call::<i32>(c, F_AtelGetEntryPoint, &[a.into(), w.into()]);
        call::<()>(c, F_AtelSetBindPCOffset, &[a.into(), s.into(), entry.into()]);
    }
}

pub fn atel_decode_command(c: &mut Ctx, id: i32, cmd: i32) -> i32 {
    let actor_work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    call::<i32>(c, F_Script_Run, &[actor_work.into(), cmd.into(), 1i32.into()])
}

pub fn atel_link_sig_work_prev(c: &mut Ctx, p: u32, n: u32) {
    let prev = c.word(p + link::PREV);
    if prev != 0 {
        c.set_word(prev + link::NEXT, n);
    }
    c.set_word(p + link::PREV, n);
    c.set_word(n + link::PREV, prev);
    c.set_word(n + link::NEXT, p);
}

/// Inserts `node` after `prev` (static inline in C).
fn insert_signal_after(c: &mut Ctx, prev: u32, node: u32) {
    let next = c.word(prev + link::NEXT);
    if next != 0 {
        c.set_word(next + link::PREV, node);
    }
    c.set_word(prev + link::NEXT, node);
    c.set_word(node + link::PREV, prev);
    c.set_word(node + link::NEXT, next);
}

pub fn atel_link_sig_work_buttom(c: &mut Ctx, tail: u32, node: u32) {
    let mut tail = tail;
    while c.word(tail + link::NEXT) != 0 {
        tail = c.word(tail + link::NEXT);
    }
    insert_signal_after(c, tail, node);
}

pub fn atel_unlink_signal(c: &mut Ctx, n: u32) {
    let prev = c.word(n + link::PREV);
    let next = c.word(n + link::NEXT);
    if prev != 0 {
        c.set_word(prev + link::NEXT, next);
    }
    if next != 0 {
        c.set_word(next + link::PREV, prev);
    }
}

pub fn atel_release_signal_node(c: &mut Ctx, a: u32, p: u32) {
    let n = p;
    if n != 0 {
        atel_unlink_signal(c, n);
        let free_next = c.word(a + actor::FREE_NEXT);
        insert_signal_after(c, free_next, n);
    }
}

pub fn atel_delete_signal(c: &mut Ctx, id: i32, n: u32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    atel_release_signal_node(c, a, n);
}

pub fn atel_regist_signal_main(c: &mut Ctx, r: u32, x: i32) -> i32 {
    let _ = x;
    let receiver = c.int(r + req::RECEIVER);
    let sender = c.int(r + req::SENDER);
    let kind = c.int(r + req::KIND);
    let entry = c.int(r + req::ENTRY);
    let mut level = c.int(r + req::LEVEL);

    if receiver == 0xFFFF {
        return 0;
    }
    let a = call::<u32>(c, F_AtelGetBasicWork, &[receiver.into()]);
    let hdr = c.word(a + actor::HDR);
    let ty = c.u8(hdr + actor_hdr::TYPE) as i32;
    if ty < 7 && ty >= 5 && level >= ATEL_COMPACT_SLOTS {
        level = ATEL_COMPACT_SLOTS - 1;
    }
    let n = c.word(a + actor::FREE_NEXT);
    if n == 0 {
        call::<i32>(c, F_AtelReportError, &[a.into(), 3i32.into()]);
        return 0;
    }
    atel_unlink_signal(c, n);
    let ctrl_work = cur_ctrl(c);
    let (controller, bin, index) = if c.word(ctrl_work + ctrl::SCRIPTS) != 0 {
        (
            c.int(r + req::SCRIPT_CONTROLLER),
            c.int(r + req::SCRIPT_BIN),
            c.int(r + req::SCRIPT_INDEX),
        )
    } else {
        let s = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), 0i32.into()]);
        (
            c.u16(s + bind::CONTROLLER) as i32,
            c.u16(s + bind::BIN) as i32,
            c.u16(s + bind::INDEX) as i32,
        )
    };
    bits_put(c, n + signal::META, 16, 4, level as u32);
    bits_put(c, n + signal::META, 0, 16, receiver as u32);
    bits_put(c, n + signal::META, 24, 8, kind as u32);
    c.set_u16(n + signal::ENTRY, entry as u16);
    c.set_u16(n + signal::CONTROLLER, controller as u16);
    c.set_u16(n + signal::BIN, bin as u16);
    c.set_u16(n + signal::INDEX, index as u16);
    c.set_u16(n + signal::SENDER, sender as u16);
    bits_put(c, n + signal::META, 20, 3, 1);
    bits_put(c, n + signal::META, 23, 1, 1);

    if kind == 3 {
        atel_link_sig_work_buttom(c, a + actor::SIGNALS_FIRST, n);
    } else {
        let lv = bits_get(c, n + signal::META, 16, 4) as i32;
        let mut cur = c.word(a + actor::SIGNALS_FIRST);
        if cur == 0 {
            let head = a + actor::SIGNALS_FIRST;
            c.set_word(head + link::NEXT, n);
            c.set_word(n + link::PREV, head);
            c.set_word(n + link::NEXT, 0);
        } else {
            while cur != 0 {
                let next = c.word(cur + link::NEXT);
                if bits_get(c, cur + signal::META, 24, 8) == 3 {
                    atel_link_sig_work_prev(c, cur, n);
                    break;
                }
                if (bits_get(c, cur + signal::META, 16, 4) as i32) < lv {
                    atel_link_sig_work_prev(c, cur, n);
                    break;
                }
                if next == 0 {
                    c.set_word(cur + link::NEXT, n);
                    c.set_word(n + link::PREV, cur);
                    c.set_word(n + link::NEXT, 0);
                    break;
                }
                cur = next;
            }
        }
    }
    let ctrl_work = cur_ctrl(c);
    if (c.u16(ctrl_work + ctrl::CONTROLLER_ID) as i32) == 0 && sender != 0xFFFF {
        let src = call::<u32>(c, F_AtelGetBasicWork, &[sender.into()]);
        if (c.word(src + actor::FLAGS34) & ATEL_PROPAGATE_CYCLE) != 0 {
            bits_put(c, a + actor::FLAGS34, 25, 2, 1);
        }
    }
    1
}

pub fn atel_regist_signal2(c: &mut Ctx, r: u32) -> i32 {
    let receiver = c.int(r + req::RECEIVER);
    if receiver == 0xFFFF {
        return 0;
    }
    atel_regist_signal_main(c, r, -1)
}

pub fn atel_regist_signal(c: &mut Ctx, sender: i32, receiver: i32, kind: i32, level: i32, entry: i32) -> i32 {
    with_stack(c, req::SIZE, |c, r| {
        c.set_int(r + req::SENDER, sender);
        c.set_int(r + req::RECEIVER, receiver);
        c.set_int(r + req::KIND, kind);
        c.set_int(r + req::LEVEL, level);
        c.set_int(r + req::ENTRY, entry);
        atel_regist_signal2(c, r)
    })
}

pub fn atel_regist_signal2_without_same_level(c: &mut Ctx, r: u32) -> i32 {
    let receiver = c.int(r + req::RECEIVER);
    if receiver == 0xFFFF {
        return 0;
    }
    let a = call::<u32>(c, F_AtelGetBasicWork, &[receiver.into()]);
    let mut n = c.word(a + actor::SIGNALS_FIRST);
    while n != 0 {
        let lv = c.int(r + req::LEVEL);
        if bits_get(c, n + signal::META, 24, 8) != 3 && ((c.u16(n + signal::FLAGS) as i32) & 0xF) == lv {
            return 0;
        }
        n = c.word(n + link::NEXT);
    }
    atel_regist_signal_main(c, r, -1)
}

pub fn atel_regist_signal_without_same_level(
    c: &mut Ctx,
    sender: i32,
    receiver: i32,
    kind: i32,
    level: i32,
    entry: i32,
) -> i32 {
    with_stack(c, req::SIZE, |c, r| {
        c.set_int(r + req::SENDER, sender);
        c.set_int(r + req::RECEIVER, receiver);
        c.set_int(r + req::KIND, kind);
        c.set_int(r + req::LEVEL, level);
        c.set_int(r + req::ENTRY, entry);
        atel_regist_signal2_without_same_level(c, r)
    })
}

pub fn atel_regist_signal2_without_same_tag(c: &mut Ctx, r: u32) -> i32 {
    let receiver = c.int(r + req::RECEIVER);
    if receiver == 0xFFFF {
        return 0;
    }
    let a = call::<u32>(c, F_AtelGetBasicWork, &[receiver.into()]);
    let mut n = c.word(a + actor::SIGNALS_FIRST);
    while n != 0 {
        let entry = c.int(r + req::ENTRY);
        if bits_get(c, n + signal::META, 24, 8) != 3 && (c.u16(n + signal::ENTRY) as i32) == entry {
            return 0;
        }
        n = c.word(n + link::NEXT);
    }
    atel_regist_signal_main(c, r, -1)
}

pub fn atel_regist_signal_without_same_tag(
    c: &mut Ctx,
    sender: i32,
    receiver: i32,
    kind: i32,
    level: i32,
    entry: i32,
) -> i32 {
    with_stack(c, req::SIZE, |c, r| {
        c.set_int(r + req::SENDER, sender);
        c.set_int(r + req::RECEIVER, receiver);
        c.set_int(r + req::KIND, kind);
        c.set_int(r + req::LEVEL, level);
        c.set_int(r + req::ENTRY, entry);
        atel_regist_signal2_without_same_tag(c, r)
    })
}

pub fn atel_reply_to_req_sw(c: &mut Ctx, a: u32, n: u32) {
    if n != 0 && bits_get(c, n + signal::META, 24, 8) == 1 {
        let id = c.u16(a + actor::ID) as i32;
        let sender = c.u16(n + signal::SENDER) as i32;
        let level = (c.u16(n + signal::FLAGS) as i32) & 0xF;
        let entry = c.u16(n + signal::ENTRY) as i32;
        atel_regist_signal(c, id, sender, 3, level, entry);
    }
}

pub fn atel_reply_to_req_ew(c: &mut Ctx, a: u32, n: u32) {
    if n != 0 && bits_get(c, n + signal::META, 24, 8) == 2 {
        let id = c.u16(a + actor::ID) as i32;
        let sender = c.u16(n + signal::SENDER) as i32;
        let level = (c.u16(n + signal::FLAGS) as i32) & 0xF;
        let entry = c.u16(n + signal::ENTRY) as i32;
        atel_regist_signal(c, id, sender, 3, level, entry);
    }
}

pub fn atel_get_request_level(c: &mut Ctx, id: i32) -> i32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    c.u8(a + actor::SLOT_IDX) as i32
}

pub fn atel_is_signal_queued(c: &mut Ctx, id: i32, x: i32) -> i32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let mut n = c.word(a + actor::SIGNALS_FIRST);
    let mut r = 0;
    while n != 0 {
        let next = c.word(n + link::NEXT);
        if bits_get(c, n + signal::META, 24, 8) != 3 && (c.u16(n + signal::ENTRY) as i32) == x {
            r = 1;
            break;
        }
        n = next;
    }
    r
}

pub fn atel_has_signal_from_level(c: &mut Ctx, id: i32, x: i32) -> i32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let mut n = c.word(a + actor::SIGNALS_FIRST);
    let mut r = 0;
    while n != 0 {
        let next = c.word(n + link::NEXT);
        if bits_get(c, n + signal::META, 24, 8) != 3 && ((c.u16(n + signal::FLAGS) as i32) & 0xF) >= x {
            r = 1;
            break;
        }
        n = next;
    }
    r
}

pub fn atel_decode_signal(c: &mut Ctx, id: i32, level: i32) {
    let mut level = level;
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let flags = c.word(a + actor::FLAGS34);
    if (flags & 2) == 0 {
        return;
    }
    if (flags & 4) == 0 && (flags & 0x40_0000) == 0 && call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 {
        return;
    }
    if (c.word(a + actor::FLAGS34) & 8) == 0 {
        return;
    }
    let mut pick = 0u32;
    let cur = c.u8(a + actor::SLOT_IDX) as i32;
    if level < 0 {
        level = cur;
    }
    if level >= 10 {
        level = -1;
    }
    let head = c.word(a + actor::SIGNALS_FIRST);
    if head != 0
        && bits_get(c, head + signal::META, 24, 8) != 3
        && ((c.u16(head + signal::FLAGS) as i32) & 0xF) > level
    {
        pick = head;
    }
    if pick != 0 {
        if (c.word(pick + signal::META) & 0x70_0000) == 0x10_0000 {
            atel_start_signal(c, a, pick);
            atel_reply_to_req_sw(c, a, pick);
            bits_put(c, pick + signal::META, 20, 3, 2);
        } else {
            let lvl = bits_get(c, pick + signal::META, 16, 4);
            c.set_u8(a + actor::SLOT_IDX, lvl as u8);
            let slot = c.u8(a + actor::SLOT_IDX) as i32;
            let b = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), slot.into()]);
            atel_change_binary_header(c, a, b);
        }
        c.set_word(a + actor::ACTIVE_SIGNAL, pick);
    }
    let mut head = c.word(a + actor::SIGNALS_FIRST);
    while head != 0 {
        let next = c.word(head + link::NEXT);
        let raw = c.word(head + signal::META);
        c.set_word(head + signal::META, raw & !0x80_0000);
        head = next;
    }
}

pub fn atel_flush_signals_from_level(c: &mut Ctx, a: u32, b: i32, mode: i32) {
    let b = b.wrapping_add(1);
    let mut n = c.word(a + actor::SIGNALS_FIRST);
    while n != 0 {
        let next = c.word(n + link::NEXT);
        if (bits_get(c, n + signal::META, 16, 4) as i32) < b {
            n = next;
            continue;
        }
        let kind = bits_get(c, n + signal::META, 20, 3);
        if mode == 2 && (c.word(n + signal::META) & 0x80_0000) != 0 {
            n = next;
            continue;
        }
        match kind {
            1 => {
                atel_reply_to_req_sw(c, a, n);
                if mode != 1 {
                    atel_reply_to_req_ew(c, a, n);
                }
            }
            2 => {
                if mode != 1 {
                    atel_reply_to_req_ew(c, a, n);
                }
            }
            _ => {}
        }
        if mode == 1 && kind == 2 {
            n = next;
            continue;
        }
        atel_release_signal_node(c, a, n);
        if c.word(a + actor::ACTIVE_SIGNAL) == n {
            c.set_word(a + actor::ACTIVE_SIGNAL, 0);
        }
        n = next;
    }
}

pub fn atel_skip_req_level(c: &mut Ctx, id: i32, x: i32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    atel_flush_signals_from_level(c, a, x, 0);
}

pub fn atel_skip_req_level2(c: &mut Ctx, id: i32, v: i32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    atel_flush_signals_from_level(c, a, v, 1);
}

pub fn atel_get_actor_type(c: &mut Ctx, id: i32) -> i32 {
    if !actor_id_ok(c, id) {
        return 7;
    }
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let hdr = c.word(a + actor::HDR);
    c.u8(hdr + actor_hdr::TYPE) as i32
}

pub fn atel_init_level_move(c: &mut Ctx, a: u32, s: u32, n: i32) {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let hdr = c.word(a + actor::HDR);
    if c.u8(hdr + actor_hdr::TYPE) == 1 {
        let idx = n as u32;
        let mv = a + actor::MOVEMENTS + idx.wrapping_mul(mov::SIZE);
        let ro = a + actor::ROTATIONS + idx.wrapping_mul(rot::SIZE);
        c.set_word(s + bind::MOVEMENT, mv);
        c.set_word(s + bind::ROTATION, ro);
        c.set_float(mv + mov::PROGRESS, 0.0);
        c.set_float(mv + mov::DURATION, 0.0);
        c.set_u16(mv + mov::TARGET_ACTOR, 0);
        c.set_u16(ro + rot::TARGET_ACTOR, 0);
        c.set_u16(mv + mov::FLAGS, 0);
        c.set_u16(ro + rot::FLAGS, 0);
        let sx = c.float(st + state::X);
        c.set_float(mv + mov::START, sx);
        let sy = c.float(st + state::Y);
        c.set_float(mv + mov::START + 4, sy);
        let sz = c.float(st + state::Z);
        c.set_float(mv + mov::START + 8, sz);
        c.set_word(mv + mov::SPLINE, 0);
        let tx = c.float(st + state::X);
        c.set_float(mv + mov::TARGET, tx);
        let ty = c.float(st + state::Y);
        c.set_float(mv + mov::TARGET + 4, ty);
        let tz = c.float(st + state::Z);
        c.set_float(mv + mov::TARGET + 8, tz);
        c.set_float(mv + mov::ACCELERATION, 0.0);
        c.set_float(mv + mov::F18, 0.0);
        c.set_float(mv + mov::F44, 0.0);
        c.set_float(mv + mov::F48, 0.0);
        c.set_float(ro + rot::TARGET_YAW, 0.0);
        c.set_float(ro + rot::TARGET_PITCH, 0.0);
        c.set_float(ro + rot::TARGET_ROLL, 0.0);
        c.set_float(ro + rot::DELTA_YAW, 0.0);
        c.set_float(ro + rot::DELTA_PITCH, 0.0);
        c.set_float(ro + rot::DELTA_ROLL, 0.0);
    }
}

pub fn atel_init_level_move_params(c: &mut Ctx, a: u32, b: u32, n: i32) {
    let idx = n as u32;
    let mv = a + actor::MOVEMENTS + idx.wrapping_mul(mov::SIZE);
    c.set_float(mv + mov::SPEED, 0.0);
    c.set_float(mv + mov::YAW_STEP, 3.1415927f32);
    c.set_float(mv + mov::PITCH_STEP, 3.1415927f32);
    let ro = a + actor::ROTATIONS + idx.wrapping_mul(rot::SIZE);
    c.set_float(ro + rot::SPEED, 0.049087387f32);
    c.set_float(ro + rot::ALTERNATE_SPEED, 0.049087387f32);
    c.set_float(ro + rot::PITCH_STEP, 0.049087387f32);
    c.set_u16(mv + mov::FRAME_LIMIT, 0x5a);
    c.set_u16(mv + mov::ELAPSED, 0);
    c.set_float(ro + rot::ROLL_STEP, 0.049087387f32);
    c.set_u16(ro + rot::FRAME_LIMIT, 0x5a);
    c.set_u16(ro + rot::ELAPSED, 0);
    c.set_word(b + bind::MOVEMENT, mv);
    c.set_float(mv + mov::ARRIVAL_RADIUS, 1.0);
    c.set_word(b + bind::ROTATION, ro);
}

pub fn atel_reset_level(c: &mut Ctx, a: u32, n: i32) {
    let first = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), n.into()]);
    c.set_u8(first + bind::CALL_DEPTH, 0);
    let slot = call::<u32>(c, F_AtelGetSlotBind, &[a.into(), n.into()]);
    atel_change_binary_header(c, a, slot);
    let entry = call::<i32>(c, F_AtelGetEntryPoint, &[a.into(), 0i32.into()]);
    call::<()>(c, F_AtelSetBindPCOffset, &[a.into(), slot.into(), entry.into()]);
    c.set_u8(slot + bind::WAIT_KIND, 0);
    let hdr = c.word(a + actor::HDR);
    if c.u8(hdr + actor_hdr::TYPE) == 1 {
        atel_init_level_move(c, a, slot, n);
    }
    c.set_float(slot + bind::FLOAT_REG, 0.0);
}

pub fn atel_exec_return(c: &mut Ctx, id: i32, b: i32, ret: i32) {
    let actor_work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let active = c.word(actor_work + actor::ACTIVE_SIGNAL);
    atel_reply_to_req_ew(c, actor_work, active);
    let active = c.word(actor_work + actor::ACTIVE_SIGNAL);
    atel_release_signal_node(c, actor_work, active);
    c.set_word(actor_work + actor::ACTIVE_SIGNAL, 0);
    if b >= 0 {
        atel_flush_signals_from_level(c, actor_work, b, 2);
    }
    atel_decode_signal(c, id, 0xA);
    if ret != 0 {
        let slot = c.u8(actor_work + actor::SLOT_IDX) as i32;
        let binding = call::<u32>(c, F_AtelGetSlotBind, &[actor_work.into(), slot.into()]);
        let slot = c.u8(actor_work + actor::SLOT_IDX) as i32;
        atel_reset_level(c, actor_work, slot);
        atel_change_binary_header(c, actor_work, binding);
        let entry = call::<i32>(c, F_AtelGetEntryPoint, &[actor_work.into(), 1i32.into()]);
        call::<()>(c, F_AtelSetBindPCOffset, &[actor_work.into(), binding.into(), entry.into()]);
    }
    let flags = c.int(actor_work + actor::FLAGS34);
    c.set_int(actor_work + actor::FLAGS34, flags | 0x10);
}

pub fn atel_exec_return2(c: &mut Ctx, id: i32, b: i32, ret: i32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    if c.u8(a + actor::SLOT_IDX) != 0 {
        atel_exec_return(c, id, b, ret);
    }
}

pub fn atel_exec_return_force(c: &mut Ctx, arg0: i32, arg1: i32, arg2: i32) {
    let actor_work = call::<u32>(c, F_AtelGetBasicWork, &[arg0.into()]);
    let active = c.word(actor_work + actor::ACTIVE_SIGNAL);
    atel_reply_to_req_ew(c, actor_work, active);
    let active = c.word(actor_work + actor::ACTIVE_SIGNAL);
    atel_release_signal_node(c, actor_work, active);
    c.set_word(actor_work + actor::ACTIVE_SIGNAL, 0);
    if arg1 >= 0 {
        atel_flush_signals_from_level(c, actor_work, arg1, 0);
    }
    atel_decode_signal(c, arg0, 0xA);
    if arg2 != 0 {
        let slot = c.u8(actor_work + actor::SLOT_IDX) as i32;
        let binding = call::<u32>(c, F_AtelGetSlotBind, &[actor_work.into(), slot.into()]);
        let slot = c.u8(actor_work + actor::SLOT_IDX) as i32;
        atel_reset_level(c, actor_work, slot);
        atel_change_binary_header(c, actor_work, binding);
        let entry = call::<i32>(c, F_AtelGetEntryPoint, &[actor_work.into(), 1i32.into()]);
        call::<()>(c, F_AtelSetBindPCOffset, &[actor_work.into(), binding.into(), entry.into()]);
    }
    let flags = c.int(actor_work + actor::FLAGS34);
    c.set_int(actor_work + actor::FLAGS34, flags | 0x10);
}

pub fn atel_exec_return_force2(c: &mut Ctx, id: i32, b: i32, ret: i32) {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    if c.u8(a + actor::SLOT_IDX) != 0 {
        atel_exec_return(c, id, b, ret);
    }
}

pub fn atel_get_event_actor_pos(c: &mut Ctx, id: i32, px: u32, py: u32, pz: u32) {
    let old = change_ctrl(c);
    let st = pos_work_of(c, id);
    if px != 0 {
        let v = c.float(st + state::X);
        c.set_float(px, v);
    }
    if py != 0 {
        let v = c.float(st + state::Y);
        c.set_float(py, v);
    }
    if pz != 0 {
        let v = c.float(st + state::Z);
        c.set_float(pz, v);
    }
    restore_ctrl(c, old);
}

pub fn atel_get_event_actor_rot(c: &mut Ctx, id: i32, pa: u32, pb: u32, pc: u32) {
    let old = change_ctrl(c);
    let st = pos_work_of(c, id);
    if pa != 0 {
        let v = c.float(st + state::PITCH);
        c.set_float(pa, v);
    }
    if pc != 0 {
        let v = c.float(st + state::ROLL);
        c.set_float(pc, v);
    }
    if pb != 0 {
        let v = c.float(st + state::YAW);
        c.set_float(pb, v);
    }
    restore_ctrl(c, old);
}

pub fn atel_set_battle_status(c: &mut Ctx, v: i32) {
    let old = change_ctrl(c);
    let ctrl_work = cur_ctrl(c);
    bits_put(c, ctrl_work + ctrl::F210, 0, 1, (v != 0) as u32);
    restore_ctrl(c, old);
}

pub fn atel_get_battle_status(c: &mut Ctx) -> i32 {
    let old = change_ctrl(c);
    let ctrl_work = cur_ctrl(c);
    let r = bits_get(c, ctrl_work + ctrl::F210, 0, 1) as i32;
    restore_ctrl(c, old);
    r
}

pub fn atel_set_save_event13_bit1(c: &mut Ctx, v: i32) {
    let save_ev = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    bits_put(c, save_ev + save::CONTROL10, 25, 1, (v != 0) as u32);
}

pub fn atel_get_battle_status_sys(c: &mut Ctx) -> i32 {
    let save_ev = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    bits_get(c, save_ev + save::CONTROL10, 25, 1) as i32
}

pub fn atel_set_battle_status_dummy_enc(c: &mut Ctx, v: i32) {
    let save_ev = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    bits_put(c, save_ev + save::CONTROL10, 26, 1, (v != 0) as u32);
}

pub fn atel_get_battle_status_dummy_enc(c: &mut Ctx) -> i32 {
    let save_ev = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    bits_get(c, save_ev + save::CONTROL10, 26, 1) as i32
}

pub fn atel_get_map_water_flag(c: &mut Ctx) -> i32 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    if call::<i32>(c, F_MsBattleCheck_thunk, &[]) != 0 {
        return 0;
    }
    let v = call::<i32>(c, F_yiGetMapFlags, &[]);
    if v >= 0 {
        c.set_u8(r + save::X29, (v & 1) as u8);
    }
    c.u8(r + save::X29) as i32
}

pub fn atel_update_water_status(c: &mut Ctx) {
    let old = change_ctrl(c);
    if atel_get_map_water_flag(c) == 0 {
        if (ctrl_flags(c) & 0x1_0000) != 0 {
            with_stack(c, 16, |c, pos| {
                call::<()>(c, F_MsCameraGetPosNow, &[1i32.into(), pos.into()]);
                let f208 = c.float(cur_ctrl(c) + ctrl::F208);
                let p1 = c.float(pos + 4);
                if fle(f208, p1) {
                    call::<()>(c, F_AtelSetInWater, &[1i32.into()]);
                } else {
                    call::<()>(c, F_AtelSetInWater, &[0i32.into()]);
                }
            });
        } else {
            call::<()>(c, F_AtelSetInWater, &[0i32.into()]);
        }
    } else {
        call::<()>(c, F_AtelSetInWater, &[1i32.into()]);
    }
    restore_ctrl(c, old);
}

pub fn atel_update_battle_status(c: &mut Ctx) {
    let mut enc = 0i32;
    let mut walk = 0i32;
    let cd = call::<u32>(c, F_GetCD, &[]);
    let mut enc_dist = 0.0f32;

    change_ctrl(c);
    if call::<i32>(c, F_AtelGetCtrlWorkStatus, &[0i32.into()]) != 0 {
        let rec = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        if ((cur_ctrl_word(c, ctrl::F210) >> 1) & 1) != 0 {
            call::<i32>(c, F_MsBattleExeClear, &[]);
        }
        let p0 = c.float(cur_ctrl(c) + ctrl::MOTION_PREVIOUS);
        let p1 = c.float(cur_ctrl(c) + ctrl::MOTION_PREVIOUS + 4);
        let p2 = c.float(cur_ctrl(c) + ctrl::MOTION_PREVIOUS + 8);
        let c0 = c.float(cur_ctrl(c) + ctrl::MOTION_CURRENT);
        let c1 = c.float(cur_ctrl(c) + ctrl::MOTION_CURRENT + 4);
        let c2 = c.float(cur_ctrl(c) + ctrl::MOTION_CURRENT + 8);
        let sum = call::<f32>(
            c,
            F_TkMtSquareAdd,
            &[fsub(p0, c0).into(), fsub(p1, c1).into(), fsub(p2, c2).into()],
        );
        let dist = call::<f32>(c, F_TkMtSquareRoot, &[sum.into()]);
        if c.u16(cur_ctrl(c) + ctrl::CONTROLLED_ACTOR_ID) != 0xFFFF
            && (ctrl_flags(c) & 0x8400_051A) == 0xA
            && c.word(cur_ctrl(c) + ctrl::ACTIVE_FRAMES) >= 7
        {
            let w = cur_ctrl_word(c, ctrl::F210);
            if (w & 1) != 0 && (c.word(rec + save::CONTROL10) & 0x600_0000) != 0 && ((w >> 2) & 1) == 0 {
                enc_dist = dist;
                enc = 1;
            }
            walk = 1;
        }
        if walk != 0
            && call::<i32>(c, F_MsBattleCheck_thunk, &[]) == 0
            && (ctrl_flags(c) & 0x300_0000) == 0
        {
            call::<()>(c, F_MsWalkAbilityProcess, &[dist.into()]);
        }
        if call::<i32>(c, F_MsBattleCheck_thunk, &[]) == 0
            && (ctrl_flags(c) & 0x300_0000) == 0
            && call::<i32>(c, F_SndIsReadStatus_thunk, &[]) == 0
        {
            let f8 = c.word(cd + sysvt::F8);
            if call::<i32>(c, f8, &[1i32.into()]) == 0 && enc != 0 {
                let jump_map = call::<i32>(c, F_AtelGetNowEventJumpMapNo, &[]);
                let a = call::<i32>(c, F_Atel_GetBattleMapId, &[jump_map.into()]);
                let b = call::<u8>(c, F_AtelGetBattleSceneGroup, &[]) as i32;
                call::<i32>(c, F_MsBattleEncountExe, &[a.into(), b.into(), enc_dist.into()]);
            }
        }
    }
    let ctrl_work = cur_ctrl(c);
    let flags = c.int(ctrl_work + ctrl::FLAGS);
    c.set_int(ctrl_work + ctrl::FLAGS, flags & !0x100);
    let ctrl_work = cur_ctrl(c);
    let flags = c.int(ctrl_work + ctrl::FLAGS);
    c.set_int(ctrl_work + ctrl::FLAGS, flags & !0x200);
}

/// A word of the current controller work.
fn cur_ctrl_word(c: &Ctx, off: u32) -> u32 {
    c.word(cur_ctrl(c) + off)
}

pub fn atel_set_event_actor_pos(c: &mut Ctx, id: i32, x: f32, y: f32, z: f32) {
    let old = change_ctrl(c);
    let st = pos_work_of(c, id);
    c.set_float(st + state::X, x);
    c.set_float(st + state::Y, y);
    c.set_float(st + state::Z, z);
    restore_ctrl(c, old);
}

pub fn atel_set_event_actor_rot(c: &mut Ctx, id: i32, x: f32, y: f32, z: f32) {
    let old = change_ctrl(c);
    let st = pos_work_of(c, id);
    c.set_float(st + state::PITCH, x);
    c.set_float(st + state::YAW, y);
    c.set_float(st + state::ROLL, z);
    restore_ctrl(c, old);
}

pub fn atel_get_event_actor_pos_rot(c: &mut Ctx, id: i32, mode: i32, pa: u32, pb: u32, pc: u32) {
    let old = change_ctrl(c);
    let st = pos_work_of(c, id);
    if mode != 0 {
        if pa != 0 {
            let v = c.float(st + state::PITCH);
            c.set_float(pa, v);
        }
        if pb != 0 {
            let v = c.float(st + state::YAW);
            c.set_float(pb, v);
        }
        if pc != 0 {
            let v = c.float(st + state::ROLL);
            c.set_float(pc, v);
        }
    } else {
        if pa != 0 {
            let v = c.float(st + state::X);
            c.set_float(pa, v);
        }
        if pb != 0 {
            let v = c.float(st + state::Y);
            c.set_float(pb, v);
        }
        if pc != 0 {
            let v = c.float(st + state::Z);
            c.set_float(pc, v);
        }
    }
    restore_ctrl(c, old);
}

pub fn atel_set_event_actor_pos_rot(c: &mut Ctx, id: i32, mode: i32, x: f32, y: f32, z: f32) {
    let old = change_ctrl(c);
    let st = pos_work_of(c, id);
    if mode != 0 {
        c.set_float(st + state::PITCH, x);
        c.set_float(st + state::YAW, y);
        c.set_float(st + state::ROLL, z);
    } else {
        c.set_float(st + state::X, x);
        c.set_float(st + state::Y, y);
        c.set_float(st + state::Z, z);
    }
    restore_ctrl(c, old);
}

game! {
    F_AtelChangeBinaryHeader => atel_change_binary_header(u32, u32);
    F_AtelStartSignal => atel_start_signal(u32, u32);
    F_AtelDecodeCommand => atel_decode_command(i32, i32) -> i32;
    F_AtelLinkSigWorkPrev => atel_link_sig_work_prev(u32, u32);
    F_AtelLinkSigWorkButtom => atel_link_sig_work_buttom(u32, u32);
    F_AtelUnlinkSignal => atel_unlink_signal(u32);
    F_AtelReleaseSignalNode => atel_release_signal_node(u32, u32);
    F_AtelDeleteSignal => atel_delete_signal(i32, u32);
    F_AtelRegistSignalMain => atel_regist_signal_main(u32, i32) -> i32;
    F_AtelRegistSignal2 => atel_regist_signal2(u32) -> i32;
    F_AtelRegistSignal => atel_regist_signal(i32, i32, i32, i32, i32) -> i32;
    F_AtelRegistSignal2WithoutSameLevel => atel_regist_signal2_without_same_level(u32) -> i32;
    F_AtelRegistSignalWithoutSameLevel => atel_regist_signal_without_same_level(i32, i32, i32, i32, i32) -> i32;
    F_AtelRegistSignal2WithoutSameTag => atel_regist_signal2_without_same_tag(u32) -> i32;
    F_AtelRegistSignalWithoutSameTag => atel_regist_signal_without_same_tag(i32, i32, i32, i32, i32) -> i32;
    F_AtelReplyToReqSw => atel_reply_to_req_sw(u32, u32);
    F_AtelReplyToReqEw => atel_reply_to_req_ew(u32, u32);
    F_AtelGetRequestLevel => atel_get_request_level(i32) -> i32;
    F_AtelIsSignalQueued => atel_is_signal_queued(i32, i32) -> i32;
    F_Atel_HasSignalFromLevel => atel_has_signal_from_level(i32, i32) -> i32;
    F_AtelDecodeSignal => atel_decode_signal(i32, i32);
    F_AtelFlushSignalsFromLevel => atel_flush_signals_from_level(u32, i32, i32);
    F_AtelSkipReqLevel => atel_skip_req_level(i32, i32);
    F_AtelSkipReqLevel2 => atel_skip_req_level2(i32, i32);
    F_AtelGetActorType => atel_get_actor_type(i32) -> i32;
    F_AtelInitLevelMove => atel_init_level_move(u32, u32, i32);
    F_AtelInitLevelMoveParams => atel_init_level_move_params(u32, u32, i32);
    F_AtelResetLevel => atel_reset_level(u32, i32);
    F_AtelExecReturn => atel_exec_return(i32, i32, i32);
    F_AtelExecReturn2 => atel_exec_return2(i32, i32, i32);
    F_AtelExecReturnForce => atel_exec_return_force(i32, i32, i32);
    F_AtelExecReturnForce2 => atel_exec_return_force2(i32, i32, i32);
    F_Atel_GetEventActorPos => atel_get_event_actor_pos(i32, u32, u32, u32);
    F_Atel_GetEventActorRot => atel_get_event_actor_rot(i32, u32, u32, u32);
    F_AtelSetBattleStatus => atel_set_battle_status(i32);
    F_AtelGetBattleStatus => atel_get_battle_status() -> i32;
    F_Atel_SetSaveEvent13Bit1 => atel_set_save_event13_bit1(i32);
    F_AtelGetBattleStatusSys => atel_get_battle_status_sys() -> i32;
    F_AtelSetBattleStatusDummyEnc => atel_set_battle_status_dummy_enc(i32);
    F_AtelGetBattleStatusDummyEnc => atel_get_battle_status_dummy_enc() -> i32;
    F_AtelGetMapWaterFlag => atel_get_map_water_flag() -> i32;
    F_AtelUpdateWaterStatus => atel_update_water_status();
    F_AtelUpdateBattleStatus => atel_update_battle_status();
    F_AtelSetEventActorPos => atel_set_event_actor_pos(i32, f32, f32, f32);
    F_AtelSetEventActorRot => atel_set_event_actor_rot(i32, f32, f32, f32);
    F_AtelGetEventActorPosRot => atel_get_event_actor_pos_rot(i32, i32, u32, u32, u32);
    F_AtelSetEventActorPosRot => atel_set_event_actor_pos_rot(i32, i32, f32, f32, f32);
}
