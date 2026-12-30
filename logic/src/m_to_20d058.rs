//! Movie message window and the scene sequencer of the menu (tu_233, 0x20d058-0x20dfc8).
use crate::prelude::*;

/// `Ent32`: one scene slot of the sequencer.
mod slot {
    pub const H0: u32 = 0x00;
    pub const H2: u32 = 0x02;
    pub const H4: u32 = 0x04;
    pub const NAME: u32 = 0x08;
    pub const SCENE: u32 = 0x1c;
    pub const SIZE: u32 = 0x20;
}

/// `SgDBuffDc`: the double buffer description read by the movie message.
mod dbuff {
    pub const PAGE: u32 = 0x50;
    pub const PAGE_SIZE: u32 = 0x170;
    pub const DRAW: u32 = 0x10;
    pub const XYOFFSET: u32 = 0x20;
}

/// Sequencer layer: 8 slots.
const SEQ_LAYER_SIZE: u32 = 8 * slot::SIZE;

fn slot_at(i: i32, j: i32) -> u32 {
    g_TOSeqSlots + (i as u32).wrapping_mul(SEQ_LAYER_SIZE) + (j as u32).wrapping_mul(slot::SIZE)
}

fn disp_mode(c: &mut Ctx) -> i8 {
    call::<i32>(c, F_Sg_GetDispMode, &[]) as i8
}

/// `(MsGetSaveMenu()->options.flags >> 9) & 1`
fn movie_msg_enabled(c: &mut Ctx) -> bool {
    let save = call::<u32>(c, F_MsGetSaveMenu, &[]);
    ((c.int(save) >> 9) & 1) != 0
}

fn name_is(c: &mut Ctx, name: u32, s: u32) -> bool {
    call::<i32>(c, F_strcmp, &[name.into(), (s + slot::NAME).into()]) == 0
}

fn copy_bytes(c: &mut Ctx, dst: u32, src: u32, n: u32) {
    for k in 0..n {
        let v = c.u8(src + k);
        c.set_u8(dst + k, v);
    }
}

fn zero_bytes(c: &mut Ctx, p: u32, n: u32) {
    for k in 0..n {
        c.set_u8(p + k, 0);
    }
}

fn frame_fbp(c: &Ctx, d: u32) -> i32 {
    (c.long(d) & 0x1ff) as i32
}

fn frame_fbw(c: &Ctx, d: u32) -> i32 {
    ((c.long(d) >> 16) & 0x3f) as i32
}

fn frame_psm(c: &Ctx, d: u32) -> i32 {
    ((c.long(d) >> 24) & 0x3f) as i32
}

fn frame_fbmsk(c: &Ctx, d: u32) -> i32 {
    (c.long(d) >> 32) as u32 as i32
}

/// `db->page[k].draw[0]`, k being 0 or 1 by the parity of `dc`.
fn draw_env(db: u32, dc: i32) -> u32 {
    let k = if (dc & 1) == 0 { 0 } else { dbuff::PAGE_SIZE };
    db + dbuff::PAGE + k + dbuff::DRAW
}

pub fn to_init_movie_message(c: &mut Ctx, x: i32, y: i32) {
    if movie_msg_enabled(c) {
        c.set_u8(g_TOMovieMessageEnable, 1);
        if disp_mode(c) != 0 {
            let base = call::<u32>(c, F_MovieGetMsgWorkBase, &[]);
            c.set_word(g_TOMovieMsgWorkBase, base);
            let size = call::<i32>(c, F_MovieGetMsgWorkSize, &[]);
            c.set_int(g_TOMovieMsgWorkSize, size);
            let work = c.word(g_TOMovieMsgWorkBase);
            c.set_word(g_TOMovieMsgImageBuf, work);
            c.set_int(g_TOMovieMsgImageBufSize, 0x20000);
            c.set_int(g_TOMovieMsgPktBufSize, 0x40000);
            c.set_word(g_TOMovieMsgPktBuf, work.wrapping_add(0x20000));
            if disp_mode(c) != 6 {
                c.set_u8(g_TOMovieMessageFlagB, 1);
                let buf = c.word(g_TOMovieMsgImageBuf);
                call::<()>(c, F_TOTransImageLH, &[buf.into(), 0x2100.into(), 0x1B.into(), 0.into(), 0.into(), 0x200.into(), 0x80.into()]);
                c.set_u8(g_TOMovieMessageFlagC, 1);
                call::<()>(c, F_TOSetMessageWindowMode, &[1.into()]);
                c.set_u16(g_TOMovieMessageX, x as u16);
                c.set_u16(g_TOMovieMessageY, y as u16);
            }
        }
    }
}

