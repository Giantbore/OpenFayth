//! PC file access for the CD layer: file name lookup with the user name and the name substitutions, host file loading, and the read channels.
use crate::prelude::*;

/// SysVt (g_CdSys) fields.
mod sysvt {
    pub const FAT: u32 = 0x28;
    pub const GROUP_OFFSETS: u32 = 0x2c;
    pub const FILE_NAMES: u32 = 0x30;
    pub const GROUP_BASE: u32 = 0x20;
    pub const F04: u32 = 0x04;
    pub const F14: u32 = 0x14;
    pub const LOAD_FILE_PC: u32 = 0x54;
    pub const FILE_NAME_PC: u32 = 0x58;
    pub const FD5C: u32 = 0x5c;
    pub const SET_FILE_TABLE_PC: u32 = 0x60;
    pub const F68: u32 = 0x68;
    pub const READING: u32 = 0x70;
    pub const REQUEST_INDEX: u32 = 0x74;
    pub const READ_SECTORS: u32 = 0x78;
    pub const F88: u32 = 0x88;
    pub const F8C: u32 = 0x8c;
}

/// CdReadRequest fields (size 0x38).
mod cdreq {
    pub const SIZE: u32 = 0x00;
    pub const DST: u32 = 0x04;
    pub const FILE_ID: u32 = 0x08;
    pub const LSN: u32 = 0x1c;
    pub const CALLBACK: u32 = 0x20;
    pub const FILE_TYPE: u32 = 0x28;
    pub const STORED_SIZE: u32 = 0x2c;
    pub const ACTIVE: u32 = 0x31;
    pub const CANCEL: u32 = 0x32;
    pub const COMPRESSED: u32 = 0x33;
    pub const SIZE_OF: u32 = 0x38;
}

/// PcFileEntry fields.
mod pcentry {
    pub const OFFSET: u32 = 0x0c;
    pub const SIZE: u32 = 0x10;
    pub const NAME: u32 = 0x24;
}

/// CdDecodeWork fields.
mod decode {
    pub const REQUEST: u32 = 0x00;
}

/// Length of "host:/ffx/proj/battle/" and "host:/ffx/proj/prog/cdidx/".
const BATTLE_LANG_OFFSET: u32 = 22;
const CDIDX_LANG_OFFSET: u32 = 26;

pub fn read_chgname_init(c: &mut Ctx) {
    if c.i8(g_ReadChgNameInited) == 0 {
        c.set_u8(g_ReadChgNameInited, 1);
        for i in 0..16u32 {
            c.set_word(g_ReadChgNamePatterns + i * 4, 0);
            c.set_word(g_ReadChgNameReplacements + i * 4, 0);
        }
    }
}

pub fn set_read_chgname(c: &mut Ctx, arg0: u32, arg1: u32) -> i32 {
    let mut i: i32 = 0;
    while i < 16 {
        if c.word(g_ReadChgNamePatterns + i as u32 * 4) == 0 {
            break;
        }
        i += 1;
    }
    if i == 16 {
        call::<()>(c, F_movie_err, &[g_ReadChgNameAssertTblNotFull.into(), g_ReadDebugSrcFileName.into(), 0x50i32.into()]);
    }
    c.set_word(g_ReadChgNamePatterns + i as u32 * 4, arg0);
    c.set_word(g_ReadChgNameReplacements + i as u32 * 4, arg1);
    i
}

pub fn clear_read_chgname(c: &mut Ctx, i: i32) {
    c.set_word(g_ReadChgNamePatterns.wrapping_add((i as u32).wrapping_mul(4)), 0);
    c.set_word(g_ReadChgNameReplacements.wrapping_add((i as u32).wrapping_mul(4)), 0);
}

pub fn pc_get_file_name_table(c: &mut Ctx) -> u32 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    c.word(cd + sysvt::FILE_NAMES)
}

