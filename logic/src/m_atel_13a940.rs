//! Atel: pad state, accessors of the actors and of the control work, movement and turn blocks, and the control event loop.
use crate::prelude::*;

const BIND_CHARACTER: u8 = 1;
const ACTOR_SLOTS: i32 = 9;
const COMPACT_SLOTS: i32 = 2;
const BANK_SAVE: u32 = 0;
const BANK_EXTERNAL: u32 = 1;
const BANK_OFFSETS: u32 = 2;
const BANK_LOCAL: u32 = 3;
const BANK_EMBEDDED: u32 = 4;
const BANK_REGISTERS: u32 = 5;
const BANK_SHARED: u32 = 6;
const VAR_CLEAR_BANK: u32 = 0xF0FF_FFFF;

mod actor {
    pub const HDR: u32 = 0x00;
    pub const BLOB: u32 = 0x04;
    pub const ID: u32 = 0x2e;
    pub const SLOT_IDX: u32 = 0x32;
    pub const FLAGS34: u32 = 0x34;
    pub const FLAGS38: u32 = 0x38;
    pub const CAMERA_HANDLE: u32 = 0x3c;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const INT_REGS: u32 = 0x48;
    pub const H30: u32 = 0x30;
    pub const ST558: u32 = 0x558;
    pub const CHARACTER: u32 = 0x9c;
    pub const SAVED_HIDE_EVENT: u32 = 0xa0;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const WORK_BINDINGS: u32 = 0x12c;
    pub const MOVEMENTS: u32 = 0x5b8;
    pub const ROTATIONS: u32 = 0x864;
    pub const ATTACHMENTS: u32 = 0xaf4;
    pub const BYTES: u32 = 0xb58;
    pub const BACKGROUND_BYTES: u32 = 0x558;
    pub const LINE_BYTES: u32 = 0x5b8;
    pub const EVENT_LINE_BYTES: u32 = 0x2e8;
    pub const NAMESPACE_BYTES: u32 = 0x30;
}

mod flags34 {
    pub const ACTIVE: u32 = 3 << 23;
    pub const QUEUED: u32 = 3 << 25;
    pub const PROPAGATE: u32 = 1 << 28;
}

mod bind {
    pub const SIZE: u32 = 0x4c;
    pub const MOVEMENT: u32 = 0x44;
    pub const ROTATION: u32 = 0x48;
}

mod movement {
    pub const SIZE: u32 = 0x4c;
    pub const TARGET_ACTOR: u32 = 0x0;
    pub const FLAGS: u32 = 0x2;
    pub const FRAME_LIMIT: u32 = 0x4;
    pub const ELAPSED: u32 = 0x6;
    pub const PROGRESS: u32 = 0x8;
    pub const DURATION: u32 = 0xc;
    pub const SPEED: u32 = 0x10;
    pub const SPLINE: u32 = 0x14;
    pub const START_X: u32 = 0x1c;
    pub const START_Y: u32 = 0x20;
    pub const START_Z: u32 = 0x24;
    pub const TARGET_X: u32 = 0x28;
    pub const TARGET_Y: u32 = 0x2c;
    pub const TARGET_Z: u32 = 0x30;
    pub const ACCELERATION: u32 = 0x34;
    pub const ARRIVAL_RADIUS: u32 = 0x38;
    pub const YAW_STEP: u32 = 0x3c;
    pub const PITCH_STEP: u32 = 0x40;
    pub const F44: u32 = 0x44;
    pub const F48: u32 = 0x48;
}

mod rotation {
    pub const SIZE: u32 = 0x44;
    pub const TARGET_ACTOR: u32 = 0x0;
    pub const FLAGS: u32 = 0x2;
    pub const FRAME_LIMIT: u32 = 0x4;
    pub const ELAPSED: u32 = 0x6;
    pub const PROGRESS: u32 = 0x8;
    pub const DURATION: u32 = 0xc;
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
    pub const SAVED_YAW: u32 = 0x38;
    pub const SAVED_PITCH: u32 = 0x3c;
    pub const SAVED_ROLL: u32 = 0x40;
}

mod state {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const PX: u32 = 0x10;
    pub const PY: u32 = 0x14;
    pub const PZ: u32 = 0x18;
    pub const MOVE_YAW: u32 = 0x20;
    pub const MOVE_PITCH: u32 = 0x24;
    pub const POSE_PITCH: u32 = 0x30;
    pub const POSE_YAW: u32 = 0x34;
    pub const POSE_ROLL: u32 = 0x38;
}

mod ctrl {
    pub const FLAGS: u32 = 0x0;
    pub const B08: u32 = 0x8;
    pub const CONTROLLED_ACTOR_ID: u32 = 0xa;
    pub const ACTOR_COUNT: u32 = 0xc;
    pub const NAMESPACE_COUNT: u32 = 0x10;
    pub const LINE_COUNT: u32 = 0x14;
    pub const BACKGROUND_COUNT: u32 = 0x16;
    pub const EVENT_LINE_COUNT: u32 = 0x18;
    pub const CONTROLLER_ID: u32 = 0x1a;
    pub const ACTOR_WORK: u32 = 0x1c;
    pub const SAVE_VARS: u32 = 0x2c;
    pub const EXTERNAL_VARS: u32 = 0x30;
    pub const SCRIPT: u32 = 0x48;
    pub const RESOLVE_LOCAL: u32 = 0x54;
    pub const INTERACTION_ACTIVE: u32 = 0x1e4;
    pub const INTERACTION_EVENT: u32 = 0x1e6;
    pub const INTERACTION_ACTOR_ID: u32 = 0x1e8;
    pub const F210: u32 = 0x210;
    pub const W20C: u32 = 0x20c;
    pub const MOTION_CURRENT: u32 = 0x218;
    pub const MOTION_PREVIOUS: u32 = 0x228;
}

mod blob {
    pub const INIT_OFFSET: u32 = 0xc;
    pub const BYTE_SIZE: u32 = 0x10;
    pub const LINE_COUNT: u32 = 0x14;
    pub const BACKGROUND_COUNT: u32 = 0x16;
    pub const EVENT_LINE_COUNT: u32 = 0x1c;
    pub const SHARED_VARS_OFFSET: u32 = 0x20;
    pub const VALUE: u32 = 0x28;
    pub const NAMESPACE_COUNT: u32 = 0x34;
    pub const ACTOR_COUNT: u32 = 0x36;
    pub const ACTOR_OFFSETS: u32 = 0x38;
}

mod hdr {
    pub const TYPE: u32 = 0x0;
    pub const OFFSET_TABLE: u32 = 0x28;
    pub const LOCALS: u32 = 0x2c;
    pub const EMBEDDED: u32 = 0x30;
}

mod save {
    pub const CONTROL10_FLAGS: u32 = 0x10;
}

mod window {
    pub const SIZE: u32 = 0x2c;
}

pub fn atel_update_pad_state(c: &mut Ctx) {
    if F_func_00124B50 != 0 {
        let mut i = call::<i32>(c, F_TkGetLastSyncVCounter, &[]).wrapping_sub(1);
        c.set_u16(g_AtelPadHeld2, 0);
        c.set_u16(g_AtelPadHeld, 0);
        i = i.wrapping_neg();
        c.set_u16(g_AtelPadRept, 0);
        c.set_u16(g_AtelPadRept2, 0);
        c.set_u16(g_AtelPadTrig, 0);
        c.set_u16(g_AtelPadTrigR, 0);
        while i <= 0 {
            let r = call::<i32>(c, F_TkGetControlerHist, &[1i32.into(), 0i32.into(), i.into()]);
            let v = c.u16(g_AtelPadHeld2) | r as u16;
            c.set_u16(g_AtelPadHeld2, v);
            let r = call::<i32>(c, F_TkGetControlerHist, &[0i32.into(), 0i32.into(), i.into()]);
            let v = c.u16(g_AtelPadHeld) | r as u16;
            c.set_u16(g_AtelPadHeld, v);
            let r = call::<u16>(c, F_TkGetControlerReptHist, &[0i32.into(), 0i32.into(), i.into()]);
            let v = c.u16(g_AtelPadRept) | r;
            c.set_u16(g_AtelPadRept, v);
            let r = call::<u16>(c, F_TkGetControlerRept2Hist, &[0i32.into(), 0i32.into(), i.into()]);
            let v = c.u16(g_AtelPadRept2) | r;
            c.set_u16(g_AtelPadRept2, v);
            let r = call::<u16>(c, F_TkGetControlerTrigHist, &[0i32.into(), 0i32.into(), i.into()]);
            let v = c.u16(g_AtelPadTrig) | r;
            c.set_u16(g_AtelPadTrig, v);
            let r = call::<u16>(c, F_TkGetControlerTrigRHist, &[0i32.into(), 0i32.into(), i.into()]);
            let v = c.u16(g_AtelPadTrigR) | r;
            c.set_u16(g_AtelPadTrigR, v);
            i = i.wrapping_add(1);
        }
    } else {
        c.set_u16(g_AtelPadHeld2, 0);
        c.set_u16(g_AtelPadRept, 0);
        c.set_u16(g_AtelPadRept2, 0);
        c.set_u16(g_AtelPadTrig, 0);
        c.set_u16(g_AtelPadTrigR, 0);
    }
}

