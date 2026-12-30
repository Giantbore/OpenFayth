//! RCDT text/binary token parser on memory chunks, and the loader of RSD models (.rsd, .ply, .mat, .ma2 files).
use crate::prelude::*;

mod parse {
    pub const BUF: u32 = 0x0;
    pub const CUR: u32 = 0x4;
    pub const MODE: u32 = 0x8;
    pub const DELIM: u32 = 0xc;
}

mod rsd {
    pub const NVTX: u32 = 0x0;
    pub const VTX: u32 = 0x4;
    pub const NNRM: u32 = 0x8;
    pub const NRM: u32 = 0xc;
    pub const NPRIM: u32 = 0x10;
    pub const PRIM: u32 = 0x14;
    pub const COUNT: u32 = 0x18;
    pub const NAMES: u32 = 0x1c;
}

mod prim {
    pub const FLAGS: u32 = 0x0;
    pub const VTX: u32 = 0x4;
    pub const NRM: u32 = 0x14;
    pub const TEX: u32 = 0x24;
    pub const UV: u32 = 0x30;
    pub const COL: u32 = 0x50;
    pub const SIZE: u32 = 0x60;
}

mod uv {
    pub const U: u32 = 0x0;
    pub const V: u32 = 0x4;
}

mod vec4 {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const W: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

pub fn rcdt_parse_delete(c: &mut Ctx, p: u32) {
    rcdt_parse_fini(c, p);
    call::<()>(c, F__rcFree, &[p.into()]);
}

pub fn rcdt_parse_init(c: &mut Ctx, cs: u32) {
    c.set_word(cs + parse::BUF, 0);
    c.set_word(cs + parse::CUR, 0);
    c.set_int(cs + parse::MODE, 0);
    rcdt_parse_init_separators(c, cs);
}

pub fn rcdt_parse_fini(_c: &mut Ctx, _p: u32) {}

pub fn rcdt_parse_set(c: &mut Ctx, cs: u32, p: u32) {
    c.set_word(cs + parse::BUF, p);
    let begin = call::<u32>(c, F_rcdtChunkGetBegin, &[p.into()]);
    c.set_word(cs + parse::CUR, begin);
}

pub fn rcdt_parse_add_separators(c: &mut Ctx, cs: u32, chars: u32) {
    let n = call::<i32>(c, F_strlen, &[chars.into()]);
    for i in 0..n {
        let ch = c.u8(chars + (i as u32));
        c.set_u8(cs + parse::DELIM + (ch as u32), 1);
    }
}

pub fn rcdt_parse_init_separators(c: &mut Ctx, cs: u32) {
    call::<u32>(c, F_memset, &[(cs + parse::DELIM).into(), 0i32.into(), 0x80i32.into()]);
    let mut q = cs + parse::DELIM + 0x20;
    let mut i: i32 = 0x20;
    while i >= 0 {
        c.set_u8(q, 1);
        q -= 1;
        i -= 1;
    }
}

pub fn rcdt_parse_get_begin(c: &mut Ctx, r: u32) -> u32 {
    let buf = c.word(r + parse::BUF);
    call::<u32>(c, F_rcdtChunkGetBegin, &[buf.into()])
}

pub fn rcdt_chunk_handle_get_end(c: &mut Ctx, r: u32) -> u32 {
    let buf = c.word(r + parse::BUF);
    call::<u32>(c, F_rcdtChunkGetEnd, &[buf.into()])
}

pub fn rcdt_parse_is_empty(c: &mut Ctx, r: u32) -> i32 {
    let mut res = 0;
    let buf = c.word(r + parse::BUF);
    if buf == 0 || call::<i32>(c, F_rcdtChunkIsEmpty, &[buf.into()]) != 0 {
        res = 1;
    }
    res
}

pub fn rcdt_parse_is_end(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    let end = rcdt_chunk_handle_get_end(c, r);
    (cur >= end) as i32
}

pub fn rcdt_parse_advance(c: &mut Ctx, r: u32, n: i32) {
    let cur = c.word(r + parse::CUR);
    c.set_word(r + parse::CUR, cur.wrapping_add(n as u32));
}

pub fn rcdt_parse_seek_char(c: &mut Ctx, r: u32, ch: i8) {
    let p = rcdt_parse_find_char(c, r, ch);
    c.set_word(r + parse::CUR, p);
}

pub fn rcdt_parse_next_token(c: &mut Ctx, r: u32) {
    let p = rcdt_parse_skip_token(c, r);
    c.set_word(r + parse::CUR, p);
    let q = rcdt_parse_skip_separators(c, r);
    c.set_word(r + parse::CUR, q);
}

pub fn rcdt_parse_skip_line(c: &mut Ctx, r: u32) {
    rcdt_parse_seek_char(c, r, b'\n' as i8);
    let cur = c.word(r + parse::CUR);
    c.set_word(r + parse::CUR, cur.wrapping_add(1));
}

pub fn rcdt_parse_advance_line(c: &mut Ctx, r: u32) {
    rcdt_parse_skip_line(c, r);
    let p = rcdt_parse_skip_separators(c, r);
    c.set_word(r + parse::CUR, p);
}

pub fn rcdt_parse_skip_bracket(c: &mut Ctx, r: u32) {
    let mut p = c.word(r + parse::CUR);
    let first = c.u8(p);
    if first == b'(' || first == b'{' || first == b'[' {
        let open = first;
        p += 1;
        let close = if open == b'(' { b')' } else { open.wrapping_add(2) };
        let mut depth: i32 = 1;
        loop {
            if c.u8(p) == open {
                depth += 1;
            }
            if c.u8(p) == close {
                depth -= 1;
            }
            p += 1;
            if depth <= 0 {
                break;
            }
        }
        c.set_word(r + parse::CUR, p);
        let q = rcdt_parse_skip_separators(c, r);
        c.set_word(r + parse::CUR, q);
    }
}

pub fn rcdt_parse_set_pos(c: &mut Ctx, r: u32, n: i32) {
    let begin = rcdt_parse_get_begin(c, r);
    c.set_word(r + parse::CUR, begin.wrapping_add(n as u32));
}

pub fn rcdt_parse_get_offset(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    let begin = rcdt_parse_get_begin(c, r);
    cur.wrapping_sub(begin) as i32
}

pub fn rcdt_parse_skip_separators(c: &mut Ctx, r: u32) -> u32 {
    let mut p = c.word(r + parse::CUR);
    while c.i8(r + parse::DELIM + (c.u8(p) as u32)) != 0 && p < rcdt_chunk_handle_get_end(c, r) {
        p += 1;
    }
    p
}

pub fn rcdt_parse_skip_token(c: &mut Ctx, r: u32) -> u32 {
    let mut p = c.word(r + parse::CUR);
    while c.i8(r + parse::DELIM + (c.u8(p) as u32)) == 0 && p < rcdt_chunk_handle_get_end(c, r) {
        p += 1;
    }
    p
}

pub fn rcdt_parse_find_char(c: &mut Ctx, r: u32, ch: i8) -> u32 {
    let mut p = c.word(r + parse::CUR);
    while i32::from(c.u8(p)) != i32::from(ch) && p < rcdt_chunk_handle_get_end(c, r) {
        p += 1;
    }
    p
}

pub fn rcdt_parse_token_len(c: &mut Ctx, r: u32) -> i32 {
    let p = rcdt_parse_skip_token(c, r);
    let cur = c.word(r + parse::CUR);
    p.wrapping_sub(cur) as i32
}

pub fn rcdt_parse_get_long(c: &mut Ctx, r: u32) -> i64 {
    if c.int(r + parse::MODE) == 0 {
        let cur = c.word(r + parse::CUR);
        let d = c.long(cur) as i64;
        rcdt_parse_advance(c, r, 8);
        return d;
    }
    let cur = c.word(r + parse::CUR);
    let d = call::<i32>(c, F_atol, &[cur.into()]) as i64;
    rcdt_parse_next_token(c, r);
    d
}

pub fn rcdt_parse_get_int(c: &mut Ctx, r: u32) -> i32 {
    if c.int(r + parse::MODE) == 0 {
        let cur = c.word(r + parse::CUR);
        let v = c.int(cur);
        rcdt_parse_advance(c, r, 4);
        return v;
    }
    let cur = c.word(r + parse::CUR);
    let v = call::<i32>(c, F_atoi, &[cur.into()]);
    rcdt_parse_next_token(c, r);
    v
}

pub fn rcdt_parse_peek_text_int(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    call::<i32>(c, F_atoi, &[cur.into()])
}

pub fn rcdt_parse_get_bin_int(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    let v = c.int(cur);
    rcdt_parse_advance(c, r, 4);
    v
}

pub fn rcdt_parse_get_bin_short(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    let v = c.u16(cur) as i32;
    rcdt_parse_advance(c, r, 2);
    v
}

pub fn rcdt_parse_get_bin_byte(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    let v = c.u8(cur) as i32;
    rcdt_parse_advance(c, r, 1);
    v
}

pub fn rcdt_parse_get_text(c: &mut Ctx, r: u32, buf: u32) -> i32 {
    let n = rcdt_parse_token_len_text(c, r);
    if n > 0 {
        let cur = c.word(r + parse::CUR);
        call::<u32>(c, F_strncpy, &[buf.into(), cur.into(), (n as u32).into()]);
        c.set_u8(buf + (n as u32), 0);
        rcdt_parse_next_token(c, r);
    }
    n
}

pub fn rcdt_parse_token_len_text(c: &mut Ctx, r: u32) -> i32 {
    let mut n = 0;
    if c.int(r + parse::MODE) == 1 {
        let p = rcdt_parse_skip_token(c, r);
        let cur = c.word(r + parse::CUR);
        n = p.wrapping_sub(cur) as i32;
    }
    n
}

pub fn rcdt_parse_get_bin(c: &mut Ctx, r: u32, dst: u32, n: i32) {
    let cur = c.word(r + parse::CUR);
    call::<u32>(c, F_memcpy, &[dst.into(), cur.into(), (n as u32).into()]);
    rcdt_parse_advance(c, r, n);
}

pub fn rcdt_parse_get_float_be(c: &mut Ctx, r: u32) -> f32 {
    let cur = c.word(r + parse::CUR);
    let u = c.word(cur);
    rcdt_parse_advance(c, r, 4);
    let w = (u << 0x18) | ((u >> 0x18) | (((u >> 8) & 0xFF00) | ((u & 0xFF00) << 8)));
    f32::from_bits(w)
}

pub fn rcdt_parse_get_int_be_as_long(c: &mut Ctx, r: u32) -> i64 {
    let cur = c.word(r + parse::CUR);
    let w = c.word(cur);
    rcdt_parse_advance(c, r, 4);
    let w = (w << 0x18) | ((w >> 0x18) | (((w >> 8) & 0xFF00) | ((w & 0xFF00) << 8)));
    w as i64
}

pub fn rcdt_parse_get_int_be(c: &mut Ctx, r: u32) -> u32 {
    let cur = c.word(r + parse::CUR);
    let t = c.word(cur);
    rcdt_parse_advance(c, r, 4);
    (t << 0x18) | ((t >> 0x18) | (((t >> 8) & 0xFF00) | ((t & 0xFF00) << 8)))
}

pub fn rcdt_parse_get_short_be(c: &mut Ctx, r: u32) -> i32 {
    let cur = c.word(r + parse::CUR);
    let t = c.u16(cur) as i32;
    rcdt_parse_advance(c, r, 2);
    ((t >> 8) | (t << 8)) & 0xFFFF
}

pub fn rcdt_parse_get_token_no(c: &mut Ctx, r: u32, names: u32) -> i32 {
    let mut ret = -1;
    let cur = c.word(r + parse::CUR);
    if c.i8(r + parse::DELIM + (c.u8(cur) as u32)) != 0 {
        let p = rcdt_parse_skip_separators(c, r);
        c.set_word(r + parse::CUR, p);
    }
    let len = rcdt_parse_token_len(c, r);
    if len > 0 {
        let mut i: u32 = 0;
        loop {
            let name = c.word(names + i.wrapping_mul(4));
            if name == 0 {
                break;
            }
            let name_len = call::<i32>(c, F_strlen, &[name.into()]);
            if len == name_len {
                let cur = c.word(r + parse::CUR);
                if call::<i32>(c, F_strncasecmp, &[cur.into(), name.into(), (len as u32).into()]) == 0 {
                    ret = i as i32;
                    break;
                }
            }
            i += 1;
        }
        rcdt_parse_next_token(c, r);
    }
    ret
}

pub fn rcdt_parse_get_chunk(c: &mut Ctx, r: u32) -> u32 {
    c.word(r + parse::BUF)
}

pub fn rcdt_parse_get_pos(c: &mut Ctx, r: u32) -> u32 {
    c.word(r + parse::CUR)
}

pub fn rcdt_parse_set_mode(c: &mut Ctx, r: u32, mode: i32) {
    c.set_int(r + parse::MODE, mode);
}

pub fn rcdt_parse_get_mode(c: &mut Ctx, r: u32) -> i32 {
    c.int(r + parse::MODE)
}

pub fn rcdt_rsd2_new(c: &mut Ctx) -> u32 {
    let p = call::<u32>(c, F__rcAlloc, &[0x20i32.into(), g_RcdtSrcFileName.into(), 0x1ci32.into()]);
    rcdt_rsd2_init(c, p);
    p
}

pub fn rcdt_rsd2_delete(c: &mut Ctx, p: u32) {
    rcdt_rsd2_fini(c, p);
    call::<()>(c, F__rcFree, &[p.into()]);
}

pub fn rcdt_rsd2_init(c: &mut Ctx, p: u32) {
    call::<u32>(c, F_memset, &[p.into(), 0i32.into(), 0x20i32.into()]);
}

pub fn rcdt_rsd2_fini(c: &mut Ctx, d: u32) {
    let vtx = c.word(d + rsd::VTX);
    if vtx != 0 {
        call::<()>(c, F__rcFree, &[vtx.into()]);
        c.set_word(d + rsd::VTX, 0);
    }
    let nrm = c.word(d + rsd::NRM);
    if nrm != 0 {
        call::<()>(c, F__rcFree, &[nrm.into()]);
        c.set_word(d + rsd::NRM, 0);
    }
    let prim = c.word(d + rsd::PRIM);
    if prim != 0 {
        call::<()>(c, F__rcFree, &[prim.into()]);
        c.set_word(d + rsd::PRIM, 0);
    }
    let mut i: i32 = 0;
    while i < c.int(d + rsd::COUNT) {
        let names = c.word(d + rsd::NAMES);
        let slot = names + (i as u32).wrapping_mul(4);
        if c.word(slot) != 0 {
            let name = c.word(slot);
            call::<()>(c, F__rcFree, &[name.into()]);
            let names = c.word(d + rsd::NAMES);
            c.set_word(names + (i as u32).wrapping_mul(4), 0);
        }
        i += 1;
    }
    let names = c.word(d + rsd::NAMES);
    if names != 0 {
        call::<()>(c, F__rcFree, &[names.into()]);
        c.set_word(d + rsd::NAMES, 0);
    }
}

pub fn rcdt_rsd_load(c: &mut Ctx, d: u32, file: u32) -> i32 {
    with_stack(c, 0x31c, |c: &mut Ctx, base: u32| -> i32 {
        let (keys, dir, path, name) = (base, base + 0x1c, base + 0x11c, base + 0x21c);
        for k in 0..7u32 {
            let v = c.word(g_RcdtRsdKeys + k * 4);
            c.set_word(keys + k * 4, v);
        }
        call::<u32>(c, F_strcpy, &[dir.into(), file.into()]);
        let s = call::<u32>(c, F_strrchr, &[dir.into(), (b'/' as i32).into()]);
        if s != 0 {
            c.set_u8(s + 1, 0);
        }
        let blk = call::<u32>(c, F_rcdtChunkNew, &[]);
        if call::<i32>(c, F_rcdtChunkLoadFromFile, &[blk.into(), file.into()]) == 0 {
            if blk != 0 {
                call::<()>(c, F_rcdtChunkDelete, &[blk.into()]);
            }
            call::<()>(c, F_rcPrint, &[g_RcdtErrorFmt.into(), g_RcdtSrcFileName.into(), 96i32.into()]);
            call::<()>(c, F_rcPrint, &[g_RcdtRsdNotFoundMsg.into()]);
            return 0;
        }
        let rd = call::<u32>(c, F_rcdtParseNew, &[]);
        rcdt_parse_set(c, rd, blk);
        rcdt_parse_set_mode(c, rd, 1);
        rcdt_parse_add_separators(c, rd, g_RcdtRsdSeparators);
        while rcdt_parse_is_end(c, rd) == 0 {
            let cur = c.word(rd + parse::CUR);
            if c.u8(cur) == b'@' || c.u8(cur) == b'#' {
                rcdt_parse_advance_line(c, rd);
                continue;
            }
            match rcdt_parse_get_token_no(c, rd, keys) {
                0 => {
                    rcdt_parse_get_text(c, rd, name);
                    call::<()>(c, F_yiStrToLower, &[name.into()]);
                    call::<u32>(c, F_strcpy, &[path.into(), dir.into()]);
                    call::<u32>(c, F_strcat, &[path.into(), name.into()]);
                    rcdt_rsd_load_ply(c, d, path);
                }
                1 => {
                    rcdt_parse_get_text(c, rd, name);
                    call::<()>(c, F_yiStrToLower, &[name.into()]);
                    call::<u32>(c, F_strcpy, &[path.into(), dir.into()]);
                    call::<u32>(c, F_strcat, &[path.into(), name.into()]);
                    rcdt_rsd_load_mat(c, d, path);
                }
                2 => {
                    rcdt_parse_get_text(c, rd, name);
                    call::<()>(c, F_yiStrToLower, &[name.into()]);
                }
                3 => {
                    let n = rcdt_parse_get_int(c, rd);
                    if n > 0 {
                        let p = call::<u32>(c, F__rcAlloc, &[n.wrapping_mul(4).into(), g_RcdtSrcFileName.into(), 139i32.into()]);
                        c.set_word(d + rsd::NAMES, p);
                    }
                }
                4 => {
                    let n = rcdt_parse_get_int(c, rd);
                    let len = rcdt_parse_token_len_text(c, rd);
                    let p = call::<u32>(c, F__rcAlloc, &[len.wrapping_add(1).into(), g_RcdtSrcFileName.into(), 146i32.into()]);
                    let names = c.word(d + rsd::NAMES);
                    c.set_word(names + (n as u32).wrapping_mul(4), p);
                    let names = c.word(d + rsd::NAMES);
                    let dst = c.word(names + (n as u32).wrapping_mul(4));
                    rcdt_parse_get_text(c, rd, dst);
                }
                5 => {
                    rcdt_parse_get_text(c, rd, name);
                }
                _ => {}
            }
        }
        if rd != 0 {
            rcdt_parse_delete(c, rd);
        }
        if blk != 0 {
            rcdt_chunk_delete_c(c, blk);
        }
        1
    })
}

fn rcdt_chunk_delete_c(c: &mut Ctx, blk: u32) {
    call::<()>(c, F_rcdtChunkDelete, &[blk.into()]);
}

pub fn rcdt_rsd_load_ply(c: &mut Ctx, d: u32, file: u32) {
    let blk = call::<u32>(c, F_rcdtChunkNew, &[]);
    if call::<i32>(c, F_rcdtChunkLoadFromFile, &[blk.into(), file.into()]) == 0 {
        if blk != 0 {
            rcdt_chunk_delete_c(c, blk);
        }
        call::<()>(c, F_rcPrint, &[g_RcdtErrorFmt.into(), g_RcdtSrcFileName.into(), 180i32.into()]);
        call::<()>(c, F_rcPrint, &[g_RcdtRsdLoadPlyNotFoundMsg.into()]);
        return;
    }
    let rd = call::<u32>(c, F_rcdtParseNew, &[]);
    rcdt_parse_set(c, rd, blk);
    rcdt_parse_set_mode(c, rd, 1);
    loop {
        let cur = c.word(rd + parse::CUR);
        if !(c.u8(cur) == b'@' || c.u8(cur) == b'#') {
            break;
        }
        rcdt_parse_advance_line(c, rd);
    }
    let nvtx = rcdt_parse_get_int(c, rd);
    c.set_int(d + rsd::NVTX, nvtx);
    let nnrm = rcdt_parse_get_int(c, rd);
    c.set_int(d + rsd::NNRM, nnrm);
    let nprim = rcdt_parse_get_int(c, rd);
    c.set_int(d + rsd::NPRIM, nprim);
    rcdt_parse_advance_line(c, rd);

    let size = c.int(d + rsd::NVTX).wrapping_mul(vec4::SIZE as i32);
    let vtx = call::<u32>(c, F__rcAlloc, &[size.into(), g_RcdtSrcFileName.into(), 200i32.into()]);
    c.set_word(d + rsd::VTX, vtx);
    let mut v = vtx;
    let mut i: i32 = 0;
    while i < c.int(d + rsd::NVTX) {
        let x = call::<f32>(c, F_rcdtParseGetFloat, &[rd.into()]);
        c.set_float(v + vec4::X, x);
        let y = call::<f32>(c, F_rcdtParseGetFloat, &[rd.into()]);
        c.set_float(v + vec4::Y, y);
        let z = call::<f32>(c, F_rcdtParseGetFloat, &[rd.into()]);
        c.set_float(v + vec4::Z, z);
        c.set_float(v + vec4::W, 1.0);
        v += vec4::SIZE;
        i += 1;
    }
    rcdt_parse_advance_line(c, rd);

    let size = c.int(d + rsd::NNRM).wrapping_mul(vec4::SIZE as i32);
    let nrm = call::<u32>(c, F__rcAlloc, &[size.into(), g_RcdtSrcFileName.into(), 214i32.into()]);
    c.set_word(d + rsd::NRM, nrm);
    let mut v = nrm;
    let mut i: i32 = 0;
    while i < c.int(d + rsd::NNRM) {
        let x = call::<f32>(c, F_rcdtParseGetFloat, &[rd.into()]);
        c.set_float(v + vec4::X, x);
        let y = call::<f32>(c, F_rcdtParseGetFloat, &[rd.into()]);
        c.set_float(v + vec4::Y, y);
        let z = call::<f32>(c, F_rcdtParseGetFloat, &[rd.into()]);
        c.set_float(v + vec4::Z, z);
        c.set_float(v + vec4::W, 1.0);
        v += vec4::SIZE;
        i += 1;
    }
    rcdt_parse_advance_line(c, rd);

    let size = c.int(d + rsd::NPRIM).wrapping_mul(prim::SIZE as i32);
    let pr = call::<u32>(c, F__rcAlloc, &[size.into(), g_RcdtSrcFileName.into(), 227i32.into()]);
    c.set_word(d + rsd::PRIM, pr);
    let size = c.int(d + rsd::NPRIM).wrapping_mul(prim::SIZE as i32);
    call::<u32>(c, F_memset, &[pr.into(), 0i32.into(), size.into()]);
    let mut p = c.word(d + rsd::PRIM);
    let mut i: i32 = 0;
    while i < c.int(d + rsd::NPRIM) {
        if rcdt_parse_get_int(c, rd) != 0 {
            let f = c.word(p + prim::FLAGS);
            c.set_word(p + prim::FLAGS, f | 1);
        }
        for j in 0..4u32 {
            let x = rcdt_parse_get_int(c, rd);
            c.set_word(p + prim::VTX + j * 4, (x as u16) as u32);
        }
        for j in 0..4u32 {
            let x = rcdt_parse_get_int(c, rd);
            c.set_word(p + prim::NRM + j * 4, (x as u16) as u32);
        }
        p += prim::SIZE;
        i += 1;
    }
    if rd != 0 {
        rcdt_parse_delete(c, rd);
    }
    if blk != 0 {
        rcdt_chunk_delete_c(c, blk);
    }
}

pub fn rcdt_rsd_load_mat(c: &mut Ctx, d: u32, file: u32) {
    let mut ext = call::<u32>(c, F_strrchr, &[file.into(), (b'.' as i32).into()]);
    if ext != 0 {
        ext += 1;
        if call::<i32>(c, F_strcasecmp, &[ext.into(), g_RcdtExtMat.into()]) == 0 {
            rcdt_rsd_load_mat_rsd(c, d, file);
        } else if call::<i32>(c, F_strcasecmp, &[ext.into(), g_RcdtExtMa2.into()]) == 0 {
            rcdt_rsd_load_mat_rsd2(c, d, file);
        }
    }
}

pub fn rcdt_rsd_load_mat_rsd(c: &mut Ctx, d: u32, file: u32) {
    with_stack(c, 4, |c: &mut Ctx, tp: u32| {
        let blk = call::<u32>(c, F_rcdtChunkNew, &[]);
        if call::<i32>(c, F_rcdtChunkLoadFromFile, &[blk.into(), file.into()]) == 0 {
            if blk != 0 {
                rcdt_chunk_delete_c(c, blk);
            }
            call::<()>(c, F_rcPrint, &[g_RcdtErrorFmt.into(), g_RcdtSrcFileName.into(), 301i32.into()]);
            call::<()>(c, F_rcPrint, &[g_RcdtRsdLoadMatRsdNotFoundMsg.into()]);
            return;
        }
        let rd = call::<u32>(c, F_rcdtParseNew, &[]);
        rcdt_parse_set(c, rd, blk);
        rcdt_parse_set_mode(c, rd, 1);
        loop {
            let cur = c.word(rd + parse::CUR);
            if !(c.u8(cur) == b'@' || c.u8(cur) == b'#') {
                break;
            }
            rcdt_parse_advance_line(c, rd);
        }
        let n = rcdt_parse_get_int(c, rd);
        if n != c.int(d + rsd::NPRIM) {
            call::<()>(c, F_rcPrint, &[g_RcdtRsdAssertFmt.into(), g_RcdtRsdAssertPolygonCount.into(), g_RcdtSrcFileName.into(), 316i32.into()]);
        }
        let mut p = c.word(d + rsd::PRIM);
        for _ in 0..n {
            rcdt_parse_get_int(c, rd);
            rcdt_parse_get_int(c, rd);
            rcdt_parse_get_int(c, rd);
            rcdt_parse_get_bin(c, rd, tp, 1);
            rcdt_parse_next_token(c, rd);
            match c.u8(tp) {
                b'C' => {
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_u8(p + prim::COL, v as u8);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_u8(p + prim::COL + 1, v as u8);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_u8(p + prim::COL + 2, v as u8);
                    c.set_u8(p + prim::COL + 3, 0x80);
                    for j in 1..4u32 {
                        for k in 0..4u32 {
                            let v = c.u8(p + prim::COL + k);
                            c.set_u8(p + prim::COL + j * 4 + k, v);
                        }
                    }
                }
                b'G' => {
                    for j in 0..4u32 {
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_u8(p + prim::COL + j * 4, v as u8);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_u8(p + prim::COL + j * 4 + 1, v as u8);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_u8(p + prim::COL + j * 4 + 2, v as u8);
                        c.set_u8(p + prim::COL + j * 4 + 3, 0x80);
                    }
                }
                b'T' => {
                    let f = c.word(p + prim::FLAGS);
                    c.set_word(p + prim::FLAGS, f | 2);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_int(p + prim::TEX, v);
                    for j in 0..4u32 {
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_int(p + prim::UV + j * 8 + uv::U, v);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_int(p + prim::UV + j * 8 + uv::V, v);
                        for k in 0..4u32 {
                            c.set_u8(p + prim::COL + j * 4 + k, 0x80);
                        }
                    }
                }
                b'D' => {
                    let f = c.word(p + prim::FLAGS);
                    c.set_word(p + prim::FLAGS, f | 2);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_int(p + prim::TEX, v);
                    for j in 0..4u32 {
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_int(p + prim::UV + j * 8 + uv::U, v);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_int(p + prim::UV + j * 8 + uv::V, v);
                    }
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_u8(p + prim::COL, v as u8);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_u8(p + prim::COL + 1, v as u8);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_u8(p + prim::COL + 2, v as u8);
                    c.set_u8(p + prim::COL + 3, 0x80);
                    for j in 1..4u32 {
                        for k in 0..4u32 {
                            let v = c.u8(p + prim::COL + k);
                            c.set_u8(p + prim::COL + j * 4 + k, v);
                        }
                    }
                }
                b'H' => {
                    let f = c.word(p + prim::FLAGS);
                    c.set_word(p + prim::FLAGS, f | 2);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_int(p + prim::TEX, v);
                    for j in 0..4u32 {
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_int(p + prim::UV + j * 8 + uv::U, v);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_int(p + prim::UV + j * 8 + uv::V, v);
                    }
                    for j in 0..4u32 {
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_u8(p + prim::COL + j * 4, v as u8);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_u8(p + prim::COL + j * 4 + 1, v as u8);
                        let v = rcdt_parse_get_int(c, rd);
                        c.set_u8(p + prim::COL + j * 4 + 2, v as u8);
                        c.set_u8(p + prim::COL + j * 4 + 3, 0x80);
                    }
                }
                _ => {}
            }
            p += prim::SIZE;
        }
        if rd != 0 {
            rcdt_parse_delete(c, rd);
        }
        if blk != 0 {
            rcdt_chunk_delete_c(c, blk);
        }
    });
}

pub fn rcdt_rsd_load_mat_rsd2(c: &mut Ctx, d: u32, file: u32) {
    with_stack(c, 4, |c: &mut Ctx, tp: u32| {
        let blk = call::<u32>(c, F_rcdtChunkNew, &[]);
        if call::<i32>(c, F_rcdtChunkLoadFromFile, &[blk.into(), file.into()]) == 0 {
            if blk != 0 {
                rcdt_chunk_delete_c(c, blk);
            }
            call::<()>(c, F_rcPrint, &[g_RcdtErrorFmt.into(), g_RcdtSrcFileName.into(), 436i32.into()]);
            call::<()>(c, F_rcPrint, &[g_RcdtRsdLoadMatRsd2NotFoundMsg.into()]);
            return;
        }
        let rd = call::<u32>(c, F_rcdtParseNew, &[]);
        rcdt_parse_set(c, rd, blk);
        rcdt_parse_set_mode(c, rd, 1);
        loop {
            let cur = c.word(rd + parse::CUR);
            if !(c.u8(cur) == b'@' || c.u8(cur) == b'#') {
                break;
            }
            rcdt_parse_advance_line(c, rd);
        }
        let n = rcdt_parse_get_int(c, rd);
        if n != c.int(d + rsd::NPRIM) {
            call::<()>(c, F_rcPrint, &[g_RcdtRsdAssertFmt.into(), g_RcdtRsdAssertPolygonCount.into(), g_RcdtSrcFileName.into(), 450i32.into()]);
        }
        let mut p = c.word(d + rsd::PRIM);
        for _ in 0..n {
            for _ in 0..8 {
                rcdt_parse_get_int(c, rd);
            }
            rcdt_parse_get_bin(c, rd, tp, 1);
            rcdt_parse_next_token(c, rd);
            if c.u8(tp) == b'H' {
                let v = rcdt_parse_get_int(c, rd);
                c.set_int(p + prim::TEX, v);
                for j in 0..4u32 {
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_int(p + prim::UV + j * 8 + uv::U, v);
                    let v = rcdt_parse_get_int(c, rd);
                    c.set_int(p + prim::UV + j * 8 + uv::V, v);
                }
            } else {
                c.set_int(p + prim::TEX, -1);
            }
            for j in 0..4u32 {
                let v = rcdt_parse_get_int(c, rd);
                c.set_u8(p + prim::COL + j * 4, v as u8);
                let v = rcdt_parse_get_int(c, rd);
                c.set_u8(p + prim::COL + j * 4 + 1, v as u8);
                let v = rcdt_parse_get_int(c, rd);
                c.set_u8(p + prim::COL + j * 4 + 2, v as u8);
                let v = rcdt_parse_get_int(c, rd);
                c.set_u8(p + prim::COL + j * 4 + 3, v as u8);
            }
            p += prim::SIZE;
        }
        if rd != 0 {
            rcdt_parse_delete(c, rd);
        }
        if blk != 0 {
            rcdt_chunk_delete_c(c, blk);
        }
    });
}

game! {
    F_rcdtParseDelete => rcdt_parse_delete(u32);
    F_rcdtParseInit => rcdt_parse_init(u32);
    F_rcdtParseFini => rcdt_parse_fini(u32);
    F_rcdtParseSet => rcdt_parse_set(u32, u32);
    F_rcdtParseAddSeparators => rcdt_parse_add_separators(u32, u32);
    F_rcdtParseInitSeparators => rcdt_parse_init_separators(u32);
    F_rcdtParseGetBegin => rcdt_parse_get_begin(u32) -> u32;
    F_rcdtChunkHandleGetEnd => rcdt_chunk_handle_get_end(u32) -> u32;
    F_rcdtParseIsEmpty => rcdt_parse_is_empty(u32) -> i32;
    F_rcdtParseIsEnd => rcdt_parse_is_end(u32) -> i32;
    F_rcdtParseAdvance => rcdt_parse_advance(u32, i32);
    F_rcdtParseSeekChar => rcdt_parse_seek_char(u32, i8);
    F_rcdtParseNextToken => rcdt_parse_next_token(u32);
    F_rcdtParseSkipLine => rcdt_parse_skip_line(u32);
    F_rcdtParseAdvanceLine => rcdt_parse_advance_line(u32);
    F_rcdtParseSkipBracket => rcdt_parse_skip_bracket(u32);
    F_rcdtParseSetPos => rcdt_parse_set_pos(u32, i32);
    F_rcdtParseGetOffset => rcdt_parse_get_offset(u32) -> i32;
    F_rcdtParseSkipSeparators => rcdt_parse_skip_separators(u32) -> u32;
    F_rcdtParseSkipToken => rcdt_parse_skip_token(u32) -> u32;
    F_rcdtParseFindChar => rcdt_parse_find_char(u32, i8) -> u32;
    F_rcdtParseTokenLen => rcdt_parse_token_len(u32) -> i32;
    F_rcdtParseGetLong => rcdt_parse_get_long(u32) -> i64;
    F_rcdtParseGetInt => rcdt_parse_get_int(u32) -> i32;
    F_rcdtParsePeekTextInt => rcdt_parse_peek_text_int(u32) -> i32;
    F_rcdtParseGetBinInt => rcdt_parse_get_bin_int(u32) -> i32;
    F_rcdtParseGetBinShort => rcdt_parse_get_bin_short(u32) -> i32;
    F_rcdtParseGetBinByte => rcdt_parse_get_bin_byte(u32) -> i32;
    F_rcdtParseGetText => rcdt_parse_get_text(u32, u32) -> i32;
    F_rcdtParseTokenLenText => rcdt_parse_token_len_text(u32) -> i32;
    F_rcdtParseGetBin => rcdt_parse_get_bin(u32, u32, i32);
    F_rcdtParseGetFloatBE => rcdt_parse_get_float_be(u32) -> f32;
    F_rcdtParseGetIntBEAsLong => rcdt_parse_get_int_be_as_long(u32) -> i64;
    F_rcdtParseGetIntBE => rcdt_parse_get_int_be(u32) -> u32;
    F_rcdtParseGetShortBE => rcdt_parse_get_short_be(u32) -> i32;
    F_rcdtParseGetTokenNo => rcdt_parse_get_token_no(u32, u32) -> i32;
    F_rcdtParseGetChunk => rcdt_parse_get_chunk(u32) -> u32;
    F_rcdtParseGetPos => rcdt_parse_get_pos(u32) -> u32;
    F_rcdtParseSetMode => rcdt_parse_set_mode(u32, i32);
    F_rcdtParseGetMode => rcdt_parse_get_mode(u32) -> i32;
    F_rcdtRsd2New => rcdt_rsd2_new() -> u32;
    F_rcdtRsd2Delete => rcdt_rsd2_delete(u32);
    F_rcdtRsd2Init => rcdt_rsd2_init(u32);
    F_rcdtRsd2Fini => rcdt_rsd2_fini(u32);
    F_rcdtRsdLoad => rcdt_rsd_load(u32, u32) -> i32;
    F_rcdtRsdLoad_LoadPly => rcdt_rsd_load_ply(u32, u32);
    F_rcdtRsdLoad_LoadMat => rcdt_rsd_load_mat(u32, u32);
    F_rcdtRsdLoad_LoadMatRsd => rcdt_rsd_load_mat_rsd(u32, u32);
    F_rcdtRsdLoad_LoadMatRsd2 => rcdt_rsd_load_mat_rsd2(u32, u32);
}
