//! Safe wrapper around a FluidSynth instance.
use crate::ffi::*;
use crate::seq::{EvKind, Event};
use std::ffi::CString;
use std::path::{Path, PathBuf};

pub const CHANNELS: i32 = 64;
pub const SAMPLE_RATE: f64 = 48000.0;

/// Well-known SoundFont locations, in order of preference.
pub fn find_soundfont() -> Option<PathBuf> {
    const CANDIDATES: &[&str] = &[
        "/usr/share/soundfonts/FluidR3_GM.sf2",
        "/usr/share/soundfonts/default.sf2",
        "/usr/share/sounds/sf2/FluidR3_GM.sf2",
        "/usr/share/soundfonts/GeneralUser.sf2",
        "/usr/share/sounds/sf2/default-GM.sf2",
    ];
    if let Ok(p) = std::env::var("PLEKTRUM_SOUNDFONT") {
        return Some(p.into());
    }
    // Inside a Flatpak the host's /usr is visible under /run/host (permission host-os:ro).
    for root in ["", "/run/host"] {
        for c in CANDIDATES {
            let p = PathBuf::from(format!("{root}{c}"));
            if p.exists() {
                return Some(p);
            }
        }
    }
    for root in ["", "/run/host"] {
        for dir in ["/usr/share/soundfonts", "/usr/share/sounds/sf2"] {
            if let Ok(rd) = std::fs::read_dir(format!("{root}{dir}")) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("sf2")) {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

#[derive(Debug, thiserror::Error)]
pub enum SynthError {
    #[error("no SoundFont found; install one, e.g. `sudo pacman -S soundfont-fluid`")]
    NoSoundFont,
    #[error("could not load SoundFont {0}")]
    SoundFont(PathBuf),
    #[error("could not create FluidSynth instance")]
    Create,
    #[error("could not open an audio output")]
    Audio,
}

pub struct Synth {
    settings: *mut fluid_settings_t,
    synth: *mut fluid_synth_t,
    driver: *mut fluid_audio_driver_t,
}

// FluidSynth's synth API is thread-safe (synth.threadsafe-api defaults to on).
unsafe impl Send for Synth {}
unsafe impl Sync for Synth {}

fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}

impl Synth {
    /// Create a synth. `live` opens the default audio output (PipeWire/Pulse/ALSA).
    pub fn new(sf: &Path, live: bool) -> Result<Self, SynthError> {
        unsafe {
            let settings = new_fluid_settings();
            fluid_settings_setint(settings, cs("synth.midi-channels").as_ptr(), CHANNELS);
            fluid_settings_setnum(settings, cs("synth.sample-rate").as_ptr(), SAMPLE_RATE);
            fluid_settings_setnum(settings, cs("synth.gain").as_ptr(), 0.5);
            fluid_settings_setint(settings, cs("synth.polyphony").as_ptr(), 512);
            // FluidSynth's default 64-frame period (~1.3 ms) crackles under PipeWire;
            // 512 frames (~11 ms) is still imperceptible while entering notes.
            fluid_settings_setint(settings, cs("audio.period-size").as_ptr(), 512);
            fluid_settings_setint(settings, cs("audio.periods").as_ptr(), 4);
            let synth = new_fluid_synth(settings);
            if synth.is_null() {
                delete_fluid_settings(settings);
                return Err(SynthError::Create);
            }
            let mut me = Synth { settings, synth, driver: std::ptr::null_mut() };
            let p = cs(&sf.to_string_lossy());
            if fluid_synth_sfload(synth, p.as_ptr(), 1) < 0 {
                return Err(SynthError::SoundFont(sf.to_path_buf()));
            }
            if live {
                me.driver = new_fluid_audio_driver(settings, synth);
                if me.driver.is_null() {
                    for drv in ["pipewire", "pulseaudio", "alsa"] {
                        fluid_settings_setstr(settings, cs("audio.driver").as_ptr(), cs(drv).as_ptr());
                        me.driver = new_fluid_audio_driver(settings, synth);
                        if !me.driver.is_null() {
                            break;
                        }
                    }
                }
                if me.driver.is_null() {
                    return Err(SynthError::Audio);
                }
            }
            Ok(me)
        }
    }

    pub fn send(&self, e: &Event) {
        let s = self.synth;
        let ch = e.ch as i32;
        unsafe {
            match e.kind {
                EvKind::NoteOn(k, v) => {
                    if v > 0 {
                        fluid_synth_noteon(s, ch, k as i32, v.min(127) as i32);
                    }
                }
                EvKind::NoteOff(k) => {
                    fluid_synth_noteoff(s, ch, k as i32);
                }
                EvKind::Program(bank, p) => {
                    fluid_synth_bank_select(s, ch, bank as u32);
                    fluid_synth_program_change(s, ch, p as i32);
                }
                EvKind::Cc(c, v) => {
                    fluid_synth_cc(s, ch, c as i32, v as i32);
                }
                EvKind::Bend(v) => {
                    fluid_synth_pitch_bend(s, ch, v as i32);
                }
                EvKind::Setup { drum } => {
                    fluid_synth_set_channel_type(s, ch, if drum { CHANNEL_TYPE_DRUM } else { CHANNEL_TYPE_MELODIC });
                    fluid_synth_pitch_wheel_sens(s, ch, crate::seq::BEND_RANGE as i32);
                }
            }
        }
    }

    pub fn all_notes_off(&self) {
        unsafe {
            fluid_synth_all_notes_off(self.synth, -1);
        }
    }

    /// Overall output gain (0.5 is the default).
    pub fn set_gain(&self, gain: f32) {
        unsafe {
            fluid_synth_set_gain(self.synth, gain.clamp(0.0, 2.0));
        }
    }

    pub fn all_sounds_off(&self) {
        unsafe {
            fluid_synth_all_sounds_off(self.synth, -1);
        }
    }

    /// Render `frames` stereo frames into interleaved `out` (len = 2*frames).
    pub fn render(&self, out: &mut [f32]) {
        let frames = (out.len() / 2) as i32;
        let p = out.as_mut_ptr();
        unsafe {
            fluid_synth_write_float(self.synth, frames, p, 0, 2, p, 1, 2);
        }
    }
}

impl Drop for Synth {
    fn drop(&mut self) {
        unsafe {
            if !self.driver.is_null() {
                delete_fluid_audio_driver(self.driver);
            }
            delete_fluid_synth(self.synth);
            delete_fluid_settings(self.settings);
        }
    }
}
