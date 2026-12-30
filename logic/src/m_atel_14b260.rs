//! ATEL script runtime: controller and actor setup and removal, native operation tables, signal requests, sound stop, HDD and Dolby options.
use crate::prelude::*;

const ATEL_REQUIRE_FREE_LEVEL: i32 = 0;
const ATEL_REQUIRE_FREE_ENTRY: i32 = 1;
const ATEL_QUEUE_SIGNAL: i32 = 2;
const ATEL_POLL_DONE: i32 = 1;
const ATEL_POLL_CONTINUE: i32 = 4;
const ATEL_BIND_CHARACTER: u8 = 1;

/// func_20594F8, named by its address.
const FUNC_20594F8: u32 = 0x0205_94F8;

mod save_menu {
    pub const FLAGS: u32 = 0x0;
    pub const MASK: u32 = 0x0;
}

mod ev {
    pub const NAMESPACE_COUNT: u32 = 0x10;
    pub const ACTOR_COUNT: u32 = 0xc;
    pub const LINE_COUNT: u32 = 0x14;
    pub const BACKGROUND_COUNT: u32 = 0x16;
    pub const EVENT_LINE_COUNT: u32 = 0x18;
    pub const EXTERNAL_VARS: u32 = 0x30;
    pub const MESSAGES: u32 = 0x34;
    pub const ALTERNATE_MESSAGES: u32 = 0x38;
    pub const ON_EVENT: u32 = 0x4c;
    pub const ON_INIT: u32 = 0x50;
    pub const RESOLVE_LOCAL: u32 = 0x54;
    pub const SCRIPTS: u32 = 0x1f8;
    pub const SCRIPT_FLAGS: u32 = 0x1fc;
}

mod actor {
    pub const HDR: u32 = 0x0;
    pub const BLOB: u32 = 0x4;
    pub const ID: u32 = 0x2e;
    pub const FLAGS34: u32 = 0x34;
    pub const FLAGS38: u32 = 0x38;
    pub const SYSTEM_ENTRIES: u32 = 0x44;
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const SYSTEM_EVENT_MASK: u32 = 0xab;
    pub const LOCAL_VARS: u32 = 0xb8;
    pub const ATTACHED_CHARACTERS: u32 = 0xaf4;
}

mod actor_hdr {
    pub const INT_CONSTANTS_OFFSET: u32 = 0x18;
    pub const FLOAT_CONSTANTS_OFFSET: u32 = 0x1c;
}

