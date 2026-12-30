//! Atel script opcodes: bind an actor to a character, camera, group or object, attach models to an actor, and set its positions and targets.
use crate::prelude::*;

mod actor {
    pub const ID: u32 = 0x2e;
    pub const SLOT_IDX: u32 = 0x32;
    pub const FLAGS34: u32 = 0x34;
    pub const FLAGS38: u32 = 0x38;
    pub const CHARACTER: u32 = 0x9c;
    pub const BINDING_ID: u32 = 0xa8;
    pub const BINDING_TYPE: u32 = 0xaa;
    pub const SOUND_ID: u32 = 0xaf;
    pub const ATTACHMENTS: u32 = 0xaf4;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
}

/// Offsets inside `Actor::attachments`.
mod attachments {
    /// ActorAttachment[4]: characters in entries 0 and 1, element values in entries 2 and 3.
    pub const ENTRIES: u32 = 0x0;
    pub const MODEL_IDS: u32 = 0x10;
    /// ActorClipFlags[2]: bit 0 = enabled, bit 1 = mode.
    pub const CLIP_FLAGS: u32 = 0x14;
}

mod pos {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const MOVE_YAW: u32 = 0x20;
}

mod bind {
    pub const NONE: u8 = 0;
    pub const CHARACTER: u8 = 1;
    pub const CAMERA: u8 = 2;
    pub const GROUP: u8 = 4;
    pub const DOBJ: u8 = 5;
}

mod ev_game {
    pub const CONTROLLER_ID: u32 = 0x1a;
}

mod op_state {
    pub const CHARACTER: u32 = 0x0;
    pub const PHASE: u32 = 0x4;
}

mod sysvt {
    pub const F8: u32 = 0x8;
}

pub fn native_0007_chr_detach_model(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelBindElemOff, &[a.into(), v.into()]);
    1
}

pub fn native_019d_bind_off(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let temp_20 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let temp_3 = c.u8(a + actor::BINDING_TYPE);
    match temp_3 {
        0 | 3 => {}
        4 | 5 => call::<()>(c, F_AtelSetBindObject, &[a.into()]),
        1 => {
            if c.word(a + actor::CHARACTER) != 0 {
                for var_17 in 0..2i32 {
                    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), var_17.into()]);
                    native_0007_chr_detach_model(c, a, op, ctx);
                }
                let ch = c.word(a + actor::CHARACTER);
                call::<()>(c, F_TkCh_Dispose, &[ch.into()]);
                let flags = c.int(a + actor::FLAGS38) & !0x10;
                c.set_int(a + actor::FLAGS38, flags);
                if temp_20 != 0 {
                    let id = c.u16(a + actor::BINDING_ID);
                    call::<i32>(c, F_ChN_DataDispose, &[id.into(), 0.into()]);
                    let temp_5 = c.u16(a + actor::BINDING_ID);
                    call::<i32>(c, F_printf, &[g_AtelChNDataDisposeFmt.into(), temp_5.into(), temp_5.into()]);
                }
                c.set_word(a + actor::CHARACTER, 0);
            }
        }
        2 => call::<()>(c, F_MsBindOffCamera, &[a.into()]),
        _ => {}
    }
    c.set_u8(a + actor::BINDING_TYPE, bind::NONE);
    c.set_u16(a + actor::BINDING_ID, 0);
    0
}

pub fn native_0005_worker_detach(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), 0.into()]);
    native_019d_bind_off(c, a, op, ctx)
}

