//! Menu kernel: save-command ids and the accessors of the slot records (g_KernelSlotRecords).
use crate::prelude::*;

mod slot {
    pub const W14: u32 = 0x14;
    pub const B20: u32 = 0x20;
    pub const H4E: u32 = 0x4e;
    pub const H80: u32 = 0x80;
    pub const B88: u32 = 0x88;
    pub const NAME: u32 = 0x198;
    pub const SIZE: u32 = 0x1d8;
}

/// Address of the record `i` of g_KernelSlotRecords.
fn slot_addr(c: &mut Ctx, i: i32) -> u32 {
    let base = c.word(g_KernelSlotRecords);
    base.wrapping_add((i as u32).wrapping_mul(slot::SIZE))
}

pub fn kernel_save_command_3113(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3113i32.into()])
}

pub fn kernel_save_command_3114(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3114i32.into()])
}

pub fn kernel_save_command_3115(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3115i32.into()])
}

pub fn kernel_save_command_3116(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3116i32.into()])
}

pub fn kernel_save_command_3117(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3117i32.into()])
}

pub fn kernel_save_command_3118(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3118i32.into()])
}

pub fn kernel_save_command_3119(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3119i32.into()])
}

pub fn kernel_save_command_311a(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x311Ai32.into()])
}

pub fn kernel_save_command_311b(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x311Bi32.into()])
}

pub fn kernel_save_command_311c(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x311Ci32.into()])
}

/* Slot record accessors: KernelSlotRecord byte getters and text-name getters (Kernel_GetAbilityName(KernelSlotRecord.abilityIds[k])). */

pub fn kernel_save_command_311d(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x311Di32.into()])
}

pub fn kernel_save_command_311e(c: &mut Ctx, chr: i32) -> i32 {
    call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x311Ei32.into()])
}

pub fn kernel_get_slot_monster_name(c: &mut Ctx, i: i32) -> u32 {
    slot_addr(c, i) + slot::NAME
}

pub fn kernel_get_slot_word20(c: &mut Ctx, i: i32) -> i32 {
    let p = slot_addr(c, i);
    c.int(p + slot::W14)
}

pub fn kernel_get_slot_byte32(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20)
}

pub fn kernel_get_slot_byte34(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 2)
}

pub fn kernel_get_slot_byte43(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 11)
}

pub fn kernel_get_slot_byte44(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 12)
}

pub fn kernel_get_slot_byte45(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 13)
}

pub fn kernel_get_slot_byte46(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 14)
}

pub fn kernel_get_slot_byte47(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 15)
}

pub fn kernel_get_slot_byte48(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 16)
}

pub fn kernel_get_slot_byte49(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 17)
}

pub fn kernel_get_slot_byte50(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 18)
}

pub fn kernel_get_slot_byte51(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 19)
}

pub fn kernel_get_slot_byte52(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 20)
}

pub fn kernel_get_slot_byte53(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 21)
}

pub fn kernel_get_slot_byte54(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 22)
}

pub fn kernel_get_slot_byte55(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 23)
}

pub fn kernel_get_slot_byte56(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 24)
}

pub fn kernel_get_slot_byte57(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 25)
}

pub fn kernel_get_slot_byte58(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 26)
}

pub fn kernel_get_slot_byte59(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 27)
}

pub fn kernel_get_slot_byte60(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 28)
}

pub fn kernel_get_slot_byte61(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 29)
}

pub fn kernel_get_slot_byte62(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 30)
}

pub fn kernel_get_slot_byte63(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 31)
}

pub fn kernel_get_slot_byte64(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 32)
}

pub fn kernel_get_slot_byte65(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 33)
}

pub fn kernel_get_slot_byte66(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 34)
}

pub fn kernel_get_slot_byte67(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 35)
}

pub fn kernel_get_slot_byte68(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 36)
}

pub fn kernel_get_slot_byte69(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 37)
}

pub fn kernel_get_slot_byte70(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 38)
}

pub fn kernel_get_slot_byte71(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B20 + 39)
}

pub fn kernel_get_slot_half78(c: &mut Ctx, i: i32) -> u16 {
    let p = slot_addr(c, i);
    c.u16(p + slot::H4E)
}

pub fn kernel_get_slot_half128(c: &mut Ctx, i: i32) -> u16 {
    let p = slot_addr(c, i);
    c.u16(p + slot::H80)
}

pub fn kernel_get_slot_half130(c: &mut Ctx, i: i32) -> u16 {
    let p = slot_addr(c, i);
    c.u16(p + slot::H80 + 2)
}

pub fn kernel_get_slot_half132(c: &mut Ctx, i: i32) -> u16 {
    let p = slot_addr(c, i);
    c.u16(p + slot::H80 + 4)
}

pub fn kernel_get_slot_byte136(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B88)
}

pub fn kernel_get_slot_byte137(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B88 + 1)
}

pub fn kernel_get_slot_byte138(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B88 + 2)
}

pub fn kernel_get_slot_byte139(c: &mut Ctx, i: i32) -> u8 {
    let p = slot_addr(c, i);
    c.u8(p + slot::B88 + 3)
}

