//! SG register storage: load/save a small config block in GS VRAM and read/write typed register values.

use crate::prelude::*;

mod reg_entry {
    pub const SIZE: u32 = 0x1;
    pub const OFF: u32 = 0x2;
    pub const STRIDE: u32 = 4;
}

const GS_LOAD_IMAGE_SIZE: u32 = 96;
const GS_STORE_IMAGE_SIZE: u32 = 112;

pub fn sg_reg_set_value(c: &mut Ctx, i: i32, v: i32) -> i32 {
    let entry = g_SgRegTable.wrapping_add((i as u32).wrapping_mul(reg_entry::STRIDE));
    let size = c.i8(entry + reg_entry::SIZE);
    let off = c.i16(entry + reg_entry::OFF) as i32;
    let base = g_SgRegBytes.wrapping_add(off as u32);
    match size {
        1 => {
            c.set_u8(base, v as u8);
        }
        2 => {
            c.set_u8(base, v as u8);
            c.set_u8(base.wrapping_add(1), ((v >> 8) & 0xff) as u8);
        }
        _ => {}
    }
    c.set_int(g_SgRegDirty, 1);
    1
}

pub fn sg_reg_set_string(c: &mut Ctx, idx: i32, str_ptr: u32) {
    let len: u32 = call(c, F_strlen, &[str_ptr.into()]);
    let entry = g_SgRegTable.wrapping_add((idx as u32).wrapping_mul(reg_entry::STRIDE));
    let size = c.i8(entry + reg_entry::SIZE) as i32;
    if len < (size as u32) {
        let off = c.i16(entry + reg_entry::OFF) as i32;
        let dst = g_SgRegBytes.wrapping_add(off as u32);
        call::<u32>(c, F_strcpy, &[dst.into(), str_ptr.into()]);
        c.set_int(g_SgRegDirty, 1);
    }
}

pub fn sg_reg_get_ptr(c: &mut Ctx, idx: i32) -> u32 {
    let entry = g_SgRegTable.wrapping_add((idx as u32).wrapping_mul(reg_entry::STRIDE));
    let off = c.i16(entry + reg_entry::OFF) as i32;
    g_SgRegBytes.wrapping_add(off as u32)
}

pub fn sg_reg_get_value(c: &mut Ctx, i: i32, def: i32) -> i32 {
    let entry = g_SgRegTable.wrapping_add((i as u32).wrapping_mul(reg_entry::STRIDE));
    let size = c.i8(entry + reg_entry::SIZE);
    let off = c.i16(entry + reg_entry::OFF) as i32;
    let base = g_SgRegBytes.wrapping_add(off as u32);
    match size {
        1 => c.u8(base) as i32,
        2 => {
            let lo = c.u8(base) as i32;
            let hi = c.u8(base.wrapping_add(1)) as i32;
            (hi << 8) | lo
        }
        _ => def,
    }
}

pub fn sg_reg_upload_vram(c: &mut Ctx) {
    with_stack(c, GS_LOAD_IMAGE_SIZE, |c, sp| {
        if c.u8(g_SgRegBytes) != 0x29 || c.u8(g_SgRegBytes.wrapping_add(1)) != 0xff {
            call::<i32>(c, F_bzero, &[g_SgRegBytes.into(), 0x400u32.into()]);
            c.set_u8(g_SgRegBytes, 0x29);
            c.set_u8(g_SgRegBytes.wrapping_add(1), 0xff);
        }
        call::<()>(
            c,
            F_sceGsSetDefLoadImage,
            &[
                sp.into(),
                0x2efcu32.into(),
                1i32.into(),
                0i32.into(),
                0i32.into(),
                0i32.into(),
                0x10i32.into(),
                0x10i32.into(),
            ],
        );
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsExecLoadImage, &[sp.into(), g_SgRegBytes.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    });
}

pub fn sg_load_vram_resource(c: &mut Ctx) {
    with_stack(c, GS_STORE_IMAGE_SIZE, |c, ctx_img| {
        let mut i: u32 = 0;
        let mut off: i32 = 2;
        while i < 20 {
            let entry = g_SgRegTable.wrapping_add(i.wrapping_mul(reg_entry::STRIDE));
            c.set_u16(entry + reg_entry::OFF, off as u16);
            let size = c.i8(entry + reg_entry::SIZE) as i32;
            off = off.wrapping_add(size);
            i = i.wrapping_add(1);
        }
        call::<()>(
            c,
            F_sceGsSetDefStoreImage,
            &[
                ctx_img.into(),
                0x2efcu32.into(),
                1i32.into(),
                0i32.into(),
                0i32.into(),
                0i32.into(),
                0x10i32.into(),
                0x10i32.into(),
            ],
        );
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsExecStoreImage, &[ctx_img.into(), g_SgRegBytes.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        if c.u8(g_SgRegBytes) != 0x29 || c.u8(g_SgRegBytes.wrapping_add(1)) != 0xff {
            sg_reg_upload_vram(c);
        }
    });
}

pub fn sg_reg_update(c: &mut Ctx) {
    if c.int(g_SgRegDirty) != 0 {
        c.set_int(g_SgRegFlushTimer, 30);
    }
    c.set_int(g_SgRegDirty, 0);
    let timer = c.int(g_SgRegFlushTimer);
    if timer != 0 {
        let next = timer.wrapping_sub(1);
        c.set_int(g_SgRegFlushTimer, next);
        if next == 0 {
            sg_reg_upload_vram(c);
        }
    }
}

pub fn sg_reg_store_resource9(c: &mut Ctx, a: i32) {
    sg_reg_set_value(c, 9, 1i32.wrapping_sub(a));
}

game! {
    F_Sg_RegSetValue => sg_reg_set_value(i32, i32) -> i32;
    F_Sg_RegSetString => sg_reg_set_string(i32, u32);
    F_Sg_RegGetPtr => sg_reg_get_ptr(i32) -> u32;
    F_Sg_RegGetValue => sg_reg_get_value(i32, i32) -> i32;
    F_Sg_RegUploadVram => sg_reg_upload_vram();
    F_Sg_LoadVramResource => sg_load_vram_resource();
    F_Sg_RegUpdate => sg_reg_update();
    F_Sg_RegStoreResource9 => sg_reg_store_resource9(i32);
}