pub fn native_0001_set_model(c: &mut Ctx, actor: u32, op: u32, script: u32) -> i32 {
    let game = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let state = call::<u32>(c, F_AtelGetPosWorkAdrs, &[actor.into()]);
    native_0005_worker_detach(c, actor, op, script);
    let resource = call::<i32>(c, F_AtelPopStackInteger, &[actor.into(), script.into()]);
    let id = c.u16(actor + actor::ID);
    let chr = call::<u32>(c, F_TkCh_Allocate2, &[resource.into(), id.into()]);
    c.set_word(actor + actor::CHARACTER, chr);
    call::<()>(c, F_TkChSetBattleChrNum, &[actor.into()]);
    let chr = c.word(actor + actor::CHARACTER);
    let sound_id = c.u8(actor + actor::SOUND_ID);
    call::<()>(c, F_Ch_SoundSetId, &[chr.into(), sound_id.into()]);
    let chr = c.word(actor + actor::CHARACTER);
    let move_yaw = c.float(state + pos::MOVE_YAW);
    call::<()>(c, F_Ch_SetDirF, &[chr.into(), move_yaw.into()]);
    let chr = c.word(actor + actor::CHARACTER);
    let move_yaw = c.float(state + pos::MOVE_YAW);
    call::<()>(c, F_Ch_SetRot, &[chr.into(), move_yaw.into()]);
    c.set_u16(actor + actor::BINDING_ID, resource as u16);
    c.set_u8(actor + actor::BINDING_TYPE, bind::CHARACTER);
    let x = c.float(state + pos::X);
    let y = c.float(state + pos::Y);
    let z = c.float(state + pos::Z);
    call::<()>(c, F_AtelSetPos3d, &[actor.into(), 0.into(), x.into(), y.into(), z.into()]);
    if c.u16(game + ev_game::CONTROLLER_ID) == 0 {
        if c.u8(actor + actor::BINDING_TYPE) == bind::CHARACTER {
            let chr = c.word(actor + actor::CHARACTER);
            if chr != 0 {
                let sound_id = c.u8(actor + actor::SOUND_ID);
                call::<()>(c, F_Ch_SoundSetId, &[chr.into(), sound_id.into()]);
            }
        }
        let sound_id = c.u8(actor + actor::SOUND_ID) as i32;
        let id = c.u16(actor + actor::ID) as i32;
        call::<()>(c, F_SndEventSetPcToActorFoot, &[sound_id.into(), id.into()]);
    }
    if (c.int(actor + actor::FLAGS38) & 0x20) != 0 {
        call::<()>(c, F_AtelBindEff2On, &[actor.into(), 0.into()]);
    }
    if (c.int(actor + actor::FLAGS38) & 0x40) != 0 {
        call::<()>(c, F_AtelBindEff2On, &[actor.into(), 1.into()]);
    }
    if (c.int(actor + actor::FLAGS38) & 0x80) != 0 {
        call::<()>(c, F_AtelBindEff2On, &[actor.into(), 2.into()]);
    }
    0
}

pub fn native_0134_chr_load_alias(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    native_0001_set_model(c, a, op, ctx)
}

pub fn native_0203_chr_load_model(c: &mut Ctx, a: u32, out: u32, ctx: u32) {
    let character = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(out + op_state::CHARACTER, character);
    c.set_int(out + op_state::PHASE, 0);
}

pub fn native_0203_chr_load_model_poll(c: &mut Ctx, a: u32, st: u32) -> i32 {
    let mut r = 0;
    let vt = call::<u32>(c, F_GetCD, &[]);
    let chr = c.int(st + op_state::CHARACTER);
    let mut state = c.int(st + op_state::PHASE);
    'sw: {
        if state == 0 {
            if call::<u32>(c, F_AtelGetBindMaskStatus, &[]) != 0 {
                break 'sw;
            }
            state = 1;
        }
        if state == 1 {
            let f8 = c.word(vt + sysvt::F8);
            if call::<i32>(c, f8, &[1.into()]) != 0 {
                break 'sw;
            }
            if call::<i32>(c, F_TkSndReportStatus, &[]) != 0 {
                break 'sw;
            }
            if call::<i32>(c, F_MovieIsActive, &[]) != 0 {
                break 'sw;
            }
            let id = c.u16(a + actor::ID);
            call::<()>(c, F_Atel_SetBindMask, &[id.into()]);
            state = 2;
        }
        if state == 2 {
            call::<()>(c, F_ChN_ReadSystemMGRPstart, &[chr.into(), 0.into()]);
            state = 3;
        }
        if state == 3 {
            if call::<i32>(c, F_ChN_ReadSystemMGRPsync, &[chr.into(), 0.into()]) == 1 {
                break 'sw;
            }
            call::<i32>(c, F_Ch_DataRead, &[chr.into()]);
            state = 4;
        }
        if state == 4 {
            r = 5;
            if call::<i32>(c, F_Ch_DataReadSync, &[chr.into()]) == 1 {
                r = 0;
            }
        }
    }
    c.set_int(st + op_state::PHASE, state);
    r
}

pub fn native_0203_chr_load_model_result(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let ch = c.int(op + op_state::CHARACTER);
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), ch.into()]);
    let r = native_0001_set_model(c, a, op, ctx);
    let id = c.u16(a + actor::ID);
    call::<()>(c, F_Atel_ClearBindMask, &[id.into()]);
    r
}

