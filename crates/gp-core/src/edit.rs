//! Editing operations on a `Song`, addressed by an edit cursor.
//! Every operation leaves `Song::compute_starts` to the caller.
use crate::model::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    pub track: usize,
    pub measure: usize,
    pub voice: usize,
    pub beat: usize,
    /// 1 = highest string.
    pub string: u8,
}

/// Instrument settings for creating or changing a track.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackSpec {
    pub name: String,
    pub percussion: bool,
    /// MIDI note per string, highest string first.
    pub tuning: Vec<i32>,
    pub capo: i32,
    pub frets: i32,
    /// GM program (drum kit number for percussion).
    pub program: i32,
    pub color: Color,
    pub twelve_string: bool,
}

/// One undo step: the part of the song an edit can change. Note and beat
/// edits keep only the touched bars, so hundreds of steps stay small.
#[derive(Debug, Clone)]
pub enum Snapshot {
    /// The whole song (track and bar-structure changes).
    Song(Box<Song>),
    /// Bars `first..first + headers.len()` of one track, with their headers.
    Bars { track: usize, first: usize, headers: Vec<MeasureHeader>, measures: Vec<Measure> },
}

impl Snapshot {
    /// Bars `first..=last` of `track`, clamped to the song.
    pub fn bars(song: &Song, track: usize, first: usize, last: usize) -> Snapshot {
        let end = (last + 1).min(song.measure_headers.len());
        let first = first.min(end);
        let measures = song.tracks.get(track).map_or_else(Vec::new, |t| t.measures.get(first..end).unwrap_or_default().to_vec());
        Snapshot::Bars { track, first, headers: song.measure_headers[first..end].to_vec(), measures }
    }

    /// Put the saved state back into `song`; returns what it replaced (for redo).
    pub fn restore(self, song: &mut Song) -> Snapshot {
        match self {
            Snapshot::Song(s) => Snapshot::Song(Box::new(std::mem::replace(song, *s))),
            Snapshot::Bars { track, first, headers, measures } => {
                let (nh, nm) = (headers.len(), measures.len());
                let fits = first + nh <= song.measure_headers.len()
                    && song.tracks.get(track).is_some_and(|t| first + nm <= t.measures.len());
                if !fits {
                    return Snapshot::Bars { track, first, headers, measures };
                }
                let headers = song.measure_headers.splice(first..first + nh, headers).collect();
                let measures = song.tracks[track].measures.splice(first..first + nm, measures).collect();
                song.compute_starts();
                Snapshot::Bars { track, first, headers, measures }
            }
        }
    }

    pub fn is_song(&self) -> bool {
        matches!(self, Snapshot::Song(_))
    }
}

const DURATIONS: [u8; 7] = [1, 2, 4, 8, 16, 32, 64];

fn rest(value: u8) -> Beat {
    Beat { status: BeatStatus::Rest, duration: Duration { value, ..Default::default() }, ..Default::default() }
}

impl Song {
    /// Beats of the cursor's voice, creating the voice and one rest beat if needed.
    pub fn beats_mut(&mut self, c: Cursor) -> Option<&mut Vec<Beat>> {
        let m = self.tracks.get_mut(c.track)?.measures.get_mut(c.measure)?;
        while m.voices.len() <= c.voice {
            m.voices.push(Voice::default());
        }
        let beats = &mut m.voices[c.voice].beats;
        beats.retain(|b| b.status != BeatStatus::Empty);
        if beats.is_empty() {
            beats.push(rest(4));
        }
        Some(beats)
    }

    /// The cursor's voice, without its empty placeholder beats.
    fn voice(&self, c: Cursor) -> impl Iterator<Item = &Beat> {
        let v = self.tracks.get(c.track).and_then(|t| t.measures.get(c.measure)).and_then(|m| m.voices.get(c.voice));
        v.into_iter().flat_map(|v| &v.beats).filter(|b| b.status != BeatStatus::Empty)
    }

    pub fn beat_count(&self, c: Cursor) -> usize {
        self.voice(c).count()
    }

    pub fn beat_at(&self, c: Cursor) -> Option<&Beat> {
        self.voice(c).nth(c.beat)
    }

    /// Ticks used by the cursor's voice in its measure.
    pub fn voice_ticks(&self, c: Cursor) -> u32 {
        self.voice(c).map(|b| b.duration.ticks()).sum()
    }

    fn beat_mut(&mut self, c: Cursor) -> Option<&mut Beat> {
        let beats = self.beats_mut(c)?;
        let i = c.beat.min(beats.len() - 1);
        beats.get_mut(i)
    }

    /// Put `fret` on the cursor's string (keeps effects of an existing note).
    pub fn set_fret(&mut self, c: Cursor, fret: i32) {
        let Some(b) = self.beat_mut(c) else { return };
        b.status = BeatStatus::Normal;
        match b.notes.iter_mut().find(|n| n.string == c.string) {
            Some(n) => {
                n.fret = fret;
                n.kind = NoteType::Normal;
            }
            None => {
                b.notes.push(Note { string: c.string, fret, velocity: VELOCITY_DEFAULT, duration_percent: 1.0, ..Default::default() });
                b.notes.sort_by_key(|n| n.string);
            }
        }
    }

    /// Dead (muted) note on the cursor's string: toggles an existing note,
    /// or adds a dead note if the string is empty.
    fn toggle_dead(&mut self, c: Cursor) {
        if self.note_at(c).is_none() {
            self.set_fret(c, 0);
            if let Some(n) = self.beat_mut(c).and_then(|b| b.notes.iter_mut().find(|n| n.string == c.string)) {
                n.kind = NoteType::Dead;
            }
            return;
        }
        if let Some(n) = self.beat_mut(c).and_then(|b| b.notes.iter_mut().find(|n| n.string == c.string)) {
            n.kind = if n.kind == NoteType::Dead { NoteType::Normal } else { NoteType::Dead };
        }
    }

