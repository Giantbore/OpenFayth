//! Character cloth (capes, skirts, ribbons): length constraints between two vertices.
//!
//! A "rod" links two vertices of the cloth mesh. Each `Sg_ClothRod*` function walks a list of rods
//! and corrects the vertices so that their distance respects the wanted length. Exact translation of the recompiled version
//! (`fns_01`): same reads and writes in the same order (work block in the scratchpad included), same
//! saved registers, same VU0 registers VF4..VF6 on output, same block counts (`tick_front`).

use crate::matrices;
use crate::regs::{self, *};
use crate::{Ctx, Rewritten};
use ps2_rt::{ps2_fadd, ps2_fdiv, ps2_fmul, ps2_fsqrt, ps2_fsub, vu};

type Vector = [f32; 4];

pub static TABLE: &[Rewritten] = &[
    Rewritten { address_value: 0x0011_3ff8, name_value: "Sg_ClothRodMaxPin", f: stem_maxi_pinned },
    Rewritten { address_value: 0x0011_4120, name_value: "Sg_ClothRodMax", f: stem_maxi },
    Rewritten { address_value: 0x0011_4270, name_value: "Sg_ClothRodMinPin", f: stem_mini_pinned },
    Rewritten { address_value: 0x0011_4398, name_value: "Sg_ClothRodMin", f: stem_mini },
    Rewritten { address_value: 0x0011_44e8, name_value: "Sg_ClothRodFixPin", f: fixed_stem_pinned },
    Rewritten { address_value: 0x0011_4600, name_value: "Sg_ClothRodFix", f: fixed_stem },
    Rewritten { address_value: 0x0011_4ba0, name_value: "Sg_ClothStep", f: cloth_step },
];

/// Game work block (distance between the two vertices), at the start of the scratchpad.
const GAP_SCRATCHPAD: u32 = 0x7000_0000;
/// `sqrtf` of the game's C library, called only if the FPU square root is not equal to itself.
const SQRTF: u32 = 0x002e_9708;

/// Fields of a rod (12 bytes): indices of vertices A and B, wanted length, threshold on the squared distance.
const STEM_VERTEX_A: u32 = 0;
const STEM_VERTEX_B: u32 = 2;
const STEM_LENGTH: u32 = 4;
const STEM_THRESHOLD_SQUARE: u32 = 8;
const STEM_SIZE: u32 = 12;

/// Correction condition of a rod.
#[derive(Clone, Copy, PartialEq)]
enum Limit {
    /// Correct if the distance exceeds the maximum.
    Maximum,
    /// Correct if the distance is under the minimum.
    Minimum,
    /// Forced length: always correct.
    Fixed,
}

/// One of the six variants: condition, vertices moved and addresses of the original blocks (block counts).
#[derive(Clone, Copy)]
struct Variant {
    limit_value: Limit,
    /// True: A is pinned, only B moves. False: A and B each cover half the way.
    pin: bool,
    input: u32,
    loop_value: u32,
    correction: u32,
    /// End of turn (absent from the fixed-length variants).
    next_here: u32,
    output: u32,
}

/// xyz of `computation`, w of `guard_value` (VU0 instruction with xyz destination mask).
#[inline(always)]
fn xyz(computation: Vector, guard_value: Vector) -> Vector {
    [computation[0], computation[1], computation[2], guard_value[3]]
}

/// Role: applies one constraint variant to `a1` rods.
/// Inputs: a0 = rods, a1 = number of rods, a2 = vertices (16 bytes each).
/// Outputs: corrected vertices, last distance in scratchpad; v0 = VF5 of the last turn (squared distance in x).
/// Origin: 0x00113ff8, 0x00114120, 0x00114270, 0x00114398, 0x001144e8, 0x00114600.
#[inline(always)]
fn stems(c: &mut Ctx, shape: Variant) {
    let Variant { limit_value, pin, .. } = shape;
    c.entry_pc = ps2_rt::OptAddr::None;
    if !c.tick_front(shape.input, 1) {
        return return_value(c);
    }

    // Original registers: rod pointer and the two vertices (order differs depending on the variant).
    let (r_stem, r_a, r_b) = if pin { (16, 18, 17) } else { (18, 16, 17) };
    let frame_value: u32 = if pin { 0x80 } else { 0x90 };

    c.set32(SP, c.u32(SP).wrapping_sub(frame_value));
    let sp = c.u32(SP);
    for (offset, reg) in [(0x50, 21), (0x40, 20), (0x30, 19), (0x20, 18), (0x10, 17), (0x00, 16), (0x70, RA), (0x60, 22)] {
        c.wd(sp.wrapping_add(offset), c.u64(reg));
    }
    let (count_data, stems, vertices) = (c.u32(A1), c.u64(A0), c.u64(A2));
    let empty_value = c.u64(A1) == 0;
    c.set64(21, vertices);
    c.set32(20, count_data.wrapping_sub(1));
    c.set32(19, GAP_SCRATCHPAD);
    c.set64(r_stem, stems);
    if !pin {
        c.swc1(20, sp.wrapping_add(0x80));
    }

    // Blocks executed since the last control point.
    let mut blocks = 0;
    if !empty_value {
        blocks = 1;
        if !pin {
            c.set32(AT, 0.5f32.to_bits());
            c.set_fbits(20, 0.5f32.to_bits());
        }
        c.set32(22, u32::MAX);
        loop {
            if !c.tick_front(shape.loop_value, blocks + 1) {
                return return_value(c);
            }
            blocks = 0;

            let stem = c.u32(r_stem);
            let index_a = c.lh(stem.wrapping_add(STEM_VERTEX_A));
            let index_b = c.lh(stem.wrapping_add(STEM_VERTEX_B));
            c.set32(2, index_a << 4);
            c.set32(3, index_b << 4);
            c.set32(r_a, c.u32(21).wrapping_add(index_a << 4));
            c.set32(r_b, c.u32(21).wrapping_add(index_b << 4));
            let (a, b) = (c.u32(r_a), c.u32(r_b));

            // distance = B - A, then squared norm (w of the work block = w of VF6, unchanged).
            c.lqc2(4, b);
            c.lqc2(5, a);
            c.vf[6] = xyz(vu::sub(c.vf[4], c.vf[5]), c.vf[6]);
            c.sqc2(6, GAP_SCRATCHPAD);
            c.lqc2(4, GAP_SCRATCHPAD);
            c.lqc2(5, GAP_SCRATCHPAD);
            c.vf[5] = xyz(vu::mul(c.vf[4], c.vf[5]), c.vf[5]);
            c.vf[5][0] = ps2_fadd(c.vf[5][0], c.vf[5][1]);
            c.vf[5][0] = ps2_fadd(c.vf[5][0], c.vf[5][2]);
            c.set128(2, c.vf_bits(5));
            c.set_fbits(12, c.u32(2));

            let outside_limit = match limit_value {
                Limit::Fixed => true,
                Limit::Maximum => {
                    c.lwc1(0, stem.wrapping_add(STEM_THRESHOLD_SQUARE));
                    c.fcmp_s(0x34, 0, 12)
                }
                Limit::Minimum => {
                    c.lwc1(0, stem.wrapping_add(STEM_THRESHOLD_SQUARE));
                    c.fcmp_s(0x34, 12, 0)
                }
            };

            if outside_limit {
                if limit_value != Limit::Fixed {
                    blocks = 1;
                }
                let root_value = ps2_fsqrt(c.f(12));
                c.set_f(1, root_value);
                if !c.fcmp_s(0x32, 1, 1) {
                    c.set32(RA, shape.correction.wrapping_sub(8));
                    regs::call(c, SQRTF);
                    c.fmov_s(1, 0);
                    // Resume after the call: the block count restarts from zero.
                    blocks = 1;
                }
                c.lwc1(0, c.u32(r_stem).wrapping_add(STEM_LENGTH));
                if !c.tick_front(shape.correction, blocks + 1) {
                    return return_value(c);
                }
                blocks = 0;

                // factor = length / d (pinned: new distance) or ((d - length) / d) / 2 (each one's displacement).
                let (d, length_value) = (c.f(1), c.f(0));
                let factor = if pin {
                    ps2_fdiv(length_value, d)
                } else {
                    ps2_fmul(ps2_fdiv(ps2_fsub(d, length_value), d), c.f(20))
                };
                c.set_f(0, factor);
                c.lqc2(4, GAP_SCRATCHPAD);
                c.set32(T0, factor.to_bits());
                c.set_vf_bits(5, c.vec(T0));
                c.vf[6] = xyz(vu::mul(c.vf[4], [c.vf[5][0]; 4]), c.vf[6]);
                c.sqc2(6, GAP_SCRATCHPAD);

                let (a, b) = (c.u32(r_a), c.u32(r_b));
                if pin {
                    // B = A + gap
                    c.lqc2(4, a);
                    c.lqc2(5, GAP_SCRATCHPAD);
                    c.vf[6] = xyz(vu::add(c.vf[4], c.vf[5]), c.vf[6]);
                    c.sqc2(6, b);
                } else {
                    // A += gap, B -= gap
                    c.lqc2(4, a);
                    c.lqc2(5, GAP_SCRATCHPAD);
                    c.vf[6] = xyz(vu::add(c.vf[4], c.vf[5]), c.vf[6]);
                    c.sqc2(6, a);
                    c.lqc2(4, b);
                    c.lqc2(5, GAP_SCRATCHPAD);
                    c.vf[6] = xyz(vu::sub(c.vf[4], c.vf[5]), c.vf[6]);
                    c.sqc2(6, b);
                }
            }

            c.set32(20, c.u32(20).wrapping_sub(1));
            let again = c.u64(20) != c.u64(22);
            // The fixed-length variants have no control point at the end of the turn.
            if limit_value != Limit::Fixed {
                if !c.tick_front(shape.next_here, blocks + 1) {
                    return return_value(c);
                }
                blocks = 0;
            }
            c.set32(r_stem, c.u32(r_stem).wrapping_add(STEM_SIZE));
            if !again {
                break;
            }
        }
    }

    if !c.tick_front(shape.output, blocks + 1) {
        return return_value(c);
    }
    let sp = c.u32(SP);
    for (offset, reg) in [(0x70, RA), (0x60, 22), (0x50, 21), (0x40, 20), (0x30, 19), (0x20, 18), (0x10, 17), (0x00, 16)] {
        c.set64(reg, c.ld(sp.wrapping_add(offset)));
    }
    if !pin {
        c.lwc1(20, sp.wrapping_add(0x80));
    }
    c.set32(SP, sp.wrapping_add(frame_value));
    return_value(c)
}

