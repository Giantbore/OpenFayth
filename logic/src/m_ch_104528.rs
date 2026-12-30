//! Relocation of the disc-pointer words in a ChrVmRes motion group, and creation of character name strings (tu_003).
use crate::prelude::*;

mod chr_vm_res {
    pub const SEQUENCE_COUNT: u32 = 0x8;
    pub const REC_COUNT: u32 = 0xa;
    pub const ENTRIES: u32 = 0xc;
    pub const RECS: u32 = 0x10;
}

mod chr_vm_hdr {
    pub const OFS: u32 = 0x8;
    pub const BASE: u32 = 0xc;
    pub const SIZE: u32 = 16;
}

mod chr_vm_rec {
    pub const TAB: u32 = 0x8;
    pub const ARG: u32 = 0xc;
    pub const SIZE: u32 = 16;
}

pub fn ch_rel_obj_relocate(c: &mut Ctx, o: u32, d: i32) {
    if o != 0 {
        let entries = c.word(o.wrapping_add(chr_vm_res::ENTRIES));
        c.set_word(o.wrapping_add(chr_vm_res::ENTRIES), entries.wrapping_add(d as u32));
        let recs = c.word(o.wrapping_add(chr_vm_res::RECS));
        c.set_word(o.wrapping_add(chr_vm_res::RECS), recs.wrapping_add(d as u32));

        let mut i: i32 = 0;
        while i < c.i16(o.wrapping_add(chr_vm_res::SEQUENCE_COUNT)) as i32 {
            let entries = c.word(o.wrapping_add(chr_vm_res::ENTRIES));
            let ent = entries.wrapping_add((i as u32).wrapping_mul(chr_vm_hdr::SIZE));
            let ofs = c.word(ent.wrapping_add(chr_vm_hdr::OFS));
            c.set_word(ent.wrapping_add(chr_vm_hdr::OFS), ofs.wrapping_add(d as u32));
            let base = c.word(ent.wrapping_add(chr_vm_hdr::BASE));
            c.set_word(ent.wrapping_add(chr_vm_hdr::BASE), base.wrapping_add(d as u32));
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < c.i16(o.wrapping_add(chr_vm_res::REC_COUNT)) as i32 {
            let recs = c.word(o.wrapping_add(chr_vm_res::RECS));
            let ent = recs.wrapping_add((i as u32).wrapping_mul(chr_vm_rec::SIZE));
            let tab = c.word(ent.wrapping_add(chr_vm_rec::TAB));
            c.set_word(ent.wrapping_add(chr_vm_rec::TAB), tab.wrapping_add(d as u32));
            let arg = c.word(ent.wrapping_add(chr_vm_rec::ARG));
            c.set_word(ent.wrapping_add(chr_vm_rec::ARG), arg.wrapping_add(d as u32));
            i = i.wrapping_add(1);
        }
    }
}

pub fn ch_create_chrname(c: &mut Ctx, v: i32) -> u32 {
    let k = (v >> 12) & 0xF;
    let buf = g_ChrChrNameBuf;
    let name = call::<u32>(c, F_sg_getdbname, &[k.into()]);
    let typ = call::<i32>(c, F_sg_getdbtype, &[k.into()]);
    let _: i32 = call(c, F_sprintf, &[buf.into(), g_ChrFmtNameTypeId.into(), name.into(), typ.into(), (v & 0xFFF).into()]);
    buf
}

pub fn ch_create_name(c: &mut Ctx, v: i32) -> u32 {
    let k = (v >> 12) & 0xF;
    if v == 0 {
        return g_ChrNameZeroString;
    }
    let buf = g_ChrNameBuf;
    let typ = call::<i32>(c, F_sg_getdbtype, &[k.into()]);
    let _: i32 = call(c, F_sprintf, &[buf.into(), g_ChrFmtTypeId.into(), typ.into(), (v & 0xFFF).into()]);
    buf
}

pub fn ch_create_section(c: &mut Ctx, v: i32) -> u32 {
    call::<u32>(c, F_sg_getdbname, &[((v >> 12) & 0xF).into()])
}

pub fn func_00104710(c: &mut Ctx) {
    let _ = c;
}

game! {
    F_Ch_RelObjRelocate => ch_rel_obj_relocate(u32, i32);
    F_ch_create_chrname => ch_create_chrname(i32) -> u32;
    F_ch_create_name => ch_create_name(i32) -> u32;
    F_ch_create_section => ch_create_section(i32) -> u32;
    F_func_00104710 => func_00104710();
}
