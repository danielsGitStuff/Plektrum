//! Minimal hand-written bindings to libfluidsynth (2.x).
#![allow(non_camel_case_types)]
use std::os::raw::{c_char, c_double, c_float, c_int, c_void};

pub type fluid_settings_t = c_void;
pub type fluid_synth_t = c_void;
pub type fluid_audio_driver_t = c_void;

pub const CHANNEL_TYPE_MELODIC: c_int = 0;
pub const CHANNEL_TYPE_DRUM: c_int = 1;

extern "C" {
    pub fn new_fluid_settings() -> *mut fluid_settings_t;
    pub fn delete_fluid_settings(s: *mut fluid_settings_t);
    pub fn fluid_settings_setint(s: *mut fluid_settings_t, name: *const c_char, v: c_int) -> c_int;
    pub fn fluid_settings_setnum(s: *mut fluid_settings_t, name: *const c_char, v: c_double) -> c_int;
    pub fn fluid_settings_setstr(s: *mut fluid_settings_t, name: *const c_char, v: *const c_char) -> c_int;

    pub fn new_fluid_synth(s: *mut fluid_settings_t) -> *mut fluid_synth_t;
    pub fn delete_fluid_synth(s: *mut fluid_synth_t);
    pub fn fluid_synth_sfload(s: *mut fluid_synth_t, file: *const c_char, reset: c_int) -> c_int;
    pub fn fluid_synth_noteon(s: *mut fluid_synth_t, ch: c_int, key: c_int, vel: c_int) -> c_int;
    pub fn fluid_synth_noteoff(s: *mut fluid_synth_t, ch: c_int, key: c_int) -> c_int;
    pub fn fluid_synth_cc(s: *mut fluid_synth_t, ch: c_int, num: c_int, val: c_int) -> c_int;
    pub fn fluid_synth_program_change(s: *mut fluid_synth_t, ch: c_int, prog: c_int) -> c_int;
    pub fn fluid_synth_bank_select(s: *mut fluid_synth_t, ch: c_int, bank: u32) -> c_int;
    pub fn fluid_synth_pitch_bend(s: *mut fluid_synth_t, ch: c_int, val: c_int) -> c_int;
    pub fn fluid_synth_pitch_wheel_sens(s: *mut fluid_synth_t, ch: c_int, val: c_int) -> c_int;
    pub fn fluid_synth_set_channel_type(s: *mut fluid_synth_t, ch: c_int, t: c_int) -> c_int;
    pub fn fluid_synth_set_gain(s: *mut fluid_synth_t, gain: c_float);
    pub fn fluid_synth_all_notes_off(s: *mut fluid_synth_t, ch: c_int) -> c_int;
    pub fn fluid_synth_all_sounds_off(s: *mut fluid_synth_t, ch: c_int) -> c_int;
    pub fn fluid_synth_write_float(
        s: *mut fluid_synth_t, len: c_int,
        lout: *mut c_float, loff: c_int, lincr: c_int,
        rout: *mut c_float, roff: c_int, rincr: c_int,
    ) -> c_int;

    pub fn new_fluid_audio_driver(s: *mut fluid_settings_t, synth: *mut fluid_synth_t) -> *mut fluid_audio_driver_t;
    pub fn delete_fluid_audio_driver(d: *mut fluid_audio_driver_t);
}
