//! Sound effect (SEP) transfer queue and per-character sound bookkeeping of the battle: registers the SEP data of
//! a character or of the battle, sends them to the sound driver in order, clears them, and starts voices and shouts.
use crate::prelude::*;

const D_00662EE8: u32 = 0x0066_2EE8;

mod transfer {
    pub const DATA: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
    pub const WAVE: u32 = 0x8;
    pub const FLAGS: u32 = 0x8;
    pub const OWNER: u32 = 0x9;
    pub const STATE: u32 = 0xa;
    pub const STRIDE: u32 = 0xc;
}

mod btl_chr {
    pub const ID: u32 = 0xc;
    pub const SEP_IDS: u32 = 0xb6c;
    pub const SOUND_READY: u32 = 0xbec;
    pub const PENDING_SOUND_TRANSFERS: u32 = 0xbed;
    pub const SOUND_TRANSFER_COUNT: u32 = 0xbee;
}

mod game_state {
    pub const COMMON_SOUND_READY: u32 = 0x1759;
    pub const PENDING_COMMON_SOUND_TRANSFERS: u32 = 0x175a;
    pub const COMMON_SEP_IDS: u32 = 0x175c;
}

/// Address of queue entry `index` (16 entries).
fn entry(index: i32) -> u32 {
    g_SepTransQueue.wrapping_add((index as u32).wrapping_mul(transfer::STRIDE))
}

pub fn ms_sep_trans_init(c: &mut Ctx) {
    c.set_int(g_SepTransHead, 0);
    c.set_int(g_SepTransCount, 0);
    c.set_int(D_00662EE8, 0);
    for i in (0..=127u32).rev() {
        c.set_int(btl + game_state::COMMON_SEP_IDS + i * 4, 0);
    }
    c.set_u8(btl + game_state::COMMON_SOUND_READY, 0);
    c.set_u8(btl + game_state::PENDING_COMMON_SOUND_TRANSFERS, 0);
}

pub fn ms_sep_trans_check(c: &mut Ctx) -> i32 {
    if c.int(g_SepTransCount) != 0 { -1 } else { 0 }
}

pub fn ms_sep_trans_check_wave(c: &mut Ctx) -> i32 {
    let mut r = 0;
    if c.int(g_SepTransCount) > 0 {
        let e = entry(c.int(g_SepTransHead));
        r = 2;
        if c.u8(e + transfer::WAVE) == 0 {
            r = 1;
        }
    }
    r
}

pub fn ms_sep_trans_regist(c: &mut Ctx, owner: i32, data: u32, size: i32, wave: i32) {
    while c.int(g_SepTransCount) >= 0x10 {
        ms_sep_trans_process(c);
    }
    let tail = c.int(g_SepTransHead).wrapping_add(c.int(g_SepTransCount));
    let count = c.int(g_SepTransCount).wrapping_add(1);
    c.set_int(g_SepTransCount, count);
    let e = entry(tail % 16);
    c.set_word(e + transfer::DATA, data);
    c.set_int(e + transfer::SIZE, size);
    c.set_u8(e + transfer::OWNER, owner as u8);
    c.set_u8(e + transfer::WAVE, wave as u8);
    c.set_u8(e + transfer::STATE, 0);
}

pub fn ms_sep_trans_process(c: &mut Ctx) -> i32 {
    if c.int(g_SepTransCount) > 0 {
        let head = c.int(g_SepTransHead);
        let e = entry(head);
        if c.u8(e + transfer::STATE) == 0 {
            c.set_u8(e + transfer::STATE, 1);
            let data = c.word(e + transfer::DATA);
            let size = c.int(e + transfer::SIZE);
            if c.u8(e + transfer::WAVE) == 0 {
                call::<()>(c, F_SndSepTransSepOnly, &[data.into(), size.into()]);
            } else {
                call::<()>(c, F_SndStandbyBattleWave, &[data.into(), size.into()]);
            }
        } else if call::<i32>(c, F_SndSyncWaveTrans, &[0i32.into()]) == 0 {
            if (c.word(e + transfer::FLAGS) & 0xff_00ff) == 0x1_0001 {
                c.set_u8(e + transfer::STATE, 2);
                call::<()>(c, F_SndStandbySepWave, &[]);
            } else {
                let count = c.int(g_SepTransCount).wrapping_sub(1);
                c.set_int(g_SepTransCount, count);
                let owner = c.u8(e + transfer::OWNER);
                if owner != 0xff {
                    let chr = call::<u32>(c, F_MsGetChr, &[owner.into()]);
                    let n = c.u8(chr + btl_chr::PENDING_SOUND_TRANSFERS).wrapping_sub(1);
                    c.set_u8(chr + btl_chr::PENDING_SOUND_TRANSFERS, n);
                    if n == 0 {
                        c.set_u8(chr + btl_chr::SOUND_READY, 1);
                    }
                } else {
                    let n = c.u8(btl + game_state::PENDING_COMMON_SOUND_TRANSFERS).wrapping_sub(1);
                    c.set_u8(btl + game_state::PENDING_COMMON_SOUND_TRANSFERS, n);
                    if n == 0 {
                        c.set_u8(btl + game_state::COMMON_SOUND_READY, 1);
                        call::<()>(c, F_MsBtlReadSceneFree, &[]);
                    }
                }
                c.set_int(g_SepTransHead, head.wrapping_add(1) % 16);
            }
        }
        return -1;
    }
    0
}

