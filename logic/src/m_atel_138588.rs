//! Atel script helpers: love parameters, bind and effect flags, separate sounds, map loads,
//! the expansion tables of script blobs, the camera and system entries of actors, and the current control work.
use crate::prelude::*;

/// EvGameState fields.
mod ev {
    pub const FLAGS_W: u32 = 0x0;
    pub const H4: u32 = 0x4;
    pub const H6: u32 = 0x6;
    pub const SCRIPT: u32 = 0x48;
    pub const LAST_LOVE_PARAM_ID: u32 = 0x1e7;
    pub const SEP_HEADER: u32 = 0x204;
    pub const F210_W: u32 = 0x210;
    pub const SIZE: u32 = 0x238;
}

/// Actor fields.
mod actor {
    pub const HDR: u32 = 0x0;
    pub const BLOB: u32 = 0x4;
    pub const FLAGS34: u32 = 0x34;
    pub const FLAGS38: u32 = 0x38;
    pub const CAMERA_HANDLE: u32 = 0x3c;
    pub const BOUND_PC_ID: u32 = 0x40;
    pub const SYSTEM_ENTRIES: u32 = 0x44;
    pub const CHARACTER: u32 = 0x9c;
}

mod actor_hdr {
    pub const TYPE: u32 = 0x0;
}

/// SaveData fields.
mod save {
    pub const CONTROL10: u32 = 0x10;
    pub const SCRIPT_FLAGS: u32 = 0x18;
    pub const EFFECT_MODE: u32 = 0x28;
    pub const LOVE_PARAMS: u32 = 0x2c;
    pub const LOVE_EVENT_BITS: u32 = 0x4c;
    pub const PLAY_SECONDS: u32 = 0xbc;
}

/// ScrBlobQ fields.
mod blob {
    pub const CAMERA_OFFSET: u32 = 0x4;
    pub const CAMERA_END: u32 = 0x8;
    pub const EXPANSION_OFFSET: u32 = 0x2c;
}

/// AtelExpansion fields.
mod expansion {
    pub const ADD_CHR: u32 = 0x4;
    pub const W8: u32 = 0x8;
    pub const ACTORS_OFFSET: u32 = 0xc;
    pub const W10: u32 = 0x10;
    pub const GUIDE_ROTATION: u32 = 0x14;
    pub const GUIDE_ACTORS_OFFSET: u32 = 0x18;
    pub const FOOT_OFFSET0: u32 = 0x1c;
    pub const FOOT_OFFSET1: u32 = 0x20;
    pub const SOUND_TABLE_OFFSET: u32 = 0x24;
    pub const LIST_OFFSET: u32 = 0x28;
    pub const FOOT_WORK_OFFSET: u32 = 0x2c;
    pub const FOOT_OFFSET2: u32 = 0x30;
    pub const FOOT_OFFSET3: u32 = 0x34;
    pub const MUSIC: u32 = 0x38;
    pub const EXTRA_OFFSET: u32 = 0x3c;
}

/// AtelExpansionExtra fields.
mod expansion_extra {
    pub const KEY_TABLE_OFFSET: u32 = 0x4;
    pub const SOUND_EVENT_OFFSET: u32 = 0x8;
    pub const LOCALIZED_MAPS_OFFSET: u32 = 0xc;
    pub const GUIDE_ROTATIONS: u32 = 0x44;
}

/// AtelActorTable: count, then entries of { id, flags }.
mod actor_table {
    pub const COUNT: u32 = 0x0;
    pub const ENTRIES: u32 = 0x4;
    pub const ENTRY_SIZE: u32 = 0xc;
    pub const ID: u32 = 0x0;
    pub const FLAGS: u32 = 0x4;
}

/// AtelGuideActors: count, then entries of { flags, actorId }.
mod guide_actors {
    pub const COUNT: u32 = 0x0;
    pub const ENTRIES: u32 = 0x4;
    pub const ENTRY_SIZE: u32 = 0xc;
    pub const FLAGS: u32 = 0x0;
    pub const ACTOR_ID: u32 = 0x4;
}

mod sound_table {
    pub const COUNT: u32 = 0x0;
}

/// AtelKeyTable: count, then entries of { key, key2, value }.
mod key_table {
    pub const COUNT: u32 = 0x0;
    pub const ENTRIES: u32 = 0x4;
    pub const ENTRY_SIZE: u32 = 0x8;
    pub const KEY: u32 = 0x0;
    pub const KEY2: u32 = 0x2;
}

mod cam_info {
    pub const MAP_INDEX: u32 = 0x0;
    pub const SIZE: u32 = 0x20;
}

mod sys_entries {
    pub const ENTRY: u32 = 0x0;
}

/// BgSepEntry: { id, flags }.
mod sep_load {
    pub const ID: u32 = 0x0;
    pub const FLAGS: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

const SYSTEM_EVENT_COUNT: i32 = 8;

pub fn atel_clear_love_param_disable(c: &mut Ctx) {
    c.set_word(g_AtelLoveParamDisable, 0);
}

pub fn atel_get_love_param_disable(c: &mut Ctx) -> u32 {
    c.word(g_AtelLoveParamDisable)
}

pub fn atel_set_love_param_disable(c: &mut Ctx, bit: i32, on: i32) {
    if bit < 8 {
        if on != 0 {
            let v = c.word(g_AtelLoveParamDisable) | 1u32.wrapping_shl(bit as u32);
            c.set_word(g_AtelLoveParamDisable, v);
        } else {
            let v = c.word(g_AtelLoveParamDisable) & !(1u32.wrapping_shl(bit as u32));
            c.set_word(g_AtelLoveParamDisable, v);
        }
    }
}

pub fn atel_update_bind_mask_union(c: &mut Ctx) {
    c.set_word(g_AtelBindMaskUnion, 0);
    for i in 0..16u32 {
        let v = c.word(g_AtelBindMaskUnion) | c.word(g_AtelBindMask + i * 4);
        c.set_word(g_AtelBindMaskUnion, v);
    }
}

pub fn atel_get_bind_mask_status(c: &mut Ctx) -> u32 {
    c.word(g_AtelBindMaskUnion)
}

pub fn atel_set_bind_mask(c: &mut Ctx, id: i32) {
    if id < 0x200 {
        let a = g_AtelBindMask.wrapping_add(((id / 32) as u32).wrapping_mul(4));
        let v = c.word(a) | 1u32.wrapping_shl((id % 32) as u32);
        c.set_word(a, v);
        atel_update_bind_mask_union(c);
    }
}

pub fn atel_clear_bind_mask(c: &mut Ctx, id: i32) {
    if id < 0x200 {
        let a = g_AtelBindMask.wrapping_add(((id / 32) as u32).wrapping_mul(4));
        let v = c.word(a) & !(1u32.wrapping_shl((id % 32) as u32));
        c.set_word(a, v);
        atel_update_bind_mask_union(c);
    }
}

pub fn atel_all_clear_bind_mask(c: &mut Ctx) {
    for i in (0..16u32).rev() {
        c.set_word(g_AtelBindMask + i * 4, 0);
    }
    atel_update_bind_mask_union(c);
}

pub fn atel_sum_menu_link_dummies(c: &mut Ctx) -> i32 {
    let mut n = c.int(g_TkMenuSummonLinkDummy);
    n = n.wrapping_add(c.int(g_TkMenuEquipLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuLoadLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuLimitLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuStatusLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuKaizouLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuNameEntryLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuConfigLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuWShopLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuIShopLinkDummy));
    n = n.wrapping_add(c.int(g_TkMenuTutoLinkDummy));
    n
}

pub fn atel_get_version(_c: &mut Ctx) -> u32 {
    g_AtelVersionString
}

pub fn atel_regist_battle_end_movie_fadeout(c: &mut Ctx, a: i32, b: i32, wait: i32) {
    c.set_int(g_AtelBattleEndMovieFadeoutTime, a);
    c.set_int(g_AtelBattleEndMovieFadeoutFrames, b);
    c.set_int(g_AtelBattleEndMovieFadeoutWait, wait);
}

pub fn atel_clear_sep_queue(c: &mut Ctx) {
    c.set_int(g_AtelSepQueueCount, 0);
}

pub fn atel_push_sep_queue(c: &mut Ctx, a: i32, b: i32) {
    let i = c.int(g_AtelSepQueueCount);
    c.set_int(g_AtelSepQueueIds.wrapping_add((i as u32).wrapping_mul(4)), a);
    c.set_int(g_AtelSepQueueFades.wrapping_add((i as u32).wrapping_mul(4)), b);
    c.set_int(g_AtelSepQueueCount, i.wrapping_add(1));
}

pub fn atel_fade_out_queued_seps(c: &mut Ctx) {
    let mut i: i32 = 0;
    while i < c.int(g_AtelSepQueueCount) {
        let id = c.int(g_AtelSepQueueIds.wrapping_add((i as u32).wrapping_mul(4)));
        let fade = c.int(g_AtelSepQueueFades.wrapping_add((i as u32).wrapping_mul(4)));
        call::<()>(c, F_SndSepVolumeFadeOut, &[id.into(), fade.into()]);
        i += 1;
    }
    atel_clear_sep_queue(c);
}

pub fn atel_bind_eff2_on(c: &mut Ctx, a: u32, mode: i32) {
    let ch = c.word(a + actor::CHARACTER);
    call::<()>(c, F_op_et_bindeff2, &[ch.into()]);
    let ch = c.word(a + actor::CHARACTER);
    call::<i32>(c, F_op_et_bindeff2_draw_on, &[ch.into()]);
    match mode {
        0 => {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_op_et_bindeff2_walk_on, &[ch.into()]);
            let f = c.int(a + actor::FLAGS38);
            c.set_int(a + actor::FLAGS38, f | 0x20);
        }
        1 => {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_op_et_bindeff2_breath_on, &[ch.into()]);
            let f = c.int(a + actor::FLAGS38);
            c.set_int(a + actor::FLAGS38, f | 0x40);
        }
        2 => {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_op_et_bindeff2_water_on, &[ch.into()]);
            let f = c.int(a + actor::FLAGS38);
            c.set_int(a + actor::FLAGS38, f | 0x80);
        }
        _ => {}
    }
}

