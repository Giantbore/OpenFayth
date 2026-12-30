//! Kernel slot ability name accessors and event/save utility thunks.
use crate::prelude::*;

mod kernel_slot_record {
    pub const SIZE: u32 = 472;
    pub const ABILITY_IDS: u32 = 178;
}

fn kernel_slot_ability_name(c: &mut Ctx, i: i32, ability_index: u32) -> u32 {
    let rec = c.word(g_KernelSlotRecords).wrapping_add((i as i32).wrapping_mul(kernel_slot_record::SIZE as i32) as u32);
    let id = c.u16(rec + kernel_slot_record::ABILITY_IDS + ability_index * 2) as i32;
    call::<u32>(c, F_Kernel_GetAbilityName, &[id.into()])
}

pub fn kernel_slot_ability_name_158(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 83)
}

pub fn kernel_slot_ability_name_15a(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 84)
}

pub fn kernel_slot_ability_name_15c(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 85)
}

pub fn kernel_slot_ability_name_15e(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 86)
}

pub fn kernel_slot_ability_name_160(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 87)
}

pub fn kernel_slot_ability_name_162(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 88)
}

pub fn kernel_slot_ability_name_164(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 89)
}

pub fn kernel_slot_ability_name_166(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 90)
}

pub fn kernel_slot_ability_name_168(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 91)
}

pub fn kernel_slot_ability_name_16a(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 92)
}

pub fn kernel_slot_ability_name_16c(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 93)
}

pub fn kernel_slot_ability_name_16e(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 94)
}

pub fn kernel_slot_ability_name_170(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 95)
}

pub fn kernel_slot_ability_name_172(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 96)
}

pub fn kernel_slot_ability_name_174(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 97)
}

pub fn kernel_slot_ability_name_176(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 98)
}

pub fn kernel_slot_ability_name_178(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 99)
}

pub fn kernel_slot_ability_name_17a(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 100)
}

pub fn kernel_slot_ability_name_17c(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 101)
}

pub fn kernel_slot_ability_name_17e(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 102)
}

pub fn kernel_slot_ability_name_180(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 103)
}

pub fn kernel_slot_ability_name_182(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 104)
}

pub fn kernel_slot_ability_name_184(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 105)
}

pub fn kernel_slot_ability_name_186(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 106)
}

pub fn kernel_slot_ability_name_188(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 107)
}

pub fn kernel_slot_ability_name_18a(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 108)
}

pub fn kernel_slot_ability_name_18c(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 109)
}

pub fn kernel_slot_ability_name_18e(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 110)
}

pub fn kernel_slot_ability_name_190(c: &mut Ctx, i: i32) -> u32 {
    kernel_slot_ability_name(c, i, 111)
}

pub fn thunk_hdd_head_sectors(c: &mut Ctx, i: i32) -> i64 {
    call::<i64>(c, F_hdd_head_sectors, &[i.into()])
}

pub fn kernel_set_event_byte(c: &mut Ctx, i: i32, v: i32) {
    let p: u32 = call::<u32>(c, F_MsGetSaveEventFlag, &[]);
    c.set_u8(p.wrapping_add(i as u32), v as u8);
}

pub fn kernel_set_event_bit(c: &mut Ctx, i: i32, v: i32) {
    let p: u32 = call::<u32>(c, F_MsGetSaveEventFlag, &[]);
    let addr = p.wrapping_add((i / 8) as u32);
    let mask = (1u8).wrapping_shl((i & 7) as u32);
    let mut b = c.u8(addr);
    b &= !mask;
    if v != 0 {
        b |= mask;
    }
    c.set_u8(addr, b);
}

pub fn thunk_set_table_entry(c: &mut Ctx, i: i32, v: i32) {
    call::<()>(c, F_hdd_rmode_set, &[i.into(), v.into()]);
}

pub fn thunk_ms_pay_gil(c: &mut Ctx, cost: i32) {
    call::<i32>(c, F_MsPayGIL, &[cost.into()]);
}

game! {
    F_KernelSlotAbilityName_158 => kernel_slot_ability_name_158(i32) -> u32;
    F_KernelSlotAbilityName_15a => kernel_slot_ability_name_15a(i32) -> u32;
    F_KernelSlotAbilityName_15c => kernel_slot_ability_name_15c(i32) -> u32;
    F_KernelSlotAbilityName_15e => kernel_slot_ability_name_15e(i32) -> u32;
    F_KernelSlotAbilityName_160 => kernel_slot_ability_name_160(i32) -> u32;
    F_KernelSlotAbilityName_162 => kernel_slot_ability_name_162(i32) -> u32;
    F_KernelSlotAbilityName_164 => kernel_slot_ability_name_164(i32) -> u32;
    F_KernelSlotAbilityName_166 => kernel_slot_ability_name_166(i32) -> u32;
    F_KernelSlotAbilityName_168 => kernel_slot_ability_name_168(i32) -> u32;
    F_KernelSlotAbilityName_16a => kernel_slot_ability_name_16a(i32) -> u32;
    F_KernelSlotAbilityName_16c => kernel_slot_ability_name_16c(i32) -> u32;
    F_KernelSlotAbilityName_16e => kernel_slot_ability_name_16e(i32) -> u32;
    F_KernelSlotAbilityName_170 => kernel_slot_ability_name_170(i32) -> u32;
    F_KernelSlotAbilityName_172 => kernel_slot_ability_name_172(i32) -> u32;
    F_KernelSlotAbilityName_174 => kernel_slot_ability_name_174(i32) -> u32;
    F_KernelSlotAbilityName_176 => kernel_slot_ability_name_176(i32) -> u32;
    F_KernelSlotAbilityName_178 => kernel_slot_ability_name_178(i32) -> u32;
    F_KernelSlotAbilityName_17a => kernel_slot_ability_name_17a(i32) -> u32;
    F_KernelSlotAbilityName_17c => kernel_slot_ability_name_17c(i32) -> u32;
    F_KernelSlotAbilityName_17e => kernel_slot_ability_name_17e(i32) -> u32;
    F_KernelSlotAbilityName_180 => kernel_slot_ability_name_180(i32) -> u32;
    F_KernelSlotAbilityName_182 => kernel_slot_ability_name_182(i32) -> u32;
    F_KernelSlotAbilityName_184 => kernel_slot_ability_name_184(i32) -> u32;
    F_KernelSlotAbilityName_186 => kernel_slot_ability_name_186(i32) -> u32;
    F_KernelSlotAbilityName_188 => kernel_slot_ability_name_188(i32) -> u32;
    F_KernelSlotAbilityName_18a => kernel_slot_ability_name_18a(i32) -> u32;
    F_KernelSlotAbilityName_18c => kernel_slot_ability_name_18c(i32) -> u32;
    F_KernelSlotAbilityName_18e => kernel_slot_ability_name_18e(i32) -> u32;
    F_KernelSlotAbilityName_190 => kernel_slot_ability_name_190(i32) -> u32;
    F_Thunk_hdd_head_sectors => thunk_hdd_head_sectors(i32) -> i64;
    F_KernelSetEventByte => kernel_set_event_byte(i32, i32);
    F_KernelSetEventBit => kernel_set_event_bit(i32, i32);
    F_Thunk_SetTableEntry => thunk_set_table_entry(i32, i32);
    F_Thunk_MsPayGIL => thunk_ms_pay_gil(i32);
}
