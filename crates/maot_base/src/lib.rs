//! Support for the translated code of the 0x01B00000 modules.
//! A translated function `f(c, b, o)` (b = function address, o = entry word) returns the next address
//! in the low 32 bits and a flag below.
use game_abi::Ctx;

/// Jump `j`/`jal`/`jr`/`jalr`: the target may be a drawing function.
pub const DRAWING: u64 = 1 << 32;
/// Sequence without a jump (falling into the neighbouring function): no tick.
pub const WITHOUT_TICK: u64 = 1 << 33;
/// The tick requests a stop; the low 32 bits carry `$ra`.
pub const STOP: u64 = 1 << 34;
/// Address without translation: a block to interpret.
pub const UNKNOWN: u64 = 1 << 35;

/// Same call as the interpreter (one block), out of line to keep the code size down.
#[inline(never)]
pub fn tic(c: &mut Ctx, pc: u32) -> bool { c.tick_front(pc, 1) }

#[inline(never)]
pub fn stop(c: &Ctx) -> u64 { STOP | c.u32(31) as u64 }

/// Signed immediate read back from the instruction in RAM.
#[inline(never)]
pub fn imm(c: &Ctx, a: u32) -> i32 {
    let a = a as usize;
    i16::from_le_bytes([c.ram[a], c.ram[a + 1]]) as i32
}

/// Target of a `j`/`jal` read back from RAM.
#[inline(never)]
pub fn jump_value(c: &Ctx, a: u32) -> u32 {
    let a = a as usize;
    (u32::from_le_bytes([c.ram[a], c.ram[a + 1], c.ram[a + 2], c.ram[a + 3]]) & 0x03ff_ffff) << 2
}