pub fn atel_bind_eff2_off_some(c: &mut Ctx, a: u32, mode: i32) {
    match mode {
        0 => {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_op_et_bindeff2_walk_off, &[ch.into()]);
            let f = c.int(a + actor::FLAGS38);
            c.set_int(a + actor::FLAGS38, f & !0x20);
        }
        1 => {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_op_et_bindeff2_breath_off, &[ch.into()]);
            let f = c.int(a + actor::FLAGS38);
            c.set_int(a + actor::FLAGS38, f & !0x40);
        }
        2 => {
            let ch = c.word(a + actor::CHARACTER);
            call::<()>(c, F_op_et_bindeff2_water_off, &[ch.into()]);
            let f = c.int(a + actor::FLAGS38);
            c.set_int(a + actor::FLAGS38, f & !0x80);
        }
        _ => {}
    }
    if (c.int(a + actor::FLAGS38) & 0xE0) == 0 {
        let ch = c.word(a + actor::CHARACTER);
        call::<i32>(c, F_op_et_bindeff2_draw_off, &[ch.into()]);
        let ch = c.word(a + actor::CHARACTER);
        call::<()>(c, F_op_et_bindeff2_off, &[ch.into()]);
    }
}

pub fn atel_all_clear_effect_flags2(c: &mut Ctx) {
    c.set_word(g_AtelEffectFlags2, 0);
}

pub fn atel_set_effect_flags2_bit(c: &mut Ctx, bit: i32) {
    let v = c.word(g_AtelEffectFlags2) | 1u32.wrapping_shl(bit as u32);
    c.set_word(g_AtelEffectFlags2, v);
}

pub fn atel_clear_effect_flags2_bit(c: &mut Ctx, bit: i32) {
    let v = c.word(g_AtelEffectFlags2) & !(1u32.wrapping_shl(bit as u32));
    c.set_word(g_AtelEffectFlags2, v);
}

pub fn atel_get_effect_flags(c: &mut Ctx) -> u32 {
    c.word(g_AtelEffectFlags2)
}

pub fn atel_play_time_update(c: &mut Ctx) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let frames = c.word(g_AtelPlayTimeFrames).wrapping_add(1);
    c.set_word(g_AtelPlayTimeFrames, frames);
    let video_mode = call::<i32>(c, F_FFXGetVideoMode, &[]);
    let limit: u32 = if video_mode != 0 { 50 } else { 60 };
    if c.word(g_AtelPlayTimeFrames) >= limit {
        let v = c.int(r + save::PLAY_SECONDS);
        if v < 0 {
            c.set_int(r + save::PLAY_SECONDS, 0);
        } else if v < 0x36EE7F {
            let v = v + 1;
            c.set_int(r + save::PLAY_SECONDS, v);
        } else {
            c.set_int(r + save::PLAY_SECONDS, 0x36EE7F);
        }
        c.set_word(g_AtelPlayTimeFrames, 0);
    }
}

pub fn atel_regist_event_hooks(c: &mut Ctx, a: u32, b: u32) {
    c.set_word(g_AtelEventHookA, a);
    c.set_word(g_AtelEventHookB, b);
}

pub fn atel_call_event_hook_a(c: &mut Ctx) {
    let f = c.word(g_AtelEventHookA);
    if f != 0 {
        call::<()>(c, f, &[]);
    }
}

pub fn atel_call_event_hook_b(c: &mut Ctx) {
    let f = c.word(g_AtelEventHookB);
    if f != 0 {
        call::<()>(c, f, &[]);
    }
}

pub fn ms_battle_check_thunk(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_MsBattleCheck, &[])
}

pub fn atel_get_in_water(c: &mut Ctx) -> i32 {
    c.i8(g_AtelInWater) as i32
}

pub fn atel_set_in_water(c: &mut Ctx, v: i32) {
    c.set_u8(g_AtelInWater, v as u8);
}

pub fn atel_get_effect_state(c: &mut Ctx) -> i32 {
    c.int(g_AtelEffectState)
}

pub fn atel_set_effect_state(c: &mut Ctx, v: i32) {
    c.set_int(g_AtelEffectState, v);
}

pub fn atel_clear_sep_group_mask(c: &mut Ctx) {
    c.set_u8(g_AtelSepGroupMask, 0);
}

pub fn atel_clear_sep_group(c: &mut Ctx, bit: i32) {
    let v = (c.u8(g_AtelSepGroupMask) as i32) & !(1i32.wrapping_shl(bit as u32));
    c.set_u8(g_AtelSepGroupMask, v as u8);
}

pub fn atel_set_sep_group(c: &mut Ctx, bit: i32) {
    let v = (c.u8(g_AtelSepGroupMask) as i32) | 1i32.wrapping_shl(bit as u32);
    c.set_u8(g_AtelSepGroupMask, v as u8);
}

pub fn atel_get_sep_group_mask(c: &mut Ctx) -> i32 {
    (c.u8(g_AtelSepGroupMask) as i32) | 1
}

