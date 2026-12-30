//! Kernel save-command wrappers and slot gil-cost accessors.
use crate::prelude::*;

mod kernel_slot_record {
    pub const SIZE: u32 = 472;
    pub const GIL_COST: u32 = 404;
}

pub fn kernel_save_command_30cc(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30CCi32.into()])
}

pub fn kernel_save_command_30cd(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30CDi32.into()])
}

pub fn kernel_save_command_30ce(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30CEi32.into()])
}

pub fn kernel_save_command_30cf(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30CFi32.into()])
}

pub fn kernel_save_command_30d0(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D0i32.into()])
}

pub fn kernel_save_command_30d1(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D1i32.into()])
}

pub fn kernel_save_command_30d2(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D2i32.into()])
}

pub fn kernel_save_command_30d3(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D3i32.into()])
}

pub fn kernel_save_command_30d4(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D4i32.into()])
}

pub fn kernel_save_command_30d5(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D5i32.into()])
}

pub fn kernel_save_command_30d6(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D6i32.into()])
}

pub fn kernel_save_command_30d7(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D7i32.into()])
}

pub fn kernel_save_command_30d8(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D8i32.into()])
}

pub fn kernel_save_command_30d9(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30D9i32.into()])
}

pub fn kernel_save_command_30da(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30DAi32.into()])
}

pub fn kernel_save_command_30db(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30DBi32.into()])
}

pub fn kernel_save_command_30dc(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30DCi32.into()])
}

pub fn kernel_save_command_30dd(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30DDi32.into()])
}

pub fn kernel_save_command_30de(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30DEi32.into()])
}

pub fn kernel_save_command_30df(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30DFi32.into()])
}

pub fn kernel_save_command_30e0(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E0i32.into()])
}

pub fn kernel_save_command_30e1(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E1i32.into()])
}

pub fn kernel_save_command_30e2(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E2i32.into()])
}

pub fn kernel_save_command_30e3(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E3i32.into()])
}

pub fn kernel_save_command_30e4(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E4i32.into()])
}

pub fn kernel_save_command_30e5(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E5i32.into()])
}

pub fn kernel_save_command_30e6(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E6i32.into()])
}

pub fn kernel_save_command_30e7(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E7i32.into()])
}

pub fn kernel_save_command_30e8(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E8i32.into()])
}

pub fn kernel_save_command_30e9(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30E9i32.into()])
}

pub fn kernel_save_command_30ea(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x30EAi32.into()])
}

pub fn kernel_get_slot_gil_cost(c: &mut Ctx, i: i32) -> i32 {
    let rec = c.word(g_KernelSlotRecords).wrapping_add((i as u32).wrapping_mul(kernel_slot_record::SIZE));
    c.int(rec + kernel_slot_record::GIL_COST)
}

pub fn kernel_gil_after(c: &mut Ctx, i: i32) -> i32 {
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    let rec = c.word(g_KernelSlotRecords).wrapping_add((i as u32).wrapping_mul(kernel_slot_record::SIZE));
    let cost = c.int(rec + kernel_slot_record::GIL_COST);
    let mut v = gil.wrapping_sub(cost);
    if v < 0 {
        v = 0;
    }
    v
}

game! {
    F_KernelSaveCommand_30cc => kernel_save_command_30cc(i32) -> i32;
    F_KernelSaveCommand_30cd => kernel_save_command_30cd(i32) -> i32;
    F_KernelSaveCommand_30ce => kernel_save_command_30ce(i32) -> i32;
    F_KernelSaveCommand_30cf => kernel_save_command_30cf(i32) -> i32;
    F_KernelSaveCommand_30d0 => kernel_save_command_30d0(i32) -> i32;
    F_KernelSaveCommand_30d1 => kernel_save_command_30d1(i32) -> i32;
    F_KernelSaveCommand_30d2 => kernel_save_command_30d2(i32) -> i32;
    F_KernelSaveCommand_30d3 => kernel_save_command_30d3(i32) -> i32;
    F_KernelSaveCommand_30d4 => kernel_save_command_30d4(i32) -> i32;
    F_KernelSaveCommand_30d5 => kernel_save_command_30d5(i32) -> i32;
    F_KernelSaveCommand_30d6 => kernel_save_command_30d6(i32) -> i32;
    F_KernelSaveCommand_30d7 => kernel_save_command_30d7(i32) -> i32;
    F_KernelSaveCommand_30d8 => kernel_save_command_30d8(i32) -> i32;
    F_KernelSaveCommand_30d9 => kernel_save_command_30d9(i32) -> i32;
    F_KernelSaveCommand_30da => kernel_save_command_30da(i32) -> i32;
    F_KernelSaveCommand_30db => kernel_save_command_30db(i32) -> i32;
    F_KernelSaveCommand_30dc => kernel_save_command_30dc(i32) -> i32;
    F_KernelSaveCommand_30dd => kernel_save_command_30dd(i32) -> i32;
    F_KernelSaveCommand_30de => kernel_save_command_30de(i32) -> i32;
    F_KernelSaveCommand_30df => kernel_save_command_30df(i32) -> i32;
    F_KernelSaveCommand_30e0 => kernel_save_command_30e0(i32) -> i32;
    F_KernelSaveCommand_30e1 => kernel_save_command_30e1(i32) -> i32;
    F_KernelSaveCommand_30e2 => kernel_save_command_30e2(i32) -> i32;
    F_KernelSaveCommand_30e3 => kernel_save_command_30e3(i32) -> i32;
    F_KernelSaveCommand_30e4 => kernel_save_command_30e4(i32) -> i32;
    F_KernelSaveCommand_30e5 => kernel_save_command_30e5(i32) -> i32;
    F_KernelSaveCommand_30e6 => kernel_save_command_30e6(i32) -> i32;
    F_KernelSaveCommand_30e7 => kernel_save_command_30e7(i32) -> i32;
    F_KernelSaveCommand_30e8 => kernel_save_command_30e8(i32) -> i32;
    F_KernelSaveCommand_30e9 => kernel_save_command_30e9(i32) -> i32;
    F_KernelSaveCommand_30ea => kernel_save_command_30ea(i32) -> i32;
    F_KernelGetSlotGilCost => kernel_get_slot_gil_cost(i32) -> i32;
    F_KernelGilAfter => kernel_gil_after(i32) -> i32;
}
