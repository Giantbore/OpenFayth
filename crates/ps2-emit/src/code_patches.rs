//! 16:9 patch table for the `ps2-emit` generator.
//!
//! Each entry of [`PATCHES`] describes one or more MIPS instructions
//! whose Rust emission must be replaced. The lines of [`PatchValue::lines_value`]
//! are added as they are to the generated code (with the base indentation
//! of an instruction), which guarantees that the generator's output stays
//! byte for byte identical to the reference `ws/fns_*` files.
//!
//! Origin of the patches: manual touch-ups of the generated files, themselves
//! taken from the PCSX2 Render-Fix / Widescreen 16:9 patch
//! (`SCES-50491_A39517AE.pnach`). Static recompilation does not allow
//! patching the RAM: the test must therefore happen in the emitted code.
//!
//! `FFX_169_PATCHES=0` disables the table (old emission), so that any
//! difference can be attributed immediately to this change.

/// PS2 address of the instruction `lui at,0x43fa` (constant 500.0 of the FOV).
pub const ADDRESS_SCALE_FOV: u32 = 0x0011_973c;

/// PS2 address of the instruction `lui at,0x4400` (constant 512.0 of the resize).
pub const ADDRESS_SCALE_ASPECT: u32 = 0x0017_6144;

/// PS2 address of the pair `lui at,0x3f4c` / `ori at,at,0xcccd` (camera factor 0.8).
pub const ADDRESS_FACTOR_CAMERA: u32 = 0x001a_5974;

/// Spacing between two MIPS instructions, in bytes.
const INSTRUCTION_STEP: u32 = 4;

/// One patch: expected machine words and Rust lines to emit instead.
#[derive(Debug, Clone, Copy)]
pub struct PatchValue {
    /// Role of the patch and origin of the patch (documentation of the table).
    pub role: &'static str,
    /// Address of the first replaced instruction.
    pub address_value: u32,
    /// Original machine words, in order, for checking at generation time.
    pub words_originals: &'static [u32],
    /// Exact Rust lines (without base indentation) replacing the instructions.
    pub lines_value: &'static [&'static str],
}

/// 16:9 replacements, sorted by PS2 address.
pub static PATCHES: &[PatchValue] = &[
    PatchValue {
        role: "FOV 500.0 -> 768.0: horizontal field of view widening.",
        address_value: ADDRESS_SCALE_FOV,
        words_originals: &[0x3c01_43fa],
        lines_value: &[
            "// FFX_169 (Render-Fix patch of PCSX2): 0x0011973C 0x3C0143FA",
            "// (500.0) -> 0x3C014440 (768.0).",
            "c.set32(1, if c.ffx_169_fix() { 0x44400000 } else { 0x43fa0000 });",
        ],
    },
    PatchValue {
        role: "Factor 512.0 -> 684.0: 16/9 scaling instead of 4/3.",
        address_value: ADDRESS_SCALE_ASPECT,
        words_originals: &[0x3c01_4400],
        lines_value: &[
            "// FFX_169 (Render-Fix patch of PCSX2): 0x00176144 0x3C014400",
            "// (512.0) -> 0x3C01442B (684.0 = 512 x (16/9)/(4/3)).",
            "c.set32(1, if c.ffx_169_fix() { 0x442b0000 } else { 0x44000000 });",
        ],
    },
    PatchValue {
        role: "Camera factor 0.8 -> 0.6 (Hor+); covers two consecutive instructions.",
        address_value: ADDRESS_FACTOR_CAMERA,
        words_originals: &[0x3c01_3f4c, 0x3421_cccd],
        lines_value: &[
            "// FFX_169 (option 16:9 « Hor+ »): camera aspect factor.",
            "// Original : lui at,0x3f4c / ori at,0xcccd -> 0x3F4CCCCD (0.8).",
            "// Patch PCSX2 « Widescreen 16:9 » (SCES-50491_A39517AE.pnach,",
            "// 0x001A5974/78) : 0x3F19999A (0.6) = 0.8 x (4/3)/(16/9).",
            "// The game code is statically recompiled: patching RAM does not",
            "// change the instruction already translated, hence this test here.",
            "if c.ffx_169() {",
            "    c.set32(1, c.ffx_169_fx().to_bits());",
            "    c.fx169_note_camera(c.ffx_169_fx());",
            "} else {",
            "    c.set32(1, 0x3f4c0000);",
            "    c.set64(1, c.u64(1) | 0xcccd);",
            "}",
        ],
    },
];

/// Role: find the patch covering an address, and the position of
/// the matching instruction in this patch.
/// Inputs: `address_value` (address of the MIPS instruction being emitted).
/// Outputs: `Some((patch_value, index))`; `index = 0` emits the replacement
/// lines, `index > 0` signals an instruction already absorbed (to skip).
/// Origin: table [`PATCHES`] above (PS2 addresses).
pub fn patch_for(address_value: u32) -> Option<(&'static PatchValue, usize)> {
    for patch_value in PATCHES {
        let Some(offset) = address_value.checked_sub(patch_value.address_value) else {
            continue;
        };
        if offset % INSTRUCTION_STEP != 0 {
            continue;
        }
        let index = (offset / INSTRUCTION_STEP) as usize;
        if index < patch_value.words_originals.len() {
            return Some((patch_value, index));
        }
    }
    None
}

/// Role: check that the machine words of the table are those of the analysis,
/// so that a change of ELF does not apply a patch next to the right place.
/// Inputs: `analysis` (analysed functions, containing the instructions).
/// Outputs: `Ok(())` if the addresses present have the expected word, otherwise an
/// error message giving the address and the word observed.
/// Origin: ELF `SCES_504.91`, checked by direct reading of the words:
/// 0x0011973C=0x3c0143fa, 0x00176144=0x3c014400,
/// 0x001A5974=0x3c013f4c, 0x001A5978=0x3421cccd.
pub fn check_words(analysis: &ps2_analyze::Analysis) -> Result<(), String> {
    for patch_value in PATCHES {
        for (index, &expected_word) in patch_value.words_originals.iter().enumerate() {
            let address_value = patch_value.address_value + INSTRUCTION_STEP * index as u32;
            let word_observe = analysis
                .functions
                .iter()
                .flat_map(|function| function.insns.iter())
                .find(|insn| insn.addr == address_value)
                .map(|insn| insn.word);
            if let Some(word_observe) = word_observe {
                if word_observe != expected_word {
                    return Err(format!(
                        "0x{address_value:08x}: expected 0x{expected_word:08x}, observed 0x{word_observe:08x} ({})",
                        patch_value.role
                    ));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_covers_four_instructions_expected() {
        assert_eq!(patch_for(ADDRESS_SCALE_FOV).map(|(_, i)| i), Some(0));
        assert_eq!(patch_for(ADDRESS_SCALE_ASPECT).map(|(_, i)| i), Some(0));
        assert_eq!(patch_for(ADDRESS_FACTOR_CAMERA).map(|(_, i)| i), Some(0));
        assert_eq!(patch_for(ADDRESS_FACTOR_CAMERA + 4).map(|(_, i)| i), Some(1));
        assert!(patch_for(ADDRESS_FACTOR_CAMERA + 8).is_none());
        assert!(patch_for(ADDRESS_FACTOR_CAMERA - 4).is_none());
    }

    #[test]
    fn lines_are_files_cells_of_reference() {
        assert!(PATCHES[0].lines_value[2].contains("0x44400000"));
        assert!(PATCHES[1].lines_value[2].contains("0x442b0000"));
        assert!(PATCHES[2].lines_value.iter().any(|l| l.contains("fx169_note_camera")));
    }
}