pub fn atel_get_menu_exec_status(c: &mut Ctx) -> i32 {
    c.i8(g_AtelMenuExecStatus) as i32
}

pub fn atel_set_menu_exec_status(c: &mut Ctx, v: i32) {
    c.set_u8(g_AtelMenuExecStatus, v as u8);
}

pub fn atel_get_polar_move_speed_scale(_c: &mut Ctx) -> f32 {
    1.0
}

pub fn atel_set_save_event_bit(c: &mut Ctx, bit: i32) -> i32 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let i = bit / 32;
    let bit = bit.wrapping_sub(i.wrapping_mul(32));
    if i >= 2 {
        return 0;
    }
    let a = r.wrapping_add(save::SCRIPT_FLAGS).wrapping_add((i as u32).wrapping_mul(4));
    let v = c.word(a) | 1u32.wrapping_shl(bit as u32);
    c.set_word(a, v);
    1
}

pub fn atel_get_save_event_bit(c: &mut Ctx, n: i32) -> i32 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let w = r.wrapping_add(save::SCRIPT_FLAGS);
    let word = c.int(w.wrapping_add(((n / 32) as u32).wrapping_mul(4)));
    word.wrapping_shr(n as u32) & 1
}

pub fn atel_get_bin_hdr_expand(c: &mut Ctx, p: u32) -> u32 {
    let off = c.int(p + blob::EXPANSION_OFFSET);
    if off != 0 {
        p.wrapping_add(off as u32)
    } else {
        0
    }
}

pub fn atel_get_bin_hdr_expand_extra(c: &mut Ctx, p: u32) -> u32 {
    let mut r = 0;
    let q = atel_get_bin_hdr_expand(c, p);
    if q != 0 {
        let off = c.int(q + expansion::EXTRA_OFFSET);
        if off != 0 {
            r = p.wrapping_add(off as u32);
        }
    }
    r
}

pub fn atel_get_bin_hdr_expand_add_chr(c: &mut Ctx, p: u32) -> i32 {
    let q = atel_get_bin_hdr_expand(c, p);
    let mut v = 0;
    if q != 0 {
        v = c.int(q + expansion::ADD_CHR);
    }
    v
}

pub fn atel_get_bin_hdr_expand_music(c: &mut Ctx, p: u32) -> i32 {
    let q = atel_get_bin_hdr_expand(c, p);
    let mut v = 0;
    if q != 0 {
        v = c.int(q + expansion::MUSIC);
    }
    v
}

pub fn atel_get_bin_hdr_foot_work(c: &mut Ctx, p: u32) -> u32 {
    let q = atel_get_bin_hdr_expand(c, p);
    if q == 0 {
        return 0;
    }
    let off = c.int(q + expansion::FOOT_WORK_OFFSET);
    if off != 0 {
        p.wrapping_add(off as u32)
    } else {
        0
    }
}

pub fn atel_get_bin_hdr_expand_sp_flags(c: &mut Ctx, p: u32) -> i32 {
    let q = atel_get_bin_hdr_expand(c, p);
    let mut v = 0;
    if q != 0 {
        v = c.int(q + expansion::W8);
    }
    v
}

pub fn atel_bin_table_count(c: &mut Ctx, p: u32) -> i32 {
    let f = atel_get_bin_hdr_expand(c, p);
    if f == 0 {
        return 0;
    }
    let off = c.int(f + expansion::ACTORS_OFFSET);
    if off == 0 {
        return 0;
    }
    c.int(p.wrapping_add(off as u32) + actor_table::COUNT)
}

pub fn atel_bin_table_entry_a(c: &mut Ctx, p: u32, i: i32) -> i32 {
    let f = atel_get_bin_hdr_expand(c, p);
    if f == 0 {
        return 0;
    }
    let off = c.int(f + expansion::ACTORS_OFFSET);
    if off == 0 {
        return 0;
    }
    let e = p
        .wrapping_add(off as u32)
        .wrapping_add(actor_table::ENTRIES)
        .wrapping_add((i as u32).wrapping_mul(actor_table::ENTRY_SIZE));
    c.int(e + actor_table::ID)
}

pub fn atel_bin_table_entry_b(c: &mut Ctx, p: u32, i: i32) -> i32 {
    let f = atel_get_bin_hdr_expand(c, p);
    if f == 0 {
        return 0;
    }
    let off = c.int(f + expansion::ACTORS_OFFSET);
    if off == 0 {
        return 0;
    }
    let e = p
        .wrapping_add(off as u32)
        .wrapping_add(actor_table::ENTRIES)
        .wrapping_add((i as u32).wrapping_mul(actor_table::ENTRY_SIZE));
    c.int(e + actor_table::FLAGS)
}

pub fn atel_get_bin_hdr_expand_name(c: &mut Ctx, p: u32) -> u32 {
    let q = atel_get_bin_hdr_expand(c, p);
    if q != 0 {
        let w10 = c.int(q + expansion::W10);
        if w10 != 0 {
            return p.wrapping_add(w10 as u32);
        }
    }
    g_AtelBinHdrExpandName
}

pub fn atel_get_bin_hdr_expand_guide_ang(c: &mut Ctx, p: u32) -> f32 {
    let q = atel_get_bin_hdr_expand(c, p);
    if q != 0 {
        return c.float(q + expansion::GUIDE_ROTATION);
    }
    0.0
}

pub fn atel_get_bin_hdr_float(c: &mut Ctx, p: u32, i: i32) -> f32 {
    let r = atel_get_bin_hdr_expand_extra(c, p);
    if r == 0 {
        return atel_get_bin_hdr_expand_guide_ang(c, p);
    }
    c.float(
        r.wrapping_add(expansion_extra::GUIDE_ROTATIONS)
            .wrapping_add((i as u32).wrapping_mul(4)),
    )
}

pub fn atel_get_bin_hdr_expand_sound_event(c: &mut Ctx, p: u32) -> u32 {
    let r = atel_get_bin_hdr_expand_extra(c, p);
    let mut v = 0;
    if r != 0 {
        v = p.wrapping_add(c.int(r + expansion_extra::SOUND_EVENT_OFFSET) as u32);
    }
    v
}

pub fn atel_get_bin_hdr_guide_actor_count(c: &mut Ctx, p: u32) -> i32 {
    let f = atel_get_bin_hdr_expand(c, p);
    if f == 0 {
        return 0;
    }
    let off = c.int(f + expansion::GUIDE_ACTORS_OFFSET);
    if off == 0 {
        return 0;
    }
    c.int(p.wrapping_add(off as u32) + guide_actors::COUNT)
}

pub fn atel_get_bin_hdr_guide_actor_id(c: &mut Ctx, p: u32, i: i32) -> i32 {
    let f = atel_get_bin_hdr_expand(c, p);
    if f == 0 {
        return 0;
    }
    let off = c.int(f + expansion::GUIDE_ACTORS_OFFSET);
    if off == 0 {
        return 0;
    }
    let e = p
        .wrapping_add(off as u32)
        .wrapping_add(guide_actors::ENTRIES)
        .wrapping_add((i as u32).wrapping_mul(guide_actors::ENTRY_SIZE));
    c.u16(e + guide_actors::ACTOR_ID) as i32
}

