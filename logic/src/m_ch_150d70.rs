//! Native ATEL script commands on characters: set fields, motions, sequences, attachments, positions and disposal.
use crate::prelude::*;

mod chr {
    pub const CAMERA_REF: u32 = 0x6c0;
    pub const WAIT_MOTION: u32 = 0x742;
}

mod vec4 {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const W: u32 = 0xc;
}

pub fn native_5013_chr_set_field_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetFieldMode, &[r1.into(), r2.into()]);
    call::<()>(c, F_Ch_SetMotionType, &[r1.into(), r2.into()]);
    0
}

pub fn native_5014_chr_set_shade(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetShade, &[ch.into(), v.into(), n.into()]);
    0
}

pub fn native_5015_chr_set_shade_color(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetShadeCol, &[ch.into(), x.into(), y.into(), z.into(), n.into()]);
    0
}

pub fn native_5016_chr_set_offset(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetOffset, &[r1.into(), r4.into(), r3.into(), r2.into()]);
    0
}

pub fn native_5017_ch_set_grav_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetGravMode, &[r1.into(), r2.into()]);
    0
}

pub fn native_5018_chr_set_motion_speed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetMotionSpeed, &[r1.into(), r2.into()]);
    0
}

pub fn native_5019_chr_play_motion_marks(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 0, 0);
    0
}

pub fn native_501a_chr_play_motion(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 1, 0);
    0
}

pub fn native_501b_chr_set_sequence(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_set_sequence(c, a, ctx, 0);
    0
}

pub fn native_501d_chr_set_sequence(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_set_sequence(c, a, ctx, 0);
    0
}

pub fn native_501e_chr_wait_motion(_c: &mut Ctx) {}

pub fn native_501e_chr_wait_motion_poll(c: &mut Ctx, a: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    if c.i8(ch + chr::WAIT_MOTION) != 0 {
        0
    } else {
        5
    }
}

pub fn native_501f_chr_motion_active(c: &mut Ctx, a: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    if c.i8(ch + chr::WAIT_MOTION) != 0 {
        1
    } else {
        0
    }
}

pub fn native_5020_chr_release_motion2(c: &mut Ctx, a: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ResetMotion, &[ch.into()]);
    0
}

pub fn native_5021_chr_set_motion_speed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetMotionSpeed, &[r1.into(), r2.into()]);
    0
}

pub fn native_5022_chr_set_motion_seq_level(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MotionSetSeqLevel, &[r1.into(), r2.into()]);
    0
}

pub fn native_5023_no_op(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let _ = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    0
}

pub fn native_5024_no_op(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let _ = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    0
}

pub fn native_5025_chr_set_auto_motion(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MotionSetMoves, &[chr.into(), v2.into(), v1.into()]);
    0
}

pub fn native_5026_chr_get_elem_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let bone = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), x_id.into()]);
    let y_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), y_id.into()]);
    let z_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), z_id.into()]);
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
    if ch == 0 {
        return 0;
    }
    with_stack(c, 16, |c, out| {
        call::<()>(c, F_Ch_ElemGetPos, &[ch.into(), bone.into(), 0u32.into(), out.into()]);
        if x_real != 0 {
            let v = c.float(out + vec4::X);
            c.set_float(x_real, v);
        }
        if y_real != 0 {
            let v = c.float(out + vec4::Y);
            c.set_float(y_real, v);
        }
        if z_real != 0 {
            let v = c.float(out + vec4::Z);
            c.set_float(z_real, v);
        }
        0
    })
}

