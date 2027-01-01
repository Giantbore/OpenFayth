//! Tests without the game's data (the comparison with the emulation is in ../ref-emu).

use crate::driver::{DiscValue, Driver};
use crate::spu::Spu;
use crate::heap::Heap;
use crate::Tables;

struct EmptyValue;
impl DiscValue for EmptyValue {
    fn read_value(&mut self, _: u32, d: &mut [u8]) -> bool {
        d.fill(0);
        true
    }
}

fn driver_value() -> Driver {
    let mut p = Driver::with_tables(Tables::synthetic(), Box::new(EmptyValue));
    let mut sending = [0u8; 32];
    sending[4..8].copy_from_slice(&0x30_0000u32.to_le_bytes());
    p.rpc(0x1000, 1, &sending, 32);
    p
}

fn words_value(d: &[u8]) -> Vec<u32> {
    d.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}

#[test]
fn addresses_rendered_a_initialisation() {
    let mut p = Driver::with_tables(Tables::synthetic(), Box::new(EmptyValue));
    let r = p.rpc(0x1000, 1, &[0; 32], 32).unwrap();
    // same values as the original driver (comparison in ref-emu)
    assert_eq!(words_value(&r)[..5], [0x6CB70, 0x296D8, 0x2E6D8, 0x7D3F0, 0xAE3F0]);
}

#[test]
fn server_1001_wait_counter() {
    let mut p = driver_value();
    let request_value: Vec<u8> = [1u32, 1].iter().flat_map(|x| x.to_le_bytes()).collect();
    assert!(p.rpc(0x1001, 0, &request_value, 4).is_none());
    // command 57: only advances the counter, on the next tick
    let mut batch_value = [0u8; 32];
    batch_value[0] = 57;
    assert_eq!(words_value(&p.rpc(0x1000, 0, &batch_value, 64).unwrap())[0], 0);
    assert!(p.rpc(0x1001, 0, &request_value, 4).is_none());
    p.render(&mut [0; 1920], &mut Vec::new());
    assert_eq!(words_value(&p.rpc(0x1001, 0, &request_value, 4).unwrap()), [1]);
}

#[test]
fn rendering_slicing_independent() {
    let sound = |step: usize| {
        let mut p = driver_value();
        // one voice: a block looping on itself
        let mut block_value = [0x5Au8; 16];
        (block_value[0], block_value[1]) = (0x20, 0x07);
        p.spu.write_value(0x6000, &block_value);
        let v = p.spu.voice_mut(0);
        (v.vol, v.height_value, v.adsr1, v.adsr2, v.ssa) = ([0x2000; 2], 0x0800, 0x00FF, 0x5FC0, 0x6000);
        p.spu.cores[0].vmixl = 1;
        p.spu.cores[0].vmixr = 1;
        p.spu.cores[1].mmix = 0x0FCC;
        p.spu.key_on(0, 1);
        let mut s = vec![0i16; 9600];
        s.chunks_mut(step).for_each(|c| p.render(c, &mut Vec::new()));
        s
    };
    let a = sound(1920);
    assert!(a.iter().any(|&x| x != 0), "silence");
    assert_eq!(a, sound(2));
    assert_eq!(a, sound(734));
}

#[test]
fn adpcm_without_filter() {
    let mut block_value = [0u8; 16];
    block_value[2] = 0x71;
    let (mut hist, mut s) = ([0; 2], [0i16; 28]);
    crate::spu::adpcm::decode(&block_value, &mut hist, &mut s);
    assert_eq!(s[..3], [0x1000, 0x7000, 0]);
}

#[test]
fn heap_first_hole() {
    let mut t = Heap::new(100, 100);
    assert_eq!((t.allocate(40), t.allocate(40), t.allocate(40)), (100, 140, 0));
    assert_eq!(t.free_value(100), 40);
    assert_eq!((t.allocate(30), t.allocate(30)), (100, 0));
}

#[test]
fn state_damaged_refuse() {
    let mut p = driver_value();
    let e = p.save();
    assert!(p.restore(&e));
    assert!(!p.restore(&e[..100]));
    assert!(!p.restore(b"something else"));
    let _ = Spu::default();
}

#[test]
fn sound_effects_packet_received() {
    let mut p = driver_value();
    let buffer_value = p.work_buffer;
    let mut d = vec![0u8; 64];
    d[..16].copy_from_slice(b"SeSep   \x35\x23\0\0\x40\0\0\0");
    p.transfer(buffer_value, &d);
    p.packets_received(64);
    assert!(p.packets.iter().any(|q| q.ident == 0x2335 | i32::MIN && q.size_value == 64));
    assert_eq!(p.word_errors & 7 << 16, 0);
}