pub fn atel_get_bin_hdr_guide_actor_flags(c: &mut Ctx, p: u32, i: i32) -> i32 {
    let f = atel_get_bin_hdr_expand(c, p);
    if f == 0 {
        return 0;
    }
    let off = c.int(f + expansion::GUIDE_ACTORS_OFFSET);
    if off == 0 {
        return 0;
    }
    let e = p
        .wrapping_add(off as u32)
        .wrapping_add(guide_actors::ENTRIES)
        .wrapping_add((i as u32).wrapping_mul(guide_actors::ENTRY_SIZE));
    c.int(e + guide_actors::FLAGS)
}

pub fn atel_get_bin_hdr_expand_sound_foot(c: &mut Ctx, p: u32, kind: i32, i: i32) -> u32 {
    let q = atel_get_bin_hdr_expand(c, p);
    let mut r = 0;
    if q != 0 {
        let kind = match kind {
            0 => c.int(q + expansion::FOOT_OFFSET0),
            1 => c.int(q + expansion::FOOT_OFFSET1),
            2 => c.int(q + expansion::FOOT_OFFSET2),
            3 => c.int(q + expansion::FOOT_OFFSET3),
            _ => kind,
        };
        if kind != 0 {
            let t = p.wrapping_add(kind as u32);
            let e = t.wrapping_add((i as u32).wrapping_mul(2));
            let h = c.u16(e) as i32;
            r = t.wrapping_add(h as u32);
            if h == 0 {
                r = 0;
            }
        }
    }
    r
}

pub fn atel_get_bin_hdr_sound_table(c: &mut Ctx, p: u32) -> u32 {
    let q = atel_get_bin_hdr_expand(c, p);
    let mut r = 0;
    if q != 0 {
        let off = c.int(q + expansion::SOUND_TABLE_OFFSET);
        if off != 0 {
            r = p.wrapping_add(off as u32);
        }
    }
    r
}

pub fn atel_get_bin_hdr_sound_count(c: &mut Ctx, p: u32) -> i32 {
    let x = atel_get_bin_hdr_sound_table(c, p);
    let mut v = 0;
    if x != 0 {
        v = c.int(x + sound_table::COUNT);
    }
    v
}

pub fn atel_get_motion_request_result(c: &mut Ctx, _t: u32, key: i32, _key2: i32) -> i32 {
    if key == c.int(g_AtelMotionRequestKeyA) && key == c.int(g_AtelMotionRequestKeyB) {
        return c.int(g_AtelMotionRequestResult);
    }
    -1
}

pub fn atel_get_bin_hdr_extra_key_table(c: &mut Ctx, p: u32) -> u32 {
    let s = atel_get_bin_hdr_expand_extra(c, p);
    let mut r = 0;
    if s != 0 {
        let off = c.int(s + expansion_extra::KEY_TABLE_OFFSET);
        if off != 0 {
            r = p.wrapping_add(off as u32);
        }
    }
    r
}

pub fn atel_scan_extra_key_table(c: &mut Ctx, _unused: i32, key: i32, key2: i32) {
    if ms_battle_check_thunk(c) == 0 {
        let mut tbl: u32 = 0;
        let old = atel_change_current_ctrl(c, 0);
        let script = c.word(c.word(g_AtelCurCtrlWork) + ev::SCRIPT);
        if script != 0 {
            tbl = atel_get_bin_hdr_extra_key_table(c, script);
        }
        if tbl != 0 {
            let mut i = atel_get_motion_request_result(c, tbl, key, key2);
            let n = c.int(tbl + key_table::COUNT);
            while i >= 0 {
                let j = i.wrapping_add(1);
                if j >= n {
                    i = -1;
                } else {
                    let e = tbl
                        .wrapping_add(key_table::ENTRIES)
                        .wrapping_add((j as u32).wrapping_mul(key_table::ENTRY_SIZE));
                    i = -1;
                    if c.u16(e + key_table::KEY) as i32 == key && c.u16(e + key_table::KEY2) as i32 == key2 {
                        i = j;
                    }
                }
            }
        }
        atel_set_current_ctrl(c, old);
    }
}

pub fn atel_get_bin_hdr_expand_list(c: &mut Ctx, p: u32) -> u32 {
    let q = atel_get_bin_hdr_expand(c, p);
    if q != 0 {
        let off = c.int(q + expansion::LIST_OFFSET);
        if off != 0 {
            return p.wrapping_add(off as u32);
        }
    }
    g_AtelBinHdrExpandListEmpty
}

pub fn atel_get_event_expand_list(c: &mut Ctx, dump: i32) -> u32 {
    let old = atel_change_current_ctrl(c, 0);
    let script = c.word(c.word(g_AtelCurCtrlWork) + ev::SCRIPT);
    let tbl = if script != 0 {
        atel_get_bin_hdr_expand_list(c, script)
    } else {
        g_AtelBinHdrExpandListEmpty
    };
    atel_set_current_ctrl(c, old);
    if dump != 0 {
        let mut n = c.u16(tbl) as i32;
        while n != 0 {
            n = n.wrapping_sub(1);
        }
    }
    tbl
}

pub fn atel_event_remove_guide_map(c: &mut Ctx) {
    let v = atel_change_current_ctrl(c, 0);
    let cur = c.word(g_AtelCurCtrlWork);
    if c.int(cur + ev::FLAGS_W) & 0x8000 != 0 {
        let f = c.int(cur + ev::FLAGS_W);
        c.set_int(cur + ev::FLAGS_W, f & !0x8000);
        call::<()>(c, F_Yn_GuideMapRemoveStub, &[]);
    }
    atel_set_current_ctrl(c, v);
}

pub fn atel_set_guide_map_flag(c: &mut Ctx) {
    let v = atel_change_current_ctrl(c, 0);
    let cur = c.word(g_AtelCurCtrlWork);
    if (c.int(cur + ev::FLAGS_W) & 0x8000) == 0 {
        let f = c.int(cur + ev::FLAGS_W);
        c.set_int(cur + ev::FLAGS_W, f | 0x8000);
        call::<()>(c, F_Yn_GuideMapSetupStub, &[]);
    }
    atel_set_current_ctrl(c, v);
}

pub fn atel_event_setup_guide_map(c: &mut Ctx) {
    atel_set_guide_map_flag(c);
    call::<()>(c, F_Yn_GuideMapSetMode, &[0i32.into()]);
}

pub fn atel_add_love_param(c: &mut Ctx, id: i32, b: i32) {
    let cur = c.word(g_AtelCurCtrlWork);
    if c.int(cur + ev::FLAGS_W) & 0x400000 != 0 {
        if b != 0 {
            return;
        }
        let bind = call::<i32>(c, F_AtelIsBind, &[id.into()]);
        if bind == 0 {
            return;
        }
        let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
        let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
        let id = c.int(a + actor::BOUND_PC_ID);
        if (id as u32) >= 8 {
            return;
        }
        let disable = atel_get_love_param_disable(c) as i32;
        if (disable.wrapping_shr(id as u32) & 1) != 0 {
            return;
        }
        let mut add: i32 = 0;
        let female = call::<i32>(c, F_MsGetSaveChrFemale, &[id.into()]);
        if female == 1 {
            let cur = c.word(g_AtelCurCtrlWork);
            add = c.u16(cur + ev::H4) as i32;
        }
        let man = call::<i32>(c, F_MsGetSaveChrMan, &[id.into()]);
        if man == 1 {
            let cur = c.word(g_AtelCurCtrlWork);
            add = c.u16(cur + ev::H6) as i32;
        }
        let v = atel_get_now_event_jump_id(c);
        let bit = v % 32;
        let i = v / 32;
        if i < 20 {
            let w = r
                .wrapping_add(save::LOVE_EVENT_BITS)
                .wrapping_add((i as u32).wrapping_mul(4));
            if (c.int(w).wrapping_shr(bit as u32) & 1) != 0 {
                return;
            }
            let bits = c.word(w) | 1u32.wrapping_shl(bit as u32);
            c.set_word(w, bits);
            let pa = r + save::LOVE_PARAMS + (id as u32) * 4;
            let total = c.int(pa).wrapping_add(add);
            c.set_int(pa, total);
            let cur = c.word(g_AtelCurCtrlWork);
            c.set_u8(cur + ev::LAST_LOVE_PARAM_ID, id as u8);
        }
    }
}

