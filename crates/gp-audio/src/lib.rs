//! MIDI sequencing + FluidSynth playback for Plektrum.
mod ffi;
pub mod player;
pub mod seq;
pub mod synth;

pub use player::Player;
pub use seq::{build, Schedule};
pub use synth::{find_soundfont, Synth, SynthError};