/// `Sg_ClothRodMaxPin(rods, n, vertices)`: brings B back to the wanted length if the distance exceeds the maximum.
fn stem_maxi_pinned(c: &mut Ctx) {
    stems(c, Variant { limit_value: Limit::Maximum, pin: true, input: 0x0011_3ff8, loop_value: 0x0011_4038, correction: 0x0011_40bc, next_here: 0x0011_40f0, output: 0x0011_40f8 })
}

/// `Sg_ClothRodMax(rods, n, vertices)`: brings A and B closer if the distance exceeds the maximum.
fn stem_maxi(c: &mut Ctx) {
    stems(c, Variant { limit_value: Limit::Maximum, pin: false, input: 0x0011_4120, loop_value: 0x0011_4168, correction: 0x0011_41ec, next_here: 0x0011_4238, output: 0x0011_4240 })
}

/// `Sg_ClothRodMinPin(rods, n, vertices)`: pushes B away if the distance is under the minimum.
fn stem_mini_pinned(c: &mut Ctx) {
    stems(c, Variant { limit_value: Limit::Minimum, pin: true, input: 0x0011_4270, loop_value: 0x0011_42b0, correction: 0x0011_4334, next_here: 0x0011_4368, output: 0x0011_4370 })
}

/// `Sg_ClothRodMin(rods, n, vertices)`: pushes A and B apart if the distance is under the minimum.
fn stem_mini(c: &mut Ctx) {
    stems(c, Variant { limit_value: Limit::Minimum, pin: false, input: 0x0011_4398, loop_value: 0x0011_43e0, correction: 0x0011_4464, next_here: 0x0011_44b0, output: 0x0011_44b8 })
}

/// `Sg_ClothRodFixPin(rods, n, vertices)`: places B at the wanted length from A.
fn fixed_stem_pinned(c: &mut Ctx) {
    stems(c, Variant { limit_value: Limit::Fixed, pin: true, input: 0x0011_44e8, loop_value: 0x0011_4528, correction: 0x0011_4598, next_here: 0, output: 0x0011_45d4 })
}

/// `Sg_ClothRodFix(rods, n, vertices)`: imposes the length by moving A and B.
fn fixed_stem(c: &mut Ctx) {
    stems(c, Variant { limit_value: Limit::Fixed, pin: false, input: 0x0011_4600, loop_value: 0x0011_4648, correction: 0x0011_46b8, next_here: 0, output: 0x0011_470c })
}

// ======================================================================== Sg_ClothStep
//
// One simulation step of a character's cloth (0x00114ba0). For each cloth piece: the carrier matrix and its
// inverse, movement since the previous frame (teleport beyond a threshold), sphere / capsule / plane
// collisions, then for each sheet: wind, pinned vertices, free vertices, rods, collisions and velocities.
//
// Fidelity: the values kept in memory by the original are re-read from memory (stack included) in the same order;
// the original's saved registers (s0..s8, f20..f28) are here Rust variables, restored from the stack at the
// end as in it; each control point (`tick_front`) receives the same number of blocks.

/// Character: fields read or written.
const CHR_FLAGS: u32 = 0x1a0;
const CHR_MATRIX: u32 = 0x1f0;
const CHR_MATRIX_CARRIER: u32 = 0x230;
const CHR_AXIS_CARRIER: u32 = 0x80;
const CHR_PIECES: u32 = 0x1c8;
const CHR_HEADER_CLOTH: u32 = 0x1cc;
const CHR_PARAMETERS: u32 = 0x1d0;
const CHR_OS: u32 = 0x320;
const CHR_SPHERES_WORLD: u32 = 0x324;
const CHR_FRAME_OF_REFERENCE_A: u32 = 0x690;
const CHR_FRAME_OF_REFERENCE_B: u32 = 0x6a0;
const CHR_MODE: u32 = 0x738;
const CHR_WIND: u32 = 0x810;
const CHR_BRAKE_AIR: u32 = 0x820;
const CHR_TRAIL: u32 = 0x824;
const CHR_FLAGS_CLOTH: u32 = 0x828;
const CHR_VERTICAL_WIND: u32 = 0x82c;
const CHR_REQUEST: u32 = 0x81c;
const CHR_STEP_A_WHITE: u32 = 0x81e;
/// Bone: 0x140 bytes, world matrix at +0x90.
const OS_SIZE: u32 = 0x140;
const OS_MATRIX: u32 = 0x90;
/// Global wind (three floats).
const GLOBAL_WIND: u32 = 0x0057_f634;
/// Jump table of the six rod types (.rodata).
const TABLE_TYPES_STEMS: u32 = 0x0056_99d0;

/// Constants relative to gp.
const GP_SPEED_MINI: u32 = 0xffff_8280;
const GP_THRESHOLDS_TELEPORTATION: [u32; 4] = [0xffff_8284, 0xffff_8288, 0xffff_828c, 0xffff_8290];
const GP_DISTANCE_REFERENCE: u32 = 0xffff_8294;
const GP_BOUNCE_PLAN: u32 = 0xffff_8298;
const GP_BOUNCE_FLOOR_HOOK: u32 = 0xffff_829c;
const GP_BOUNCE_FREE_FLOOR: u32 = 0xffff_82a0;

/// Game functions called (not rewritten).
const SG_DIRECTION_WIND: u32 = 0x0012_01b0;
const TEST_TIME_STOP: u32 = 0x001a_eb80;
const SCE_VU0_TRANSPOSE: u32 = 0x002d_cf00;
const SCE_VU0_INVERSE: u32 = 0x002d_cf48;
const APPLY_3X3: u32 = 0x0011_49f8;
const RAND: u32 = 0x002e_fd78;

/// Zones of the stack frame (offsets from sp).
const P_INVERSE: u32 = 0x000; // inverse of the piece's matrix
const P_MATRIX_PIECE: u32 = 0x040; // carrier x bone of the piece
const P_ORIGIN: u32 = 0x070; // translation of this matrix
const P_MATRIX_WORK: u32 = 0x080; // carrier x bone of a sphere or of an attachment point
const P_INVERSE_OS: u32 = 0x0c0;
const P_WIND: u32 = 0x100;
const P_WIND_WORLD: u32 = 0x120;
const P_DISPLACEMENT: u32 = 0x150;
const P_POINT_WORLD: u32 = 0x160;
const P_POINT_FLOOR: u32 = 0x170;
const P_NORMAL_FLOOR: u32 = 0x180;
const P_GAP_CAPSULE: u32 = 0x1d0;
const P_PIECE: u32 = 0x1e0;
const P_INFO: u32 = 0x1e4;
const P_REPETITIONS: u32 = 0x1e8;
const P_DAMPEN_SHEETS: u32 = 0x1ec;
const P_WIND_CUT: u32 = 0x1f0;
const P_COUNT_HOOKS: u32 = 0x1f4;
const P_ACTIVE_FLOOR: u32 = 0x1f8;
const P_PTR_WIND: u32 = 0x1fc;
const P_PIECE_NEXT: u32 = 0x200;
const P_NEXT_SHEET: u32 = 0x204;
const P_PTR_INVERSE_OS: u32 = 0x208;
const P_SAVE_T: [u32; 3] = [0x210, 0x220, 0x230];
/// Saved registers: (offset, register).
const SAVED: [(u32, usize); 10] = [(0x2b0, 23), (0x2d0, RA), (0x2c0, 30), (0x2a0, 22), (0x290, 21), (0x280, 20), (0x270, 19), (0x260, 18), (0x250, 17), (0x240, 16)];
const FLOATS_SAVED: [(u32, usize); 9] = [(0x320, 28), (0x318, 27), (0x310, 26), (0x308, 25), (0x300, 24), (0x2f8, 23), (0x2f0, 22), (0x2e8, 21), (0x2e0, 20)];
const FRAME: u32 = 0x330;

#[inline(always)]
fn lf(c: &Ctx, a: u32) -> f32 {
    f32::from_bits(c.lw(a))
}

#[inline(always)]
fn sf(c: &mut Ctx, a: u32, v: f32) {
    c.ww(a, v.to_bits())
}

/// `c.lt.s a, b` (updates fcr31 as the original does).
#[inline(always)]
fn lower_value(c: &mut Ctx, a: f32, b: f32) -> bool {
    c.set_f(0, a);
    c.set_f(1, b);
    c.fcmp_s(0x34, 0, 1)
}