pub fn atel_get_pad_held(c: &mut Ctx) -> i32 {
    c.u16(g_AtelPadHeld) as i32
}

pub fn atel_get_pad_held2(c: &mut Ctx) -> i32 {
    c.u16(g_AtelPadHeld2) as i32
}

pub fn atel_get_controler_rept(c: &mut Ctx) -> i32 {
    c.u16(g_AtelPadRept) as i32
}

pub fn atel_get_pad_rept2(c: &mut Ctx) -> i32 {
    c.u16(g_AtelPadRept2) as i32
}

pub fn atel_get_controler(c: &mut Ctx) -> i32 {
    c.u16(g_AtelPadTrig) as i32
}

pub fn atel_get_pad_trig_r(c: &mut Ctx) -> i32 {
    c.u16(g_AtelPadTrigR) as i32
}

pub fn atel_report_error(c: &mut Ctx, _a: u32, b: i32) -> i32 {
    if b != 0xA {
        c.set_int(g_AtelErrorCount, 0);
    }
    let v0: i32;
    if b == 0xA {
        v0 = c.int(g_AtelErrorCount).wrapping_add(1) & 0xFF;
        c.set_int(g_AtelErrorCount, v0);
    } else {
        v0 = c.int(g_AtelErrorCount);
    }
    v0
}

pub fn atel_get_mes_win_work(c: &mut Ctx, id: i32) -> u32 {
    let id = if id < 0 {
        0
    } else if id < 8 {
        id
    } else {
        7
    };
    let status = call::<i32>(c, F_AtelGetMenuExecStatus, &[]);
    let index = status.wrapping_mul(8).wrapping_add(id) as u32;
    g_AtelMesWinWorks.wrapping_add(index.wrapping_mul(window::SIZE))
}

pub fn atel_get_ctrlwork_actor_total(c: &mut Ctx, p: u32) -> i32 {
    c.u16(p + ctrl::ACTOR_COUNT) as i32
}

pub fn atel_tk_ctrl_hook_stub(_c: &mut Ctx, _v: i32) {}

pub fn atel_get_current_actor_total(c: &mut Ctx) -> i32 {
    let s = c.word(g_AtelCurCtrlWork);
    let mut r = 0;
    if (c.word(s + ctrl::FLAGS) & 1) != 0 {
        r = c.u16(s + ctrl::ACTOR_COUNT) as i32;
    }
    r
}

pub fn atel_clear_basic_work_cache(c: &mut Ctx) {
    c.set_word(g_AtelBasicWorkCacheActor, 0);
}

pub fn atel_get_basic_work(c: &mut Ctx, id: i32) -> u32 {
    let cached = c.word(g_AtelBasicWorkCacheActor);
    if cached != 0 {
        let cur = c.word(g_AtelCurCtrlWork);
        let ctrl_id = c.u16(cur + ctrl::CONTROLLER_ID) as i32;
        if ctrl_id == c.i16(g_AtelBasicWorkCacheCtrlId) as i32 && id == c.i16(g_AtelBasicWorkCacheId) as i32 {
            return cached;
        }
    }
    let cur = c.word(g_AtelCurCtrlWork);
    let ctrl_id = c.u16(cur + ctrl::CONTROLLER_ID);
    c.set_u16(g_AtelBasicWorkCacheCtrlId, ctrl_id);
    let base = c.word(cur + ctrl::ACTOR_WORK);
    c.set_u16(g_AtelBasicWorkCacheId, id as u16);
    let mut id = id;
    if id < 0 {
        id = 0;
        atel_report_error(c, 0, 9);
    }
    let namespaces = c.u16(c.word(g_AtelCurCtrlWork) + ctrl::NAMESPACE_COUNT) as i32;
    if id >= namespaces {
        id = 0;
        atel_report_error(c, 0, 10);
    }
    let cur = c.word(g_AtelCurCtrlWork);
    let lines = c.u16(cur + ctrl::LINE_COUNT) as i32;
    let event_lines = c.u16(cur + ctrl::EVENT_LINE_COUNT) as i32;
    let backgrounds = c.u16(cur + ctrl::BACKGROUND_COUNT) as i32;
    let actors = c.u16(cur + ctrl::ACTOR_COUNT) as i32;
    let full_actors = actors.wrapping_sub(lines.wrapping_add(event_lines).wrapping_add(backgrounds));
    let mut res: u32;
    if id < full_actors {
        res = base.wrapping_add((id as u32).wrapping_mul(actor::BYTES));
    } else {
        id = id.wrapping_sub(full_actors);
        res = base.wrapping_add((full_actors as u32).wrapping_mul(actor::BYTES));
        if id < backgrounds {
            res = res.wrapping_add((id as u32).wrapping_mul(actor::BACKGROUND_BYTES));
        } else {
            id = id.wrapping_sub(backgrounds);
            res = res.wrapping_add((backgrounds as u32).wrapping_mul(actor::BACKGROUND_BYTES));
            if id < lines {
                res = res.wrapping_add((id as u32).wrapping_mul(actor::LINE_BYTES));
            } else {
                id = id.wrapping_sub(lines);
                res = res.wrapping_add((lines as u32).wrapping_mul(actor::LINE_BYTES));
                if id < event_lines {
                    res = res.wrapping_add((id as u32).wrapping_mul(actor::EVENT_LINE_BYTES));
                } else {
                    id = id.wrapping_sub(event_lines);
                    res = res.wrapping_add((event_lines as u32).wrapping_mul(actor::EVENT_LINE_BYTES));
                    res = res.wrapping_add((id as u32).wrapping_mul(actor::NAMESPACE_BYTES));
                }
            }
        }
    }
    c.set_word(g_AtelBasicWorkCacheActor, res);
    res
}

pub fn atel_get_real_var_adrs(c: &mut Ctx, a: u32, var: u32) -> u32 {
    let mut res: u32 = 0;
    let mut uvar = var;
    let bank = (uvar >> 25) & 7;
    uvar &= 0x0FFF_FFFF;
    match bank {
        BANK_SAVE => {
            uvar &= VAR_CLEAR_BANK;
            let cur = c.word(g_AtelCurCtrlWork);
            let sv = c.word(cur + ctrl::SAVE_VARS);
            res = sv.wrapping_add(uvar);
        }
        BANK_EXTERNAL => {
            uvar &= VAR_CLEAR_BANK;
            let cur = c.word(g_AtelCurCtrlWork);
            res = c.word(cur + ctrl::EXTERNAL_VARS).wrapping_add(uvar);
        }
        BANK_SHARED => {
            let bl = c.word(a + actor::BLOB);
            let shared = c.int(bl + blob::SHARED_VARS_OFFSET);
            res = bl.wrapping_add(shared as u32);
            uvar &= VAR_CLEAR_BANK;
            res = res.wrapping_add(uvar);
        }
        BANK_OFFSETS => {
            let bl = c.word(a + actor::BLOB);
            let hd = c.word(a + actor::HDR);
            let off = c.int(hd + hdr::OFFSET_TABLE);
            uvar &= VAR_CLEAR_BANK;
            res = bl.wrapping_add(off as u32).wrapping_add(uvar);
        }
        BANK_LOCAL => {
            let cur = c.word(g_AtelCurCtrlWork);
            let resolve = c.word(cur + ctrl::RESOLVE_LOCAL);
            if resolve == 0 {
                let bl = c.word(a + actor::BLOB);
                let hd = c.word(a + actor::HDR);
                let locals = c.int(hd + hdr::LOCALS);
                uvar &= VAR_CLEAR_BANK;
                res = bl.wrapping_add(locals as u32).wrapping_add(uvar);
            } else {
                res = call::<u32>(c, resolve, &[a.into(), (uvar & VAR_CLEAR_BANK).into()]);
            }
        }
        BANK_EMBEDDED => {
            let bl = c.word(a + actor::BLOB);
            let hd = c.word(a + actor::HDR);
            let emb = c.int(hd + hdr::EMBEDDED);
            uvar &= VAR_CLEAR_BANK;
            res = bl.wrapping_add(emb as u32).wrapping_add(uvar);
        }
        BANK_REGISTERS => {
            uvar &= VAR_CLEAR_BANK;
            res = a.wrapping_add(uvar.wrapping_add(actor::INT_REGS));
        }
        _ => {
            let slot = c.u8(a + actor::SLOT_IDX) as i32;
            atel_get_slot_bind(c, a, slot);
        }
    }
    let cur = c.word(g_AtelCurCtrlWork);
    if c.u16(cur + ctrl::CONTROLLER_ID) == 0 {
        let base = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let bl = c.word(a + actor::BLOB);
        let size = c.int(bl + blob::BYTE_SIZE);
        let in_blob = res < bl.wrapping_add(size as u32) && res >= bl;
        if !in_blob && !(res >= base && res < base.wrapping_add(0x2000)) {
            let slot = c.u8(a + actor::SLOT_IDX) as i32;
            atel_get_slot_bind(c, a, slot);
        }
    }
    res
}