pub fn to_draw_movie_message(c: &mut Ctx) {
    with_stack(c, 4, |c, dcp| {
        call::<u32>(c, F_Sg_GetDBuffDC, &[dcp.into()]);
        if disp_mode(c) != 0 {
            call::<()>(c, F_TODapsDraw, &[]);
        }
        if c.i8(g_TOMovieMessageEnable) != 0 && movie_msg_enabled(c) && disp_mode(c) != 0 {
            call::<()>(c, F_TOTransTexture, &[]);
            let db = call::<u32>(c, F_Sg_GetDBuffDC, &[dcp.into()]);
            let pkt_buf = c.word(g_TOMovieMsgPktBuf);
            let pkt_size = c.int(g_TOMovieMsgPktBufSize);
            call::<()>(c, F_TOSetPktBuffAdrs, &[pkt_buf.into(), pkt_size.into(), (pkt_size / 4).wrapping_mul(3).into()]);
            call::<()>(c, F_TOOpenPktbuff, &[]);
            if disp_mode(c) == 6 {
                call::<()>(c, F_TOMakePktScissor, &[0.into(), 0.into(), 0x1FF.into(), 0x19F.into()]);
            } else {
                call::<()>(c, F_TOMakePktFrame, &[0x108.into(), 8.into(), 0.into(), 0.into()]);
                call::<()>(c, F_TOMakePktXYOffset, &[0x7000.into(), 0x7300.into()]);
                call::<()>(c, F_TOMakePktScissor, &[0.into(), 0.into(), 0x1FF.into(), 0x7F.into()]);
                call::<()>(c, F_TOMakePktDirectBoxXYWH, &[0.into(), 0.into(), 0x200.into(), 0x80.into(), 0.into(), 0.into(), 0.into(), 0.into()]);
            }
            call::<()>(c, F_TOBtlInitGS, &[]);
            call::<()>(c, F_TODrawWindow, &[0.into()]);
            call::<()>(c, F_TODrawMessage, &[0.into()]);
            call::<()>(c, F_TOClosePktbuff, &[]);
            call::<()>(c, F_TODrawKick, &[]);
            if disp_mode(c) != 0 && disp_mode(c) != 6 {
                call::<()>(c, F_TOOpenPktbuff, &[]);
                let dc = c.int(dcp);
                let d = draw_env(db, dc);
                let (fbp, fbw, psm, fbmsk) = (frame_fbp(c, d), frame_fbw(c, d), frame_psm(c, d), frame_fbmsk(c, d));
                call::<()>(c, F_TOMakePktFrame, &[fbp.into(), fbw.into(), psm.into(), fbmsk.into()]);
                call::<()>(c, F_TOMakePktXYOffset, &[0x7000.into(), 0x7300.into()]);
                call::<()>(c, F_TOMakePktScissor, &[0.into(), 0.into(), 0x27F.into(), 0x19F.into()]);
                call::<()>(c, F_TOMkpMovieMessageImage, &[0x2100.into(), 0.into(), 0x120.into(), 0x280.into(), 0x80.into()]);
                let dc = c.int(dcp);
                let d = draw_env(db, dc);
                let (ofx, ofy) = (c.u16(d + dbuff::XYOFFSET) as i32, c.u16(d + dbuff::XYOFFSET + 4) as i32);
                call::<()>(c, F_TOMakePktXYOffset, &[ofx.into(), ofy.into()]);
                call::<()>(c, F_TOClosePktbuff, &[]);
                call::<()>(c, F_TODrawKick, &[]);
            }
            c.set_u8(toPad, 1);
        }
    });
}

pub fn to_debug_clear_print_flag(c: &mut Ctx) {
    c.set_u8(g_TODebugPrintFlag, 0);
}

pub fn to_debug_get_pad_print_flag(_c: &mut Ctx) -> i32 {
    0
}