/// `c.eq.s a, b`.
#[inline(always)]
fn equal(c: &mut Ctx, a: f32, b: f32) -> bool {
    c.set_f(0, a);
    c.set_f(1, b);
    c.fcmp_s(0x32, 0, 1)
}

/// Squared xyz norm of (`a` . `b`): leaves VF5 and v0 as the original does.
#[inline(always)]
fn product_scalar(c: &mut Ctx, a: u32, b: u32) -> f32 {
    c.lqc2(4, a);
    c.lqc2(5, b);
    c.vf[5] = xyz(vu::mul(c.vf[4], c.vf[5]), c.vf[5]);
    c.vf[5][0] = ps2_fadd(c.vf[5][0], c.vf[5][1]);
    c.vf[5][0] = ps2_fadd(c.vf[5][0], c.vf[5][2]);
    c.set128(2, c.vf_bits(5));
    c.vf[5][0]
}

/// output.xyz = a - b (w = VF6.w unchanged).
#[inline(always)]
fn subtract(c: &mut Ctx, output: u32, a: u32, b: u32) {
    c.lqc2(4, a);
    c.lqc2(5, b);
    c.vf[6] = xyz(vu::sub(c.vf[4], c.vf[5]), c.vf[6]);
    c.sqc2(6, output);
}

/// output.xyz = a + b (w = VF6.w unchanged).
#[inline(always)]
fn add_value(c: &mut Ctx, output: u32, a: u32, b: u32) {
    c.lqc2(4, a);
    c.lqc2(5, b);
    c.vf[6] = xyz(vu::add(c.vf[4], c.vf[5]), c.vf[6]);
    c.sqc2(6, output);
}

/// output.xyz = v * factor (the factor goes through t0 and VF5.x).
#[inline(always)]
fn multiply(c: &mut Ctx, output: u32, v: u32, factor: f32) {
    c.lqc2(4, v);
    c.set32(T0, factor.to_bits());
    c.set_vf_bits(5, c.vec(T0));
    c.vf[6] = xyz(vu::mul(c.vf[4], [c.vf[5][0]; 4]), c.vf[6]);
    c.sqc2(6, output);
}

/// Direct call of a rewritten function, with its arguments (like `jal`).
fn native_call(c: &mut Ctx, f: fn(&mut Ctx), return_value_address: u32) {
    c.set32(RA, return_value_address);
    let jump_value = c.jump.take();
    f(c);
    c.jump = jump_value;
}

/// Count of blocks since the last control point.
struct Rhythm {
    blocks: u32,
}

impl Rhythm {
    /// Entry into a block without a control point.
    #[inline(always)]
    fn block_value(&mut self) {
        self.blocks += 1;
    }

    /// Control point at the start of block `pc`. `None`: the budget is used up, abort.
    #[inline(always)]
    fn point(&mut self, c: &mut Ctx, pc: u32) -> Option<()> {
        let n = self.blocks + 1;
        self.blocks = 0;
        c.tick_front(pc, n).then_some(())
    }
}

/// State of a step: frame, character and quantities common to all pieces.
struct Step {
    r: Rhythm,
    sp: u32,
    chr: u32,
    /// Scale of the character (f22) and its square (f20).
    scale_value: f32,
    scale2: f32,
    /// Gravity of the step (f23).
    gravity: f32,
    /// Teleport threshold (f24).
    threshold: f32,
    /// Drag (f25), wind strength (f26), air brake (f27), frozen step (f28).
    trail: f32,
    wind: f32,
    brake: f32,
    freeze: f32,
}

impl Step {
    /// Call of a game function not rewritten; resume at `return_value`, block count reset to zero.
    fn call(&mut self, c: &mut Ctx, address_value: u32, args: &[u32], return_value_address: u32) {
        for (i, &v) in args.iter().enumerate() {
            c.set32(A0 + i, v);
        }
        c.set32(RA, return_value_address);
        regs::call(c, address_value);
        self.r.blocks = 0;
    }

    /// Native `sceVu0MulMatrix` / `sceVu0ApplyMatrix`. The original leaves the third row of `matrix`
    /// in VF6, whose w ends up in the following xyz writes: we reproduce it.
    fn matrix(&mut self, c: &mut Ctx, f: fn(&mut Ctx), output: u32, matrix: u32, operand: u32, return_value_address: u32) {
        c.lqc2(6, matrix.wrapping_add(0x20));
        c.set32(A0, output);
        c.set32(A1, matrix);
        c.set32(A2, operand);
        native_call(c, f, return_value_address);
        self.r.blocks = 0;
    }

    /// World matrix of bone `os` of the character.
    fn os_matrix(&self, c: &Ctx, os: u32) -> u32 {
        c.lw(self.chr + CHR_OS).wrapping_add(os.wrapping_mul(OS_SIZE)).wrapping_add(OS_MATRIX)
    }

    /// Restores the saved registers and frees the frame (0x00115da0).
    fn epilogue(&mut self, c: &mut Ctx) -> Option<()> {
        self.r.point(c, 0x0011_5da0)?;
        let sp = self.sp;
        for &(offset, reg) in SAVED.iter().filter(|s| s.1 != RA && s.1 != 30) {
            c.set64(reg, c.ld(sp.wrapping_add(offset)));
        }
        for &(offset, reg) in &FLOATS_SAVED {
            c.lwc1(reg, sp.wrapping_add(offset));
        }
        c.set32(SP, sp.wrapping_add(FRAME));
        Some(())
    }
}

/// `Sg_ClothStep(chr)`.
fn cloth_step(c: &mut Ctx) {
    c.entry_pc = ps2_rt::OptAddr::None;
    // Failure of a control point: control is handed back as the original does (current `jr ra`).
    let _ = step(c);
    return_value(c)
}

fn step(c: &mut Ctx) -> Option<()> {
    let mut r = Rhythm { blocks: 0 };
    r.point(c, 0x0011_4ba0)?;
    c.set32(SP, c.u32(SP).wrapping_sub(FRAME));
    let sp = c.u32(SP);
    let chr = c.u32(A0);
    for &(offset, reg) in &SAVED {
        c.wd(sp.wrapping_add(offset), c.u64(reg));
    }
    for &(offset, reg) in &FLOATS_SAVED {
        c.swc1(reg, sp.wrapping_add(offset));
    }
    let mut p = Step { r, sp, chr, scale_value: 0.0, scale2: 0.0, gravity: 0.0, threshold: 0.0, trail: 0.0, wind: 0.0, brake: 0.0, freeze: 0.0 };

    // Bits 21 and 22 of the flags: cloth present and active.
    let flags_value = c.ld(chr.wrapping_add(CHR_FLAGS));
    c.set64(A1, flags_value);
    let present = (flags_value >> 21) & 1;
    c.set64(V0, present);
    c.set64(RA, c.ld(sp + 0x2d0));
    if present == 0 {
        p.r.point(c, 0x0011_5d9c)?;
        c.set64(30, c.ld(sp + 0x2c0));
        return p.epilogue(c);
    }
    p.r.block_value();
    let active_value = (flags_value >> 22) & 1;
    c.set64(V0, active_value);
    if active_value == 0 {
        c.set64(30, c.ld(sp + 0x2c0));
        return p.epilogue(c);
    }

    p.preparer(c, flags_value)?;
    p.pieces(c)?;

    // 0x00115d80: white-step request consumed, bit 23 of the flags cleared.
    p.r.block_value();
    let flags_value = c.ld(chr.wrapping_add(CHR_FLAGS));
    c.wh(chr.wrapping_add(CHR_REQUEST), 0);
    let flags_value = flags_value & !(1u64 << 23);
    c.set64(V0, flags_value);
    c.wd(chr.wrapping_add(CHR_FLAGS), flags_value);
    c.set64(RA, c.ld(sp + 0x2d0));
    p.r.point(c, 0x0011_5d9c)?;
    c.set64(30, c.ld(sp + 0x2c0));
    p.epilogue(c)
}