    fn note_mut(&mut self, c: Cursor) -> Option<&mut Note> {
        self.beat_mut(c)?.notes.iter_mut().find(|n| n.string == c.string)
    }

    /// Fret of the previous note on the same string (for ties).
    fn previous_fret(&self, c: Cursor) -> Option<i32> {
        let t = self.tracks.get(c.track)?;
        let mut beats: Vec<&Beat> = Vec::new();
        for m in &t.measures[..=c.measure.min(t.measures.len().saturating_sub(1))] {
            if let Some(v) = m.voices.get(c.voice) {
                beats.extend(v.beats.iter().filter(|b| b.status != BeatStatus::Empty));
            }
        }
        let before = beats.len() - (self.beat_count(c) - c.beat);
        beats[..before].iter().rev().find_map(|b| b.notes.iter().find(|n| n.string == c.string).map(|n| n.fret))
    }

    /// Tie the note to the previous one on its string (or untie).
    fn toggle_tie(&mut self, c: Cursor) {
        let prev = self.previous_fret(c);
        match self.note_at(c).map(|n| n.kind) {
            Some(NoteType::Tie) => {
                if let Some(n) = self.note_mut(c) {
                    n.kind = NoteType::Normal;
                }
            }
            Some(_) | None => {
                let Some(f) = prev else { return };
                self.set_fret(c, f);
                if let Some(n) = self.note_mut(c) {
                    n.kind = NoteType::Tie;
                }
            }
        }
    }

    /// Tie every string that sounded on the previous beat.
    pub fn tie_beat(&mut self, c: Cursor) {
        let n = self.tracks.get(c.track).map_or(0, |t| t.strings.len()) as u8;
        for s in 1..=n {
            let cs = Cursor { string: s, ..c };
            if self.previous_fret(cs).is_some() && self.note_at(cs).map_or(true, |n| n.kind != NoteType::Tie) {
                self.toggle_tie(cs);
            }
        }
    }

    /// Change pitch by `semitones` on the same string.
    pub fn transpose_note(&mut self, c: Cursor, semitones: i32) {
        if let Some(n) = self.note_mut(c) {
            let f = n.fret + semitones;
            if (0..=99).contains(&f) {
                n.fret = f;
            }
        }
    }

    /// Move the note to the neighbouring string (`dir` = -1 up / +1 down) keeping its pitch.
    /// Returns the new cursor on success.
    pub fn shift_string(&mut self, c: Cursor, dir: i32) -> Option<Cursor> {
        let t = self.tracks.get(c.track)?;
        let to = (c.string as i32 + dir).try_into().ok().filter(|&s: &u8| s >= 1)?;
        let (from_tune, to_tune) = (t.string_tuning(c.string)?, t.string_tuning(to)?);
        let n = self.note_at(c)?;
        let fret = n.fret + from_tune - to_tune;
        let target = Cursor { string: to, ..c };
        if !(0..=99).contains(&fret) || self.note_at(target).is_some() {
            return None;
        }
        let b = self.beat_mut(c)?;
        let n = b.notes.iter_mut().find(|n| n.string == c.string)?;
        n.string = to;
        n.fret = fret;
        b.notes.sort_by_key(|n| n.string);
        Some(target)
    }

    fn toggle_pick_stroke(&mut self, c: Cursor, dir: StrokeDirection) {
        if let Some(b) = self.beat_mut(c) {
            b.effect.pick_stroke = if b.effect.pick_stroke == dir { StrokeDirection::None } else { dir };
        }
    }

    pub fn note_at(&self, c: Cursor) -> Option<&Note> {
        self.beat_at(c)?.notes.iter().find(|n| n.string == c.string)
    }

    pub fn delete_note(&mut self, c: Cursor) {
        let Some(b) = self.beat_mut(c) else { return };
        b.notes.retain(|n| n.string != c.string);
        if b.notes.is_empty() {
            b.status = BeatStatus::Rest;
        }
    }

    /// Double (`longer`) or halve the beat's duration.
    pub fn change_duration(&mut self, c: Cursor, longer: bool) {
        let Some(b) = self.beat_mut(c) else { return };
        let i = DURATIONS.iter().position(|&d| d == b.duration.value).unwrap_or(2);
        let j = if longer { i.saturating_sub(1) } else { (i + 1).min(DURATIONS.len() - 1) };
        b.duration.value = DURATIONS[j];
    }

    pub fn set_duration(&mut self, c: Cursor, value: u8) {
        if DURATIONS.contains(&value) {
            if let Some(b) = self.beat_mut(c) {
                b.duration.value = value;
            }
        }
    }

    /// Toggle one slide type on the note (shift and legato exclude each other).
    fn toggle_slide(&mut self, c: Cursor, kind: SlideType) {
        if let Some(n) = self.note_mut(c) {
            let sl = &mut n.effect.slides;
            if sl.contains(&kind) {
                sl.retain(|s| *s != kind);
            } else {
                if matches!(kind, SlideType::Shift | SlideType::Legato) {
                    sl.retain(|s| !matches!(s, SlideType::Shift | SlideType::Legato));
                }
                sl.push(kind);
            }
        }
    }

    /// Toggle a harmonic of the given kind (natural or artificial).
    fn toggle_harmonic(&mut self, c: Cursor, kind: Harmonic) {
        if let Some(n) = self.note_mut(c) {
            let same = n.effect.harmonic.is_some_and(|h| std::mem::discriminant(&h) == std::mem::discriminant(&kind));
            n.effect.harmonic = if same { None } else { Some(kind) };
        }
    }

    /// Dynamic 1 (ppp) … 8 (fff) for the note on the cursor's string, or all notes of the beat.
    pub fn set_dynamic(&mut self, c: Cursor, level: i32) {
        let v = unpack_velocity(level.clamp(1, 8));
        let Some(b) = self.beat_mut(c) else { return };
        let on_string = b.notes.iter().any(|n| n.string == c.string);
        for n in b.notes.iter_mut().filter(|n| !on_string || n.string == c.string) {
            n.velocity = v;
        }
    }