pub fn atel_start_map_read(c: &mut Ctx, a: i32, b: i32, battle: i32) {
    if a > 0 {
        if battle != 0 {
            if b != 0 {
                call::<i32>(c, F_yiBattleMapRead, &[a.into(), 0i32.into()]);
            } else {
                call::<i32>(c, F_yiBattleMapRead, &[a.into(), 0i32.into()]);
            }
        } else {
            if b != 0 {
                call::<i32>(c, F_yiFieldMapRead, &[a.into(), 0i32.into()]);
            } else {
                call::<i32>(c, F_yiFieldMapRead, &[a.into(), 0i32.into()]);
            }
        }
    }
}

pub fn atel_map_load(c: &mut Ctx, a: i32) {
    call::<()>(c, F_TkSetEventJumpMapNo, &[a.into(), 0i32.into()]);
    atel_start_map_read(c, a, 0, 0);
}

pub fn atel_map_load_btl(c: &mut Ctx, a: i32) {
    call::<()>(c, F_TkSetEventJumpMapNo, &[a.into(), 0i32.into()]);
    atel_start_map_read(c, a, 0, 1);
}

pub fn atel_map_load_no_cache(c: &mut Ctx, a: i32) {
    call::<()>(c, F_TkSetEventJumpMapNo, &[a.into(), 0i32.into()]);
    atel_start_map_read(c, a, 1, 0);
}

pub fn atel_load_event_seps(c: &mut Ctx, _unused: u32, mode: i32, bit: i32) {
    let mut arr = [-1i32; 16];
    let mut n: i32 = 0;
    let old = atel_change_current_ctrl(c, 0);
    let p48 = c.word(c.word(g_AtelCurCtrlWork) + ev::SCRIPT);
    let count = atel_bin_table_count(c, p48);
    call::<()>(c, F_AtelClearSepLoadCount, &[]);
    for i in 0..count {
        let id = atel_bin_table_entry_a(c, p48, i);
        let mut skip: i32 = 1;
        let flags = atel_bin_table_entry_b(c, p48, i);
        if mode != 0 {
            if bit >= 0 && ((atel_get_sep_group_mask(c).wrapping_shr(bit as u32)) & 1) != 0 {
                if (flags.wrapping_shr(bit.wrapping_add(16) as u32) & 1) != 0 {
                    skip = 1;
                } else {
                    skip = 0;
                }
            } else if (flags & 1) != 0 {
                skip = call::<i32>(c, F_Atel_AddSepLoad, &[id.into(), flags.into()]);
            } else {
                skip = 1;
            }
        } else {
            if (flags & 2) != 0 {
                if (flags & 4) == 0 {
                    skip = call::<i32>(c, F_Atel_AddSepLoad, &[id.into(), flags.into()]);
                }
            } else if (flags & 8) != 0 {
                skip = call::<i32>(c, F_Atel_AddSepLoad, &[id.into(), flags.into()]);
            }
        }
        if skip != 1 && (id & i32::MIN) == 0 {
            arr[n as usize] = id;
            if n <= 14 {
                n += 1;
            }
        }
    }
    if bit >= 0 {
        atel_clear_sep_group(c, bit);
    }
    atel_set_current_ctrl(c, old);
    if arr[0] != -1 {
        call::<()>(
            c,
            F_SndSepClearMask,
            &[
                arr[0].into(),
                arr[1].into(),
                arr[2].into(),
                arr[3].into(),
                arr[4].into(),
                arr[5].into(),
                arr[6].into(),
                arr[7].into(),
            ],
        );
    } else {
        call::<()>(c, F_SndSepClearAll, &[]);
    }
    atel_clear_sep_group_mask(c);
}

pub fn atel_load_event_seps_all_groups(c: &mut Ctx, p: u32, b: i32) {
    atel_load_event_seps(c, p, b, -1);
}

pub fn atel_event_set_up_foot3d(c: &mut Ctx, p: u32) {
    let fw = atel_get_bin_hdr_foot_work(c, p);
    call::<()>(c, F_SndEventSetFoot3dCtrlp, &[fw.into()]);
}

pub fn atel_event_set_up_sep(c: &mut Ctx, a: u32, b: u32, kind: i32) {
    let v = atel_change_current_ctrl(c, 0);
    if kind == 1 {
        let cur = c.word(g_AtelCurCtrlWork);
        c.set_word(cur + ev::SEP_HEADER, b);
    }
    call::<i32>(
        c,
        F_Atel_TransSepGroup,
        &[a.into(), b.into(), kind.into(), (-1i32).into(), 0i32.into()],
    );
    call::<i32>(c, F_SndSyncTrans, &[1i32.into()]);
    atel_set_current_ctrl(c, v);
    call::<()>(c, F_AtelSetSnd3dVolumeTotalRatio, &[0.0f32.into()]);
    call::<()>(c, F_AtelSetSnd3dVolumeDiffRatio, &[0.016666668f32.into()]);
}

pub fn atel_event_remove_sep(c: &mut Ctx, a: i32) {
    call::<()>(c, F_SndStopStream, &[]);
    let v = atel_change_current_ctrl(c, 0);
    let script = c.word(c.word(g_AtelCurCtrlWork) + ev::SCRIPT);
    if script != 0 {
        atel_load_event_seps_all_groups(c, script, a);
        atel_set_current_ctrl(c, v);
    }
}

pub fn atel_scale_sep_fade_frames(c: &mut Ctx, n: i32) -> i32 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    if c.u8(r + save::EFFECT_MODE) != 0 {
        return n / 2;
    }
    n
}

pub fn atel_event_kick_bg_sep(c: &mut Ctx, p: u32, flag: i32) {
    let n = atel_bin_table_count(c, p);
    if flag != 0 {
        atel_fade_out_queued_seps(c);
    }
    for i in 0..n {
        let id = atel_bin_table_entry_a(c, p, i);
        let bits = atel_bin_table_entry_b(c, p, i);
        let mut ok: i32;

        if (bits & 2) == 0 {
            continue;
        }
        if flag != 0 {
            if (bits & 0x80) != 0 {
                ok = 0;
            } else {
                ok = 1;
            }
        } else {
            if (bits & 4) != 0 {
                ok = 1;
            } else {
                ok = 0;
            }
        }
        if (bits & 0x300) != 0 {
            ok = 0;
        }
        if ok != 0 {
            let vol: i32 = if (bits & 0x30) != 0 {
                0
            } else {
                atel_scale_sep_fade_frames(c, 0x7F)
            };
            let play_vol: i32 = if (bits & 0x1C00) != 0 { 0 } else { vol };
            let mut j: i32 = 0;
            while j < c.int(g_AtelSepLoadCount) {
                let entry = g_AtelSepLoads.wrapping_add((j as u32).wrapping_mul(sep_load::SIZE));
                if (c.word(entry + sep_load::FLAGS) & 0x8000) != 0 {
                    if id != c.int(entry + sep_load::ID) {
                        ok = 1;
                    } else {
                        ok = 0;
                        break;
                    }
                }
                j += 1;
            }
            if ok != 0 {
                let mut fade: i32 = 0;
                call::<()>(c, F_SndSepPlay, &[id.into(), 0x3Fi32.into(), play_vol.into()]);
                if (bits & 0x400) != 0 {
                    fade = 0xF0;
                }
                if (bits & 0x800) != 0 {
                    fade = 0x78;
                }
                if (bits & 0x1000) != 0 {
                    fade = 0x168;
                }
                if fade != 0 {
                    call::<()>(c, F_SndSepVolumeTranslate, &[id.into(), fade.into(), vol.into()]);
                }
            }
        }
    }
}