/// Compacts the active slots of one layer and runs their state machine.
pub fn to_seq_ctrl(c: &mut Ctx, i: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        match c.i16(s + slot::H0) {
            1 => {
                let scene = c.int(s + slot::SCENE);
                call::<()>(c, F_TkMenuStartScene, &[i.into(), scene.into()]);
                c.set_u16(s + slot::H0, 2);
                seq_check_running(c, i, s);
            }
            2 => seq_check_running(c, i, s),
            4 => {
                let scene = c.int(s + slot::SCENE);
                call::<()>(c, F_TkMenuStopScene, &[i.into(), scene.into()]);
                c.set_u16(s + slot::H0, 0);
            }
            _ => {}
        }
    }
    with_stack(c, SEQ_LAYER_SIZE, |c, tmp| {
        zero_bytes(c, tmp, SEQ_LAYER_SIZE);
        let mut dst: u32 = 0;
        for j in 0..8 {
            let s = slot_at(i, j);
            if c.i16(s + slot::H0) != 0 {
                copy_bytes(c, tmp + dst, s, slot::SIZE);
                dst += slot::SIZE;
            }
        }
        copy_bytes(c, slot_at(i, 0), tmp, SEQ_LAYER_SIZE);
    });
}

fn seq_check_running(c: &mut Ctx, i: i32, s: u32) {
    if c.i16(s + slot::H4) == 1 {
        c.set_u16(s + slot::H0, 3);
    } else {
        let scene = c.int(s + slot::SCENE);
        if call::<u32>(c, F_TkMenuIsTermScene, &[i.into(), scene.into()]) != 0 {
            c.set_u16(s + slot::H0, 4);
        }
    }
}

pub fn to_seq_draw(c: &mut Ctx, i: i32, b: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        let h = c.i16(s + slot::H0);
        if h == 2 || h == 3 {
            let scene = c.int(s + slot::SCENE);
            call::<()>(c, F_TOMenuExecLayerHandle, &[i.into(), b.into(), scene.into()]);
        }
    }
}

pub fn to_seq_draw_layer(c: &mut Ctx, i: i32, b: i32) {
    to_seq_draw(c, i, b);
}

/// Adds a scene to a free slot; `flag` is an extra slot field set to 1.
fn seq_add(c: &mut Ctx, i: i32, name: u32, flag: Option<u32>) -> i32 {
    for j in 0..8 {
        if name_is(c, name, slot_at(i, j)) {
            return 0;
        }
    }
    let mut j = 0;
    while j < 8 {
        let s = slot_at(i, j);
        if c.i16(s + slot::H0) == 0 {
            let h = call::<i32>(c, F_TkMenuGetSceneHandle, &[i.into(), name.into()]);
            c.set_int(s + slot::SCENE, h);
            if h == 0 {
                return 0;
            }
            c.set_u16(s + slot::H0, 1);
            if let Some(f) = flag {
                c.set_u16(s + f, 1);
            }
            call::<u32>(c, F_strcpy, &[(s + slot::NAME).into(), name.into()]);
            break;
        }
        j += 1;
    }
    i32::from(j != 8)
}

pub fn to_seq_start_scene(c: &mut Ctx, i: i32, name: u32) -> i32 {
    seq_add(c, i, name, None)
}

pub fn to_seq_start_scene_no_erase(c: &mut Ctx, i: i32, name: u32) -> i32 {
    seq_add(c, i, name, Some(slot::H2))
}

pub fn to_seq_start_scene_draw_continue(c: &mut Ctx, i: i32, name: u32) -> i32 {
    seq_add(c, i, name, Some(slot::H4))
}

pub fn to_seq_stop_scene(c: &mut Ctx, i: i32, name: u32) -> i32 {
    let mut j = 0;
    while j < 8 {
        let s = slot_at(i, j);
        if ((c.i16(s + slot::H0).wrapping_sub(1)) as u16) < 3 && name_is(c, name, s) {
            c.set_u16(s + slot::H0, 4);
            c.set_u8(s + slot::NAME, 0);
            break;
        }
        j += 1;
    }
    i32::from(j != 8)
}

pub fn to_seq_stop_exec_scene(c: &mut Ctx, i: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        if c.i16(s + slot::H2) != 1 && ((c.i16(s + slot::H0).wrapping_sub(2)) as u16) < 2 {
            c.set_u16(s + slot::H0, 4);
            c.set_u8(s + slot::NAME, 0);
        }
    }
}

