//! Sound system (SQS): builds the command packets for the IOP sound driver, sends them by SIF RPC and DMA,
//! and reads back the driver status.
use crate::prelude::*;

/// SIF DMA transfer mode: normal (`SIF_DMA_NORMAL`).
const SIF_DMA_NORMAL: i32 = 0;

/// `struct SifDmaTransfer` (size 0x10).
mod dma {
    pub const EE_ADDRESS: u32 = 0x0;
    pub const IOP_ADDRESS: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
    pub const ATTRIBUTES: u32 = 0xc;
}

/// `struct SifClientData` (size 0x28).
mod client {
    pub const SIZE: u32 = 0x28;
    pub const SERVE: u32 = 0x24;
}

/// `struct SqsStatusHistory` (size 0x10).
mod hist {
    pub const OLDEST: u32 = 0x0;
    pub const OLDER: u32 = 0x4;
    pub const PREVIOUS: u32 = 0x8;
    pub const CURRENT: u32 = 0xc;
}

/// `struct SqsCmdPkt`: 8 words, the packets of the command buffer.
mod pkt {
    pub const W0: u32 = 0x00;
    pub const W4: u32 = 0x04;
    pub const W8: u32 = 0x08;
    pub const WC: u32 = 0x0c;
    pub const W10: u32 = 0x10;
    pub const W14: u32 = 0x14;
    pub const W18: u32 = 0x18;
    pub const W1C: u32 = 0x1c;
    pub const SIZE: u32 = 0x20;
}

/// `struct SqsBankHdr`.
mod bank {
    pub const DATA_BYTES: u32 = 0x4;
    pub const WORD_COUNT: u32 = 0x8;
    pub const RECORD_COUNT: u32 = 0xc;
}

/// `struct SqsMusicHeader`.
mod music_hdr {
    pub const MAGIC: u32 = 0x0;
    pub const SIZE: u32 = 0x10;
}

/// `struct SqsSeBlockHeader`.
mod se_hdr {
    pub const SIZE: u32 = 0xc;
}

/// `struct SqsStreamStatus`.
mod stream {
    pub const PLAYBACK_INDEX: u32 = 0x0;
    pub const WRITE_HALF: u32 = 0x4;
    pub const BLOCK_INDEX: u32 = 0x8;
    pub const PLAYBACK_AT_WRITE: u32 = 0xc;
    pub const FIRST_WORD: u32 = 0x10;
    pub const IOP_STATUS: u32 = 0x14;
    pub const MISSED_HALF: u32 = 0x18;
}

/// Busy wait of the original: `for (i = 0x10000; i != -1; i--) {}`.
fn spin() {
    let mut i: i32 = 0x10000;
    while i != -1 {
        i = i.wrapping_sub(1);
    }
}

/// `*g_SqsRpcRecvBuf`: the first word of the last IOP reply.
fn recv_int(c: &Ctx) -> i32 {
    c.int(c.word(g_SqsRpcRecvBuf))
}

/// `g_SqsStatusHistory`-style shift: oldest = older, older = previous, previous = current.
fn shift_history(c: &mut Ctx, h: u32) {
    let older = c.word(h + hist::OLDER);
    c.set_word(h + hist::OLDEST, older);
    let previous = c.word(h + hist::PREVIOUS);
    c.set_word(h + hist::OLDER, previous);
    let current = c.word(h + hist::CURRENT);
    c.set_word(h + hist::PREVIOUS, current);
}

/// Sends an RPC on the IOP client, waiting while the client is busy.
pub fn sqs_call_rpc(c: &mut Ctx, cmd: i32, nowait: i32) {
    while call::<i32>(c, F_sceSifCheckStatRpc, &[g_SqsIopRpcClient.into()]) != 0 {
        spin();
    }
    loop {
        let send = c.word(g_SqsRpcSendBuf);
        let recv = c.word(g_SqsRpcRecvBuf);
        let mode = (nowait == 0) as i32;
        let r = call::<i32>(
            c,
            F_sceSifCallRpc,
            &[
                g_SqsIopRpcClient.into(),
                cmd.into(),
                mode.into(),
                send.into(),
                0x40i32.into(),
                recv.into(),
                0x400i32.into(),
                0u32.into(),
                0u32.into(),
            ],
        );
        if r >= 0 {
            break;
        }
        spin();
    }
}

/// Sends an RPC on the second client, with an end function called when the reply arrives.
pub fn sqs_call_rpc2(c: &mut Ctx, cmd: i32, nowait: i32, endfunc: u32, efarg: u32) {
    while call::<i32>(c, F_sceSifCheckStatRpc, &[g_SqsIopRpcClient2.into()]) != 0 {
        spin();
    }
    loop {
        let send = c.word(g_SqsStandbyRpcSendBuf);
        let recv = c.word(g_SqsStandbyRpcRecvBuf);
        let mode = (nowait == 0) as i32;
        let r = call::<i32>(
            c,
            F_sceSifCallRpc,
            &[
                g_SqsIopRpcClient2.into(),
                cmd.into(),
                mode.into(),
                send.into(),
                0x40i32.into(),
                recv.into(),
                0x40i32.into(),
                endfunc.into(),
                efarg.into(),
            ],
        );
        if r >= 0 {
            break;
        }
        spin();
    }
}

/// Stops with a new packet when the command buffer is full, sending the pending packets first.
fn check_room(c: &mut Ctx, packets: u32) {
    let cur = c.word(g_SqsCmdPacketCursor);
    if cur.wrapping_add(packets * pkt::SIZE) > g_SqsIopWaveInfoBuf {
        if c.int(g_SqsDebugFlags) & 1 != 0 {
            call::<i32>(c, F_printf, &[g_SqsRequestOverMsg.into()]);
        }
        sqs_iop_command_send(c);
    }
}

/// Appends one command packet to the command buffer.
pub fn sqs_iop_command_append(c: &mut Ctx, cmd: i32, a: i32, b: i32, cc: i32, d: i32, e: i32, f: i32, g: i32) {
    match cmd {
        0x34 => {
            check_room(c, 4);
            let p = c.word(g_SqsCmdPacketCursor);
            c.set_int(p + pkt::W0, cmd);
            c.set_int(p + pkt::W4, b);
            c.set_int(p + pkt::W8, cc);
            call::<u32>(c, F_strcpy, &[(p + pkt::WC).into(), (a as u32).into()]);
            c.set_word(g_SqsCmdPacketCursor, p.wrapping_add(4 * pkt::SIZE));
        }
        0xE => {
            check_room(c, 2);
            let p = c.word(g_SqsCmdPacketCursor);
            c.set_int(p + pkt::W0, cmd);
            let mut src = a as u32;
            let mut dst = p + pkt::SIZE;
            for _ in 0..16 {
                let v = c.u16(src);
                c.set_u16(dst, v);
                src = src.wrapping_add(2);
                dst = dst.wrapping_add(2);
            }
            c.set_word(g_SqsCmdPacketCursor, p.wrapping_add(2 * pkt::SIZE));
        }
        _ => {
            check_room(c, 1);
            let p = c.word(g_SqsCmdPacketCursor);
            c.set_int(p + pkt::W0, cmd);
            c.set_int(p + pkt::W4, a);
            c.set_int(p + pkt::W8, b);
            c.set_int(p + pkt::WC, cc);
            c.set_int(p + pkt::W10, d);
            c.set_int(p + pkt::W14, e);
            c.set_int(p + pkt::W18, f);
            c.set_int(p + pkt::W1C, g);
            c.set_word(g_SqsCmdPacketCursor, p.wrapping_add(pkt::SIZE));
        }
    }
}