pub fn atel_translate_bg_seps(c: &mut Ctx, a: i32, b: i32, kind: i32) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let old = atel_change_current_ctrl(c, 0);
    let cur = c.word(g_AtelCurCtrlWork);
    if c.int(cur + ev::FLAGS_W) & 1 != 0 {
        let p = c.word(c.word(g_AtelCurCtrlWork) + ev::SCRIPT);
        let n = atel_bin_table_count(c, p);
        for i in 0..n {
            let id = atel_bin_table_entry_a(c, p, i);
            let flags = atel_bin_table_entry_b(c, p, i);

            if (flags & 0x30) == 0 {
                let mut mask = flags & 2;
                if kind != 0 {
                    mask = flags & 0xA;
                }
                if mask != 0 {
                    let vol: i32;
                    if (flags & 0x80) != 0 {
                        if c.u8(r + save::EFFECT_MODE) != 0 {
                            if (flags & 0x40) != 0 {
                                vol = b;
                            } else {
                                vol = atel_scale_sep_fade_frames(c, b);
                            }
                        } else {
                            vol = 0;
                        }
                    } else {
                        vol = atel_scale_sep_fade_frames(c, b);
                    }
                    call::<()>(c, F_SndSepVolumeTranslate, &[id.into(), a.into(), vol.into()]);
                }
            }
        }
    }
    atel_set_current_ctrl(c, old);
}

pub fn atel_bg_sep_fade(c: &mut Ctx, a: i32, b: i32) {
    atel_translate_bg_seps(c, a, b, 0);
}

pub fn atel_clear_ctrl_sep_header(c: &mut Ctx, id: i32) {
    let v = atel_change_current_ctrl(c, id);
    let cur = c.word(g_AtelCurCtrlWork);
    c.set_word(cur + ev::SEP_HEADER, 0);
    atel_set_current_ctrl(c, v);
}

pub fn atel_get_map_index(c: &mut Ctx, p: u32, i: i32) -> i32 {
    let mut v = c.int(p + blob::CAMERA_OFFSET);
    if v == 0 {
        call::<i32>(c, F_printf, &[g_AtelMapIndexNoneFmt.into()]);
        return -1;
    }
    let base = p.wrapping_add(v as u32);
    v = c.i16(base.wrapping_add((i as u32).wrapping_mul(cam_info::SIZE)) + cam_info::MAP_INDEX) as i32;
    let s = atel_get_bin_hdr_expand_extra(c, p);
    if s != 0 {
        let localized = c.int(s + expansion_extra::LOCALIZED_MAPS_OFFSET);
        if localized != 0 {
            let mut lang = call::<i32>(c, F_FFXGetLang, &[]);
            if call::<i32>(c, F_TkGetSaveConfigEnglish, &[]) != 0 {
                lang = 1;
            }
            if lang >= 16 {
                lang = 0;
            }
            if lang < 0 {
                lang = 0;
            }
            v = c.int(p.wrapping_add(localized as u32).wrapping_add((lang as u32).wrapping_mul(4)));
            call::<i32>(c, F_printf, &[g_AtelMapIndexCountryFmt.into(), v.into(), lang.into()]);
        } else {
            call::<i32>(c, F_printf, &[g_AtelMapIndexDefaultFmt.into(), v.into()]);
        }
    } else {
        call::<i32>(c, F_printf, &[g_AtelMapIndexDefaultFmt.into(), v.into()]);
    }
    v
}

pub fn atel_get_map_file_cd_pos(_c: &mut Ctx, n: i32) -> i32 {
    n.wrapping_shl(1) | 1
}

pub fn atel_get_tex_file_cd_pos(_c: &mut Ctx, n: i32) -> i32 {
    n.wrapping_shl(1)
}

pub fn atel_set_map_fade_frames(c: &mut Ctx, v: i32) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.set_u8(r + save::CONTROL10 + 2, v as u8);
}

pub fn atel_set_map_fade_type(c: &mut Ctx, v: i32) {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.set_u8(r + save::CONTROL10 + 1, v as u8);
}

pub fn atel_get_map_fade_frames(c: &mut Ctx) -> i32 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.u8(r + save::CONTROL10 + 2) as i32
}

pub fn atel_get_map_fade_type(c: &mut Ctx) -> i32 {
    let r = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    c.u8(r + save::CONTROL10 + 1) as i32
}

pub fn atel_set_event_jump2(c: &mut Ctx, a: i32, b: i32, kind: i32) {
    let cur = c.word(g_AtelCurCtrlWork);
    if c.int(cur + ev::FLAGS_W) & 0x80 != 0 {
        call::<()>(c, F_AtelUcOff, &[]);
        call::<()>(c, F_TkSetEventJump, &[a.into(), b.into()]);
        atel_call_event_hook_a(c);
        call::<i32>(c, F_MsBattleExeClear, &[]);
        let cur = c.word(g_AtelCurCtrlWork);
        let f = c.int(cur + ev::FLAGS_W);
        c.set_int(cur + ev::FLAGS_W, f & !0x80);
        let cur = c.word(g_AtelCurCtrlWork);
        let f210 = c.int(cur + ev::F210_W);
        c.set_int(cur + ev::F210_W, f210 | 2);
        call::<()>(c, F_AtelSetSnd3dVolumeDiffRatio, &[(-0.06666667f32).into()]);
        if kind != 0 {
            let s = atel_get_map_fade_frames(c);
            call::<()>(c, F_TkSetFadeOut, &[s.into()]);
            match atel_get_map_fade_type(c) {
                0 => call::<()>(c, F_Sg_FadeOut, &[s.into()]),
                1 => call::<()>(c, F_Sg_FadeOutW, &[s.into()]),
                _ => {}
            }
        } else {
            call::<()>(c, F_TkSetFadeOut, &[0i32.into()]);
        }
    }
}

pub fn atel_set_event_jump_no_fade(c: &mut Ctx, a: i32, b: i32) {
    atel_set_event_jump2(c, a, b, 0);
}

pub fn atel_get_last_event_jump_id(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetLastEventJumpId, &[])
}

pub fn atel_get_last_event_jump_map_no(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetLastEventJumpMapNo, &[])
}

pub fn atel_get_last_event_jump_map_id_no(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetLastEventJumpMapIdNo, &[])
}

pub fn atel_get_last_event_jump_index(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetLastEventJumpIndex, &[])
}

pub fn atel_get_now_event_jump_id(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetNowEventJumpId, &[])
}

pub fn atel_get_now_event_jump_index(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetNowEventJumpIndex, &[])
}

pub fn atel_get_now_event_jump_map_no(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetNowEventJumpMapNo, &[])
}

pub fn atel_get_now_event_jump_map_id_no(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetNowEventJumpMapIdNo, &[])
}

pub fn atel_set_event_jump_map_no_keep_map_id_no(c: &mut Ctx, a: i32) {
    let b = atel_get_now_event_jump_map_id_no(c);
    call::<()>(c, F_TkSetEventJumpMapNo, &[a.into(), b.into()]);
}