mod operation {
    pub const INVOKE: u32 = 0x0;
    pub const POLL: u32 = 0x4;
    pub const FLOAT_RESULT: u32 = 0x8;
    pub const INT_RESULT: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod dbg {
    pub const COUNT: u32 = 0x0;
    pub const ENTRIES: u32 = 0x4;
    pub const ENTRY_SIZE: u32 = 0xc;
}

mod dbg_entry {
    pub const BUFFER: u32 = 0x0;
    pub const SOURCE: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

mod init_info {
    pub const INITIALIZE: u32 = 0x0;
    pub const ID: u32 = 0x4;
    pub const CONTROLLER: u32 = 0x8;
    pub const BIN: u32 = 0xc;
    pub const INDEX: u32 = 0x10;
    pub const HDR: u32 = 0x14;
    pub const BLOB: u32 = 0x18;
    pub const W1C: u32 = 0x1c;
    pub const SIZE: u32 = 0x20;
}

pub fn tk_refresh_hdd(c: &mut Ctx) {
    let one: i32 = 1;
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    let cfg = call::<u32>(c, F_TkGetFFXCofingAdrs, &[]);
    let mut flag = (c.int(menu + save_menu::FLAGS) >> 13) & 1;

    if call::<i32>(c, F_hdd_install_error_get, &[]) == 3 || call::<i32>(c, F_get_hdd_inst_info, &[]) != one {
        flag = 0;
    }
    c.set_u8(cfg + 0xe, flag as u8);
    c.set_u8(g_HddMode, flag as u8);
    call::<()>(c, F_TkRefreshHDDMode, &[]);
}

pub fn atel_set_dolby(c: &mut Ctx, v: i32) {
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    let flags = menu + save_menu::MASK;
    if v != 0 {
        let x = c.word(flags) | 0x80;
        c.set_word(flags, x);
    } else {
        let x = c.word(flags) & !0x80;
        c.set_word(flags, x);
    }
    call::<()>(c, F_TkRefreshSoundMode, &[]);
}

pub fn atel_stop_sound_all(c: &mut Ctx) {
    for i in 1..0x78i32 {
        call::<()>(c, F_SndSepStop, &[(((i as u32) | 0x8000_0000) as i32).into()]);
        if (i & 0xf) == 0 {
            call::<i32>(c, F_TkSyncV, &[0i32.into()]);
            call::<()>(c, F_TkSndUpdate, &[]);
        }
    }
    call::<()>(c, F_SndMusicStop, &[(-1i32).into()]);
    call::<()>(c, F_SndMusicClear, &[(-1i32).into()]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
    for i in 0..0x100i32 {
        call::<()>(c, F_SndMusicStop, &[i.into()]);
        call::<()>(c, F_SndMusicClear, &[i.into()]);
        if (i & 7) == 0 {
            call::<i32>(c, F_TkSyncV, &[0i32.into()]);
            call::<()>(c, F_TkSndUpdate, &[]);
        }
    }
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
    call::<()>(c, F_SndMusicStop, &[(-1i32).into()]);
    call::<()>(c, F_SndMusicClear, &[(-1i32).into()]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
    call::<()>(c, F_SndSqsAllVoiceTerminate, &[]);
    call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    call::<()>(c, F_TkSndUpdate, &[]);
}

pub fn atel_get_actor_int_constant(c: &mut Ctx, a: u32, i: i32) -> i32 {
    let blob = c.word(a.wrapping_add(actor::BLOB));
    let hdr = c.word(a.wrapping_add(actor::HDR));
    let off = c.int(hdr.wrapping_add(actor_hdr::INT_CONSTANTS_OFFSET));
    c.int(blob.wrapping_add(off as u32).wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn atel_get_actor_float_constant(c: &mut Ctx, a: u32, i: i32) -> f32 {
    let blob = c.word(a.wrapping_add(actor::BLOB));
    let hdr = c.word(a.wrapping_add(actor::HDR));
    let off = c.int(hdr.wrapping_add(actor_hdr::FLOAT_CONSTANTS_OFFSET));
    c.float(blob.wrapping_add(off as u32).wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn atel_get_command_size(c: &mut Ctx, a: u8) -> i32 {
    if call::<i32>(c, F_AtelCommandHasOperand, &[a.into()]) != 0 {
        return 3;
    }
    1
}

pub fn atel_get_system_event_level(c: &mut Ctx, ty: i32, i: i32) -> u8 {
    match ty {
        1 => c.u8(g_AtelSystemEventLevelsType1.wrapping_add(i as u32)),
        2 | 3 => c.u8(g_AtelSystemEventLevelsType2.wrapping_add(i as u32)),
        5 | 6 => c.u8(g_AtelSystemEventLevelsType5.wrapping_add(i as u32)),
        _ => 0xff,
    }
}

pub fn atel_get_system_entries_by_type(_c: &mut Ctx, ty: i32) -> u32 {
    match ty {
        2 | 3 => g_AtelSystemEntriesType2,
        5 => g_AtelSystemEntriesType5,
        6 => g_AtelSystemEntriesType6,
        _ => g_AtelSystemEntriesDefault,
    }
}

pub fn atel_get_system_event_entry(c: &mut Ctx, ty: i32, event: i32, mut entries: u32) -> u16 {
    let mut entry: u16 = 0xffff;
    if entries == 0 {
        entries = atel_get_system_entries_by_type(c, ty);
    }
    if entries != 0 {
        entry = c.u16(entries.wrapping_add((event as u32).wrapping_mul(2)));
    }
    entry
}

pub fn atel_event_system_request_direct_main(c: &mut Ctx, sender: i32, receiver: i32, event: i32, mode: i32, mut entry: i32) -> i32 {
    let mut result = 0;
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let a = call::<u32>(c, F_AtelGetBasicWork, &[receiver.into()]);
    let ty = call::<i32>(c, F_AtelGetActorType, &[receiver.into()]);
    let level = atel_get_system_event_level(c, ty, event) as i32;
    if entry < 0 {
        let entries = c.word(a.wrapping_add(actor::SYSTEM_ENTRIES));
        entry = atel_get_system_event_entry(c, ty, event, entries) as i32;
    }
    if level != 0xff && entry != 0xffff && ((c.u8(a.wrapping_add(actor::SYSTEM_EVENT_MASK)) as i32).wrapping_shr(event as u32) & 1) != 0 {
        match mode {
            ATEL_REQUIRE_FREE_LEVEL => {
                result = call::<i32>(c, F_AtelRegistSignalWithoutSameLevel, &[sender.into(), receiver.into(), 0i32.into(), level.into(), entry.into()]);
            }
            ATEL_REQUIRE_FREE_ENTRY => {
                result = call::<i32>(c, F_AtelRegistSignalWithoutSameTag, &[sender.into(), receiver.into(), 0i32.into(), level.into(), entry.into()]);
            }
            ATEL_QUEUE_SIGNAL => {
                result = call::<i32>(c, F_AtelRegistSignal, &[sender.into(), receiver.into(), 0i32.into(), level.into(), entry.into()]);
            }
            _ => {}
        }
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    result
}

pub fn atel_event_system_request_free_level(c: &mut Ctx, sender: i32, receiver: i32, event: i32) -> i32 {
    atel_event_system_request_direct_main(c, sender, receiver, event, ATEL_REQUIRE_FREE_LEVEL, -1)
}

pub fn atel_event_system_request_free_entry(c: &mut Ctx, sender: i32, receiver: i32, event: i32) -> i32 {
    atel_event_system_request_direct_main(c, sender, receiver, event, ATEL_REQUIRE_FREE_ENTRY, -1)
}

pub fn atel_event_system_request_queue(c: &mut Ctx, sender: i32, receiver: i32, event: i32) -> i32 {
    atel_event_system_request_direct_main(c, sender, receiver, event, ATEL_QUEUE_SIGNAL, -1)
}

pub fn atel_event_system_request_queue_entry(c: &mut Ctx, sender: i32, receiver: i32, event: i32, entry: i32) -> i32 {
    atel_event_system_request_direct_main(c, sender, receiver, event, ATEL_QUEUE_SIGNAL, entry)
}

pub fn atel_get_id_from_char_handle(c: &mut Ctx, chr: u32) -> i32 {
    let mut i = 0i32;
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    while i < c.u16(ctrl.wrapping_add(ev::ACTOR_COUNT)) as i32 {
        let a = call::<u32>(c, F_AtelGetBasicWork, &[i.into()]);
        if c.u8(a.wrapping_add(actor::BINDING_TYPE)) == ATEL_BIND_CHARACTER && c.word(a.wrapping_add(actor::CHARACTER)) == chr {
            return c.u16(a.wrapping_add(actor::ID)) as i32;
        }
        i += 1;
    }
    -1
}

pub fn atel_event_system_request_by_char(c: &mut Ctx, chr: u32, event: i32) -> i32 {
    let mut result = 0;
    let saved = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    let receiver = atel_get_id_from_char_handle(c, chr);
    if receiver >= 0 {
        result = atel_event_system_request_free_level(c, 0xffff, receiver, event);
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[saved.into()]);
    result
}

pub fn atel_operation_empty(_c: &mut Ctx) {}

pub fn atel_operation_empty_poll(_c: &mut Ctx) -> i32 {
    0
}

pub fn atel_get_operation(c: &mut Ctx, v: u32) -> u32 {
    let table = c.word(g_AtelNativeTables.wrapping_add((v >> 12).wrapping_mul(4)));
    table.wrapping_add((v & 0xfff).wrapping_mul(operation::SIZE))
}

pub fn atel_set_native_table(c: &mut Ctx, i: i32, p: u32) {
    let value = if p != 0 { p } else { g_AtelOperationsEmpty };
    c.set_word(g_AtelNativeTables.wrapping_add((i as u32).wrapping_mul(4)), value);
}

pub fn atel_call_native_with_result(c: &mut Ctx, opcode: u32, a: u32, operand: u32, ctx: u32) {
    let op = atel_get_operation(c, opcode);
    let float_result = c.word(op.wrapping_add(operation::FLOAT_RESULT));
    if float_result != 0 {
        let f = call::<f32>(c, float_result, &[a.into(), operand.into(), ctx.into()]);
        call::<()>(c, F_AtelPushStackFloat, &[a.into(), ctx.into(), f.into()]);
        return;
    }
    let op = atel_get_operation(c, opcode);
    let int_result = c.word(op.wrapping_add(operation::INT_RESULT));
    let result = if int_result != 0 {
        call::<i32>(c, int_result, &[a.into(), operand.into(), ctx.into()])
    } else {
        0
    };
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), result.into()]);
}

pub fn atel_poll_native(c: &mut Ctx, id: u32, a: u32, state: u32) -> i32 {
    let o = atel_get_operation(c, id);
    let poll = c.word(o.wrapping_add(operation::POLL));
    if poll != 0 {
        return call::<i32>(c, poll, &[a.into(), state.into()]);
    }
    ATEL_POLL_DONE | ATEL_POLL_CONTINUE
}

pub fn atel_call_native(c: &mut Ctx, opcode: u32, act: u32, state: u32, ctx: u32) {
    if (opcode >> 12) == 6 {
        let flags = c.int(act.wrapping_add(actor::FLAGS34));
        if (flags & 0x100000) == 0 {
            c.set_int(act.wrapping_add(actor::FLAGS34), flags | 0x200000);
        }
    }
    let op = atel_get_operation(c, opcode);
    let invoke = c.word(op.wrapping_add(operation::INVOKE));
    if invoke != 0 {
        call::<()>(c, invoke, &[act.into(), state.into(), ctx.into()]);
    }
}

pub fn atel_common_set_up(c: &mut Ctx, ctrl_id: i32, actor_work: u32, bin: u32, messages: u32, arg4: i32, dbg: u32) {
    let actor_num = call::<i32>(c, F_AtelGetActorNumber, &[bin.into()]);
    let ns_num = call::<i32>(c, F_AtelGetNamespaceNumber, &[bin.into()]);
    if dbg != 0 {
        let mut i = 0i32;
        while i < c.int(dbg.wrapping_add(dbg::COUNT)) {
            let e = dbg.wrapping_add(dbg::ENTRIES).wrapping_add((i as u32).wrapping_mul(dbg::ENTRY_SIZE));
            let source = c.word(e.wrapping_add(dbg_entry::SOURCE));
            let buffer = c.word(e.wrapping_add(dbg_entry::BUFFER));
            let size = c.int(e.wrapping_add(dbg_entry::SIZE));
            let capacity: i32 = if ctrl_id == 0 { 0x100000 } else { 0x20000 };
            call::<()>(c, FUNC_20594F8, &[source.into(), size.into(), arg4.into(), buffer.into(), capacity.into()]);
            i += 1;
        }
    }
    let ctrl = call::<u32>(c, F_AtelRequireCtrlWork, &[ctrl_id.into(), bin.into(), actor_work.into(), (-1i32).into()]);
    c.set_word(ctrl.wrapping_add(ev::MESSAGES), messages);
    call::<()>(c, F_AtelSetUpCtrlWork, &[ctrl_id.into()]);
    call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl_id.into()]);
    with_stack(c, init_info::SIZE, |c, info| {
        c.set_int(info.wrapping_add(init_info::INITIALIZE), 1);
        c.set_int(info.wrapping_add(init_info::CONTROLLER), ctrl_id);
        c.set_int(info.wrapping_add(init_info::BIN), 0);
        c.set_word(info.wrapping_add(init_info::BLOB), bin);
        c.set_int(info.wrapping_add(init_info::W1C), arg4);
        let mut i = 0i32;
        while i < actor_num {
            let idx_work = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), i.into()]);
            c.set_int(info.wrapping_add(init_info::ID), i);
            c.set_int(info.wrapping_add(init_info::INDEX), i);
            c.set_word(info.wrapping_add(init_info::HDR), idx_work);
            call::<()>(c, F_AtelInitBasicWork, &[info.into(), 1i32.into()]);
            call::<()>(c, F_AtelInitSourceCodeDebugWork, &[i.into(), dbg.into()]);
            i += 1;
        }
        c.set_int(info.wrapping_add(init_info::INITIALIZE), 0);
        while i < ns_num {
            let idx_work = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), i.into()]);
            c.set_int(info.wrapping_add(init_info::ID), i);
            c.set_int(info.wrapping_add(init_info::INDEX), i);
            c.set_word(info.wrapping_add(init_info::HDR), idx_work);
            call::<()>(c, F_AtelInitBasicWork, &[info.into(), 1i32.into()]);
            call::<()>(c, F_AtelInitSourceCodeDebugWork, &[i.into(), dbg.into()]);
            i += 1;
        }
    });
    call::<()>(c, F_AtelInitActor, &[]);
}