    /// Instrument change (GM program) at the beat; `None` removes it, and the mix-table entry with it once empty.
    pub fn set_instrument_change(&mut self, c: Cursor, program: Option<i32>) {
        let Some(b) = self.beat_mut(c) else { return };
        let mc = b.mix_change.get_or_insert_with(Default::default);
        mc.instrument = program.map(|p| p.clamp(0, 127));
        let empty = [mc.volume, mc.balance, mc.chorus, mc.reverb, mc.phaser, mc.tremolo, mc.tempo].iter().all(Option::is_none);
        if mc.instrument.is_none() && mc.wah.is_none() && empty {
            b.mix_change = None;
        }
    }

    /// Section marker on bar `m`; `None` or an empty title removes it. A new marker is red, like in GP.
    pub fn set_marker(&mut self, m: usize, title: Option<String>) {
        let Some(h) = self.measure_headers.get_mut(m) else { return };
        h.marker = match title.filter(|t| !t.is_empty()) {
            Some(title) => Some(Marker { title, color: h.marker.as_ref().map_or(Color { r: 255, g: 0, b: 0 }, |mk| mk.color) }),
            None => None,
        };
    }

    /// Free text at the beat; an empty one removes it.
    pub fn set_beat_text(&mut self, c: Cursor, text: String) {
        if let Some(b) = self.beat_mut(c) {
            b.text = Some(text).filter(|t| !t.is_empty());
        }
    }

    fn toggle_slap(&mut self, c: Cursor, kind: SlapEffect) {
        if let Some(b) = self.beat_mut(c) {
            b.effect.slap = if b.effect.slap == kind { SlapEffect::None } else { kind };
        }
    }

    /// Strum (arpeggio) down/up across the beat's notes.
    fn toggle_stroke(&mut self, c: Cursor, dir: StrokeDirection) {
        if let Some(b) = self.beat_mut(c) {
            b.effect.stroke = if b.effect.stroke.direction == dir { Stroke::default() } else { Stroke { direction: dir, value: 16 } };
        }
    }

    /// Triplet feel: none → eighths → sixteenths → none.
    pub fn cycle_triplet_feel(&mut self, m: usize) {
        if let Some(h) = self.measure_headers.get_mut(m) {
            h.triplet_feel = match h.triplet_feel {
                TripletFeel::None => TripletFeel::Eighth,
                TripletFeel::Eighth => TripletFeel::Sixteenth,
                TripletFeel::Sixteenth => TripletFeel::None,
            };
        }
    }

    /// Insert a rest with the current beat's duration before the cursor.
    pub fn insert_beat(&mut self, c: Cursor) {
        let Some(beats) = self.beats_mut(c) else { return };
        let i = c.beat.min(beats.len());
        let mut d = beats.get(i).or(beats.last()).map(|b| b.duration).unwrap_or_default();
        d.tuplet = Tuplet::default();
        beats.insert(i, Beat { status: BeatStatus::Rest, duration: d, ..Default::default() });
    }

    /// Append a rest after the last beat (used when moving right past the end).
    pub fn append_beat(&mut self, c: Cursor) {
        let Some(beats) = self.beats_mut(c) else { return };
        let mut d = beats.last().map(|b| b.duration).unwrap_or_default();
        d.tuplet = Tuplet::default();
        beats.push(Beat { status: BeatStatus::Rest, duration: d, ..Default::default() });
    }

    pub fn delete_beat(&mut self, c: Cursor) {
        let Some(beats) = self.beats_mut(c) else { return };
        if c.beat < beats.len() {
            beats.remove(c.beat);
        }
        if beats.is_empty() {
            beats.push(rest(4));
        }
    }

    /// Insert an empty bar at `index` (same time signature/key as its neighbour).
    pub fn insert_measure(&mut self, index: usize) {
        let index = index.min(self.measure_headers.len());
        let tmpl = self.measure_headers.get(index.min(self.measure_headers.len().saturating_sub(1)));
        let h = MeasureHeader {
            time_signature: tmpl.map(|h| h.time_signature).unwrap_or_default(),
            key: tmpl.map_or(0, |h| h.key),
            key_minor: tmpl.is_some_and(|h| h.key_minor),
            triplet_feel: tmpl.map_or(TripletFeel::None, |h| h.triplet_feel),
            ..Default::default()
        };
        let whole = rest_filling(h.length());
        self.measure_headers.insert(index, h);
        self.shift_bar_refs(index, true);
        for t in &mut self.tracks {
            t.measures.insert(index.min(t.measures.len()), Measure { voices: vec![Voice { beats: whole.clone() }], ..Default::default() });
        }
    }

    pub fn delete_measure(&mut self, index: usize) {
        if self.measure_headers.len() <= 1 || index >= self.measure_headers.len() {
            return;
        }
        self.measure_headers.remove(index);
        self.shift_bar_refs(index, false);
        for t in &mut self.tracks {
            if index < t.measures.len() {
                t.measures.remove(index);
            }
        }
    }
}

impl Song {
    /// Keep bar numbers stored outside the bars (directions, lyrics) pointing
    /// at the same music after bar `at` was inserted or deleted. A direction
    /// on a deleted bar is dropped; lyrics starting there start on the next bar.
    fn shift_bar_refs(&mut self, at: usize, inserted: bool) {
        for slot in self.directions.slots_mut() {
            *slot = match *slot {
                Some(m) if inserted && m >= at => Some(m + 1),
                Some(m) if !inserted && m == at => None,
                Some(m) if !inserted && m > at => Some(m - 1),
                other => other,
            };
        }
        let at = at as i32;
        for l in &mut self.lyrics.lines {
            if inserted && l.start_measure >= at {
                l.start_measure += 1;
            } else if !inserted && l.start_measure > at {
                l.start_measure -= 1;
            }
        }
    }
}