pub fn pc_file_name(c: &mut Ctx, idx: i32) -> u32 {
    let tbl = pc_get_file_name_table(c);
    let mut src: u32 = 0;
    if tbl != 0 && idx < c.int(tbl) {
        let ofs = c.int(tbl.wrapping_add((idx.wrapping_add(1) as u32).wrapping_mul(4)));
        let next_ofs = c.int(tbl.wrapping_add((idx.wrapping_add(2) as u32).wrapping_mul(4)));
        if next_ofs.wrapping_sub(ofs) > 0 {
            src = tbl.wrapping_add(ofs as u32);
        }
    }
    if src != 0 {
        let s = src;
        let at = |k: i32| s.wrapping_add(k as u32);
        let user = call::<u32>(c, F_Sg_GetUserName2, &[]);
        let mut dst_i: i32 = 0;
        let mut src_i: i32 = 0;
        loop {
            let ch = c.u8(at(src_i));
            c.set_u8(g_PcFileNameBuf.wrapping_add(dst_i as u32), ch);
            if ch == 0 {
                break;
            }
            if c.u8(at(src_i)) == b'$'
                && c.u8(at(src_i + 1)) == b'U'
                && c.u8(at(src_i + 2)) == b'S'
                && c.u8(at(src_i + 3)) == b'E'
                && c.u8(at(src_i + 4)) == b'R'
                && c.u8(at(src_i + 5)) == b'$'
            {
                if user != 0 {
                    let mut k: i32 = 0;
                    loop {
                        let uch = c.u8(user.wrapping_add(k as u32));
                        c.set_u8(g_PcFileNameBuf.wrapping_add(dst_i as u32), uch);
                        dst_i += 1;
                        if uch == 0 {
                            break;
                        }
                        k += 1;
                    }
                    src_i += 5;
                    dst_i -= 2;
                }
            } else {
                for j in 0..16u32 {
                    let pat = c.word(g_ReadChgNamePatterns + j * 4);
                    if pat != 0 {
                        let mut k: i32 = 0;
                        while c.u8(at(src_i + k)) != 0
                            && c.u8(pat.wrapping_add(k as u32)) != 0
                            && c.u8(at(src_i + k)) == c.u8(pat.wrapping_add(k as u32))
                        {
                            k += 1;
                        }
                        if c.u8(pat.wrapping_add(k as u32)) == 0 {
                            let rep = c.word(g_ReadChgNameReplacements + j * 4);
                            let mut m: i32 = 0;
                            loop {
                                let rch = c.u8(rep.wrapping_add(m as u32));
                                c.set_u8(g_PcFileNameBuf.wrapping_add(dst_i as u32), rch);
                                dst_i += 1;
                                if rch == 0 {
                                    break;
                                }
                                m += 1;
                            }
                            src_i += k - 1;
                            dst_i -= 2;
                        }
                    }
                }
            }
            src_i += 1;
            dst_i += 1;
        }
        src = g_PcFileNameBuf;
    }
    src
}

pub fn cd_file_name_pc(c: &mut Ctx, a: i32) -> u32 {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let base = c.int(vt + sysvt::GROUP_BASE);
    pc_file_name(c, base.wrapping_add(a))
}

pub fn pc_module_file_name(c: &mut Ctx, i: i32, a: i32) -> u32 {
    let tbl = c.word(g_CdModuleFileTable);
    let ofs = c.i16(tbl.wrapping_add((i as u32).wrapping_mul(2))) as i32;
    pc_file_name(c, ofs.wrapping_add(a))
}

pub fn cd_file_size_pc(c: &mut Ctx, id: i32) -> i32 {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let module_id = c.int(g_CdModuleId);
    let mut size = call::<i32>(c, F_Cd_GetHddInstallSize, &[module_id.into(), id.into()]);
    if size != 0 {
        return size;
    }
    if c.i8(g_HddMode) != 0 {
        size = call::<i32>(c, F_CDfileSize_CD, &[id.into()]);
    } else {
        let idx = c.int(cd + sysvt::GROUP_BASE).wrapping_add(id);
        if pc_get_file_name_table(c) != 0 {
            let name = pc_file_name(c, idx);
            if name != 0 {
                let fd = call::<i32>(c, F_sceOpen, &[name.into(), 1i32.into()]);
                if fd < 0 {
                    return 0;
                }
                size = call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 2i32.into()]);
                size = size.wrapping_add(0xF).wrapping_div(16).wrapping_mul(16);
                call::<i32>(c, F_sceClose, &[fd.into()]);
            }
        }
    }
    size
}