pub fn atel_char_set_up(c: &mut Ctx, p: u32) {
    let res = call::<u32>(c, F_AtelGetCtrlWork, &[0i32.into()]);
    let mut n = c.u16(res.wrapping_add(ev::ACTOR_COUNT)) as i32;
    n -= c.u16(res.wrapping_add(ev::LINE_COUNT)) as i32
        + c.u16(res.wrapping_add(ev::EVENT_LINE_COUNT)) as i32
        + c.u16(res.wrapping_add(ev::BACKGROUND_COUNT)) as i32;
    n += call::<i32>(c, F_AtelGetBinHdrExpandAddChr, &[p.into()]);
    n += 8;
    if n < 0x24 {
        n = 0x24;
    }
    call::<()>(c, F_AtelPs2DebugString, &[g_AtelStrSetupChar2.into()]);
    call::<()>(c, F_Sg_EventjumpInit, &[n.into()]);
}

pub fn atel_actor_set_up2(c: &mut Ctx, actor_work: u32, b: u32, messages: u32, secondary: u32, e: i32, dbg: u32, g: i32) {
    let bin = b;
    let alternate = if secondary != 0 { secondary } else { messages };
    let actor_num = call::<i32>(c, F_AtelGetActorNumber, &[bin.into()]);
    let ns_num = call::<i32>(c, F_AtelGetNamespaceNumber, &[bin.into()]);
    if dbg != 0 {
        let mut i = 0i32;
        while i < c.int(dbg.wrapping_add(dbg::COUNT)) {
            let e_entry = dbg.wrapping_add(dbg::ENTRIES).wrapping_add((i as u32).wrapping_mul(dbg::ENTRY_SIZE));
            let source = c.word(e_entry.wrapping_add(dbg_entry::SOURCE));
            let buffer = c.word(e_entry.wrapping_add(dbg_entry::BUFFER));
            let size = c.int(e_entry.wrapping_add(dbg_entry::SIZE));
            let capacity: i32 = 0x100000;
            call::<()>(c, FUNC_20594F8, &[source.into(), size.into(), e.into(), buffer.into(), capacity.into()]);
            i += 1;
        }
    }
    let ctrl = call::<u32>(c, F_AtelRequireCtrlWork, &[0i32.into(), bin.into(), actor_work.into(), g.into()]);
    c.set_word(ctrl.wrapping_add(ev::ON_EVENT), F_AtelExecCtrlEvent);
    c.set_word(ctrl.wrapping_add(ev::MESSAGES), messages);
    c.set_word(ctrl.wrapping_add(ev::ALTERNATE_MESSAGES), alternate);
    c.set_word(ctrl.wrapping_add(ev::ON_INIT), 0);
    call::<()>(c, F_AtelSetUpCtrlWork, &[0i32.into()]);
    call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    with_stack(c, init_info::SIZE, |c, info| {
        c.set_int(info.wrapping_add(init_info::INITIALIZE), 1);
        c.set_int(info.wrapping_add(init_info::CONTROLLER), 0);
        c.set_int(info.wrapping_add(init_info::BIN), 0);
        c.set_word(info.wrapping_add(init_info::BLOB), bin);
        c.set_int(info.wrapping_add(init_info::W1C), e);
        let mut i = 0i32;
        while i < actor_num {
            let idx_work = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), i.into()]);
            c.set_int(info.wrapping_add(init_info::ID), i);
            c.set_int(info.wrapping_add(init_info::INDEX), i);
            c.set_word(info.wrapping_add(init_info::HDR), idx_work);
            call::<()>(c, F_AtelInitBasicWork, &[info.into(), 1i32.into()]);
            call::<()>(c, F_AtelInitSourceCodeDebugWork, &[i.into(), dbg.into()]);
            i += 1;
        }
        c.set_int(info.wrapping_add(init_info::INITIALIZE), 0);
        while i < ns_num {
            let idx_work = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), i.into()]);
            c.set_int(info.wrapping_add(init_info::ID), i);
            c.set_int(info.wrapping_add(init_info::INDEX), i);
            c.set_word(info.wrapping_add(init_info::HDR), idx_work);
            call::<()>(c, F_AtelInitBasicWork, &[info.into(), 1i32.into()]);
            call::<()>(c, F_AtelInitSourceCodeDebugWork, &[i.into(), dbg.into()]);
            i += 1;
        }
    });
    call::<()>(c, F_AtelPs2DebugString, &[g_AtelStrSetupChar.into()]);
    atel_char_set_up(c, bin);
    call::<()>(c, F_AtelPs2DebugString, &[g_AtelStrSetupCharDone.into()]);
    call::<i32>(c, F_AtelRequestMapCamera, &[bin.into()]);
    call::<()>(c, F_AtelSetSaveDicIndex, &[0i32.into()]);
    call::<()>(c, F_AtelSetBattleSceneGroup, &[0i32.into()]);
    call::<()>(c, F_AtelInitActor, &[]);
}