pub fn native_0006_chr_attach_model(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let element_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let model_id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let slot = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) as u32;
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), slot.into()]);
    native_0007_chr_detach_model(c, a, op, ctx);
    if c.word(a + actor::CHARACTER) == 0 {
        return 0;
    }
    if model_id == 0 {
        return 0;
    }
    let character = call::<u32>(c, F_TkCh_Allocate, &[model_id.into()]);
    let att = a + actor::ATTACHMENTS;
    let characters = att + attachments::ENTRIES;
    let elements = characters + 8;
    let character_entry = characters.wrapping_add(slot.wrapping_mul(4));
    let element_entry = elements.wrapping_add(slot.wrapping_mul(4));
    c.set_word(character_entry, character);
    c.set_int(element_entry, element_id);
    let ch = c.word(character_entry);
    call::<()>(c, F_Ch_SoundSetId, &[ch.into(), 0xF.into()]);
    if c.word(character_entry) != 0 {
        let ch = c.word(character_entry);
        let bind_id = c.u16(a + actor::BINDING_ID);
        let elem_value = c.int(element_entry);
        let owner = c.word(a + actor::CHARACTER);
        call::<()>(c, F_TkCh_BindToElem, &[bind_id.into(), ch.into(), owner.into(), elem_value.into(), slot.into()]);
        let ch = c.word(character_entry);
        call::<()>(c, F_Ch_SetGravMode, &[ch.into(), 0.into()]);
        let ch = c.word(character_entry);
        call::<()>(c, F_Ch_EnMapID, &[ch.into(), 0.into()]);
        let ch = c.word(character_entry);
        call::<i32>(c, F_Ch_SetShadowMode, &[ch.into(), 0.into()]) as i8;
        let clip = att.wrapping_add(attachments::CLIP_FLAGS).wrapping_add(slot.wrapping_mul(4));
        let enabled = c.word(clip) & 1;
        let ch = c.word(character_entry);
        call::<i32>(c, F_Ch_EnClip, &[ch.into(), enabled.into()]);
        let mode = (c.word(clip) >> 1) & 1;
        let ch = c.word(character_entry);
        call::<()>(c, F_Ch_Vu1SetClipmode, &[ch.into(), mode.into()]);
        let mask = c.u16(a + actor::ATTACHMENT_MASK) | (1u32.wrapping_shl(slot) as u16);
        c.set_u16(a + actor::ATTACHMENT_MASK, mask);
        let model_addr = att.wrapping_add(attachments::MODEL_IDS).wrapping_add(slot.wrapping_mul(2));
        c.set_u16(model_addr, model_id as u16);
    }
    1
}

pub fn native_0002_attach_camera(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let m = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    native_0005_worker_detach(c, a, op, ctx);
    c.set_u8(a + actor::BINDING_TYPE, bind::CAMERA);
    c.set_u16(a + actor::BINDING_ID, m as u16);
    call::<i32>(c, F_MsBindCamera, &[a.into(), m.into(), n.into()]);
    if m == 1 {
        let flags = c.int(a + actor::FLAGS34) | 0x100000;
        c.set_int(a + actor::FLAGS34, flags);
    } else {
        let flags = c.int(a + actor::FLAGS34) & !0x100000;
        c.set_int(a + actor::FLAGS34, flags);
    }
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), 2.into()]);
    call::<i32>(c, F_Native_007f_SetTriggerMode, &[a.into(), op.into(), ctx.into()]);
    0
}

pub fn native_0003_worker_set_type3(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_u16(a + actor::BINDING_ID, v as u16);
    c.set_u8(a + actor::BINDING_TYPE, 3);
    0
}

pub fn native_0004_worker_set_type4(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_u16(a + actor::BINDING_ID, v as u16);
    c.set_u8(a + actor::BINDING_TYPE, bind::GROUP);
    0
}

pub fn native_0197_worker_attach_dobj(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_u16(a + actor::BINDING_ID, v as u16);
    c.set_u8(a + actor::BINDING_TYPE, bind::DOBJ);
    0
}

pub fn native_0008_no_op(_c: &mut Ctx) -> i32 {
    0
}

pub fn native_0017_set_arrive_radius(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let slot = c.u8(a + actor::SLOT_IDX);
    call::<()>(c, F_AtelSetMoveArrivalRadius, &[a.into(), slot.into(), v.into()]);
    v
}

pub fn native_0009_chr_get_handle(c: &mut Ctx, a: u32) -> u32 {
    call::<u32>(c, F_AtelGetCharHandle, &[a.into()])
}

pub fn native_000a_get_binding_type(c: &mut Ctx, a: u32) -> u8 {
    c.u8(a + actor::BINDING_TYPE)
}

pub fn native_000b_get_binding_id(c: &mut Ctx, a: u32) -> u16 {
    c.u16(a + actor::BINDING_ID)
}