impl Song {
    /// First free pair of MIDI channels (skipping the drum channel 9), ignoring track `except`.
    fn free_channel(&self, except: Option<usize>) -> u8 {
        let used: Vec<u8> = self.tracks.iter().enumerate().filter(|(k, _)| Some(*k) != except)
            .flat_map(|(_, t)| [t.channel.channel, t.channel.effect_channel]).collect();
        (0..64u8).step_by(2).find(|c| c % 16 != 8 && !used.contains(c) && !used.contains(&(c + 1))).unwrap_or(0)
    }

    /// A new song: 120 BPM, four empty 4/4 bars, one track from `track`.
    pub fn blank(track: &TrackSpec) -> Song {
        let mut s = Song { tempo: 120, master_volume: 100, ..Default::default() };
        for _ in 0..4 {
            s.insert_measure(0);
        }
        s.add_track(track);
        s.compute_starts();
        s
    }

    /// Add a track built from `spec`; returns its index.
    pub fn add_track(&mut self, spec: &TrackSpec) -> usize {
        let ch = self.free_channel(None);
        self.tracks.push(Track {
            visible: true,
            port: 1,
            channel: MidiChannel { channel: ch, effect_channel: ch + 1, volume: 103, balance: 63, ..Default::default() },
            settings: TrackSettings { tablature: true, notation: true, ..Default::default() },
            ..Default::default()
        });
        let i = self.tracks.len() - 1;
        self.apply_track_spec(i, spec);
        i
    }

    /// Does the track contain any notes?
    pub fn track_has_notes(&self, i: usize) -> bool {
        self.bars_with_notes(i).iter().any(|&b| b)
    }

    /// Apply instrument settings to a track. If the string count or the
    /// drum/pitched kind changes, the old notes cannot be kept and every bar
    /// is replaced by rests (the UI asks first).
    pub fn apply_track_spec(&mut self, i: usize, spec: &TrackSpec) {
        let headers: Vec<u32> = self.measure_headers.iter().map(|h| h.length()).collect();
        let free = self.free_channel(Some(i));
        let Some(t) = self.tracks.get_mut(i) else { return };
        let incompatible = t.strings.len() != spec.tuning.len() || t.percussion != spec.percussion || t.measures.len() != headers.len();
        t.name = spec.name.chars().take(40).collect();
        t.percussion = spec.percussion;
        t.strings = spec.tuning.iter().enumerate().map(|(k, &n)| GuitarString { number: k as u8 + 1, tuning: n }).collect();
        t.capo = spec.capo;
        t.fret_count = spec.frets;
        t.color = spec.color;
        t.twelve_string = spec.twelve_string;
        // Instrument changes in the track that went back to the old program now go to the new one.
        if t.percussion == spec.percussion && t.channel.instrument != spec.program {
            let old = Some(t.channel.instrument);
            for mc in t.measures.iter_mut().flat_map(|m| &mut m.voices).flat_map(|v| &mut v.beats).filter_map(|b| b.mix_change.as_mut()) {
                if mc.instrument == old { mc.instrument = Some(spec.program); }
            }
        }
        t.channel.instrument = spec.program;
        if spec.percussion {
            t.channel.channel = 9;
            t.channel.effect_channel = 9;
        } else if t.channel.is_percussion() {
            t.channel.channel = free;
            t.channel.effect_channel = free + 1;
        }
        if incompatible {
            let breaks: Vec<LineBreak> = t.measures.iter().map(|m| m.line_break).collect();
            t.measures = headers.iter().enumerate()
                .map(|(k, &len)| Measure { voices: vec![Voice { beats: rest_filling(len) }], line_break: breaks.get(k).copied().unwrap_or_default() })
                .collect();
        }
    }

    /// Remove a track (the last remaining track is kept).
    pub fn remove_track(&mut self, i: usize) {
        if self.tracks.len() > 1 && i < self.tracks.len() {
            self.tracks.remove(i);
            match self.lyrics.track {
                Some(l) if l == i => self.lyrics.track = None,
                Some(l) if l > i => self.lyrics.track = Some(l - 1),
                _ => {}
            }
        }
    }

    /// Swap a track with its neighbour (`dir` = -1 up / +1 down); returns the new index.
    pub fn move_track(&mut self, i: usize, dir: i32) -> Option<usize> {
        let j = usize::try_from(i as i64 + dir as i64).ok().filter(|&j| j < self.tracks.len())?;
        if i >= self.tracks.len() {
            return None;
        }
        self.tracks.swap(i, j);
        self.lyrics.track = self.lyrics.track.map(|l| if l == i { j } else if l == j { i } else { l });
        Some(j)
    }

    pub fn rename_track(&mut self, i: usize, name: &str) {
        if let Some(t) = self.tracks.get_mut(i) {
            t.name = name.chars().take(40).collect();
        }
    }

    /// Per measure: does this track play anything there?
    pub fn bars_with_notes(&self, track: usize) -> Vec<bool> {
        self.tracks.get(track).map_or_else(Vec::new, |t| {
            t.measures.iter().map(|m| m.voices.iter().any(|v| v.beats.iter().any(|b| !b.notes.is_empty()))).collect()
        })
    }
}

