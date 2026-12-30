//! Menu kernel requests (save menu, sound effects) and HDD menu sprites, mode switch.
use crate::prelude::*;

pub fn kernel_post_request1(c: &mut Ctx, a: i32) {
    if c.i8(g_SaMenuRequest) == 0 {
        c.set_int(g_KernelPostRequestKind, 1);
        c.set_u8(g_SaMenuRequest, 1);
        c.set_int(g_KernelPostRequestArg, a);
    }
}

pub fn kernel_post_request0(c: &mut Ctx, a: i32) {
    if c.i8(g_SaMenuRequest) == 0 {
        c.set_int(g_KernelPostRequestKind, 0);
        c.set_int(g_KernelPostRequestArg, a);
        c.set_u8(g_SaMenuRequest, 1);
    }
}

pub fn kernel_post_request3(c: &mut Ctx, a: i32) {
    if c.i8(g_SaMenuRequest) == 0 {
        c.set_int(g_KernelPostRequestKind, 3);
        c.set_int(g_KernelPostRequestArg, a);
        c.set_u8(g_SaMenuRequest, 1);
    }
}

pub fn kernel_play_sfx(c: &mut Ctx, h: i32) {
    let handle = (h as u32 | 0x8000_0000) as i32;
    call::<()>(c, F_SndSepPlaySimple, &[handle.into()]);
}

pub fn sa_menu_set_func_nop(_c: &mut Ctx) {}

pub fn hdd_draw_bar_sprite(c: &mut Ctx) {
    let packet: u32 = call(c, F_Sg_PacketGetPtr, &[]);
    let channel: u32 = call(c, F_sceDmaGetChan, &[2i32.into()]);
    let base = c.int(g_HddMenuTexVramBase);
    call::<()>(
        c,
        F_GsPkt_TexturedSprite,
        &[
            packet.into(),
            base.wrapping_add(4).into(),
            base.into(),
            0x170i32.into(),
            0xF6i32.into(),
            0x80i32.into(),
            0x80i32.into(),
        ],
    );
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<()>(c, F_sceDmaSend, &[channel.into(), packet.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
}

pub fn hdd_draw_wall_sprite(c: &mut Ctx) {
    let packet: u32 = call(c, F_Sg_PacketGetPtr, &[]);
    let channel: u32 = call(c, F_sceDmaGetChan, &[2i32.into()]);
    let base = c.int(g_HddMenuTexVramBase);
    call::<()>(
        c,
        F_GsPkt_TexturedSprite,
        &[
            packet.into(),
            base.wrapping_add(0x48).into(),
            base.wrapping_add(0x44).into(),
            0i32.into(),
            0i32.into(),
            0x200i32.into(),
            0x200i32.into(),
        ],
    );
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<()>(c, F_sceDmaSend, &[channel.into(), packet.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
}

pub fn hdd_set_mode(c: &mut Ctx, a: i32) {
    if a == 0 {
        c.set_u8(g_HddMode, 0);
    } else {
        c.set_u8(g_HddMode, 1);
        call::<i32>(c, F_hdd_mount_dev, &[]);
    }
    call::<()>(c, F_TkRefreshHDDMode, &[]);
}

game! {
    F_KernelPostRequest1 => kernel_post_request1(i32);
    F_KernelPostRequest0 => kernel_post_request0(i32);
    F_KernelPostRequest3 => kernel_post_request3(i32);
    F_KernelPlaySfx => kernel_play_sfx(i32);
    F_SaMenuSetFuncNop => sa_menu_set_func_nop();
    F_hdd_DrawBarSprite => hdd_draw_bar_sprite();
    F_hdd_DrawWallSprite => hdd_draw_wall_sprite();
    F_hdd_SetMode => hdd_set_mode(i32);
}
