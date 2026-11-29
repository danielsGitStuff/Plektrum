//! Turns a `Song` into a time-sorted list of synth events (the "schedule").
use gp_core::*;

/// Pitch-wheel range in semitones (set on every channel).
pub const BEND_RANGE: u8 = 24;
pub const METRONOME: u16 = u16::MAX;
pub const METRONOME_CH: u8 = 63;
const Q: f64 = QUARTER as f64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EvKind {
    NoteOn(u8, u8),
    NoteOff(u8),
    Program(u8, u8),
    Cc(u8, u8),
    Bend(u16),
    Setup { drum: bool },
}

impl EvKind {
    fn rank(&self) -> u8 {
        match self {
            EvKind::NoteOff(_) => 0,
            EvKind::Setup { .. } => 1,
            EvKind::Program(..) => 2,
            EvKind::Cc(..) => 3,
            EvKind::Bend(_) => 4,
            EvKind::NoteOn(..) => 5,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// Seconds from song start.
    pub t: f64,
    pub ch: u8,
    /// Track index, or `METRONOME`.
    pub track: u16,
    pub kind: EvKind,
}

#[derive(Clone, Debug)]
pub struct PlayedMeasure {
    /// Index into `song.measure_headers`.
    pub header: usize,
    pub start: f64,
    pub end: f64,
    /// Seconds per quarter note here (average over the bar).
    pub quarter: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Schedule {
    pub events: Vec<Event>,
    pub measures: Vec<PlayedMeasure>,
    pub length: f64,
    pub tracks: usize,
}

impl Schedule {
    /// (played-measure index, fraction 0..1 inside it) at time `t`.
    pub fn position(&self, t: f64) -> Option<(usize, f64)> {
        let i = self.measures.partition_point(|m| m.end <= t);
        let m = self.measures.get(i)?;
        Some((i, ((t - m.start) / (m.end - m.start).max(1e-9)).clamp(0.0, 1.0)))
    }

    /// Start time of the first time measure `header` is played.
    pub fn time_of_measure(&self, header: usize) -> Option<f64> {
        self.measures.iter().find(|m| m.header == header).map(|m| m.start)
    }
}

/// Main and effect (pitch-bend) channel for a track.
pub fn track_channels(track: usize) -> (u8, u8) {
    let main = ((track * 2) % 62) as u8;
    (main, main + 1)
}

/// Expand repeats and alternate endings into the order measures are played.
pub fn playback_order(hs: &[MeasureHeader]) -> Vec<usize> {
    let mut order = Vec::new();
    let mut left = std::collections::HashMap::new();
    let (mut i, mut start, mut pass, mut jumped) = (0usize, 0usize, 1u32, false);
    while i < hs.len() && order.len() < 100_000 {
        let h = &hs[i];
        if h.repeat_open {
            if !jumped {
                start = i;
                pass = 1;
            }
            jumped = false;
        }
        if h.repeat_alternative != 0 && pass <= 8 && h.repeat_alternative & (1 << (pass - 1)) == 0 {
            i += 1;
            continue;
        }
        order.push(i);
        if h.repeat_close > 0 {
            let l = left.entry(i).or_insert(h.repeat_close);
            if *l > 0 {
                *l -= 1;
                pass += 1;
                i = start;
                jumped = true;
                continue;
            }
            left.remove(&i);
        }
        i += 1;
    }
    order
}

fn swing(rel: u32, feel: TripletFeel) -> f64 {
    let unit = match feel {
        TripletFeel::None => return rel as f64,
        TripletFeel::Eighth => QUARTER,
        TripletFeel::Sixteenth => QUARTER / 2,
    };
    let pos = (rel % unit) as f64;
    let (u, half) = (unit as f64, unit as f64 / 2.0);
    let base = (rel - rel % unit) as f64;
    base + if pos <= half { pos * (2.0 / 3.0) * u / half } else { u * 2.0 / 3.0 + (pos - half) * u / 3.0 / half }
}

/// FluidR3's distorted guitars are far louder than its drum kit; rebalance.
const MELODIC_VOL_TRIM: f64 = 0.8;
const DRUM_VEL_BOOST: f64 = 1.3;

pub fn trim_vol(v: u8, percussion: bool) -> u8 {
    if percussion { v } else { (v as f64 * MELODIC_VOL_TRIM).round() as u8 }
}

fn mix_cc(v: i32) -> u8 {
    (v * 8 - 1).clamp(0, 127) as u8
}

fn dur_ticks(value: u8) -> f64 {
    4.0 * Q / value.max(1) as f64
}

/// One sounding note, in play ticks.
#[derive(Clone, Default)]
struct Ni {
    start: f64,
    end: f64,
    key: i32,
    vel: f64,
    bend: Option<Bend>,
    tremolo_bar: Option<Bend>,
    vibrato: bool,
    slide: bool,
    slide_to: Option<i32>,
    slide_in: i32,
    slide_out: i32,
}

impl Ni {
    fn has_pitch_fx(&self) -> bool {
        self.bend.is_some() || self.tremolo_bar.is_some() || self.vibrato || self.slide_to.is_some()
            || self.slide_in != 0 || self.slide_out != 0
    }

    fn cents(&self, frac: f64) -> f64 {
        let dur = self.end - self.start;
        let mut c = 0.0;
        if let Some(b) = &self.bend {
            c += b.cents_at(frac);
        }
        if let Some(b) = &self.tremolo_bar {
            c += b.cents_at(frac);
        }
        if self.slide_in != 0 {
            let p = (Q / 4.0 / dur).min(1.0);
            if frac < p {
                c += self.slide_in as f64 * 100.0 * (1.0 - frac / p);
            }
        }
        if self.slide_out != 0 && frac > 0.5 {
            c += self.slide_out as f64 * 100.0 * (frac - 0.5) / 0.5;
        }
        if let Some(st) = self.slide_to {
            if frac > 0.75 {
                c += st as f64 * 100.0 * (frac - 0.75) / 0.25;
            }
        }
        if self.vibrato {
            c += 30.0 * (std::f64::consts::TAU * frac * dur / (Q / 2.0)).sin();
        }
        c
    }
}

fn bend_value(cents: f64) -> u16 {
    (8192.0 + cents / (BEND_RANGE as f64 * 100.0) * 8192.0).round().clamp(0.0, 16383.0) as u16
}

fn natural_harmonic(fret: i32) -> i32 {
    match fret {
        12 | 24 => 12,
        7 | 19 => 19,
        5 => 24,
        4 | 9 | 16 => 28,
        3 => 31,
        _ => 12,
    }
}

struct Raw {
    tick: f64,
    ch: u8,
    track: u16,
    kind: EvKind,
}

pub fn build(song: &Song) -> Schedule {
    let hs = &song.measure_headers;
    let order = playback_order(hs);
    let mut played = Vec::with_capacity(order.len());
    let mut t = 0.0;
    for &h in &order {
        played.push((h, t));
        t += hs[h].length() as f64;
    }
    let total = t;
    let mut raw: Vec<Raw> = Vec::new();
    let mut tempos: Vec<(f64, f64)> = vec![(0.0, song.tempo.max(1) as f64)];

    // Channel setup.
    for (ti, tr) in song.tracks.iter().enumerate() {
        let (a, b) = track_channels(ti);
        let c = &tr.channel;
        for ch in [a, b] {
            let mut ev = |kind| raw.push(Raw { tick: 0.0, ch, track: ti as u16, kind });
            ev(EvKind::Setup { drum: tr.percussion });
            ev(EvKind::Program(if tr.percussion { 128 } else { c.bank }, c.instrument.clamp(0, 127) as u8));
            for (cc, v) in [(7, trim_vol(c.volume, tr.percussion)), (10, c.balance), (93, c.chorus), (91, c.reverb), (95, c.phaser), (92, c.tremolo), (11, 127)] {
                ev(EvKind::Cc(cc, v));
            }
            ev(EvKind::Bend(8192));
        }
    }
    raw.push(Raw { tick: 0.0, ch: METRONOME_CH, track: METRONOME, kind: EvKind::Setup { drum: true } });
    raw.push(Raw { tick: 0.0, ch: METRONOME_CH, track: METRONOME, kind: EvKind::Program(128, 0) });

    // Metronome.
    for &(h, ms) in &played {
        let ts = hs[h].time_signature;
        let step = dur_ticks(ts.denominator);
        for i in 0..ts.numerator {
            let tk = ms + i as f64 * step;
            let (k, v) = if i == 0 { (76, 110) } else { (77, 85) };
            raw.push(Raw { tick: tk, ch: METRONOME_CH, track: METRONOME, kind: EvKind::NoteOn(k, v) });
            raw.push(Raw { tick: tk + Q / 16.0, ch: METRONOME_CH, track: METRONOME, kind: EvKind::NoteOff(k) });
        }
    }

    let ntracks = song.tracks.len();
    for (ti, tr) in song.tracks.iter().enumerate() {
        let (main, fx) = track_channels(ti);
        let mut nis: Vec<Ni> = Vec::new();
        let mut last: [Option<usize>; 8] = [None; 8];
        let mut hammer_from: [bool; 8] = [false; 8];
        let key_of = |string: u8, fret: i32| -> i32 {
            if tr.percussion {
                fret
            } else {
                tr.string_tuning(string).unwrap_or(40) + fret + tr.capo
            }
        };
        for &(h, ms) in &played {
            let Some(measure) = tr.measures.get(h) else { continue };
            let hdr = &hs[h];
            for voice in &measure.voices {
                for b in &voice.beats {
                    // Empty beats sound nothing but may carry a tempo or instrument change.
                    let rel = b.start.saturating_sub(hdr.start);
                    let dur = b.duration.ticks();
                    let bs = ms + swing(rel, hdr.triplet_feel);
                    let be = ms + swing(rel + dur, hdr.triplet_feel);

                    if let Some(mc) = &b.mix_change {
                        if let Some(tp) = mc.tempo {
                            tempos.push((bs, tp.value.max(1) as f64));
                        }
                        let targets: Vec<usize> = if mc.volume.is_some_and(|v| v.all_tracks) { (0..ntracks).collect() } else { vec![ti] };
                        for &tt in &targets {
                            let (a, bb) = track_channels(tt);
                            for ch in [a, bb] {
                                let mut ev = |kind| raw.push(Raw { tick: bs, ch, track: tt as u16, kind });
                                if let Some(p) = mc.instrument {
                                    let t2 = &song.tracks[tt];
                                    ev(EvKind::Program(if t2.percussion { 128 } else { t2.channel.bank }, p.clamp(0, 127) as u8));
                                }
                                for (cc, v) in [(7, mc.volume), (10, mc.balance), (93, mc.chorus), (91, mc.reverb), (95, mc.phaser), (92, mc.tremolo)] {
                                    if let Some(v) = v {
                                        let mut val = mix_cc(v.value);
                                        if cc == 7 { val = trim_vol(val, song.tracks[tt].percussion); }
                                        ev(EvKind::Cc(cc, val));
                                    }
                                }
                            }
                        }
                    }
                    if b.status != BeatStatus::Normal || b.notes.is_empty() {
                        continue;
                    }
                    if b.effect.fade_in {
                        let steps = 16;
                        for i in 0..=steps {
                            let tk = bs + (be - bs) * i as f64 / steps as f64;
                            for ch in [main, fx] {
                                raw.push(Raw { tick: tk, ch, track: ti as u16, kind: EvKind::Cc(11, (127 * i / steps) as u8) });
                            }
                        }
                    }

                    // Stroke order: down = low strings (high numbers) first.
                    // The whole strum lasts half the stored value: a GP "quarter" brush is an eighth (as alphaTab plays it).
                    let mut idx: Vec<usize> = (0..b.notes.len()).collect();
                    let stroke = b.effect.stroke;
                    let step = if stroke.direction != StrokeDirection::None {
                        (dur_ticks(stroke.value) / 2.0 / b.notes.len() as f64).min((be - bs) / 2.0 / b.notes.len() as f64)
                    } else {
                        0.0
                    };
                    match stroke.direction {
                        StrokeDirection::Down => idx.sort_by_key(|&i| std::cmp::Reverse(b.notes[i].string)),
                        StrokeDirection::Up => idx.sort_by_key(|&i| b.notes[i].string),
                        StrokeDirection::None => {}
                    }

                    for (rank, &ni) in idx.iter().enumerate() {
                        let n = &b.notes[ni];
                        let s = (n.string as usize).min(7);
                        let e = &n.effect;
                        let mut start = bs + rank as f64 * step;
                        let mut end = be;
                        if n.duration_percent > 0.0 && n.duration_percent < 1.0 {
                            end = start + (be - start) * n.duration_percent;
                        }

                        if n.kind == NoteType::Tie {
                            if let Some(li) = last[s] {
                                nis[li].end = nis[li].end.max(end);
                            }
                            continue;
                        }
                        let mut key = key_of(n.string, n.fret);
                        if let Some(hm) = e.harmonic {
                            key += match hm {
                                Harmonic::Natural => natural_harmonic(n.fret) - n.fret,
                                Harmonic::Artificial { semitones } => semitones,
                                Harmonic::Tapped { fret } => fret - n.fret + 12,
                                Harmonic::Pinch => 19,
                                Harmonic::Semi => 12,
                            };
                        }

                        // Grace note.
                        if let Some(g) = e.grace {
                            let gd = dur_ticks(g.duration);
                            let gs = if g.on_beat { start } else { start - gd };
                            if g.on_beat {
                                start += gd;
                            }
                            let gend = if g.dead { gs + gd / 2.0 } else { gs + gd };
                            nis.push(Ni { start: gs.max(0.0), end: gend, key: key_of(n.string, g.fret), vel: g.velocity as f64, ..Default::default() });
                        }

                        let mut vel = n.velocity as f64;
                        if e.ghost { vel *= 0.6; }
                        if e.accentuated { vel += 16.0; }
                        if e.heavy_accentuated { vel += 32.0; }
                        if e.palm_mute { vel *= 0.85; end = start + (end - start) * 0.6; }
                        if e.staccato { end = start + (end - start) * 0.5; }
                        if n.kind == NoteType::Dead { vel *= 0.6; end = end.min(start + Q / 8.0); }
                        if hammer_from[s] { vel *= 0.75; }

                        // A new note on a string stops whatever rang there.
                        if !tr.percussion {
                            if let Some(li) = last[s] {
                                let p = &mut nis[li];
                                if p.end > start { p.end = start; }
                                if p.slide {
                                    p.slide_to = Some(key - p.key);
                                    if p.slide_to == Some(0) { p.slide_to = None; }
                                }
                            }
                        }
                        if e.let_ring || tr.settings.auto_let_ring { end = f64::INFINITY; }

                        let mut base = Ni {
                            start, end, key, vel,
                            bend: e.bend.clone(),
                            tremolo_bar: b.effect.tremolo_bar.clone(),
                            vibrato: e.vibrato || b.effect.vibrato,
                            ..Default::default()
                        };
                        for sl in &e.slides {
                            match sl {
                                SlideType::Shift | SlideType::Legato => base.slide = true,
                                SlideType::OutDown => base.slide_out = -5,
                                SlideType::OutUp => base.slide_out = 5,
                                SlideType::IntoFromBelow => base.slide_in = -3,
                                SlideType::IntoFromAbove => base.slide_in = 3,
                                SlideType::None => {}
                            }
                        }
                        hammer_from[s] = e.hammer || e.slides.contains(&SlideType::Legato);

                        let sub = if let Some(tl) = e.trill {
                            Some((dur_ticks(tl.period), Some(key_of(n.string, tl.fret))))
                        } else {
                            e.tremolo_picking.map(|v| (dur_ticks(v), None))
                        };
                        if let (Some((st, alt)), true) = (sub, end.is_finite()) {
                            let mut tk = start;
                            let mut i = 0;
                            while tk < end - 1.0 {
                                let k = if i % 2 == 1 { alt.unwrap_or(key) } else { key };
                                let v = if alt.is_some() && i > 0 { vel * 0.8 } else { vel };
                                nis.push(Ni { start: tk, end: (tk + st).min(end), key: k, vel: v, ..base.clone() });
                                tk += st;
                                i += 1;
                            }
                        } else {
                            nis.push(base);
                        }
                        last[s] = Some(nis.len() - 1);
                    }
                }
            }
        }

        let vel_scale = if tr.percussion { DRUM_VEL_BOOST } else { 1.0 };
        for n in nis {
            let n = Ni { vel: n.vel * vel_scale, ..n };
            let end = if n.end.is_finite() { n.end } else { total };
            let end = end.max(n.start + 1.0);
            let key = n.key.clamp(0, 127) as u8;
            let vel = n.vel.round().clamp(1.0, 127.0) as u8;
            let ch = if n.has_pitch_fx() && !tr.percussion { fx } else { main };
            let track = ti as u16;
            if ch == fx {
                let len = end - n.start;
                let steps = ((len / 30.0).ceil() as usize).clamp(2, 400);
                for i in 0..steps {
                    let f = i as f64 / steps as f64;
                    raw.push(Raw { tick: n.start + f * len, ch, track, kind: EvKind::Bend(bend_value(n.cents(f))) });
                }
                raw.push(Raw { tick: end, ch, track, kind: EvKind::Bend(8192) });
            }
            raw.push(Raw { tick: n.start, ch, track, kind: EvKind::NoteOn(key, vel) });
            raw.push(Raw { tick: end, ch, track, kind: EvKind::NoteOff(key) });
        }
    }

    // Tempo map: ticks -> seconds.
    tempos.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut segs: Vec<(f64, f64, f64)> = Vec::new(); // (tick, sec, bpm)
    for (tk, bpm) in tempos {
        match segs.last() {
            Some(&(t0, s0, b0)) => {
                let sec = s0 + (tk - t0) / Q * 60.0 / b0;
                if (tk - t0).abs() < 1e-9 {
                    segs.last_mut().unwrap().2 = bpm;
                } else {
                    segs.push((tk, sec, bpm));
                }
            }
            None => segs.push((tk, 0.0, bpm)),
        }
    }
    let to_sec = |tk: f64| {
        let i = segs.partition_point(|s| s.0 <= tk).max(1) - 1;
        let (t0, s0, b0) = segs[i];
        s0 + (tk - t0) / Q * 60.0 / b0
    };

    let mut events: Vec<Event> = raw.into_iter().map(|r| Event { t: to_sec(r.tick), ch: r.ch, track: r.track, kind: r.kind }).collect();
    events.sort_by(|a, b| a.t.total_cmp(&b.t).then(a.kind.rank().cmp(&b.kind.rank())));
    let measures = played
        .iter()
        .map(|&(h, tk)| PlayedMeasure {
            header: h,
            start: to_sec(tk),
            end: to_sec(tk + hs[h].length() as f64),
            quarter: (to_sec(tk + hs[h].length() as f64) - to_sec(tk)) * Q / hs[h].length().max(1) as f64,
        })
        .collect();
    Schedule { events, measures, length: to_sec(total), tracks: ntracks }
}
