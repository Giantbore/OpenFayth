//! Character data: reads the character tables, data, groups and event groups from the disc into memory, and checks their cache state.
use crate::prelude::*;

/// Fields of the SysVt structure at g_CdSys.
mod sys {
    pub const READ_FILE: u32 = 0x0;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

/// Fields of CdReadArgs (0x20 bytes): the four caller words.
mod read_args {
    pub const KEY: u32 = 0xc;
    pub const VALUE: u32 = 0x10;
    pub const KIND: u32 = 0x14;
}

/// Fields of CdReadRequest used by the callbacks.
mod request {
    pub const EVENT_ID: u32 = 0xc;
    pub const EVENT_ADDRESS: u32 = 0x10;
    pub const CACHE_KEY: u32 = 0xc;
    pub const CACHE_KIND: u32 = 0x14;
}

pub fn ch_rom_data_read_init(c: &mut Ctx) {
    let f10 = c.word(g_CdSys + sys::F10);
    call::<i16>(c, f10, &[0x14u32.into()]);
    let mut i: i32 = 0;
    let mut p = g_ChTableByKind;
    loop {
        let f14 = c.word(g_CdSys + sys::F14);
        let size = call::<i32>(c, f14, &[i.into()]);
        let buf = call::<u32>(c, F_user_malloc, &[size.into(), 6i32.into(), g_ChrRomReadSrcFileName.into(), 0x19i32.into()]);
        c.set_word(p, buf);
        call::<()>(c, F_Sg_MemSetStr, &[buf.into(), g_ChrRomTableMemLabel.into(), i.into()]);
        let read_file = c.word(g_CdSys + sys::READ_FILE);
        let loaded = c.word(p);
        call::<i32>(c, read_file, &[i.into(), loaded.into(), 0u32.into(), 0u32.into()]);
        i += 1;
        p = p.wrapping_add(4);
        if i >= 7 {
            break;
        }
    }
    let f8 = c.word(g_CdSys + sys::F8);
    call::<i32>(c, f8, &[0i32.into()]);
}

pub fn ch_rom_get_num(c: &mut Ctx, id: i32) -> i32 {
    let num = id & 0xFFF;
    let kind = (id >> 12) & 0xF;
    let mut idx: i32 = 0;
    let mut found = false;
    if kind >= 8 {
        return -1;
    }
    let tbl = c.word(g_ChTableByKind + (kind as u32) * 4);
    let mut i: i32 = 0;
    if c.i16(tbl) as i32 > 0 {
        loop {
            let entry = c.i16(tbl + ((i + 1) as u32) * 2) as i32;
            if entry == num {
                found = true;
                break;
            }
            i += 1;
            let per_file = c.i8(g_ChrRomFileCountByMask + 0xF) as i32;
            idx = idx.wrapping_add(per_file);
            let count = c.i16(tbl) as i32;
            if i >= count {
                break;
            }
        }
    }
    if !found {
        return -1;
    }
    let module = c.i16(g_ChrRomModuleByKind + (kind as u32) * 2) as i32;
    let set_module = c.word(g_CdSetModuleFunc);
    call::<i32>(c, set_module, &[module.into()]);
    idx
}

pub fn ch_rom_read_chr_cb(c: &mut Ctx, req: u32) {
    let kind = c.int(req + request::CACHE_KIND);
    let key = c.int(req + request::CACHE_KEY);
    call::<()>(c, F_Cache_Entry_NotYet, &[kind.into(), key.into(), 0i32.into()]);
}

pub fn ch_read_sync(c: &mut Ctx, unused: i32) -> i32 {
    let f = c.word(g_CdReadSyncFunc);
    call::<i32>(c, f, &[])
}

pub fn ch_data_read(c: &mut Ctx, id: i32) -> i32 {
    let checked = call::<i32>(c, F_Cache_CheckYet, &[1i32.into(), id.into()]);
    if (checked as u32) < 2 {
        return 0;
    }
    let idx = ch_rom_get_num(c, id);
    if idx < 0 {
        return -1;
    }
    let f14 = c.word(g_CdSys + sys::F14);
    let size = call::<i32>(c, f14, &[idx.into()]);
    if size == 0 {
        return -1;
    }
    let mem_size = (size.wrapping_add(0x8F) & !0x7F).wrapping_sub(0x10);
    let mem = call::<u32>(c, F_user_mallocTail, &[mem_size.into(), 6i32.into(), g_ChrRomReadSrcFileName.into(), 0x60i32.into()]);
    with_stack(c, 0x60, |c, p| {
        let buf = p;
        let req = p + 0x40;
        let sec = call::<u32>(c, F_ch_create_section, &[id.into()]);
        let name = call::<u32>(c, F_ch_create_name, &[id.into()]);
        call::<i32>(c, F_sprintf, &[buf.into(), g_ChrDataMemLabelFmt.into(), sec.into(), name.into()]);
        call::<()>(c, F_Sg_MemSetStr, &[mem.into(), buf.into(), (-1i32).into()]);
        c.set_int(req + read_args::KIND, 1);
        c.set_int(req + read_args::KEY, id);
        c.set_word(req + read_args::VALUE, mem);
        let read_file = c.word(g_CdSys + sys::READ_FILE);
        call::<i32>(c, read_file, &[idx.into(), mem.into(), F_Ch_RomReadChrCB.into(), req.into()]);
        call::<()>(c, F_Cache_Entry, &[1i32.into(), id.into(), mem.into()]);
        call::<()>(c, F_Cache_Entry_NotYet, &[1i32.into(), id.into(), 1i32.into()]);
    });
    0
}

pub fn ch_data_read_sync(c: &mut Ctx, h: i32) -> i32 {
    let value0 = call::<i32>(c, F_Cache_CheckYet, &[1i32.into(), h.into()]);
    if value0 == 2 {
        let name = call::<u32>(c, F_ch_create_name, &[h.into()]);
        call::<()>(c, F_yiAssert, &[0i32.into(), g_ChrDataReadSyncAssertName.into(), g_ChrDataReadSyncErrFmt.into(), name.into()]);
    }
    value0
}

pub fn ch_mgrp_read(c: &mut Ctx, id: i32, grp: i32) -> i32 {
    let key = grp.wrapping_shl(16) | id;
    let checked = call::<i32>(c, F_Cache_CheckYet, &[2i32.into(), key.into()]);
    if (checked as u32) < 2 {
        return 0;
    }
    let rom_idx = ch_rom_get_num(c, id);
    if rom_idx < 0 {
        return -1;
    }
    let idx = rom_idx.wrapping_add(grp).wrapping_add(1);
    let f14 = c.word(g_CdSys + sys::F14);
    let size = call::<i32>(c, f14, &[idx.into()]);
    if size == 0 {
        return -1;
    }
    if size == 0x10 {
        return -1;
    }
    let mem_size = (size.wrapping_add(0x8F) & !0x7F).wrapping_sub(0x10);
    let mem = call::<u32>(c, F_user_mallocTail, &[mem_size.into(), 6i32.into(), g_ChrRomReadSrcFileName.into(), 0x8Bi32.into()]);
    with_stack(c, 0x60, |c, p| {
        let buf = p;
        let req = p + 0x40;
        let name = call::<u32>(c, F_ch_create_chrname, &[id.into()]);
        call::<i32>(c, F_sprintf, &[buf.into(), g_ChrMgrpMemLabelFmt.into(), name.into(), grp.into()]);
        call::<()>(c, F_Sg_MemSetStr, &[mem.into(), buf.into(), (-1i32).into()]);
        call::<()>(c, F_Sg_MemSetType, &[mem.into(), 3i32.into()]);
        c.set_int(req + read_args::KIND, 2);
        c.set_int(req + read_args::KEY, key);
        c.set_word(req + read_args::VALUE, mem);
        let read_file = c.word(g_CdSys + sys::READ_FILE);
        call::<i32>(c, read_file, &[idx.into(), mem.into(), F_Ch_RomReadChrCB.into(), req.into()]);
        call::<()>(c, F_Cache_Entry, &[2i32.into(), key.into(), mem.into()]);
        call::<()>(c, F_Cache_Entry_NotYet, &[2i32.into(), key.into(), 1i32.into()]);
    });
    0
}

pub fn ch_rom_read_event_mgrpcb(c: &mut Ctx, req: u32) {
    let address = c.word(req + request::EVENT_ADDRESS);
    let id = c.int(req + request::EVENT_ID);
    call::<()>(c, F_ChN_AddEventMgrp, &[address.into(), id.into()]);
}

pub fn ch_rom_read_event_mgrpsync(c: &mut Ctx, a: i32) -> i32 {
    let f = c.word(g_CdChannelStateFunc);
    call::<i32>(c, f, &[0xCi32.into(), a.into()])
}

pub fn ch_rom_read_event_mgrp(c: &mut Ctx, file: i32, x: i32) -> u32 {
    let f10 = c.word(g_CdSys + sys::F10);
    call::<i16>(c, f10, &[0xCi32.into()]);
    let f14 = c.word(g_CdSys + sys::F14);
    let size = call::<i32>(c, f14, &[file.into()]);
    if size == 0 {
        return 0;
    }
    if size == 0x10 {
        return 0;
    }
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    let mem = call::<u32>(c, F_user_malloc, &[size.into(), 6i32.into(), g_ChrRomReadSrcFileName.into(), 0xB0i32.into()]);
    with_stack(c, 0x60, |c, p| {
        let buf = p;
        let req = p + 0x40;
        call::<i32>(c, F_sprintf, &[buf.into(), g_ChrEventMgrpMemLabelFmt.into(), x.into()]);
        call::<()>(c, F_Sg_MemSetStr, &[mem.into(), buf.into(), (-1i32).into()]);
        call::<()>(c, F_Sg_MemSetType, &[mem.into(), 3i32.into()]);
        c.set_int(req + read_args::KEY, x);
        c.set_word(req + read_args::VALUE, mem);
        let read_file = c.word(g_CdSys + sys::READ_FILE);
        call::<i32>(c, read_file, &[file.into(), mem.into(), F_Ch_RomReadEventMGRPcb.into(), req.into()]);
    });
    mem
}

game! {
    F_Ch_RomDataReadInit => ch_rom_data_read_init();
    F_Ch_RomGetNum => ch_rom_get_num(i32) -> i32;
    F_Ch_RomReadChrCB => ch_rom_read_chr_cb(u32);
    F_Ch_ReadSync => ch_read_sync(i32) -> i32;
    F_Ch_DataRead => ch_data_read(i32) -> i32;
    F_Ch_DataReadSync => ch_data_read_sync(i32) -> i32;
    F_Ch_MgrpRead => ch_mgrp_read(i32, i32) -> i32;
    F_Ch_RomReadEventMGRPcb => ch_rom_read_event_mgrpcb(u32);
    F_Ch_RomReadEventMGRPsync => ch_rom_read_event_mgrpsync(i32) -> i32;
    F_Ch_RomReadEventMGRP => ch_rom_read_event_mgrp(i32, i32) -> u32;
}