pub fn atel_get_id_from_bind_pc(c: &mut Ctx, id: i32) -> i32 {
    let n = c.u16(c.word(g_AtelCurCtrlWork) + ctrl::ACTOR_COUNT) as i32;
    for i in 0..n {
        let a = atel_get_basic_work(c, i);
        if (id as u32) == c.word(a + actor::BOUND_PC_ID) {
            return i;
        }
    }
    -1
}

pub fn atel_get_party_worker(c: &mut Ctx, v: i32) -> i32 {
    if v >= 3 {
        return -1;
    }
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_MsGetSavePartyMember, &[p.into(), p.wrapping_add(4).into(), p.wrapping_add(8).into()]);
        let pv = c.int(p.wrapping_add((v as u32).wrapping_mul(4)));
        if pv == 0xFF {
            -1
        } else {
            atel_get_id_from_bind_pc(c, pv)
        }
    })
}

pub fn atel_get_bound_pc_id(c: &mut Ctx, a: u32) -> i32 {
    c.int(a + actor::BOUND_PC_ID)
}

pub fn atel_get_bind_pc_from_id(c: &mut Ctx, id: i32) -> i32 {
    let a = atel_get_basic_work(c, id);
    atel_get_bound_pc_id(c, a)
}

pub fn atel_get_hide_status(c: &mut Ctx, a: u32) -> i32 {
    c.int(a + actor::SAVED_HIDE_EVENT)
}

pub fn atel_get_hide_status_from_id(c: &mut Ctx, id: i32) -> i32 {
    let a = atel_get_basic_work(c, id);
    c.int(a + actor::SAVED_HIDE_EVENT)
}

pub fn atel_get_keep_battle_party(c: &mut Ctx, a: u32) -> i32 {
    ((c.word(a + actor::FLAGS38) >> 8) & 1) as i32
}

pub fn atel_get_keep_battle_party_from_id(c: &mut Ctx, id: i32) -> i32 {
    let a = atel_get_basic_work(c, id);
    ((c.word(a + actor::FLAGS38) >> 8) & 1) as i32
}

pub fn atel_get_char_handle_from_bind_pc(c: &mut Ctx, id: i32) -> u32 {
    let i = atel_get_id_from_bind_pc(c, id);
    if i < 0 {
        return 0;
    }
    let a = atel_get_basic_work(c, i);
    if atel_is_bind(c, i) != 0 {
        return c.word(a + actor::CHARACTER);
    }
    0
}

pub fn atel_get_char_handle_from_bind_pc2(c: &mut Ctx, id: i32) -> u32 {
    let i = atel_get_id_from_bind_pc(c, id);
    if i < 0 {
        return 0;
    }
    let a = atel_get_basic_work(c, i);
    if atel_is_bind(c, i) != 0 {
        return c.word(a + actor::CHARACTER);
    }
    0
}

pub fn atel_get_elem_handle_from_bind_pc(c: &mut Ctx, id: i32, idx: i32) -> i32 {
    let i = atel_get_id_from_bind_pc(c, id);
    if i < 0 {
        return 0;
    }
    if atel_is_elem_bind(c, i, idx) != 0 {
        let a = atel_get_basic_work(c, i);
        return atel_get_elem_handle(c, a, idx);
    }
    0
}

pub fn atel_get_elem_handle_from_bind_pc2(c: &mut Ctx, id: i32, idx: i32) -> i32 {
    let i = atel_get_id_from_bind_pc(c, id);
    if i < 0 {
        return 0;
    }
    if atel_is_elem_bind(c, i, idx) != 0 {
        let a = atel_get_basic_work(c, i);
        return atel_get_elem_handle(c, a, idx);
    }
    0
}

pub fn atel_get_actor_number(c: &mut Ctx, bin: u32) -> i32 {
    c.u16(bin + blob::ACTOR_COUNT) as i32
}

pub fn atel_get_line_number(c: &mut Ctx, bin: u32) -> i32 {
    c.u16(bin + blob::LINE_COUNT) as i32
}

pub fn atel_get_eline_number(c: &mut Ctx, bin: u32) -> i32 {
    c.u16(bin + blob::EVENT_LINE_COUNT) as i32
}

pub fn atel_get_bg_number(c: &mut Ctx, bin: u32) -> i32 {
    c.u16(bin + blob::BACKGROUND_COUNT) as i32
}

pub fn atel_get_bg_number_thunk(c: &mut Ctx, bin: u32) -> i32 {
    atel_get_bg_number(c, bin)
}

pub fn atel_get_namespace_number(c: &mut Ctx, bin: u32) -> i32 {
    c.u16(bin + blob::NAMESPACE_COUNT) as i32
}

pub fn atel_get_index_work(c: &mut Ctx, bin: u32, i: i32) -> u32 {
    let off_at = bin.wrapping_add(blob::ACTOR_OFFSETS).wrapping_add((i as u32).wrapping_mul(4));
    let off = c.int(off_at);
    bin.wrapping_add(off as u32)
}

pub fn func_0013b2d8(c: &mut Ctx, bin: u32) -> f32 {
    c.float(bin + blob::VALUE)
}

pub fn atel_set_move_frame_limit(c: &mut Ctx, a: u32, slot: i32, v: i32) {
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((slot as u32).wrapping_mul(movement::SIZE));
    c.set_u16(m + movement::FRAME_LIMIT, v as u16);
}

pub fn atel_set_turn_frame_limit(c: &mut Ctx, a: u32, slot: i32, v: i32) {
    let r = a.wrapping_add(actor::ROTATIONS).wrapping_add((slot as u32).wrapping_mul(rotation::SIZE));
    c.set_u16(r + rotation::FRAME_LIMIT, v as u16);
}

pub fn atel_get_char_handle(c: &mut Ctx, a: u32) -> u32 {
    c.word(a + actor::CHARACTER)
}

pub fn atel_get_elem_handle(c: &mut Ctx, a: u32, i: i32) -> i32 {
    let e = a.wrapping_add(actor::ATTACHMENTS).wrapping_add((i as u32).wrapping_mul(4));
    c.int(e)
}

pub fn atel_set_elem_handle(c: &mut Ctx, a: u32, i: i32, v: i32) {
    let e = a.wrapping_add(actor::ATTACHMENTS).wrapping_add((i as u32).wrapping_mul(4));
    c.set_int(e, v);
}

pub fn atel_set_move_frame_limit_all(c: &mut Ctx, a: u32, v: i32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_move_frame_limit(c, a, i, v);
    }
}

pub fn atel_set_turn_frame_limit_all(c: &mut Ctx, a: u32, v: i32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_turn_frame_limit(c, a, i, v);
    }
}

pub fn atel_set_move_arrival_radius(c: &mut Ctx, a: u32, i: i32, f: f32) {
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((i as u32).wrapping_mul(movement::SIZE));
    c.set_float(m + movement::ARRIVAL_RADIUS, f);
}

pub fn atel_set_move_arrival_radius_all(c: &mut Ctx, a: u32, arrival_radius: f32) {
    for i in (0..ACTOR_SLOTS).rev() {
        let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((i as u32).wrapping_mul(movement::SIZE));
        c.set_float(m + movement::ARRIVAL_RADIUS, arrival_radius);
    }
}

pub fn atel_set_cur_move_speed(c: &mut Ctx, a: u32, speed: f32) {
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE));
    c.set_float(m + movement::SPEED, speed);
}

pub fn atel_set_cur_move_spline(c: &mut Ctx, a: u32, data: u32) {
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE));
    c.set_word(m + movement::SPLINE, data);
}