pub fn pc_module_file_sector_rel(c: &mut Ctx, a: i32) -> i32 {
    let index = c.int(g_CdModuleFileBase).wrapping_add(a);
    call::<i32>(c, F_cd_file_sector, &[index.into()])
}

pub fn hdd_read_check(c: &mut Ctx, fd: i32, _name: u32) {
    if fd < 0 {
        call::<()>(c, F_movie_err, &[g_ReadDebugAssertFdValid.into(), g_ReadDebugSrcFileName.into(), 0x14Di32.into()]);
    }
}

pub fn pc_read_whole_file(c: &mut Ctx, name: u32, size_out: u32) -> u32 {
    let fd = call::<i32>(c, F_sceOpen, &[name.into(), 1i32.into()]);
    hdd_read_check(c, fd, name);
    let size = call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 2i32.into()]);
    call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 0i32.into()]);
    let alloc = size.wrapping_add(3).wrapping_div(4).wrapping_mul(4);
    let buf = call::<u32>(c, F_user_malloc, &[alloc.into(), 0xAi32.into(), g_ReadDebugSrcFileName.into(), 0x165i32.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<i32>(c, F_sceRead, &[fd.into(), buf.into(), size.into()]);
    call::<i32>(c, F_sceClose, &[fd.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    if size_out != 0 {
        c.set_int(size_out, size);
    }
    buf
}

pub fn pc_read_whole_file_debug_mem(c: &mut Ctx, name: u32, size_out: u32) -> u32 {
    let fd = call::<i32>(c, F_sceOpen, &[name.into(), 1i32.into()]);
    hdd_read_check(c, fd, name);
    let size = call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 2i32.into()]);
    call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 0i32.into()]);
    let alloc = size.wrapping_add(3).wrapping_div(4).wrapping_mul(4);
    let buf = if call::<i8>(c, F_FFXIsPC, &[]) == 1 && c.i8(ffx_debugmode) == 0 {
        call::<u32>(c, F_user_malloc, &[alloc.into(), 0xAi32.into(), g_ReadDebugSrcFileName.into(), 0x188i32.into()])
    } else {
        call::<u32>(c, F_user_mallocD, &[alloc.into(), 0xAi32.into(), g_ReadDebugSrcFileName.into(), 0x18Ai32.into()])
    };
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<i32>(c, F_sceRead, &[fd.into(), buf.into(), size.into()]);
    call::<i32>(c, F_sceClose, &[fd.into()]);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    if size_out != 0 {
        c.set_int(size_out, size);
    }
    buf
}