pub fn ms_regist_se_data(c: &mut Ctx, chr: u32, data: u32) -> i32 {
    if data == 0 {
        return -1;
    }
    // Both tables start with a count. All offsets are relative to data.
    let count = c.int(data);
    for i in 0..count {
        let mut off = c.word(data.wrapping_add((i as u32).wrapping_add(1).wrapping_mul(4)));
        if off == 0 {
            continue;
        }
        let sub = data.wrapping_add(off);
        let mut first: i32 = 0;
        let mut found: i32 = 0;
        let sub_cnt = c.int(sub);
        let mut j: i32 = 0;
        while j < sub_cnt {
            off = c.word(sub.wrapping_add((j as u32).wrapping_add(1).wrapping_mul(4)));
            if off != 0 {
                let p = data.wrapping_add(off);
                if first == 0 {
                    first = off as i32;
                }
                found += 1;
                if i == 0 {
                    if chr != 0 {
                        if j < 0x20 {
                            let id = call::<i32>(c, F_SndGetSepNumber, &[p.into()]);
                            c.set_int(chr + btl_chr::SEP_IDS + (j as u32) * 4, id);
                        }
                    } else if j < 0x80 {
                        let id = call::<i32>(c, F_SndGetSepNumber, &[p.into()]);
                        c.set_int(btl + game_state::COMMON_SEP_IDS + (j as u32) * 4, id);
                    }
                }
            }
            j += 1;
        }
        if found != 0 {
            off = c.word(sub.wrapping_add((j as u32).wrapping_add(1).wrapping_mul(4)));
            let size = off.wrapping_sub(first as u32) as i32;
            let start = data.wrapping_add(first as u32);
            if chr != 0 {
                let n = c.u8(chr + btl_chr::SOUND_TRANSFER_COUNT).wrapping_add(1);
                c.set_u8(chr + btl_chr::SOUND_TRANSFER_COUNT, n);
                let p = c.u8(chr + btl_chr::PENDING_SOUND_TRANSFERS).wrapping_add(1);
                c.set_u8(chr + btl_chr::PENDING_SOUND_TRANSFERS, p);
                let owner = c.u8(chr + btl_chr::ID) as i32;
                ms_sep_trans_regist(c, owner, start, size, i);
            } else {
                let p = c.u8(btl + game_state::PENDING_COMMON_SOUND_TRANSFERS).wrapping_add(1);
                c.set_u8(btl + game_state::PENDING_COMMON_SOUND_TRANSFERS, p);
                ms_sep_trans_regist(c, 0xff, start, size, i);
            }
        }
    }
    0
}

pub fn ms_sep_battle_clear(c: &mut Ctx) {
    for i in 0..128u32 {
        let h = c.int(btl + game_state::COMMON_SEP_IDS + i * 4);
        if h != 0 {
            call::<()>(c, F_SndSepClear, &[h.into()]);
            c.set_int(btl + game_state::COMMON_SEP_IDS + i * 4, 0);
        }
    }
    c.set_u8(btl + game_state::COMMON_SOUND_READY, 0);
}

pub fn ms_sep_chr_clear(c: &mut Ctx, chr: u32, clr: i32) {
    if clr != 0 {
        let me = c.u8(chr + btl_chr::ID) as i32;
        for i in 0..32u32 {
            let h = c.int(chr + btl_chr::SEP_IDS + i * 4);
            if h == 0 {
                continue;
            }
            // Sound still used by another character is kept: only this character forgets it.
            let mut found = false;
            for j in 0..31i32 {
                if j == me {
                    continue;
                }
                let d = call::<u32>(c, F_MsGetChr, &[j.into()]);
                for k in 0..32u32 {
                    if h == c.int(d + btl_chr::SEP_IDS + k * 4) {
                        found = true;
                        break;
                    }
                }
                if found {
                    break;
                }
            }
            if found {
                c.set_int(chr + btl_chr::SEP_IDS + i * 4, 0);
            }
        }
    }
    for i in 0..32u32 {
        let h = c.int(chr + btl_chr::SEP_IDS + i * 4);
        if h != 0 {
            call::<()>(c, F_SndSepClear, &[h.into()]);
            c.set_int(chr + btl_chr::SEP_IDS + i * 4, 0);
        }
    }
    c.set_u8(chr + btl_chr::SOUND_READY, 0);
}