pub fn atel_set_cur_move_duration(c: &mut Ctx, a: u32, v: f32) {
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE));
    c.set_float(m + movement::DURATION, v);
}

pub fn atel_set_cur_move_progress(c: &mut Ctx, a: u32, v: f32) {
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE));
    c.set_float(m + movement::PROGRESS, v);
}

pub fn atel_set_cur_move_acceleration(c: &mut Ctx, a: u32, acceleration: f32) {
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE));
    c.set_float(m + movement::ACCELERATION, acceleration);
}

pub fn atel_set_move_speed_all(c: &mut Ctx, a: u32, speed: f32) {
    for i in (0..ACTOR_SLOTS).rev() {
        let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((i as u32).wrapping_mul(movement::SIZE));
        c.set_float(m + movement::SPEED, speed);
    }
}

pub fn atel_set_move_yaw_step(c: &mut Ctx, a: u32, i: i32, v: f32) -> f32 {
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((i as u32).wrapping_mul(movement::SIZE));
    c.set_float(m + movement::YAW_STEP, v);
    v
}

pub fn atel_set_move_pitch_step(c: &mut Ctx, a: u32, i: i32, v: f32) -> f32 {
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((i as u32).wrapping_mul(movement::SIZE));
    c.set_float(m + movement::PITCH_STEP, v);
    v
}

pub fn atel_set_turn_speed(c: &mut Ctx, a: u32, i: i32, v: f32) -> f32 {
    let r = a.wrapping_add(actor::ROTATIONS).wrapping_add((i as u32).wrapping_mul(rotation::SIZE));
    c.set_float(r + rotation::SPEED, v);
    v
}

pub fn atel_set_turn_alternate_speed(c: &mut Ctx, a: u32, i: i32, v: f32) -> f32 {
    let r = a.wrapping_add(actor::ROTATIONS).wrapping_add((i as u32).wrapping_mul(rotation::SIZE));
    c.set_float(r + rotation::ALTERNATE_SPEED, v);
    v
}

pub fn atel_set_turn_pitch_step(c: &mut Ctx, a: u32, i: i32, v: f32) -> f32 {
    let r = a.wrapping_add(actor::ROTATIONS).wrapping_add((i as u32).wrapping_mul(rotation::SIZE));
    c.set_float(r + rotation::PITCH_STEP, v);
    v
}

pub fn atel_set_turn_roll_step(c: &mut Ctx, a: u32, i: i32, v: f32) -> f32 {
    let r = a.wrapping_add(actor::ROTATIONS).wrapping_add((i as u32).wrapping_mul(rotation::SIZE));
    c.set_float(r + rotation::ROLL_STEP, v);
    v
}

pub fn atel_set_move_yaw_step_all(c: &mut Ctx, a: u32, f: f32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_move_yaw_step(c, a, i, f);
    }
}

pub fn atel_set_turn_alternate_speed_all(c: &mut Ctx, a: u32, f: f32) -> f32 {
    for i in 0..ACTOR_SLOTS {
        atel_set_turn_alternate_speed(c, a, i, f);
    }
    f
}

pub fn atel_set_move_pitch_step_all(c: &mut Ctx, a: u32, f: f32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_move_pitch_step(c, a, i, f);
    }
}

pub fn atel_set_turn_speed_all(c: &mut Ctx, a: u32, f: f32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_turn_speed(c, a, i, f);
    }
}

pub fn atel_set_turn_pitch_step_all(c: &mut Ctx, a: u32, f: f32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_turn_pitch_step(c, a, i, f);
    }
}

pub fn atel_set_turn_roll_step_all(c: &mut Ctx, a: u32, f: f32) {
    for i in 0..ACTOR_SLOTS {
        atel_set_turn_roll_step(c, a, i, f);
    }
}

pub fn atel_get_rot_yaw_from_id(c: &mut Ctx, id: i32) -> f32 {
    let a = atel_get_basic_work(c, id);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + state::POSE_YAW)
}

pub fn atel_get_rot_pitch_from_id(c: &mut Ctx, id: i32) -> f32 {
    let a = atel_get_basic_work(c, id);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + state::POSE_PITCH)
}

pub fn atel_get_rot_roll_from_id(c: &mut Ctx, id: i32) -> f32 {
    let a = atel_get_basic_work(c, id);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + state::POSE_ROLL)
}

pub fn atel_get_move_yaw_from_id(c: &mut Ctx, id: i32) -> f32 {
    let a = atel_get_basic_work(c, id);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + state::MOVE_YAW)
}

pub fn atel_get_move_pitch_from_id(c: &mut Ctx, id: i32) -> f32 {
    let a = atel_get_basic_work(c, id);
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.float(st + state::MOVE_PITCH)
}

pub fn atel_is_bind(c: &mut Ctx, id: i32) -> i32 {
    let a = atel_get_basic_work(c, id);
    if c.u8(a + actor::BINDING_TYPE) == BIND_CHARACTER && c.word(a + actor::CHARACTER) != 0 {
        return 1;
    }
    0
}

pub fn atel_is_elem_bind(c: &mut Ctx, id: i32, idx: i32) -> i32 {
    let a = atel_get_basic_work(c, id);
    let e = a.wrapping_add(actor::ATTACHMENTS).wrapping_add((idx as u32).wrapping_mul(4));
    if c.u8(a + actor::BINDING_TYPE) == BIND_CHARACTER && c.word(a + actor::CHARACTER) != 0 && c.int(e) != 0 {
        return 1;
    }
    0
}

pub fn atel_set_pos(c: &mut Ctx, a: u32, flag: i32, x: f32, z: f32) {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    c.set_float(st + state::X, x);
    c.set_float(st + state::Y, 0.0);
    c.set_float(st + state::Z, z);
    if c.u8(a + actor::BINDING_TYPE) == BIND_CHARACTER && c.word(a + actor::CHARACTER) != 0 {
        let ch = c.word(a + actor::CHARACTER);
        call::<()>(c, F_Ch_SetPos, &[ch.into(), x.into(), z.into()]);
        let ch = c.word(a + actor::CHARACTER);
        call::<()>(c, F_Ch_ClothReset, &[ch.into()]);
    }
    let cur = c.word(g_AtelCurCtrlWork);
    if c.u16(a + actor::ID) == c.u16(cur + ctrl::CONTROLLED_ACTOR_ID) {
        let st2 = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
        let g = c.word(g_AtelCurCtrlWork);
        for k in 0u32..4 {
            let v = c.float(g + ctrl::MOTION_CURRENT + 4 * k);
            c.set_float(g + ctrl::MOTION_PREVIOUS + 4 * k, v);
        }
        let cx = c.float(st2 + state::X);
        c.set_float(g + ctrl::MOTION_CURRENT, cx);
        let cy = c.float(st2 + state::Y);
        c.set_float(g + ctrl::MOTION_CURRENT + 4, cy);
        let cz = c.float(st2 + state::Z);
        c.set_float(g + ctrl::MOTION_CURRENT + 8, cz);
        c.set_float(g + ctrl::MOTION_CURRENT + 12, 1.0);
        if (c.word(a + actor::FLAGS34) & 0x10) == 0 || flag != 0 {
            for k in 0u32..4 {
                let v = c.float(g + ctrl::MOTION_CURRENT + 4 * k);
                c.set_float(g + ctrl::MOTION_PREVIOUS + 4 * k, v);
            }
        }
        if c.word(a + actor::CHARACTER) != 0 {
            let ch = c.word(a + actor::CHARACTER);
            let enc = call::<i32>(c, F_Ch_IdGetEncount, &[ch.into()]);
            call::<()>(c, F_AtelSetBattleSceneGroup, &[enc.into()]);
            let ch = c.word(a + actor::CHARACTER);
            let dict = call::<i32>(c, F_Ch_IdGetDictionary, &[ch.into()]);
            call::<()>(c, F_AtelSetSaveDicIndex, &[dict.into()]);
        } else {
            call::<()>(c, F_AtelSetBattleSceneGroup, &[0i32.into()]);
            call::<()>(c, F_AtelSetSaveDicIndex, &[0i32.into()]);
        }
    }
    if (c.word(a + actor::FLAGS34) & 0x10) == 0 || flag != 0 {
        let vx = c.float(st + state::X);
        c.set_float(st + state::PX, vx);
        let vy = c.float(st + state::Y);
        c.set_float(st + state::PY, vy);
        let vz = c.float(st + state::Z);
        c.set_float(st + state::PZ, vz);
    }
    let cur = c.word(g_AtelCurCtrlWork);
    let wf = c.word(cur + ctrl::FLAGS);
    c.set_word(cur + ctrl::FLAGS, wf | 0x0010_0000);
}

