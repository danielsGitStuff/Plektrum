//! Song model covering everything Guitar Pro 3–5 files can express.
//!
//! The model is format-independent: readers fill it, the sequencer and the
//! layout engine consume it, and (later) the editor and writers mutate it.

/// Ticks per quarter note used throughout the model.
pub const QUARTER: u32 = 960;

#[derive(Debug, Clone, Default)]
pub struct Song {
    pub version: String,
    pub title: String,
    pub subtitle: String,
    pub artist: String,
    pub album: String,
    pub words: String,
    pub music: String,
    pub copyright: String,
    pub tab_author: String,
    pub instructions: String,
    pub notice: Vec<String>,
    pub lyrics: Lyrics,
    pub page_setup: PageSetup,
    pub tempo_name: String,
    pub tempo: i32,
    pub hide_tempo: bool,
    pub key: i8,
    pub octave: i8,
    pub master_volume: i32,
    pub master_eq: Vec<i8>,
    pub directions: Directions,
    pub master_reverb: i32,
    pub measure_headers: Vec<MeasureHeader>,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Default)]
pub struct Lyrics {
    /// Index of the track the lyrics belong to (0-based), or None.
    pub track: Option<usize>,
    pub lines: Vec<LyricLine>,
}

#[derive(Debug, Clone, Default)]
pub struct LyricLine {
    /// 0-based measure where this line starts.
    pub start_measure: i32,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct PageSetup {
    pub width: i32,
    pub height: i32,
    pub margins: [i32; 4],
    pub score_size_proportion: i32,
    pub header_footer_flags: i16,
    pub templates: Vec<String>,
}

/// Musical directions (GP5): the measure index (0-based) where each sign sits.
#[derive(Debug, Clone, Default)]
pub struct Directions {
    pub coda: Option<usize>,
    pub double_coda: Option<usize>,
    pub segno: Option<usize>,
    pub segno_segno: Option<usize>,
    pub fine: Option<usize>,
    pub da_capo: Option<usize>,
    pub da_capo_al_coda: Option<usize>,
    pub da_capo_al_double_coda: Option<usize>,
    pub da_capo_al_fine: Option<usize>,
    pub da_segno: Option<usize>,
    pub da_segno_al_coda: Option<usize>,
    pub da_segno_al_double_coda: Option<usize>,
    pub da_segno_al_fine: Option<usize>,
    pub da_segno_segno: Option<usize>,
    pub da_segno_segno_al_coda: Option<usize>,
    pub da_segno_segno_al_double_coda: Option<usize>,
    pub da_segno_segno_al_fine: Option<usize>,
    pub da_coda: Option<usize>,
    pub da_double_coda: Option<usize>,
}

impl Directions {
    /// Every sign, in file order.
    pub fn slots_mut(&mut self) -> [&mut Option<usize>; 19] {
        [
            &mut self.coda, &mut self.double_coda, &mut self.segno, &mut self.segno_segno, &mut self.fine,
            &mut self.da_capo, &mut self.da_capo_al_coda, &mut self.da_capo_al_double_coda, &mut self.da_capo_al_fine,
            &mut self.da_segno, &mut self.da_segno_al_coda, &mut self.da_segno_al_double_coda, &mut self.da_segno_al_fine,
            &mut self.da_segno_segno, &mut self.da_segno_segno_al_coda, &mut self.da_segno_segno_al_double_coda,
            &mut self.da_segno_segno_al_fine, &mut self.da_coda, &mut self.da_double_coda,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSignature {
    pub numerator: u8,
    pub denominator: u8,
    pub beams: [u8; 4],
}

impl Default for TimeSignature {
    fn default() -> Self {
        Self { numerator: 4, denominator: 4, beams: [2, 2, 2, 2] }
    }
}

impl TimeSignature {
    pub fn measure_ticks(&self) -> u32 {
        QUARTER * 4 * self.numerator as u32 / self.denominator.max(1) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TripletFeel {
    #[default]
    None,
    Eighth,
    Sixteenth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Marker {
    pub title: String,
    pub color: Color,
}

#[derive(Debug, Clone, Default)]
pub struct MeasureHeader {
    /// Start tick of this measure on the (unrepeated) timeline.
    pub start: u32,
    pub time_signature: TimeSignature,
    /// Key: number of sharps (positive) or flats (negative).
    pub key: i8,
    pub key_minor: bool,
    pub repeat_open: bool,
    /// Number of repeats at a closing bar (0 = no repeat close).
    pub repeat_close: i32,
    /// Bitmask of alternate endings this measure belongs to (bit 0 = ending 1).
    pub repeat_alternative: u8,
    pub marker: Option<Marker>,
    pub double_bar: bool,
    pub triplet_feel: TripletFeel,
}

impl MeasureHeader {
    pub fn length(&self) -> u32 {
        self.time_signature.measure_ticks()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuitarString {
    /// 1 = highest string.
    pub number: u8,
    /// MIDI note of the open string.
    pub tuning: i32,
}

#[derive(Debug, Clone, Default)]
pub struct MidiChannel {
    /// Absolute channel index 0..63 (port * 16 + channel).
    pub channel: u8,
    pub effect_channel: u8,
    pub instrument: i32,
    pub bank: u8,
    /// 0..127
    pub volume: u8,
    pub balance: u8,
    pub chorus: u8,
    pub reverb: u8,
    pub phaser: u8,
    pub tremolo: u8,
}

impl MidiChannel {
    pub fn is_percussion(&self) -> bool {
        self.channel % 16 == 9
    }
}

#[derive(Debug, Clone, Default)]
pub struct TrackSettings {
    pub tablature: bool,
    pub notation: bool,
    pub diagrams_below: bool,
    pub show_rhythm: bool,
    pub force_horizontal: bool,
    pub force_channels: bool,
    pub diagram_list: bool,
    pub diagrams_in_score: bool,
    pub auto_let_ring: bool,
    pub auto_brush: bool,
    pub extend_rhythmic: bool,
}

/// Realistic Sound Engine data. Kept only so files round-trip; never played.
#[derive(Debug, Clone, Default)]
pub struct TrackRse {
    pub humanize: u8,
    pub auto_accentuation: u8,
    pub instrument: i32,
    pub unknown: i32,
    pub sound_bank: i32,
    pub effect_number: i32,
    pub equalizer: Vec<i8>,
    pub effect: String,
    pub effect_category: String,
}

#[derive(Debug, Clone, Default)]
pub struct Track {
    pub name: String,
    pub percussion: bool,
    pub twelve_string: bool,
    pub banjo: bool,
    pub visible: bool,
    pub solo: bool,
    pub mute: bool,
    pub use_rse: bool,
    pub indicate_tuning: bool,
    pub strings: Vec<GuitarString>,
    pub port: i32,
    pub channel: MidiChannel,
    pub fret_count: i32,
    pub capo: i32,
    pub color: Color,
    pub settings: TrackSettings,
    pub rse: TrackRse,
    pub measures: Vec<Measure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineBreak {
    #[default]
    None,
    Break,
    Protect,
}

#[derive(Debug, Clone, Default)]
pub struct Measure {
    /// Up to two voices (GP3/4 files only use the first).
    pub voices: Vec<Voice>,
    pub line_break: LineBreak,
}

#[derive(Debug, Clone, Default)]
pub struct Voice {
    pub beats: Vec<Beat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tuplet {
    pub enters: u8,
    pub times: u8,
}

impl Default for Tuplet {
    fn default() -> Self {
        Self { enters: 1, times: 1 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration {
    /// 1 = whole, 2 = half, 4 = quarter … 64.
    pub value: u8,
    pub dotted: bool,
    pub tuplet: Tuplet,
}

impl Default for Duration {
    fn default() -> Self {
        Self { value: 4, dotted: false, tuplet: Tuplet::default() }
    }
}

impl Duration {
    pub fn ticks(&self) -> u32 {
        let mut t = QUARTER * 4 / self.value.max(1) as u32;
        if self.dotted {
            t += t / 2;
        }
        t * self.tuplet.times as u32 / self.tuplet.enters.max(1) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BeatStatus {
    Empty,
    #[default]
    Normal,
    Rest,
}

#[derive(Debug, Clone, Default)]
pub struct Beat {
    /// Start tick on the unrepeated timeline.
    pub start: u32,
    pub status: BeatStatus,
    pub duration: Duration,
    pub chord: Option<Chord>,
    pub text: Option<String>,
    pub effect: BeatEffect,
    pub mix_change: Option<MixTableChange>,
    pub notes: Vec<Note>,
    pub display: BeatDisplay,
}

#[derive(Debug, Clone, Default)]
pub struct BeatDisplay {
    pub break_beam: bool,
    pub force_beam: bool,
    pub beam_direction: i8,
    pub tuplet_bracket: i8,
    pub break_secondary: u8,
    pub break_secondary_tuplet: bool,
    pub force_bracket: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlapEffect {
    #[default]
    None,
    Tapping,
    Slapping,
    Popping,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrokeDirection {
    #[default]
    None,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stroke {
    pub direction: StrokeDirection,
    /// Duration value of the whole strum (4 = quarter … 128).
    pub value: u8,
}

#[derive(Debug, Clone, Default)]
pub struct BeatEffect {
    pub stroke: Stroke,
    pub rasgueado: bool,
    pub pick_stroke: StrokeDirection,
    pub chord: bool,
    pub fade_in: bool,
    pub tremolo_bar: Option<Bend>,
    pub slap: SlapEffect,
    /// GP3 beat-level vibrato (applies to all notes).
    pub vibrato: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BendType {
    #[default]
    None,
    Bend,
    BendRelease,
    BendReleaseBend,
    Prebend,
    PrebendRelease,
    Dip,
    Dive,
    ReleaseUp,
    InvertedDip,
    Return,
    ReleaseDown,
}

impl BendType {
    pub fn from_i8(v: i8) -> Self {
        use BendType::*;
        match v {
            1 => Bend,
            2 => BendRelease,
            3 => BendReleaseBend,
            4 => Prebend,
            5 => PrebendRelease,
            6 => Dip,
            7 => Dive,
            8 => ReleaseUp,
            9 => InvertedDip,
            10 => Return,
            11 => ReleaseDown,
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BendPoint {
    /// 0..=BEND_MAX_POSITION over the length of the note.
    pub position: u8,
    /// Pitch offset in cents.
    pub cents: i32,
    pub vibrato: bool,
}

pub const BEND_MAX_POSITION: u8 = 60;

#[derive(Debug, Clone, Default)]
pub struct Bend {
    pub kind: BendType,
    /// Nominal value as written in the file (cents).
    pub value: i32,
    pub points: Vec<BendPoint>,
}

impl Bend {
    /// Pitch offset in cents at a fraction (0..1) of the note length.
    pub fn cents_at(&self, frac: f64) -> f64 {
        let pos = frac.clamp(0.0, 1.0) * BEND_MAX_POSITION as f64;
        let pts = &self.points;
        if pts.is_empty() {
            return 0.0;
        }
        if pos <= pts[0].position as f64 {
            return pts[0].cents as f64;
        }
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if pos <= b.position as f64 {
                let span = (b.position as f64 - a.position as f64).max(1e-9);
                let t = (pos - a.position as f64) / span;
                return a.cents as f64 + (b.cents - a.cents) as f64 * t;
            }
        }
        pts.last().unwrap().cents as f64
    }
}

#[derive(Debug, Clone, Default)]
pub struct Chord {
    pub name: String,
    pub first_fret: i32,
    /// Fret per string (index 0 = string 1); -1 = not played.
    pub strings: Vec<i32>,
    /// Original GP4/GP5 diagram bytes (root, type, barres, fingering …), written back on save.
    pub raw: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MixValue {
    pub value: i32,
    pub duration: i8,
    pub all_tracks: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MixTableChange {
    pub instrument: Option<i32>,
    pub rse_instrument: i32,
    pub volume: Option<MixValue>,
    pub balance: Option<MixValue>,
    pub chorus: Option<MixValue>,
    pub reverb: Option<MixValue>,
    pub phaser: Option<MixValue>,
    pub tremolo: Option<MixValue>,
    pub tempo_name: String,
    pub tempo: Option<MixValue>,
    pub hide_tempo: bool,
    pub use_rse: bool,
    pub wah: Option<i8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteType {
    #[default]
    Normal,
    Tie,
    Dead,
}

#[derive(Debug, Clone, Default)]
pub struct Note {
    /// 1 = highest string.
    pub string: u8,
    pub fret: i32,
    pub velocity: u8,
    pub kind: NoteType,
    pub effect: NoteEffect,
    pub left_finger: i8,
    pub right_finger: i8,
    /// GP5: length relative to the beat (1.0 = full).
    pub duration_percent: f64,
    pub swap_accidentals: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraceTransition {
    #[default]
    None,
    Slide,
    Bend,
    Hammer,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Grace {
    pub fret: i32,
    pub velocity: u8,
    /// Duration value (16, 32, 64).
    pub duration: u8,
    pub dead: bool,
    pub on_beat: bool,
    pub transition: GraceTransition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlideType {
    #[default]
    None,
    Shift,
    Legato,
    OutDown,
    OutUp,
    IntoFromBelow,
    IntoFromAbove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harmonic {
    Natural,
    /// Artificial harmonic; offset in semitones above the fretted note.
    Artificial { semitones: i32 },
    Tapped { fret: i32 },
    Pinch,
    Semi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trill {
    pub fret: i32,
    /// Duration value of each trill note (16, 32, 64).
    pub period: u8,
}

#[derive(Debug, Clone, Default)]
pub struct NoteEffect {
    pub bend: Option<Bend>,
    pub grace: Option<Grace>,
    pub hammer: bool,
    pub let_ring: bool,
    pub slides: Vec<SlideType>,
    pub harmonic: Option<Harmonic>,
    pub trill: Option<Trill>,
    /// Duration value of each tremolo-picked note (8, 16, 32).
    pub tremolo_picking: Option<u8>,
    pub vibrato: bool,
    pub palm_mute: bool,
    pub staccato: bool,
    pub ghost: bool,
    pub accentuated: bool,
    pub heavy_accentuated: bool,
}

/// Velocities for the eight GP dynamics (ppp … fff).
pub const VELOCITY_MIN: u8 = 15;
pub const VELOCITY_STEP: u8 = 16;
pub const VELOCITY_DEFAULT: u8 = VELOCITY_MIN + VELOCITY_STEP * 5; // forte

pub fn unpack_velocity(dynamic: i32) -> u8 {
    let v = VELOCITY_MIN as i32 + VELOCITY_STEP as i32 * dynamic - VELOCITY_STEP as i32;
    v.clamp(1, 127) as u8
}

impl Track {
    pub fn string_tuning(&self, string: u8) -> Option<i32> {
        self.strings.iter().find(|s| s.number == string).map(|s| s.tuning)
    }
}

impl Song {
    /// Recompute measure-header and beat start ticks (unrepeated timeline).
    pub fn compute_starts(&mut self) {
        let mut tick = QUARTER; // GP convention: song starts at one quarter
        for h in &mut self.measure_headers {
            h.start = tick;
            tick += h.length();
        }
        for t in &mut self.tracks {
            for (m, h) in t.measures.iter_mut().zip(&self.measure_headers) {
                for v in &mut m.voices {
                    let mut s = h.start;
                    for b in &mut v.beats {
                        b.start = s;
                        if b.status != BeatStatus::Empty {
                            s += b.duration.ticks();
                        }
                    }
                }
            }
        }
    }
}

/// General MIDI program names, index = program.
pub const GM_NAMES: [&str; 128] = [
    "Acoustic Grand Piano", "Bright Acoustic Piano", "Electric Grand Piano", "Honky-tonk Piano", "Electric Piano 1", "Electric Piano 2", "Harpsichord", "Clavinet",
    "Celesta", "Glockenspiel", "Music Box", "Vibraphone", "Marimba", "Xylophone", "Tubular Bells", "Dulcimer",
    "Drawbar Organ", "Percussive Organ", "Rock Organ", "Church Organ", "Reed Organ", "Accordion", "Harmonica", "Tango Accordion",
    "Nylon Guitar", "Steel Guitar", "Jazz Guitar", "Clean Guitar", "Muted Guitar", "Overdriven Guitar", "Distortion Guitar", "Guitar Harmonics",
    "Acoustic Bass", "Fingered Bass", "Picked Bass", "Fretless Bass", "Slap Bass 1", "Slap Bass 2", "Synth Bass 1", "Synth Bass 2",
    "Violin", "Viola", "Cello", "Contrabass", "Tremolo Strings", "Pizzicato Strings", "Orchestral Harp", "Timpani",
    "String Ensemble 1", "String Ensemble 2", "Synth Strings 1", "Synth Strings 2", "Choir Aahs", "Voice Oohs", "Synth Voice", "Orchestra Hit",
    "Trumpet", "Trombone", "Tuba", "Muted Trumpet", "French Horn", "Brass Section", "Synth Brass 1", "Synth Brass 2",
    "Soprano Sax", "Alto Sax", "Tenor Sax", "Baritone Sax", "Oboe", "English Horn", "Bassoon", "Clarinet",
    "Piccolo", "Flute", "Recorder", "Pan Flute", "Blown Bottle", "Shakuhachi", "Whistle", "Ocarina",
    "Square Lead", "Sawtooth Lead", "Calliope Lead", "Chiff Lead", "Charang Lead", "Voice Lead", "Fifths Lead", "Bass + Lead",
    "New Age Pad", "Warm Pad", "Polysynth Pad", "Choir Pad", "Bowed Pad", "Metallic Pad", "Halo Pad", "Sweep Pad",
    "Rain", "Soundtrack", "Crystal", "Atmosphere", "Brightness", "Goblins", "Echoes", "Sci-fi",
    "Sitar", "Banjo", "Shamisen", "Koto", "Kalimba", "Bagpipe", "Fiddle", "Shanai",
    "Tinkle Bell", "Agogo", "Steel Drums", "Woodblock", "Taiko Drum", "Melodic Tom", "Synth Drum", "Reverse Cymbal",
    "Guitar Fret Noise", "Breath Noise", "Seashore", "Bird Tweet", "Telephone Ring", "Helicopter", "Applause", "Gunshot",
];
