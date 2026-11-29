//! Writer for Guitar Pro 5 (.gp5, version 5.10). Mirrors `gp.rs`; data the
//! model does not keep is written as neutral defaults.
use crate::model::*;

pub const VERSION: &str = "FICHIER GUITAR PRO v5.10";

pub fn write(song: &Song) -> Vec<u8> {
    let mut w = W(Vec::with_capacity(64 * 1024));
    w.song(song);
    w.0
}

struct W(Vec<u8>);

/// Windows-1252 bytes; characters it cannot hold become '?' (one byte each,
/// so length limits never cut a character in half).
fn enc(s: &str) -> Vec<u8> {
    s.chars().map(|c| match encoding_rs::WINDOWS_1252.encode(c.encode_utf8(&mut [0; 4])) {
        (b, _, false) if b.len() == 1 => b[0],
        _ => b'?',
    }).collect()
}

impl W {
    fn u8(&mut self, v: u8) { self.0.push(v); }
    fn i8(&mut self, v: i8) { self.0.push(v as u8); }
    fn bool(&mut self, v: bool) { self.0.push(v as u8); }
    fn i16(&mut self, v: i16) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn i32(&mut self, v: i32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn f64(&mut self, v: f64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn zeros(&mut self, n: usize) { self.0.extend(std::iter::repeat_n(0, n)); }

    fn byte_size_string(&mut self, s: &str, size: usize) {
        let mut b = enc(s);
        b.truncate(size.min(255));
        self.u8(b.len() as u8);
        let n = b.len();
        self.0.extend_from_slice(&b);
        self.zeros(size - n);
    }
    fn int_byte_size_string(&mut self, s: &str) {
        let mut b = enc(s);
        b.truncate(255);
        self.i32(b.len() as i32 + 1);
        self.u8(b.len() as u8);
        self.0.extend_from_slice(&b);
    }
    fn int_size_string(&mut self, s: &str) {
        let b = enc(s);
        self.i32(b.len() as i32);
        self.0.extend_from_slice(&b);
    }
    fn color(&mut self, c: Color) {
        self.0.extend_from_slice(&[c.r, c.g, c.b, 0]);
    }

    fn song(&mut self, s: &Song) {
        self.byte_size_string(VERSION, 30);
        for f in [&s.title, &s.subtitle, &s.artist, &s.album, &s.words, &s.music, &s.copyright, &s.tab_author, &s.instructions] {
            self.int_byte_size_string(f);
        }
        self.i32(s.notice.len() as i32);
        for n in &s.notice {
            self.int_byte_size_string(n);
        }
        // Lyrics.
        self.i32(s.lyrics.track.map_or(0, |t| t as i32 + 1));
        for i in 0..5 {
            let l = s.lyrics.lines.get(i);
            self.i32(l.map_or(1, |l| l.start_measure + 1));
            self.int_size_string(l.map_or("", |l| &l.text));
        }
        // RSE master effect.
        self.i32(s.master_volume);
        self.i32(0);
        for i in 0..11 {
            self.i8(s.master_eq.get(i).copied().unwrap_or(0));
        }
        // Page setup.
        let p = &s.page_setup;
        self.i32(p.width);
        self.i32(p.height);
        for m in p.margins {
            self.i32(m);
        }
        self.i32(p.score_size_proportion);
        self.i16(p.header_footer_flags);
        for i in 0..10 {
            self.int_byte_size_string(p.templates.get(i).map_or("", |t| t));
        }
        self.int_byte_size_string(&s.tempo_name);
        self.i32(s.tempo);
        self.bool(s.hide_tempo);
        self.i8(s.key);
        self.i32(s.octave as i32);

        self.midi_channels(s);
        self.directions(&s.directions);
        self.i32(s.master_reverb);

        self.i32(s.measure_headers.len() as i32);
        self.i32(s.tracks.len() as i32);
        for (i, h) in s.measure_headers.iter().enumerate() {
            self.measure_header(i, h, i.checked_sub(1).map(|j| &s.measure_headers[j]));
        }
        for (i, t) in s.tracks.iter().enumerate() {
            self.track(i, t);
        }
        self.zeros(1);
        for m in 0..s.measure_headers.len() {
            for t in &s.tracks {
                self.measure(t, t.measures.get(m));
            }
        }
    }

    fn midi_channels(&mut self, s: &Song) {
        let mut table: Vec<Option<&MidiChannel>> = vec![None; 64];
        for t in &s.tracks {
            let slot = &mut table[t.channel.channel as usize % 64];
            if slot.is_none() {
                *slot = Some(&t.channel);
            }
        }
        let conv = |v: u8| ((v as i32 + 1) / 8) as i8;
        for (i, c) in table.iter().enumerate() {
            match c {
                Some(c) => {
                    self.i32(c.instrument);
                    for v in [c.volume, c.balance, c.chorus, c.reverb, c.phaser, c.tremolo] {
                        self.i8(conv(v));
                    }
                }
                None => {
                    self.i32(if i % 16 == 9 { 0 } else { 25 });
                    for v in [13, 8, 0, 0, 0, 0] {
                        self.i8(v);
                    }
                }
            }
            self.zeros(2);
        }
    }

    fn directions(&mut self, d: &Directions) {
        for v in d.clone().slots_mut() {
            self.i16(v.map_or(-1, |m| m as i16 + 1));
        }
    }

    fn measure_header(&mut self, i: usize, h: &MeasureHeader, prev: Option<&MeasureHeader>) {
        if i > 0 {
            self.zeros(1);
        }
        let (pts, pkey, pminor) = prev.map_or((None, 0, false), |p| (Some(p.time_signature), p.key, p.key_minor));
        let mut f = 0u8;
        if pts.map_or(true, |t| t.numerator != h.time_signature.numerator) { f |= 0x01; }
        if pts.map_or(true, |t| t.denominator != h.time_signature.denominator) { f |= 0x02; }
        if h.repeat_open { f |= 0x04; }
        if h.repeat_close > 0 { f |= 0x08; }
        if h.repeat_alternative != 0 { f |= 0x10; }
        if h.marker.is_some() { f |= 0x20; }
        if h.key != pkey || h.key_minor != pminor { f |= 0x40; }
        if h.double_bar { f |= 0x80; }
        self.u8(f);
        if f & 0x01 != 0 { self.i8(h.time_signature.numerator as i8); }
        if f & 0x02 != 0 { self.i8(h.time_signature.denominator as i8); }
        if f & 0x08 != 0 { self.i8((h.repeat_close + 1) as i8); }
        if let Some(m) = &h.marker {
            self.int_byte_size_string(&m.title);
            self.color(m.color);
        }
        if f & 0x10 != 0 { self.u8(h.repeat_alternative); }
        if f & 0x40 != 0 {
            self.i8(h.key);
            self.i8(h.key_minor as i8);
        }
        if f & 0x03 != 0 {
            self.0.extend_from_slice(&h.time_signature.beams);
        }
        if f & 0x10 == 0 {
            self.zeros(1);
        }
        self.u8(match h.triplet_feel {
            TripletFeel::None => 0,
            TripletFeel::Eighth => 1,
            TripletFeel::Sixteenth => 2,
        });
    }

    fn track(&mut self, i: usize, t: &Track) {
        if i == 0 {
            self.zeros(1);
        }
        let mut f = 0u8;
        for (on, bit) in [(t.percussion, 0x01), (t.twelve_string, 0x02), (t.banjo, 0x04), (t.visible, 0x08), (t.solo, 0x10), (t.mute, 0x20), (t.use_rse, 0x40), (t.indicate_tuning, 0x80)] {
            if on { f |= bit; }
        }
        self.u8(f);
        self.byte_size_string(&t.name, 40);
        self.i32(t.strings.len() as i32);
        for k in 0..7 {
            self.i32(t.strings.get(k).map_or(0, |s| s.tuning));
        }
        self.i32(t.port);
        self.i32(t.channel.channel as i32 + 1);
        self.i32(t.channel.effect_channel as i32 + 1);
        self.i32(t.fret_count);
        self.i32(t.capo);
        self.color(t.color);
        let s = &t.settings;
        let mut f2 = 0i16;
        for (on, bit) in [
            (s.tablature, 0x0001), (s.notation, 0x0002), (s.diagrams_below, 0x0004), (s.show_rhythm, 0x0008),
            (s.force_horizontal, 0x0010), (s.force_channels, 0x0020), (s.diagram_list, 0x0040),
            (s.diagrams_in_score, 0x0080), (s.auto_let_ring, 0x0200), (s.auto_brush, 0x0400), (s.extend_rhythmic, 0x0800),
        ] {
            if on { f2 |= bit; }
        }
        self.i16(f2);
        self.u8(t.rse.auto_accentuation);
        self.u8(t.channel.bank);
        self.u8(t.rse.humanize);
        self.zeros(24);
        self.i32(t.rse.instrument);
        self.i32(t.rse.unknown);
        self.i32(t.rse.sound_bank);
        self.i32(t.rse.effect_number);
        for k in 0..4 {
            self.i8(t.rse.equalizer.get(k).copied().unwrap_or(0));
        }
        self.int_byte_size_string(&t.rse.effect);
        self.int_byte_size_string(&t.rse.effect_category);
    }

    fn measure(&mut self, t: &Track, m: Option<&Measure>) {
        for vi in 0..2 {
            match m.and_then(|m| m.voices.get(vi)) {
                Some(v) => {
                    self.i32(v.beats.len() as i32);
                    for b in &v.beats {
                        self.beat(t, b);
                    }
                }
                None => {
                    // GP5 stores an absent voice as one empty beat.
                    self.i32(1);
                    self.beat(t, &Beat { status: BeatStatus::Empty, ..Default::default() });
                }
            }
        }
        self.u8(match m.map_or(LineBreak::None, |m| m.line_break) {
            LineBreak::None => 0,
            LineBreak::Break => 1,
            LineBreak::Protect => 2,
        });
    }

    fn beat(&mut self, t: &Track, b: &Beat) {
        let d = &b.duration;
        let mut f = 0u8;
        if d.dotted { f |= 0x01; }
        if b.chord.is_some() { f |= 0x02; }
        if b.text.is_some() { f |= 0x04; }
        let fx = beat_effect_flags(&b.effect);
        if fx != (0, 0) { f |= 0x08; }
        if b.mix_change.is_some() { f |= 0x10; }
        if d.tuplet.enters > 1 { f |= 0x20; }
        if b.status != BeatStatus::Normal { f |= 0x40; }
        self.u8(f);
        if f & 0x40 != 0 {
            self.u8(match b.status { BeatStatus::Empty => 0, BeatStatus::Normal => 1, BeatStatus::Rest => 2 });
        }
        self.i8(match d.value { 1 => -2, 2 => -1, 8 => 1, 16 => 2, 32 => 3, 64 => 4, _ => 0 });
        if f & 0x20 != 0 {
            self.i32(d.tuplet.enters as i32);
        }
        if let Some(c) = &b.chord {
            self.chord(c);
        }
        if let Some(tx) = &b.text {
            self.int_byte_size_string(tx);
        }
        if f & 0x08 != 0 {
            self.beat_effects(&b.effect, fx);
        }
        if let Some(mc) = &b.mix_change {
            self.mix_table_change(mc);
        }
        let mut sf = 0u8;
        for n in &b.notes {
            if (1..=7).contains(&n.string) {
                sf |= 1 << (7 - n.string);
            }
        }
        self.u8(sf);
        for s in &t.strings {
            if let Some(n) = b.notes.iter().find(|n| n.string == s.number) {
                self.note(n);
            }
        }
        let dp = &b.display;
        let mut f2 = 0i16;
        if dp.break_beam { f2 |= 0x0001; }
        if dp.beam_direction < 0 { f2 |= 0x0002; }
        if dp.force_beam { f2 |= 0x0004; }
        if dp.beam_direction > 0 { f2 |= 0x0008; }
        if dp.tuplet_bracket < 0 { f2 |= 0x0010; }
        if dp.tuplet_bracket > 0 { f2 |= 0x0020; }
        if dp.break_secondary != 0 { f2 |= 0x0800; }
        if dp.break_secondary_tuplet { f2 |= 0x1000; }
        if dp.force_bracket { f2 |= 0x2000; }
        self.i16(f2);
        if f2 & 0x0800 != 0 {
            self.u8(dp.break_secondary);
        }
    }

    fn chord(&mut self, c: &Chord) {
        self.bool(true);
        if let Some(raw) = &c.raw {
            self.0.extend_from_slice(raw);
            return;
        }
        self.zeros(16);
        self.byte_size_string(&c.name, 21);
        self.zeros(4);
        self.i32(c.first_fret);
        for k in 0..7 {
            self.i32(c.strings.get(k).copied().unwrap_or(-1));
        }
        self.zeros(32);
    }

    fn beat_effects(&mut self, e: &BeatEffect, (f1, f2): (u8, u8)) {
        self.u8(f1);
        self.u8(f2);
        if f1 & 0x20 != 0 {
            self.i8(match e.slap { SlapEffect::Tapping => 1, SlapEffect::Slapping => 2, SlapEffect::Popping => 3, SlapEffect::None => 0 });
        }
        if let Some(b) = &e.tremolo_bar {
            self.bend(b);
        }
        if f1 & 0x40 != 0 {
            let v = stroke_code(e.stroke.value);
            let (up, down) = match e.stroke.direction { StrokeDirection::Up => (v, 0), _ => (0, v) };
            self.i8(up);
            self.i8(down);
        }
        if f2 & 0x02 != 0 {
            self.i8(match e.pick_stroke { StrokeDirection::Up => 1, StrokeDirection::Down => 2, StrokeDirection::None => 0 });
        }
    }

    fn bend(&mut self, b: &Bend) {
        self.i8(bend_type_code(b.kind));
        self.i32(b.value / 2);
        self.i32(b.points.len() as i32);
        for p in &b.points {
            self.i32(p.position as i32);
            self.i32(p.cents / 2);
            self.bool(p.vibrato);
        }
    }

    fn mix_table_change(&mut self, m: &MixTableChange) {
        self.i8(m.instrument.map_or(-1, |i| i as i8));
        self.i32(m.rse_instrument);
        for _ in 0..3 {
            self.i32(-1);
        }
        let vals = [m.volume, m.balance, m.chorus, m.reverb, m.phaser, m.tremolo];
        for v in vals {
            self.i8(v.map_or(-1, |v| v.value as i8));
        }
        self.int_byte_size_string(&m.tempo_name);
        self.i32(m.tempo.map_or(-1, |t| t.value));
        for v in vals.iter().flatten() {
            self.i8(v.duration);
        }
        if let Some(t) = m.tempo {
            self.i8(t.duration);
            self.bool(m.hide_tempo);
        }
        let mut f = 0u8;
        for (i, v) in vals.iter().enumerate() {
            if v.is_some_and(|v| v.all_tracks) { f |= 1 << i; }
        }
        if m.use_rse { f |= 0x40; }
        self.u8(f);
        self.i8(m.wah.unwrap_or(-1));
        self.int_byte_size_string("");
        self.int_byte_size_string("");
    }

    fn note(&mut self, n: &Note) {
        let e = &n.effect;
        let nf = note_effect_flags(e);
        let mut f = 0x20u8;
        if n.duration_percent != 1.0 { f |= 0x01; }
        if e.heavy_accentuated { f |= 0x02; }
        if e.ghost { f |= 0x04; }
        if nf != (0, 0) { f |= 0x08; }
        if n.velocity != VELOCITY_DEFAULT { f |= 0x10; }
        if e.accentuated { f |= 0x40; }
        if n.left_finger != 0 || n.right_finger != 0 { f |= 0x80; }
        self.u8(f);
        self.u8(match n.kind { NoteType::Normal => 1, NoteType::Tie => 2, NoteType::Dead => 3 });
        if f & 0x10 != 0 {
            self.i8(pack_velocity(n.velocity));
        }
        self.i8(n.fret.clamp(0, 99) as i8);
        if f & 0x80 != 0 {
            self.i8(n.left_finger);
            self.i8(n.right_finger);
        }
        if f & 0x01 != 0 {
            self.f64(n.duration_percent);
        }
        self.u8(if n.swap_accidentals { 0x02 } else { 0 });
        if f & 0x08 != 0 {
            self.note_effects(e, nf);
        }
    }

    fn note_effects(&mut self, e: &NoteEffect, (f1, f2): (u8, u8)) {
        self.u8(f1);
        self.u8(f2);
        if let Some(b) = &e.bend {
            self.bend(b);
        }
        if let Some(g) = &e.grace {
            self.u8(g.fret.clamp(0, 255) as u8);
            self.u8(pack_velocity(g.velocity) as u8);
            self.i8(match g.transition { GraceTransition::None => 0, GraceTransition::Slide => 1, GraceTransition::Bend => 2, GraceTransition::Hammer => 3 });
            self.u8(match g.duration { 64 => 1, 32 => 2, _ => 3 });
            self.u8((g.dead as u8) | ((g.on_beat as u8) << 1));
        }
        if let Some(t) = e.tremolo_picking {
            self.i8(match t { 8 => 1, 32 => 3, _ => 2 });
        }
        if f2 & 0x08 != 0 {
            let mut s = 0u8;
            for sl in &e.slides {
                s |= match sl {
                    SlideType::Shift => 0x01,
                    SlideType::Legato => 0x02,
                    SlideType::OutDown => 0x04,
                    SlideType::OutUp => 0x08,
                    SlideType::IntoFromBelow => 0x10,
                    SlideType::IntoFromAbove => 0x20,
                    SlideType::None => 0,
                };
            }
            self.u8(s);
        }
        if let Some(h) = e.harmonic {
            match h {
                Harmonic::Natural => self.i8(1),
                Harmonic::Artificial { .. } => {
                    self.i8(2);
                    self.0.extend_from_slice(&[0, 0, 1]); // pitch, accidental, octave (not modelled)
                }
                Harmonic::Tapped { fret } => {
                    self.i8(3);
                    self.u8(fret.clamp(0, 255) as u8);
                }
                Harmonic::Pinch => self.i8(4),
                Harmonic::Semi => self.i8(5),
            }
        }
        if let Some(t) = e.trill {
            self.i8(t.fret as i8);
            self.i8(match t.period { 16 => 1, 64 => 3, _ => 2 });
        }
    }
}

fn beat_effect_flags(e: &BeatEffect) -> (u8, u8) {
    let mut f1 = 0u8;
    let mut f2 = 0u8;
    if e.vibrato { f1 |= 0x02; }
    if e.fade_in { f1 |= 0x10; }
    if e.slap != SlapEffect::None { f1 |= 0x20; }
    if e.stroke.direction != StrokeDirection::None { f1 |= 0x40; }
    if e.rasgueado { f2 |= 0x01; }
    if e.pick_stroke != StrokeDirection::None { f2 |= 0x02; }
    if e.tremolo_bar.is_some() { f2 |= 0x04; }
    (f1, f2)
}

fn note_effect_flags(e: &NoteEffect) -> (u8, u8) {
    let mut f1 = 0u8;
    let mut f2 = 0u8;
    if e.bend.is_some() { f1 |= 0x01; }
    if e.hammer { f1 |= 0x02; }
    if e.let_ring { f1 |= 0x08; }
    if e.grace.is_some() { f1 |= 0x10; }
    if e.staccato { f2 |= 0x01; }
    if e.palm_mute { f2 |= 0x02; }
    if e.tremolo_picking.is_some() { f2 |= 0x04; }
    if !e.slides.is_empty() { f2 |= 0x08; }
    if e.harmonic.is_some() { f2 |= 0x10; }
    if e.trill.is_some() { f2 |= 0x20; }
    if e.vibrato { f2 |= 0x40; }
    (f1, f2)
}

fn stroke_code(value: u8) -> i8 {
    match value { 128 => 1, 64 => 2, 32 => 3, 16 => 4, 8 => 5, 4 => 6, _ => 2 }
}

fn bend_type_code(k: BendType) -> i8 {
    use BendType::*;
    match k {
        None => 0, Bend => 1, BendRelease => 2, BendReleaseBend => 3, Prebend => 4, PrebendRelease => 5,
        Dip => 6, Dive => 7, ReleaseUp => 8, InvertedDip => 9, Return => 10, ReleaseDown => 11,
    }
}

fn pack_velocity(v: u8) -> i8 {
    ((v as i32 - VELOCITY_MIN as i32 + VELOCITY_STEP as i32 - 1) / VELOCITY_STEP as i32 + 1).clamp(1, 8) as i8
}

#[cfg(test)]
mod tests {
    #[test]
    fn text_outside_windows_1252_becomes_question_marks() {
        assert_eq!(super::enc("Grüße Гит €"), b"Gr\xfc\xdfe ??? \x80".to_vec());
    }
}
