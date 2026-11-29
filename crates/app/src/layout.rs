//! Tab page layout: measures flowed into justified systems.
use gp_core::*;

pub const LEFT: f64 = 36.0;
pub const RIGHT: f64 = 12.0;
pub const TOP: f64 = 16.0;
pub const STRING_GAP: f64 = 13.0;
pub const ABOVE: f64 = 34.0; // marker / numbers / effects lane
pub const BELOW: f64 = 34.0; // rhythm stems
pub const PAD: f64 = 12.0; // inside a measure, before first / after last beat
/// Standard notation: distance between staff lines, and the whole block
/// (staff + room for ledger lines) placed above the tab when enabled.
pub const NOTE_GAP: f64 = 7.0;
pub const NOTE_BLOCK: f64 = 92.0;
/// Space for the clef at the start of every system (notation only).
pub const CLEF_W: f64 = 26.0;
pub const KEY_ACC_W: f64 = 7.0;
/// Room for a time signature (two digits fit).
pub const TS_W: f64 = 24.0;

#[derive(Clone, Debug)]
pub struct MeasureBox {
    pub header: usize,
    pub x: f64,
    pub w: f64,
    pub show_ts: bool,
    /// Extra room at the left for clef / key signature (notation).
    pub prefix: f64,
    /// Draw clef (first bar of a system) / key signature here.
    pub show_clef: bool,
    pub show_key: bool,
}

impl MeasureBox {
    pub fn inner_x(&self) -> f64 {
        self.x + PAD + self.prefix + if self.show_ts { TS_W } else { 0.0 }
    }
    pub fn inner_w(&self) -> f64 {
        (self.x + self.w - PAD - self.inner_x()).max(1.0)
    }
    pub fn x_at(&self, frac: f64) -> f64 {
        self.inner_x() + frac.clamp(0.0, 1.0) * self.inner_w()
    }
}

fn key_w_max(song: &Song) -> f64 {
    let k = song.measure_headers.iter().map(|h| h.key.unsigned_abs()).max().unwrap_or(0) as f64;
    k * KEY_ACC_W + if k > 0.0 { 4.0 } else { 0.0 }
}

#[derive(Clone, Debug)]
pub struct System {
    /// y of the first (highest) string line.
    pub y: f64,
    pub measures: Vec<MeasureBox>,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub systems: Vec<System>,
    pub strings: usize,
    pub height: f64,
    /// Height of the notation block above each tab staff (0 = notation off).
    pub note_block: f64,
}

impl Layout {
    pub fn staff_height(&self) -> f64 {
        (self.strings.max(1) - 1) as f64 * STRING_GAP
    }

    /// y of the top line of the notation staff of a system.
    pub fn note_top(&self, sys: &System) -> f64 {
        sys.y - ABOVE - self.note_block + 30.0
    }

    pub fn new(song: &Song, track: usize, width: f64, notation: bool) -> Layout {
        let Some(tr) = song.tracks.get(track) else { return Layout::default() };
        let note_block = if notation && !tr.percussion { NOTE_BLOCK } else { 0.0 };
        let strings = tr.strings.len().max(1);
        let staff = (strings - 1) as f64 * STRING_GAP;
        let sys_h = ABOVE + note_block + staff + BELOW + 8.0;
        let avail = (width - LEFT - RIGHT).max(200.0)
            - if note_block > 0.0 { CLEF_W + key_w_max(song) } else { 0.0 };

        let mut prev_ts = None;
        let natural: Vec<(f64, bool)> = song
            .measure_headers
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let show_ts = prev_ts != Some(h.time_signature);
                prev_ts = Some(h.time_signature);
                let shortest = tr.measures.get(i).into_iter()
                    .flat_map(|m| m.voices.iter())
                    .flat_map(|v| v.beats.iter())
                    .filter(|b| b.status != BeatStatus::Empty)
                    .map(|b| b.duration.ticks())
                    .min()
                    .unwrap_or(QUARTER)
                    .max(QUARTER / 16);
                let per_q = (24.0 * QUARTER as f64 / shortest as f64).clamp(34.0, 120.0);
                let w = 2.0 * PAD + h.length() as f64 / QUARTER as f64 * per_q + if show_ts { TS_W } else { 0.0 };
                (w, show_ts)
            })
            .collect();

        let key_w = |k: i8| k.unsigned_abs() as f64 * KEY_ACC_W + if k != 0 { 4.0 } else { 0.0 };
        let mut systems = Vec::new();
        let mut row: Vec<(usize, f64, bool)> = Vec::new();
        let mut row_w = 0.0;
        let flush = |row: &mut Vec<(usize, f64, bool)>, row_w: f64, last: bool, systems: &mut Vec<System>| {
            if row.is_empty() {
                return;
            }
            let scale = if last && row_w < avail * 0.7 { 1.0 } else { avail / row_w };
            let y = TOP + ABOVE + note_block + systems.len() as f64 * sys_h;
            let mut x = LEFT;
            let measures = row
                .drain(..)
                .enumerate()
                .map(|(k, (header, w, show_ts))| {
                    // Notation: clef + key signature open every system; key changes get their own.
                    let hk = song.measure_headers[header].key;
                    let key_changed = header == 0 || song.measure_headers[header - 1].key != hk;
                    let (show_clef, show_key) = (note_block > 0.0 && k == 0, note_block > 0.0 && (k == 0 || key_changed));
                    let prefix = if show_clef { CLEF_W } else { 0.0 } + if show_key { key_w(hk) } else { 0.0 };
                    let mb = MeasureBox { header, x, w: w * scale + prefix, show_ts, prefix, show_clef, show_key };
                    x += w * scale + prefix;
                    mb
                })
                .collect();
            systems.push(System { y, measures });
        };
        for (i, &(w, ts)) in natural.iter().enumerate() {
            let w = w.min(avail);
            if row_w + w > avail && !row.is_empty() {
                flush(&mut row, row_w, false, &mut systems);
                row_w = 0.0;
            }
            row.push((i, w, ts));
            row_w += w;
        }
        flush(&mut row, row_w, true, &mut systems);
        let height = TOP + systems.len() as f64 * sys_h + 16.0;
        Layout { systems, strings, height, note_block }
    }

    pub fn find(&self, header: usize) -> Option<(&System, &MeasureBox)> {
        self.systems.iter().find_map(|s| s.measures.iter().find(|m| m.header == header).map(|m| (s, m)))
    }

    /// Measure and fraction under a click.
    pub fn hit(&self, x: f64, y: f64) -> Option<(usize, f64)> {
        let sys = self.systems.iter().find(|s| y >= s.y - ABOVE - self.note_block && y <= s.y + self.staff_height() + BELOW)?;
        let m = sys.measures.iter().find(|m| x >= m.x && x < m.x + m.w)?;
        Some((m.header, ((x - m.inner_x()) / m.inner_w()).clamp(0.0, 0.999)))
    }
}