pub fn native_5027_chr_elem_pos_offset(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let fz = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let fy = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let fx = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let bone = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), x_id.into()]);
    let y_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), y_id.into()]);
    let z_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), z_id.into()]);
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
    if ch == 0 {
        return 0;
    }
    with_stack(c, 32, |c, base| {
        let inp = base;
        let out = base + 16;
        c.set_float(inp + vec4::X, fx);
        c.set_float(inp + vec4::Y, fy);
        c.set_float(inp + vec4::Z, fz);
        c.set_float(inp + vec4::W, 1.0);
        call::<()>(c, F_Ch_ElemGetPos, &[ch.into(), bone.into(), inp.into(), out.into()]);
        if x_real != 0 {
            let v = c.float(out + vec4::X);
            c.set_float(x_real, v);
        }
        if y_real != 0 {
            let v = c.float(out + vec4::Y);
            c.set_float(y_real, v);
        }
        if z_real != 0 {
            let v = c.float(out + vec4::Z);
            c.set_float(z_real, v);
        }
        0
    })
}

pub fn native_5028_chr_set_chg_run(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0.0;
    }
    call::<f32>(c, F_Ch_MoveSetChgRun, &[ch.into(), v.into()])
}

pub fn native_5029_chr_set_shadow_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    let r = call::<i32>(c, F_Ch_SetShadowMode, &[ch.into(), v.into()]);
    r as i8 as i32
}

pub fn native_502a_chr_set_distance_cull(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_EnClip, &[chr.into(), v1.into()])
}

pub fn native_502b_no_op(c: &mut Ctx, a: u32) -> i32 {
    let _ = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    0
}

pub fn native_502c_chr_attach_direct(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    if id != -1 {
        let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let target = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
        call::<()>(c, F_Ch_BindToElemDirect, &[ch.into(), target.into(), v.into()]);
    } else {
        call::<()>(c, F_Ch_BindToElemDirect, &[ch.into(), 0u32.into(), 0i32.into()]);
    }
    0
}

pub fn native_502d_chr_attach(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    if id != -1 {
        let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let target = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
        call::<()>(c, F_Ch_BindToElem, &[ch.into(), target.into(), v.into()]);
    } else {
        call::<()>(c, F_Ch_BindToElem, &[ch.into(), 0u32.into(), 0i32.into()]);
    }
    0
}

pub fn native_502e_chr_get_map_id(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let _ = ctx;
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_IdGetMap, &[ch.into()])
}

pub fn native_502f_chr_map_id_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
    if ch == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_IdGetMap, &[ch.into()])
}

pub fn native_5030_chr_get_sound_id(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let _ = ctx;
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_IdGetSound, &[ch.into()])
}

pub fn native_5031_chr_sound_id_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
    if ch == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_IdGetSound, &[ch.into()])
}

pub fn native_5032_chr_play_default_motion(c: &mut Ctx, a: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MotionCancel, &[ch.into()]);
    0
}

pub fn native_5033_chr_fade_alpha(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetTransparent, &[ch.into(), v.into(), n.into()]);
    0
}

pub fn native_5034_chr_set_motion_blend(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MotionSetHokan, &[chr.into(), v1.into()]);
    0
}

pub fn native_5035_chr_get_seq_frame(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let _ = ctx;
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_GetSeqFrame, &[chr.into()])
}

pub fn ch_optpos_get_(c: &mut Ctx, actor: u32, _op: u32, sc: u32, mode: i32) -> i32 {
    let mut bone = 0;
    let z_id = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let y_id = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let x_id = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    if mode == 0 {
        bone = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    }
    let id = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let x_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[actor.into(), x_id.into()]);
    let y_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[actor.into(), y_id.into()]);
    let z_real = call::<u32>(c, F_AtelGetRealVarAdrs, &[actor.into(), z_id.into()]);
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[work.into()]);
    if ch == 0 {
        return 0;
    }
    with_stack(c, 16, |c, pos| {
        match mode {
            0 => call::<()>(c, F_Ch_OptposGet, &[ch.into(), bone.into(), pos.into()]),
            1 => call::<()>(c, F_Ch_OptposGet, &[ch.into(), 0i32.into(), pos.into()]),
            2 => {
                let cam = ch + chr::CAMERA_REF;
                let w0 = c.word(cam);
                c.set_word(pos, w0);
                let w1 = c.word(cam + 4);
                c.set_word(pos + 4, w1);
                let w2 = c.word(cam + 8);
                c.set_word(pos + 8, w2);
                let w3 = c.word(cam + 12);
                c.set_word(pos + 12, w3);
            }
            _ => {}
        }
        if x_real != 0 {
            let v = c.float(pos + vec4::X);
            c.set_float(x_real, v);
        }
        if y_real != 0 {
            let v = c.float(pos + vec4::Y);
            c.set_float(y_real, v);
        }
        if z_real != 0 {
            let v = c.float(pos + vec4::Z);
            c.set_float(z_real, v);
        }
        0
    })
}