pub fn sa_hdd_ex_file_read(c: &mut Ctx) {
    with_stack(c, 0x14, |c, sp| {
        let read_mode = sp;
        let status = sp + 0x10;
        let cd = call::<u32>(c, F_GetCD, &[]);
        let scratch = call::<u32>(c, F_get_read_buffer, &[]);
        let scratch_payload = scratch + 5;
        for i in 0..64i32 {
            let req = g_CdChannels + (i as u32) * cdreq::SIZE_OF;
            if c.i8(req + cdreq::ACTIVE) == 0 {
                continue;
            }
            if c.i8(req + cdreq::CANCEL) != 0 {
                call::<()>(c, F_cd_channel_clear, &[i.into()]);
                continue;
            }
            c.set_int(cd + sysvt::REQUEST_INDEX, i);
            c.set_int(cd + sysvt::READING, 1);
            let file_type = c.int(req + cdreq::FILE_TYPE);
            let file_id = c.int(req + cdreq::FILE_ID);
            let entry = call::<u32>(c, F_hdd_install_find, &[file_type.into(), file_id.into()]);
            if entry != 0 {
                let name = entry + pcentry::NAME;
                call::<i32>(c, F_sprintf, &[g_SaHddExFilePath.into(), g_SaHddExFilePathFmt.into(), name.into()]);
                let fd = call::<i32>(c, F_sceOpen, &[g_SaHddExFilePath.into(), 0x8001i32.into()]);
                if fd < 0 {
                    panic!("BREAK");
                }
                loop {
                    call::<i32>(c, F_sceIoctl, &[fd.into(), 1i32.into(), status.into()]);
                    if c.int(status) == 0 {
                        break;
                    }
                    call::<()>(c, F_task_wait, &[1i32.into()]);
                }
                let offset = c.int(entry + pcentry::OFFSET);
                call::<i32>(c, F_sceLseek, &[fd.into(), offset.into(), 0i32.into()]);
                loop {
                    call::<i32>(c, F_sceIoctl, &[fd.into(), 1i32.into(), status.into()]);
                    if c.int(status) == 0 {
                        break;
                    }
                    call::<()>(c, F_task_wait, &[1i32.into()]);
                }
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                let dst = c.word(req + cdreq::DST);
                let esize = c.int(entry + pcentry::SIZE);
                call::<i32>(c, F_sceRead, &[fd.into(), dst.into(), esize.into()]);
                loop {
                    call::<i32>(c, F_sceIoctl, &[fd.into(), 1i32.into(), status.into()]);
                    if c.int(status) == 0 {
                        break;
                    }
                    call::<()>(c, F_task_wait, &[1i32.into()]);
                }
                call::<i32>(c, F_sceClose, &[fd.into()]);
                call::<()>(c, F_FlushCache, &[0i32.into()]);
            } else if c.i8(g_HddMode) != 0 {
                let compressed = c.i8(req + cdreq::COMPRESSED);
                let size = c.int(req + cdreq::SIZE);
                let stored_size = c.int(req + cdreq::STORED_SIZE);
                if compressed != 0 && (size as u32) < (stored_size as u32) {
                    let total0 = size.wrapping_add(5);
                    let sectors = total0.wrapping_div(0x800);
                    if sectors != 0 && total0 > 0 {
                        let remainder = sectors.wrapping_shl(11);
                        let lsn = c.int(req + cdreq::LSN);
                        let dst = c.word(req + cdreq::DST);
                        let ftype = c.int(req + cdreq::FILE_TYPE);
                        call::<i32>(c, F_Sa_CdRead_task, &[lsn.into(), total0.into(), dst.into(), read_mode.into(), ftype.into()]);
                        let total = total0.wrapping_sub(remainder);
                        call::<()>(c, F_FlushCache, &[0i32.into()]);
                        call::<u32>(c, F_memcpy, &[dst.into(), dst.wrapping_add(5).into(), (remainder as u32).into()]);
                        call::<i32>(c, F_Sa_CdRead_task, &[lsn.wrapping_add(sectors).into(), 0x800i32.into(), scratch.into(), read_mode.into(), ftype.into()]);
                        call::<()>(c, F_FlushCache, &[0i32.into()]);
                        call::<u32>(c, F_memcpy, &[dst.wrapping_add(remainder as u32).into(), scratch.into(), (total.wrapping_sub(5) as u32).into()]);
                    } else {
                        let lsn = c.int(req + cdreq::LSN);
                        let dst = c.word(req + cdreq::DST);
                        let ftype = c.int(req + cdreq::FILE_TYPE);
                        call::<i32>(c, F_Sa_CdRead_task, &[lsn.into(), 0x800i32.into(), scratch.into(), read_mode.into(), ftype.into()]);
                        call::<()>(c, F_FlushCache, &[0i32.into()]);
                        call::<u32>(c, F_memcpy, &[dst.into(), scratch_payload.into(), (total0.wrapping_sub(5) as u32).into()]);
                    }
                } else {
                    let total = c.int(req + cdreq::STORED_SIZE);
                    let sectors = total.wrapping_div(0x800);
                    let remainder = total & 0x7ff;
                    let mut skip_copy = false;
                    if sectors != 0 {
                        let lsn = c.int(req + cdreq::LSN);
                        let dst = c.word(req + cdreq::DST);
                        let ftype = c.int(req + cdreq::FILE_TYPE);
                        let stored = c.int(req + cdreq::STORED_SIZE);
                        call::<i32>(c, F_Sa_CdRead_task, &[lsn.into(), stored.into(), dst.into(), read_mode.into(), ftype.into()]);
                        if remainder != 0 {
                            call::<i32>(c, F_Sa_CdRead_task, &[lsn.wrapping_add(sectors).into(), 0x800i32.into(), scratch.into(), read_mode.into(), ftype.into()]);
                        } else {
                            call::<()>(c, F_FlushCache, &[0i32.into()]);
                            skip_copy = true;
                        }
                    } else {
                        let lsn = c.int(req + cdreq::LSN);
                        let ftype = c.int(req + cdreq::FILE_TYPE);
                        call::<i32>(c, F_Sa_CdRead_task, &[lsn.into(), 0x800i32.into(), scratch.into(), read_mode.into(), ftype.into()]);
                    }
                    if !skip_copy {
                        call::<()>(c, F_FlushCache, &[0i32.into()]);
                        let dst = c.word(req + cdreq::DST);
                        call::<u32>(c, F_memcpy, &[dst.wrapping_add(total.wrapping_sub(remainder) as u32).into(), scratch.into(), (remainder as u32).into()]);
                    }
                    if c.i8(req + cdreq::COMPRESSED) != 0 {
                        let cfg = call::<u32>(c, F_TkGetFFXCofingAdrs, &[]);
                        if c.i8(cfg + 0x10) != 0 {
                            while c.u8(g_CdBGRequest) != 0 {
                                call::<()>(c, F_task_wait, &[1i32.into()]);
                            }
                            c.set_u8(g_CdBGRequest, 1);
                            c.set_word(g_CdDecodeWork + decode::REQUEST, req);
                            call::<()>(c, F_TkSignalSemaBGThread, &[]);
                            if c.u8(g_CdBGRequest) != 0 {
                                loop {
                                    call::<()>(c, F_task_wait, &[1i32.into()]);
                                    if c.u8(g_CdBGRequest) == 0 {
                                        break;
                                    }
                                }
                            }
                        } else {
                            call::<()>(c, F_cd_decode_data, &[req.into()]);
                        }
                    }
                }
            } else {
                let lsn = c.int(req + cdreq::LSN);
                if lsn != 0 {
                    let path = g_CdChannelNames + (i as u32) * 0x80;
                    let fd = call::<i32>(c, F_sceOpen, &[path.into(), 1i32.into()]);
                    c.set_int(cd + sysvt::FD5C, fd);
                    hdd_read_check(c, fd, path);
                    let fd5c = c.int(cd + sysvt::FD5C);
                    call::<i32>(c, F_sceLseek, &[fd5c.into(), lsn.wrapping_shl(11).into(), 0i32.into()]);
                    call::<()>(c, F_FlushCache, &[0i32.into()]);
                    let fd5c = c.int(cd + sysvt::FD5C);
                    let dst = c.word(req + cdreq::DST);
                    let size = c.int(req + cdreq::SIZE);
                    call::<i32>(c, F_sceRead, &[fd5c.into(), dst.into(), size.into()]);
                    let fd5c = c.int(cd + sysvt::FD5C);
                    call::<i32>(c, F_sceClose, &[fd5c.into()]);
                    call::<()>(c, F_FlushCache, &[0i32.into()]);
                } else {
                    let path = g_CdChannelNames + (i as u32) * 0x80;
                    let fd = call::<i32>(c, F_sceOpen, &[path.into(), 0x8001i32.into()]);
                    c.set_int(cd + sysvt::FD5C, fd);
                    hdd_read_check(c, fd, path);
                    call::<()>(c, F_FlushCache, &[0i32.into()]);
                    let fd5c = c.int(cd + sysvt::FD5C);
                    let dst = c.word(req + cdreq::DST);
                    let size = c.int(req + cdreq::SIZE);
                    call::<i32>(c, F_sceRead, &[fd5c.into(), dst.into(), size.into()]);
                    loop {
                        let fd5c = c.int(cd + sysvt::FD5C);
                        call::<i32>(c, F_sceIoctl, &[fd5c.into(), 1i32.into(), status.into()]);
                        if c.int(status) == 0 {
                            break;
                        }
                        call::<()>(c, F_task_wait, &[1i32.into()]);
                    }
                    let fd5c = c.int(cd + sysvt::FD5C);
                    call::<i32>(c, F_sceClose, &[fd5c.into()]);
                    call::<()>(c, F_FlushCache, &[0i32.into()]);
                }
            }
            // check_callback
            let callback = c.word(req + cdreq::CALLBACK);
            if callback != 0 {
                call::<()>(c, F_sa_read_callback, &[req.into()]);
            }
            c.set_int(cd + sysvt::READING, 0);
            c.set_int(cd + sysvt::REQUEST_INDEX, -1);
            c.set_int(cd + sysvt::FD5C, -1);
            c.set_u8(req + cdreq::ACTIVE, 0);
        }
    })
}

