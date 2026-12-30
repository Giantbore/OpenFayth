//! Kernel save command ids: each KernelSaveCommand_XXXX asks MsGetSaveCommand for its own id (0x3000-0x3077).
use crate::prelude::*;

pub fn kernel_save_command_3000(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3000i32.into()]) }
pub fn kernel_save_command_3001(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3001i32.into()]) }
pub fn kernel_save_command_3002(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3002i32.into()]) }
pub fn kernel_save_command_3003(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3003i32.into()]) }
pub fn kernel_save_command_3004(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3004i32.into()]) }
pub fn kernel_save_command_3005(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3005i32.into()]) }
pub fn kernel_save_command_3006(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3006i32.into()]) }
pub fn kernel_save_command_3007(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3007i32.into()]) }
pub fn kernel_save_command_3008(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3008i32.into()]) }
pub fn kernel_save_command_3009(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3009i32.into()]) }
pub fn kernel_save_command_300a(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x300Ai32.into()]) }
pub fn kernel_save_command_300b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x300Bi32.into()]) }
pub fn kernel_save_command_300c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x300Ci32.into()]) }
pub fn kernel_save_command_300d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x300Di32.into()]) }
pub fn kernel_save_command_300e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x300Ei32.into()]) }
pub fn kernel_save_command_300f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x300Fi32.into()]) }
pub fn kernel_save_command_3010(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3010i32.into()]) }
pub fn kernel_save_command_3011(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3011i32.into()]) }
pub fn kernel_save_command_3012(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3012i32.into()]) }
pub fn kernel_save_command_3013(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3013i32.into()]) }
pub fn kernel_save_command_3014(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3014i32.into()]) }
pub fn kernel_save_command_3015(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3015i32.into()]) }
pub fn kernel_save_command_3016(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3016i32.into()]) }
pub fn kernel_save_command_3017(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3017i32.into()]) }
pub fn kernel_save_command_3018(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3018i32.into()]) }
pub fn kernel_save_command_3019(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3019i32.into()]) }
pub fn kernel_save_command_301a(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x301Ai32.into()]) }
pub fn kernel_save_command_301b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x301Bi32.into()]) }
pub fn kernel_save_command_301c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x301Ci32.into()]) }
pub fn kernel_save_command_301d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x301Di32.into()]) }
pub fn kernel_save_command_301e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x301Ei32.into()]) }
pub fn kernel_save_command_301f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x301Fi32.into()]) }
pub fn kernel_save_command_3020(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3020i32.into()]) }
pub fn kernel_save_command_3021(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3021i32.into()]) }
pub fn kernel_save_command_3022(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3022i32.into()]) }
pub fn kernel_save_command_3023(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3023i32.into()]) }
pub fn kernel_save_command_3024(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3024i32.into()]) }
pub fn kernel_save_command_3025(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3025i32.into()]) }
pub fn kernel_save_command_3026(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3026i32.into()]) }
pub fn kernel_save_command_3027(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3027i32.into()]) }
pub fn kernel_save_command_3028(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3028i32.into()]) }
pub fn kernel_save_command_3029(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3029i32.into()]) }
pub fn kernel_save_command_302b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x302Bi32.into()]) }
pub fn kernel_save_command_302c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x302Ci32.into()]) }
pub fn kernel_save_command_302d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x302Di32.into()]) }
pub fn kernel_save_command_302e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x302Ei32.into()]) }
pub fn kernel_save_command_302f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x302Fi32.into()]) }
pub fn kernel_save_command_3030(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3030i32.into()]) }
pub fn kernel_save_command_3031(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3031i32.into()]) }
pub fn kernel_save_command_3032(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3032i32.into()]) }
pub fn kernel_save_command_3033(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3033i32.into()]) }
pub fn kernel_save_command_3034(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3034i32.into()]) }
pub fn kernel_save_command_3035(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3035i32.into()]) }
pub fn kernel_save_command_3036(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3036i32.into()]) }
pub fn kernel_save_command_3037(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3037i32.into()]) }
pub fn kernel_save_command_3038(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3038i32.into()]) }
pub fn kernel_save_command_3039(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3039i32.into()]) }
pub fn kernel_save_command_303a(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x303Ai32.into()]) }
pub fn kernel_save_command_303b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x303Bi32.into()]) }
pub fn kernel_save_command_303c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x303Ci32.into()]) }
pub fn kernel_save_command_303d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x303Di32.into()]) }
pub fn kernel_save_command_303e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x303Ei32.into()]) }
pub fn kernel_save_command_303f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x303Fi32.into()]) }
pub fn kernel_save_command_3040(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3040i32.into()]) }
pub fn kernel_save_command_3041(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3041i32.into()]) }
pub fn kernel_save_command_3042(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3042i32.into()]) }
pub fn kernel_save_command_3043(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3043i32.into()]) }
pub fn kernel_save_command_3044(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3044i32.into()]) }
pub fn kernel_save_command_3045(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3045i32.into()]) }
pub fn kernel_save_command_3046(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3046i32.into()]) }
pub fn kernel_save_command_3047(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3047i32.into()]) }
pub fn kernel_save_command_3048(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3048i32.into()]) }
pub fn kernel_save_command_3049(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3049i32.into()]) }
pub fn kernel_save_command_304a(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x304Ai32.into()]) }
pub fn kernel_save_command_304b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x304Bi32.into()]) }
pub fn kernel_save_command_304c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x304Ci32.into()]) }
pub fn kernel_save_command_304d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x304Di32.into()]) }
pub fn kernel_save_command_304e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x304Ei32.into()]) }
pub fn kernel_save_command_304f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x304Fi32.into()]) }
pub fn kernel_save_command_3050(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3050i32.into()]) }
pub fn kernel_save_command_3051(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3051i32.into()]) }
pub fn kernel_save_command_3052(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3052i32.into()]) }
pub fn kernel_save_command_3053(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3053i32.into()]) }
pub fn kernel_save_command_3054(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3054i32.into()]) }
pub fn kernel_save_command_3055(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3055i32.into()]) }
pub fn kernel_save_command_3056(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3056i32.into()]) }
pub fn kernel_save_command_3058(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3058i32.into()]) }
pub fn kernel_save_command_3059(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3059i32.into()]) }
pub fn kernel_save_command_305a(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x305Ai32.into()]) }
pub fn kernel_save_command_305b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x305Bi32.into()]) }
pub fn kernel_save_command_305c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x305Ci32.into()]) }
pub fn kernel_save_command_305d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x305Di32.into()]) }
pub fn kernel_save_command_305e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x305Ei32.into()]) }
pub fn kernel_save_command_305f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x305Fi32.into()]) }
pub fn kernel_save_command_3060(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3060i32.into()]) }
pub fn kernel_save_command_3061(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3061i32.into()]) }
pub fn kernel_save_command_3062(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3062i32.into()]) }
pub fn kernel_save_command_3063(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3063i32.into()]) }
pub fn kernel_save_command_3064(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3064i32.into()]) }
pub fn kernel_save_command_3065(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3065i32.into()]) }
pub fn kernel_save_command_3066(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3066i32.into()]) }
pub fn kernel_save_command_3067(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3067i32.into()]) }
pub fn kernel_save_command_3068(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3068i32.into()]) }
pub fn kernel_save_command_3069(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3069i32.into()]) }
pub fn kernel_save_command_306a(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x306Ai32.into()]) }
pub fn kernel_save_command_306b(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x306Bi32.into()]) }
pub fn kernel_save_command_306c(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x306Ci32.into()]) }
pub fn kernel_save_command_306d(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x306Di32.into()]) }
pub fn kernel_save_command_306e(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x306Ei32.into()]) }
pub fn kernel_save_command_306f(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x306Fi32.into()]) }
pub fn kernel_save_command_3070(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3070i32.into()]) }
pub fn kernel_save_command_3071(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3071i32.into()]) }
pub fn kernel_save_command_3072(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3072i32.into()]) }
pub fn kernel_save_command_3073(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3073i32.into()]) }
pub fn kernel_save_command_3074(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3074i32.into()]) }
pub fn kernel_save_command_3075(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3075i32.into()]) }
pub fn kernel_save_command_3076(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3076i32.into()]) }
pub fn kernel_save_command_3077(c: &mut Ctx, chr: i32) -> i32 { call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), 0x3077i32.into()]) }