pub fn ms_sep_clear_all(c: &mut Ctx) {
    ms_sep_battle_clear(c);
    for i in 0..31i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_sep_chr_clear(c, chr, 0);
    }
}

pub fn ms_sep_clear_players(c: &mut Ctx) {
    ms_sep_battle_clear(c);
    for i in 0..18i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_sep_chr_clear(c, chr, 0);
    }
}

pub fn ms_sound_stream_play(c: &mut Ctx, a: i32, b: i32) -> i32 {
    if call::<i32>(c, F_SndIsReadShoutVoiceStatus, &[]) != 0 {
        return -1;
    }
    if (a as u32) < 8 && (b as u32) < 8 {
        let v = c.u8(g_BtlShoutStreams + (a as u32) * 8 + b as u32);
        if v != 0xff {
            call::<()>(c, F_SndStartShoutStream, &[(v as i32).into(), 0x3f_i32.into(), 0x7f_i32.into()]);
            return 0;
        }
    } else {
        if a >= 0 {
            return -1;
        }
        call::<()>(c, F_SndStartShoutStream, &[b.into(), 0x3f_i32.into(), 0x7f_i32.into()]);
    }
    0
}

pub fn ms_set_voice(c: &mut Ctx, id: i32, a: i32, b: i32, caller: u32, same_actor: u32) -> i32 {
    let mut k2: i32 = 0x4d;
    let mut r = 0;
    if call::<i32>(c, F_MsGetRamChrMonster, &[id.into()]) != 0 {
        k2 = 0x4e;
    }
    call::<u32>(c, F_MsGetChr, &[id.into()]);
    if a >= 0 {
        call::<()>(c, F_MsAtelRequestInit, &[]);
        let id = id.wrapping_add(0x4f);
        call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), id.into(), a.into()]);
        call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), k2.into(), a.into()]);
        call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), id.into(), a.into()]);
        call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), k2.into(), a.into()]);
        if call::<i32>(
            c,
            F_MsAtelRequestExe,
            &[2i32.into(), 0i32.into(), id.into(), b.into(), caller.into(), same_actor.into()],
        ) >= 0
        {
            r = 1;
        }
    }
    r
}

pub fn ms_set_voice_check(c: &mut Ctx, id: i32, n: i32, a: i32, b: u32, cc: u32) -> i32 {
    let mut r = 0;
    call::<u32>(c, F_MsGetChr, &[id.into()]);
    if n >= 0 {
        call::<()>(c, F_MsAtelRequestInit, &[]);
        let id = id.wrapping_add(0x6d);
        call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), id.into(), n.into()]);
        if call::<i32>(c, F_MsGetVoiceEventFlag, &[]) != 0 {
            call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), id.into(), n.into()]);
        }
        if call::<i32>(
            c,
            F_MsAtelRequestExe,
            &[2i32.into(), 0i32.into(), id.into(), a.into(), b.into(), cc.into()],
        ) >= 0
        {
            r = 1;
        }
    }
    r
}

pub fn ms_sep_trans_amount(c: &mut Ctx) -> i32 {
    c.int(g_SepTransCount)
}

pub fn ms_music_read_start(c: &mut Ctx, a: i32) {
    ms_sep_battle_clear(c);
    call::<()>(c, F_MsEffectSepClearAll, &[]);
    let h = call::<i32>(c, F_SndGetNowPlayMusic, &[]);
    call::<()>(c, F_SndMusicStop, &[h.into()]);
    call::<()>(c, F_SndMusicClear, &[h.into()]);
    call::<()>(c, F_SndMusicRead, &[a.into()]);
}

game! {
    F_MsSEPtransInit => ms_sep_trans_init();
    F_MsSEPtransCheck => ms_sep_trans_check() -> i32;
    F_MsSEPtransCheckWave => ms_sep_trans_check_wave() -> i32;
    F_MsSEPtransRegist => ms_sep_trans_regist(i32, u32, i32, i32);
    F_MsSEPtransProcess => ms_sep_trans_process() -> i32;
    F_MsRegistSEdata => ms_regist_se_data(u32, u32) -> i32;
    F_MsSEPbattleClear => ms_sep_battle_clear();
    F_MsSEPchrClear => ms_sep_chr_clear(u32, i32);
    F_MsSEPclearAll => ms_sep_clear_all();
    F_MsSEPclearPlayers => ms_sep_clear_players();
    F_MsSoundStreamPlay => ms_sound_stream_play(i32, i32) -> i32;
    F_MsSetVoice => ms_set_voice(i32, i32, i32, u32, u32) -> i32;
    F_MsSetVoiceCheck => ms_set_voice_check(i32, i32, i32, u32, u32) -> i32;
    F_MsSEPtransAmount => ms_sep_trans_amount() -> i32;
    F_MsMusicReadStart => ms_music_read_start(i32);
}