pub fn ch_set_pos3_thunk(c: &mut Ctx, chr: u32, x: f32, y: f32, z: f32) {
    call::<()>(c, F_Ch_SetPos3, &[chr.into(), x.into(), y.into(), z.into()]);
}

pub fn atel_set_pos3d(c: &mut Ctx, a: u32, flag: i32, x: f32, y: f32, z: f32) {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    if st == 0 {
        return;
    }
    c.set_float(st + state::X, x);
    c.set_float(st + state::Y, y);
    c.set_float(st + state::Z, z);
    match c.u8(a + actor::BINDING_TYPE) {
        1 => {
            if c.word(a + actor::CHARACTER) != 0 {
                let ch = c.word(a + actor::CHARACTER);
                ch_set_pos3_thunk(c, ch, x, y, z);
                let ch = c.word(a + actor::CHARACTER);
                call::<()>(c, F_Ch_ClothReset, &[ch.into()]);
            }
        }
        2 => {
            let cam = c.int(a + actor::CAMERA_HANDLE);
            with_stack(c, 16, |c, v| {
                c.set_float(v, x);
                c.set_float(v + 4, y);
                c.set_float(v + 8, z);
                c.set_float(v + 12, 1.0);
                call::<()>(c, F_MsCameraSetRect, &[cam.into(), 1i32.into(), v.into()]);
            });
        }
        _ => {}
    }
    let cur = c.word(g_AtelCurCtrlWork);
    if c.u16(a + actor::ID) == c.u16(cur + ctrl::CONTROLLED_ACTOR_ID) {
        let g = c.word(g_AtelCurCtrlWork);
        for k in 0u32..4 {
            let v = c.float(g + ctrl::MOTION_CURRENT + 4 * k);
            c.set_float(g + ctrl::MOTION_PREVIOUS + 4 * k, v);
        }
        let g = c.word(g_AtelCurCtrlWork);
        c.set_float(g + ctrl::MOTION_CURRENT, x);
        c.set_float(g + ctrl::MOTION_CURRENT + 4, y);
        c.set_float(g + ctrl::MOTION_CURRENT + 8, z);
        c.set_float(g + ctrl::MOTION_CURRENT + 12, 1.0);
        if (c.word(a + actor::FLAGS34) & 0x10) == 0 || flag != 0 {
            let g = c.word(g_AtelCurCtrlWork);
            for k in 0u32..4 {
                let v = c.float(g + ctrl::MOTION_CURRENT + 4 * k);
                c.set_float(g + ctrl::MOTION_PREVIOUS + 4 * k, v);
            }
        }
        if c.word(a + actor::CHARACTER) != 0 {
            let ch = c.word(a + actor::CHARACTER);
            let enc = call::<i32>(c, F_Ch_IdGetEncount, &[ch.into()]);
            call::<()>(c, F_AtelSetBattleSceneGroup, &[enc.into()]);
            let ch = c.word(a + actor::CHARACTER);
            let dict = call::<i32>(c, F_Ch_IdGetDictionary, &[ch.into()]);
            call::<()>(c, F_AtelSetSaveDicIndex, &[dict.into()]);
        } else {
            call::<()>(c, F_AtelSetBattleSceneGroup, &[0i32.into()]);
            call::<()>(c, F_AtelSetSaveDicIndex, &[0i32.into()]);
        }
    }
    if (c.word(a + actor::FLAGS34) & 0x10) == 0 || flag != 0 {
        let vx = c.float(st + state::X);
        c.set_float(st + state::PX, vx);
        let vy = c.float(st + state::Y);
        c.set_float(st + state::PY, vy);
        let vz = c.float(st + state::Z);
        c.set_float(st + state::PZ, vz);
    }
    let cur = c.word(g_AtelCurCtrlWork);
    let wf = c.word(cur + ctrl::FLAGS);
    c.set_word(cur + ctrl::FLAGS, wf | 0x0010_0000);
}

pub fn atel_get_cur_move_block(c: &mut Ctx, a: u32) -> u32 {
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE))
}

pub fn atel_set_level_vectors(c: &mut Ctx, a: u32, x: f32, y: f32, z: f32) {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let slot = c.u8(a + actor::SLOT_IDX) as u32;
    let s = a.wrapping_add(actor::MOVEMENTS).wrapping_add(slot.wrapping_mul(movement::SIZE));
    c.set_float(s + movement::TARGET_X, x);
    c.set_float(s + movement::TARGET_Y, y);
    c.set_float(s + movement::TARGET_Z, z);
    let sx = c.float(st + state::X);
    c.set_float(s + movement::START_X, sx);
    let sy = c.float(st + state::Y);
    c.set_float(s + movement::START_Y, sy);
    let sz = c.float(st + state::Z);
    c.set_float(s + movement::START_Z, sz);
}

pub fn atel_set_level_vectors_xz(c: &mut Ctx, a: u32, x: f32, z: f32) {
    atel_set_level_vectors(c, a, x, 0.0, z);
}

pub fn script_stop_move(c: &mut Ctx, a: u32, slot_index: i32) -> i32 {
    let mut selected = slot_index;
    if selected < 0 {
        selected = c.u8(a + actor::SLOT_IDX) as i32;
    }
    let bd = atel_get_slot_bind(c, a, selected);
    let source = c.word(bd + bind::MOVEMENT);
    if (c.u16(source + movement::FLAGS) & 0x4000) != 0 {
        script_stop_turn(c, a, selected);
    }
    let mut i: i32 = 0;
    let mut destination = a.wrapping_add(actor::MOVEMENTS);
    let mut more: i32;
    loop {
        more = (i < ACTOR_SLOTS) as i32;
        if more == 0 {
            break;
        }
        let bd = atel_get_slot_bind(c, a, i);
        if c.word(bd + bind::MOVEMENT) == source {
            c.set_word(bd + bind::MOVEMENT, destination);
            let v = c.float(source + movement::TARGET_X);
            c.set_float(destination + movement::TARGET_X, v);
            c.set_u16(destination + movement::FLAGS, 0);
            let v = c.float(source + movement::TARGET_Y);
            c.set_float(destination + movement::TARGET_Y, v);
            let v = c.float(source + movement::TARGET_Z);
            c.set_float(destination + movement::TARGET_Z, v);
            let v = c.float(source + movement::ARRIVAL_RADIUS);
            c.set_float(destination + movement::ARRIVAL_RADIUS, v);
            let v = c.float(source + movement::F44);
            c.set_float(destination + movement::F44, v);
            let v = c.float(source + movement::F48);
            c.set_float(destination + movement::F48, v);
            let v = c.float(source + movement::PROGRESS);
            c.set_float(destination + movement::PROGRESS, v);
            let v = c.float(source + movement::DURATION);
            c.set_float(destination + movement::DURATION, v);
        }
        destination = destination.wrapping_add(movement::SIZE);
        i += 1;
    }
    more
}

pub fn script_stop_turn(c: &mut Ctx, a: u32, slot_index: i32) -> i32 {
    let mut selected = slot_index;
    if selected < 0 {
        selected = c.u8(a + actor::SLOT_IDX) as i32;
    }
    let mut i: i32 = 0;
    let mut destination = a.wrapping_add(actor::ROTATIONS);
    let bd = atel_get_slot_bind(c, a, selected);
    let source = c.word(bd + bind::ROTATION);
    let mut more: i32;
    loop {
        more = (i < ACTOR_SLOTS) as i32;
        if more == 0 {
            break;
        }
        let bd = atel_get_slot_bind(c, a, i);
        if c.word(bd + bind::ROTATION) == source {
            c.set_word(bd + bind::ROTATION, destination);
            let v = c.float(source + rotation::TARGET_YAW);
            c.set_float(destination + rotation::TARGET_YAW, v);
            c.set_u16(destination + rotation::FLAGS, 0);
            let v = c.float(source + rotation::TARGET_PITCH);
            c.set_float(destination + rotation::TARGET_PITCH, v);
            let v = c.float(source + rotation::TARGET_ROLL);
            c.set_float(destination + rotation::TARGET_ROLL, v);
            let v = c.float(source + rotation::DELTA_YAW);
            c.set_float(destination + rotation::DELTA_YAW, v);
            let v = c.float(source + rotation::DELTA_PITCH);
            c.set_float(destination + rotation::DELTA_PITCH, v);
            let v = c.float(source + rotation::DELTA_ROLL);
            c.set_float(destination + rotation::DELTA_ROLL, v);
            let v = c.float(source + rotation::DURATION);
            c.set_float(destination + rotation::DURATION, v);
            let v = c.float(source + rotation::PROGRESS);
            c.set_float(destination + rotation::PROGRESS, v);
        }
        destination = destination.wrapping_add(rotation::SIZE);
        i += 1;
    }
    more
}