pub fn atel_actor_set_up(c: &mut Ctx, actor_work: u32, b: u32, messages: u32, d: i32, e: u32, f: i32) {
    atel_actor_set_up2(c, actor_work, b, messages, messages, d, e, f);
}

pub fn atel_char_dispose(c: &mut Ctx) {
    call::<()>(c, F_Sg_EventjumpDispose, &[]);
}

pub fn atel_ctrl_remove(c: &mut Ctx, a: i32) {
    call::<()>(c, F_AtelClearCtrlWorkActive, &[a.into()]);
}

pub fn atel_get_actor_local_var_adrs(c: &mut Ctx, a: u32, off: u32) -> u32 {
    c.word(a.wrapping_add(actor::LOCAL_VARS)).wrapping_add(off)
}

pub fn atel_battle_set_up(c: &mut Ctx, bins: u32, script_flags: u32, count: i32, vars: u32, local_work: u32, actor_work: u32, ctrl_id: i32, on_event: u32) {
    with_stack(c, init_info::SIZE, |c, info| {
        let ctrl = call::<u32>(c, F_AtelRequireCtrlWork, &[ctrl_id.into(), 0u32.into(), actor_work.into(), (-1i32).into()]);
        c.set_word(ctrl.wrapping_add(ev::MESSAGES), 0);
        c.set_word(ctrl.wrapping_add(ev::RESOLVE_LOCAL), F_AtelGetActorLocalVarAdrs);
        let mut total_actors = 0i32;
        let mut total_lines = 0i32;
        let mut total_elines = 0i32;
        let mut total_bgs = 0i32;
        let mut total_ns = 0i32;
        for i in 0..count {
            let bin = c.word(bins.wrapping_add((i as u32).wrapping_mul(4)));
            total_actors += call::<i32>(c, F_AtelGetActorNumber, &[bin.into()]);
            total_lines += call::<i32>(c, F_AtelGetLineNumber, &[bin.into()]);
            total_elines += call::<i32>(c, F_AtelGetELineNumber, &[bin.into()]);
            total_bgs += call::<i32>(c, F_AtelGetBgNumber, &[bin.into()]);
            total_ns += call::<i32>(c, F_AtelGetNamespaceNumber, &[bin.into()]);
        }
        c.set_word(ctrl.wrapping_add(ev::EXTERNAL_VARS), vars);
        c.set_u16(ctrl.wrapping_add(ev::ACTOR_COUNT), total_actors as u16);
        c.set_u16(ctrl.wrapping_add(ev::LINE_COUNT), total_lines as u16);
        c.set_u16(ctrl.wrapping_add(ev::BACKGROUND_COUNT), total_bgs as u16);
        c.set_u16(ctrl.wrapping_add(ev::EVENT_LINE_COUNT), total_elines as u16);
        c.set_u16(ctrl.wrapping_add(ev::NAMESPACE_COUNT), total_ns as u16);
        c.set_word(ctrl.wrapping_add(ev::ON_EVENT), on_event);
        c.set_word(ctrl.wrapping_add(ev::SCRIPTS), bins);
        c.set_word(ctrl.wrapping_add(ev::SCRIPT_FLAGS), script_flags);
        call::<()>(c, F_AtelSetUpCtrlWork, &[ctrl_id.into()]);
        call::<u32>(c, F_AtelChangeCurrentCtrl, &[ctrl_id.into()]);

        let mut actor_id = 0i32;
        let mut local_vars = local_work;
        c.set_int(info.wrapping_add(init_info::INITIALIZE), 1);
        c.set_int(info.wrapping_add(init_info::CONTROLLER), ctrl_id);
        for i in 0..count {
            let bin = c.word(bins.wrapping_add((i as u32).wrapping_mul(4)));
            let sub = if script_flags != 0 { c.int(script_flags.wrapping_add((i as u32).wrapping_mul(4))) } else { 0 };
            total_actors = call::<i32>(c, F_AtelGetActorNumber, &[bin.into()]);
            total_ns = call::<i32>(c, F_AtelGetNamespaceNumber, &[bin.into()]);
            c.set_int(info.wrapping_add(init_info::W1C), sub);
            c.set_int(info.wrapping_add(init_info::BIN), i);
            c.set_word(info.wrapping_add(init_info::BLOB), bin);
            for j in 0..total_actors {
                let idx_work = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), j.into()]);
                c.set_int(info.wrapping_add(init_info::ID), actor_id);
                c.set_int(info.wrapping_add(init_info::INDEX), j);
                c.set_word(info.wrapping_add(init_info::HDR), idx_work);
                call::<()>(c, F_AtelInitBasicWork, &[info.into(), 0i32.into()]);
                call::<()>(c, F_AtelSetMyWorkAdrs, &[actor_id.into(), local_vars.into()]);
                local_vars = local_vars.wrapping_add(call::<i32>(c, F_AtelGetMyWorkSize, &[actor_id.into()]) as u32);
                actor_id += 1;
            }
        }

        c.set_int(info.wrapping_add(init_info::INITIALIZE), 0);
        for i in 0..count {
            let bin = c.word(bins.wrapping_add((i as u32).wrapping_mul(4)));
            let sub = if script_flags != 0 { c.int(script_flags.wrapping_add((i as u32).wrapping_mul(4))) } else { 0 };
            total_actors = call::<i32>(c, F_AtelGetActorNumber, &[bin.into()]);
            total_ns = call::<i32>(c, F_AtelGetNamespaceNumber, &[bin.into()]);
            c.set_int(info.wrapping_add(init_info::W1C), sub);
            c.set_int(info.wrapping_add(init_info::BIN), i);
            c.set_word(info.wrapping_add(init_info::BLOB), bin);
            for j in total_actors..total_ns {
                let idx_work = call::<u32>(c, F_AtelGetIndexWork, &[bin.into(), j.into()]);
                c.set_int(info.wrapping_add(init_info::ID), actor_id);
                c.set_int(info.wrapping_add(init_info::INDEX), j);
                c.set_word(info.wrapping_add(init_info::HDR), idx_work);
                call::<()>(c, F_AtelInitBasicWork, &[info.into(), 0i32.into()]);
                actor_id += 1;
            }
        }

        call::<i32>(c, F_MsAtelChrInit, &[ctrl_id.into()]);
        call::<()>(c, F_AtelInitActor, &[]);
        call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    });
}