pub fn pc_file_tbl_set(c: &mut Ctx, name: u32) {
    let files = c.word(g_CdSys + sysvt::FILE_NAMES);
    if files != 0 {
        call::<()>(c, F_user_free, &[files.into(), 10i32.into()]);
    }
    let tbl = pc_read_whole_file_debug_mem(c, name, 0);
    c.set_word(g_CdSys + sysvt::FILE_NAMES, tbl);
}

pub fn pc_fat_index_filename_set(c: &mut Ctx) {
    with_stack(c, 3, |c, language| {
        call::<i32>(c, F_MsSetCountryName, &[language.into()]);
        if c.i8(g_HddMode) == 0 {
            let l0 = c.u8(language);
            c.set_u8(g_BtlFatIndexFileName + BATTLE_LANG_OFFSET, l0);
            let l1 = c.u8(language + 1);
            c.set_u8(g_BtlFatIndexFileName + BATTLE_LANG_OFFSET + 1, l1);
            let l0 = c.u8(language);
            c.set_u8(g_BtlGroupOffsetsFileName + BATTLE_LANG_OFFSET, l0);
            let l1 = c.u8(language + 1);
            c.set_u8(g_BtlGroupOffsetsFileName + BATTLE_LANG_OFFSET + 1, l1);
            let l0 = c.u8(language);
            c.set_u8(g_BtlFileNamesFileName + BATTLE_LANG_OFFSET, l0);
            let l1 = c.u8(language + 1);
            c.set_u8(g_BtlFileNamesFileName + BATTLE_LANG_OFFSET + 1, l1);
            let fat = pc_read_whole_file(c, g_BtlFatIndexFileName, 0);
            c.set_word(g_CdSys + sysvt::FAT, fat);
            let offsets = pc_read_whole_file(c, g_BtlGroupOffsetsFileName, 0);
            c.set_word(g_CdSys + sysvt::GROUP_OFFSETS, offsets);
            let names = pc_read_whole_file_debug_mem(c, g_BtlFileNamesFileName, 0);
            c.set_word(g_CdSys + sysvt::FILE_NAMES, names);
        } else {
            let l0 = c.u8(language);
            c.set_u8(g_CdIdxFatFileName + CDIDX_LANG_OFFSET, l0);
            let l1 = c.u8(language + 1);
            c.set_u8(g_CdIdxFatFileName + CDIDX_LANG_OFFSET + 1, l1);
            let l0 = c.u8(language);
            c.set_u8(g_CdIdxGroupOffsetsFileName + CDIDX_LANG_OFFSET, l0);
            let l1 = c.u8(language + 1);
            c.set_u8(g_CdIdxGroupOffsetsFileName + CDIDX_LANG_OFFSET + 1, l1);
            let fat = pc_read_whole_file(c, g_CdIdxFatFileName, 0);
            c.set_word(g_CdSys + sysvt::FAT, fat);
            let offsets = pc_read_whole_file(c, g_CdIdxGroupOffsetsFileName, 0);
            c.set_word(g_CdSys + sysvt::GROUP_OFFSETS, offsets);
            c.set_word(g_CdSys + sysvt::FILE_NAMES, 0);
        }
    })
}