/// Rests that exactly fill `ticks` (largest first).
fn rest_filling(mut ticks: u32) -> Vec<Beat> {
    let mut out = Vec::new();
    for &v in &DURATIONS {
        let t = QUARTER * 4 / v as u32;
        while ticks >= t {
            out.push(rest(v));
            ticks -= t;
        }
    }
    if out.is_empty() {
        out.push(rest(4));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Song {
        let mut s = Song { tempo: 120, ..Default::default() };
        s.tracks.push(Track {
            strings: (1..=6).map(|n| GuitarString { number: n, tuning: [64, 59, 55, 50, 45, 40][n as usize - 1] }).collect(),
            ..Default::default()
        });
        s.insert_measure(0);
        s.compute_starts();
        s
    }

    #[test]
    fn blank_song_saves_and_loads() {
        let spec = TrackSpec { name: "Guitar".into(), percussion: false, tuning: vec![64, 59, 55, 50, 45, 40], capo: 0, frets: 24, program: 27, color: Color::default(), twelve_string: false };
        let s = Song::blank(&spec);
        assert_eq!((s.measure_headers.len(), s.tracks.len(), s.tracks[0].measures.len()), (4, 1, 4));
        let path = std::env::temp_dir().join(format!("plektrum-blank-{}.gp5", std::process::id()));
        crate::save_gp5(&s, &path).unwrap();
        let back = crate::load(path.to_str().unwrap()).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!((back.measure_headers.len(), back.tracks[0].strings.len(), back.tempo), (4, 6, 120));
    }

    #[test]
    fn enter_and_delete_notes() {
        let mut s = song();
        let c = Cursor { string: 2, ..Default::default() };
        assert_eq!(s.beat_count(c), 1); // whole rest
        s.set_fret(c, 5);
        s.set_fret(Cursor { string: 1, ..c }, 3);
        let b = s.beat_at(c).unwrap();
        assert_eq!(b.status, BeatStatus::Normal);
        assert_eq!(b.notes.iter().map(|n| (n.string, n.fret)).collect::<Vec<_>>(), vec![(1, 3), (2, 5)]);
        s.toggle_dead(Cursor { string: 3, ..c });
        assert_eq!(s.note_at(Cursor { string: 3, ..c }).unwrap().kind, NoteType::Dead);
        s.toggle_dead(Cursor { string: 3, ..c });
        assert_eq!(s.note_at(Cursor { string: 3, ..c }).unwrap().kind, NoteType::Normal);
        s.delete_note(Cursor { string: 3, ..c });
        s.set_dynamic(c, 3);
        assert_eq!(s.note_at(c).unwrap().velocity, unpack_velocity(3));
        s.toggle_slide(c, SlideType::Shift);
        s.toggle_slide(c, SlideType::Legato);
        assert_eq!(s.note_at(c).unwrap().effect.slides, vec![SlideType::Legato]);
        s.toggle_harmonic(c, Harmonic::Natural);
        s.toggle_harmonic(c, Harmonic::Artificial { semitones: 12 });
        assert!(matches!(s.note_at(c).unwrap().effect.harmonic, Some(Harmonic::Artificial { .. })));
        s.toggle_flag(c, "grace");
        assert_eq!(s.note_at(c).unwrap().effect.grace.unwrap().fret, 3);
        s.cycle_triplet_feel(0);
        assert_eq!(s.measure_headers[0].triplet_feel, TripletFeel::Eighth);
        s.toggle_flag(c, "ghost");
        assert!(s.note_at(c).unwrap().effect.ghost);
        s.transpose_note(c, 2);
        assert_eq!(s.note_at(c).unwrap().fret, 7);
        // String 2 (B, 59) fret 7 -> string 3 (G, 55) fret 11.
        let moved = s.shift_string(c, 1).unwrap();
        assert_eq!((moved.string, s.note_at(moved).unwrap().fret), (3, 11));
        s.shift_string(moved, -1).unwrap();
        s.delete_note(c);
        s.delete_note(Cursor { string: 1, ..c });
        assert_eq!(s.beat_at(c).unwrap().status, BeatStatus::Rest);
    }

    #[test]
    fn durations_and_beats() {
        let mut s = song();
        let c = Cursor { string: 1, ..Default::default() };
        s.change_duration(c, false);
        s.change_duration(c, false);
        assert_eq!(s.beat_at(c).unwrap().duration.value, 4);
        s.set_fret(c, 3);
        s.append_beat(c);
        s.toggle_tie(Cursor { beat: 1, ..c });
        let tied = s.note_at(Cursor { beat: 1, ..c }).unwrap();
        assert_eq!((tied.kind, tied.fret), (NoteType::Tie, 3));
        s.toggle_flag(c, "dotted");
        assert_eq!(s.voice_ticks(c), QUARTER * 5 / 2);
        s.insert_beat(c);
        assert_eq!(s.beat_count(c), 3);
        s.delete_beat(c);
        assert_eq!(s.beat_count(c), 2);
        s.insert_measure(1);
        assert_eq!(s.measure_headers.len(), 2);
        s.delete_measure(0);
        assert_eq!(s.tracks[0].measures.len(), 1);
        let mut spec = TrackSpec { name: "Bass".into(), percussion: false, tuning: vec![43, 38, 33, 28], capo: 0, frets: 24, program: 33, color: Color::default(), twelve_string: false };
        let t = s.add_track(&spec);
        assert_eq!((t, s.tracks[t].measures.len(), s.tracks[t].channel.channel), (1, 1, 0 + 2));
        s.rename_track(t, "Lead");
        s.compute_starts();
        assert_eq!(s.bars_with_notes(t), vec![false]);
        s.remove_track(0);
        assert_eq!((s.tracks.len(), s.tracks[0].name.as_str()), (1, "Lead"));
        // Changing the string count clears the notes; same count keeps them.
        let bass = s.add_track(&spec);
        s.set_fret(Cursor { track: bass, string: 4, ..Default::default() }, 3);
        assert!(s.track_has_notes(bass));
        s.tracks[bass].measures[0].voices[0].beats[0].mix_change = Some(MixTableChange { instrument: Some(33), ..Default::default() });
        spec.tuning = vec![43, 38, 33, 26];
        spec.program = 34;
        s.apply_track_spec(bass, &spec);
        assert!(s.track_has_notes(bass));
        assert_eq!(s.tracks[bass].measures[0].voices[0].beats[0].mix_change.as_ref().unwrap().instrument, Some(34));
        let c0 = Cursor { track: bass, ..Default::default() };
        s.set_instrument_change(c0, None);
        assert!(s.tracks[bass].measures[0].voices[0].beats[0].mix_change.is_none());
        s.set_instrument_change(c0, Some(19));
        s.set_marker(0, Some("Intro".into()));
        assert_eq!(s.measure_headers[0].marker.as_ref().unwrap().title, "Intro");
        s.set_marker(0, Some(String::new()));
        assert!(s.measure_headers[0].marker.is_none());
        s.set_marker(0, Some("Verse".into()));
        assert_eq!(s.tracks[bass].measures[0].voices[0].beats[0].mix_change.as_ref().unwrap().instrument, Some(19));
        spec.tuning.push(23);
        s.apply_track_spec(bass, &spec);
        assert!(!s.track_has_notes(bass));
        assert_eq!(s.tracks[bass].strings.len(), 5);
        s.remove_track(bass);
        spec.name = "Second".into();
        s.add_track(&spec);
        assert_eq!(s.move_track(1, -1), Some(0));
        assert_eq!(s.tracks[0].name.as_str(), "Second");
        assert_eq!(s.move_track(0, -1), None);
        // Round-trips through the writer.
        let c1 = Cursor::default();
        s.set_beat_text(c1, "let ring".into());
        s.compute_starts();
        let back = crate::read_gp(&crate::io::gp5_write::write(&s)).unwrap();
        assert_eq!(back.measure_headers.len(), 1);
        assert_eq!(back.measure_headers[0].marker.as_ref().unwrap().title, "Verse");
        assert_eq!(back.tracks[0].measures[0].voices[0].beats[0].text.as_deref(), Some("let ring"));
        s.set_beat_text(c1, String::new());
        assert!(s.tracks[0].measures[0].voices[0].beats[0].text.is_none());
    }
}

// ---------------------------------------------------------------------------
// Range selection and palette flags
// ---------------------------------------------------------------------------

/// What a palette flag belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagLevel {
    Note,
    Beat,
    Bar,
}