pub fn native_0076_get_own_worker_type(c: &mut Ctx, a: u32) -> i32 {
    let id = c.u16(a + actor::ID);
    call::<i32>(c, F_AtelGetActorType, &[id.into()])
}

pub fn native_000c_sg_set_player(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_SetPlayer, &[v.into()]);
    v
}

pub fn native_0012_set_pos_xz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetPos, &[a.into(), 0.into(), x.into(), z.into()]);
    0
}

pub fn native_0013_set_pos_xyz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetPos3d, &[a.into(), 0.into(), x.into(), y.into(), z.into()]);
    0
}

pub fn native_0125_set_pos_xz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetPos, &[a.into(), 1.into(), x.into(), z.into()]);
    0
}

pub fn native_0126_set_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetPos3d, &[a.into(), 1.into(), x.into(), y.into(), z.into()]);
    0
}

pub fn native_0014_move_target_xz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Atel_SetLevelVectorsXZ, &[a.into(), x.into(), z.into()]);
    0
}

pub fn native_0015_move_set_target(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Atel_SetLevelVectors, &[a.into(), x.into(), y.into(), z.into()]);
    0
}

pub fn native_003b_move_set_target_worker(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Atel_SetLevelTarget, &[a.into(), v.into()]);
    0
}

pub fn native_003c_turn_to_worker(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Atel_TurnToWorker, &[a.into(), v.into()]);
    0
}

game! {
    F_Native_0007_ChrDetachModel => native_0007_chr_detach_model(u32, u32, u32) -> i32;
    F_Native_019d_BindOff => native_019d_bind_off(u32, u32, u32) -> i32;
    F_Native_0005_WorkerDetach => native_0005_worker_detach(u32, u32, u32) -> i32;
    F_Native_0001_SetModel => native_0001_set_model(u32, u32, u32) -> i32;
    F_Native_0134_ChrLoadAlias => native_0134_chr_load_alias(u32, u32, u32) -> i32;
    F_Native_0203_ChrLoadModel => native_0203_chr_load_model(u32, u32, u32);
    F_Native_0203_ChrLoadModel_Poll => native_0203_chr_load_model_poll(u32, u32) -> i32;
    F_Native_0203_ChrLoadModel_Result => native_0203_chr_load_model_result(u32, u32, u32) -> i32;
    F_Native_0006_ChrAttachModel => native_0006_chr_attach_model(u32, u32, u32) -> i32;
    F_Native_0002_AttachCamera => native_0002_attach_camera(u32, u32, u32) -> i32;
    F_Native_0003_WorkerSetType3 => native_0003_worker_set_type3(u32, u32, u32) -> i32;
    F_Native_0004_WorkerSetType4 => native_0004_worker_set_type4(u32, u32, u32) -> i32;
    F_Native_0197_WorkerAttachDobj => native_0197_worker_attach_dobj(u32, u32, u32) -> i32;
    F_Native_0008_NoOp => native_0008_no_op() -> i32;
    F_Native_0017_SetArriveRadius => native_0017_set_arrive_radius(u32, u32, u32) -> f32;
    F_Native_0009_ChrGetHandle => native_0009_chr_get_handle(u32) -> u32;
    F_Native_000a_GetBindingType => native_000a_get_binding_type(u32) -> u8;
    F_Native_000b_GetBindingId => native_000b_get_binding_id(u32) -> u16;
    F_Native_0076_GetOwnWorkerType => native_0076_get_own_worker_type(u32) -> i32;
    F_Native_000c_SgSetPlayer => native_000c_sg_set_player(u32, u32, u32) -> i32;
    F_Native_0012_SetPosXZ => native_0012_set_pos_xz(u32, u32, u32) -> i32;
    F_Native_0013_SetPosXYZ => native_0013_set_pos_xyz(u32, u32, u32) -> i32;
    F_Native_0125_SetPosXZ => native_0125_set_pos_xz(u32, u32, u32) -> i32;
    F_Native_0126_SetPos => native_0126_set_pos(u32, u32, u32) -> i32;
    F_Native_0014_MoveTargetXZ => native_0014_move_target_xz(u32, u32, u32) -> i32;
    F_Native_0015_MoveSetTarget => native_0015_move_set_target(u32, u32, u32) -> i32;
    F_Native_003b_MoveSetTargetWorker => native_003b_move_set_target_worker(u32, u32, u32) -> i32;
    F_Native_003c_TurnToWorker => native_003c_turn_to_worker(u32, u32, u32) -> i32;
}