pub fn pc_module_sizetbl_set(c: &mut Ctx) -> u32 {
    with_stack(c, 2, |c, buf| {
        call::<i32>(c, F_MsSetCountryName, &[buf.into()]);
        let first = c.u8(buf);
        c.set_u8(g_CdIdxSizeTblFileName + CDIDX_LANG_OFFSET, first);
        let second = c.u8(buf + 1);
        c.set_u8(g_CdIdxSizeTblFileName + CDIDX_LANG_OFFSET + 1, second);
        pc_read_whole_file(c, g_CdIdxSizeTblFileName, 0)
    })
}

pub fn pc_sizetbl_set(c: &mut Ctx) -> u32 {
    with_stack(c, 2, |c, buf| {
        call::<i32>(c, F_MsSetCountryName, &[buf.into()]);
        let first = c.u8(buf);
        c.set_u8(g_CdIdxModuleSizeFileName + CDIDX_LANG_OFFSET, first);
        let second = c.u8(buf + 1);
        c.set_u8(g_CdIdxModuleSizeFileName + CDIDX_LANG_OFFSET + 1, second);
        pc_read_whole_file(c, g_CdIdxModuleSizeFileName, 0)
    })
}

pub fn cd_file_read_sector_pc(c: &mut Ctx, sector: i32, dst: u32, size: i32, callback: u32, args: u32) -> i32 {
    call::<i32>(c, F_CDfileReadSector_CD, &[sector.into(), dst.into(), size.into(), callback.into(), args.into()])
}