/// Sends the pending command packets to the IOP and shifts the status histories.
pub fn sqs_iop_command_send(c: &mut Ctx) -> i32 {
    while call::<i32>(c, F_sceSifCheckStatRpc, &[g_SqsIopRpcClient.into()]) != 0 {
        spin();
    }
    let cur = c.word(g_SqsCmdPacketCursor) as i32;
    let base = c.word(g_SqsCmdPacketBase) as i32;
    let size = (cur.wrapping_sub(base) >> 5).wrapping_shl(5);
    loop {
        let r = call::<i32>(
            c,
            F_sceSifCallRpc,
            &[
                g_SqsIopRpcClient.into(),
                0i32.into(),
                1i32.into(),
                g_SqsIopCmdSendBuf.into(),
                size.into(),
                g_SqsIopCmdReply.into(),
                0x40i32.into(),
                0u32.into(),
                0u32.into(),
            ],
        );
        if r >= 0 {
            break;
        }
        spin();
    }
    let base_now = c.word(g_SqsCmdPacketBase);
    c.set_word(g_SqsCmdPacketCursor, base_now);
    shift_history(c, g_SqsStatusHistory);
    shift_history(c, g_SqsReply6History);
    shift_history(c, g_SqsStatusHistoryReply12);
    shift_history(c, g_SqsStatusHistoryReply13);
    let reply4 = c.word(g_SqsIopCmdReply + 4 * 4);
    c.set_word(g_SqsStatusHistory + hist::CURRENT, reply4);
    let reply6 = c.word(g_SqsIopCmdReply + 6 * 4);
    c.set_word(g_SqsReply6History + hist::CURRENT, reply6);
    let reply12 = c.word(g_SqsIopCmdReply + 12 * 4);
    c.set_word(g_SqsStatusHistoryReply12 + hist::CURRENT, reply12);
    let reply13 = c.word(g_SqsIopCmdReply + 13 * 4);
    c.set_word(g_SqsStatusHistoryReply13 + hist::CURRENT, reply13);
    c.int(g_SqsStandbyCounts + 4)
}

/// Starts a DMA from EE memory to the IOP; the DMA id is kept for `sqs_sif_dma_state`.
pub fn sqs_sif_dma_start(c: &mut Ctx, _unused: i32, source: u32, iop_address: i32, size: i32) -> i32 {
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    c.set_word(g_SqsSifDmaTransfers + dma::EE_ADDRESS, source);
    c.set_int(g_SqsSifDmaTransfers + dma::IOP_ADDRESS, iop_address);
    c.set_int(g_SqsSifDmaTransfers + dma::SIZE, size);
    c.set_int(g_SqsSifDmaTransfers + dma::ATTRIBUTES, SIF_DMA_NORMAL);
    let mut r = call::<i32>(c, F_sceSifSetDma, &[g_SqsSifDmaTransfers.into(), 1i32.into()]);
    while r == 0 {
        r = call::<i32>(c, F_sceSifSetDma, &[g_SqsSifDmaTransfers.into(), 1i32.into()]);
    }
    c.set_int(g_SqsSifDmaId, r);
    r
}

/// Polls the DMA status; with `wait` set, until the DMA is over.
pub fn sqs_sif_dma_state(c: &mut Ctx, _a: i32, wait: i32) -> i32 {
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let mut i: i32 = 1;
    loop {
        if i != 0 {
            i = 0;
        } else {
            spin();
            i = -1;
        }
        let id = c.int(g_SqsSifDmaId);
        let r = call::<i32>(c, F_sceSifDmaStat, &[id.into()]);
        if !(wait != 0 && r >= 0) {
            return r;
        }
    }
}

/// End function of the standby RPC: stores the reply count and calls the registered end function.
pub fn sqs_report_standby_end_func(c: &mut Ctx, _unused: u32) {
    let recv = c.word(g_SqsStandbyRpcRecvBuf);
    let v = c.int(recv);
    c.set_int(g_SqsStandbyCounts + 4, v);
    let f = c.word(g_SqsStandbyEndFunc);
    if f != 0 {
        let arg = c.int(g_SqsStandbyEndFuncArg);
        call::<()>(c, f, &[arg.into()]);
    }
    let flags = c.int(g_SqsBattleWaveSendFlags);
    c.set_int(g_SqsBattleWaveSendFlags, flags & !1);
}

/// 1 when the data sending is completed, 0 while it is running.
pub fn sqs_data_sending_completed(c: &mut Ctx, a: i32) -> i32 {
    let r = sqs_sif_dma_state(c, 1, a);
    if r < 0 {
        0
    } else {
        1
    }
}

/// Registers the standby end function and its argument; returns the previous function.
pub fn sqs_set_standby_end_func(c: &mut Ctx, a0: u32, a1: i32) -> u32 {
    let old = c.word(g_SqsStandbyEndFunc);
    c.set_word(g_SqsStandbyEndFunc, a0);
    c.set_int(g_SqsStandbyEndFuncArg, a1);
    old
}

/// Waits for the standby to finish when `wait` is set; returns the number of pending standbys.
pub fn sqs_report_standby_status(c: &mut Ctx, wait: i32) -> i32 {
    if wait != 0 && c.int(g_SqsStandbyCounts) != c.int(g_SqsStandbyCounts + 4) {
        if c.word(g_SqsCmdPacketCursor) > c.word(g_SqsCmdPacketBase) {
            sqs_iop_command_send(c);
        }
        if c.word(g_SqsStandbyEndFunc) == 0 {
            while c.int(g_SqsStandbyCounts) != c.int(g_SqsStandbyCounts + 4) {
                spin();
            }
        }
    }
    c.int(g_SqsStandbyCounts).wrapping_sub(c.int(g_SqsStandbyCounts + 4))
}

/// Starts a standby: counts it and sends the standby RPC.
pub fn sqs_report_standby(c: &mut Ctx) {
    sqs_report_standby_status(c, 1);
    let n = c.int(g_SqsStandbyCounts).wrapping_add(1);
    c.set_int(g_SqsStandbyCounts, n);
    let buf = c.word(g_SqsStandbyRpcSendBuf);
    c.set_int(buf, 1);
    c.set_int(buf + 4, n);
    sqs_call_rpc2(c, 0, 0, F_SqsReportStandbyEndFunc, 0);
}

pub fn sqs_iop_sound_system_status(c: &mut Ctx) -> i32 {
    c.int(g_SqsIopStatus)
}

pub fn sqs_iop_sound_error_status(c: &mut Ctx) -> i32 {
    c.int(g_SqsIopStatus + 4)
}