impl Step {
    /// Wind, gravity, thresholds and ground normal, common to all pieces (0x00114c20 to 0x00114f1c).
    fn preparer(&mut self, c: &mut Ctx, flags_value: u64) -> Option<()> {
        let (sp, chr) = (self.sp, self.chr);
        self.r.block_value();
        let mut state_value = c.ld(chr + CHR_FLAGS_CLOTH);
        self.scale_value = lf(c, c.lw(chr + CHR_PARAMETERS).wrapping_add(0x3c));
        if (state_value >> 35) & 1 != 0 {
            self.r.block_value();
            state_value &= !(1u64 << 34);
            c.wd(chr + CHR_FLAGS_CLOTH, state_value);
        }
        self.r.point(c, 0x0011_4c58)?;
        c.ww(sp + P_ACTIVE_FLOOR, ((state_value >> 35) & 1) as u32);

        // Wind: specific to the character (bit 33 of the flags) or global.
        if (flags_value >> 33) & 1 != 0 {
            self.r.block_value();
            let force = lf(c, chr + CHR_WIND + 8);
            let h = lf(c, chr + CHR_WIND);
            let v = lf(c, chr + CHR_WIND + 4);
            c.set_f(12, h);
            c.set_f(13, v);
            self.wind = ps2_fmul(force, self.scale_value);
            self.call(c, SG_DIRECTION_WIND, &[sp + P_WIND_WORLD], 0x0011_4c88);
            self.r.block_value();
        } else {
            self.r.point(c, 0x0011_4c90)?;
            let force = lf(c, GLOBAL_WIND);
            let h = lf(c, GLOBAL_WIND + 4);
            let v = lf(c, GLOBAL_WIND + 8);
            c.set_f(12, h);
            c.set_f(13, v);
            self.wind = ps2_fmul(force, self.scale_value);
            self.call(c, SG_DIRECTION_WIND, &[sp + P_WIND_WORLD], 0x0011_4cb4);
            self.r.block_value();
        }

        // Movement of the character's frame since the previous frame.
        self.r.point(c, 0x0011_4cb8)?;
        self.brake = lf(c, chr + CHR_BRAKE_AIR);
        c.ww(sp + P_PTR_WIND, sp + P_WIND);
        self.trail = lf(c, chr + CHR_TRAIL);
        let gap = c.lw(sp + P_PTR_WIND);
        subtract(c, gap, chr + CHR_FRAME_OF_REFERENCE_A, chr + CHR_FRAME_OF_REFERENCE_B);
        let top_value = lf(c, chr + 0x14);
        let bottom = lf(c, chr + 0x24);
        self.gravity = ps2_fsub(top_value, bottom);
        let d2 = product_scalar(c, gap, gap);
        let mut speed = ps2_fsqrt(d2);
        if !equal(c, speed, speed) {
            self.r.block_value();
            let d2 = product_scalar(c, gap, gap);
            c.set_f(12, d2);
            self.call(c, SQRTF, &[], 0x0011_4d44);
            speed = c.f(0);
        }
        self.r.point(c, 0x0011_4d44)?;
        self.freeze = 0.0;
        self.call(c, TEST_TIME_STOP, &[gap], 0x0011_4d50);
        self.r.block_value();

        if c.u32(V0) != 0 {
            // Time stopped: neither velocity nor (most often) gravity.
            self.r.block_value();
            state_value = c.ld(chr + CHR_FLAGS_CLOTH) & !(1u64 << 34);
            let model = c.lhu(chr);
            speed = self.freeze;
            self.threshold = 17.0;
            c.wd(chr + CHR_FLAGS_CLOTH, state_value);
            self.gravity = self.freeze;
            if model == 3 {
                self.r.block_value();
                let mode = c.lw(chr + CHR_MODE).wrapping_add(0xfffc_ef50);
                if (mode as i32 as i64 as u64) < 2 {
                    self.r.block_value();
                    self.trail = self.gravity;
                    self.brake = self.gravity;
                    self.r.point(c, 0x0011_4db8)?;
                    // The original reads the low word of the flags as a float.
                    c.lwc1(1, chr + CHR_FLAGS_CLOTH);
                    self.r.point(c, 0x0011_4dbc)?;
                } else {
                    c.lwc1(1, chr + CHR_FLAGS_CLOTH);
                    self.r.point(c, 0x0011_4dbc)?;
                }
            } else {
                self.r.point(c, 0x0011_4db8)?;
                c.lwc1(1, chr + CHR_FLAGS_CLOTH);
                self.r.point(c, 0x0011_4dbc)?;
            }
            let bottom_flags = c.f(1);
            if !equal(c, bottom_flags, 0.0) {
                self.freeze = bottom_flags;
                self.r.point(c, 0x0011_4e38)?;
                state_value = c.ld(chr + CHR_FLAGS_CLOTH);
                self.r.point(c, 0x0011_4e3c)?;
            } else {
                self.r.block_value();
                state_value = c.ld(chr + CHR_FLAGS_CLOTH);
                self.r.point(c, 0x0011_4e3c)?;
            }
            self.scale2 = ps2_fmul(self.scale_value, self.scale_value);
        } else {
            self.r.point(c, 0x0011_4dd8)?;
            let mini = lf(c, c.u32(GP).wrapping_add(GP_SPEED_MINI));
            let fast = lower_value(c, mini, speed);
            if !fast {
                self.r.block_value();
            }
            self.r.point(c, 0x0011_4df0)?;
            state_value = c.ld(chr + CHR_FLAGS_CLOTH);
            // Teleport threshold depending on the speed and bit 33 of the state.
            if fast {
                self.r.block_value();
                self.threshold = lf(c, c.u32(GP).wrapping_add(GP_THRESHOLDS_TELEPORTATION[0]));
                self.scale2 = ps2_fmul(self.scale_value, self.scale_value);
                if (state_value >> 33) & 1 != 0 {
                    self.r.block_value();
                    self.threshold = lf(c, c.u32(GP).wrapping_add(GP_THRESHOLDS_TELEPORTATION[1]));
                }
            } else {
                self.r.point(c, 0x0011_4e18)?;
                self.threshold = lf(c, c.u32(GP).wrapping_add(GP_THRESHOLDS_TELEPORTATION[2]));
                self.scale2 = ps2_fmul(self.scale_value, self.scale_value);
                if (state_value >> 33) & 1 != 0 {
                    self.r.block_value();
                    self.threshold = lf(c, c.u32(GP).wrapping_add(GP_THRESHOLDS_TELEPORTATION[3]));
                }
            }
        }

        // Teleport requested or detected: white repetitions.
        self.r.point(c, 0x0011_4e40)?;
        let state_value = state_value & !(1u64 << 33);
        let request_value = c.lh(chr + CHR_REQUEST);
        c.wd(chr + CHR_FLAGS_CLOTH, state_value);
        c.ww(sp + P_REPETITIONS, 0);
        self.gravity = ps2_fmul(self.gravity, self.scale2);
        c.ww(sp + P_WIND_CUT, 0);
        // Request from the game, movement too fast or bit 34: we restart with white steps.
        let mut a_white = None;
        if request_value != 0 {
            self.r.point(c, 0x0011_4e90)?;
            a_white = Some(c.lh(chr + CHR_STEP_A_WHITE));
        } else {
            self.r.block_value();
            if lower_value(c, self.threshold, speed) {
                a_white = Some(c.lh(chr + CHR_STEP_A_WHITE));
            } else {
                self.r.block_value();
                if (state_value >> 34) & 1 != 0 {
                    self.r.point(c, 0x0011_4e90)?;
                    a_white = Some(c.lh(chr + CHR_STEP_A_WHITE));
                }
            }
        }
        if let Some(step) = a_white {
            self.r.point(c, 0x0011_4e94)?;
            c.ww(sp + P_WIND_CUT, 1);
            c.ww(sp + P_REPETITIONS, step);
        }
        let state_value = c.ld(chr + CHR_FLAGS_CLOTH);
        self.r.point(c, 0x0011_4ea4)?;
        c.wd(chr + CHR_FLAGS_CLOTH, state_value & !(1u64 << 34));

        // Ground: normal of the carrier and its axis, in the character's frame.
        if c.lw(sp + P_ACTIVE_FLOOR) != 0 {
            self.r.block_value();
            c.ww(sp + P_PTR_INVERSE_OS, sp + P_INVERSE_OS);
            c.ww(sp + P_POINT_FLOOR, 0);
            sf(c, sp + P_POINT_FLOOR + 0xc, 1.0);
            sf(c, chr + 0x1c, 1.0);
            c.ww(sp + P_POINT_FLOOR + 4, 0);
            c.ww(sp + P_POINT_FLOOR + 8, 0);
            self.call(c, SCE_VU0_TRANSPOSE, &[sp + P_INVERSE_OS, chr + CHR_MATRIX_CARRIER], 0x0011_4ef8);
            self.r.block_value();
            let transposed = c.lw(sp + P_PTR_INVERSE_OS);
            self.call(c, APPLY_3X3, &[sp + P_NORMAL_FLOOR, transposed, chr + CHR_AXIS_CARRIER], 0x0011_4f0c);
            self.r.block_value();
            self.matrix(c, matrices::apply, sp + P_POINT_WORLD, chr + CHR_MATRIX, sp + P_POINT_FLOOR, 0x0011_4f1c);
        }
        Some(())
    }

    /// Loop over the cloth pieces, then over the remaining white steps (0x00114f1c to 0x00115d60).
    fn pieces(&mut self, c: &mut Ctx) -> Option<()> {
        let (sp, chr) = (self.sp, self.chr);
        self.r.point(c, 0x0011_4f1c)?;
        let mut header = c.lw(chr + CHR_HEADER_CLOTH);
        let mut count_data = c.lhu(header.wrapping_add(6));
        loop {
            self.r.point(c, 0x0011_4f28)?;
            if count_data != 0 {
                self.r.block_value();
                let mut i = 0u32;
                loop {
                    self.r.point(c, 0x0011_4f38)?;
                    self.piece(c, i, &mut header)?;
                    // 0x00115d4c: next piece.
                    self.r.point(c, 0x0011_5d4c)?;
                    let n = c.lhu(header.wrapping_add(6));
                    i = c.lw(sp + P_PIECE_NEXT);
                    if (i as i32) >= (n as i32) {
                        break;
                    }
                }
            }
            self.r.point(c, 0x0011_5d60)?;
            let rest = c.lw(sp + P_REPETITIONS);
            c.ww(sp + P_WIND_CUT, 0);
            c.ww(sp + P_REPETITIONS, rest.wrapping_sub(1));
            if c.lw(sp + P_REPETITIONS) == u32::MAX {
                return Some(());
            }
            count_data = c.lhu(header.wrapping_add(6));
        }
    }