pub fn atel_get_bin_hdr_cam_info(c: &mut Ctx, p: u32, k: i32) -> u32 {
    let base = c.int(p + blob::CAMERA_OFFSET);
    let end = c.int(p + blob::CAMERA_END);
    let mut k = k;
    if k < 0 {
        k = atel_get_now_event_jump_index(c);
    }
    k = k.wrapping_mul(cam_info::SIZE as i32);
    if base != 0 {
        k = k.wrapping_add(base);
        if k >= end {
            k = base;
        }
        p.wrapping_add(k as u32)
    } else {
        g_AtelBinHdrCamInfoDefault
    }
}

pub fn atel_get_actor_cam_info(c: &mut Ctx, a: u32) -> u32 {
    let blob_p = c.word(a + actor::BLOB);
    atel_get_bin_hdr_cam_info(c, blob_p, -1)
}

pub fn atel_get_camera_info(c: &mut Ctx, a: u32, id: i32) -> u32 {
    let blob_p = c.word(a + actor::BLOB);
    atel_get_bin_hdr_cam_info(c, blob_p, id)
}

pub fn atel_get_save_config_hiragana(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_MsGetSaveConfigHiragana, &[])
}

pub fn atel_set_system_entry(c: &mut Ctx, a: u32, operand: i32, event: i32, entry: i32) {
    let entries = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), operand.into()]);
    if c.word(a + actor::SYSTEM_ENTRIES) == 0 {
        let hdr = c.word(a + actor::HDR);
        let ty = c.u8(hdr + actor_hdr::TYPE) as i32;
        let defaults = call::<u32>(c, F_AtelGetSystemEntriesByType, &[ty.into()]);
        for j in 0..SYSTEM_EVENT_COUNT as u32 {
            let v = c.u16(defaults + sys_entries::ENTRY + j * 2);
            c.set_u16(entries + sys_entries::ENTRY + j * 2, v);
        }
    }
    c.set_word(a + actor::SYSTEM_ENTRIES, entries);
    let event = if event >= SYSTEM_EVENT_COUNT {
        SYSTEM_EVENT_COUNT - 1
    } else {
        event
    };
    c.set_u16(
        entries.wrapping_add(sys_entries::ENTRY).wrapping_add((event as u32).wrapping_mul(2)),
        entry as u16,
    );
}

pub fn atel_get_camera_work_adrs(_c: &mut Ctx, a: u32) -> u32 {
    a + actor::CAMERA_HANDLE
}

pub fn atel_get_camera_work_adrs_from_id(c: &mut Ctx, id: i32) -> u32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    a + actor::CAMERA_HANDLE
}

pub fn atel_get_worker_bits10_12(c: &mut Ctx, id: i32) -> i32 {
    let a = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let v = ((c.word(a + actor::FLAGS34) >> 10) & 7) as i32;
    if v >= 0 {
        if v > 5 {
            5
        } else {
            v
        }
    } else {
        0
    }
}

pub fn atel_str_len(c: &mut Ctx, s: u32) -> i32 {
    let mut n: i32 = 0;
    let mut p = s;
    while c.u8(p) != 0 {
        p += 1;
        n += 1;
    }
    n
}

pub fn atel_str_cat(c: &mut Ctx, mut d: u32, mut s: u32) {
    let mut ch = c.u8(s);
    s += 1;
    while c.u8(d) != 0 {
        d += 1;
    }
    loop {
        c.set_u8(d, ch);
        d += 1;
        if ch == 0 {
            break;
        }
        ch = c.u8(s);
        s += 1;
    }
}

pub fn atel_str_cpy(c: &mut Ctx, d: u32, s: u32) {
    c.set_u8(d, 0);
    atel_str_cat(c, d, s);
}

pub fn atel_get_cur_ctrl_work(c: &mut Ctx) -> u32 {
    c.word(g_AtelCurCtrlWork)
}

pub fn atel_get_ctrl_work(_c: &mut Ctx, i: i32) -> u32 {
    g_AtelCtrlWorks.wrapping_add((i as u32).wrapping_mul(ev::SIZE))
}

pub fn atel_set_current_ctrl(c: &mut Ctx, ctrl: u32) -> u32 {
    let old = c.word(g_AtelCurCtrlWork);
    c.set_word(g_AtelCurCtrlWork, ctrl);
    old
}

pub fn atel_change_current_ctrl(c: &mut Ctx, a: i32) -> u32 {
    let w = atel_get_ctrl_work(c, a);
    atel_set_current_ctrl(c, w)
}