pub fn sqs_report_iop_sound_status(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_SqsIopStatus.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn sqs_get_battle_wave_send_flags(c: &mut Ctx) -> i32 {
    c.int(g_SqsBattleWaveSendFlags)
}

pub fn sqs_get_battle_wave_send_blocked_flags(c: &mut Ctx) -> i32 {
    c.int(g_SqsBattleWaveSendBlockedFlags)
}

pub fn sqs_all_voice_terminate(c: &mut Ctx) {
    sqs_iop_command_append(c, 0x0, 0, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_cd_spindle_ctrl(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x1, a & 1, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_spdif_copy_prohibit(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x2, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_play_mode(c: &mut Ctx, a: i32) {
    let v = if a > 2 { 0 } else { a };
    c.set_int(g_SqsPlayMode, v);
    sqs_iop_command_append(c, 3, v, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_spu_memory_sort_switch(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x5, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_se_all_track_alloc(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x6, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_reverb_enable(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x7, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_music_key_scale_switch(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x8, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_sound_mute_set(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x9, a, b, 0, 0, 0, 0, 0);
}

pub fn sqs_set_reverb(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, e: i32) {
    sqs_report_standby(c);
    let v = if cc > 0 {
        cc.wrapping_add(1).wrapping_shl(8).wrapping_sub(1)
    } else {
        cc.wrapping_shl(8)
    };
    sqs_iop_command_append(c, 10, a, b, v & 0xFFFF, d & 0x7F, e & 0x7F, 0, 0);
    sqs_iop_command_send(c);
}

pub fn sqs_set_reverb_depth(c: &mut Ctx, a: i32, b: i32) {
    let v = if b > 0 {
        b.wrapping_add(1).wrapping_shl(8).wrapping_sub(1)
    } else {
        b.wrapping_shl(8)
    };
    sqs_iop_command_append(c, 0xB, a, v as u16 as i32, 0, 0, 0, 0, 0);
}

pub fn sqs_set_reverb_play_switch(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0xC, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_wave_free(c: &mut Ctx, a: i32) -> i32 {
    sqs_iop_command_append(c, 0xD, a, 0, 0, 0, 0, 0, 0);
    recv_int(c)
}

pub fn sqs_wave_slot_free_all(c: &mut Ctx, list: u32) -> i32 {
    sqs_iop_command_append(c, 0xE, list as i32, 0, 0, 0, 0, 0, 0);
    recv_int(c)
}

pub fn sqs_wave_slot_load(c: &mut Ctx, a: i32, b: i32) -> i32 {
    sqs_report_standby(c);
    sqs_iop_command_append(c, 0xF, a, b, 0, 0, 0, 0, 0);
    sqs_iop_command_send(c);
    sqs_report_standby_status(c, 1);
    recv_int(c)
}

pub fn sqs_wave_queue_load(c: &mut Ctx) {
    sqs_report_standby(c);
    sqs_iop_command_append(c, 0x10, 0, 0, 0, 0, 0, 0, 0);
    sqs_iop_command_send(c);
}

pub fn sqs_battle_wave_data_send(c: &mut Ctx, p: u32, _unused_size: i32) {
    sqs_report_standby(c);
    let w8 = c.int(p + bank::WORD_COUNT).wrapping_add(3) & !3;
    let bf = c.int(g_SqsBattleWaveSendFlags);
    let w4 = c.int(p + bank::DATA_BYTES).wrapping_add(c.int(p + bank::RECORD_COUNT).wrapping_shl(5));
    let v0 = w8.wrapping_mul(4).wrapping_add(0x20);
    let mut size = w4.wrapping_add(v0);
    c.set_int(g_SqsBattleWaveSendFlags, bf | 1);
    if size > 0x31000 {
        call::<i32>(
            c,
            F_printf,
            &[
                g_SqsWaveSendSizeErrFmt.into(),
                g_SqsSoundTagStr.into(),
                g_SqsAnsiRedUnderlineStr.into(),
                size.into(),
                g_SqsAnsiResetStr.into(),
            ],
        );
        size = 0x31000;
    }
    let iop = c.int(g_SqsIopWaveBufAddr);
    sqs_sif_dma_start(c, 1, p, iop, size);
    sqs_iop_command_append(c, 0x11, 0, 0, 0, 0, 0, 0, 0);
    sqs_iop_command_send(c);
}

pub fn sqs_init_wave_info(c: &mut Ctx, src: u32, _unused: i32, v: i32) {
    if c.int(g_SqsIopInitArg) == 0 {
        if src != 0 {
            let dst = c.int(g_SqsIopWaveInfoBuf);
            sqs_sif_dma_start(c, 1, src, dst, 0x5000);
            sqs_sif_dma_state(c, 1, 1);
        }
        let buf = c.word(g_SqsRpcSendBuf);
        c.set_int(buf, v);
        sqs_call_rpc(c, 4, 0);
    }
}

pub fn sqs_init_music_info(c: &mut Ctx, a: u32, _b: i32, cc: i32) {
    if c.int(g_SqsIopInitArg) == 0 {
        if a != 0 {
            let dst = c.int(g_SqsMusicInfoDst);
            sqs_sif_dma_start(c, 1, a, dst, 0x800);
            sqs_sif_dma_state(c, 1, 1);
        }
        let buf = c.word(g_SqsRpcSendBuf);
        c.set_int(buf, cc);
        sqs_call_rpc(c, 5, 0);
    }
}

pub fn sqs_init_wave_info_hdd(c: &mut Ctx, a: u32) {
    let dst = c.word(g_SqsRpcSendBuf);
    call::<u32>(c, F_strcpy, &[dst.into(), a.into()]);
    sqs_call_rpc(c, 6, 0);
}

pub fn sqs_init_music_info_hdd(c: &mut Ctx, a: u32) {
    let dst = c.word(g_SqsRpcSendBuf);
    call::<u32>(c, F_strcpy, &[dst.into(), a.into()]);
    sqs_call_rpc(c, 7, 0);
}

pub fn i_music_clear(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x13, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_music_data_send(c: &mut Ctx, m: u32) -> i32 {
    let magic = c.word(m + music_hdr::MAGIC);
    let mut size = c.int(m + music_hdr::SIZE);
    if magic != 0x204D4742 {
        if c.int(g_SqsDebugFlags) & 1 != 0 {
            // The original error path dereferences the invalid magic as an address.
            let b0 = c.u8(magic);
            let b1 = c.u8(magic + 1);
            let b2 = c.u8(magic + 2);
            let b3 = c.u8(magic + 3);
            call::<i32>(
                c,
                F_printf,
                &[g_SqsMusicHeadErrFmt.into(), b0.into(), b1.into(), b2.into(), b3.into()],
            );
        }
        size = -1;
    } else if size > 0 && size <= 0x10000 {
        sqs_report_standby(c);
        let dst = c.int(g_SqsIopMusicBufAddr);
        sqs_sif_dma_start(c, 1, m, dst, size);
        sqs_iop_command_append(c, 0x14, 0, 0, 0, 0, 0, 0, 0);
        sqs_iop_command_send(c);
    } else if c.int(g_SqsDebugFlags) & 1 != 0 {
        call::<i32>(c, F_printf, &[g_SqsMusicSizeErrFmt.into(), size.into()]);
    }
    size
}

pub fn sqs_music_data_read(c: &mut Ctx, a: i32) {
    sqs_report_standby(c);
    sqs_iop_command_append(c, 0x15, a, 0, 0, 0, 0, 0, 0);
    sqs_iop_command_send(c);
}

pub fn i_music_stop(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x12, a, 0, 0, 0, 0, 0, 0);
}

pub fn i_music_start(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x16, a, 0, 0, 0, 0, 0, 0);
    c.set_int(g_SqsMusicStartFlag, 1);
}

pub fn i_music_phrase_play(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x17, a, b, 0, 0, 0, 0, 0);
    c.set_int(g_SqsMusicStartFlag, 1);
}

pub fn i_music_play_fast(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x18, a, 0, 0, 0, 0, 0, 0);
    c.set_int(g_SqsMusicStartFlag, 1);
}

pub fn i_music_cross_play(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x19, a, b, 0, 0, 0, 0, 0);
    c.set_int(g_SqsMusicStartFlag, 1);
}

pub fn i_music_multi_play(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x23, a, 0, 0, 0, 0, 0, 0);
}

pub fn i_music_mute_set(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x22, a, b, 0, 0, 0, 0, 0);
}

pub fn i_music_volume_direct(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x1C, a, b & 0x7F, 0, 0, 0, 0, 0);
}

pub fn i_music_volume_translate(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    sqs_iop_command_append(c, 0x1D, a, b, cc & 0x7F, 0, 0, 0, 0);
}

pub fn i_music_volume_fade_out(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x24, a, b, 0, 0, 0, 0, 0);
}

pub fn i_music_tempo_direct(c: &mut Ctx, a: u8) {
    sqs_iop_command_append(c, 0x1E, a as i32, 0, 0, 0, 0, 0, 0);
}

pub fn i_music_tempo_translate(c: &mut Ctx, a: i32, b: u8) {
    sqs_iop_command_append(c, 0x1F, a, b as i32, 0, 0, 0, 0, 0);
}

pub fn i_music_pitch_direct(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x20, (a.wrapping_shl(8) | b) & 0xFFFF, 0, 0, 0, 0, 0, 0);
}

pub fn i_music_pitch_translate(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    sqs_iop_command_append(c, 0x21, a, (b.wrapping_shl(8) | cc) & 0xFFFF, 0, 0, 0, 0, 0);
}

pub fn i_music_replay_point_set(c: &mut Ctx) {
    sqs_iop_command_append(c, 0x1B, 0, 0, 0, 0, 0, 0, 0);
}

pub fn i_music_replay_point_clear(c: &mut Ctx, a: i32) {
    let v = if a > 0xFF { -1 } else { a };
    sqs_iop_command_append(c, 0x1A, v, 0, 0, 0, 0, 0, 0);
}

pub fn i_music_play_status(c: &mut Ctx, shift: i32) -> i32 {
    if shift != 0 {
        shift_history(c, g_SqsStatusHistory);
        sqs_call_rpc(c, 8, 1);
        let v = recv_int(c);
        c.set_int(g_SqsStatusHistory + hist::CURRENT, v);
    }
    c.int(g_SqsStatusHistory + hist::OLDEST)
        | c.int(g_SqsStatusHistory + hist::OLDER)
        | c.int(g_SqsStatusHistory + hist::PREVIOUS)
        | c.int(g_SqsStatusHistory + hist::CURRENT)
}

pub fn sqs_se_separate_clear(c: &mut Ctx, a0: i32) {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a0);
    sqs_call_rpc(c, 9, 0);
}

pub fn sqs_se_separate_mask_clear(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, e: i32, f: i32, g: i32, h: i32) {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    c.set_int(buf + 4, b);
    c.set_int(buf + 8, cc);
    c.set_int(buf + 12, d);
    c.set_int(buf + 16, e);
    c.set_int(buf + 20, f);
    c.set_int(buf + 24, g);
    c.set_int(buf + 28, h);
    sqs_call_rpc(c, 0xA, 0);
}

pub fn sqs_se_block_data_send(c: &mut Ctx, data: u32) {
    let size = c.int(data + se_hdr::SIZE);
    if size > 0 && size <= 0x10000 {
        sqs_report_standby(c);
        let size = c.int(data + se_hdr::SIZE);
        let dst = c.int(g_SqsIopMusicBufAddr);
        sqs_sif_dma_start(c, 1, data, dst, size);
        sqs_iop_command_append(c, 0x26, 0, 0, 0, 0, 0, 0, 0);
        sqs_iop_command_send(c);
    } else if c.int(g_SqsDebugFlags) & 1 != 0 {
        call::<i32>(c, F_printf, &[g_SqsSeBlockSendSizeErrFmt.into(), g_SqsSoundTagStr.into(), size.into()]);
    }
}

pub fn sqs_se_block_data_read(c: &mut Ctx, a: i32) -> i32 {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    sqs_call_rpc(c, 0xB, 1);
    recv_int(c)
}

pub fn sqs_se_separate_data_send(c: &mut Ctx, a: u32, b: i32, cc: i32) {
    if b > 0 && b <= 0x10000 {
        sqs_report_standby(c);
        let dst = c.int(g_SqsIopMusicBufAddr);
        sqs_sif_dma_start(c, 1, a, dst, b);
        sqs_iop_command_append(c, 0x27, b, cc, 0, 0, 0, 0, 0);
        sqs_iop_command_send(c);
    } else if c.int(g_SqsDebugFlags) & 1 != 0 {
        call::<i32>(c, F_printf, &[g_SqsSeSepSendSizeErrFmt.into(), g_SqsSoundTagStr.into(), b.into()]);
    }
}

pub fn sqs_se_block_wave_load(c: &mut Ctx, a: i32, b: i32) {
    if b == 1 {
        sqs_report_standby(c);
    }
    sqs_iop_command_append(c, 0x28, a, b, 0, 0, 0, 0, 0);
    sqs_iop_command_send(c);
    if b == 1 {
        sqs_report_standby_status(c, 1);
    }
}

pub fn sqs_se_separate_playing(c: &mut Ctx, a: i32) -> i32 {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    sqs_call_rpc(c, 0xC, 1);
    recv_int(c)
}

pub fn sqs_se_block_playing(c: &mut Ctx, a: u32) -> i32 {
    let mut r = 0;
    if (a | 0x8000_0000) != 0xFFFF_FFFF {
        let buf = c.word(g_SqsRpcSendBuf);
        c.set_word(buf, a);
        sqs_call_rpc(c, 0xD, 1);
        r = recv_int(c);
    }
    r
}

/// Next non-zero id of the timed sound effects.
fn next_time_play_counter(c: &mut Ctx) -> i32 {
    let n = c.int(g_SqsSeTimePlayCounter).wrapping_add(1);
    c.set_int(g_SqsSeTimePlayCounter, n);
    if n == 0 {
        c.set_int(g_SqsSeTimePlayCounter, 1);
    }
    c.int(g_SqsSeTimePlayCounter)
}

pub fn sqs_se_play(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) -> i32 {
    let t = next_time_play_counter(c);
    sqs_iop_command_append(c, 0x29, a, t, b, cc & 0x7F, d & 0x7F, 0, 0);
    let cur = c.int(g_SqsReply6History + hist::CURRENT);
    c.set_int(g_SqsReply6History + hist::CURRENT, cur | 1);
    t
}

pub fn sqs_se_time_play(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, e: i32) -> i32 {
    let t = next_time_play_counter(c);
    sqs_iop_command_append(c, 0x2A, a, t, b, cc & 0x7F, d & 0x7F, e, 0);
    let cur = c.int(g_SqsReply6History + hist::CURRENT);
    c.set_int(g_SqsReply6History + hist::CURRENT, cur | 1);
    t
}

pub fn sqs_se_stop(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x25, a, b, 0, 0, 0, 0, 0);
}