    /// One cloth piece: frame, movement, obstacles, then its sheets.
    fn piece(&mut self, c: &mut Ctx, i: u32, header: &mut u32) -> Option<()> {
        let (sp, chr) = (self.sp, self.chr);
        let piece = c.lw(chr + CHR_PIECES).wrapping_add(i.wrapping_mul(0x30));
        c.ww(sp + P_PIECE, piece);
        let info = c.lw(piece);
        c.ww(sp + P_INFO, info);
        if c.lhu(info.wrapping_add(0x18)) == 0 {
            self.r.point(c, 0x0011_5d3c)?;
            c.ww(sp + P_PIECE_NEXT, i.wrapping_add(1));
            return Some(());
        }
        self.r.block_value();
        let os = c.lhu(info);
        let m_os = self.os_matrix(c, os);
        self.matrix(c, matrices::product, sp + P_MATRIX_PIECE, chr + CHR_MATRIX, m_os, 0x0011_4f84);
        self.r.block_value();

        // Movement of the piece: stores its new origin, or nothing (teleport).
        let first_times = (c.ld(chr + CHR_FLAGS) >> 23) & 1 != 0;
        let request_value = c.lh(chr + CHR_REQUEST);
        c.ww(sp + P_DAMPEN_SHEETS, (request_value == 0) as u32);
        let origin_x;
        if first_times {
            self.r.block_value();
            origin_x = lf(c, sp + P_ORIGIN);
            sf(c, sp + P_DISPLACEMENT, 0.0);
            self.r.point(c, 0x0011_505c)?;
            sf(c, sp + P_DISPLACEMENT + 8, 0.0);
            sf(c, sp + P_DISPLACEMENT + 4, 0.0);
        } else {
            self.r.point(c, 0x0011_4fb4)?;
            let piece = c.lw(sp + P_PIECE);
            let mut x = lf(c, sp + P_ORIGIN);
            let old_data = lf(c, piece + 0x20);
            let y = lf(c, sp + P_ORIGIN + 4);
            let d = ps2_fsub(old_data, x);
            let z = lf(c, sp + P_ORIGIN + 8);
            sf(c, sp + P_DISPLACEMENT, d);
            let d = ps2_fsub(lf(c, piece + 0x24), y);
            sf(c, sp + P_DISPLACEMENT + 4, d);
            let d = ps2_fsub(lf(c, piece + 0x28), z);
            sf(c, sp + P_DISPLACEMENT + 8, d);
            let d2 = product_scalar(c, sp + P_DISPLACEMENT, sp + P_DISPLACEMENT);
            let mut distance = ps2_fsqrt(d2);
            if !equal(c, distance, distance) {
                self.r.block_value();
                c.set_f(12, d2);
                self.call(c, SQRTF, &[], 0x0011_502c);
                self.r.block_value();
                x = lf(c, sp + P_ORIGIN);
                distance = c.f(0);
            }
            origin_x = x;
            self.r.point(c, 0x0011_5034)?;
            if lower_value(c, self.threshold, distance) {
                self.r.block_value();
                c.ww(sp + P_DAMPEN_SHEETS, 0);
                c.ww(sp + P_WIND_CUT, 1);
                let a_white = c.lh(chr + CHR_STEP_A_WHITE);
                sf(c, sp + P_DISPLACEMENT, 0.0);
                c.ww(sp + P_REPETITIONS, a_white);
                self.r.point(c, 0x0011_505c)?;
                sf(c, sp + P_DISPLACEMENT + 8, 0.0);
                sf(c, sp + P_DISPLACEMENT + 4, 0.0);
            } else {
                // Damping of the movement depending on its length.
                self.r.point(c, 0x0011_5068)?;
                let reference = lf(c, c.u32(GP).wrapping_add(GP_DISTANCE_REFERENCE));
                let dx = lf(c, sp + P_DISPLACEMENT);
                let mut rate = ps2_fdiv(distance, reference);
                let dy = lf(c, sp + P_DISPLACEMENT + 4);
                let dz = lf(c, sp + P_DISPLACEMENT + 8);
                sf(c, sp + P_DISPLACEMENT, ps2_fmul(dx, self.scale2));
                let in_movement = !equal(c, self.freeze, 0.0);
                sf(c, sp + P_DISPLACEMENT + 4, ps2_fmul(dy, self.scale2));
                rate = ps2_fmul(rate, rate);
                sf(c, sp + P_DISPLACEMENT + 8, ps2_fmul(dz, self.scale2));
                if in_movement {
                    self.r.block_value();
                    let ceiling = lf(c, chr + CHR_FLAGS_CLOTH);
                    if lower_value(c, ceiling, rate) {
                        rate = ceiling;
                    }
                }
                self.r.point(c, 0x0011_50c0)?;
                let push_value = c.lw(chr + CHR_VERTICAL_WIND) & 1 != 0;
                let vertical = lf(c, sp + P_DISPLACEMENT + 4);
                if push_value {
                    self.r.block_value();
                    let v = ps2_fmul(ps2_fadd(vertical, self.gravity), self.brake);
                    sf(c, sp + P_DISPLACEMENT + 4, v);
                } else {
                    self.r.point(c, 0x0011_50e8)?;
                    c.ww(sp + P_DISPLACEMENT + 4, 0);
                }
                self.r.point(c, 0x0011_50ec)?;
                let k = ps2_fmul(self.trail, rate);
                let dx = lf(c, sp + P_DISPLACEMENT);
                let dz = lf(c, sp + P_DISPLACEMENT + 8);
                sf(c, sp + P_DISPLACEMENT, ps2_fmul(dx, k));
                sf(c, sp + P_DISPLACEMENT + 8, ps2_fmul(dz, k));
            }
        }

        self.r.point(c, 0x0011_5108)?;
        let piece = c.lw(sp + P_PIECE);
        sf(c, piece + 0x20, origin_x);
        let y = lf(c, sp + P_ORIGIN + 4);
        let piece = c.lw(sp + P_PIECE);
        sf(c, piece + 0x24, y);
        let z = lf(c, sp + P_ORIGIN + 8);
        sf(c, piece + 0x28, z);
        self.call(c, SCE_VU0_INVERSE, &[sp + P_INVERSE, sp + P_MATRIX_PIECE], 0x0011_5134);
        self.r.block_value();

        self.obstacles(c, i)?;

        // 0x0011523c: ground in the piece's frame.
        self.r.point(c, 0x0011_523c)?;
        if c.lw(sp + P_ACTIVE_FLOOR) != 0 {
            self.r.block_value();
            self.matrix(c, matrices::apply, sp + P_POINT_FLOOR, sp + P_INVERSE, sp + P_POINT_WORLD, 0x0011_5250);
            self.r.block_value();
            let v: [f32; 3] = std::array::from_fn(|k| lf(c, sp + P_POINT_FLOOR + 4 * k as u32));
            for (k, v) in v.into_iter().enumerate() {
                sf(c, sp + P_POINT_FLOOR + 4 * k as u32, ps2_fmul(v, self.scale2));
            }
        }
        self.r.point(c, 0x0011_5274)?;
        let info = c.lw(sp + P_INFO);
        let os = c.lhu(info);
        let inverse = c.lw(sp + P_PTR_INVERSE_OS);
        let m_os = self.os_matrix(c, os);
        self.call(c, SCE_VU0_INVERSE, &[inverse, m_os], 0x0011_529c);
        self.r.block_value();
        let info = c.lw(sp + P_INFO);
        let piece = c.lw(sp + P_PIECE);
        let sheets = c.lhu(info.wrapping_add(0x18));
        let mut vertices = c.lw(piece + 0xc);
        if sheets == 0 {
            self.r.point(c, 0x0011_5d48)?;
            *header = c.lw(chr + CHR_HEADER_CLOTH);
            return Some(());
        }
        let mut j = 0u32;
        loop {
            self.r.point(c, 0x0011_52b0)?;
            self.sheet(c, j, vertices)?;
            // 0x00115d10: next sheet (3 quadwords per vertex).
            self.r.point(c, 0x0011_5d10)?;
            let info = c.lw(sp + P_INFO);
            let total = c.lw(sp + P_COUNT_HOOKS);
            let n = c.lhu(info.wrapping_add(0x18));
            j = c.lw(sp + P_NEXT_SHEET);
            vertices = vertices.wrapping_add(total.wrapping_mul(0x30));
            if (j as i32) >= (n as i32) {
                break;
            }
        }
        self.r.block_value();
        *header = c.lw(chr + CHR_HEADER_CLOTH);
        Some(())
    }

