//! The game's assets read straight from the disc image (the base of the native engine).
//!
//! * `iso` + `lz`: the `cdrom.mdg` file table, reading and decompressing files.
//! * `language_pack`: extra languages, extracted by the player from their own discs.
//! * `texture`: linear bytes + palette -> RGBA8. `cache`: RGBA8 textures by (file, offset).
//! * `scan`: finds the [descriptor][image] blocks inside files.
//! * `swizzle`, `tables`, `vram`, `gsdump`, `corresp`: verification tools, not used by the engine.
pub mod announcement;
pub mod cache;
pub mod unfold;
pub mod matching;
pub mod gsdump;
pub mod disc_image;
pub mod iso;
pub mod voices;
pub mod language_pack;
pub mod lz;
pub mod swizzle;
pub mod tables;
pub mod scan;
pub mod texture;
pub mod vram;
pub mod compress;
pub mod resident;

/// Files of these folders with this extension, in alphabetical order inside each folder.
pub(crate) fn files_with(folders: &[std::path::PathBuf], extension: &str) -> Vec<std::path::PathBuf> {
    folders.iter().flat_map(|d| {
        let mut files: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(extension)) && p.is_file()).collect();
        files.sort();
        files
    }).collect()
}
