//! Kernel save command wrappers: each forwards `chr` with a fixed command id to `MsGetSaveCommand`.
use crate::prelude::*;

pub fn kernel_save_command_30ff(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x30FFi32.into()])
}

pub fn kernel_save_command_3100(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3100i32.into()])
}

pub fn kernel_save_command_3101(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3101i32.into()])
}

pub fn kernel_save_command_3102(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3102i32.into()])
}

pub fn kernel_save_command_3103(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3103i32.into()])
}

pub fn kernel_save_command_3104(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3104i32.into()])
}

pub fn kernel_save_command_3105(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3105i32.into()])
}

pub fn kernel_save_command_3106(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3106i32.into()])
}

pub fn kernel_save_command_3107(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3107i32.into()])
}

pub fn kernel_save_command_3108(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3108i32.into()])
}

pub fn kernel_save_command_3109(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3109i32.into()])
}

pub fn kernel_save_command_311f(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x311Fi32.into()])
}

pub fn kernel_save_command_3120(c: &mut Ctx, chr: i32) -> i32 {
    call(c, F_MsGetSaveCommand, &[chr.into(), 0x3120i32.into()])
}

game! {
    F_KernelSaveCommand_30ff => kernel_save_command_30ff(i32) -> i32;
    F_KernelSaveCommand_3100 => kernel_save_command_3100(i32) -> i32;
    F_KernelSaveCommand_3101 => kernel_save_command_3101(i32) -> i32;
    F_KernelSaveCommand_3102 => kernel_save_command_3102(i32) -> i32;
    F_KernelSaveCommand_3103 => kernel_save_command_3103(i32) -> i32;
    F_KernelSaveCommand_3104 => kernel_save_command_3104(i32) -> i32;
    F_KernelSaveCommand_3105 => kernel_save_command_3105(i32) -> i32;
    F_KernelSaveCommand_3106 => kernel_save_command_3106(i32) -> i32;
    F_KernelSaveCommand_3107 => kernel_save_command_3107(i32) -> i32;
    F_KernelSaveCommand_3108 => kernel_save_command_3108(i32) -> i32;
    F_KernelSaveCommand_3109 => kernel_save_command_3109(i32) -> i32;
    F_KernelSaveCommand_311f => kernel_save_command_311f(i32) -> i32;
    F_KernelSaveCommand_3120 => kernel_save_command_3120(i32) -> i32;
}
