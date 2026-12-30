//! Image reference counts, CLUT alpha clamping, host file access and map pack file lookup (yi 0x180618-0x180b70).
use crate::prelude::*;

mod render {
    pub const OBJECT_COUNT: u32 = 0x683b4;
    pub const OBJECTS: u32 = 0x683b8;
    pub const IMAGE_COUNT: u32 = 0x9e7d0;
    pub const IMAGES: u32 = 0x9e7d4;
}

mod obj {
    pub const SUBS: u32 = 0x20;
    pub const COUNT: u32 = 0x24;
}

mod sub {
    pub const IMG_IDX: u32 = 0x4;
    pub const SIZE: u32 = 0x120;
}

mod image {
    pub const PSM: u32 = 0x10c;
    pub const REFERENCE_COUNT: u32 = 0x110;
    pub const CLUT_DATA: u32 = 0x148;
    pub const SIZE: u32 = 0x178;
}

pub fn yi_image_count_references(c: &mut Ctx, s: u32) {
    let mut i: u32 = 0;
    while i < c.word(s + render::OBJECT_COUNT) {
        let mut j: u32 = 0;
        while j < c.word(c.word(s + render::OBJECTS + i.wrapping_mul(4)) + obj::COUNT) {
            let object = c.word(s + render::OBJECTS + i.wrapping_mul(4));
            let sub = c.word(object + obj::SUBS).wrapping_add(j.wrapping_mul(sub::SIZE));
            if c.word(sub + sub::IMG_IDX) != 0 {
                let idx = c.word(sub + sub::IMG_IDX).wrapping_sub(1);
                let img = c.word(s + render::IMAGES).wrapping_add(idx.wrapping_mul(image::SIZE));
                let count = c.word(img + image::REFERENCE_COUNT);
                c.set_word(img + image::REFERENCE_COUNT, count.wrapping_add(1));
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}

pub fn yi_image_clamp_clut_alpha(c: &mut Ctx, s: u32) {
    let mut i: u32 = 0;
    while i < c.word(s + render::IMAGE_COUNT) {
        let img = c.word(s + render::IMAGES).wrapping_add(i.wrapping_mul(image::SIZE));
        let n: i32 = match c.u16(img + image::PSM) {
            0x14 => 0x10,
            0x13 => 0x100,
            _ => 0,
        };
        let mut clut = c.word(img + image::CLUT_DATA);
        let mut j: i32 = 0;
        while j < n {
            let v = c.word(clut);
            if (v >> 24) >= 0x80 {
                c.set_word(clut, (v & 0x00FF_FFFF) | 0x7F00_0000);
            }
            j += 1;
            clut = clut.wrapping_add(4);
        }
        i = i.wrapping_add(1);
    }
}

pub fn yi_open_host_file(c: &mut Ctx, name: u32) -> i32 {
    with_stack(c, 0x100, |c, path| {
        for k in 0..7u32 {
            let b = c.u8(g_YiHostPathPrefix + k);
            c.set_u8(path + k, b);
        }
        call::<u32>(c, F_strcat, &[path.into(), name.into()]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let mut n: i32 = 2;
        loop {
            let fd = call::<i32>(c, F_sceOpen, &[path.into(), 1i32.into()]);
            if fd >= 0 {
                return fd;
            }
            n = n.wrapping_sub(1);
            if n <= 0 {
                return fd;
            }
        }
    })
}

pub fn yi_read_file_chunked(c: &mut Ctx, fd: i32, buf: u32, size: i32) -> i32 {
    let mut buf = buf;
    let mut size = size;
    while size > 0 {
        let chunk = if size > 0x40000 { 0x40000 } else { size };
        let n = call::<i32>(c, F_sceRead, &[fd.into(), buf.into(), chunk.into()]);
        if n < 0 {
            call::<i32>(c, F_sceClose, &[fd.into()]);
            call::<i32>(c, F_printf, &[g_YiFileReadErrorMsg.into()]);
            return -1;
        }
        size = size.wrapping_sub(n);
        buf = buf.wrapping_add(n as u32);
    }
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    0
}

pub fn yi_file_seek(c: &mut Ctx, fd: i32, offset: i32, whence: i32) -> i32 {
    call::<i32>(c, F_sceLseek, &[fd.into(), offset.into(), whence.into()])
}

pub fn yi_file_get_size(c: &mut Ctx, fd: i32) -> i32 {
    let x = yi_file_seek(c, fd, 0, 1);
    let y = yi_file_seek(c, fd, 0, 2);
    yi_file_seek(c, fd, x, 0);
    y
}

pub fn yi_file_close(c: &mut Ctx, fd: i32) {
    if fd >= 0 {
        call::<i32>(c, F_sceClose, &[fd.into()]);
    }
}

pub fn tk_resolve_map_file_name(c: &mut Ctx, group: u32, idx: i32) -> u32 {
    if group >= 2 {
        call::<i32>(c, F_printf, &[g_YiMapFileNameBadGroupMsg.into()]);
        call::<()>(c, F_func_002EA328, &[0i32.into()]);
        return 0;
    }
    c.set_u8(g_YiPackedFileName, 0);
    let fd = yi_open_host_file(c, g_YiPackedFileNames + group.wrapping_mul(0x80));
    yi_file_seek(c, fd, 0, 0);
    yi_file_seek(c, fd, idx.wrapping_mul(8), 0);
    with_stack(c, 8, |c, hdr| {
        yi_read_file_chunked(c, fd, hdr, 8);
        let offset = c.int(hdr);
        yi_file_seek(c, fd, offset, 0);
        let size = c.int(hdr + 4);
        yi_read_file_chunked(c, fd, g_YiPackedFileName, size);
        yi_file_close(c, fd);
        call::<i32>(c, F_printf, &[g_YiMapFileNameInFuncMsg.into()]);
        let offset = c.int(hdr);
        call::<i32>(c, F_printf, &[g_YiMapFileNameOffsetFmt.into(), offset.into()]);
        call::<i32>(c, F_printf, &[g_YiMapFileNameIndexFmt.into(), idx.into()]);
        let size = c.int(hdr + 4);
        call::<i32>(c, F_printf, &[g_YiMapFileNameSizeFmt.into(), size.into()]);
        call::<i32>(c, F_printf, &[g_YiMapFileNameResultFmt.into(), g_YiPackedFileName.into()]);
        g_YiPackedFileName
    })
}

pub fn tk_read_map_file(c: &mut Ctx, group: u32, idx: i32, buf: u32) {
    let name = tk_resolve_map_file_name(c, group, idx);
    call::<i32>(c, F_printf, &[g_YiReadMapFileFmt.into(), name.into()]);
    let fd = yi_open_host_file(c, name);
    let size = yi_file_get_size(c, fd);
    yi_file_seek(c, fd, 0, 0);
    yi_read_file_chunked(c, fd, buf, size);
    yi_file_close(c, fd);
}

pub fn yi_get_packed_file_size(c: &mut Ctx, group: u32, idx: i32) -> i32 {
    let name = tk_resolve_map_file_name(c, group, idx);
    let h = yi_open_host_file(c, name);
    if h >= 0 {
        let size = yi_file_get_size(c, h);
        yi_file_close(c, h);
        size
    } else {
        -1
    }
}

game! {
    F_yiImage_CountReferences => yi_image_count_references(u32);
    F_yiImage_ClampClutAlpha => yi_image_clamp_clut_alpha(u32);
    F_Yi_OpenHostFile => yi_open_host_file(u32) -> i32;
    F_Yi_ReadFileChunked => yi_read_file_chunked(i32, u32, i32) -> i32;
    F_Yi_FileSeek => yi_file_seek(i32, i32, i32) -> i32;
    F_Yi_FileGetSize => yi_file_get_size(i32) -> i32;
    F_Yi_FileClose => yi_file_close(i32);
    F_TkResolveMapFileName => tk_resolve_map_file_name(u32, i32) -> u32;
    F_TkReadMapFile => tk_read_map_file(u32, i32, u32);
    F_Yi_GetPackedFileSize => yi_get_packed_file_size(u32, i32) -> i32;
}
