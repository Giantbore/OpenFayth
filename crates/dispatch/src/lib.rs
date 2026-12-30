//! Dispatch by address: the engine's side of the calls between the functions of the game.

pub use ps2_rt::Ctx;

pub mod dispatch;
pub mod interpreted;
mod interpreted_ops;