pub fn atel_share_move_block(c: &mut Ctx, a: u32, n: i32, mask: i32, flags: i32) {
    let mut n = n;
    let mut mask = mask;
    let bd = atel_get_slot_bind(c, a, n);
    let slot = a.wrapping_add(actor::MOVEMENTS).wrapping_add((n as u32).wrapping_mul(movement::SIZE));
    c.set_word(bd + bind::MOVEMENT, slot);
    mask |= 1i32.wrapping_shl(n as u32);
    if (flags & 0x20) != 0 {
        n = 7;
    }
    if n >= 0 {
        let mut i: i32 = 0;
        loop {
            let b = atel_get_slot_bind(c, a, i);
            if (mask.wrapping_shr(i as u32) & 1) != 0 {
                let mv = c.word(b + bind::MOVEMENT);
                let mv_flags = c.u16(mv + movement::FLAGS) as i32;
                if (flags & 0x100) == 0 || (mv_flags & 0xFF80) == 0 {
                    c.set_word(b + bind::MOVEMENT, slot);
                }
            }
            i += 1;
            if i > n {
                break;
            }
        }
    }
}

pub fn atel_share_turn_block(c: &mut Ctx, a: u32, n: i32, mask: i32, flags: i32) {
    let mut n = n;
    let mut mask = mask;
    let bd = atel_get_slot_bind(c, a, n);
    let slot = a.wrapping_add(actor::ROTATIONS).wrapping_add((n as u32).wrapping_mul(rotation::SIZE));
    c.set_word(bd + bind::ROTATION, slot);
    mask |= 1i32.wrapping_shl(n as u32);
    if (flags & 0x20) != 0 {
        n = 7;
    }
    if n >= 0 {
        let mut i: i32 = 0;
        loop {
            let b = atel_get_slot_bind(c, a, i);
            if (mask.wrapping_shr(i as u32) & 1) != 0 {
                let ro = c.word(b + bind::ROTATION);
                let ro_flags = c.u16(ro + rotation::FLAGS) as i32;
                if (flags & 0x100) == 0 || (ro_flags & 0xFFE0) == 0 {
                    c.set_word(b + bind::ROTATION, slot);
                }
            }
            i += 1;
            if i > n {
                break;
            }
        }
    }
}

pub fn atel_start_move_block(c: &mut Ctx, a: u32, p: i32, q: i32, h: i32) {
    let slot_index = c.u8(a + actor::SLOT_IDX) as i32;
    atel_get_slot_bind(c, a, slot_index);
    let m = a.wrapping_add(actor::MOVEMENTS).wrapping_add((slot_index as u32).wrapping_mul(movement::SIZE));
    c.set_u16(m + movement::TARGET_ACTOR, h as u16);
    c.set_u16(m + movement::FLAGS, q as u16);
    c.set_u16(m + movement::ELAPSED, 0);
    atel_share_move_block(c, a, slot_index, p, q);
}

pub fn atel_start_turn_block(c: &mut Ctx, a: u32, p: i32, q: i32, h: i32) {
    let slot_index = c.u8(a + actor::SLOT_IDX) as i32;
    let r = a.wrapping_add(actor::ROTATIONS).wrapping_add((slot_index as u32).wrapping_mul(rotation::SIZE));
    c.set_u16(r + rotation::TARGET_ACTOR, h as u16);
    c.set_u16(r + rotation::FLAGS, q as u16);
    c.set_u16(r + rotation::ELAPSED, 0);
    atel_share_turn_block(c, a, slot_index, p, q);
}

pub fn atel_copy_turn_angles(c: &mut Ctx, a: u32, mask: i32) {
    let st = call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()]);
    let slot_index = c.u8(a + actor::SLOT_IDX) as i32;
    let bd = atel_get_slot_bind(c, a, slot_index);
    let ro = c.word(bd + bind::ROTATION);
    if (mask & 1) != 0 {
        let v = c.float(st + state::POSE_YAW);
        c.set_float(ro + rotation::SAVED_YAW, v);
    }
    if (mask & 2) != 0 {
        let v = c.float(st + state::POSE_PITCH);
        c.set_float(ro + rotation::SAVED_PITCH, v);
    }
    if (mask & 4) != 0 {
        let v = c.float(st + state::POSE_ROLL);
        c.set_float(ro + rotation::SAVED_ROLL, v);
    }
}

pub fn atel_exec_init_func(c: &mut Ctx, p: u32) {
    let temp_2 = atel_get_ctrlwork_actor_total(c, p);
    let temp_19 = c.u8(p + ctrl::B08);
    for var_16 in 0..temp_2 {
        let temp_16 = atel_get_basic_work(c, var_16);
        loop {
            call::<i32>(c, F_Script_Run, &[temp_16.into(), temp_19.into(), 1i32.into()]);
            if (c.word(temp_16 + actor::FLAGS34) & 0x10) != 0 {
                break;
            }
        }
    }
    for var_16 in 0..temp_2 {
        call::<()>(c, F_AtelDecodeSignal, &[var_16.into(), (-1i32).into()]);
    }
    let f = c.word(p + ctrl::FLAGS);
    c.set_word(p + ctrl::FLAGS, f | 8);
}

pub fn atel_set_interaction_event(c: &mut Ctx, v: i32) {
    let cur = c.word(g_AtelCurCtrlWork);
    c.set_u8(cur + ctrl::INTERACTION_EVENT, v as u8);
    c.set_u8(cur + ctrl::INTERACTION_ACTIVE, 1);
    c.set_u16(cur + ctrl::INTERACTION_ACTOR_ID, 0xFFFF);
}

pub fn atel_clear_interaction_active(c: &mut Ctx) {
    let cur = c.word(g_AtelCurCtrlWork);
    c.set_u8(cur + ctrl::INTERACTION_ACTIVE, 0);
}

