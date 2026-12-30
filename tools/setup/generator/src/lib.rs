//! Generates, from the player's own disc image, the Rust code of the game: the Rust port of `tools/generate.py`,
//! with byte-identical output. Nothing produced here may be redistributed.
//!
//! `root` is the folder holding `data/`, `tools/templates/` and `crates/`. The generated crates refer to each
//! other and to `crates/` by relative paths, so they only compile once placed in `<root>/game/generated`.
//! The translators (`ps2-emit`, `gen-modules`) run in-process; cargo is not needed to generate.

mod disc;
mod eu;
mod output;
mod overlays;
mod sha256;

use std::fmt;
use std::path::Path;

/// An error, with a message that can be shown to the player as it is.
#[derive(Debug)]
pub struct Error(String);

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Error {
        Error(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// A supported disc.
#[derive(Debug, Clone)]
pub struct DiscInfo {
    /// Such as `SCES_504.91`.
    pub serial: String,
    /// Language of the disc, in English (such as `French`).
    pub language: &'static str,
    /// SHA-256 of its executable (brought to the translated addresses), to know the same disc again.
    pub sha256: String,
}

/// Checks that `iso` is a supported disc with the expected program.
pub fn check_disc(iso: &Path) -> Result<DiscInfo, Error> {
    guarded(|| {
        let opened = disc::open(iso)?;
        let sha256 = sha256::sha256(&opened.elf).iter().map(|b| format!("{b:02x}")).collect();
        Ok(DiscInfo { language: disc::language(&opened.serial), serial: opened.serial, sha256 })
    })
}

/// Writes the game's code into `out`, replacing an earlier generation. `progress` receives a short
/// description and the fraction done (0.0 to 1.0).
pub fn generate(root: &Path, iso: &Path, out: &Path, progress: &mut dyn FnMut(&str, f32)) -> Result<(), Error> {
    output::generate(root, iso, out, progress)
}

/// Writes empty crates with the same names, without any disc: enough for `cargo check`, but the resulting
/// program cannot run the game. Refuses to replace a real generation.
pub fn stub(root: &Path, out: &Path) -> Result<(), Error> {
    output::stub(root, out)
}

/// Runs `f` on a thread with a large stack (callers may be on small GUI threads); a panic becomes an error.
pub(crate) fn guarded<T: Send>(f: impl FnOnce() -> Result<T, Error> + Send) -> Result<T, Error> {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .stack_size(16 << 20)
            .spawn_scoped(scope, f)
            .map_err(|e| Error::new(format!("cannot start a thread: {e}")))?;
        thread.join().unwrap_or_else(|panic| {
            let what = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("unknown cause");
            Err(Error::new(format!("generation failed (damaged image or files?): {what}")))
        })
    })
}
