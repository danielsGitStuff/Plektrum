//! Reader for Guitar Pro 3, 4 and 5 binary files (.gp3 .gp4 .gp5).

use crate::model::*;

#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("unexpected end of file at offset {0}")]
    Eof(usize),
    #[error("unsupported file version: {0:?}")]
    UnsupportedVersion(String),
    #[error("corrupt file at offset {offset}: {what}")]
    Corrupt { offset: usize, what: String },
}

type Result<T> = std::result::Result<T, ReadError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Ver(u8, u8);

pub fn read(data: &[u8]) -> Result<Song> {
    let mut r = Reader { d: data, p: 0, v: Ver(0, 0), gp3_harmonic: None };
    r.song()
}

struct Reader<'a> {
    d: &'a [u8],
    p: usize,
    v: Ver,
    /// GP3 stores harmonics per beat; applied to each note of that beat.
    gp3_harmonic: Option<Harmonic>,
}

impl<'a> Reader<'a> {
    // ---------- primitives ----------
    fn bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.p + n > self.d.len() {
            return Err(ReadError::Eof(self.p));
        }
        let s = &self.d[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn skip(&mut self, n: usize) -> Result<()> {
        self.bytes(n).map(|_| ())
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }
    fn i8(&mut self) -> Result<i8> {
        Ok(self.u8()? as i8)
    }
    fn bool(&mut self) -> Result<bool> {
        Ok(self.u8()? != 0)
    }
    fn i16(&mut self) -> Result<i16> {
        let b = self.bytes(2)?;
        Ok(i16::from_le_bytes([b[0], b[1]]))
    }
    fn i32(&mut self) -> Result<i32> {
        let b = self.bytes(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn f64(&mut self) -> Result<f64> {
        let b = self.bytes(8)?;
        Ok(f64::from_le_bytes(b.try_into().unwrap()))
    }
    fn decode(b: &[u8]) -> String {
        let (s, _, _) = encoding_rs::WINDOWS_1252.decode(b);
        s.into_owned()
    }
    /// Length byte followed by `size` bytes of storage.
    fn byte_size_string(&mut self, size: usize) -> Result<String> {
        let len = self.u8()? as usize;
        let raw = self.bytes(size)?;
        Ok(Self::decode(&raw[..len.min(size)]))
    }
    /// Int32 total size, then length byte, then chars.
    fn int_byte_size_string(&mut self) -> Result<String> {
        let size = self.i32()?;
        if size <= 0 {
            return Ok(String::new());
        }
        let size = size as usize - 1;
        let len = self.u8()? as usize;
        let raw = self.bytes(size)?;
        Ok(Self::decode(&raw[..len.min(size)]))
    }
    /// Int32 length followed by chars.
    fn int_size_string(&mut self) -> Result<String> {
        let len = self.i32()?;
        if len <= 0 {
            return Ok(String::new());
        }
        let raw = self.bytes(len as usize)?;
        Ok(Self::decode(raw))
    }
    fn color(&mut self) -> Result<Color> {
        let b = self.bytes(4)?;
        Ok(Color { r: b[0], g: b[1], b: b[2] })
    }
    fn corrupt<T>(&self, what: impl Into<String>) -> Result<T> {
        Err(ReadError::Corrupt { offset: self.p, what: what.into() })
    }

    fn gp5(&self) -> bool {
        self.v >= Ver(5, 0)
    }
    fn gp4(&self) -> bool {
        self.v >= Ver(4, 0)
    }

    // ---------- song ----------
    fn song(&mut self) -> Result<Song> {
        let version = self.byte_size_string(30)?;
        self.v = match version.as_str() {
            "FICHIER GUITAR PRO v3.00" => Ver(3, 0),
            "FICHIER GUITAR PRO v4.00" => Ver(4, 0),
            "FICHIER GUITAR PRO v4.06" | "FICHIER GUITAR PRO L4.06" => Ver(4, 6),
            "FICHIER GUITAR PRO v5.00" => Ver(5, 0),
            "FICHIER GUITAR PRO v5.10" => Ver(5, 10),
            _ => return Err(ReadError::UnsupportedVersion(version)),
        };
        let mut song = Song { version, ..Default::default() };

        song.title = self.int_byte_size_string()?;
        song.subtitle = self.int_byte_size_string()?;
        song.artist = self.int_byte_size_string()?;
        song.album = self.int_byte_size_string()?;
        song.words = self.int_byte_size_string()?;
        song.music = if self.gp5() { self.int_byte_size_string()? } else { song.words.clone() };
        song.copyright = self.int_byte_size_string()?;
        song.tab_author = self.int_byte_size_string()?;
        song.instructions = self.int_byte_size_string()?;
        let n = self.i32()?;
        for _ in 0..n.max(0) {
            song.notice.push(self.int_byte_size_string()?);
        }

        let mut global_triplet = TripletFeel::None;
        if !self.gp5() && self.bool()? {
            global_triplet = TripletFeel::Eighth;
        }
        if self.gp4() {
            song.lyrics = self.lyrics()?;
        }
        if self.v >= Ver(5, 10) {
            song.master_volume = self.i32()?;
            self.skip(4)?;
            song.master_eq = (0..11).map(|_| self.i8()).collect::<Result<_>>()?;
        }
        if self.gp5() {
            song.page_setup = self.page_setup()?;
            song.tempo_name = self.int_byte_size_string()?;
        }
        song.tempo = self.i32()?;
        if self.v >= Ver(5, 10) {
            song.hide_tempo = self.bool()?;
        }
        if self.gp5() {
            song.key = self.i8()?;
            song.octave = self.i32()? as i8;
        } else {
            song.key = self.i32()? as i8;
            if self.gp4() {
                song.octave = self.i8()?;
            }
        }

        let channels = self.midi_channels()?;
        if self.gp5() {
            song.directions = self.directions()?;
            song.master_reverb = self.i32()?;
        }

        let measure_count = self.i32()?;
        let track_count = self.i32()?;
        let trace = std::env::var_os("GP_TRACE").is_some();
        if trace { eprintln!("@{} measures={measure_count} tracks={track_count}", self.p); }
        if !(0..=10_000).contains(&measure_count) || !(0..=127).contains(&track_count) {
            return self.corrupt(format!("{measure_count} measures / {track_count} tracks"));
        }

        for i in 0..measure_count as usize {
            let h = self.measure_header(i, &song.measure_headers, global_triplet)?;
            if trace { eprintln!("@{} header {i}: {:?}", self.p, h.time_signature); }
            song.measure_headers.push(h);
        }
        for i in 0..track_count as usize {
            let t = self.track(i, &channels)?;
            if trace { eprintln!("@{} track {i}: {:?} strings {:?}", self.p, t.name, t.strings); }
            song.tracks.push(t);
        }
        if self.gp5() {
            self.skip(if self.v == Ver(5, 0) { 2 } else { 1 })?;
        }

        if trace { eprintln!("@{} measures start", self.p); }
        for m in 0..measure_count as usize {
            for t in 0..track_count as usize {
                let measure = self.measure(&song.tracks, t)?;
                song.tracks[t].measures.push(measure);
                let _ = m;
            }
        }
        song.compute_starts();
        let left = self.d.len().saturating_sub(self.p);
        if self.d[self.p.min(self.d.len())..].iter().any(|&b| b != 0) {
            return self.corrupt(format!("{left} unread bytes at end of file"));
        }
        Ok(song)
    }

    fn lyrics(&mut self) -> Result<Lyrics> {
        let track = self.i32()?;
        let mut l = Lyrics { track: (track > 0).then(|| track as usize - 1), lines: vec![] };
        for _ in 0..5 {
            let start_measure = self.i32()?.saturating_sub(1);
            let text = self.int_size_string()?;
            l.lines.push(LyricLine { start_measure, text });
        }
        Ok(l)
    }

    fn page_setup(&mut self) -> Result<PageSetup> {
        let mut p = PageSetup {
            width: self.i32()?,
            height: self.i32()?,
            margins: [self.i32()?, self.i32()?, self.i32()?, self.i32()?],
            score_size_proportion: self.i32()?,
            header_footer_flags: self.i16()?,
            templates: vec![],
        };
        for _ in 0..10 {
            p.templates.push(self.int_byte_size_string()?);
        }
        Ok(p)
    }

    fn midi_channels(&mut self) -> Result<Vec<MidiChannel>> {
        let conv = |b: i8| -> u8 { ((b as i32) * 8 - 1).clamp(0, 127) as u8 };
        let mut out = Vec::with_capacity(64);
        for i in 0..64u8 {
            let instrument = self.i32()?;
            let volume = conv(self.i8()?);
            let balance = conv(self.i8()?);
            let chorus = conv(self.i8()?);
            let reverb = conv(self.i8()?);
            let phaser = conv(self.i8()?);
            let tremolo = conv(self.i8()?);
            self.skip(2)?;
            out.push(MidiChannel {
                channel: i,
                effect_channel: i,
                instrument,
                bank: 0,
                volume,
                balance,
                chorus,
                reverb,
                phaser,
                tremolo,
            });
        }
        Ok(out)
    }

    fn directions(&mut self) -> Result<Directions> {
        let mut d = Directions::default();
        for slot in d.slots_mut() {
            let m = self.i16()?;
            *slot = (m > 0).then(|| m as usize - 1);
        }
        Ok(d)
    }

    // ---------- measure headers ----------
    fn measure_header(
        &mut self,
        index: usize,
        prev: &[MeasureHeader],
        global_triplet: TripletFeel,
    ) -> Result<MeasureHeader> {
        if self.gp5() && index > 0 {
            self.skip(1)?;
        }
        let flags = self.u8()?;
        let mut h = MeasureHeader {
            time_signature: prev.last().map(|p| p.time_signature).unwrap_or_default(),
            key: prev.last().map(|p| p.key).unwrap_or(0),
            key_minor: prev.last().map(|p| p.key_minor).unwrap_or(false),
            triplet_feel: global_triplet,
            ..Default::default()
        };
        if flags & 0x01 != 0 {
            h.time_signature.numerator = self.i8()?.max(1) as u8;
        }
        if flags & 0x02 != 0 {
            h.time_signature.denominator = self.i8()?.max(1) as u8;
        }
        h.repeat_open = flags & 0x04 != 0;
        if flags & 0x08 != 0 {
            let v = self.i8()? as i32;
            h.repeat_close = if self.gp5() { v - 1 } else { v }.max(1);
        }
        if self.gp5() {
            if flags & 0x20 != 0 {
                h.marker = Some(self.marker()?);
            }
            if flags & 0x10 != 0 {
                h.repeat_alternative = self.u8()?;
            }
        } else {
            if flags & 0x10 != 0 {
                h.repeat_alternative = self.gp3_alternative(prev)?;
            }
            if flags & 0x20 != 0 {
                h.marker = Some(self.marker()?);
            }
        }
        if flags & 0x40 != 0 {
            h.key = self.i8()?;
            h.key_minor = self.i8()? != 0;
        }
        h.double_bar = flags & 0x80 != 0;
        if self.gp5() {
            if flags & 0x03 != 0 {
                let b = self.bytes(4)?;
                h.time_signature.beams = [b[0], b[1], b[2], b[3]];
            }
            if flags & 0x10 == 0 {
                self.skip(1)?;
            }
            h.triplet_feel = match self.u8()? {
                1 => TripletFeel::Eighth,
                2 => TripletFeel::Sixteenth,
                _ => TripletFeel::None,
            };
        }
        Ok(h)
    }

    /// GP3/4 store the ending *number*; convert to a bitmask like GP5.
    fn gp3_alternative(&mut self, prev: &[MeasureHeader]) -> Result<u8> {
        let value = self.u8()?;
        let mut existing = 0u8;
        for h in prev.iter().rev() {
            if h.repeat_open {
                break;
            }
            existing |= h.repeat_alternative;
        }
        let mask = if value >= 8 { 0xff } else { ((1u16 << value) - 1) as u8 };
        Ok(mask & !existing)
    }

    fn marker(&mut self) -> Result<Marker> {
        Ok(Marker { title: self.int_byte_size_string()?, color: self.color()? })
    }

    // ---------- tracks ----------
    fn track(&mut self, index: usize, channels: &[MidiChannel]) -> Result<Track> {
        if self.gp5() && (index == 0 || self.v == Ver(5, 0)) {
            self.skip(1)?;
        }
        let flags = self.u8()?;
        let mut t = Track {
            percussion: flags & 0x01 != 0,
            twelve_string: flags & 0x02 != 0,
            banjo: flags & 0x04 != 0,
            visible: true,
            ..Default::default()
        };
        if self.gp5() {
            t.visible = flags & 0x08 != 0;
            t.solo = flags & 0x10 != 0;
            t.mute = flags & 0x20 != 0;
            t.use_rse = flags & 0x40 != 0;
            t.indicate_tuning = flags & 0x80 != 0;
        }
        t.name = self.byte_size_string(40)?;
        let string_count = self.i32()?;
        if !(1..=7).contains(&string_count) {
            return self.corrupt(format!("track with {string_count} strings"));
        }
        for i in 0..7 {
            let tuning = self.i32()?;
            if i < string_count {
                t.strings.push(GuitarString { number: i as u8 + 1, tuning });
            }
        }
        t.port = self.i32()?;
        let ch = self.i32()?.saturating_sub(1);
        let fx = self.i32()?.saturating_sub(1);
        t.channel = channels.get(ch.max(0) as usize).cloned().unwrap_or_default();
        t.channel.channel = ch.clamp(0, 63) as u8;
        t.channel.effect_channel = fx.clamp(0, 63) as u8;
        if t.channel.instrument < 0 {
            t.channel.instrument = 0;
        }
        if t.channel.is_percussion() {
            t.percussion = true;
        }
        t.fret_count = self.i32()?;
        t.capo = self.i32()?;
        t.color = self.color()?;

        if self.gp5() {
            let f2 = self.i16()?;
            t.settings = TrackSettings {
                tablature: f2 & 0x0001 != 0,
                notation: f2 & 0x0002 != 0,
                diagrams_below: f2 & 0x0004 != 0,
                show_rhythm: f2 & 0x0008 != 0,
                force_horizontal: f2 & 0x0010 != 0,
                force_channels: f2 & 0x0020 != 0,
                diagram_list: f2 & 0x0040 != 0,
                diagrams_in_score: f2 & 0x0080 != 0,
                auto_let_ring: f2 & 0x0200 != 0,
                auto_brush: f2 & 0x0400 != 0,
                extend_rhythmic: f2 & 0x0800 != 0,
            };
            t.rse.auto_accentuation = self.u8()?;
            t.channel.bank = self.u8()?;
            t.rse.humanize = self.u8()?;
            self.skip(12)?;
            self.skip(12)?;
            t.rse.instrument = self.i32()?;
            t.rse.unknown = self.i32()?;
            t.rse.sound_bank = self.i32()?;
            if self.v == Ver(5, 0) {
                t.rse.effect_number = self.i16()? as i32;
                self.skip(1)?;
            } else {
                t.rse.effect_number = self.i32()?;
                t.rse.equalizer = (0..4).map(|_| self.i8()).collect::<Result<_>>()?;
                t.rse.effect = self.int_byte_size_string()?;
                t.rse.effect_category = self.int_byte_size_string()?;
            }
        } else {
            t.settings.tablature = true;
            t.settings.notation = true;
        }
        Ok(t)
    }

    // ---------- measures / beats ----------
    fn measure(&mut self, tracks: &[Track], ti: usize) -> Result<Measure> {
        let voices = if self.gp5() { 2 } else { 1 };
        let mut m = Measure::default();
        for vi in 0..voices {
            let count = self.i32()?;
            if !(0..=512).contains(&count) {
                return self.corrupt(format!("{count} beats in voice {vi}"));
            }
            let mut v = Voice::default();
            for _ in 0..count {
                let b = self.beat(tracks, ti, &m, &v)?;
                v.beats.push(b);
            }
            m.voices.push(v);
        }
        if self.gp5() {
            // The very last line-break byte is often missing at EOF.
            m.line_break = match self.u8().unwrap_or(0) {
                1 => LineBreak::Break,
                2 => LineBreak::Protect,
                _ => LineBreak::None,
            };
        }
        Ok(m)
    }

    fn duration(&mut self, flags: u8) -> Result<Duration> {
        let v = self.i8()?;
        let value = 1u32 << (v as i32 + 2).clamp(0, 6);
        let mut d = Duration { value: value as u8, dotted: flags & 0x01 != 0, ..Default::default() };
        if flags & 0x20 != 0 {
            let (enters, times) = match self.i32()? {
                3 => (3, 2),
                5 => (5, 4),
                6 => (6, 4),
                7 => (7, 4),
                9 => (9, 8),
                10 => (10, 8),
                11 => (11, 8),
                12 => (12, 8),
                13 => (13, 8),
                _ => (1, 1),
            };
            d.tuplet = Tuplet { enters, times };
        }
        Ok(d)
    }

    fn beat(&mut self, tracks: &[Track], ti: usize, cur: &Measure, cur_voice: &Voice) -> Result<Beat> {
        let flags = self.u8()?;
        self.gp3_harmonic = None;
        let mut b = Beat::default();
        if flags & 0x40 != 0 {
            b.status = match self.u8()? {
                0 => BeatStatus::Empty,
                2 => BeatStatus::Rest,
                _ => BeatStatus::Normal,
            };
        }
        b.duration = self.duration(flags)?;
        let track = &tracks[ti];
        if flags & 0x02 != 0 {
            b.chord = Some(self.chord(track.strings.len())?);
        }
        if flags & 0x04 != 0 {
            b.text = Some(self.int_byte_size_string()?);
        }
        if flags & 0x08 != 0 {
            b.effect = self.beat_effects()?;
        }
        if flags & 0x10 != 0 {
            b.mix_change = Some(self.mix_table_change()?);
        }
        let string_flags = self.u8()?;
        for s in &track.strings {
            if string_flags & (1 << (7 - s.number)) != 0 {
                let n = self.note(tracks, ti, s.number, cur, cur_voice)?;
                b.notes.push(n);
            }
        }
        if self.gp5() {
            let f2 = self.i16()?;
            b.display.break_beam = f2 & 0x0001 != 0;
            b.display.beam_direction = if f2 & 0x0002 != 0 { -1 } else if f2 & 0x0008 != 0 { 1 } else { 0 };
            b.display.force_beam = f2 & 0x0004 != 0;
            b.display.tuplet_bracket = if f2 & 0x0010 != 0 { -1 } else if f2 & 0x0020 != 0 { 1 } else { 0 };
            b.display.break_secondary_tuplet = f2 & 0x1000 != 0;
            b.display.force_bracket = f2 & 0x2000 != 0;
            if f2 & 0x0800 != 0 {
                b.display.break_secondary = self.u8()?;
            }
        }
        if b.status == BeatStatus::Normal && b.notes.is_empty() {
            b.status = BeatStatus::Rest;
        }
        Ok(b)
    }

    fn chord(&mut self, string_count: usize) -> Result<Chord> {
        let mut c = Chord::default();
        let frets = |r: &mut Self, n: usize, c: &mut Chord| -> Result<()> {
            for i in 0..n {
                let f = r.i32()?;
                if i < string_count {
                    c.strings.push(f);
                }
            }
            Ok(())
        };
        let new_format = self.bool()?;
        if !new_format {
            c.name = self.int_byte_size_string()?;
            c.first_fret = self.i32()?;
            if c.first_fret != 0 {
                let n = if self.v >= Ver(4, 6) { 7 } else { 6 };
                frets(self, n, &mut c)?;
            }
        } else {
            // GP4/GP5 chord diagram: 106 bytes; keep them verbatim for saving.
            let start = self.p;
            self.skip(16)?;
            c.name = self.byte_size_string(21)?;
            self.skip(4)?;
            c.first_fret = self.i32()?;
            frets(self, 7, &mut c)?;
            self.skip(32)?;
            c.raw = Some(self.d[start..self.p].to_vec());
        }
        Ok(c)
    }

    fn stroke_value(v: i8) -> u8 {
        match v {
            1 => 128,
            2 => 64,
            3 => 32,
            4 => 16,
            5 => 8,
            6 => 4,
            _ => 64,
        }
    }

    fn beat_effects(&mut self) -> Result<BeatEffect> {
        let mut e = BeatEffect::default();
        if !self.gp4() {
            let f1 = self.u8()?;
            e.vibrato = f1 & 0x03 != 0;
            e.fade_in = f1 & 0x10 != 0;
            if f1 & 0x20 != 0 {
                let slap = self.u8()?;
                e.slap = match slap {
                    1 => SlapEffect::Tapping,
                    2 => SlapEffect::Slapping,
                    3 => SlapEffect::Popping,
                    _ => SlapEffect::None,
                };
                let value = self.i32()?;
                if slap == 0 {
                    let cents = value.saturating_mul(2); // GP3: 100 = one tone
                    e.tremolo_bar = Some(Bend {
                        kind: BendType::Dip,
                        value: cents,
                        points: vec![
                            BendPoint { position: 0, cents: 0, vibrato: false },
                            BendPoint { position: BEND_MAX_POSITION / 2, cents: -cents.saturating_abs(), vibrato: false },
                            BendPoint { position: BEND_MAX_POSITION, cents: 0, vibrato: false },
                        ],
                    });
                }
            }
            if f1 & 0x40 != 0 {
                e.stroke = self.stroke()?;
            }
            // GP3 beat-level harmonics, applied per note in `note()`.
            if f1 & 0x04 != 0 {
                self.gp3_harmonic = Some(Harmonic::Natural);
            } else if f1 & 0x08 != 0 {
                self.gp3_harmonic = Some(Harmonic::Artificial { semitones: 12 });
            }
            return Ok(e);
        }
        let f1 = self.u8()?;
        let f2 = self.u8()?;
        e.vibrato = f1 & 0x03 != 0;
        e.fade_in = f1 & 0x10 != 0;
        if f1 & 0x20 != 0 {
            e.slap = match self.i8()? {
                1 => SlapEffect::Tapping,
                2 => SlapEffect::Slapping,
                3 => SlapEffect::Popping,
                _ => SlapEffect::None,
            };
        }
        if f2 & 0x04 != 0 {
            e.tremolo_bar = Some(self.bend()?);
        }
        if f1 & 0x40 != 0 {
            e.stroke = self.stroke()?;
        }
        e.rasgueado = f2 & 0x01 != 0;
        if f2 & 0x02 != 0 {
            e.pick_stroke = match self.i8()? {
                1 => StrokeDirection::Up,
                2 => StrokeDirection::Down,
                _ => StrokeDirection::None,
            };
        }
        Ok(e)
    }

    fn stroke(&mut self) -> Result<Stroke> {
        let (a, b) = (self.i8()?, self.i8()?);
        // GP3/4 store (down, up); GP5 stores (up, down).
        let (down, up) = if self.gp5() { (b, a) } else { (a, b) };
        Ok(if up > 0 {
            Stroke { direction: StrokeDirection::Up, value: Self::stroke_value(up) }
        } else if down > 0 {
            Stroke { direction: StrokeDirection::Down, value: Self::stroke_value(down) }
        } else {
            Stroke::default()
        })
    }

    fn bend(&mut self) -> Result<Bend> {
        let kind = BendType::from_i8(self.i8()?);
        let value = self.i32()?.saturating_mul(2);
        let n = self.i32()?;
        if !(0..=64).contains(&n) {
            return self.corrupt(format!("bend with {n} points"));
        }
        let mut points = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let position = self.i32()?.clamp(0, BEND_MAX_POSITION as i32) as u8;
            let cents = self.i32()?.saturating_mul(2); // file: 100 = one tone
            let vibrato = self.bool()?;
            points.push(BendPoint { position, cents, vibrato });
        }
        Ok(Bend { kind, value, points })
    }

    fn mix_table_change(&mut self) -> Result<MixTableChange> {
        let mut m = MixTableChange::default();
        let instrument = self.i8()?;
        if instrument >= 0 {
            m.instrument = Some(instrument as i32);
        }
        if self.gp5() {
            m.rse_instrument = self.i32()?;
            self.skip(12)?; // unknown, sound bank, effect number
            if self.v == Ver(5, 0) {
                self.skip(1)?;
            }
        }
        let mut vals = [0i32; 6];
        for v in vals.iter_mut() {
            *v = self.i8()? as i32;
        }
        if self.gp5() {
            m.tempo_name = self.int_byte_size_string()?;
        }
        let tempo = self.i32()?;
        let mk = |v: i32| (v >= 0).then_some(MixValue { value: v, duration: 0, all_tracks: false });
        m.volume = mk(vals[0]);
        m.balance = mk(vals[1]);
        m.chorus = mk(vals[2]);
        m.reverb = mk(vals[3]);
        m.phaser = mk(vals[4]);
        m.tremolo = mk(vals[5]);
        m.tempo = mk(tempo);
        for slot in [&mut m.volume, &mut m.balance, &mut m.chorus, &mut m.reverb, &mut m.phaser, &mut m.tremolo] {
            if let Some(s) = slot {
                s.duration = self.i8()?;
            }
        }
        if let Some(t) = &mut m.tempo {
            t.duration = self.i8()?;
            if self.v >= Ver(5, 10) {
                m.hide_tempo = self.bool()?;
            }
        }
        if self.gp4() {
            let f = self.u8()?;
            for (i, slot) in
                [&mut m.volume, &mut m.balance, &mut m.chorus, &mut m.reverb, &mut m.phaser, &mut m.tremolo]
                    .into_iter()
                    .enumerate()
            {
                if let Some(s) = slot {
                    s.all_tracks = f & (1 << i) != 0;
                }
            }
            if self.gp5() {
                m.use_rse = f & 0x40 != 0;
                let wah = self.i8()?;
                m.wah = (wah >= 0).then_some(wah);
                if self.v >= Ver(5, 10) {
                    self.int_byte_size_string()?;
                    self.int_byte_size_string()?;
                }
            }
        }
        Ok(m)
    }

    fn tied_fret(tracks: &[Track], ti: usize, string: u8, cur: &Measure, cur_voice: &Voice) -> i32 {
        let find = |beats: &[Beat]| beats.iter().rev().find_map(|b| b.notes.iter().find(|n| n.string == string).map(|n| n.fret));
        if let Some(f) = find(&cur_voice.beats) {
            return f;
        }
        for v in cur.voices.iter().rev() {
            if let Some(f) = find(&v.beats) {
                return f;
            }
        }
        for m in tracks[ti].measures.iter().rev() {
            for v in &m.voices {
                if let Some(f) = find(&v.beats) {
                    return f;
                }
            }
        }
        0
    }

    fn note(&mut self, tracks: &[Track], ti: usize, string: u8, cur: &Measure, cur_voice: &Voice) -> Result<Note> {
        let flags = self.u8()?;
        let mut n = Note { string, velocity: VELOCITY_DEFAULT, duration_percent: 1.0, ..Default::default() };
        n.effect.ghost = flags & 0x04 != 0;
        n.effect.accentuated = flags & 0x40 != 0;
        if self.gp5() {
            n.effect.heavy_accentuated = flags & 0x02 != 0;
        }
        if flags & 0x20 != 0 {
            n.kind = match self.u8()? {
                2 => NoteType::Tie,
                3 => NoteType::Dead,
                _ => NoteType::Normal,
            };
        }
        if !self.gp5() && flags & 0x01 != 0 {
            self.skip(2)?; // independent duration + tuplet (display only)
        }
        if flags & 0x10 != 0 {
            n.velocity = unpack_velocity(self.i8()? as i32);
        }
        if flags & 0x20 != 0 {
            let fret = self.i8()? as i32;
            n.fret = if n.kind == NoteType::Tie { Self::tied_fret(tracks, ti, string, cur, cur_voice) } else { fret };
            n.fret = n.fret.clamp(0, 99);
        }
        if flags & 0x80 != 0 {
            n.left_finger = self.i8()?;
            n.right_finger = self.i8()?;
        }
        if self.gp5() {
            if flags & 0x01 != 0 {
                n.duration_percent = self.f64()?;
            }
            n.swap_accidentals = self.u8()? & 0x02 != 0;
        }
        if flags & 0x08 != 0 {
            self.note_effects(&mut n.effect)?;
        }
        if let Some(h) = self.gp3_harmonic {
            n.effect.harmonic.get_or_insert(h);
        }
        Ok(n)
    }

    fn grace(&mut self) -> Result<Grace> {
        let fret = self.u8()?;
        let velocity = unpack_velocity(self.u8()? as i32);
        let transition = match self.i8()? {
            1 => GraceTransition::Slide,
            2 => GraceTransition::Bend,
            3 => GraceTransition::Hammer,
            _ => GraceTransition::None,
        };
        let duration = 1u8 << (7 - self.u8()?.clamp(1, 3));
        let mut g = Grace { fret: fret as i32, velocity, duration, transition, ..Default::default() };
        if self.gp5() {
            let f = self.u8()?;
            g.dead = f & 0x01 != 0;
            g.on_beat = f & 0x02 != 0;
        } else {
            g.dead = fret == 255;
        }
        if g.dead {
            g.fret = 0;
        }
        Ok(g)
    }

    fn note_effects(&mut self, e: &mut NoteEffect) -> Result<()> {
        if !self.gp4() {
            let f = self.u8()?;
            e.hammer = f & 0x02 != 0;
            e.let_ring = f & 0x08 != 0;
            if f & 0x01 != 0 {
                e.bend = Some(self.bend()?);
            }
            if f & 0x10 != 0 {
                e.grace = Some(self.grace()?);
            }
            if f & 0x04 != 0 {
                e.slides.push(SlideType::Shift);
            }
            return Ok(());
        }
        let f1 = self.u8()?;
        let f2 = self.u8()?;
        e.hammer = f1 & 0x02 != 0;
        e.let_ring = f1 & 0x08 != 0;
        if f1 & 0x01 != 0 {
            e.bend = Some(self.bend()?);
        }
        if f1 & 0x10 != 0 {
            e.grace = Some(self.grace()?);
        }
        e.staccato = f2 & 0x01 != 0;
        e.palm_mute = f2 & 0x02 != 0;
        if f2 & 0x04 != 0 {
            e.tremolo_picking = Some(match self.i8()? {
                1 => 8,
                3 => 32,
                _ => 16,
            });
        }
        if f2 & 0x08 != 0 {
            if self.gp5() {
                let s = self.u8()?;
                for (bit, t) in [
                    (0x01, SlideType::Shift),
                    (0x02, SlideType::Legato),
                    (0x04, SlideType::OutDown),
                    (0x08, SlideType::OutUp),
                    (0x10, SlideType::IntoFromBelow),
                    (0x20, SlideType::IntoFromAbove),
                ] {
                    if s & bit != 0 {
                        e.slides.push(t);
                    }
                }
            } else {
                e.slides.push(match self.i8()? {
                    -2 => SlideType::IntoFromAbove,
                    -1 => SlideType::IntoFromBelow,
                    1 => SlideType::Shift,
                    2 => SlideType::Legato,
                    3 => SlideType::OutDown,
                    4 => SlideType::OutUp,
                    _ => SlideType::None,
                });
                e.slides.retain(|s| *s != SlideType::None);
            }
        }
        if f2 & 0x10 != 0 {
            let t = self.i8()?;
            e.harmonic = if self.gp5() {
                match t {
                    1 => Some(Harmonic::Natural),
                    2 => {
                        self.skip(3)?; // pitch, accidental, octave
                        Some(Harmonic::Artificial { semitones: 12 })
                    }
                    3 => Some(Harmonic::Tapped { fret: self.u8()? as i32 }),
                    4 => Some(Harmonic::Pinch),
                    5 => Some(Harmonic::Semi),
                    _ => None,
                }
            } else {
                match t {
                    1 => Some(Harmonic::Natural),
                    3 => Some(Harmonic::Tapped { fret: 12 }),
                    4 => Some(Harmonic::Pinch),
                    5 => Some(Harmonic::Semi),
                    15 => Some(Harmonic::Artificial { semitones: 19 }),
                    17 => Some(Harmonic::Artificial { semitones: 24 }),
                    22 => Some(Harmonic::Artificial { semitones: 12 }),
                    _ => None,
                }
            };
        }
        if f2 & 0x20 != 0 {
            let fret = self.i8()? as i32;
            let period = match self.i8()? {
                1 => 16,
                3 => 64,
                _ => 32,
            };
            e.trill = Some(Trill { fret, period });
        }
        e.vibrato = f2 & 0x40 != 0;
        Ok(())
    }
}