    /// Spheres, capsules and planes of the piece, transformed into its frame (0x00115134 to 0x0011523c).
    fn obstacles(&mut self, c: &mut Ctx, i: u32) -> Option<()> {
        let (sp, chr) = (self.sp, self.chr);
        let mut header = c.lw(chr + CHR_HEADER_CLOTH);
        if c.lhu(header.wrapping_add(0x2c)) == 0 {
            self.r.point(c, 0x0011_5228)?;
            c.ww(sp + P_PIECE_NEXT, i.wrapping_add(1));
            c.ww(sp + P_PTR_INVERSE_OS, sp + P_INVERSE_OS);
            return Some(());
        }
        self.r.block_value();
        c.ww(sp + P_PIECE_NEXT, i.wrapping_add(1));
        c.ww(sp + P_PTR_INVERSE_OS, sp + P_INVERSE_OS);
        let mut k = 0u32;
        loop {
            self.r.point(c, 0x0011_5158)?;
            let shape = c.lw(header.wrapping_add(0x30)).wrapping_add(k << 6);
            let os = c.lh(shape + 0xa);
            let output = c.lw(chr + CHR_SPHERES_WORLD).wrapping_add(k.wrapping_mul(0x60));
            let m_os = self.os_matrix(c, os);
            self.matrix(c, matrices::product, sp + P_MATRIX_WORK, chr + CHR_MATRIX, m_os, 0x0011_5198);
            self.r.block_value();
            // Capsules and planes (types 1 and 2): direction to transform by the bone alone.
            let kind_value = c.lhu(shape + 8).wrapping_sub(1);
            if (kind_value as i32 as i64 as u64) < 2 {
                self.r.block_value();
                let os = c.lh(shape + 0xa);
                let m_os = self.os_matrix(c, os);
                self.call(c, APPLY_3X3, &[output.wrapping_add(0x10), m_os, shape + 0x20], 0x0011_51c8);
            }
            self.r.point(c, 0x0011_51c8)?;
            k = k.wrapping_add(1);
            self.matrix(c, matrices::apply, GAP_SCRATCHPAD, sp + P_MATRIX_WORK, shape + 0x10, 0x0011_51dc);
            self.r.block_value();
            self.matrix(c, matrices::apply, output, sp + P_INVERSE, GAP_SCRATCHPAD, 0x0011_51ec);
            self.r.block_value();
            let x = lf(c, output);
            let y = lf(c, output.wrapping_add(4));
            let z = lf(c, output.wrapping_add(8));
            let x = ps2_fmul(x, self.scale2);
            header = c.lw(chr + CHR_HEADER_CLOTH);
            let y = ps2_fmul(y, self.scale2);
            let z = ps2_fmul(z, self.scale2);
            let n = c.lhu(header.wrapping_add(0x2c));
            sf(c, output, x);
            sf(c, output.wrapping_add(8), z);
            let again = (k as i32) < (n as i32);
            sf(c, output.wrapping_add(4), y);
            if !again {
                break;
            }
        }
        self.r.block_value();
        Some(())
    }

    /// One sheet: wind, pinned vertices, copy of the fixed vertices, rest, rods, collisions and velocities.
    fn sheet(&mut self, c: &mut Ctx, j: u32, vertices: u32) -> Option<()> {
        let sp = self.sp;
        let info = c.lw(sp + P_INFO);
        let sheet = c.lw(info.wrapping_add(0x1c)).wrapping_add(j.wrapping_mul(0x24));
        // Stiffness towards the previous position (f21), cancelled after a teleport.
        let mut stiffness = 0.0;
        if c.lw(sp + P_DAMPEN_SHEETS) != 0 {
            stiffness = lf(c, sheet + 0x18);
        }
        self.r.point(c, 0x0011_52d4)?;
        self.call(c, RAND, &[], 0x0011_52dc);
        self.r.block_value();
        c.set32(V1, 1000);
        c.div(c.i32(V0), 1000);

        // Wind: random gust, then the sheet's gravity, in the piece's frame.
        self.r.point(c, 0x0011_52ec)?;
        let bottom = c.ld(sp + P_WIND_WORLD);
        let top_value = c.ld(sp + P_WIND_WORLD + 8);
        c.wd(sp + P_WIND, bottom);
        c.wd(sp + P_WIND + 8, top_value);
        let x = lf(c, sp + P_WIND);
        let y = lf(c, sp + P_WIND + 4);
        let z = lf(c, sp + P_WIND + 8);
        let dx = lf(c, sp + P_DISPLACEMENT);
        let dy = lf(c, sp + P_DISPLACEMENT + 4);
        let dz = lf(c, sp + P_DISPLACEMENT + 8);
        let cut = c.lw(sp + P_WIND_CUT);
        let random = c.hi as u64 as u32;
        let force = ps2_fmul(random as i32 as f32, self.wind);
        let z = ps2_fadd(ps2_fmul(z, force), dz);
        let x = ps2_fadd(ps2_fmul(x, force), dx);
        let y = ps2_fadd(ps2_fmul(y, force), dy);
        sf(c, sp + P_WIND + 8, z);
        sf(c, sp + P_WIND, x);
        sf(c, sp + P_WIND + 4, y);
        let fall = if cut != 0 {
            self.r.block_value();
            ps2_fmul(ps2_fmul(self.scale_value, 100.0), 1000.0)
        } else {
            self.r.point(c, 0x0011_536c)?;
            ps2_fadd(y, ps2_fmul(lf(c, sheet + 4), self.scale_value))
        };
        self.r.point(c, 0x0011_5378)?;
        sf(c, sp + P_WIND + 4, fall);
        let weight = lf(c, sheet + 4);
        let v = lf(c, sp + P_WIND + 4);
        let weight = ps2_fmul(weight, self.scale_value);
        let wind = c.lw(sp + P_PTR_WIND);
        sf(c, sp + P_WIND + 4, ps2_fadd(v, weight));
        self.call(c, APPLY_3X3, &[wind, sp + P_INVERSE, wind], 0x0011_53a4);
        self.r.block_value();

        // Vertices pinned to the bones.
        let hooks = c.lb(sheet + 0x13) as i32;
        let mut byte = c.lbu(sheet + 0x13);
        if hooks > 0 {
            self.r.block_value();
            c.ww(sp + P_NEXT_SHEET, j.wrapping_add(1));
            let mut k = 0u32;
            loop {
                self.r.point(c, 0x0011_53c0)?;
                let point = c.lw(sheet + 0x20).wrapping_add(k << 5);
                let inverse = c.lw(sp + P_PTR_INVERSE_OS);
                let os = c.lh(point + 0x10);
                let m_os = self.os_matrix(c, os);
                self.matrix(c, matrices::product, sp + P_MATRIX_WORK, inverse, m_os, 0x0011_53f0);
                self.r.block_value();
                let first_value = c.lh(sheet + 0x1c);
                let point = c.lw(sheet + 0x20).wrapping_add(k << 5);
                let target_value = (first_value.wrapping_add(k) << 4).wrapping_add(vertices);
                k = k.wrapping_add(1);
                self.matrix(c, matrices::apply, target_value, sp + P_MATRIX_WORK, point, 0x0011_5414);
                self.r.block_value();
                let n = c.lb(sheet + 0x13) as i32;
                byte = c.lbu(sheet + 0x13);
                if (k as i32) >= n {
                    break;
                }
            }
            self.r.block_value();
        } else {
            self.r.point(c, 0x0011_542c)?;
            c.ww(sp + P_NEXT_SHEET, j.wrapping_add(1));
        }
        let hooks_count = ((byte << 24) as i32 >> 24) as u32;

        // Imposed vertices: copied back from the source mesh.
        self.r.point(c, 0x0011_5438)?;
        let imposes = c.lh(sheet);
        let first_value = c.lh(sheet + 0x1c);
        c.ww(sp + P_COUNT_HOOKS, first_value.wrapping_add(hooks_count));
        let mut end_value = c.lhu(sheet + 0x1c);
        let mut indices = c.lw(sheet + 8);
        // `start_data` = a3: number of imposed vertices, hence the first free vertex.
        let mut start_data = c.lhu(sheet);
        if (imposes as i32) > 0 {
            self.r.block_value();
            let mut target_value = vertices;
            let mut k = 0u32;
            loop {
                self.r.point(c, 0x0011_5468)?;
                let piece = c.lw(sp + P_PIECE);
                k = k.wrapping_add(1);
                let index_value = c.lhu(indices);
                let source = c.lw(piece + 8);
                indices = indices.wrapping_add(2);
                let address_value = (index_value << 4).wrapping_add(source);
                let q = c.ld(address_value);
                c.wd(target_value, q);
                let q = c.ld(address_value.wrapping_add(8));
                c.wd(target_value.wrapping_add(8), q);
                target_value = target_value.wrapping_add(16);
                let n = c.lh(sheet);
                let again = (k as i32) < (n as i32);
                start_data = c.lhu(sheet);
                if !again {
                    break;
                }
            }
            self.r.block_value();
            end_value = c.lhu(sheet + 0x1c);
        }

        // Free vertices before the pins: wind and rest position, then rods.
        self.r.point(c, 0x0011_54ac)?;
        let with_repos = c.lw(sp + P_DAMPEN_SHEETS) != 0;
        let mut k = (start_data << 16) as i32 >> 16;
        let mut rest_end = end_value;
        let stems_ptr;
        if with_repos {
            self.r.block_value();
            if ((start_data << 16) as i32) < ((rest_end << 16) as i32) {
                self.r.block_value();
                let previous_value = c.lw(sheet + 0xc);
                loop {
                    self.r.point(c, 0x0011_54d0)?;
                    let total = c.lw(sp + P_COUNT_HOOKS);
                    let a = ((k as u32) << 4).wrapping_add(vertices);
                    let vx = lf(c, sp + P_WIND);
                    let b = ((k as u32).wrapping_add(total) << 4).wrapping_add(vertices);
                    let ax = lf(c, a);
                    let ay = lf(c, a.wrapping_add(4));
                    let az = lf(c, a.wrapping_add(8));
                    let bx = lf(c, b);
                    k = k.wrapping_add(1);
                    let n = (rest_end << 16) as i32 >> 16;
                    let vx = ps2_fadd(vx, bx);
                    let again = k < n;
                    sf(c, a, ps2_fadd(ax, vx));
                    let by = lf(c, b.wrapping_add(4));
                    let vy = ps2_fadd(lf(c, sp + P_WIND + 4), by);
                    sf(c, a.wrapping_add(4), ps2_fadd(ay, vy));
                    let bz = lf(c, b.wrapping_add(8));
                    let vz = ps2_fadd(lf(c, sp + P_WIND + 8), bz);
                    sf(c, a.wrapping_add(8), ps2_fadd(az, vz));
                    if !again {
                        break;
                    }
                }
                self.r.block_value();
                stems_ptr = previous_value;
            } else {
                self.r.point(c, 0x0011_55b0)?;
                stems_ptr = c.lw(sheet + 0xc);
            }
        } else {
            self.r.point(c, 0x0011_5548)?;
            if ((start_data << 16) as i32) < ((rest_end << 16) as i32) {
                self.r.block_value();
                let previous_value = c.lw(sheet + 0xc);
                loop {
                    self.r.point(c, 0x0011_5560)?;
                    let a = ((k as u32) << 4).wrapping_add(vertices);
                    let vx = lf(c, sp + P_WIND);
                    k = k.wrapping_add(1);
                    let ax = lf(c, a);
                    let n = (rest_end << 16) as i32 >> 16;
                    let ay = lf(c, a.wrapping_add(4));
                    let again = k < n;
                    let ax = ps2_fadd(ax, vx);
                    let az = lf(c, a.wrapping_add(8));
                    sf(c, a, ax);
                    let vy = lf(c, sp + P_WIND + 4);
                    sf(c, a.wrapping_add(4), ps2_fadd(ay, vy));
                    let vz = lf(c, sp + P_WIND + 8);
                    sf(c, a.wrapping_add(8), ps2_fadd(az, vz));
                    if !again {
                        break;
                    }
                }
                self.r.block_value();
                stems_ptr = previous_value;
            } else {
                self.r.point(c, 0x0011_55b0)?;
                stems_ptr = c.lw(sheet + 0xc);
            }
        }
        self.stems_sheet(c, sheet, stems_ptr, vertices, &mut start_data, &mut rest_end)?;

        // Vertices before the pins: collisions, ground, then velocities.
        self.r.point(c, 0x0011_56a0)?;
        let margin = c.lh(sheet + 0x1e);
        let n = ((rest_end << 16) as i32 >> 16).wrapping_sub(margin as i32);
        let mut k = (start_data << 16) as i32 >> 16;
        let total = c.lw(sp + P_COUNT_HOOKS);
        if k < n {
            self.r.block_value();
            let step_total = total << 4;
            c.set32(10, step_total);
            loop {
                self.r.point(c, 0x0011_56c8)?;
                let vertex_value = vertices.wrapping_add((k as u32) << 4);
                // t3 / t4: next vertex and index (saved around a possible call to sqrtf).
                c.set32(11, k.wrapping_add(1) as u32);
                c.set32(12, indices.wrapping_add(2));
                self.collisions(c, sheet, vertex_value)?;
                k = k.wrapping_add(1);
                indices = indices.wrapping_add(2);
                self.floor_value(c, vertex_value, GP_BOUNCE_FLOOR_HOOK, 0x0011_5af8)?;
                // 0x00115afc: the position goes into the source mesh, the velocity is deduced from the old one.
                self.r.point(c, 0x0011_5afc)?;
                let speeds = vertex_value.wrapping_add(step_total);
                let index_value = c.lhu(indices.wrapping_sub(2));
                let old_value = speeds.wrapping_add(step_total);
                let piece = c.lw(sp + P_PIECE);
                let source = c.lw(piece + 8);
                self.export_position(c, vertex_value, (index_value << 4).wrapping_add(source));
                let o = lf(c, old_value);
                let v = lf(c, vertex_value);
                sf(c, speeds, ps2_fmul(ps2_fsub(v, o), stiffness));
                let o = lf(c, old_value.wrapping_add(4));
                let v = lf(c, vertex_value.wrapping_add(4));
                sf(c, speeds.wrapping_add(4), ps2_fmul(ps2_fsub(v, o), stiffness));
                let v = lf(c, vertex_value.wrapping_add(8));
                let o = lf(c, old_value.wrapping_add(8));
                sf(c, speeds.wrapping_add(8), ps2_fmul(ps2_fsub(v, o), stiffness));
                copy_position(c, vertex_value, old_value);
                let first_value = c.lh(sheet + 0x1c);
                let margin = c.lh(sheet + 0x1e);
                let n = first_value.wrapping_sub(margin) as i32;
                let again = k < n;
                rest_end = c.lhu(sheet + 0x1c);
                if !again {
                    break;
                }
            }
        }

        // Remaining vertices: without collision.
        self.r.point(c, 0x0011_5b9c)?;
        let n = (rest_end << 16) as i32 >> 16;
        let total = c.lw(sp + P_COUNT_HOOKS);
        if k < n {
            self.r.block_value();
            let step_total = total << 4;
            c.set32(10, step_total);
            loop {
                self.r.point(c, 0x0011_5bb8)?;
                let vertex_value = vertices.wrapping_add((k as u32) << 4);
                self.floor_value(c, vertex_value, GP_BOUNCE_FREE_FLOOR, 0x0011_5c78)?;
                self.r.point(c, 0x0011_5c7c)?;
                let speeds = vertex_value.wrapping_add(step_total);
                let index_value = c.lhu(indices);
                let old_value = speeds.wrapping_add(step_total);
                let piece = c.lw(sp + P_PIECE);
                let source = c.lw(piece + 8);
                k = k.wrapping_add(1);
                self.export_position(c, vertex_value, (index_value << 4).wrapping_add(source));
                let v = lf(c, vertex_value);
                let o = lf(c, old_value);
                sf(c, speeds, ps2_fmul(ps2_fsub(v, o), stiffness));
                let v = lf(c, vertex_value.wrapping_add(4));
                let o = lf(c, old_value.wrapping_add(4));
                sf(c, speeds.wrapping_add(4), ps2_fmul(ps2_fsub(v, o), stiffness));
                let v = lf(c, vertex_value.wrapping_add(8));
                let o = lf(c, old_value.wrapping_add(8));
                sf(c, speeds.wrapping_add(8), ps2_fmul(ps2_fsub(v, o), stiffness));
                copy_position(c, vertex_value, old_value);
                let first_value = c.lh(sheet + 0x1c);
                let again = k < first_value as i32;
                indices = indices.wrapping_add(2);
                if !again {
                    break;
                }
            }
        }
        Some(())
    }