/// One on/off button of the edit palette.
pub struct Flag {
    pub key: &'static str,
    pub level: FlagLevel,
    /// Is it set at a position? (`None`: no note there.)
    get: fn(&Song, Cursor) -> Option<bool>,
    toggle: fn(&mut Song, Cursor),
}

const NOTE: FlagLevel = FlagLevel::Note;
const BEAT: FlagLevel = FlagLevel::Beat;
const BAR: FlagLevel = FlagLevel::Bar;

const fn row(key: &'static str, level: FlagLevel, get: fn(&Song, Cursor) -> Option<bool>, toggle: fn(&mut Song, Cursor)) -> Flag {
    Flag { key, level, get, toggle }
}

/// Every on/off flag the palette shows: where it lives, how to read and flip it.
pub const PALETTE_FLAGS: &[Flag] = &[
    row("dotted", BEAT, |s, c| s.beat_at(c).map(|b| b.duration.dotted), |s, c| if let Some(b) = s.beat_mut(c) { b.duration.dotted ^= true }),
    row("triplet", BEAT, |s, c| s.beat_at(c).map(|b| b.duration.tuplet.enters == 3), |s, c| if let Some(b) = s.beat_mut(c) {
        b.duration.tuplet = if b.duration.tuplet.enters == 3 { Tuplet::default() } else { Tuplet { enters: 3, times: 2 } };
    }),
    row("rest", BEAT, |s, c| s.beat_at(c).map(|b| b.status == BeatStatus::Rest), |s, c| if let Some(b) = s.beat_mut(c) {
        if b.status == BeatStatus::Rest {
            b.status = BeatStatus::Normal;
        } else {
            b.status = BeatStatus::Rest;
            b.notes.clear();
        }
    }),
    // Tremolo-bar dip of one tone (a curve editor comes later).
    row("tremoloBar", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.tremolo_bar.is_some()), |s, c| if let Some(b) = s.beat_mut(c) {
        let p = |position, cents| BendPoint { position, cents, vibrato: false };
        let dip = Bend { kind: BendType::Dip, value: -200, points: vec![p(0, 0), p(30, -200), p(60, 0)] };
        b.effect.tremolo_bar = if b.effect.tremolo_bar.is_some() { None } else { Some(dip) };
    }),
    row("tap", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.slap == SlapEffect::Tapping), |s, c| s.toggle_slap(c, SlapEffect::Tapping)),
    row("slap", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.slap == SlapEffect::Slapping), |s, c| s.toggle_slap(c, SlapEffect::Slapping)),
    row("pop", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.slap == SlapEffect::Popping), |s, c| s.toggle_slap(c, SlapEffect::Popping)),
    row("strokeDown", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.stroke.direction == StrokeDirection::Down), |s, c| s.toggle_stroke(c, StrokeDirection::Down)),
    row("strokeUp", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.stroke.direction == StrokeDirection::Up), |s, c| s.toggle_stroke(c, StrokeDirection::Up)),
    row("rasgueado", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.rasgueado), |s, c| if let Some(b) = s.beat_mut(c) { b.effect.rasgueado ^= true }),
    row("fadeIn", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.fade_in), |s, c| if let Some(b) = s.beat_mut(c) { b.effect.fade_in ^= true }),
    row("pickDown", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.pick_stroke == StrokeDirection::Down), |s, c| s.toggle_pick_stroke(c, StrokeDirection::Down)),
    row("pickUp", BEAT, |s, c| s.beat_at(c).map(|b| b.effect.pick_stroke == StrokeDirection::Up), |s, c| s.toggle_pick_stroke(c, StrokeDirection::Up)),
    row("dead", NOTE, |s, c| s.note_at(c).map(|n| n.kind == NoteType::Dead), |s, c| s.toggle_dead(c)),
    row("tie", NOTE, |s, c| s.note_at(c).map(|n| n.kind == NoteType::Tie), |s, c| s.toggle_tie(c)),
    row("ghost", NOTE, |s, c| s.note_at(c).map(|n| n.effect.ghost), |s, c| if let Some(n) = s.note_mut(c) { n.effect.ghost ^= true }),
    row("accent", NOTE, |s, c| s.note_at(c).map(|n| n.effect.accentuated), |s, c| if let Some(n) = s.note_mut(c) { n.effect.accentuated ^= true }),
    row("heavyAccent", NOTE, |s, c| s.note_at(c).map(|n| n.effect.heavy_accentuated), |s, c| if let Some(n) = s.note_mut(c) { n.effect.heavy_accentuated ^= true }),
    row("staccato", NOTE, |s, c| s.note_at(c).map(|n| n.effect.staccato), |s, c| if let Some(n) = s.note_mut(c) { n.effect.staccato ^= true }),
    // Grace note two frets below, 32nd (a grace editor comes later).
    row("grace", NOTE, |s, c| s.note_at(c).map(|n| n.effect.grace.is_some()), |s, c| if let Some(n) = s.note_mut(c) {
        let g = Grace { fret: (n.fret - 2).max(0), velocity: n.velocity, duration: 32, ..Default::default() };
        n.effect.grace = if n.effect.grace.is_some() { None } else { Some(g) };
    }),
    row("hammer", NOTE, |s, c| s.note_at(c).map(|n| n.effect.hammer), |s, c| if let Some(n) = s.note_mut(c) { n.effect.hammer ^= true }),
    row("letRing", NOTE, |s, c| s.note_at(c).map(|n| n.effect.let_ring), |s, c| if let Some(n) = s.note_mut(c) { n.effect.let_ring ^= true }),
    row("palmMute", NOTE, |s, c| s.note_at(c).map(|n| n.effect.palm_mute), |s, c| if let Some(n) = s.note_mut(c) { n.effect.palm_mute ^= true }),
    row("vibrato", NOTE, |s, c| s.note_at(c).map(|n| n.effect.vibrato), |s, c| if let Some(n) = s.note_mut(c) { n.effect.vibrato ^= true }),
    // Plain full-tone bend (a bend editor comes later).
    row("bend", NOTE, |s, c| s.note_at(c).map(|n| n.effect.bend.is_some()), |s, c| if let Some(n) = s.note_mut(c) {
        let p = |position, cents| BendPoint { position, cents, vibrato: false };
        let full = Bend { kind: BendType::Bend, value: 200, points: vec![p(0, 0), p(15, 200), p(60, 200)] };
        n.effect.bend = if n.effect.bend.is_some() { None } else { Some(full) };
    }),
    row("naturalHarmonic", NOTE, |s, c| s.note_at(c).map(|n| matches!(n.effect.harmonic, Some(Harmonic::Natural))), |s, c| s.toggle_harmonic(c, Harmonic::Natural)),
    row("artificialHarmonic", NOTE, |s, c| s.note_at(c).map(|n| matches!(n.effect.harmonic, Some(Harmonic::Artificial { .. }))), |s, c| s.toggle_harmonic(c, Harmonic::Artificial { semitones: 12 })),
    row("slideShift", NOTE, |s, c| s.note_at(c).map(|n| n.effect.slides.contains(&SlideType::Shift)), |s, c| s.toggle_slide(c, SlideType::Shift)),
    row("slideLegato", NOTE, |s, c| s.note_at(c).map(|n| n.effect.slides.contains(&SlideType::Legato)), |s, c| s.toggle_slide(c, SlideType::Legato)),
    row("slideOutDown", NOTE, |s, c| s.note_at(c).map(|n| n.effect.slides.contains(&SlideType::OutDown)), |s, c| s.toggle_slide(c, SlideType::OutDown)),
    row("slideOutUp", NOTE, |s, c| s.note_at(c).map(|n| n.effect.slides.contains(&SlideType::OutUp)), |s, c| s.toggle_slide(c, SlideType::OutUp)),
    row("slideInBelow", NOTE, |s, c| s.note_at(c).map(|n| n.effect.slides.contains(&SlideType::IntoFromBelow)), |s, c| s.toggle_slide(c, SlideType::IntoFromBelow)),
    row("slideInAbove", NOTE, |s, c| s.note_at(c).map(|n| n.effect.slides.contains(&SlideType::IntoFromAbove)), |s, c| s.toggle_slide(c, SlideType::IntoFromAbove)),
    // Trill with the note two frets up, sixteenths.
    row("trill", NOTE, |s, c| s.note_at(c).map(|n| n.effect.trill.is_some()), |s, c| if let Some(n) = s.note_mut(c) {
        n.effect.trill = if n.effect.trill.is_some() { None } else { Some(Trill { fret: n.fret + 2, period: 16 }) };
    }),
    row("tremoloPicking", NOTE, |s, c| s.note_at(c).map(|n| n.effect.tremolo_picking.is_some()), |s, c| if let Some(n) = s.note_mut(c) {
        n.effect.tremolo_picking = if n.effect.tremolo_picking.is_some() { None } else { Some(16) };
    }),
    row("repeatOpen", BAR, |s, c| s.measure_headers.get(c.measure).map(|h| h.repeat_open), |s, c| if let Some(h) = s.measure_headers.get_mut(c.measure) { h.repeat_open ^= true }),
    // Repeat end: off ↔ play twice (the count is edited in a dialog later).
    row("repeatClose", BAR, |s, c| s.measure_headers.get(c.measure).map(|h| h.repeat_close > 0), |s, c| if let Some(h) = s.measure_headers.get_mut(c.measure) {
        h.repeat_close = if h.repeat_close > 0 { 0 } else { 1 };
    }),
    row("doubleBar", BAR, |s, c| s.measure_headers.get(c.measure).map(|h| h.double_bar), |s, c| if let Some(h) = s.measure_headers.get_mut(c.measure) { h.double_bar ^= true }),
];