game! {
    F_KernelSaveCommand_3000 => kernel_save_command_3000(i32) -> i32;
    F_KernelSaveCommand_3001 => kernel_save_command_3001(i32) -> i32;
    F_KernelSaveCommand_3002 => kernel_save_command_3002(i32) -> i32;
    F_KernelSaveCommand_3003 => kernel_save_command_3003(i32) -> i32;
    F_KernelSaveCommand_3004 => kernel_save_command_3004(i32) -> i32;
    F_KernelSaveCommand_3005 => kernel_save_command_3005(i32) -> i32;
    F_KernelSaveCommand_3006 => kernel_save_command_3006(i32) -> i32;
    F_KernelSaveCommand_3007 => kernel_save_command_3007(i32) -> i32;
    F_KernelSaveCommand_3008 => kernel_save_command_3008(i32) -> i32;
    F_KernelSaveCommand_3009 => kernel_save_command_3009(i32) -> i32;
    F_KernelSaveCommand_300a => kernel_save_command_300a(i32) -> i32;
    F_KernelSaveCommand_300b => kernel_save_command_300b(i32) -> i32;
    F_KernelSaveCommand_300c => kernel_save_command_300c(i32) -> i32;
    F_KernelSaveCommand_300d => kernel_save_command_300d(i32) -> i32;
    F_KernelSaveCommand_300e => kernel_save_command_300e(i32) -> i32;
    F_KernelSaveCommand_300f => kernel_save_command_300f(i32) -> i32;
    F_KernelSaveCommand_3010 => kernel_save_command_3010(i32) -> i32;
    F_KernelSaveCommand_3011 => kernel_save_command_3011(i32) -> i32;
    F_KernelSaveCommand_3012 => kernel_save_command_3012(i32) -> i32;
    F_KernelSaveCommand_3013 => kernel_save_command_3013(i32) -> i32;
    F_KernelSaveCommand_3014 => kernel_save_command_3014(i32) -> i32;
    F_KernelSaveCommand_3015 => kernel_save_command_3015(i32) -> i32;
    F_KernelSaveCommand_3016 => kernel_save_command_3016(i32) -> i32;
    F_KernelSaveCommand_3017 => kernel_save_command_3017(i32) -> i32;
    F_KernelSaveCommand_3018 => kernel_save_command_3018(i32) -> i32;
    F_KernelSaveCommand_3019 => kernel_save_command_3019(i32) -> i32;
    F_KernelSaveCommand_301a => kernel_save_command_301a(i32) -> i32;
    F_KernelSaveCommand_301b => kernel_save_command_301b(i32) -> i32;
    F_KernelSaveCommand_301c => kernel_save_command_301c(i32) -> i32;
    F_KernelSaveCommand_301d => kernel_save_command_301d(i32) -> i32;
    F_KernelSaveCommand_301e => kernel_save_command_301e(i32) -> i32;
    F_KernelSaveCommand_301f => kernel_save_command_301f(i32) -> i32;
    F_KernelSaveCommand_3020 => kernel_save_command_3020(i32) -> i32;
    F_KernelSaveCommand_3021 => kernel_save_command_3021(i32) -> i32;
    F_KernelSaveCommand_3022 => kernel_save_command_3022(i32) -> i32;
    F_KernelSaveCommand_3023 => kernel_save_command_3023(i32) -> i32;
    F_KernelSaveCommand_3024 => kernel_save_command_3024(i32) -> i32;
    F_KernelSaveCommand_3025 => kernel_save_command_3025(i32) -> i32;
    F_KernelSaveCommand_3026 => kernel_save_command_3026(i32) -> i32;
    F_KernelSaveCommand_3027 => kernel_save_command_3027(i32) -> i32;
    F_KernelSaveCommand_3028 => kernel_save_command_3028(i32) -> i32;
    F_KernelSaveCommand_3029 => kernel_save_command_3029(i32) -> i32;
    F_KernelSaveCommand_302b => kernel_save_command_302b(i32) -> i32;
    F_KernelSaveCommand_302c => kernel_save_command_302c(i32) -> i32;
    F_KernelSaveCommand_302d => kernel_save_command_302d(i32) -> i32;
    F_KernelSaveCommand_302e => kernel_save_command_302e(i32) -> i32;
    F_KernelSaveCommand_302f => kernel_save_command_302f(i32) -> i32;
    F_KernelSaveCommand_3030 => kernel_save_command_3030(i32) -> i32;
    F_KernelSaveCommand_3031 => kernel_save_command_3031(i32) -> i32;
    F_KernelSaveCommand_3032 => kernel_save_command_3032(i32) -> i32;
    F_KernelSaveCommand_3033 => kernel_save_command_3033(i32) -> i32;
    F_KernelSaveCommand_3034 => kernel_save_command_3034(i32) -> i32;
    F_KernelSaveCommand_3035 => kernel_save_command_3035(i32) -> i32;
    F_KernelSaveCommand_3036 => kernel_save_command_3036(i32) -> i32;
    F_KernelSaveCommand_3037 => kernel_save_command_3037(i32) -> i32;
    F_KernelSaveCommand_3038 => kernel_save_command_3038(i32) -> i32;
    F_KernelSaveCommand_3039 => kernel_save_command_3039(i32) -> i32;
    F_KernelSaveCommand_303a => kernel_save_command_303a(i32) -> i32;
    F_KernelSaveCommand_303b => kernel_save_command_303b(i32) -> i32;
    F_KernelSaveCommand_303c => kernel_save_command_303c(i32) -> i32;
    F_KernelSaveCommand_303d => kernel_save_command_303d(i32) -> i32;
    F_KernelSaveCommand_303e => kernel_save_command_303e(i32) -> i32;
    F_KernelSaveCommand_303f => kernel_save_command_303f(i32) -> i32;
    F_KernelSaveCommand_3040 => kernel_save_command_3040(i32) -> i32;
    F_KernelSaveCommand_3041 => kernel_save_command_3041(i32) -> i32;
    F_KernelSaveCommand_3042 => kernel_save_command_3042(i32) -> i32;
    F_KernelSaveCommand_3043 => kernel_save_command_3043(i32) -> i32;
    F_KernelSaveCommand_3044 => kernel_save_command_3044(i32) -> i32;
    F_KernelSaveCommand_3045 => kernel_save_command_3045(i32) -> i32;
    F_KernelSaveCommand_3046 => kernel_save_command_3046(i32) -> i32;
    F_KernelSaveCommand_3047 => kernel_save_command_3047(i32) -> i32;
    F_KernelSaveCommand_3048 => kernel_save_command_3048(i32) -> i32;
    F_KernelSaveCommand_3049 => kernel_save_command_3049(i32) -> i32;
    F_KernelSaveCommand_304a => kernel_save_command_304a(i32) -> i32;
    F_KernelSaveCommand_304b => kernel_save_command_304b(i32) -> i32;
    F_KernelSaveCommand_304c => kernel_save_command_304c(i32) -> i32;
    F_KernelSaveCommand_304d => kernel_save_command_304d(i32) -> i32;
    F_KernelSaveCommand_304e => kernel_save_command_304e(i32) -> i32;
    F_KernelSaveCommand_304f => kernel_save_command_304f(i32) -> i32;
    F_KernelSaveCommand_3050 => kernel_save_command_3050(i32) -> i32;
    F_KernelSaveCommand_3051 => kernel_save_command_3051(i32) -> i32;
    F_KernelSaveCommand_3052 => kernel_save_command_3052(i32) -> i32;
    F_KernelSaveCommand_3053 => kernel_save_command_3053(i32) -> i32;
    F_KernelSaveCommand_3054 => kernel_save_command_3054(i32) -> i32;
    F_KernelSaveCommand_3055 => kernel_save_command_3055(i32) -> i32;
    F_KernelSaveCommand_3056 => kernel_save_command_3056(i32) -> i32;
    F_KernelSaveCommand_3058 => kernel_save_command_3058(i32) -> i32;
    F_KernelSaveCommand_3059 => kernel_save_command_3059(i32) -> i32;
    F_KernelSaveCommand_305a => kernel_save_command_305a(i32) -> i32;
    F_KernelSaveCommand_305b => kernel_save_command_305b(i32) -> i32;
    F_KernelSaveCommand_305c => kernel_save_command_305c(i32) -> i32;
    F_KernelSaveCommand_305d => kernel_save_command_305d(i32) -> i32;
    F_KernelSaveCommand_305e => kernel_save_command_305e(i32) -> i32;
    F_KernelSaveCommand_305f => kernel_save_command_305f(i32) -> i32;
    F_KernelSaveCommand_3060 => kernel_save_command_3060(i32) -> i32;
    F_KernelSaveCommand_3061 => kernel_save_command_3061(i32) -> i32;
    F_KernelSaveCommand_3062 => kernel_save_command_3062(i32) -> i32;
    F_KernelSaveCommand_3063 => kernel_save_command_3063(i32) -> i32;
    F_KernelSaveCommand_3064 => kernel_save_command_3064(i32) -> i32;
    F_KernelSaveCommand_3065 => kernel_save_command_3065(i32) -> i32;
    F_KernelSaveCommand_3066 => kernel_save_command_3066(i32) -> i32;
    F_KernelSaveCommand_3067 => kernel_save_command_3067(i32) -> i32;
    F_KernelSaveCommand_3068 => kernel_save_command_3068(i32) -> i32;
    F_KernelSaveCommand_3069 => kernel_save_command_3069(i32) -> i32;
    F_KernelSaveCommand_306a => kernel_save_command_306a(i32) -> i32;
    F_KernelSaveCommand_306b => kernel_save_command_306b(i32) -> i32;
    F_KernelSaveCommand_306c => kernel_save_command_306c(i32) -> i32;
    F_KernelSaveCommand_306d => kernel_save_command_306d(i32) -> i32;
    F_KernelSaveCommand_306e => kernel_save_command_306e(i32) -> i32;
    F_KernelSaveCommand_306f => kernel_save_command_306f(i32) -> i32;
    F_KernelSaveCommand_3070 => kernel_save_command_3070(i32) -> i32;
    F_KernelSaveCommand_3071 => kernel_save_command_3071(i32) -> i32;
    F_KernelSaveCommand_3072 => kernel_save_command_3072(i32) -> i32;
    F_KernelSaveCommand_3073 => kernel_save_command_3073(i32) -> i32;
    F_KernelSaveCommand_3074 => kernel_save_command_3074(i32) -> i32;
    F_KernelSaveCommand_3075 => kernel_save_command_3075(i32) -> i32;
    F_KernelSaveCommand_3076 => kernel_save_command_3076(i32) -> i32;
    F_KernelSaveCommand_3077 => kernel_save_command_3077(i32) -> i32;
}