pub fn to_seq_init_scene(c: &mut Ctx, i: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        if c.i16(s + slot::H2) != 1 && ((c.i16(s + slot::H0).wrapping_sub(1)) as u16) < 3 {
            c.set_u16(s + slot::H0, 4);
            c.set_u8(s + slot::NAME, 0);
        }
    }
}

pub fn to_seq_init_all_scene(c: &mut Ctx, i: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        if ((c.i16(s + slot::H0).wrapping_sub(1)) as u16) < 3 {
            c.set_u16(s + slot::H0, 4);
            c.set_u8(s + slot::NAME, 0);
        }
    }
}

pub fn to_seq_has_scene(c: &mut Ctx, i: i32, name: u32) -> i32 {
    for j in 0..8 {
        if name_is(c, name, slot_at(i, j)) {
            return 1;
        }
    }
    0
}

pub fn to_seq_clear_slots(c: &mut Ctx) {
    for i in 0..3 {
        for j in 0..8 {
            let s = slot_at(i, j);
            c.set_u16(s + slot::H0, 0);
            c.set_u8(s + slot::NAME, 0);
        }
    }
}

pub fn to_seq_buff_flash_scene(c: &mut Ctx, i: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        c.set_u16(s + slot::H0, 0);
        c.set_u8(s + slot::NAME, 0);
    }
}

pub fn to_seq_get_scene_status(c: &mut Ctx, i: i32, name: u32) -> i32 {
    for j in 0..8 {
        let s = slot_at(i, j);
        if name_is(c, name, s) {
            return c.i16(s + slot::H0) as i32;
        }
    }
    0
}

pub fn to_seq_check_term_scene(c: &mut Ctx, i: i32, name: u32) -> i32 {
    let mut ok = 1;
    for j in 0..8 {
        let s = slot_at(i, j);
        if name_is(c, name, s) {
            let scene = c.int(s + slot::SCENE);
            if call::<u32>(c, F_TkMenuIsTermScene, &[i.into(), scene.into()]) == 0 {
                ok = 0;
            }
            return ok;
        }
    }
    0
}

pub fn to_seq_set_scene_pos_by_name(c: &mut Ctx, i: i32, name: u32, x: i32, y: i32) {
    for j in 0..8 {
        let s = slot_at(i, j);
        if name_is(c, name, s) {
            let scene = c.int(s + slot::SCENE);
            call::<()>(c, F_TkMenuSetSceneOffset, &[i.into(), scene.into(), x.into(), y.into()]);
        }
    }
}

game! {
    F_TOInitMovieMessage => to_init_movie_message(i32, i32);
    F_TODrawMovieMessage => to_draw_movie_message();
    F_TODebugClearPrintFlag => to_debug_clear_print_flag();
    F_TODebugGetPadPrintFlag => to_debug_get_pad_print_flag() -> i32;
    F_TOSeqCtrl => to_seq_ctrl(i32);
    F_TOSeqDraw => to_seq_draw(i32, i32);
    F_TOSeqDrawLayer => to_seq_draw_layer(i32, i32);
    F_TOSeqStartScene => to_seq_start_scene(i32, u32) -> i32;
    F_TOSeqStartSceneNoErase => to_seq_start_scene_no_erase(i32, u32) -> i32;
    F_TOSeqStartSceneDrawContinue => to_seq_start_scene_draw_continue(i32, u32) -> i32;
    F_TOSeqStopScene => to_seq_stop_scene(i32, u32) -> i32;
    F_TOSeqStopExecScene => to_seq_stop_exec_scene(i32);
    F_TOSeqInitScene => to_seq_init_scene(i32);
    F_TOSeqInitAllScene => to_seq_init_all_scene(i32);
    F_TOSeqHasScene => to_seq_has_scene(i32, u32) -> i32;
    F_TOSeqClearSlots => to_seq_clear_slots();
    F_TOSeqBuffFlashScene => to_seq_buff_flash_scene(i32);
    F_TOSeqGetSceneStatus => to_seq_get_scene_status(i32, u32) -> i32;
    F_TOSeqCheckTermScene => to_seq_check_term_scene(i32, u32) -> i32;
    F_TOSeqSetScenePosByName => to_seq_set_scene_pos_by_name(i32, u32, i32, i32);
}