fn flag(key: &str) -> Option<&'static Flag> {
    PALETTE_FLAGS.iter().find(|f| f.key == key)
}

pub fn flag_level(key: &str) -> Option<FlagLevel> {
    flag(key).map(|f| f.level)
}

impl Song {
    /// State of a palette flag at a position (`None`: not applicable, e.g. no note there).
    pub fn palette_flag(&self, c: Cursor, key: &str) -> Option<bool> {
        self.beat_at(c)?;
        (flag(key)?.get)(self, c)
    }

    /// Flip a palette flag at one position.
    pub fn toggle_flag(&mut self, c: Cursor, key: &str) {
        if let Some(f) = flag(key) {
            (f.toggle)(self, c);
        }
    }
}

impl Song {
    /// Beats from `a` to `b` (either order), one cursor per beat, same track/voice as `b`.
    pub fn beats_between(&self, a: Cursor, b: Cursor) -> Vec<Cursor> {
        let (lo, hi) = if (a.measure, a.beat) <= (b.measure, b.beat) { (a, b) } else { (b, a) };
        let mut out = Vec::new();
        for m in lo.measure..=hi.measure.min(self.measure_headers.len().saturating_sub(1)) {
            let base = Cursor { measure: m, beat: 0, ..b };
            let n = self.beat_count(base).max(1);
            let first = if m == lo.measure { lo.beat } else { 0 };
            let last = if m == hi.measure { hi.beat.min(n - 1) } else { n - 1 };
            for k in first..=last {
                out.push(Cursor { beat: k, ..base });
            }
        }
        out
    }