pub fn pc_queue_module_read_stub(_c: &mut Ctx, _group: i32, _index: i32) -> i32 {
    -1
}

pub fn pc_queue_sector_stub(_c: &mut Ctx, _sector: i32) -> i32 {
    -1
}

pub fn pc_read_func_set(c: &mut Ctx) {
    c.set_word(g_CdSys + sysvt::F14, F_CDfileSize_PC);
    c.set_word(g_CdSys + sysvt::FILE_NAME_PC, F_CDfileName_PC);
    c.set_word(g_CdSys + sysvt::LOAD_FILE_PC, F_pc_ReadWholeFile);
    c.set_word(g_CdSys + sysvt::F68, F_sa_HddExFileRead);
    c.set_word(g_CdSys + sysvt::SET_FILE_TABLE_PC, F_PcFileTblSet);
    c.set_word(g_CdSys + sysvt::READ_SECTORS, F_CDfileReadSector_PC);
    c.set_word(g_CdSys + sysvt::F88, F_PcQueueModuleReadStub);
    c.set_word(g_CdSys + sysvt::F8C, F_PcQueueSectorStub);
    c.set_word(g_CdSys + sysvt::F04, F_pc_module_file_sector_rel);
}

game! {
    F_read_chgname_init => read_chgname_init();
    F_set_read_chgname => set_read_chgname(u32, u32) -> i32;
    F_clear_read_chgname => clear_read_chgname(i32);
    F_PcGetFileNameTable => pc_get_file_name_table() -> u32;
    F_PcFileName => pc_file_name(i32) -> u32;
    F_CDfileName_PC => cd_file_name_pc(i32) -> u32;
    F_pc_module_file_name => pc_module_file_name(i32, i32) -> u32;
    F_CDfileSize_PC => cd_file_size_pc(i32) -> i32;
    F_pc_module_file_sector_rel => pc_module_file_sector_rel(i32) -> i32;
    F_HddRead_Check => hdd_read_check(i32, u32);
    F_pc_ReadWholeFile => pc_read_whole_file(u32, u32) -> u32;
    F_pc_ReadWholeFileDebugMem => pc_read_whole_file_debug_mem(u32, u32) -> u32;
    F_sa_HddExFileRead => sa_hdd_ex_file_read();
    F_PcFileTblSet => pc_file_tbl_set(u32);
    F_pc_fat_index_filename_set => pc_fat_index_filename_set();
    F_pc_module_sizetbl_set => pc_module_sizetbl_set() -> u32;
    F_pc_sizetbl_set => pc_sizetbl_set() -> u32;
    F_CDfileReadSector_PC => cd_file_read_sector_pc(i32, u32, i32, u32, u32) -> i32;
    F_PcQueueModuleReadStub => pc_queue_module_read_stub(i32, i32) -> i32;
    F_PcQueueSectorStub => pc_queue_sector_stub(i32) -> i32;
    F_PcReadFunc_set => pc_read_func_set();
}