pub fn atel_actor_remove(c: &mut Ctx) {
    let mut i = 0i32;
    let old = call::<u32>(c, F_AtelChangeCurrentCtrl, &[0i32.into()]);
    call::<()>(c, F_AtelSetUpCtrlWork, &[0i32.into()]);
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let n = c.u16(ctrl.wrapping_add(ev::ACTOR_COUNT)) as i32;
    while i < n {
        let a = call::<u32>(c, F_AtelGetBasicWork, &[i.into()]);
        if c.u8(a.wrapping_add(actor::BINDING_TYPE)) == ATEL_BIND_CHARACTER {
            for k in 0..2u32 {
                let p = a.wrapping_add(actor::ATTACHED_CHARACTERS).wrapping_add(k * 4);
                let ch = c.word(p);
                if ch != 0 {
                    call::<()>(c, F_TkCh_Dispose, &[ch.into()]);
                    c.set_word(p, 0);
                }
            }
            let ch = c.word(a.wrapping_add(actor::CHARACTER));
            if ch != 0 {
                call::<()>(c, F_TkCh_Dispose, &[ch.into()]);
                c.set_word(a.wrapping_add(actor::CHARACTER), 0);
                let flags = c.int(a.wrapping_add(actor::FLAGS38));
                c.set_int(a.wrapping_add(actor::FLAGS38), flags & !0x10);
            }
        }
        i += 1;
    }
    call::<u32>(c, F_AtelSetCurrentCtrl, &[old.into()]);
}