pub fn sqs_se_volume_direct(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    sqs_iop_command_append(c, 0x2B, a, b, cc & 0x7F, 0, 0, 0, 0);
}

pub fn sqs_se_volume_translate(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    sqs_iop_command_append(c, 0x2C, a, b, cc, d & 0x7F, 0, 0, 0);
}

pub fn sqs_se_volume_fade_out(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    sqs_iop_command_append(c, 0x31, a, b, cc, 0, 0, 0, 0);
}

pub fn sqs_se_pan_direct(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    sqs_iop_command_append(c, 0x2D, a, b, cc & 0x7F, 0, 0, 0, 0);
}

pub fn sqs_se_pan_translate(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    sqs_iop_command_append(c, 0x2E, a, b, cc, d & 0x7F, 0, 0, 0);
}

pub fn sqs_se_pitch_direct(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    sqs_iop_command_append(c, 0x2F, a, b, (cc.wrapping_shl(8) | d) & 0xFFFF, 0, 0, 0, 0);
}

pub fn sqs_se_pitch_translate(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, e: i32) {
    let v = d.wrapping_shl(8) | e;
    sqs_iop_command_append(c, 0x30, a, b, cc, v & 0xFFFF, 0, 0, 0);
}

pub fn sqs_se_play_status(c: &mut Ctx, shift: i32) -> i32 {
    if shift != 0 {
        shift_history(c, g_SqsReply6History);
        sqs_call_rpc(c, 0xE, 1);
        let v = recv_int(c);
        c.set_int(g_SqsReply6History + hist::CURRENT, v);
    }
    c.int(g_SqsReply6History + hist::OLDEST)
        | c.int(g_SqsReply6History + hist::OLDER)
        | c.int(g_SqsReply6History + hist::PREVIOUS)
        | c.int(g_SqsReply6History + hist::CURRENT)
}

pub fn i_voice_stop(c: &mut Ctx) {
    sqs_iop_command_append(c, 0x32, 0, 0, 0, 0, 0, 0, 0);
}

pub fn i_voice_play_status(c: &mut Ctx, _a: i32) -> i32 {
    c.int(g_SqsVoicePlayFlag)
}

pub fn i_voice_standby(c: &mut Ctx, name: u32, b: i32, cc: i32) {
    sqs_report_standby(c);
    sqs_iop_command_append(c, 0x34, name as i32, b, cc, 0, 0, 0, 0);
    sqs_iop_command_send(c);
}