pub fn native_5036_chr_get_opt_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ch_optpos_get_(c, a, op, ctx, 0);
    0
}

pub fn native_5037_chr_get_opt_pos0(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ch_optpos_get_(c, a, op, ctx, 1);
    0
}

pub fn native_5038_chr_cam_ref_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ch_optpos_get_(c, a, op, ctx, 2);
    0
}

pub fn native_5039_chr_set_hit_radius_scale(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0.0;
    }
    call::<f32>(c, F_Ch_SetThickness, &[ch.into(), v.into()])
}

pub fn native_503a_chr_set_clip_z(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if ch == 0 {
        return 0.0;
    }
    call::<f32>(c, F_Ch_SetClipZ, &[ch.into(), v.into()])
}

pub fn native_503b_chr_dispose_system_mgrp(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_ChN_DisposeSystemMGRP, &[v2.into(), v1.into()]);
    0
}

pub fn native_503c_chr_dispose_mgrp(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Ch_DisposeMGRP, &[v.into()]);
    0
}

pub fn native_503d_chr_dispose_data(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_ChN_DataDispose, &[v.into(), 1i32.into()]);
    0
}

pub fn native_503e_chr_dispose_data(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_ChN_DataDispose, &[v2.into(), v1.into()]);
    0
}

pub fn native_503f_chr_set_sequence(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetSequence, &[chr.into(), v1.into()]);
    0
}

pub fn native_5040_chr_set_sequence(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetSequence, &[chr.into(), v1.into()]);
    0
}

pub fn atel_chr_play_motion_by_mode(c: &mut Ctx, actor: u32, sc: u32, mode: i32, other: i32) -> i32 {
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let v3 = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let v4 = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let v5 = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
    let ch = if other != 0 {
        let id = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), sc.into()]);
        let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        call::<u32>(c, F_AtelGetCharHandle, &[work.into()])
    } else {
        call::<u32>(c, F_AtelGetCharHandle, &[actor.into()])
    };
    if ch == 0 {
        return 0;
    }
    match mode {
        0 => call::<()>(
            c,
            F_Chr_PlayMotionMarks,
            &[ch.into(), v5.into(), v4.into(), v3.into(), v2.into(), v1.into()],
        ),
        1 => call::<()>(
            c,
            F_Ch_MotionSetLow2,
            &[ch.into(), v5.into(), v4.into(), v3.into(), v2.into(), v1.into()],
        ),
        2 => call::<()>(
            c,
            F_Chr_PlayMotionInclEnd,
            &[ch.into(), v5.into(), v4.into(), v3.into(), v2.into(), v1.into()],
        ),
        _ => {}
    }
    0
}

pub fn native_5041_chr_play_motion_marks(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 0, 0);
    0
}

pub fn native_5042_chr_play_motion2(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 1, 0);
    0
}

pub fn native_5043_chr_play_marks_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 0, 1);
    0
}

pub fn native_5044_chr_play_motion_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 1, 1);
    0
}

pub fn native_5045_chr_play_marks_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 0, 1);
    0
}

pub fn native_5046_chr_play_motion_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_play_motion_by_mode(c, a, ctx, 1, 1);
    0
}

pub fn atel_chr_set_sequence(c: &mut Ctx, mut a: u32, ctx: u32, other: i32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if other != 0 {
        let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    }
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if ch == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetSequence, &[ch.into(), v.into()]);
    0
}

pub fn native_5047_chr_set_sequence_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_set_sequence(c, a, ctx, 1);
    0
}

