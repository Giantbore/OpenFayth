//! Native sound player: the game's sound driver ported to Rust and a 48-voice mixer, without the console's I/O processor
//! or sound chip registers.
//!
//! Use: `Driver::new(irx, disc)`, then for each game frame: `rpc` and `transfer` when the calls arrive, `render` for the
//! elapsed time, `writes_ee` to copy back into the game's memory.

pub mod reader;
mod banks;
mod sound_effects;
mod codes;
mod commands;
mod state;
mod stream;
mod import;
mod music;
mod notes;
mod driver;
mod snapshot;
mod sequence;
pub mod speech;
pub mod spu;
mod tables;
mod heap;

pub use import::blocks_ffxsnap;
pub use driver::{DiscValue, Driver, IOP_SIZE};
pub use tables::{Tables, BASE};

#[cfg(test)]
mod tests;
