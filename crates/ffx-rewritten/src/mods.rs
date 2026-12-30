//! Optional helpers (the "Mods" tab of the menu), all switched off at the start. They change the rules, not the picture.
use crate::engine_hooks::original;
use crate::regs::*;
use ps2_rt::Ctx;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering::Relaxed};

/// Frequency of random battles, in percent; 0 = none. Story battles do not depend on it.
pub static ENCOUNTERS: AtomicU16 = AtomicU16::new(100);
/// Sheet of the targeted enemy, without the weapon that gives it.
pub static SENSOR: AtomicBool = AtomicBool::new(false);
/// The party members who stayed out of the battle also receive the AP.
pub static AP_FOR_ALL: AtomicBool = AtomicBool::new(false);
/// Multipliers, in percent: damage dealt by the party, resistance of the party, AP earned, strength and toughness of the enemies.
pub static DAMAGE: AtomicU16 = AtomicU16::new(100);
pub static DEFENSE: AtomicU16 = AtomicU16::new(100);
pub static AP: AtomicU16 = AtomicU16::new(100);
pub static ENEMIES: AtomicU16 = AtomicU16::new(100);
pub static ENEMY_HP: AtomicU16 = AtomicU16::new(100);

pub const MS_BATTLE_ENCOUNT_EXE: u32 = 0x001a_e658;
pub const MS_MENU_CHECK_LOOK: u32 = 0x001d_c100;
pub const MS_BTL_GET_TERM: u32 = 0x001d_c888;
pub const MS_CALC_DAMAGE_COMMAND: u32 = 0x001c_2ed8;

/// `MsBattleEncountExe(terrain, group, distance)`: the draw depends only on the distance travelled.
pub fn encounter(c: &mut Ctx) {
    match ENCOUNTERS.load(Relaxed) {
        100 => {}
        p => c.set_f(12, c.f(12) * p as f32 / 100.0),
    }
    original(c, MS_BATTLE_ENCOUNT_EXE);
}

/// `MsMenuCheckLook()`: -1 if an ally able to act has the ability. Undecipherable enemies stay so.
pub fn sensor(c: &mut Ctx) {
    if SENSOR.load(Relaxed) { return_value_value(c, u32::MAX) } else { original(c, MS_MENU_CHECK_LOOK) }
}

/// `MsBtlGetTerm()`: end of the battle; removes the AP of those who did not act, are dead or petrified.
pub fn battle_end(c: &mut Ctx) {
    // Battle rewards: present (18 bytes), active (+0x24), AP earned (+0x80, one word each).
    const GAINS: usize = 0x0031_fbf0;
    // Party: 0x94 bytes per character; bit 4 of +0x2c = has joined the group.
    const TEAM: usize = 0x0031_ea9c;
    let all_value = AP_FOR_ALL.load(Relaxed);
    let group: Vec<usize> = (0..7).filter(|i| all_value && c.ram[TEAM + 0x94 * i + 0x2c] & 0x10 != 0).collect();
    for i in &group { c.ram[GAINS + 0x24 + i] = 1; }
    original(c, MS_BTL_GET_TERM);
    // Visible on the rewards screen, so distributed by it.
    for i in group { if c.lw((GAINS + 0x80 + 4 * i) as u32) != 0 { c.ram[GAINS + i] = 1; } }
    let percent = AP.load(Relaxed) as i64;
    if percent != 100 {
        for i in 0..18 {
            // +0x38: total before the battle, +0x80: total after it.
            let (before, after) = (c.lw((GAINS + 0x38 + 4 * i) as u32) as i32 as i64, c.lw((GAINS + 0x80 + 4 * i) as u32) as i32 as i64);
            if after > before {
                let total = (before + (after - before) * percent / 100).min(999_999_999) as u32;
                c.ram[GAINS + 0x80 + 4 * i..][..4].copy_from_slice(&total.to_le_bytes());
            }
        }
    }
}

/// `MsCalcDamageCommand(source, target, command, formula, power, flags, gauge, ...)`: raw damage, before the elements, the
/// protections and the 9999 limit. Only what one side inflicts to the HP of the other changes, never the healing.
pub fn damage(c: &mut Ctx) {
    // BtlChr +0x0c: number of the fighter.
    let number = |c: &Ctx, a: usize| c.ram.get((c.u32(a) as usize & 0x1ff_ffff) + 0x0c).copied().unwrap_or(0);
    let (source, target) = (number(c, A0), number(c, A1));
    let (formula, gauge) = (c.u32(A3), c.u32(A0 + 6));
    original(c, MS_CALC_DAMAGE_COMMAND);
    let value = c.u32(V0) as i32;
    if gauge != 1 || value <= 0 || !scaled(formula) { return; }
    let percent = [DAMAGE.load(Relaxed), DEFENSE.load(Relaxed), ENEMIES.load(Relaxed), ENEMY_HP.load(Relaxed)];
    c.set32(V0, scale(value, monster(source), monster(target), percent) as u32);
}

/// `MsGetRamChrMonster`: the enemies are the fighters 20 to 27; the party and its aeons come before.
fn monster(number: u8) -> bool { (20..28).contains(&number) }

/// Shares of the HP (Demi...) keep their meaning.
fn scaled(formula: u32) -> bool { !matches!(formula, 5 | 8) }

fn scale(value: i32, from_monster: bool, to_monster: bool, [damage, defense, strength, hp]: [u16; 4]) -> i32 {
    let (up, down) = match (from_monster, to_monster) {
        (false, true) => (damage, hp),
        (true, false) => (strength, defense),
        _ => return value,
    };
    (value as i64 * up as i64 / down.max(1) as i64).clamp(1, 9_999_999) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipliers() {
        // Party on enemy, enemy on party, then two fighters of the same side.
        assert_eq!(scale(100, false, true, [300, 200, 150, 600]), 50);
        assert_eq!(scale(100, true, false, [300, 200, 150, 600]), 75);
        assert_eq!(scale(100, true, true, [300, 200, 150, 600]), 100);
        assert_eq!(scale(100, false, false, [300, 200, 150, 600]), 100);
        assert_eq!(scale(1, true, false, [100, 1000, 100, 100]), 1);
        assert!(scaled(1) && !scaled(8) && monster(20) && !monster(17));
    }
}