pub fn i_voice_start(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x35, a & 0x7F, b & 0x7F, 0, 0, 0, 0, 0);
    c.set_int(g_SqsVoiceStartFlag, 1);
    c.set_int(g_SqsVoicePlayFlag, 1);
}

pub fn i_voice_volume_direct(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x3A, a & 0x7F, 0, 0, 0, 0, 0, 0);
}

pub fn i_voice_volume_translate(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x3B, a, b & 0x7F, 0, 0, 0, 0, 0);
}

pub fn i_voice_pan_direct(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x3C, a & 0x7F, 0, 0, 0, 0, 0, 0);
}

pub fn i_voice_pan_translate(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x3D, a, b & 0x7F, 0, 0, 0, 0, 0);
}

/// Prediction of one ADPCM sample from the two previous ones.
fn adpcm_predict(s0: i32, s1: i32, c0: i32, c1: i32) -> i32 {
    s0.wrapping_mul(c0).wrapping_add(s1.wrapping_mul(c1)) >> 6
}

/// One block of 0x100 samples per channel: 16 bytes of ADPCM frames, decoded into `dst` (16-bit samples).
fn adpcm_block(c: &mut Ctx, src: &mut u32, dst: &mut u32, st: u32) {
    let blk = dst.wrapping_add(0x200);
    loop {
        let code = c.u8(*src);
        *src = src.wrapping_add(1);
        let shift = (code & 0xF) as i32;
        let k = g_SqsAdpcmCoeffTable.wrapping_add(((code >> 4) as u32) * 8);
        let c0 = c.int(k);
        let c1 = c.int(k + 4);
        for _ in 0..8 {
            let x = (((c.u8(*src) as i32).wrapping_shl(28)) >> 16) >> shift;
            let s0 = c.int(st);
            let s1 = c.int(st + 4);
            let v = x.wrapping_add(adpcm_predict(s0, s1, c0, c1));
            c.set_int(st + 4, s0);
            c.set_int(st, v);
            c.set_u16(*dst, v as u16);
            *dst = dst.wrapping_add(2);

            let y = (((c.u8(*src) & 0xF0) as i32).wrapping_shl(24) >> 16) >> shift;
            let t0 = c.int(st);
            let t1 = c.int(st + 4);
            let v2 = y.wrapping_add(adpcm_predict(t0, t1, c0, c1));
            *src = src.wrapping_add(1);
            c.set_int(st + 4, t0);
            c.set_int(st, v2);
            c.set_u16(*dst, v2 as u16);
            *dst = dst.wrapping_add(2);
        }
        if !(*dst < blk) {
            break;
        }
    }
}

/// Decodes ADPCM data from `src` into the 16-bit stereo buffer `dst`.
pub fn sqs_adpcm_arrange(c: &mut Ctx, src: u32, dst: u32) {
    let start = dst;
    let mut src = src;
    let mut dst = dst;
    loop {
        adpcm_block(c, &mut src, &mut dst, g_SqsAdpcmStateLeft);
        adpcm_block(c, &mut src, &mut dst, g_SqsAdpcmStateRight);
        if !(dst < start.wrapping_add(0x6400)) {
            break;
        }
    }
}

pub fn sqs_straight_streaming_digital_frame_pack(c: &mut Ctx, a: i32, b: i32) {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    c.set_int(buf + 4, b);
    sqs_call_rpc(c, 0x11, 0);
}

pub fn func_00252f10(c: &mut Ctx, a: i32, b: i32) {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    c.set_int(buf + 4, b);
    sqs_call_rpc(c, 0x13, 0);
}

pub fn sqs_straight_streaming_stop(c: &mut Ctx) {
    sqs_iop_command_append(c, 0x33, 0, 0, 0, 0, 0, 0, 0);
    c.set_int(g_SqsStraightHalfReadyMask, 3);
    c.set_int(g_SqsStraightStreamActive, 0);
}