pub fn native_5048_chr_set_sequence_of(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    atel_chr_set_sequence(c, a, ctx, 1);
    0
}

pub fn native_5049_chr_wait_motion_of(c: &mut Ctx, a: u32, work: u32, ctx: u32) {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let target = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ch = call::<u32>(c, F_AtelGetCharHandle, &[target.into()]);
    c.set_word(work, ch);
}

pub fn native_5049_chr_wait_motion_of_poll(c: &mut Ctx, _a: u32, work: u32) -> i32 {
    let ch = c.word(work);
    if ch == 0 {
        return 0;
    }
    if c.i8(ch + chr::WAIT_MOTION) != 0 {
        0
    } else {
        5
    }
}

game! {
    F_Native_5013_ChrSetFieldMode => native_5013_chr_set_field_mode(u32, u32, u32) -> i32;
    F_Native_5014_ChrSetShade => native_5014_chr_set_shade(u32, u32, u32) -> i32;
    F_Native_5015_ChrSetShadeColor => native_5015_chr_set_shade_color(u32, u32, u32) -> i32;
    F_Native_5016_ChrSetOffset => native_5016_chr_set_offset(u32, u32, u32) -> i32;
    F_Native_5017_chSetGravMode => native_5017_ch_set_grav_mode(u32, u32, u32) -> i32;
    F_Native_5018_ChrSetMotionSpeed => native_5018_chr_set_motion_speed(u32, u32, u32) -> i32;
    F_Native_5019_ChrPlayMotionMarks => native_5019_chr_play_motion_marks(u32, u32, u32) -> i32;
    F_Native_501a_ChrPlayMotion => native_501a_chr_play_motion(u32, u32, u32) -> i32;
    F_Native_501b_ChrSetSequence => native_501b_chr_set_sequence(u32, u32, u32) -> i32;
    F_Native_501d_ChrSetSequence => native_501d_chr_set_sequence(u32, u32, u32) -> i32;
    F_Native_501e_ChrWaitMotion => native_501e_chr_wait_motion();
    F_Native_501e_ChrWaitMotion_Poll => native_501e_chr_wait_motion_poll(u32) -> i32;
    F_Native_501f_ChrMotionActive => native_501f_chr_motion_active(u32) -> i32;
    F_Native_5020_ChrReleaseMotion2 => native_5020_chr_release_motion2(u32) -> i32;
    F_Native_5021_ChrSetMotionSpeed => native_5021_chr_set_motion_speed(u32, u32, u32) -> i32;
    F_Native_5022_ChrSetMotionSeqLevel => native_5022_chr_set_motion_seq_level(u32, u32, u32) -> i32;
    F_Native_5023_NoOp => native_5023_no_op(u32, u32, u32) -> i32;
    F_Native_5024_NoOp => native_5024_no_op(u32, u32, u32) -> i32;
    F_Native_5025_ChrSetAutoMotion => native_5025_chr_set_auto_motion(u32, u32, u32) -> i32;
    F_Native_5026_ChrGetElemPos => native_5026_chr_get_elem_pos(u32, u32, u32) -> i32;
    F_Native_5027_ChrElemPosOffset => native_5027_chr_elem_pos_offset(u32, u32, u32) -> i32;
    F_Native_5028_ChrSetChgRun => native_5028_chr_set_chg_run(u32, u32, u32) -> f32;
    F_Native_5029_ChrSetShadowMode => native_5029_chr_set_shadow_mode(u32, u32, u32) -> i32;
    F_Native_502a_ChrSetDistanceCull => native_502a_chr_set_distance_cull(u32, u32, u32) -> i32;
    F_Native_502b_NoOp => native_502b_no_op(u32) -> i32;
    F_Native_502c_ChrAttachDirect => native_502c_chr_attach_direct(u32, u32, u32) -> i32;
    F_Native_502d_ChrAttach => native_502d_chr_attach(u32, u32, u32) -> i32;
    F_Native_502e_ChrGetMapId => native_502e_chr_get_map_id(u32, u32, u32) -> i32;
    F_Native_502f_ChrMapIdOf => native_502f_chr_map_id_of(u32, u32, u32) -> i32;
    F_Native_5030_ChrGetSoundId => native_5030_chr_get_sound_id(u32, u32, u32) -> i32;
    F_Native_5031_ChrSoundIdOf => native_5031_chr_sound_id_of(u32, u32, u32) -> i32;
    F_Native_5032_ChrPlayDefaultMotion => native_5032_chr_play_default_motion(u32) -> i32;
    F_Native_5033_ChrFadeAlpha => native_5033_chr_fade_alpha(u32, u32, u32) -> i32;
    F_Native_5034_ChrSetMotionBlend => native_5034_chr_set_motion_blend(u32, u32, u32) -> i32;
    F_Native_5035_ChrGetSeqFrame => native_5035_chr_get_seq_frame(u32, u32, u32) -> i32;
    F_Ch_OptposGet_ => ch_optpos_get_(u32, u32, u32, i32) -> i32;
    F_Native_5036_ChrGetOptPos => native_5036_chr_get_opt_pos(u32, u32, u32) -> i32;
    F_Native_5037_ChrGetOptPos0 => native_5037_chr_get_opt_pos0(u32, u32, u32) -> i32;
    F_Native_5038_ChrCamRefPos => native_5038_chr_cam_ref_pos(u32, u32, u32) -> i32;
    F_Native_5039_ChrSetHitRadiusScale => native_5039_chr_set_hit_radius_scale(u32, u32, u32) -> f32;
    F_Native_503a_ChrSetClipZ => native_503a_chr_set_clip_z(u32, u32, u32) -> f32;
    F_Native_503b_ChrDisposeSystemMgrp => native_503b_chr_dispose_system_mgrp(u32, u32, u32) -> i32;
    F_Native_503c_ChrDisposeMgrp => native_503c_chr_dispose_mgrp(u32, u32, u32) -> i32;
    F_Native_503d_ChrDisposeData => native_503d_chr_dispose_data(u32, u32, u32) -> i32;
    F_Native_503e_ChrDisposeData => native_503e_chr_dispose_data(u32, u32, u32) -> i32;
    F_Native_503f_ChrSetSequence => native_503f_chr_set_sequence(u32, u32, u32) -> i32;
    F_Native_5040_ChrSetSequence => native_5040_chr_set_sequence(u32, u32, u32) -> i32;
    F_Atel_ChrPlayMotionByMode => atel_chr_play_motion_by_mode(u32, u32, i32, i32) -> i32;
    F_Native_5041_ChrPlayMotionMarks => native_5041_chr_play_motion_marks(u32, u32, u32) -> i32;
    F_Native_5042_ChrPlayMotion2 => native_5042_chr_play_motion2(u32, u32, u32) -> i32;
    F_Native_5043_ChrPlayMarksOf => native_5043_chr_play_marks_of(u32, u32, u32) -> i32;
    F_Native_5044_ChrPlayMotionOf => native_5044_chr_play_motion_of(u32, u32, u32) -> i32;
    F_Native_5045_ChrPlayMarksOf => native_5045_chr_play_marks_of(u32, u32, u32) -> i32;
    F_Native_5046_ChrPlayMotionOf => native_5046_chr_play_motion_of(u32, u32, u32) -> i32;
    F_Atel_ChrSetSequence => atel_chr_set_sequence(u32, u32, i32) -> i32;
    F_Native_5047_ChrSetSequenceOf => native_5047_chr_set_sequence_of(u32, u32, u32) -> i32;
    F_Native_5048_ChrSetSequenceOf => native_5048_chr_set_sequence_of(u32, u32, u32) -> i32;
    F_Native_5049_ChrWaitMotionOf => native_5049_chr_wait_motion_of(u32, u32, u32);
    F_Native_5049_ChrWaitMotionOf_Poll => native_5049_chr_wait_motion_of_poll(u32, u32) -> i32;
}
