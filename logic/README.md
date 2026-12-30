# The game's logic in plain Rust

Work in progress, **not used by the game yet**. OpenFayth still runs the code that it translates from your disc; the aim of this
crate is to replace that code, function by function, with ordinary Rust.

- 238 source files rewritten, 6002 functions. 29 files are left (list below).
- Each function is compared with the original on the same random arguments, from two real moments of the game:
  5813 gave the same result, 109 still differ (list below), 81 could not be compared. The same result on these trials is not a proof.
- Nothing from the disc is here: the functions read the game's tables in its memory, at the addresses of `src/addr.rs` (disc SCES-50491).

The functions, names and structures come from [ffxdecomp](../CREDITS.md) (MIT licence), whose C code was rewritten in Rust with
the help of AI models.

`cargo check --manifest-path logic/Cargo.toml` compiles it alone.

## Functions that still differ

- `abm_265f78`: `NkzGetTidusLimitCursorSpeed` (0x00265f78)
- `abm_265f78`: `NkzGetTidusLimitTargetWidth` (0x00265fb8)
- `abm_265f78`: `AbmapScaledLevelValue` (0x002664d8)
- `abmap_256098`: `dumpMatrix` (0x00256280)
- `atel_135510`: `Native_023d_SetStartGame` (0x00135538)
- `atel_135510`: `Native_0254_SaveMenuSetBits1415` (0x00135950)
- `atel_137250`: `Native_c03c_FullCommand` (0x001378b8)
- `atel_138588`: `Atel_BinTableEntryA` (0x00138ed8)
- `atel_138588`: `Atel_BinTableEntryB` (0x00138f30)
- `atel_138588`: `AtelGetBinHdrGuideActorId` (0x001390c8)
- `atel_138588`: `AtelGetBinHdrGuideActorFlags` (0x00139120)
- `atel_138588`: `AtelMapLoad` (0x00139748)
- `atel_138588`: `Atel_LoadEventSeps` (0x001397f0)
- `atel_138588`: `AtelLoadEventSepsAllGroups` (0x00139a00)
- `atel_138588`: `AtelEventRemoveSep` (0x00139ac8)
- `atel_138588`: `Atel_TranslateBGSeps` (0x00139d48)
- `atel_138588`: `AtelBGSepFade` (0x00139e98)
- `atel_145938`: `AtelResetForSoftReset` (0x00147fa8)
- `atel_148f40`: `AtelGetActorStartPos` (0x00149468)
- `ch_1074a8`: `Ch_CalcElement` (0x00108290)
- `ch_1074a8`: `Sg_VectorGetLength2` (0x00108dd8)
- `ch_1074a8`: `Sg_VectorGetLength` (0x00108e50)
- `ch_10ad70`: `Ch_CullByDistance` (0x0010b558)
- `ch_10ad70`: `Ch_ModelCreateEffectPacket` (0x0010b8a0)
- `ch_10ad70`: `Ch_TextureAnimSetEnable` (0x0010b9b8)
- `ch_111b50`: `Ch_SetMotionSeq` (0x00112a70)
- `ch_111b50`: `Ch_AnimCopy2` (0x00112b60)
- `ch_1132b8`: `Ch_RomDataReadInit` (0x001132b8)
- `ch_120cf8`: `Sg_IdWalk` (0x00121428)
- `ch_120cf8`: `Sg_IdChrMove` (0x00121d20)
- `ch_120cf8`: `Sg_VectorGetLengthXZ` (0x00121fe8)
- `ch_120cf8`: `Sg_ChrPushApart` (0x00122050)
- `chr_103c28`: `Ch_TimGetView` (0x00103c88)
- `chr_10ea50`: `Ch_PacketBuildDrawSetup` (0x0010ebd8)
- `chr_10ea50`: `Ch_EffectPacketBuildSetup` (0x0010ef98)
- `chr_10ea50`: `Ch_DrawBuildSetupPacket` (0x0010f060)
- `chr_10ea50`: `Ch_PacketSetTex0Alpha` (0x0010f1a0)
- `chr_10ea50`: `Ch_PacketBuildShadowTags` (0x0010f468)
- `chr_10ea50`: `Ch_PacketBuildSpecLight` (0x0010f818)
- `decode`: `spline_get_near_point` (0x00254048)
- `decode`: `spline_get_near_point_init` (0x00254378)
- `decode`: `set_movie_camera_data` (0x00254730)
- `decode`: `sa_decode` (0x00254980)
- `ei_258140`: `eiAbmParaGet` (0x00258858)
- `ei_258140`: `abmap_load_cd_file` (0x0025a158)
- `meswin`: `TODVDFileReadAuto` (0x0020cc98)
- `ms_1b15c8`: `MsAtelChrInfo` (0x001b27d0)
- `ms_1b4100`: `MsBtlChrRegist` (0x001b4668)
- `ms_1b72f0`: `MsGetChrInfo` (0x001b7aa0)
- `ms_1d00d8`: `MsExchangeSummon` (0x001d11d8)
- `ms_1d27c0`: `MsGetChrMoveAccelPos` (0x001d34b0)
- `ms_1e7af0`: `Native_7077_btlDistTargetFrameBall` (0x001e88e0)
- `ms_1e7af0`: `Native_7075_btlReqWeaponMotion` (0x001e97d0)
- `rcdtrsd2`: `rcdtParseGetBin` (0x0019de78)
- `rcdtrsd2`: `rcdtParseGetIntBEAsLong` (0x0019df10)
- `sa_task`: `SaPackRgba32ToRgb24` (0x001715d8)
- `sa_task`: `sa_task_run_in_group` (0x00171898)
- `sa_task`: `sa_task_run_g0` (0x00171938)
- `sg_11a538`: `Sg_SetDBuffDc` (0x0011a5d0)
- `sg_11a538`: `Sg_MainLoop` (0x0011b2b8)
- `sg_11a538`: `Sg_Main` (0x0011b9d8)
- `sg_1201b0`: `Sg_MatrixToQuaternion` (0x001205b0)
- `sg_1201b0`: `Sg_QuaternionToMatrix` (0x00120958)
- `sqs_255a08`: `sa_meth01dec_split` (0x00255cf8)
- `sqs_255ea4`: `sa_meth01dec_split_check_end` (0x00255ea4)
- `sqs_255ea4`: `sa_meth02dec_split` (0x00255ec8)
- `sqs_255ea4`: `sa_meth02dec_split_check_end` (0x00256074)
- `tk_20ec90`: `MenuScene_KeyLerp` (0x0020eeb8)
- `tk_224930`: `TkMn2DrawChrSmallPlate` (0x00226018)
- `tk_224930`: `TkMn2DrawSheetCellPlateShade` (0x00226290)
- `tk_226bf0`: `TkMn2DrawCommonPlateL` (0x00226e90)
- `tk_226bf0`: `TkMn2DrawCommonPlateR` (0x00226f28)
- `tk_22ce70`: `MenuSummon_WindowDraw` (0x0022f918)
- `tk_237888`: `MenuShop_WeaponSellPrice` (0x002382d0)
- `tk_237888`: `MenuWShop_SubWindow4Draw` (0x002396f8)
- `tk_2d3d68`: `TkSyncV` (0x002d3ff0)
- `tk_2d41a8`: `Math_AngleStepTo` (0x002d4740)
- `tk_2d41a8`: `Math_SegmentsCross` (0x002d5458)
- `tk_2d41a8`: `Math_CrossHeightGap` (0x002d5540)
- `tk_2d89c8`: `TkMcSeek` (0x002d8bb8)
- `tklib`: `TkCdRead` (0x00125268)
- `to_1ef910`: `TOMakePktMovieFont1612` (0x001f0740)
- `to_1f1eb8`: `TOMakePktBtlIcon` (0x001f30a8)
- `to_1f1eb8`: `TOMakePktBtlIconA` (0x001f30e8)
- `to_1f8418`: `TOAdpIconSprite` (0x001f9548)
- `to_1f8418`: `TOAdpBtlIcon` (0x001f9938)
- `to_1f8418`: `TOAdpBtlIconRGBA` (0x001f9b48)
- `to_207f50`: `TODrawMacroMessageText` (0x00208100)
- `to_209460`: `TOInit` (0x00209798)
- `to_209460`: `TOSetMessageWindowPosition` (0x0020aef0)
- `to_210340`: `TOBtlDrawCommandWindow` (0x00211e80)
- `to_216fa0`: `TOBtlDrawLearningMessageWindow` (0x00217568)
- `to_216fa0`: `TOBtlDrawGradientBarTwoPart` (0x002178e0)
- `to_21d048`: `TOBtlMakeTargetTargetBit` (0x0021dce0)
- `to_21fdd8`: `TOMenuOpen` (0x0021fe08)
- `yi_180618`: `TkResolveMapFileName` (0x00180968)
- `yi_180618`: `TkReadMapFile` (0x00180a88)
- `yi_180618`: `Yi_GetPackedFileSize` (0x00180b10)
- `yi_184ea0`: `yiPacketConvToOMD_DRAWACC` (0x00185dc8)
- `yi_187260`: `yiKeyFrameWrapAngles` (0x00187430)
- `yi_187260`: `yiKeyFrame_attachDObj` (0x00187af8)
- `yi_187260`: `yiAnim_StartGroupAnim` (0x00187d40)
- `yi_187260`: `yiKeyFrame_attachChrDObj` (0x00187ea0)
- `yi_18aa10`: `yiClutAlloc_get256` (0x0018aac8)
- `yi_18b680`: `yiColor_HsvToRgb` (0x0018c248)
- `yiimage_17dc98`: `yiImageVramAlloc` (0x0017e5a8)
- `yiimage_17dc98`: `yiImage_dumpall` (0x0017f790)
- `yiimage_17dc98`: `yiImage_DuplicatePixelPairs` (0x00180270)
- `yiimage_17dc98`: `yiImage_UploadByRefCount` (0x00180528)

