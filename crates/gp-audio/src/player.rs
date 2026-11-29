//! Real-time player: a thread that feeds the schedule to the synth.
use crate::seq::{EvKind, Schedule, METRONOME};
use crate::synth::Synth;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const COUNT_IN: u32 = 4;

struct State {
    sched: Arc<Schedule>,
    playing: bool,
    pos: f64,
    next: usize,
    last: Instant,
    speed: f64,
    loop_range: Option<(f64, f64)>,
    mute: Vec<bool>,
    solo: Vec<bool>,
    metronome: bool,
    count_in: bool,
    /// Running count-in: (schedule seconds elapsed, seconds per click, clicks sounded).
    counting: Option<(f64, f64, u32)>,
    quit: bool,
}

impl State {
    fn audible(&self, track: u16) -> bool {
        if track == METRONOME {
            return self.metronome;
        }
        let t = track as usize;
        if self.solo.iter().any(|&s| s) { self.solo.get(t).copied().unwrap_or(false) } else { !self.mute.get(t).copied().unwrap_or(false) }
    }
}

struct Shared {
    synth: Synth,
    state: Mutex<State>,
    cv: Condvar,
}

impl Shared {
    /// Move to `t`: silence, then replay every controller event before `t`.
    fn seek_locked(&self, st: &mut State, t: f64) {
        self.synth.all_notes_off();
        let t = t.clamp(0.0, st.sched.length);
        st.next = st.sched.events.partition_point(|e| e.t < t);
        for e in &st.sched.events[..st.next] {
            if !matches!(e.kind, EvKind::NoteOn(..) | EvKind::NoteOff(_) | EvKind::Bend(_)) {
                self.synth.send(e);
            }
        }
        for ch in 0..crate::synth::CHANNELS as u8 {
            self.synth.send(&crate::seq::Event { t, ch, track: 0, kind: EvKind::Bend(8192) });
        }
        st.pos = t;
        st.last = Instant::now();
    }
}

pub struct Player {
    sh: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Player {
    pub fn new(synth: Synth) -> Self {
        let sh = Arc::new(Shared {
            synth,
            state: Mutex::new(State {
                sched: Arc::new(Schedule::default()),
                playing: false,
                pos: 0.0,
                next: 0,
                last: Instant::now(),
                speed: 1.0,
                loop_range: None,
                mute: vec![],
                solo: vec![],
                metronome: false,
                count_in: false,
                counting: None,
                quit: false,
            }),
            cv: Condvar::new(),
        });
        let s2 = sh.clone();
        let thread = std::thread::Builder::new().name("plektrum-player".into()).spawn(move || run(s2)).unwrap();
        Player { sh, thread: Some(thread) }
    }

    pub fn load(&self, sched: Arc<Schedule>) {
        let mut st = self.sh.state.lock().unwrap();
        st.playing = false;
        let n = sched.tracks;
        st.mute = vec![false; n];
        st.solo = vec![false; n];
        st.loop_range = None;
        st.sched = sched;
        self.sh.seek_locked(&mut st, 0.0);
    }

    /// Swap in a rebuilt schedule (after an edit), keeping position and mixer settings.
    pub fn reload(&self, sched: Arc<Schedule>) {
        let mut st = self.sh.state.lock().unwrap();
        let pos = st.pos;
        let n = sched.tracks;
        st.mute.resize(n, false);
        st.solo.resize(n, false);
        st.sched = sched;
        self.sh.seek_locked(&mut st, pos);
    }

    /// Send a controller to both of a track's channels right away (live mixer).
    pub fn set_track_cc(&self, track: usize, cc: u8, value: u8) {
        let (a, b) = crate::seq::track_channels(track);
        for ch in [a, b] {
            self.sh.synth.send(&crate::seq::Event { t: 0.0, ch, track: track as u16, kind: EvKind::Cc(cc, value.min(127)) });
        }
    }

    /// Master volume, 0–100 (100 = normal level).
    pub fn set_master_volume(&self, v: i32) {
        self.sh.synth.set_gain(0.5 * v.clamp(0, 100) as f32 / 100.0);
    }

    /// Audition an instrument (used by the track dialog) on spare channel 62.
    pub fn preview_program(&self, program: u8, drum: bool, keys: &[u8]) {
        const CH: u8 = 62;
        let ev = |kind| crate::seq::Event { t: 0.0, ch: CH, track: 0, kind };
        self.sh.synth.send(&ev(EvKind::Setup { drum }));
        self.sh.synth.send(&ev(EvKind::Program(if drum { 128 } else { 0 }, program)));
        let keys = keys.to_vec();
        let sh = self.sh.clone();
        std::thread::spawn(move || {
            for &k in &keys {
                sh.synth.send(&ev(EvKind::NoteOn(k, 100)));
                std::thread::sleep(Duration::from_millis(160));
            }
            std::thread::sleep(Duration::from_millis(600));
            for &k in &keys {
                sh.synth.send(&ev(EvKind::NoteOff(k)));
            }
        });
    }

    /// Sound one note briefly on a track's channel (used while entering notes).
    pub fn preview(&self, track: usize, key: u8, vel: u8) {
        let (ch, _) = crate::seq::track_channels(track);
        let on = crate::seq::Event { t: 0.0, ch, track: track as u16, kind: EvKind::NoteOn(key, vel) };
        self.sh.synth.send(&on);
        let sh = self.sh.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(450));
            sh.synth.send(&crate::seq::Event { kind: EvKind::NoteOff(key), ..on });
        });
    }

    pub fn play(&self) {
        let mut st = self.sh.state.lock().unwrap();
        if st.pos >= st.sched.length {
            self.sh.seek_locked(&mut st, 0.0);
        }
        if st.count_in && !st.playing {
            let i = st.sched.measures.partition_point(|m| m.end <= st.pos);
            let q = st.sched.measures.get(i).map_or(0.5, |m| m.quarter);
            st.counting = Some((0.0, q, 0));
            // At t = 0 the seek has not set up the click channel yet.
            for kind in [EvKind::Setup { drum: true }, EvKind::Program(128, 0)] {
                self.sh.synth.send(&crate::seq::Event { t: 0.0, ch: crate::seq::METRONOME_CH, track: METRONOME, kind });
            }
        }
        st.playing = true;
        st.last = Instant::now();
        self.sh.cv.notify_all();
    }

    pub fn pause(&self) {
        let mut st = self.sh.state.lock().unwrap();
        st.playing = false;
        st.counting = None;
        self.sh.synth.all_notes_off();
    }

    pub fn stop(&self) {
        let mut st = self.sh.state.lock().unwrap();
        st.playing = false;
        st.counting = None;
        self.sh.seek_locked(&mut st, 0.0);
    }

    pub fn seek(&self, t: f64) {
        let mut st = self.sh.state.lock().unwrap();
        self.sh.seek_locked(&mut st, t);
    }

    pub fn position(&self) -> f64 {
        self.sh.state.lock().unwrap().pos
    }

    pub fn is_playing(&self) -> bool {
        self.sh.state.lock().unwrap().playing
    }

    /// 1.0 = normal speed.
    pub fn set_speed(&self, s: f64) {
        self.sh.state.lock().unwrap().speed = s.clamp(0.1, 4.0);
    }

    pub fn set_loop(&self, r: Option<(f64, f64)>) {
        self.sh.state.lock().unwrap().loop_range = r.filter(|(a, b)| b > a);
    }

    pub fn set_metronome(&self, on: bool) {
        self.sh.state.lock().unwrap().metronome = on;
    }

    /// Four metronome clicks before playback starts.
    pub fn set_count_in(&self, on: bool) {
        self.sh.state.lock().unwrap().count_in = on;
    }

    pub fn set_track_mute(&self, t: usize, v: bool) {
        if let Some(x) = self.sh.state.lock().unwrap().mute.get_mut(t) { *x = v; }
    }

    pub fn set_track_solo(&self, t: usize, v: bool) {
        if let Some(x) = self.sh.state.lock().unwrap().solo.get_mut(t) { *x = v; }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.sh.state.lock().unwrap().quit = true;
        self.sh.cv.notify_all();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.sh.synth.all_sounds_off();
    }
}