pub fn atel_run_ctrl_workers(c: &mut Ctx, w: u32, flag: i32, clear_flag: i32) {
    let save = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let total = atel_get_ctrlwork_actor_total(c, w);
    let b8 = c.u8(w + ctrl::B08) as i32;
    loop {
        let mut res: i32 = 0;
        if flag != 0 {
            atel_clear_interaction_active(c);
            let wf = c.word(w + ctrl::FLAGS);
            c.set_word(w + ctrl::FLAGS, wf & !0x4);
            let trig: u16;
            if c.int(g_AtelCtrlWorkIndex) < 2 {
                let ctrl_v = atel_get_controler(c);
                trig = call::<i32>(c, F_TkGetControlerBind, &[0i32.into(), 0i32.into(), ctrl_v.into()]) as u16;
                let held = atel_get_pad_held(c);
                call::<i32>(c, F_TkGetControlerBind, &[0i32.into(), 0i32.into(), held.into()]);
                let held2 = atel_get_pad_held2(c);
                call::<i32>(c, F_TkGetControlerBind, &[0i32.into(), 0i32.into(), held2.into()]);
            } else {
                trig = 0;
            }
            call::<()>(c, F_MsBattleEncountFlag, &[0i32.into()]);
            let sf = c.word(save + save::CONTROL10_FLAGS);
            c.set_word(save + save::CONTROL10_FLAGS, (sf | 0x0200_0000) & !0x0400_0000);
            let cur = c.word(g_AtelCurCtrlWork);
            let cf = c.word(cur + ctrl::FLAGS);
            c.set_word(cur + ctrl::FLAGS, cf & !0x10);
            if (trig & 0xA0) != 0 {
                match call::<i32>(c, F_Atel_WindowsBusy, &[]) {
                    0 => {
                        let cur = c.word(g_AtelCurCtrlWork);
                        if (c.word(cur + ctrl::FLAGS) & 0x22) != 0 {
                            let mut arg = 1;
                            if (trig & 0x20) != 0 {
                                arg = 0;
                            }
                            atel_set_interaction_event(c, arg);
                        }
                    }
                    1 => {
                        if (trig & 0x20) != 0 {
                            let wf = c.word(w + ctrl::FLAGS);
                            c.set_word(w + ctrl::FLAGS, wf | 0x4);
                        }
                    }
                    _ => {}
                }
            }
        }
        for i in 0..total {
            c.set_int(g_AtelCurActorIndex, i);
            let a = atel_get_basic_work(c, i);
            let r: i32 = if flag != 0 {
                call::<i32>(c, F_Script_Run, &[a.into(), b8.into(), 1i32.into()])
            } else if (c.word(a + actor::FLAGS34) & flags34::ACTIVE) != 0 {
                call::<i32>(c, F_Script_Run, &[a.into(), b8.into(), 0i32.into()])
            } else {
                0
            };
            res |= r;
        }
        let cur = c.word(g_AtelCurCtrlWork);
        let cf = c.word(cur + ctrl::FLAGS);
        c.set_word(cur + ctrl::FLAGS, cf & !0x0010_0000);
        let cur = c.word(g_AtelCurCtrlWork);
        if c.u8(cur + ctrl::INTERACTION_ACTIVE) == 1
            && c.u16(cur + ctrl::INTERACTION_ACTOR_ID) != 0xFFFF
            && (c.word(cur + ctrl::FLAGS) & 0x22) != 0
            && flag != 0
        {
            let cur = c.word(g_AtelCurCtrlWork);
            let actor_id = c.u16(cur + ctrl::INTERACTION_ACTOR_ID);
            let ev = c.u8(cur + ctrl::INTERACTION_EVENT);
            call::<()>(c, F_Atel_AddLoveParam, &[actor_id.into(), ev.into()]);
            let cur = c.word(g_AtelCurCtrlWork);
            let actor_id = c.u16(cur + ctrl::INTERACTION_ACTOR_ID);
            let ev = c.u8(cur + ctrl::INTERACTION_EVENT);
            call::<i32>(c, F_AtelEventSystemRequestFreeLevel, &[0xFFFFi32.into(), actor_id.into(), ev.into()]);
        }
        for i in 0..total {
            let a = atel_get_basic_work(c, i);
            if flag != 0 {
                call::<()>(c, F_AtelDecodeSignal, &[i.into(), (-1i32).into()]);
                let w34 = c.word(a + actor::FLAGS34);
                let w34 = (w34 & !flags34::ACTIVE) | (((w34 >> 25) & 3) << 23);
                c.set_word(a + actor::FLAGS34, w34);
                let w34 = c.word(a + actor::FLAGS34) & !flags34::QUEUED;
                c.set_word(a + actor::FLAGS34, w34);
            } else {
                if (c.word(a + actor::FLAGS34) & flags34::QUEUED) != 0 {
                    let w34 = c.word(a + actor::FLAGS34);
                    let w34 = (w34 & !flags34::ACTIVE) | (((w34 >> 25) & 3) << 23);
                    c.set_word(a + actor::FLAGS34, w34);
                    let w34 = c.word(a + actor::FLAGS34) & !flags34::QUEUED;
                    c.set_word(a + actor::FLAGS34, w34);
                }
                if (c.word(a + actor::FLAGS34) & flags34::ACTIVE) != 0 {
                    call::<()>(c, F_AtelDecodeSignal, &[i.into(), (-1i32).into()]);
                    let w34 = c.word(a + actor::FLAGS34);
                    let act = (w34 >> 23) & 3;
                    let w34 = (w34 & !flags34::ACTIVE) | ((act.wrapping_sub(1) & 3) << 23);
                    c.set_word(a + actor::FLAGS34, w34);
                }
            }
            if clear_flag != 0 {
                let w34 = c.word(a + actor::FLAGS34) & !flags34::PROPAGATE;
                c.set_word(a + actor::FLAGS34, w34);
            }
        }
        if (res & 0x8000) != 0 {
            let cur = c.word(g_AtelCurCtrlWork);
            c.set_u8(cur + ctrl::B08, 3);
            res &= !0x8000;
        }
        res &= !0xC000;
        if res == 0 {
            break;
        }
    }
}

pub fn atel_exec_ctrl_event_init(c: &mut Ctx, w: u32, flag: i32) {
    with_stack(c, 0x80, |c, buf| {
        if flag != 0 {
            call::<i32>(c, F_MsBattleExeClear, &[]);
        }
        let mut done: i32 = 1;
        let total = atel_get_ctrlwork_actor_total(c, w);
        let wf = c.word(w + ctrl::FLAGS);
        c.set_word(w + ctrl::FLAGS, wf & !0x4);
        let trig: i32;
        if c.int(g_AtelCtrlWorkIndex) < 2 {
            let ctrl_v = atel_get_controler(c);
            trig = call::<i32>(c, F_TkGetControlerBind, &[0i32.into(), 0i32.into(), ctrl_v.into()]);
        } else {
            trig = 0;
        }
        if (trig & 0x20) != 0 {
            if call::<i32>(c, F_Atel_WindowsBusy, &[]) == 1 {
                let wf = c.word(w + ctrl::FLAGS);
                c.set_word(w + ctrl::FLAGS, wf | 0x4);
            }
        }
        let script = c.word(w + ctrl::SCRIPT);
        let init = c.int(script + blob::INIT_OFFSET);
        if init != 0 {
            call::<()>(c, F_AtelPs2DebugString2, &[script.wrapping_add(init as u32).into()]);
        }
        for i in 0..total {
            c.set_int(g_AtelCurActorIndex, i);
            let text = c.int(w + ctrl::W20C);
            call::<i32>(c, F_sprintf, &[buf.into(), g_AtelCtrlEventIniFmt.into(), i.into(), text.into()]);
            call::<()>(c, F_AtelPs2DebugString, &[buf.into()]);
            let idx = c.int(g_AtelCurActorIndex);
            let a = atel_get_basic_work(c, idx);
            if (c.word(a + actor::FLAGS34) & 0x10) == 0 {
                call::<i32>(c, F_Script_Run, &[a.into(), 0i32.into(), 1i32.into()]);
            }
            if (c.word(a + actor::FLAGS34) & 0x10) == 0 {
                done = 0;
            }
        }
        let wf = c.word(w + ctrl::FLAGS);
        c.set_word(w + ctrl::FLAGS, (wf & !0x8) | (((done as u32) & 1) << 3));
        if done != 0 {
            call::<()>(c, F_AtelPs2DebugString, &[g_AtelMsgDecodeSignal.into()]);
            for i in 0..total {
                call::<()>(c, F_AtelDecodeSignal, &[i.into(), (-1i32).into()]);
            }
            call::<()>(c, F_AtelPs2DebugString, &[g_AtelMsgEventStart.into()]);
            call::<()>(c, F_op_event_effect_init, &[]);
            call::<()>(c, F_AtelClearPauseFlag, &[]);
            let f210 = c.word(w + ctrl::F210);
            c.set_word(w + ctrl::F210, f210 | 0x10);
        } else {
            let text = c.int(w + ctrl::W20C);
            call::<i32>(c, F_sprintf, &[buf.into(), g_AtelCtrlEventInitFmt.into(), text.into()]);
            call::<()>(c, F_AtelPs2DebugString, &[buf.into()]);
            let n = c.int(w + ctrl::W20C);
            c.set_int(w + ctrl::W20C, n.wrapping_add(1));
        }
    });
}

pub fn atel_ctrl_exec(c: &mut Ctx, w: u32) {
    if (c.word(w + ctrl::FLAGS) & 8) != 0 {
        atel_run_ctrl_workers(c, w, 1, 1);
    } else {
        atel_exec_ctrl_event_init(c, w, 0);
    }
}

pub fn atel_exec_ctrl_event(c: &mut Ctx, w: u32) {
    if (c.word(w + ctrl::FLAGS) & 8) != 0 {
        atel_run_ctrl_workers(c, w, 1, 0);
        atel_run_ctrl_workers(c, w, 0, 0);
        atel_run_ctrl_workers(c, w, 0, 1);
    } else {
        atel_exec_ctrl_event_init(c, w, 1);
    }
    if call::<i32>(c, F_AtelCheckCallbackQue, &[0i32.into()]) != 0 {
        call::<i32>(c, F_AtelExecCallbackQue, &[0i32.into()]);
    }
}

pub fn atel_get_slot_bind(c: &mut Ctx, a: u32, slot: i32) -> u32 {
    let mut slot = if slot > -1 { slot } else { 0 };
    let t = c.u8(c.word(a + actor::HDR) + hdr::TYPE) as i32;
    if t < 7 {
        if t >= 5 {
            slot = if slot < COMPACT_SLOTS { slot } else { COMPACT_SLOTS - 1 };
            return a.wrapping_add(actor::WORK_BINDINGS).wrapping_add((slot as u32).wrapping_mul(bind::SIZE));
        }
    }
    slot = if slot < ACTOR_SLOTS { slot } else { ACTOR_SLOTS - 1 };
    a.wrapping_add(actor::WORK_BINDINGS).wrapping_add((slot as u32).wrapping_mul(bind::SIZE))
}