game! {
    F_AtelClearLoveParamDisable => atel_clear_love_param_disable();
    F_AtelGetLoveParamDisable => atel_get_love_param_disable() -> u32;
    F_AtelSetLoveParamDisable => atel_set_love_param_disable(i32, i32);
    F_AtelUpdateBindMaskUnion => atel_update_bind_mask_union();
    F_AtelGetBindMaskStatus => atel_get_bind_mask_status() -> u32;
    F_Atel_SetBindMask => atel_set_bind_mask(i32);
    F_Atel_ClearBindMask => atel_clear_bind_mask(i32);
    F_AtelAllClearBindMask => atel_all_clear_bind_mask();
    F_AtelSumMenuLinkDummies => atel_sum_menu_link_dummies() -> i32;
    F_AtelGetVersion => atel_get_version() -> u32;
    F_AtelRegistBattleEndMovieFadeout => atel_regist_battle_end_movie_fadeout(i32, i32, i32);
    F_AtelClearSepQueue => atel_clear_sep_queue();
    F_AtelPushSepQueue => atel_push_sep_queue(i32, i32);
    F_Atel_FadeOutQueuedSeps => atel_fade_out_queued_seps();
    F_AtelBindEff2On => atel_bind_eff2_on(u32, i32);
    F_AtelBindEff2OffSome => atel_bind_eff2_off_some(u32, i32);
    F_AtelAllClearEffectFlags2 => atel_all_clear_effect_flags2();
    F_AtelSetEffectFlags2Bit => atel_set_effect_flags2_bit(i32);
    F_AtelClearEffectFlags2Bit => atel_clear_effect_flags2_bit(i32);
    F_AtelGetEffectFlags => atel_get_effect_flags() -> u32;
    F_Atel_PlayTimeUpdate => atel_play_time_update();
    F_AtelRegistEventHooks => atel_regist_event_hooks(u32, u32);
    F_AtelCallEventHookA => atel_call_event_hook_a();
    F_AtelCallEventHookB => atel_call_event_hook_b();
    F_MsBattleCheck_thunk => ms_battle_check_thunk() -> i32;
    F_AtelGetInWater => atel_get_in_water() -> i32;
    F_AtelSetInWater => atel_set_in_water(i32);
    F_AtelGetEffectState => atel_get_effect_state() -> i32;
    F_AtelSetEffectState => atel_set_effect_state(i32);
    F_AtelClearSepGroupMask => atel_clear_sep_group_mask();
    F_AtelClearSepGroup => atel_clear_sep_group(i32);
    F_AtelSetSepGroup => atel_set_sep_group(i32);
    F_AtelGetSepGroupMask => atel_get_sep_group_mask() -> i32;
    F_AtelGetMenuExecStatus => atel_get_menu_exec_status() -> i32;
    F_AtelSetMenuExecStatus => atel_set_menu_exec_status(i32);
    F_AtelGetPolarMoveSpeedScale => atel_get_polar_move_speed_scale() -> f32;
    F_Atel_SetSaveEventBit => atel_set_save_event_bit(i32) -> i32;
    F_AtelGetSaveEventBit => atel_get_save_event_bit(i32) -> i32;
    F_AtelGetBinHdrExpand => atel_get_bin_hdr_expand(u32) -> u32;
    F_AtelGetBinHdrExpandExtra => atel_get_bin_hdr_expand_extra(u32) -> u32;
    F_AtelGetBinHdrExpandAddChr => atel_get_bin_hdr_expand_add_chr(u32) -> i32;
    F_AtelGetBinHdrExpandMusic => atel_get_bin_hdr_expand_music(u32) -> i32;
    F_AtelGetBinHdrFootWork => atel_get_bin_hdr_foot_work(u32) -> u32;
    F_AtelGetBinHdrExpandSpFlags => atel_get_bin_hdr_expand_sp_flags(u32) -> i32;
    F_Atel_BinTableCount => atel_bin_table_count(u32) -> i32;
    F_Atel_BinTableEntryA => atel_bin_table_entry_a(u32, i32) -> i32;
    F_Atel_BinTableEntryB => atel_bin_table_entry_b(u32, i32) -> i32;
    F_Atel_GetBinHdrExpandName => atel_get_bin_hdr_expand_name(u32) -> u32;
    F_AtelGetBinHdrExpandGuideAng => atel_get_bin_hdr_expand_guide_ang(u32) -> f32;
    F_Atel_GetBinHdrFloat => atel_get_bin_hdr_float(u32, i32) -> f32;
    F_AtelGetBinHdrExpandSoundEvent => atel_get_bin_hdr_expand_sound_event(u32) -> u32;
    F_AtelGetBinHdrGuideActorCount => atel_get_bin_hdr_guide_actor_count(u32) -> i32;
    F_AtelGetBinHdrGuideActorId => atel_get_bin_hdr_guide_actor_id(u32, i32) -> i32;
    F_AtelGetBinHdrGuideActorFlags => atel_get_bin_hdr_guide_actor_flags(u32, i32) -> i32;
    F_AtelGetBinHdrExpandSoundFoot => atel_get_bin_hdr_expand_sound_foot(u32, i32, i32) -> u32;
    F_AtelGetBinHdrSoundTable => atel_get_bin_hdr_sound_table(u32) -> u32;
    F_AtelGetBinHdrSoundCount => atel_get_bin_hdr_sound_count(u32) -> i32;
    F_AtelGetMotionRequestResult => atel_get_motion_request_result(u32, i32, i32) -> i32;
    F_AtelGetBinHdrExtraKeyTable => atel_get_bin_hdr_extra_key_table(u32) -> u32;
    F_AtelScanExtraKeyTable => atel_scan_extra_key_table(i32, i32, i32);
    F_AtelGetBinHdrExpandList => atel_get_bin_hdr_expand_list(u32) -> u32;
    F_AtelGetEventExpandList => atel_get_event_expand_list(i32) -> u32;
    F_AtelEventRemoveGuideMap => atel_event_remove_guide_map();
    F_AtelSetGuideMapFlag => atel_set_guide_map_flag();
    F_AtelEventSetupGuideMap => atel_event_setup_guide_map();
    F_Atel_AddLoveParam => atel_add_love_param(i32, i32);
    F_AtelStartMapRead => atel_start_map_read(i32, i32, i32);
    F_AtelMapLoad => atel_map_load(i32);
    F_AtelMapLoadBtl => atel_map_load_btl(i32);
    F_AtelMapLoadNoCache => atel_map_load_no_cache(i32);
    F_Atel_LoadEventSeps => atel_load_event_seps(u32, i32, i32);
    F_AtelLoadEventSepsAllGroups => atel_load_event_seps_all_groups(u32, i32);
    F_AtelEventSetUpFoot3d => atel_event_set_up_foot3d(u32);
    F_AtelEventSetUpSep => atel_event_set_up_sep(u32, u32, i32);
    F_AtelEventRemoveSep => atel_event_remove_sep(i32);
    F_AtelScaleSepFadeFrames => atel_scale_sep_fade_frames(i32) -> i32;
    F_AtelEventKickBGSep => atel_event_kick_bg_sep(u32, i32);
    F_Atel_TranslateBGSeps => atel_translate_bg_seps(i32, i32, i32);
    F_AtelBGSepFade => atel_bg_sep_fade(i32, i32);
    F_AtelClearCtrlSepHeader => atel_clear_ctrl_sep_header(i32);
    F_AtelGetMapIndex => atel_get_map_index(u32, i32) -> i32;
    F_AtelGetMapFileCdPos => atel_get_map_file_cd_pos(i32) -> i32;
    F_AtelGetTexFileCdPos => atel_get_tex_file_cd_pos(i32) -> i32;
    F_AtelSetMapFadeFrames => atel_set_map_fade_frames(i32);
    F_AtelSetMapFadeType => atel_set_map_fade_type(i32);
    F_AtelGetMapFadeFrames => atel_get_map_fade_frames() -> i32;
    F_AtelGetMapFadeType => atel_get_map_fade_type() -> i32;
    F_AtelSetEventJump2 => atel_set_event_jump2(i32, i32, i32);
    F_AtelSetEventJumpNoFade => atel_set_event_jump_no_fade(i32, i32);
    F_AtelGetLastEventJumpId => atel_get_last_event_jump_id() -> i32;
    F_AtelGetLastEventJumpMapNo => atel_get_last_event_jump_map_no() -> i32;
    F_AtelGetLastEventJumpMapIdNo => atel_get_last_event_jump_map_id_no() -> i32;
    F_AtelGetLastEventJumpIndex => atel_get_last_event_jump_index() -> i32;
    F_AtelGetNowEventJumpId => atel_get_now_event_jump_id() -> i32;
    F_AtelGetNowEventJumpIndex => atel_get_now_event_jump_index() -> i32;
    F_AtelGetNowEventJumpMapNo => atel_get_now_event_jump_map_no() -> i32;
    F_AtelGetNowEventJumpMapIdNo => atel_get_now_event_jump_map_id_no() -> i32;
    F_AtelSetEventJumpMapNoKeepMapIdNo => atel_set_event_jump_map_no_keep_map_id_no(i32);
    F_AtelGetBinHdrCamInfo => atel_get_bin_hdr_cam_info(u32, i32) -> u32;
    F_AtelGetActorCamInfo => atel_get_actor_cam_info(u32) -> u32;
    F_AtelGetCameraInfo => atel_get_camera_info(u32, i32) -> u32;
    F_AtelGetSaveConfigHiragana => atel_get_save_config_hiragana() -> i32;
    F_AtelSetSystemEntry => atel_set_system_entry(u32, i32, i32, i32);
    F_AtelGetCameraWorkAdrs => atel_get_camera_work_adrs(u32) -> u32;
    F_AtelGetCameraWorkAdrsFromID => atel_get_camera_work_adrs_from_id(i32) -> u32;
    F_Atel_GetWorkerBits10_12 => atel_get_worker_bits10_12(i32) -> i32;
    F_AtelStrLen => atel_str_len(u32) -> i32;
    F_AtelStrCat => atel_str_cat(u32, u32);
    F_AtelStrCpy => atel_str_cpy(u32, u32);
    F_AtelGetCurCtrlWork => atel_get_cur_ctrl_work() -> u32;
    F_AtelGetCtrlWork => atel_get_ctrl_work(i32) -> u32;
    F_AtelSetCurrentCtrl => atel_set_current_ctrl(u32) -> u32;
    F_AtelChangeCurrentCtrl => atel_change_current_ctrl(i32) -> u32;
}