game! {
    F_KernelSaveCommand_3113 => kernel_save_command_3113(i32) -> i32;
    F_KernelSaveCommand_3114 => kernel_save_command_3114(i32) -> i32;
    F_KernelSaveCommand_3115 => kernel_save_command_3115(i32) -> i32;
    F_KernelSaveCommand_3116 => kernel_save_command_3116(i32) -> i32;
    F_KernelSaveCommand_3117 => kernel_save_command_3117(i32) -> i32;
    F_KernelSaveCommand_3118 => kernel_save_command_3118(i32) -> i32;
    F_KernelSaveCommand_3119 => kernel_save_command_3119(i32) -> i32;
    F_KernelSaveCommand_311a => kernel_save_command_311a(i32) -> i32;
    F_KernelSaveCommand_311b => kernel_save_command_311b(i32) -> i32;
    F_KernelSaveCommand_311c => kernel_save_command_311c(i32) -> i32;
    F_KernelSaveCommand_311d => kernel_save_command_311d(i32) -> i32;
    F_KernelSaveCommand_311e => kernel_save_command_311e(i32) -> i32;
    F_KernelGetSlotMonsterName => kernel_get_slot_monster_name(i32) -> u32;
    F_KernelGetSlotWord20 => kernel_get_slot_word20(i32) -> i32;
    F_KernelGetSlotByte32 => kernel_get_slot_byte32(i32) -> u8;
    F_KernelGetSlotByte34 => kernel_get_slot_byte34(i32) -> u8;
    F_KernelGetSlotByte43 => kernel_get_slot_byte43(i32) -> u8;
    F_KernelGetSlotByte44 => kernel_get_slot_byte44(i32) -> u8;
    F_KernelGetSlotByte45 => kernel_get_slot_byte45(i32) -> u8;
    F_KernelGetSlotByte46 => kernel_get_slot_byte46(i32) -> u8;
    F_KernelGetSlotByte47 => kernel_get_slot_byte47(i32) -> u8;
    F_KernelGetSlotByte48 => kernel_get_slot_byte48(i32) -> u8;
    F_KernelGetSlotByte49 => kernel_get_slot_byte49(i32) -> u8;
    F_KernelGetSlotByte50 => kernel_get_slot_byte50(i32) -> u8;
    F_KernelGetSlotByte51 => kernel_get_slot_byte51(i32) -> u8;
    F_KernelGetSlotByte52 => kernel_get_slot_byte52(i32) -> u8;
    F_KernelGetSlotByte53 => kernel_get_slot_byte53(i32) -> u8;
    F_KernelGetSlotByte54 => kernel_get_slot_byte54(i32) -> u8;
    F_KernelGetSlotByte55 => kernel_get_slot_byte55(i32) -> u8;
    F_KernelGetSlotByte56 => kernel_get_slot_byte56(i32) -> u8;
    F_KernelGetSlotByte57 => kernel_get_slot_byte57(i32) -> u8;
    F_KernelGetSlotByte58 => kernel_get_slot_byte58(i32) -> u8;
    F_KernelGetSlotByte59 => kernel_get_slot_byte59(i32) -> u8;
    F_KernelGetSlotByte60 => kernel_get_slot_byte60(i32) -> u8;
    F_KernelGetSlotByte61 => kernel_get_slot_byte61(i32) -> u8;
    F_KernelGetSlotByte62 => kernel_get_slot_byte62(i32) -> u8;
    F_KernelGetSlotByte63 => kernel_get_slot_byte63(i32) -> u8;
    F_KernelGetSlotByte64 => kernel_get_slot_byte64(i32) -> u8;
    F_KernelGetSlotByte65 => kernel_get_slot_byte65(i32) -> u8;
    F_KernelGetSlotByte66 => kernel_get_slot_byte66(i32) -> u8;
    F_KernelGetSlotByte67 => kernel_get_slot_byte67(i32) -> u8;
    F_KernelGetSlotByte68 => kernel_get_slot_byte68(i32) -> u8;
    F_KernelGetSlotByte69 => kernel_get_slot_byte69(i32) -> u8;
    F_KernelGetSlotByte70 => kernel_get_slot_byte70(i32) -> u8;
    F_KernelGetSlotByte71 => kernel_get_slot_byte71(i32) -> u8;
    F_KernelGetSlotHalf78 => kernel_get_slot_half78(i32) -> u16;
    F_KernelGetSlotHalf128 => kernel_get_slot_half128(i32) -> u16;
    F_KernelGetSlotHalf130 => kernel_get_slot_half130(i32) -> u16;
    F_KernelGetSlotHalf132 => kernel_get_slot_half132(i32) -> u16;
    F_KernelGetSlotByte136 => kernel_get_slot_byte136(i32) -> u8;
    F_KernelGetSlotByte137 => kernel_get_slot_byte137(i32) -> u8;
    F_KernelGetSlotByte138 => kernel_get_slot_byte138(i32) -> u8;
    F_KernelGetSlotByte139 => kernel_get_slot_byte139(i32) -> u8;
}