pub fn sqs_straight_streaming_stop_keep_pos(c: &mut Ctx) {
    sqs_iop_command_append(c, 0x33, 1, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_straight_streaming_next_half(c: &mut Ctx) -> i32 {
    let idx = c.int(g_SqsIopStatus + 4 * 4);
    c.set_int(g_SqsStraightPlaybackIndex, idx);
    if c.int(g_SqsDebugFlags) & 2 != 0 {
        call::<i32>(
            c,
            F_printf,
            &[g_SqsStraightPlaybackIndexFmt.into(), g_SqsSoundTagStr.into(), idx.into()],
        );
    }
    c.set_int(g_SqsStraightStreamStatus + stream::PLAYBACK_INDEX, idx);
    if c.int(g_SqsStraightStreamActive) != 0 {
        let b = idx & 1;
        let mask = c.int(g_SqsStraightHalfReadyMask);
        if ((mask >> b) & 1) == 0 {
            c.set_int(g_SqsStraightHalfReadyMask, mask | (1 << b));
        }
    }
    c.int(g_SqsIopStatus + 4 * 4)
}

pub fn sqs_straight_streaming_digital_mode_set(c: &mut Ctx, a: i32) -> i32 {
    sqs_iop_command_send(c);
    sqs_report_standby(c);
    sqs_iop_command_append(c, 0x39, a, 0, 0, 0, 0, 0, 0);
    sqs_iop_command_send(c);
    0
}

pub fn sqs_straight_streaming_data_enable_status(c: &mut Ctx) -> i32 {
    c.set_int(g_SqsStraightStreamStatus + stream::MISSED_HALF, 0);
    let idx = c.int(g_SqsStraightIopPlaybackIndex);
    c.set_int(g_SqsStraightPlaybackIndex, idx);
    if c.int(g_SqsDebugFlags) & 2 != 0 {
        call::<i32>(
            c,
            F_printf,
            &[g_SqsStraightPlaybackIndexFmt.into(), g_SqsSoundTagStr.into(), idx.into()],
        );
    }
    c.set_int(g_SqsStraightStreamStatus + stream::PLAYBACK_INDEX, idx);
    let active = c.int(g_SqsStraightStreamActive) != 0;
    if active {
        if c.int(g_SqsStraightLastPlaybackIndex) != idx {
            if ((c.int(g_SqsStraightHalfReadyMask) >> (idx & 1)) & 1) != 0 {
                c.set_int(g_SqsStraightStreamStatus + stream::MISSED_HALF, 1);
            }
        }
        c.set_int(g_SqsStraightLastPlaybackIndex, idx);
        let mask = c.int(g_SqsStraightHalfReadyMask) | (1 << (idx & 1));
        c.set_int(g_SqsStraightHalfReadyMask, mask);
    }
    let mut r = c.int(g_SqsStraightHalfReadyMask);
    if active {
        r &= !(1 << (idx & 1));
    }
    r
}

pub fn sqs_straight_streaming_record(c: &mut Ctx) -> u32 {
    let io = c.int(g_SqsStraightStreamIopStatus);
    c.set_int(g_SqsStraightStreamStatus + stream::IOP_STATUS, io);
    g_SqsStraightStreamStatus
}

pub fn sqs_straight_streaming_start(c: &mut Ctx) {
    let flags = c.int(g_SqsStraightStreamSendFlags);
    sqs_iop_command_append(c, 0x38, flags, 0, 0, 0, 0, 0, 0);
    c.set_int(g_SqsStraightIopPlaybackIndex, 0);
    c.set_int(g_SqsStraightStreamActive, 1);
    c.set_int(g_SqsStraightStreamStatus + stream::MISSED_HALF, 0);
}

pub fn sqs_straight_streaming_volume_direct(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x3E, a & 0x7F, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_straight_streaming_volume_translate(c: &mut Ctx, a: i32, b: i32) {
    sqs_iop_command_append(c, 0x3F, a, b & 0x7F, 0, 0, 0, 0, 0);
}

pub fn sqs_battle_streaming_data_send(c: &mut Ctx, a: i32, b: i32) {
    if a != 0 || b != 0 {
        if c.int(g_SqsBattleWaveSendFlags) & 1 != 0 {
            let blocked = c.int(g_SqsBattleWaveSendBlockedFlags);
            c.set_int(g_SqsBattleWaveSendBlockedFlags, blocked | 1);
            return;
        }
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let t = g_SqsSifDmaTransfers;
        let mut p = t;
        let mut n: i32 = 0;
        if a != 0 {
            c.set_int(t + dma::EE_ADDRESS, a);
            let iop = c.int(g_SqsIopWaveBufAddr);
            c.set_int(p + dma::IOP_ADDRESS, iop);
            n = 1;
            let len = c.int(a as u32 + 12).wrapping_shl(11);
            c.set_int(p + dma::SIZE, len);
            c.set_int(p + dma::ATTRIBUTES, SIF_DMA_NORMAL);
        }
        if b != 0 {
            if n != 0 {
                p = p.wrapping_add(0x10);
            }
            c.set_int(p + dma::EE_ADDRESS, b);
            let iop = c.int(g_SqsIopWaveBufAddr).wrapping_add(0x10000);
            c.set_int(p + dma::IOP_ADDRESS, iop);
            n += 1;
            let len = c.int(b as u32 + 12).wrapping_shl(11);
            c.set_int(p + dma::SIZE, len);
            c.set_int(p + dma::ATTRIBUTES, SIF_DMA_NORMAL);
        }
        let mut r = call::<i32>(c, F_sceSifSetDma, &[t.into(), n.into()]);
        while r == 0 {
            r = call::<i32>(c, F_sceSifSetDma, &[t.into(), n.into()]);
        }
        c.set_int(g_SqsSifDmaId, r);
    }
}

pub fn sqs_battle_streaming_start(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    sqs_iop_command_append(c, 0x36, a & 1, b & 0x7F, cc & 0x7F, 0, 0, 0, 0);
    c.set_int(g_SqsVoiceStartFlag, 1);
    c.set_int(g_SqsVoicePlayFlag, 1);
}

pub fn sqs_shout_streaming_data_send(c: &mut Ctx, a: i32, b: i32) {
    if a != 0 {
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let t = g_SqsSifDmaTransfers;
        let mut p = t;
        let n: i32;
        let shout = c.int(g_SqsIopShoutBufAddr);
        if b > 0xA0000 {
            c.set_int(t + dma::EE_ADDRESS, a);
            c.set_int(t + dma::SIZE, 0x80000);
            c.set_int(t + dma::IOP_ADDRESS, shout);
            c.set_int(t + dma::ATTRIBUTES, SIF_DMA_NORMAL);
            p = p.wrapping_add(0x10);
            n = 2;
            c.set_int(p + dma::EE_ADDRESS, a.wrapping_add(0x80000));
            c.set_int(p + dma::IOP_ADDRESS, shout.wrapping_add(0x80000));
            c.set_int(p + dma::SIZE, b.wrapping_sub(0x80000));
        } else {
            c.set_int(t + dma::EE_ADDRESS, a);
            n = 1;
            c.set_int(t + dma::SIZE, b);
            c.set_int(t + dma::IOP_ADDRESS, shout);
        }
        c.set_int(p + dma::ATTRIBUTES, SIF_DMA_NORMAL);
        let mut r = call::<i32>(c, F_sceSifSetDma, &[t.into(), n.into()]);
        while r == 0 {
            r = call::<i32>(c, F_sceSifSetDma, &[t.into(), n.into()]);
        }
        c.set_int(g_SqsSifDmaId, r);
    }
}

pub fn sqs_shout_streaming_start(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x37, a, 0x40, 0x7F, 0, 0, 0, 0);
    c.set_int(g_SqsShoutStartFlag, 1);
    c.set_int(g_SqsShoutPlayState, 1);
}

pub fn sqs_shout_streaming_play_state(c: &mut Ctx, _a: i32) -> i32 {
    c.int(g_SqsShoutPlayState)
}

pub fn sqs_set_project_base(c: &mut Ctx, a: u32) -> i32 {
    let dst = c.word(g_SqsRpcSendBuf);
    call::<u32>(c, F_strcpy, &[dst.into(), a.into()]);
    sqs_call_rpc(c, 2, 1);
    recv_int(c)
}

pub fn sqs_get_iop_build_date(c: &mut Ctx) -> u32 {
    sqs_call_rpc(c, 3, 1);
    c.word(g_SqsRpcRecvBuf)
}

pub fn sqs_get_build_date(c: &mut Ctx, buf: u32) {
    call::<i32>(c, F_sprintf, &[buf.into(), g_SqsBuildDateFmt.into(), g_SqsBuildDateStr.into()]);
}

pub fn sqs_set_debug_flag(c: &mut Ctx, bit: i32, set: i32) {
    let flags = c.int(g_SqsDebugFlags);
    if set != 0 {
        c.set_int(g_SqsDebugFlags, flags | (1 << bit));
    } else {
        c.set_int(g_SqsDebugFlags, flags & !(1 << bit));
    }
}

pub fn sqs_spu_capture_read(c: &mut Ctx, out: u32) -> i32 {
    while call::<i32>(c, F_sceSifCheckStatRpc, &[g_SqsIopRpcClient.into()]) != 0 {
        spin();
    }
    loop {
        let send = c.word(g_SqsRpcSendBuf);
        let r = call::<i32>(
            c,
            F_sceSifCallRpc,
            &[
                g_SqsIopRpcClient.into(),
                0x18i32.into(),
                0i32.into(),
                send.into(),
                0i32.into(),
                out.into(),
                0x840i32.into(),
                0u32.into(),
                0u32.into(),
            ],
        );
        if r >= 0 {
            break;
        }
        spin();
    }
    c.int(out)
}

pub fn sqs_wave_get_spu_addr(c: &mut Ctx, a: i32) -> i32 {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    sqs_call_rpc(c, 0x19, 1);
    recv_int(c)
}

/// Writes the nine parameters of an SPU voice command in the send buffer.
fn store_nine(c: &mut Ctx, v: [i32; 9]) {
    let buf = c.word(g_SqsRpcSendBuf);
    for (k, x) in v.iter().enumerate() {
        c.set_int(buf + 4 * k as u32, *x);
    }
}

pub fn sqs_spu_voice_key_on(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) -> i32 {
    store_nine(c, [a, b, cc, d, e, f, g, h, i]);
    sqs_call_rpc(c, 0x1A, 1);
    recv_int(c)
}

pub fn sqs_spu_voice_set_param(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) -> i32 {
    store_nine(c, [a, b, cc, d, e, f, g, h, i]);
    sqs_call_rpc(c, 0x1B, 1);
    recv_int(c)
}

pub fn sqs_spu_voice_key_off_all(c: &mut Ctx) -> i32 {
    sqs_call_rpc(c, 0x1C, 1);
    recv_int(c)
}

pub fn sqs_spu_voice_set_dry_wet(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    c.set_int(buf + 4, b);
    sqs_call_rpc(c, 0x1D, 1);
    recv_int(c)
}

pub fn sqs_get_se_track_cmd_counts(c: &mut Ctx, a: i32) -> u32 {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    sqs_call_rpc(c, 0x1F, 1);
    c.word(g_SqsRpcRecvBuf)
}

pub fn sqs_clear_se_track_cmd_counts(c: &mut Ctx) -> i32 {
    sqs_call_rpc(c, 0x20, 1);
    recv_int(c)
}

pub fn sqs_se_track_elapsed_time(c: &mut Ctx) -> i32 {
    sqs_call_rpc(c, 0x21, 1);
    recv_int(c)
}

pub fn func_00253c60(c: &mut Ctx, a: i32) -> i32 {
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    sqs_call_rpc(c, 0x22, 1);
    recv_int(c)
}

pub fn sqs_report_iop_sound_load(c: &mut Ctx) -> i32 {
    let mut result: i32 = 0;
    sqs_call_rpc(c, 30, 1);
    let p = c.word(g_SqsRpcRecvBuf);
    let total = c.int(p);
    if total != 0 {
        let a = c.int(p + 4) as i64;
        let prod = a.wrapping_mul(100);
        let total64 = total as i64;
        result = prod.wrapping_div(total64) as i32;
        let rest = prod.wrapping_sub(result.wrapping_mul(total) as i64);
        result = result.wrapping_mul(1000);
        result |= rest.wrapping_mul(1000).wrapping_div(total64) as i32;
    }
    result
}

pub fn sqs_iop_sound_info_request(c: &mut Ctx, a: i32) -> i32 {
    if sqs_sif_dma_state(c, 1, 0) < 0 {
        let buf = c.word(g_SqsRpcSendBuf);
        c.set_int(buf, a);
        sqs_call_rpc(c, 0x15, 0);
    }
    recv_int(c)
}

pub fn sqs_get_spu_memory_map(c: &mut Ctx) -> u32 {
    sqs_call_rpc(c, 0x16, 1);
    c.word(g_SqsRpcRecvBuf)
}

pub fn sqs_get_iop_memory_map(c: &mut Ctx) -> u32 {
    sqs_call_rpc(c, 0x17, 1);
    c.word(g_SqsRpcRecvBuf)
}

pub fn sqs_print_se_separate_info(c: &mut Ctx) {
    sqs_call_rpc(c, 0x23, 0);
}

pub fn sqs_print_wave_info(c: &mut Ctx) {
    sqs_call_rpc(c, 0x24, 0);
}

pub fn sqs_print_music_info(c: &mut Ctx) {
    sqs_call_rpc(c, 0x25, 0);
}

pub fn sqs_print_se_play_info(c: &mut Ctx) {
    sqs_call_rpc(c, 0x26, 0);
}

pub fn sqs_set_cycle_mode(c: &mut Ctx, a: i32) {
    sqs_iop_command_append(c, 0x4, a, 0, 0, 0, 0, 0, 0);
}

pub fn sqs_set_straight_stream_area_size(c: &mut Ctx, a: i32) {
    c.set_int(g_SqsStraightStreamAreaSize, a);
    sqs_iop_command_append(c, 0x40, a, 0, 0, 0, 0, 0, 0);
}

/// Binds the two IOP RPC clients, then gives the IOP the buffers it uses; returns the music buffer address.
pub fn sqs_init_iop(c: &mut Ctx, a: i32) -> i32 {
    loop {
        if call::<i32>(c, F_sceSifBindRpc, &[g_SqsIopRpcClient.into(), 0x1000u32.into(), 0i32.into()]) < 0 {
            return 0;
        }
        let second = g_SqsIopRpcClient + client::SIZE;
        if call::<i32>(c, F_sceSifBindRpc, &[second.into(), 0x1001u32.into(), 0i32.into()]) < 0 {
            return 0;
        }
        let serve0 = c.word(g_SqsIopRpcClient + client::SERVE);
        let serve1 = c.word(second + client::SERVE);
        if serve0 != 0 && serve1 != 0 {
            break;
        }
        let mut i: i32 = 0x10000;
        while i != 0 {
            i -= 1;
        }
    }
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    c.set_int(g_SqsBattleWaveSendFlags, 0);
    c.set_int(g_SqsBattleWaveSendBlockedFlags, 0);
    c.set_int(g_SqsStraightStreamActive, 0);
    c.set_int(g_SqsStraightHalfReadyMask, 3);
    c.set_int(g_SqsIopInitArg, a);
    let buf = c.word(g_SqsRpcSendBuf);
    c.set_int(buf, a);
    c.set_word(g_SqsStandbyEndFunc, 0);
    c.set_word(buf + 4, g_SqsIopStatus);
    sqs_call_rpc(c, 1, 1);
    let recv = c.word(g_SqsRpcRecvBuf);
    let music = c.int(recv);
    c.set_int(g_SqsIopMusicBufAddr, music);
    let wave_info = c.int(recv + 4);
    c.set_int(g_SqsIopWaveInfoBuf, wave_info);
    let music_dst = c.int(recv + 8);
    c.set_int(g_SqsMusicInfoDst, music_dst);
    let wave_buf = c.int(recv + 12);
    c.set_int(g_SqsIopWaveBufAddr, wave_buf);
    let shout = c.int(recv + 16);
    c.set_int(g_SqsIopShoutBufAddr, shout);
    c.set_int(g_SqsStraightStreamAreaSize, 0xC800);
    c.set_int(g_SqsDebugFlags, 1);
    for k in 0..16u32 {
        c.set_int(g_SqsIopStatus + 60 - 4 * k, 0);
    }
    c.int(g_SqsIopMusicBufAddr)
}

game! {
    F_Sqs_CallRpc => sqs_call_rpc(i32, i32);
    F_Sqs_CallRpc2 => sqs_call_rpc2(i32, i32, u32, u32);
    F_SqsIopCommandAppend => sqs_iop_command_append(i32, i32, i32, i32, i32, i32, i32, i32);
    F_SqsIopCommandSend => sqs_iop_command_send() -> i32;
    F_SqsSifDmaStart => sqs_sif_dma_start(i32, u32, i32, i32) -> i32;
    F_SqsSifDmaState => sqs_sif_dma_state(i32, i32) -> i32;
    F_SqsReportStandbyEndFunc => sqs_report_standby_end_func(u32);
    F_SqsDataSendingCompleted => sqs_data_sending_completed(i32) -> i32;
    F_SqsSetStandbyEndFunc => sqs_set_standby_end_func(u32, i32) -> u32;
    F_SqsReportStandbyStatus => sqs_report_standby_status(i32) -> i32;
    F_SqsReportStandby => sqs_report_standby();
    F_SqsIopSoundSystemStatus => sqs_iop_sound_system_status() -> i32;
    F_SqsIopSoundErrorStatus => sqs_iop_sound_error_status() -> i32;
    F_SqsReportIopSoundStatus => sqs_report_iop_sound_status(i32) -> i32;
    F_SqsGetBattleWaveSendFlags => sqs_get_battle_wave_send_flags() -> i32;
    F_SqsGetBattleWaveSendBlockedFlags => sqs_get_battle_wave_send_blocked_flags() -> i32;
    F_SqsAllVoiceTerminate => sqs_all_voice_terminate();
    F_SqsSetCdSpindleCtrl => sqs_set_cd_spindle_ctrl(i32);
    F_SqsSetSpdifCopyProhibit => sqs_set_spdif_copy_prohibit(i32);
    F_SqsSetPlayMode => sqs_set_play_mode(i32);
    F_SqsSpuMemorySortSwitch => sqs_spu_memory_sort_switch(i32);
    F_SqsSetSeAllTrackAlloc => sqs_set_se_all_track_alloc(i32);
    F_SqsSetReverbEnable => sqs_set_reverb_enable(i32);
    F_SqsSetMusicKeyScaleSwitch => sqs_set_music_key_scale_switch(i32);
    F_SqsSoundMuteSet => sqs_sound_mute_set(i32, i32);
    F_SqsSetReverb => sqs_set_reverb(i32, i32, i32, i32, i32);
    F_SqsSetReverbDepth => sqs_set_reverb_depth(i32, i32);
    F_SqsSetReverbPlaySwitch => sqs_set_reverb_play_switch(i32);
    F_SqsWaveFree => sqs_wave_free(i32) -> i32;
    F_SqsWaveSlotFreeAll => sqs_wave_slot_free_all(u32) -> i32;
    F_SqsWaveSlotLoad => sqs_wave_slot_load(i32, i32) -> i32;
    F_SqsWaveQueueLoad => sqs_wave_queue_load();
    F_SqsBattleWaveDataSend => sqs_battle_wave_data_send(u32, i32);
    F_SqsInitWaveInfo => sqs_init_wave_info(u32, i32, i32);
    F_SqsInitMusicInfo => sqs_init_music_info(u32, i32, i32);
    F_SqsInitWaveInfoHdd => sqs_init_wave_info_hdd(u32);
    F_SqsInitMusicInfoHdd => sqs_init_music_info_hdd(u32);
    F_iMusicClear => i_music_clear(i32);
    F_SqsMusicDataSend => sqs_music_data_send(u32) -> i32;
    F_SqsMusicDataRead => sqs_music_data_read(i32);
    F_iMusicStop => i_music_stop(i32);
    F_iMusicStart => i_music_start(i32);
    F_iMusicPhrasePlay => i_music_phrase_play(i32, i32);
    F_iMusicPlayFast => i_music_play_fast(i32);
    F_iMusicCrossPlay => i_music_cross_play(i32, i32);
    F_iMusicMultiPlay => i_music_multi_play(i32);
    F_iMusicMuteSet => i_music_mute_set(i32, i32);
    F_iMusicVolumeDirect => i_music_volume_direct(i32, i32);
    F_iMusicVolumeTranslate => i_music_volume_translate(i32, i32, i32);
    F_iMusicVolumeFadeOut => i_music_volume_fade_out(i32, i32);
    F_iMusicTempoDirect => i_music_tempo_direct(u8);
    F_iMusicTempoTranslate => i_music_tempo_translate(i32, u8);
    F_iMusicPitchDirect => i_music_pitch_direct(i32, i32);
    F_iMusicPitchTranslate => i_music_pitch_translate(i32, i32, i32);
    F_iMusicReplayPointSet => i_music_replay_point_set();
    F_iMusicReplayPointClear => i_music_replay_point_clear(i32);
    F_iMusicPlayStatus => i_music_play_status(i32) -> i32;
    F_SqsSeSeparateClear => sqs_se_separate_clear(i32);
    F_SqsSeSeparateMaskClear => sqs_se_separate_mask_clear(i32, i32, i32, i32, i32, i32, i32, i32);
    F_SqsSeBlockDataSend => sqs_se_block_data_send(u32);
    F_SqsSeBlockDataRead => sqs_se_block_data_read(i32) -> i32;
    F_SqsSeSeparateDataSend => sqs_se_separate_data_send(u32, i32, i32);
    F_SqsSeBlockWaveLoad => sqs_se_block_wave_load(i32, i32);
    F_SqsSeSeparatePlaying => sqs_se_separate_playing(i32) -> i32;
    F_SqsSeBlockPlaying => sqs_se_block_playing(u32) -> i32;
    F_SqsSePlay => sqs_se_play(i32, i32, i32, i32) -> i32;
    F_SqsSeTimePlay => sqs_se_time_play(i32, i32, i32, i32, i32) -> i32;
    F_SqsSeStop => sqs_se_stop(i32, i32);
    F_SqsSeVolumeDirect => sqs_se_volume_direct(i32, i32, i32);
    F_SqsSeVolumeTranslate => sqs_se_volume_translate(i32, i32, i32, i32);
    F_SqsSeVolumeFadeOut => sqs_se_volume_fade_out(i32, i32, i32);
    F_SqsSePanDirect => sqs_se_pan_direct(i32, i32, i32);
    F_SqsSePanTranslate => sqs_se_pan_translate(i32, i32, i32, i32);
    F_SqsSePitchDirect => sqs_se_pitch_direct(i32, i32, i32, i32);
    F_SqsSePitchTranslate => sqs_se_pitch_translate(i32, i32, i32, i32, i32);
    F_SqsSePlayStatus => sqs_se_play_status(i32) -> i32;
    F_iVoiceStop => i_voice_stop();
    F_iVoicePlayStatus => i_voice_play_status(i32) -> i32;
    F_iVoiceStandby => i_voice_standby(u32, i32, i32);
    F_iVoiceStart => i_voice_start(i32, i32);
    F_iVoiceVolumeDirect => i_voice_volume_direct(i32);
    F_iVoiceVolumeTranslate => i_voice_volume_translate(i32, i32);
    F_iVoicePanDirect => i_voice_pan_direct(i32);
    F_iVoicePanTranslate => i_voice_pan_translate(i32, i32);
    F_SqsAdpcmArrange => sqs_adpcm_arrange(u32, u32);
    F_SqsStraightStreamingDigitalFramePack => sqs_straight_streaming_digital_frame_pack(i32, i32);
    F_func_00252F10 => func_00252f10(i32, i32);
    F_SqsStraightStreamingStop => sqs_straight_streaming_stop();
    F_SqsStraightStreamingStopKeepPos => sqs_straight_streaming_stop_keep_pos();
    F_SqsStraightStreamingNextHalf => sqs_straight_streaming_next_half() -> i32;
    F_SqsStraightStreamingDigitalModeSet => sqs_straight_streaming_digital_mode_set(i32) -> i32;
    F_SqsStraightStreamingDataEnableStatus => sqs_straight_streaming_data_enable_status() -> i32;
    F_SqsStraightStreamingRecord => sqs_straight_streaming_record() -> u32;
    F_SqsStraightStreamingStart => sqs_straight_streaming_start();
    F_SqsStraightStreamingVolumeDirect => sqs_straight_streaming_volume_direct(i32);
    F_SqsStraightStreamingVolumeTranslate => sqs_straight_streaming_volume_translate(i32, i32);
    F_SqsBattleStreamingDataSend => sqs_battle_streaming_data_send(i32, i32);
    F_SqsBattleStreamingStart => sqs_battle_streaming_start(i32, i32, i32);
    F_SqsShoutStreamingDataSend => sqs_shout_streaming_data_send(i32, i32);
    F_SqsShoutStreamingStart => sqs_shout_streaming_start(i32);
    F_SqsShoutStreamingPlayState => sqs_shout_streaming_play_state(i32) -> i32;
    F_SqsSetProjectBase => sqs_set_project_base(u32) -> i32;
    F_SqsGetIopBuildDate => sqs_get_iop_build_date() -> u32;
    F_SqsGetBuildDate => sqs_get_build_date(u32);
    F_SqsSetDebugFlag => sqs_set_debug_flag(i32, i32);
    F_SqsSpuCaptureRead => sqs_spu_capture_read(u32) -> i32;
    F_SqsWaveGetSpuAddr => sqs_wave_get_spu_addr(i32) -> i32;
    F_SqsSpuVoiceKeyOn => sqs_spu_voice_key_on(i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32;
    F_SqsSpuVoiceSetParam => sqs_spu_voice_set_param(i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32;
    F_SqsSpuVoiceKeyOffAll => sqs_spu_voice_key_off_all() -> i32;
    F_SqsSpuVoiceSetDryWet => sqs_spu_voice_set_dry_wet(i32, i32) -> i32;
    F_SqsGetSeTrackCmdCounts => sqs_get_se_track_cmd_counts(i32) -> u32;
    F_SqsClearSeTrackCmdCounts => sqs_clear_se_track_cmd_counts() -> i32;
    F_SqsSeTrackElapsedTime => sqs_se_track_elapsed_time() -> i32;
    F_func_00253C60 => func_00253c60(i32) -> i32;
    F_SqsReportIopSoundLoad => sqs_report_iop_sound_load() -> i32;
    F_SqsIopSoundInfoRequest => sqs_iop_sound_info_request(i32) -> i32;
    F_SqsGetSpuMemoryMap => sqs_get_spu_memory_map() -> u32;
    F_SqsGetIopMemoryMap => sqs_get_iop_memory_map() -> u32;
    F_SqsPrintSeSeparateInfo => sqs_print_se_separate_info();
    F_SqsPrintWaveInfo => sqs_print_wave_info();
    F_SqsPrintMusicInfo => sqs_print_music_info();
    F_SqsPrintSePlayInfo => sqs_print_se_play_info();
    F_SqsSetCycleMode => sqs_set_cycle_mode(i32);
    F_SqsSetStraightStreamAreaSize => sqs_set_straight_stream_area_size(i32);
    F_SqsInitIop => sqs_init_iop(i32) -> i32;
}