    /// Sets w = 1 and copies the vertex into the source mesh (the second half includes this w).
    fn export_position(&self, c: &mut Ctx, vertex_value: u32, target_value: u32) {
        let q = c.ld(vertex_value);
        sf(c, vertex_value.wrapping_add(0xc), 1.0);
        c.wd(target_value, q);
        let q = c.ld(vertex_value.wrapping_add(8));
        c.wd(target_value.wrapping_add(8), q);
    }

    /// Rod list of the sheet: packets (type, count, rods), ended by a null type (0x001155b8 to 0x00115694).
    fn stems_sheet(&mut self, c: &mut Ctx, sheet: u32, mut list_value: u32, vertices: u32, start_data: &mut u32, end_value: &mut u32) -> Option<()> {
        self.r.point(c, 0x0011_55b8)?;
        let mut kind_value = c.lh(list_value);
        if kind_value == 0 {
            return Some(());
        }
        self.r.block_value();
        loop {
            self.r.point(c, 0x0011_55c8)?;
            let count_data = c.lh(list_value.wrapping_add(2));
            let known = (kind_value.wrapping_sub(1) as i32 as i64 as u64) < 6;
            list_value = list_value.wrapping_add(12);
            if known {
                self.r.block_value();
                let target_value = c.lw(TABLE_TYPES_STEMS.wrapping_add(kind_value.wrapping_sub(1) << 2));
                let (f, depart, return_value): (fn(&mut Ctx), u32, u32) = match target_value {
                    0x0011_55f4 => (stem_maxi_pinned, 0x0011_55f4, 0x0011_5604),
                    0x0011_560c => (stem_maxi, 0x0011_560c, 0x0011_561c),
                    0x0011_5624 => (stem_mini_pinned, 0x0011_5624, 0x0011_5634),
                    0x0011_563c => (stem_mini, 0x0011_563c, 0x0011_564c),
                    0x0011_5654 => (fixed_stem_pinned, 0x0011_5654, 0x0011_5664),
                    0x0011_566c => (fixed_stem, 0x0011_566c, 0x0011_567c),
                    other_value => {
                        c.unimplemented_jump(other_value);
                        return None;
                    }
                };
                self.r.point(c, depart)?;
                c.set32(A0, list_value);
                c.set32(A1, count_data);
                c.set32(A2, vertices);
                native_call(c, f, return_value);
                self.r.blocks = 0;
                // The last variant comes back to the common control point 0x0011567c.
                if return_value == 0x0011_567c {
                    self.r.point(c, 0x0011_567c)?;
                } else {
                    self.r.block_value();
                }
            } else {
                self.r.point(c, 0x0011_567c)?;
            }
            self.r.point(c, 0x0011_5680)?;
            list_value = list_value.wrapping_add(count_data.wrapping_mul(STEM_SIZE));
            kind_value = c.lh(list_value);
            if kind_value == 0 {
                break;
            }
        }
        // 0x00115694: the original re-reads the bounds of the sheet.
        self.r.block_value();
        *end_value = c.lhu(sheet + 0x1c);
        *start_data = c.lhu(sheet);
        Some(())
    }