/// Chip volumes: 15 signed bits. A slightly negative volume is almost mute, never full.
#[test]
fn volume_negative_weak() {
    let pic = |vol: u16| {
        let mut p = driver_value();
        p.spu.volumes = crate::spu::Volumes::Hardware;
        let mut block_value = [0x5Au8; 16];
        (block_value[0], block_value[1]) = (0x20, 0x07);
        p.spu.write_value(0x6000, &block_value);
        let v = p.spu.voice_mut(0);
        (v.vol, v.height_value, v.adsr1, v.adsr2, v.ssa) = ([vol; 2], 0x0800, 0x00FF, 0x5FC0, 0x6000);
        (p.spu.cores[0].vmixl, p.spu.cores[0].vmixr, p.spu.cores[1].mmix) = (1, 1, 0x0FCC);
        p.spu.key_on(0, 1);
        let mut s = vec![0i16; 9600];
        p.render(&mut s, &mut Vec::new());
        s.iter().map(|x| i32::from(*x).abs()).max().unwrap()
    };
    let (full_value, half) = (pic(0x3FFF), pic(0x2000));
    assert!(full_value > 1000 && (full_value / 2 - half).abs() < 20, "{full_value} {half}");
    assert!(pic(0x7FF8) <= 20, "{}", pic(0x7FF8));
    assert!((pic(0x6000) - half).abs() < 20);
}

/// Music apart: at a third of the ticks, a third of the same sound, and nothing of it left in the rest.
#[test]
fn music_apart_keeps_its_speed() {
    let play = |apart: Option<u32>, blocks: usize| {
        let mut p = driver_value();
        let mut block_value = [0x5Au8; 16];
        (block_value[0], block_value[1]) = (0x20, 0x07);
        p.spu.write_value(0x6000, &block_value);
        let v = p.spu.voice_mut(0);
        (v.vol, v.height_value, v.adsr1, v.adsr2, v.ssa) = ([0x2000; 2], 0x0800, 0x00FF, 0x5FC0, 0x6000);
        (p.spu.cores[0].vmixl, p.spu.cores[0].vmixr, p.spu.cores[1].mmix, p.spu.music) = (1, 1, 0x0FCC, 1);
        p.spu.key_on(0, 1);
        p.music_apart(apart);
        let (mut rest, mut music) = (vec![0i16; 2 * crate::spu::BLOCK * blocks], Vec::new());
        p.render(&mut rest, &mut music);
        (rest, music)
    };
    let (whole, none) = play(None, 10);
    let (rest, music) = play(Some(Driver::SHARE / 3), 30);
    assert!(none.is_empty() && whole.iter().any(|v| *v != 0));
    assert!(rest.iter().all(|v| *v == 0));
    assert_eq!(music, whole);
}

/// `SON_IRX` = IOPSOUND.IRX, `SON_PCSX2` = file prefixes `.iop` / `.spu`: the sound of a PCSX2 state carries on.
#[test]
#[ignore]
fn states_pcsx2() {
    struct NothingValue;
    impl crate::DiscValue for NothingValue {
        fn read_value(&mut self, _: u32, _: &mut [u8]) -> bool {
            false
        }
    }
    let irx = std::fs::read(std::env::var("SON_IRX").unwrap()).unwrap();
    for n in std::env::var("SON_PCSX2").unwrap().split(',') {
        let read_data = |e: &str| std::fs::read(format!("{n}.{e}")).unwrap();
        let mut p = Driver::new(&irx, Box::new(NothingValue)).unwrap();
        assert!(p.import_pcsx2(&read_data("iop"), &read_data("spu")), "{n}");
        let actives = (0..48).filter(|&i| p.spu.voice_mut(i).active).count();
        p.spu.volumes = crate::spu::Volumes::Hardware;
        let mut pcm = vec![0i16; 2 * 960 * 250];
        for b in pcm.chunks_mut(1920) {
            p.render(b, &mut Vec::new());
        }
        let mut jump_value = 0;
        for k in 2..pcm.len() {
            jump_value = jump_value.max((i32::from(pcm[k]) - i32::from(pcm[k - 2])).abs());
        }
        let eff: Vec<u32> = pcm.chunks(96_000).map(|c| (c.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / c.len() as f64).sqrt() as u32).collect();
        println!("{n}: base {:x}, {actives} voices, musics {}, levels/s {eff:?}, biggest jump {jump_value}", p.base(), p.musics_actives());
        let mut q = Driver::new(&irx, Box::new(NothingValue)).unwrap();
        assert!(q.restore(&p.save()) && q.base() == p.base());
    }
}

#[test]
fn stopped_jump_gives_everything_back() {
    // A music asked for at a given measure, then stopped within the same tick.
    let mut p = driver_value();
    let free = p.heap_value.plus_grand_hole();
    let a = p.heap_allocate(12 * 0x13C);
    (p.seq[3].ident, p.seq[3].base, p.seq[3].heap_value, p.seq[3].count_value, p.seq[3].actives) = (39, 154, a, 12, 12);
    p.tracks[154].pos = 1;
    p.seq[0].ident = -1;
    p.jump_request = true;
    p.finish_jump();
    assert!(!p.jump_request && p.seq[3].heap_value == 0 && p.seq[3].actives == 0 && p.tracks[154].pos == 0);
    assert_eq!(p.heap_value.plus_grand_hole(), free);
}