fn run(sh: Arc<Shared>) {
    let mut st = sh.state.lock().unwrap();
    loop {
        if st.quit {
            return;
        }
        if !st.playing {
            st = sh.cv.wait(st).unwrap();
            continue;
        }
        let now = Instant::now();
        let dt = now.duration_since(st.last).as_secs_f64() * st.speed;
        st.last = now;
        if let Some((t, q, n)) = st.counting {
            let t = t + dt;
            let ev = |kind| crate::seq::Event { t: 0.0, ch: crate::seq::METRONOME_CH, track: METRONOME, kind };
            let mut n = n;
            while n < COUNT_IN && t >= n as f64 * q {
                let (k, v) = if n == 0 { (76, 110) } else { (77, 85) };
                sh.synth.send(&ev(EvKind::NoteOff(76)));
                sh.synth.send(&ev(EvKind::NoteOff(77)));
                sh.synth.send(&ev(EvKind::NoteOn(k, v)));
                n += 1;
            }
            st.counting = (t < COUNT_IN as f64 * q).then_some((t, q, n));
            drop(st);
            std::thread::sleep(Duration::from_millis(1));
            st = sh.state.lock().unwrap();
            continue;
        }
        st.pos += dt;
        if let Some((a, b)) = st.loop_range {
            if st.pos >= b {
                sh.seek_locked(&mut st, a);
            }
        }
        let sched = st.sched.clone();
        while let Some(e) = sched.events.get(st.next) {
            if e.t > st.pos {
                break;
            }
            match e.kind {
                EvKind::NoteOn(..) => {
                    if st.audible(e.track) {
                        sh.synth.send(e);
                    }
                }
                _ => sh.synth.send(e),
            }
            st.next += 1;
        }
        if st.pos >= sched.length && st.loop_range.is_none() {
            st.playing = false;
            sh.synth.all_notes_off();
            continue;
        }
        drop(st);
        std::thread::sleep(Duration::from_millis(1));
        st = sh.state.lock().unwrap();
    }
}