    /// Pushes a vertex out of the sheet's obstacles: sphere (type 0), capsule (2), plane (1).
    fn collisions(&mut self, c: &mut Ctx, sheet: u32, vertex_value: u32) -> Option<()> {
        let chr = self.chr;
        let sp = self.sp;
        let n = c.lb(sheet + 0x12) as i32;
        let mut byte = c.lbu(sheet + 0x12);
        if n <= 0 {
            self.r.point(c, 0x0011_5a38)?;
            return Some(());
        }
        self.r.block_value();
        let mut list_value = c.lw(sheet + 0x14);
        let mut k = 0u32;
        loop {
            self.r.point(c, 0x0011_56f0)?;
            let header = c.lw(chr + CHR_HEADER_CLOTH);
            let worlds = c.lw(chr + CHR_SPHERES_WORLD);
            let index_value = c.lh((k << 1).wrapping_add(list_value));
            let shapes = c.lw(header.wrapping_add(0x30));
            let obstacle = worlds.wrapping_add(index_value.wrapping_mul(0x60));
            let shape = shapes.wrapping_add(index_value << 6);
            let kind_value = c.lh(shape + 8);
            if kind_value == 0 {
                // Sphere: bring the vertex back onto the surface.
                self.r.block_value();
                subtract(c, GAP_SCRATCHPAD, vertex_value, obstacle);
                let d2 = product_scalar(c, GAP_SCRATCHPAD, GAP_SCRATCHPAD);
                let radius2 = lf(c, shape + 4);
                if lower_value(c, d2, radius2) {
                    self.r.block_value();
                    let mut d = ps2_fsqrt(d2);
                    if !equal(c, d, d) {
                        self.r.block_value();
                        for (offset, reg) in P_SAVE_T.into_iter().zip([10, 11, 12]) {
                            c.wq(sp + offset, c.vec(reg));
                        }
                        c.set_f(12, d2);
                        self.call(c, SQRTF, &[], 0x0011_5794);
                        self.r.block_value();
                        for (offset, reg) in P_SAVE_T.into_iter().zip([10, 11, 12]).rev() {
                            c.set128(reg, c.rq(sp + offset));
                        }
                        d = c.f(0);
                    }
                    self.r.point(c, 0x0011_57a0)?;
                    const E: u32 = GAP_SCRATCHPAD;
                    let x = lf(c, E);
                    let y = lf(c, E + 4);
                    let z = lf(c, E + 8);
                    let x = ps2_fdiv(x, d);
                    let y = ps2_fdiv(y, d);
                    let z = ps2_fdiv(z, d);
                    sf(c, E, x);
                    sf(c, E + 4, y);
                    sf(c, E + 8, z);
                    let px = ps2_fsub(lf(c, shape), d);
                    sf(c, E, ps2_fmul(x, px));
                    let py = ps2_fsub(lf(c, shape), d);
                    let y = ps2_fmul(y, py);
                    sf(c, E + 4, y);
                    let pz = ps2_fsub(lf(c, shape), d);
                    let z = ps2_fmul(z, pz);
                    sf(c, E + 8, z);
                    let x = ps2_fmul(x, px);
                    let sx = lf(c, vertex_value);
                    let sy = lf(c, vertex_value.wrapping_add(4));
                    let sx = ps2_fadd(sx, x);
                    let sz = lf(c, vertex_value.wrapping_add(8));
                    sf(c, vertex_value, sx);
                    let ey = lf(c, E + 4);
                    sf(c, vertex_value.wrapping_add(4), ps2_fadd(sy, ey));
                    let ez = lf(c, E + 8);
                    sf(c, vertex_value.wrapping_add(8), ps2_fadd(sz, ez));
                    byte = c.lbu(sheet + 0x12);
                    self.r.point(c, 0x0011_5a18)?;
                }
            } else {
                self.r.point(c, 0x0011_5870)?;
                if kind_value == 2 {
                    // Capsule: distance to the axis, weighted along the axis.
                    self.r.block_value();
                    let gap = sp + P_GAP_CAPSULE;
                    subtract(c, gap, vertex_value, obstacle);
                    let axis_value = obstacle.wrapping_add(0x10);
                    let t = product_scalar(c, gap, axis_value);
                    multiply(c, GAP_SCRATCHPAD, axis_value, t);
                    subtract(c, GAP_SCRATCHPAD, gap, GAP_SCRATCHPAD);
                    let perp2 = product_scalar(c, GAP_SCRATCHPAD, GAP_SCRATCHPAD);
                    let flattening = lf(c, shape + 0xc);
                    let radius2 = lf(c, shape + 4);
                    let t = ps2_fmul(t, flattening);
                    let d2 = ps2_fadd(perp2, ps2_fmul(t, t));
                    if lower_value(c, d2, radius2) {
                        self.r.block_value();
                        let mut d = ps2_fsqrt(d2);
                        if !equal(c, d, d) {
                            self.r.block_value();
                            for (offset, reg) in P_SAVE_T.into_iter().zip([10, 11, 12]) {
                                c.wq(sp + offset, c.vec(reg));
                            }
                            c.set_f(12, d2);
                            self.call(c, SQRTF, &[], 0x0011_5944);
                            self.r.block_value();
                            byte = c.lbu(sheet + 0x12);
                            d = c.f(0);
                            for (offset, reg) in P_SAVE_T.into_iter().zip([10, 11, 12]).rev() {
                                c.set128(reg, c.rq(sp + offset));
                            }
                        }
                        let radius_value = lf(c, shape);
                        self.r.point(c, 0x0011_595c)?;
                        multiply(c, GAP_SCRATCHPAD, gap, ps2_fdiv(radius_value, d));
                        add_value(c, vertex_value, obstacle, GAP_SCRATCHPAD);
                    }
                } else {
                    self.r.point(c, 0x0011_5998)?;
                    if kind_value == 1 {
                        // Plane: keep the vertex only on the side of the normal.
                        self.r.block_value();
                        subtract(c, GAP_SCRATCHPAD, vertex_value, obstacle);
                        let normal = obstacle.wrapping_add(0x10);
                        let h = product_scalar(c, GAP_SCRATCHPAD, normal);
                        if lower_value(c, h, 0.0) {
                            self.r.block_value();
                            let bounce = lf(c, c.u32(GP).wrapping_add(GP_BOUNCE_PLAN));
                            multiply(c, GAP_SCRATCHPAD, normal, ps2_fmul(h, bounce));
                            subtract(c, vertex_value, vertex_value, GAP_SCRATCHPAD);
                            self.r.point(c, 0x0011_5a18)?;
                        }
                    }
                }
            }
            self.r.point(c, 0x0011_5a1c)?;
            k = k.wrapping_add(1);
            if (k as i32) >= ((byte << 24) as i32 >> 24) {
                break;
            }
            list_value = c.lw(sheet + 0x14);
        }
        self.r.block_value();
        Some(())
    }

    /// Ground plane (if active): lifts the vertex that went below it. `end_value` = common block 0x00115af8 / 0x00115c78.
    fn floor_value(&mut self, c: &mut Ctx, vertex_value: u32, bounce_gp: u32, end_value: u32) -> Option<()> {
        let sp = self.sp;
        // Pinned vertex: control point 0x00115a44, preceded by 0x00115a30 (already counted); free: current block.
        let hook = end_value == 0x0011_5af8;
        if hook {
            self.r.point(c, 0x0011_5a44)?;
        }
        if c.lw(sp + P_ACTIVE_FLOOR) == 0 {
            return self.r.point(c, end_value);
        }
        self.r.block_value();
        const E: u32 = GAP_SCRATCHPAD;
        let n = sp + P_POINT_FLOOR;
        let px = lf(c, n);
        let x = ps2_fsub(lf(c, vertex_value), px);
        sf(c, E, x);
        let py = lf(c, n + 4);
        let y = ps2_fsub(lf(c, vertex_value.wrapping_add(4)), py);
        sf(c, E + 4, y);
        let pz = lf(c, n + 8);
        let z = ps2_fsub(lf(c, vertex_value.wrapping_add(8)), pz);
        sf(c, E + 8, z);
        let m = sp + P_NORMAL_FLOOR;
        let nx = lf(c, m);
        let ny = lf(c, m + 4);
        let x = ps2_fmul(x, nx);
        let nz = lf(c, m + 8);
        let y = ps2_fmul(y, ny);
        let z = ps2_fmul(z, nz);
        let h = ps2_fadd(ps2_fadd(x, y), z);
        if lower_value(c, h, 0.0) {
            self.r.block_value();
            let bounce = lf(c, c.u32(GP).wrapping_add(bounce_gp));
            let sx = lf(c, vertex_value);
            let h = ps2_fmul(h, bounce);
            let sy = lf(c, vertex_value.wrapping_add(4));
            let sz = lf(c, vertex_value.wrapping_add(8));
            sf(c, vertex_value, ps2_fsub(sx, ps2_fmul(h, nx)));
            let k = lf(c, m + 4);
            sf(c, vertex_value.wrapping_add(4), ps2_fsub(sy, ps2_fmul(h, k)));
            let k = lf(c, m + 8);
            sf(c, vertex_value.wrapping_add(8), ps2_fsub(sz, ps2_fmul(h, k)));
            self.r.point(c, end_value)?;
        }
        Some(())
    }
}

/// Copies the current position into the previous positions array (two double words).
#[inline(always)]
fn copy_position(c: &mut Ctx, vertex_value: u32, old_value: u32) {
    let q = c.ld(vertex_value);
    c.wd(old_value, q);
    let q = c.ld(vertex_value.wrapping_add(8));
    c.wd(old_value.wrapping_add(8), q);
}