game! {
    F_AtelUpdatePadState => atel_update_pad_state();
    F_AtelGetPadHeld => atel_get_pad_held() -> i32;
    F_AtelGetPadHeld2 => atel_get_pad_held2() -> i32;
    F_AtelGetControlerRept => atel_get_controler_rept() -> i32;
    F_AtelGetPadRept2 => atel_get_pad_rept2() -> i32;
    F_AtelGetControler => atel_get_controler() -> i32;
    F_AtelGetPadTrigR => atel_get_pad_trig_r() -> i32;
    F_AtelReportError => atel_report_error(u32, i32) -> i32;
    F_AtelGetMesWinWork => atel_get_mes_win_work(i32) -> u32;
    F_AtelGetCtrlworkActorTotal => atel_get_ctrlwork_actor_total(u32) -> i32;
    F_Atel_TkCtrlHookStub => atel_tk_ctrl_hook_stub(i32);
    F_AtelGetCurrentActorTotal => atel_get_current_actor_total() -> i32;
    F_AtelClearBasicWorkCache => atel_clear_basic_work_cache();
    F_AtelGetBasicWork => atel_get_basic_work(i32) -> u32;
    F_AtelGetRealVarAdrs => atel_get_real_var_adrs(u32, u32) -> u32;
    F_AtelGetIDFromBindPC => atel_get_id_from_bind_pc(i32) -> i32;
    F_AtelGetPartyWorker => atel_get_party_worker(i32) -> i32;
    F_AtelGetBoundPcId => atel_get_bound_pc_id(u32) -> i32;
    F_AtelGetBindPCFromID => atel_get_bind_pc_from_id(i32) -> i32;
    F_AtelGetHideStatus => atel_get_hide_status(u32) -> i32;
    F_AtelGetHideStatusFromID => atel_get_hide_status_from_id(i32) -> i32;
    F_AtelGetKeepBattleParty => atel_get_keep_battle_party(u32) -> i32;
    F_AtelGetKeepBattlePartyFromID => atel_get_keep_battle_party_from_id(i32) -> i32;
    F_AtelGetCharHandleFromBindPC => atel_get_char_handle_from_bind_pc(i32) -> u32;
    F_AtelGetCharHandleFromBindPC2 => atel_get_char_handle_from_bind_pc2(i32) -> u32;
    F_AtelGetElemHandleFromBindPC => atel_get_elem_handle_from_bind_pc(i32, i32) -> i32;
    F_AtelGetElemHandleFromBindPC2 => atel_get_elem_handle_from_bind_pc2(i32, i32) -> i32;
    F_AtelGetActorNumber => atel_get_actor_number(u32) -> i32;
    F_AtelGetLineNumber => atel_get_line_number(u32) -> i32;
    F_AtelGetELineNumber => atel_get_eline_number(u32) -> i32;
    F_AtelGetBgNumber => atel_get_bg_number(u32) -> i32;
    F_AtelGetBgNumber_thunk => atel_get_bg_number_thunk(u32) -> i32;
    F_AtelGetNamespaceNumber => atel_get_namespace_number(u32) -> i32;
    F_AtelGetIndexWork => atel_get_index_work(u32, i32) -> u32;
    F_func_0013B2D8 => func_0013b2d8(u32) -> f32;
    F_AtelSetMoveFrameLimit => atel_set_move_frame_limit(u32, i32, i32);
    F_AtelSetTurnFrameLimit => atel_set_turn_frame_limit(u32, i32, i32);
    F_AtelGetCharHandle => atel_get_char_handle(u32) -> u32;
    F_AtelGetElemHandle => atel_get_elem_handle(u32, i32) -> i32;
    F_AtelSetElemHandle => atel_set_elem_handle(u32, i32, i32);
    F_AtelSetMoveFrameLimitAll => atel_set_move_frame_limit_all(u32, i32);
    F_AtelSetTurnFrameLimitAll => atel_set_turn_frame_limit_all(u32, i32);
    F_AtelSetMoveArrivalRadius => atel_set_move_arrival_radius(u32, i32, f32);
    F_AtelSetMoveArrivalRadiusAll => atel_set_move_arrival_radius_all(u32, f32);
    F_AtelSetCurMoveSpeed => atel_set_cur_move_speed(u32, f32);
    F_AtelSetCurMoveSpline => atel_set_cur_move_spline(u32, u32);
    F_AtelSetCurMoveDuration => atel_set_cur_move_duration(u32, f32);
    F_AtelSetCurMoveProgress => atel_set_cur_move_progress(u32, f32);
    F_AtelSetCurMoveAcceleration => atel_set_cur_move_acceleration(u32, f32);
    F_AtelSetMoveSpeedAll => atel_set_move_speed_all(u32, f32);
    F_AtelSetMoveYawStep => atel_set_move_yaw_step(u32, i32, f32) -> f32;
    F_AtelSetMovePitchStep => atel_set_move_pitch_step(u32, i32, f32) -> f32;
    F_AtelSetTurnSpeed => atel_set_turn_speed(u32, i32, f32) -> f32;
    F_AtelSetTurnAlternateSpeed => atel_set_turn_alternate_speed(u32, i32, f32) -> f32;
    F_AtelSetTurnPitchStep => atel_set_turn_pitch_step(u32, i32, f32) -> f32;
    F_AtelSetTurnRollStep => atel_set_turn_roll_step(u32, i32, f32) -> f32;
    F_AtelSetMoveYawStepAll => atel_set_move_yaw_step_all(u32, f32);
    F_AtelSetTurnAlternateSpeedAll => atel_set_turn_alternate_speed_all(u32, f32) -> f32;
    F_AtelSetMovePitchStepAll => atel_set_move_pitch_step_all(u32, f32);
    F_AtelSetTurnSpeedAll => atel_set_turn_speed_all(u32, f32);
    F_AtelSetTurnPitchStepAll => atel_set_turn_pitch_step_all(u32, f32);
    F_AtelSetTurnRollStepAll => atel_set_turn_roll_step_all(u32, f32);
    F_AtelGetRotYawFromID => atel_get_rot_yaw_from_id(i32) -> f32;
    F_AtelGetRotPitchFromID => atel_get_rot_pitch_from_id(i32) -> f32;
    F_AtelGetRotRollFromID => atel_get_rot_roll_from_id(i32) -> f32;
    F_AtelGetMoveYawFromID => atel_get_move_yaw_from_id(i32) -> f32;
    F_AtelGetMovePitchFromID => atel_get_move_pitch_from_id(i32) -> f32;
    F_AtelIsBind => atel_is_bind(i32) -> i32;
    F_AtelIsElemBind => atel_is_elem_bind(i32, i32) -> i32;
    F_AtelSetPos => atel_set_pos(u32, i32, f32, f32);
    F_Ch_SetPos3_thunk => ch_set_pos3_thunk(u32, f32, f32, f32);
    F_AtelSetPos3d => atel_set_pos3d(u32, i32, f32, f32, f32);
    F_AtelGetCurMoveBlock => atel_get_cur_move_block(u32) -> u32;
    F_Atel_SetLevelVectors => atel_set_level_vectors(u32, f32, f32, f32);
    F_Atel_SetLevelVectorsXZ => atel_set_level_vectors_xz(u32, f32, f32);
    F_Script_StopMove => script_stop_move(u32, i32) -> i32;
    F_Script_StopTurn => script_stop_turn(u32, i32) -> i32;
    F_Atel_ShareMoveBlock => atel_share_move_block(u32, i32, i32, i32);
    F_AtelShareTurnBlock => atel_share_turn_block(u32, i32, i32, i32);
    F_Atel_StartMoveBlock => atel_start_move_block(u32, i32, i32, i32);
    F_AtelStartTurnBlock => atel_start_turn_block(u32, i32, i32, i32);
    F_Atel_CopyTurnAngles => atel_copy_turn_angles(u32, i32);
    F_AtelExecInitFunc => atel_exec_init_func(u32);
    F_AtelSetInteractionEvent => atel_set_interaction_event(i32);
    F_AtelClearInteractionActive => atel_clear_interaction_active();
    F_Atel_RunCtrlWorkers => atel_run_ctrl_workers(u32, i32, i32);
    F_AtelExecCtrlEventInit => atel_exec_ctrl_event_init(u32, i32);
    F_Atel_CtrlExec => atel_ctrl_exec(u32);
    F_AtelExecCtrlEvent => atel_exec_ctrl_event(u32);
    F_AtelGetSlotBind => atel_get_slot_bind(u32, i32) -> u32;
}
