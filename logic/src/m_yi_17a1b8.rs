//! Debug helpers and string utilities: highest set bit, capture thumbnail packet, path splitting, case conversion.
use crate::prelude::*;

pub fn yi_highest_bit(_c: &mut Ctx, a: i32) -> i32 {
    let mut r: i32 = -1;
    for i in 0..16 {
        if ((a >> i) & 1) != 0 {
            r = i;
        }
    }
    r
}

pub fn yi_draw_capture_thumbnail(c: &mut Ctx) {
    with_stack(c, 0x100, |c, pkt| {
        c.set_word(pkt, 0x800A);
        c.set_word(pkt + 4, 0x10000000);
        c.set_word(pkt + 8, 0xE);
        c.set_word(pkt + 12, 0);

        let p1 = pkt + 16;
        c.set_word(p1, 0x20000);
        c.set_word(p1 + 4, 0);
        c.set_word(p1 + 8, 0x47);
        c.set_word(p1 + 12, 0);

        let p2 = pkt + 32;
        c.set_word(p2, 0x64221A00);
        c.set_word(p2 + 12, 0);
        c.set_word(p2 + 8, 6);
        c.set_word(p2 + 4, 0x60100006);

        let p3 = pkt + 48;
        c.set_word(p3, 0x80000A);
        c.set_word(p3 + 12, 0);
        c.set_word(p3 + 8, 8);
        c.set_word(p3 + 4, 0x800);

        let p4 = pkt + 64;
        c.set_word(p4, 0x80);
        c.set_word(p4 + 12, 0);
        c.set_word(p4 + 8, 0x3B);
        c.set_word(p4 + 4, 0x80);

        let p5 = pkt + 80;
        c.set_word(p5, 0x116);
        c.set_word(p5 + 4, 0);
        c.set_word(p5 + 8, 0);
        c.set_word(p5 + 12, 0);

        let p6 = pkt + 96;
        c.set_word(p6, 0x80808080);
        c.set_word(p6 + 4, 1);
        c.set_word(p6 + 8, 1);
        c.set_word(p6 + 12, 0);

        let p7 = pkt + 112;
        c.set_word(p7, 0);
        c.set_word(p7 + 4, 0);
        c.set_word(p7 + 8, 3);
        c.set_word(p7 + 12, 0);

        let p8 = pkt + 128;
        c.set_word(p8, 0x73007000);
        c.set_word(p8 + 4, 0);
        c.set_word(p8 + 8, 0xD);
        c.set_word(p8 + 12, 0);

        let p9 = pkt + 144;
        c.set_word(p9, 0x1A002000);
        c.set_word(p9 + 4, 0);
        c.set_word(p9 + 8, 3);
        c.set_word(p9 + 12, 0);

        let p10 = pkt + 160;
        c.set_word(p10, 0x79807800);
        c.set_word(p10 + 4, 0);
        c.set_word(p10 + 8, 5);
        c.set_word(p10 + 12, 0);

        call::<()>(c, F_yiDrawAcc_SendPacket, &[pkt.into(), 11i32.into()]);
    });
}

pub fn yi_split_path(c: &mut Ctx, path: u32, dir: u32, base: u32, ext: u32) {
    let mut sep = call::<u32>(c, F_strrchr, &[path.into(), (b'/' as i32).into()]);
    if sep == 0 {
        sep = call::<u32>(c, F_strchr, &[path.into(), (b':' as i32).into()]);
    }
    if sep == 0 {
        sep = path;
        if dir != 0 {
            c.set_u8(dir, 0);
        }
    } else {
        sep = sep.wrapping_add(1);
        if dir != 0 {
            let saved = c.u8(sep);
            c.set_u8(sep, 0);
            call::<u32>(c, F_strcpy, &[dir.into(), path.into()]);
            c.set_u8(sep, saved);
        }
    }
    let dot = call::<u32>(c, F_strrchr, &[sep.into(), (b'.' as i32).into()]);
    if dot == 0 {
        if base != 0 {
            call::<u32>(c, F_strcpy, &[base.into(), sep.into()]);
        }
        if ext != 0 {
            c.set_u8(ext, 0);
        }
    } else {
        c.set_u8(dot, 0);
        if base != 0 {
            call::<u32>(c, F_strcpy, &[base.into(), sep.into()]);
        }
        c.set_u8(dot, b'.');
        if ext != 0 {
            call::<u32>(c, F_strcpy, &[ext.into(), dot.into()]);
        }
    }
}

pub fn yi_str_to_lower(c: &mut Ctx, s: u32) {
    let mut s = s;
    while c.u8(s) != 0 {
        let ch = c.i8(s) as i32;
        let v = call::<i32>(c, F_tolower, &[ch.into()]);
        c.set_u8(s, v as u8);
        s = s.wrapping_add(1);
    }
}

pub fn yi_str_to_upper(c: &mut Ctx, s: u32) {
    let mut s = s;
    while c.u8(s) != 0 {
        let ch = c.i8(s) as i32;
        let v = call::<i32>(c, F_toupper, &[ch.into()]);
        c.set_u8(s, v as u8);
        s = s.wrapping_add(1);
    }
}

game! {
    F_yiHighestBit => yi_highest_bit(i32) -> i32;
    F_yiDrawCaptureThumbnail => yi_draw_capture_thumbnail();
    F_yiSplitPath => yi_split_path(u32, u32, u32, u32);
    F_yiStrToLower => yi_str_to_lower(u32);
    F_yiStrToUpper => yi_str_to_upper(u32);
}