    /// One cursor per existing note in the given beats.
    pub fn notes_in(&self, beats: &[Cursor]) -> Vec<Cursor> {
        beats.iter().flat_map(|&c| {
            self.beat_at(c).map(|b| b.notes.iter().map(|n| Cursor { string: n.string, ..c }).collect::<Vec<_>>()).unwrap_or_default()
        }).collect()
    }

    /// Toggle a flag over many positions like an editor would: if all of them
    /// have it, remove it everywhere; otherwise add it where it is missing.
    pub fn toggle_flag_all(&mut self, targets: &[Cursor], key: &str) {
        let mut targets = targets.to_vec();
        if flag_level(key) == Some(FlagLevel::Bar) {
            targets.dedup_by_key(|c| c.measure);
        }
        let targets = &targets;
        let states: Vec<bool> = targets.iter().map(|&c| self.palette_flag(c, key).unwrap_or(false)).collect();
        let all = !states.is_empty() && states.iter().all(|&s| s);
        for (&c, &s) in targets.iter().zip(&states) {
            if s == all {
                self.toggle_flag(c, key);
            }
        }
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn range_toggle_and_flags() {
        let mut s = Song { tempo: 120, ..Default::default() };
        s.tracks.push(Track { strings: (1..=6).map(|n| GuitarString { number: n, tuning: 40 }).collect(), ..Default::default() });
        s.insert_measure(0);
        s.insert_measure(1);
        let c0 = Cursor { string: 1, ..Default::default() };
        for m in 0..2 {
            let c = Cursor { measure: m, ..c0 };
            s.change_duration(c, false);
            s.change_duration(c, false); // quarter
            s.set_fret(c, 1);
            s.append_beat(c);
            s.set_fret(Cursor { beat: 1, ..c }, 2);
        }
        s.compute_starts();
        let beats = s.beats_between(Cursor { measure: 0, beat: 1, ..c0 }, Cursor { measure: 1, beat: 0, ..c0 });
        assert_eq!(beats.iter().map(|c| (c.measure, c.beat)).collect::<Vec<_>>(), vec![(0, 1), (1, 0)]);
        let notes = s.notes_in(&beats);
        assert_eq!(notes.len(), 2);
        // Mixed → set everywhere; all set → clear everywhere.
        s.toggle_flag(notes[0], "ghost");
        s.toggle_flag_all(&notes, "ghost");
        assert!(notes.iter().all(|&c| s.palette_flag(c, "ghost") == Some(true)));
        s.toggle_flag_all(&notes, "ghost");
        assert!(notes.iter().all(|&c| s.palette_flag(c, "ghost") == Some(false)));
        // Bar flags work per measure.
        let mut two = beats.clone();
        two.insert(0, Cursor { beat: 0, ..beats[0] }); // two beats in bar 1
        s.toggle_flag_all(&two, "repeatOpen");
        assert!(s.measure_headers[0].repeat_open && s.measure_headers[1].repeat_open);
    }

    #[test]
    fn bar_edits_move_directions_and_lyrics() {
        let mut s = Song::default();
        s.tracks.push(Track::default());
        for m in 0..4 {
            s.insert_measure(m);
        }
        s.directions.coda = Some(3);
        s.directions.segno = Some(1);
        s.lyrics.lines.push(LyricLine { start_measure: 2, text: "la".into() });
        s.delete_measure(1);
        assert_eq!((s.directions.coda, s.directions.segno, s.lyrics.lines[0].start_measure), (Some(2), None, 1));
        s.insert_measure(0);
        assert_eq!((s.directions.coda, s.lyrics.lines[0].start_measure), (Some(3), 2));
    }

    #[test]
    fn bar_snapshot_undo_redo() {
        let mut s = Song { tempo: 120, ..Default::default() };
        s.tracks.push(Track { strings: (1..=6).map(|n| GuitarString { number: n, tuning: 40 }).collect(), ..Default::default() });
        for m in 0..3 {
            s.insert_measure(m);
        }
        s.compute_starts();
        let c = Cursor { measure: 1, string: 1, ..Default::default() };
        let snap = Snapshot::bars(&s, 0, 1, 1);
        s.set_fret(c, 7);
        s.toggle_flag(Cursor { measure: 1, ..c }, "repeatOpen");
        s.compute_starts();
        let redo = snap.restore(&mut s);
        assert!(s.note_at(c).is_none() && !s.measure_headers[1].repeat_open);
        redo.restore(&mut s);
        assert_eq!(s.note_at(c).map(|n| n.fret), Some(7));
        assert!(s.measure_headers[1].repeat_open);
    }
}