game! {
    F_TkRefreshHDD => tk_refresh_hdd();
    F_AtelSetDolby => atel_set_dolby(i32);
    F_AtelStopSoundAll => atel_stop_sound_all();
    F_AtelGetActorIntConstant => atel_get_actor_int_constant(u32, i32) -> i32;
    F_AtelGetActorFloatConstant => atel_get_actor_float_constant(u32, i32) -> f32;
    F_AtelGetCommandSize => atel_get_command_size(u8) -> i32;
    F_AtelGetSystemEventLevel => atel_get_system_event_level(i32, i32) -> u8;
    F_AtelGetSystemEntriesByType => atel_get_system_entries_by_type(i32) -> u32;
    F_AtelGetSystemEventEntry => atel_get_system_event_entry(i32, i32, u32) -> u16;
    F_AtelEventSystemRequestDirectMain => atel_event_system_request_direct_main(i32, i32, i32, i32, i32) -> i32;
    F_AtelEventSystemRequestFreeLevel => atel_event_system_request_free_level(i32, i32, i32) -> i32;
    F_AtelEventSystemRequestFreeEntry => atel_event_system_request_free_entry(i32, i32, i32) -> i32;
    F_AtelEventSystemRequestQueue => atel_event_system_request_queue(i32, i32, i32) -> i32;
    F_AtelEventSystemRequestQueueEntry => atel_event_system_request_queue_entry(i32, i32, i32, i32) -> i32;
    F_AtelGetIDFromCharHandle => atel_get_id_from_char_handle(u32) -> i32;
    F_AtelEventSystemRequestByChar => atel_event_system_request_by_char(u32, i32) -> i32;
    F_AtelOperationEmpty => atel_operation_empty();
    F_AtelOperationEmpty_Poll => atel_operation_empty_poll() -> i32;
    F_AtelGetOperation => atel_get_operation(u32) -> u32;
    F_AtelSetNativeTable => atel_set_native_table(i32, u32);
    F_AtelCallNativeWithResult => atel_call_native_with_result(u32, u32, u32, u32);
    F_AtelPollNative => atel_poll_native(u32, u32, u32) -> i32;
    F_AtelCallNative => atel_call_native(u32, u32, u32, u32);
    F_AtelCommonSetUp => atel_common_set_up(i32, u32, u32, u32, i32, u32);
    F_AtelCharSetUp => atel_char_set_up(u32);
    F_AtelActorSetUp2 => atel_actor_set_up2(u32, u32, u32, u32, i32, u32, i32);
    F_AtelActorSetUp => atel_actor_set_up(u32, u32, u32, i32, u32, i32);
    F_AtelCharDispose => atel_char_dispose();
    F_AtelCtrlRemove => atel_ctrl_remove(i32);
    F_AtelGetActorLocalVarAdrs => atel_get_actor_local_var_adrs(u32, u32) -> u32;
    F_AtelBattleSetUp => atel_battle_set_up(u32, u32, i32, u32, u32, u32, i32, u32);
    F_AtelActorRemove => atel_actor_remove();
}