## Files left

- `game/battle/ms_1E4CD0.c`
- `game/battle/ms_1C5E90.c`
- `game/menu/tk/tk_228B08.c`
- `game/battle/ms_1D8C28.c`
- `game/yi/yi_171EF0.c`
- `game/yi/yi_17A9C0.c`
- `game/chr/chr.c`
- `game/menu/to/to_1F5060.c`
- `game/menu/tk/tk_242040.c`
- `game/battle/ms_1BC440.c`
- `game/menu/tk/tk_220F30.c`
- `game/menu/to/to_204080.c`
- `game/yi/yirender_174FF8.c`
- `game/battle/ms_1D48D0.c`
- `game/menu/to/to_1691C8.c`
- `game/menu/tk/tk_2454C0.c`
- `game/battle/ms_1C8C80.c`
- `game/yi/yi_180B70.c`
- `game/menu/to/to_218A78.c`
- `game/menu/tk/tk_23CBD0.c`
- `game/battle/battle_1EA000.c`
- `game/battle/ms_1C0C98.c`
- `game/menu/tk/tk_24B828.c`
- `game/abm/ei_260A70.c`
- `game/atel/atel_13CA80.c`
- `game/abm/abm_25AEB0.c`
- `game/atel/atel_12F740.c`
- `game/menu/to/to_1FA0E8.c`
- `game/battle/ms_1A56F8.c`
