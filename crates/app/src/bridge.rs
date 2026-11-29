//! QML-facing `Score` item: owns the song, the player and paints the tab.
use crate::layout::{self, Layout};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QColor, QFont, QPainterPath, QLineF, QPainter, QPen, QPoint, QPointF, QRect, QRectF, QString, QStringList};
use gp_audio::{Player, Schedule};
use gp_core::*;
use gp_core::{flag_level, Cursor, FlagLevel, TrackSpec, PALETTE_FLAGS};
use std::sync::Arc;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qcolor.h");
        type QColor = cxx_qt_lib::QColor;
        include!("cxx-qt-lib/qpainter.h");
        type QPainter = cxx_qt_lib::QPainter;
        include!(<QtQuick/QQuickPaintedItem>);
        type QQuickPaintedItem;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickPaintedItem]
        #[qproperty(QString, title)]
        #[qproperty(QString, path)]
        #[qproperty(i32, tempo)]
        #[qproperty(bool, loaded)]
        #[qproperty(bool, playing)]
        #[qproperty(bool, looping)]
        #[qproperty(bool, modified)]
        #[qproperty(QString, edit_state, cxx_name = "editState")]
        #[qproperty(bool, can_undo, cxx_name = "canUndo")]
        #[qproperty(bool, can_redo, cxx_name = "canRedo")]
        #[qproperty(QString, status)]
        #[qproperty(QString, error)]
        #[qproperty(QString, sound_error, cxx_name = "soundError")]
        #[qproperty(QString, sound_font, cxx_name = "soundFont")]
        #[qproperty(QStringList, recent)]
        #[qproperty(QString, track_info, cxx_name = "trackInfo")]
        #[qproperty(i32, current_bar, cxx_name = "currentBar")]
        #[qproperty(QString, bar_info, cxx_name = "barInfo")]
        #[qproperty(i32, master_volume, cxx_name = "masterVolume", READ, NOTIFY)]
        #[qproperty(i32, track, READ, NOTIFY)]
        #[qproperty(f64, content_height, cxx_name = "contentHeight")]
        #[qproperty(f64, cursor_y, cxx_name = "cursorY")]
        #[qproperty(f64, scroll_y, cxx_name = "scrollY")]
        #[qproperty(bool, notation)]
        #[qproperty(f64, zoom)]
        #[qproperty(f64, view_h, cxx_name = "viewHeight")]
        #[qproperty(QColor, fg)]
        #[qproperty(QColor, bg)]
        #[qproperty(QColor, accent)]
        type Score = super::ScoreRust;

        #[cxx_override]
        unsafe fn paint(self: Pin<&mut Score>, painter: *mut QPainter);

        #[inherit]
        fn update(self: Pin<&mut Score>);

        #[qinvokable]
        fn open(self: Pin<&mut Score>, path: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "clearRecent"]
        fn clear_recent(self: Pin<&mut Score>);
        #[qinvokable]
        #[cxx_name = "gmNames"]
        fn gm_names(self: &Score) -> QStringList;
        #[qinvokable]
        #[cxx_name = "initSound"]
        fn init_sound(self: Pin<&mut Score>);
        #[qinvokable]
        #[cxx_name = "chooseSoundFont"]
        fn choose_sound_font(self: Pin<&mut Score>, path: &QString) -> bool;
        #[qinvokable]
        fn relayout(self: Pin<&mut Score>, width: f64);
        #[qinvokable]
        #[cxx_name = "togglePlay"]
        fn toggle_play(self: Pin<&mut Score>);
        #[qinvokable]
        fn stop(self: Pin<&mut Score>);
        #[qinvokable]
        fn tick(self: Pin<&mut Score>);
        #[qinvokable]
        #[cxx_name = "clickAt"]
        fn click_at(self: Pin<&mut Score>, x: f64, y: f64, extend: bool);
        #[qinvokable]
        #[cxx_name = "contextAt"]
        fn context_at(self: Pin<&mut Score>, x: f64, y: f64);
        #[qinvokable]
        #[cxx_name = "selectTrack"]
        fn select_track(self: Pin<&mut Score>, i: i32);
        #[qinvokable]
        #[cxx_name = "dragTo"]
        fn drag_to(self: Pin<&mut Score>, x: f64, y: f64);
        #[qinvokable]
        #[cxx_name = "setLoop"]
        fn set_loop(self: Pin<&mut Score>, on: bool);
        #[qinvokable]
        #[cxx_name = "setMute"]
        fn set_mute(self: Pin<&mut Score>, i: i32, v: bool);
        #[qinvokable]
        #[cxx_name = "setSolo"]
        fn set_solo(self: Pin<&mut Score>, i: i32, v: bool);
        #[qinvokable]
        #[cxx_name = "setVolume"]
        fn set_volume(self: Pin<&mut Score>, i: i32, v: f64);
        #[qinvokable]
        #[cxx_name = "setPan"]
        fn set_pan(self: Pin<&mut Score>, i: i32, v: f64);
        #[qinvokable]
        #[cxx_name = "commitMix"]
        fn commit_mix(self: Pin<&mut Score>);
        #[qinvokable]
        #[cxx_name = "moveTrack"]
        fn move_track(self: Pin<&mut Score>, dir: i32);
        #[qinvokable]
        #[cxx_name = "setMasterVolume"]
        fn set_master_volume(self: Pin<&mut Score>, v: i32);
        #[qinvokable]
        #[cxx_name = "trackProperties"]
        fn track_properties(self: &Score, i: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "trackHasNotes"]
        fn track_has_notes(self: &Score, i: i32) -> bool;
        #[qinvokable]
        #[cxx_name = "applyTrack"]
        fn apply_track(self: Pin<&mut Score>, i: i32, name: &QString, percussion: bool, tuning: &QString,
            capo: i32, frets: i32, program: i32, color: &QString, twelve: bool);
        #[qinvokable]
        #[cxx_name = "previewSound"]
        fn preview_sound(self: &Score, program: i32, percussion: bool, tuning: &QString);
        #[qinvokable]
        #[cxx_name = "removeTrack"]
        fn remove_track(self: Pin<&mut Score>, i: i32);
        #[qinvokable]
        #[cxx_name = "renameTrack"]
        fn rename_track(self: Pin<&mut Score>, i: i32, name: &QString);
        #[qinvokable]
        #[cxx_name = "jumpTo"]
        fn jump_to(self: Pin<&mut Score>, track: i32, bar: i32);
        #[qinvokable]
        #[cxx_name = "setMetronome"]
        fn set_metronome(self: Pin<&mut Score>, on: bool);
        #[qinvokable]
        #[cxx_name = "setCountIn"]
        fn set_count_in(self: Pin<&mut Score>, on: bool);
        #[qinvokable]
        #[cxx_name = "setSpeed"]
        fn set_speed(self: Pin<&mut Score>, bpm: i32);
        #[qinvokable]
        fn save(self: Pin<&mut Score>) -> bool;
        #[qinvokable]
        #[cxx_name = "configValue"]
        fn config_value(self: &Score, key: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setConfigValue"]
        fn set_config_value(self: &Score, key: &QString, value: &QString);
        #[qinvokable]
        fn key(self: Pin<&mut Score>, key: i32, text: &QString, modifiers: i32) -> bool;
        #[qinvokable]
        #[cxx_name = "editOp"]
        fn edit_op(self: Pin<&mut Score>, op: &QString);
        #[qinvokable]
        fn undo(self: Pin<&mut Score>);
        #[qinvokable]
        fn redo(self: Pin<&mut Score>);
        #[qinvokable]
        #[cxx_name = "saveAs"]
        fn save_as(self: Pin<&mut Score>, path: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "newSong"]
        fn new_song(self: Pin<&mut Score>);
        /// Title, subtitle, artist, album, words, music, copyright, tab author, instructions, notice (lines).
        #[qinvokable]
        #[cxx_name = "songInfo"]
        fn song_info(self: &Score) -> QStringList;
        #[qinvokable]
        #[cxx_name = "setSongInfo"]
        fn set_song_info(self: Pin<&mut Score>, info: &QStringList);
    }

    // QQuickPaintedItem wants a QQuickItem* parent, so construct the base without one.
    impl cxx_qt::Constructor<(), BaseArguments = ()> for Score {}
}

impl cxx_qt::Initialize for qobject::Score {
    fn initialize(self: Pin<&mut Self>) {}
}

pub struct ScoreRust {
    title: QString,
    path: QString,
    tempo: i32,
    loaded: bool,
    playing: bool,
    looping: bool,
    modified: bool,
    edit_state: QString,
    can_undo: bool,
    can_redo: bool,
    status: QString,
    error: QString,
    sound_error: QString,
    sound_font: QString,
    recent: QStringList,
    track_info: QString,
    current_bar: i32,
    bar_info: QString,
    master_volume: i32,
    track: i32,
    content_height: f64,
    cursor_y: f64,
    scroll_y: f64,
    notation: bool,
    /// View scale (1.0 = 100 %); the layout works in unscaled units.
    zoom: f64,
    view_h: f64,
    fg: QColor,
    bg: QColor,
    accent: QColor,

    song: Option<Song>,
    layout: Layout,
    width: f64,
    player: Option<Player>,
    sched: Arc<Schedule>,
    /// (header, fraction) of the play cursor.
    cursor: Option<(usize, f64)>,
    /// Selected measure range (inclusive header indices).
    /// Other end of a range selection (None = just the edit cursor).
    anchor: Option<Cursor>,
    edit: Cursor,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    /// Last typed fret digit, for two-digit entry.
    typed: Option<(Cursor, i32, std::time::Instant)>,
    /// Playback speed factor and metronome, kept for a new player (SoundFont change).
    speed: f64,
    metronome: bool,
    count_in: bool,
}

impl Default for ScoreRust {
    fn default() -> Self {
        Self {
            title: QString::default(),
            path: QString::default(),
            tempo: 120,
            loaded: false,
            playing: false,
            looping: false,
            modified: false,
            edit_state: QString::default(),
            can_undo: false,
            can_redo: false,
            status: QString::default(),
            error: QString::default(),
            sound_error: QString::default(),
            sound_font: QString::default(),
            recent: QStringList::default(),
            track_info: QString::from("[]"),
            current_bar: 0,
            bar_info: QString::from("{}"),
            master_volume: 100,
            track: 0,
            content_height: 0.0,
            cursor_y: 0.0,
            scroll_y: 0.0,
            notation: false,
            zoom: 1.0,
            view_h: 2000.0,
            fg: QColor::from_rgb(0, 0, 0),
            bg: QColor::from_rgb(255, 255, 255),
            accent: QColor::from_rgb(61, 174, 233),
            song: None,
            layout: Layout::default(),
            width: 800.0,
            player: None,
            sched: Arc::new(Schedule::default()),
            cursor: None,
            anchor: None,
            edit: Cursor { string: 1, ..Default::default() },
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            typed: None,
            speed: 1.0,
            metronome: false,
            count_in: false,
        }
    }
}

/// Text for a JSON string literal: quotes and backslashes escaped, control characters as spaces.
fn esc(s: &str) -> String {
    s.chars().flat_map(|c| match c {
        '"' => vec!['\\', '"'],
        '\\' => vec!['\\', '\\'],
        c if (c as u32) < 0x20 => vec![' '],
        c => vec![c],
    }).collect()
}

fn fmt_time(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl qobject::Score {
    fn open(mut self: Pin<&mut Self>, path: &QString) -> bool {
        let path = path.to_string();
        let song = match gp_core::load(&path) {
            Ok(s) => s,
            Err(e) => {
                self.as_mut().set_error(QString::from(&crate::i18n("Could not open %1: %2", &[&path, &e.to_string()])));
                return false;
            }
        };
        self.as_mut().set_error(QString::default());
        self.as_mut().remember_file(Some(&path));
        self.as_mut().set_song(song, &path);
        true
    }

    fn new_song(mut self: Pin<&mut Self>) {
        let spec = gp_core::TrackSpec {
            name: crate::i18n("Guitar", &[]),
            percussion: false,
            tuning: vec![64, 59, 55, 50, 45, 40],
            capo: 0,
            frets: 24,
            program: 27,
            color: gp_core::Color { r: 255, g: 0, b: 0 },
            twelve_string: false,
        };
        self.as_mut().set_song(Song::blank(&spec), "");
    }

    /// Title for the window: the song's, else the file name, else "Untitled".
    fn refresh_title(mut self: Pin<&mut Self>) {
        let t = self.song.as_ref().map(|s| s.title.trim().to_string()).filter(|t| !t.is_empty())
            .or_else(|| std::path::Path::new(&self.path.to_string()).file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| crate::i18n("Untitled", &[]));
        self.as_mut().set_title(QString::from(&t));
    }

    fn song_info(&self) -> QStringList {
        let mut q = QStringList::default();
        if let Some(s) = &self.song {
            for f in [&s.title, &s.subtitle, &s.artist, &s.album, &s.words, &s.music, &s.copyright, &s.tab_author, &s.instructions] {
                q.append(QString::from(f));
            }
            q.append(QString::from(&s.notice.join("\n")));
        }
        q
    }

    fn set_song_info(mut self: Pin<&mut Self>, info: &QStringList) {
        let v: Vec<String> = info.iter().map(|x| x.to_string()).collect();
        if v.len() != 10 || self.song_info().iter().map(|x| x.to_string()).eq(v.iter().cloned()) {
            return;
        }
        self.as_mut().mutate(Undo::Song, move |s, _| {
            for (f, x) in [&mut s.title, &mut s.subtitle, &mut s.artist, &mut s.album, &mut s.words, &mut s.music,
                           &mut s.copyright, &mut s.tab_author, &mut s.instructions].into_iter().zip(&v) {
                *f = x.trim().to_string();
            }
            s.notice = v[9].lines().map(str::to_string).filter(|l| !l.trim().is_empty()).collect();
        });
    }

    /// Show `song` (from `path`, empty for a new one) with a fresh cursor, history and player.
    fn set_song(mut self: Pin<&mut Self>, song: Song, path: &str) {
        self.as_mut().init_sound();
        let sched = Arc::new(gp_audio::build(&song));
        if let Some(p) = &self.player {
            p.stop();
            p.load(sched.clone());
        }
        {
            let mut r = self.as_mut().rust_mut();
            r.sched = sched;
            r.song = Some(song);
            r.speed = 1.0;
            r.cursor = None;
            r.anchor = None;
            r.edit = Cursor { string: 1, ..Default::default() };
            r.undo_stack.clear();
            r.redo_stack.clear();
            r.typed = None;
        }
        self.as_mut().set_modified(false);
        self.as_mut().set_can_undo(false);
        self.as_mut().set_can_redo(false);
        self.as_mut().set_path(QString::from(path));
        self.as_mut().refresh_title();
        let tempo = self.song.as_ref().map_or(120, |s| s.tempo.max(1));
        self.as_mut().set_tempo(tempo);
        self.as_mut().set_track_info(QString::from("[]"));
        self.as_mut().refresh_tracks();
        self.sync_player();
        self.as_mut().set_looping(false);
        self.as_mut().set_playing(false);
        self.as_mut().set_loaded(true);
        self.as_mut().select_track(0);
        self.as_mut().tick();
    }

    /// Recently used files (newest first), stored in KConfig as one path per line.
    fn remember_file(mut self: Pin<&mut Self>, path: Option<&str>) {
        let mut list: Vec<String> = crate::config::get("RecentFiles").unwrap_or_default()
            .lines().map(str::to_string).filter(|p| !p.is_empty()).collect();
        if let Some(p) = path {
            let abs = std::fs::canonicalize(p).map(|x| x.to_string_lossy().into_owned()).unwrap_or_else(|_| p.to_string());
            list.retain(|x| *x != abs);
            list.insert(0, abs);
            list.truncate(10);
            crate::config::set("RecentFiles", &list.join("\n"));
        }
        let mut q = QStringList::default();
        for p in list.iter().filter(|p| std::path::Path::new(p).exists()) {
            q.append(QString::from(p));
        }
        self.as_mut().set_recent(q);
    }

    fn gm_names(&self) -> QStringList {
        let mut q = QStringList::default();
        for n in gp_core::GM_NAMES { q.append(QString::from(n)); }
        q
    }

    fn clear_recent(mut self: Pin<&mut Self>) {
        crate::config::set("RecentFiles", "");
        self.as_mut().set_recent(QStringList::default());
    }

    /// Create the synth + player once, from the configured or an auto-detected SoundFont.
    fn init_sound(mut self: Pin<&mut Self>) {
        if self.recent.is_empty() {
            self.as_mut().remember_file(None);
        }
        if self.player.is_some() || !self.sound_error.is_empty() {
            return;
        }
        let sf = crate::config::get("SoundFont")
            .map(std::path::PathBuf::from)
            .filter(|p| p.exists())
            .or_else(gp_audio::find_soundfont);
        let Some(sf) = sf else {
            self.as_mut().set_sound_error(QString::from(&crate::i18n("No SoundFont found. Install one, for example the package soundfont-fluid.", &[])));
            return;
        };
        match gp_audio::Synth::new(&sf, true) {
            Ok(s) => {
                self.as_mut().rust_mut().player = Some(Player::new(s));
                self.as_mut().set_sound_font(QString::from(&sf.to_string_lossy().into_owned()));
            }
            Err(e) => self.as_mut().set_sound_error(QString::from(&e.to_string())),
        }
    }

    fn choose_sound_font(mut self: Pin<&mut Self>, path: &QString) -> bool {
        let path = path.to_string();
        let synth = match gp_audio::Synth::new(path.as_ref(), true) {
            Ok(s) => s,
            Err(e) => {
                self.as_mut().set_error(QString::from(&e.to_string()));
                return false;
            }
        };
        // Drop the old player (and its audio output) before starting the new one.
        self.as_mut().rust_mut().player = None;
        let player = Player::new(synth);
        player.load(self.sched.clone());
        self.as_mut().rust_mut().player = Some(player);
        self.sync_player();
        crate::config::set("SoundFont", &path);
        self.as_mut().set_error(QString::default());
        self.as_mut().set_sound_error(QString::default());
        self.as_mut().set_sound_font(QString::from(&path));
        self.as_mut().set_playing(false);
        self.as_mut().set_looping(false);
        true
    }

    fn relayout(mut self: Pin<&mut Self>, width: f64) {
        let layout = match &self.song {
            Some(s) => Layout::new(s, self.track as usize, width / self.z(), self.notation),
            None => Layout::default(),
        };
        let h = layout.height * self.z();
        {
            let mut r = self.as_mut().rust_mut();
            r.width = width;
            r.layout = layout;
        }
        self.as_mut().set_content_height(h);
        self.as_mut().refresh_state();
        self.as_mut().update_cursor_y();
        self.update();
    }

    /// Zoom factor, kept in a sane range.
    fn z(&self) -> f64 {
        self.zoom.clamp(0.25, 4.0)
    }

    fn select_track(mut self: Pin<&mut Self>, i: i32) {
        let n = self.song.as_ref().map_or(0, |s| s.tracks.len()) as i32;
        let i = i.clamp(0, (n - 1).max(0));
        if self.track != i {
            self.as_mut().rust_mut().track = i;
            self.as_mut().rust_mut().edit.track = i as usize;
            self.as_mut().track_changed();
        }
        let w = self.width;
        self.relayout(w);
    }

    fn toggle_play(mut self: Pin<&mut Self>) {
        let Some(p) = &self.player else { return };
        if p.is_playing() {
            p.pause();
        } else {
            p.play();
        }
        let on = p.is_playing();
        self.as_mut().set_playing(on);
    }

    fn stop(mut self: Pin<&mut Self>) {
        if let Some(p) = &self.player {
            p.stop();
        }
        self.as_mut().set_playing(false);
        self.tick();
    }

    /// Called by a QML timer: sync cursor + status from the player.
    fn tick(mut self: Pin<&mut Self>) {
        let (pos, playing) = match &self.player {
            Some(p) => (p.position(), p.is_playing()),
            None => (0.0, false),
        };
        if self.playing != playing {
            self.as_mut().set_playing(playing);
        }
        let sched = self.sched.clone();
        let cursor = sched.position(pos).map(|(i, f)| (sched.measures[i].header, f));
        let bar = cursor.map_or(0, |c| c.0 + 1);
        let nbars = self.song.as_ref().map_or(0, |s| s.measure_headers.len());
        let status = crate::i18n("Bar %1/%2   %3 / %4", &[&bar.to_string(), &nbars.to_string(), &fmt_time(pos), &fmt_time(sched.length)]);
        if self.status.to_string() != status {
            self.as_mut().set_status(QString::from(&status));
        }
        let bar = if playing { cursor.map_or(0, |c| c.0) } else { self.edit.measure } as i32;
        if bar != self.current_bar {
            self.as_mut().set_current_bar(bar);
        }
        if cursor != self.cursor {
            self.as_mut().rust_mut().cursor = cursor;
            self.as_mut().update_cursor_y();
            self.update();
        }
    }

    fn update_cursor_y(mut self: Pin<&mut Self>) {
        let y = self.cursor.and_then(|(h, _)| self.layout.find(h)).map(|(s, _)| (s.y - layout::ABOVE - self.layout.note_block) * self.z());
        if let Some(y) = y {
            if (y - self.cursor_y).abs() > 0.5 {
                self.as_mut().set_cursor_y(y);
            }
        }
    }

    /// Right click: moves the edit cursor there, but keeps a range selection for the menu to act on.
    fn context_at(self: Pin<&mut Self>, x: f64, y: f64) {
        if self.anchor.is_none() {
            self.click_at(x, y, false);
        }
    }

    fn click_at(mut self: Pin<&mut Self>, x: f64, y: f64, extend: bool) {
        let z = self.z();
        let (x, sy) = (x / z, (y + self.scroll_y) / z);
        let Some((h, frac)) = self.layout.hit(x, sy) else { return };
        // Shift-click extends the selection from the current cursor.
        let anchor = if extend { Some(self.anchor.unwrap_or(self.edit)) } else { None };
        self.as_mut().rust_mut().anchor = anchor;
        self.as_mut().place_edit_cursor(x, sy, h);
        let sched = self.sched.clone();
        if let Some(p) = &self.player {
            // Seek to the clicked spot inside the first time this bar plays.
            if let Some(m) = sched.measures.iter().find(|m| m.header == h) {
                p.seek(m.start + frac * (m.end - m.start));
            }
        }
        if self.looping {
            self.as_mut().set_loop(true);
        }
        self.as_mut().tick();
        self.update();
    }

    fn set_loop(mut self: Pin<&mut Self>, on: bool) {
        let range = if on {
            let sched = &self.sched;
            let (a, b) = self.sel_measures();
            let start = sched.measures.iter().find(|m| m.header == a).map(|m| m.start);
            let end = sched.measures.iter().filter(|m| m.header == b).find(|m| start.is_some_and(|s| m.end > s)).map(|m| m.end);
            start.zip(end)
        } else {
            None
        };
        if let Some(p) = &self.player {
            p.set_loop(range);
        }
        self.as_mut().set_looping(on);
    }

    fn set_mute(mut self: Pin<&mut Self>, i: i32, v: bool) {
        if let Some(t) = self.as_mut().rust_mut().song.as_mut().and_then(|s| s.tracks.get_mut(i as usize)) {
            t.mute = v;
        }
        if let Some(p) = &self.player { p.set_track_mute(i as usize, v); }
        self.as_mut().set_modified(true);
        self.refresh_tracks();
    }

    fn set_solo(mut self: Pin<&mut Self>, i: i32, v: bool) {
        if let Some(t) = self.as_mut().rust_mut().song.as_mut().and_then(|s| s.tracks.get_mut(i as usize)) {
            t.solo = v;
        }
        if let Some(p) = &self.player { p.set_track_solo(i as usize, v); }
        self.as_mut().set_modified(true);
        self.refresh_tracks();
    }

    /// Live volume (0–127); saved into the track and applied on `commitMix`.
    fn set_volume(mut self: Pin<&mut Self>, i: i32, v: f64) {
        let v = v.round().clamp(0.0, 127.0) as u8;
        let Some(perc) = self.as_mut().rust_mut().song.as_mut().and_then(|s| s.tracks.get_mut(i as usize)).map(|t| {
            t.channel.volume = v;
            t.percussion
        }) else { return };
        if let Some(p) = &self.player { p.set_track_cc(i as usize, 7, gp_audio::seq::trim_vol(v, perc)); }
    }

    /// Live pan (0 = left, 64 = centre, 127 = right).
    fn set_pan(mut self: Pin<&mut Self>, i: i32, v: f64) {
        let v = v.round().clamp(0.0, 127.0) as u8;
        if let Some(t) = self.as_mut().rust_mut().song.as_mut().and_then(|s| s.tracks.get_mut(i as usize)) {
            t.channel.balance = v;
        }
        if let Some(p) = &self.player { p.set_track_cc(i as usize, 10, v); }
    }

    /// After a volume/pan drag: rebuild playback so seeking keeps the new mix.
    fn commit_mix(mut self: Pin<&mut Self>) {
        let sched = Arc::new(self.song.as_ref().map(gp_audio::build).unwrap_or_default());
        if let Some(p) = &self.player { p.reload(sched.clone()); }
        self.as_mut().rust_mut().sched = sched;
        self.as_mut().set_modified(true);
        self.refresh_tracks();
    }

    /// Current settings of track `i` as JSON for the track dialog.
    fn track_properties(&self, i: i32) -> QString {
        let Some(t) = self.song.as_ref().and_then(|s| s.tracks.get(i as usize)) else { return QString::from("{}") };
        let tuning: Vec<String> = t.strings.iter().map(|s| s.tuning.to_string()).collect();
        QString::from(&format!(
            "{{\"name\":\"{}\",\"percussion\":{},\"tuning\":[{}],\"capo\":{},\"frets\":{},\"program\":{},\"color\":\"#{:02x}{:02x}{:02x}\",\"twelve\":{}}}",
            esc(&t.name), t.percussion, tuning.join(","), t.capo, t.fret_count, t.channel.instrument, t.color.r, t.color.g, t.color.b, t.twelve_string
        ))
    }

    fn track_has_notes(&self, i: i32) -> bool {
        self.song.as_ref().is_some_and(|s| s.track_has_notes(i as usize))
    }

    /// Create (i < 0) or change track `i` from the dialog's values.
    #[allow(clippy::too_many_arguments)]
    fn apply_track(mut self: Pin<&mut Self>, i: i32, name: &QString, percussion: bool, tuning: &QString,
        capo: i32, frets: i32, program: i32, color: &QString, twelve: bool) {
        let c = color.to_string();
        let hex = |k: usize| c.get(k..k + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0);
        let spec = TrackSpec {
            name: name.to_string(),
            percussion,
            tuning: tuning.to_string().split(',').filter_map(|x| x.trim().parse().ok()).collect(),
            capo: capo.max(0),
            frets: frets.clamp(1, 36),
            program: program.clamp(0, 127),
            color: Color { r: hex(1), g: hex(3), b: hex(5) },
            twelve_string: twelve,
        };
        if spec.tuning.is_empty() {
            return;
        }
        if i < 0 {
            let n = self.song.as_ref().map_or(0, |s| s.tracks.len());
            self.as_mut().mutate(Undo::Song, move |s, _| { s.add_track(&spec); });
            self.select_track(n as i32);
        } else {
            self.as_mut().mutate(Undo::Song, move |s, _| s.apply_track_spec(i as usize, &spec));
            let t = self.track;
            self.select_track(t);
        }
    }

    /// Play a short strum of the open strings (or a few drums) with `program`.
    fn preview_sound(&self, program: i32, percussion: bool, tuning: &QString) {
        let Some(p) = &self.player else { return };
        let keys: Vec<u8> = if percussion {
            vec![36, 42, 38, 42]
        } else {
            let mut k: Vec<u8> = tuning.to_string().split(',').filter_map(|x| x.trim().parse::<i32>().ok()).map(|n| n.clamp(0, 127) as u8).collect();
            k.reverse();
            k
        };
        p.preview_program(program.clamp(0, 127) as u8, percussion, &keys);
    }

    fn move_track(mut self: Pin<&mut Self>, dir: i32) {
        let i = self.track.max(0) as usize;
        let mut moved = None;
        self.as_mut().mutate(Undo::Song, |s, _| moved = s.move_track(i, dir));
        if let Some(j) = moved {
            self.select_track(j as i32);
        }
    }

    /// Master volume 0–100, stored in the song (GP5 master volume).
    fn set_master_volume(mut self: Pin<&mut Self>, v: i32) {
        let v = v.clamp(0, 100);
        if let Some(s) = self.as_mut().rust_mut().song.as_mut() {
            s.master_volume = v;
        }
        if let Some(p) = &self.player { p.set_master_volume(v); }
        if v != self.master_volume {
            self.as_mut().rust_mut().master_volume = v;
            self.as_mut().master_volume_changed();
            self.as_mut().set_modified(true);
        }
    }

    fn remove_track(mut self: Pin<&mut Self>, i: i32) {
        let i = i.max(0) as usize;
        self.as_mut().mutate(Undo::Song, move |s, _| s.remove_track(i));
        let t = self.track;
        self.select_track(t);
    }

    fn rename_track(mut self: Pin<&mut Self>, i: i32, name: &QString) {
        let name = name.to_string();
        self.as_mut().mutate(Undo::Song, move |s, _| s.rename_track(i.max(0) as usize, &name));
    }

    fn jump_to(mut self: Pin<&mut Self>, track: i32, bar: i32) {
        if track != self.track {
            self.as_mut().select_track(track);
        }
        let c = Cursor { track: self.track as usize, measure: bar.max(0) as usize, voice: 0, beat: 0, string: self.edit.string };
        self.as_mut().set_edit(c);
        if let (Some(p), Some(t)) = (&self.player, self.sched.time_of_measure(c.measure)) {
            p.seek(t);
        }
        self.tick();
    }

    /// Track names, mixer values and bar map as JSON for the track panel.
    fn refresh_tracks(mut self: Pin<&mut Self>) {
        let Some(song) = &self.song else { return };
        let items: Vec<String> = song.tracks.iter().enumerate().map(|(i, t)| {
            let bars: String = song.bars_with_notes(i).iter().map(|&b| if b { '1' } else { '0' }).collect();
            let p = t.channel.instrument;
            let kind = if t.percussion { "🥁" } else {
                match p { 0..=7 => "🎹", 16..=23 => "🎹", 24..=39 => "🎸", 40..=51 => "🎻", 52..=54 => "🎤", 56..=63 => "🎺", 64..=79 => "🎷", _ => "🎵" }
            };
            format!(
                "{{\"icon\":\"{}\",\"name\":\"{}\",\"mute\":{},\"solo\":{},\"volume\":{},\"pan\":{},\"bars\":\"{}\",\"color\":\"#{:02x}{:02x}{:02x}\"}}",
                kind, esc(&t.name), t.mute, t.solo, t.channel.volume, t.channel.balance, bars, t.color.r, t.color.g, t.color.b
            )
        }).collect();
        let json = format!("[{}]", items.join(","));
        let markers: Vec<String> = song.measure_headers.iter().enumerate()
            .filter_map(|(i, h)| h.marker.as_ref().map(|m| format!("[{},\"{}\"]", i, esc(&m.title))))
            .collect();
        let bar_json = format!("{{\"count\":{},\"markers\":[{}]}}", song.measure_headers.len(), markers.join(","));
        let mv = if song.master_volume > 0 { song.master_volume.min(100) } else { 100 };
        if self.bar_info.to_string() != bar_json {
            self.as_mut().set_bar_info(QString::from(&bar_json));
        }
        if self.track_info.to_string() != json {
            self.as_mut().set_track_info(QString::from(&json));
        }
        if mv != self.master_volume {
            self.as_mut().rust_mut().master_volume = mv;
            self.as_mut().master_volume_changed();
        }
    }

    /// Push mute/solo, master volume, speed and metronome into the player
    /// (after loading a song, an edit, or a new SoundFont's fresh player).
    fn sync_player(&self) {
        let Some(p) = &self.player else { return };
        for (i, t) in self.song.iter().flat_map(|s| s.tracks.iter().enumerate()) {
            p.set_track_mute(i, t.mute);
            p.set_track_solo(i, t.solo);
        }
        p.set_master_volume(self.master_volume);
        p.set_speed(self.speed);
        p.set_metronome(self.metronome);
        p.set_count_in(self.count_in);
    }

    /// KConfig [General] entries for small UI preferences.
    fn config_value(&self, key: &QString) -> QString {
        QString::from(&crate::config::get(&key.to_string()).unwrap_or_default())
    }

    fn set_config_value(&self, key: &QString, value: &QString) {
        crate::config::set(&key.to_string(), &value.to_string());
    }

    fn set_count_in(mut self: Pin<&mut Self>, on: bool) {
        self.as_mut().rust_mut().count_in = on;
        if let Some(p) = &self.player { p.set_count_in(on); }
    }

    fn set_metronome(mut self: Pin<&mut Self>, on: bool) {
        self.as_mut().rust_mut().metronome = on;
        if let Some(p) = &self.player { p.set_metronome(on); }
    }
    /// Playback tempo in BPM, relative to the song's own starting tempo.
    fn set_speed(mut self: Pin<&mut Self>, bpm: i32) {
        let speed = bpm as f64 / self.tempo.max(1) as f64;
        self.as_mut().rust_mut().speed = speed;
        if let Some(p) = &self.player { p.set_speed(speed); }
    }

    /// Save to the current path. Only .gp5 files are written in place;
    /// returns false otherwise so the UI asks for a new name.
    fn save(mut self: Pin<&mut Self>) -> bool {
        let path = self.path.to_string();
        if !path.to_lowercase().ends_with(".gp5") {
            return false;
        }
        let q = QString::from(&path);
        self.as_mut().save_as(&q)
    }

    fn save_as(mut self: Pin<&mut Self>, path: &QString) -> bool {
        let mut path = path.to_string();
        if !path.to_lowercase().ends_with(".gp5") {
            path.push_str(".gp5");
        }
        let Some(song) = &self.song else { return false };
        if let Err(e) = gp_core::save_gp5(song, &path) {
            self.as_mut().set_error(QString::from(&crate::i18n("Could not save %1: %2", &[&path, &e.to_string()])));
            return false;
        }
        self.as_mut().set_error(QString::default());
        self.as_mut().set_path(QString::from(&path));
        self.as_mut().set_modified(false);
        self.as_mut().refresh_title();
        self.as_mut().remember_file(Some(&path));
        true
    }

    unsafe fn paint(self: Pin<&mut Self>, painter: *mut QPainter) {
        let Some(painter) = painter.as_mut() else { return };
        let mut p = Pin::new_unchecked(painter);
        p.as_mut().set_render_hint(cxx_qt_lib::QPainterRenderHint::Antialiasing, true);
        p.as_mut().set_render_hint(cxx_qt_lib::QPainterRenderHint::TextAntialiasing, true);
        let r = self.rust();
        let z = self.z();
        let (vw, vh) = (r.width, r.view_h);
        // Draw in layout units: the window maps the visible part of the score
        // (scaled by the zoom) onto the item.
        let top = r.scroll_y / z;
        p.as_mut().set_window(&QRect::new(0, top.round() as i32, (vw / z).round() as i32, (vh / z).round() as i32));
        p.as_mut().set_viewport(&QRect::new(0, 0, vw.round() as i32, vh.round() as i32));
        if let Some(song) = &r.song {
            Painter::new(p, r).draw(song, top, top + vh / z);
        }
    }
}

/// What an edit may change, i.e. what its undo step must save.
enum Undo {
    No,
    /// Bars `first..=last` of the edit track (note, beat and bar-flag edits).
    Bars(usize, usize),
    /// Tracks or the bar structure.
    Song,
}

const KEY_LEFT: i32 = 0x0100_0012;
const KEY_UP: i32 = 0x0100_0013;
const KEY_RIGHT: i32 = 0x0100_0014;
const KEY_DOWN: i32 = 0x0100_0015;
const KEY_HOME: i32 = 0x0100_0010;
const KEY_END: i32 = 0x0100_0011;
const KEY_DELETE: i32 = 0x0100_0007;
const KEY_BACKSPACE: i32 = 0x0100_0003;
const MOD_CTRL: i32 = 0x0400_0000;
const MOD_SHIFT: i32 = 0x0200_0000;

impl qobject::Score {
    /// Apply an edit, saving what `undo` says it may change.
    fn mutate(mut self: Pin<&mut Self>, undo: Undo, f: impl FnOnce(&mut Song, Cursor)) {
        let Some(song) = &self.song else { return };
        let snap = match undo {
            Undo::No => None,
            Undo::Bars(a, b) => Some(Snapshot::bars(song, self.edit.track, a, b)),
            Undo::Song => Some(Snapshot::Song(Box::new(song.clone()))),
        };
        {
            let mut r = self.as_mut().rust_mut();
            if let Some(snap) = snap {
                r.undo_stack.push(snap);
                // At most 300 steps, and few whole-song copies (each can be megabytes).
                while r.undo_stack.len() > 300 || r.undo_stack.iter().filter(|s| s.is_song()).count() > 20 {
                    r.undo_stack.remove(0);
                }
                r.redo_stack.clear();
            }
            let c = r.edit;
            if let Some(s) = r.song.as_mut() {
                f(s, c);
                s.compute_starts();
            }
        }
        self.after_edit();
    }

    fn after_edit(mut self: Pin<&mut Self>) {
        let sched = Arc::new(self.song.as_ref().map(gp_audio::build).unwrap_or_default());
        if let Some(p) = &self.player {
            p.reload(sched.clone());
        }
        self.as_mut().rust_mut().sched = sched;
        self.as_mut().clamp_edit();
        let (u, r) = (!self.undo_stack.is_empty(), !self.redo_stack.is_empty());
        self.as_mut().set_can_undo(u);
        self.as_mut().set_can_redo(r);
        self.as_mut().set_modified(true);
        self.as_mut().refresh_title();
        self.sync_player();
        self.as_mut().refresh_tracks();
        let w = self.width;
        self.as_mut().relayout(w);
        self.tick();
    }

    /// Beats in the selection (just the cursor's beat without a range).
    fn sel_beats(&self) -> Vec<Cursor> {
        match (&self.song, self.anchor) {
            (Some(song), Some(a)) => song.beats_between(a, self.edit),
            _ => vec![self.edit],
        }
    }

    /// First and last bar of the selection.
    fn sel_measures(&self) -> (usize, usize) {
        let m = self.edit.measure;
        self.anchor.map_or((m, m), |a| (a.measure.min(m), a.measure.max(m)))
    }

    /// Positions an operation of the given level acts on. With a range, note
    /// operations reach every note of every selected beat; without, only the
    /// cursor's string.
    fn targets(&self, level: FlagLevel) -> Vec<Cursor> {
        let beats = self.sel_beats();
        match level {
            FlagLevel::Note if self.anchor.is_some() => self.song.as_ref().map_or_else(Vec::new, |s| s.notes_in(&beats)),
            FlagLevel::Note => vec![self.edit],
            FlagLevel::Beat => beats,
            FlagLevel::Bar => {
                let mut b = beats;
                b.dedup_by_key(|c| c.measure);
                b
            }
        }
    }

    /// Palette state over the whole selection as JSON: every flag is
    /// 0 (none) / 1 (some) / 2 (all); duration, dynamic and triplet feel are
    /// the lists of values present.
    fn refresh_state(mut self: Pin<&mut Self>) {
        let json = (|| {
            let song = self.song.as_ref()?;
            let mut f: Vec<String> = Vec::new();
            for flag in PALETTE_FLAGS {
                let key = flag.key;
                let st: Vec<bool> = self.targets(flag.level).iter().filter_map(|&c| song.palette_flag(c, key)).collect();
                let v = if st.is_empty() || st.iter().all(|&x| !x) { 0 } else if st.iter().all(|&x| x) { 2 } else { 1 };
                f.push(format!("\"{key}\":{v}"));
            }
            let distinct = |mut v: Vec<i32>| { v.sort(); v.dedup(); format!("[{}]", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")) };
            let beats = self.sel_beats();
            let durs = beats.iter().filter_map(|&c| song.beat_at(c)).map(|b| b.duration.value as i32).collect();
            let notes = self.targets(FlagLevel::Note);
            let dyns = notes.iter().filter_map(|&c| song.note_at(c))
                .map(|n| ((n.velocity as i32 - VELOCITY_MIN as i32) / VELOCITY_STEP as i32 + 1).clamp(1, 8)).collect();
            let feels = self.targets(FlagLevel::Bar).iter().filter_map(|c| song.measure_headers.get(c.measure)).map(|h| h.triplet_feel as i32).collect();
            f.push(format!("\"duration\":{}", distinct(durs)));
            f.push(format!("\"dynamic\":{}", distinct(dyns)));
            f.push(format!("\"tripletFeel\":{}", distinct(feels)));
            f.push(format!("\"range\":{}", self.anchor.is_some()));
            // Instrument change at the cursor's beat (-1: none) and the track's own program (-1: drums).
            let ic = song.beat_at(self.edit).and_then(|b| b.mix_change.as_ref()?.instrument).unwrap_or(-1);
            let tp = song.tracks.get(self.edit.track).map_or(-1, |t| if t.percussion { -1 } else { t.channel.instrument });
            f.push(format!("\"instrChange\":{ic},\"program\":{tp}"));
            let mk = song.measure_headers.get(self.edit.measure).and_then(|h| h.marker.as_ref()).map_or("", |m| m.title.as_str());
            f.push(format!("\"marker\":\"{}\"", esc(mk)));
            let bt = song.beat_at(self.edit).and_then(|b| b.text.as_deref()).unwrap_or("");
            f.push(format!("\"beatText\":\"{}\"", esc(bt)));
            Some(format!("{{{}}}", f.join(",")))
        })()
        .unwrap_or_else(|| "{}".into());
        if self.edit_state.to_string() != json {
            self.as_mut().set_edit_state(QString::from(&json));
        }
    }

    /// Mouse drag: keep the anchor where the drag started, move the cursor.
    fn drag_to(mut self: Pin<&mut Self>, x: f64, y: f64) {
        let z = self.z();
        let (x, sy) = (x / z, (y + self.scroll_y) / z);
        let Some((h, _)) = self.layout.hit(x, sy) else { return };
        if self.anchor.is_none() {
            let e = self.edit;
            self.as_mut().rust_mut().anchor = Some(e);
        }
        self.as_mut().place_edit_cursor(x, sy, h);
        if self.anchor == Some(self.edit) {
            self.as_mut().rust_mut().anchor = None;
        }
        self.as_mut().refresh_state();
        self.update();
    }

    fn clamp_edit(mut self: Pin<&mut Self>) {
        let Some(song) = &self.song else { return };
        let mut c = self.edit;
        c.track = self.track as usize;
        c.measure = c.measure.min(song.measure_headers.len().saturating_sub(1));
        c.beat = c.beat.min(song.beat_count(c).max(1) - 1);
        let n = song.tracks.get(c.track).map_or(6, |t| t.strings.len()) as u8;
        c.string = c.string.clamp(1, n.max(1));
        self.as_mut().rust_mut().edit = c;
    }

    fn set_edit(mut self: Pin<&mut Self>, c: Cursor) {
        {
            let mut r = self.as_mut().rust_mut();
            r.edit = c;
            r.typed = None;
        }
        self.as_mut().clamp_edit();
        self.as_mut().refresh_state();
        let bar = self.edit.measure as i32;
        if !self.playing && bar != self.current_bar {
            self.as_mut().set_current_bar(bar);
        }
        let y = self.layout.find(self.edit.measure).map(|(s, _)| (s.y - layout::ABOVE - self.layout.note_block) * self.z());
        if let Some(y) = y {
            self.as_mut().set_cursor_y(y);
        }
        self.update();
    }

    fn place_edit_cursor(self: Pin<&mut Self>, x: f64, y: f64, header: usize) {
        let Some(song) = &self.song else { return };
        let Some((sys, m)) = self.layout.find(header) else { return };
        let h = &song.measure_headers[header];
        let mut c = Cursor { track: self.track as usize, measure: header, voice: 0, beat: 0, string: 1 };
        let len = h.length().max(1) as f64;
        let mut best = f64::MAX;
        for i in 0..song.beat_count(c) {
            let b = song.beat_at(Cursor { beat: i, ..c }).unwrap();
            let bx = m.x_at(b.start.saturating_sub(h.start) as f64 / len);
            if (bx - x).abs() < best {
                best = (bx - x).abs();
                c.beat = i;
            }
        }
        c.string = (((y - sys.y) / layout::STRING_GAP).round() as i32 + 1).max(1) as u8;
        self.set_edit(c);
    }

    fn preview(&self, fret: i32) {
        let (Some(song), Some(p)) = (&self.song, &self.player) else { return };
        let c = self.edit;
        let Some(t) = song.tracks.get(c.track) else { return };
        let key = if t.percussion { fret } else { t.string_tuning(c.string).unwrap_or(40) + fret + t.capo };
        p.preview(c.track, key.clamp(0, 127) as u8, VELOCITY_DEFAULT);
    }

    fn move_right(mut self: Pin<&mut Self>) {
        let Some(song) = &self.song else { return };
        let mut c = self.edit;
        let filled = song.beat_at(c).is_some_and(|b| b.status == BeatStatus::Normal);
        let full = song.voice_ticks(c) >= song.measure_headers[c.measure].length();
        let last_measure = c.measure + 1 >= song.measure_headers.len();
        if c.beat + 1 < song.beat_count(c) {
            c.beat += 1;
        } else if filled && !full {
            self.as_mut().mutate(Undo::Bars(c.measure, c.measure), |s, c| s.append_beat(c));
            c.beat += 1;
        } else if !last_measure {
            c.measure += 1;
            c.beat = 0;
        } else if filled || full {
            let n = song.measure_headers.len();
            self.as_mut().mutate(Undo::Song, move |s, _| s.insert_measure(n));
            c.measure += 1;
            c.beat = 0;
        }
        self.set_edit(c);
    }

    fn key(mut self: Pin<&mut Self>, key: i32, text: &QString, modifiers: i32) -> bool {
        if self.song.is_none() {
            return false;
        }
        let ctrl = modifiers & MOD_CTRL != 0;
        let shift = modifiers & MOD_SHIFT != 0;
        let mut c = self.edit;
        let count = self.song.as_ref().map_or(0, |s| s.beat_count(c));
        // Shift + navigation extends the selection; plain navigation drops it.
        if matches!(key, KEY_LEFT | KEY_RIGHT | KEY_HOME | KEY_END | KEY_UP | KEY_DOWN) {
            let anchor = if shift { Some(self.anchor.unwrap_or(c)) } else { None };
            self.as_mut().rust_mut().anchor = anchor;
        }
        match key {
            KEY_RIGHT if shift && !ctrl => {
                let nb = self.song.as_ref().map_or(0, |s| s.measure_headers.len());
                if c.beat + 1 < count {
                    c.beat += 1;
                } else if c.measure + 1 < nb {
                    c.measure += 1;
                    c.beat = 0;
                }
            }
            KEY_RIGHT if ctrl => {
                c.measure += 1;
                c.beat = 0;
            }
            KEY_LEFT if ctrl => {
                c.measure = c.measure.saturating_sub(1);
                c.beat = 0;
            }
            KEY_RIGHT => {
                self.move_right();
                return true;
            }
            KEY_LEFT => {
                if c.beat > 0 {
                    c.beat -= 1;
                } else if c.measure > 0 {
                    c.measure -= 1;
                    c.beat = usize::MAX;
                }
            }
            KEY_UP => c.string = c.string.saturating_sub(1).max(1),
            KEY_DOWN => c.string += 1,
            KEY_HOME if ctrl => (c.measure, c.beat) = (0, 0),
            KEY_END if ctrl => (c.measure, c.beat) = (usize::MAX, usize::MAX), // clamped to the last beat
            KEY_HOME => c.beat = 0,
            KEY_END => c.beat = count.saturating_sub(1),
            KEY_DELETE | KEY_BACKSPACE if !ctrl && !shift => {
                let (m0, m1) = self.sel_measures();
                if self.anchor.is_some() {
                    let notes = self.targets(FlagLevel::Note);
                    self.as_mut().mutate(Undo::Bars(m0, m1), move |s, _| for &c in &notes { s.delete_note(c) });
                } else {
                    self.as_mut().mutate(Undo::Bars(m0, m1), |s, c| s.delete_note(c));
                }
                return true;
            }
            _ => {
                let t = text.to_string();
                let Some(d) = t.chars().next().and_then(|ch| ch.to_digit(10)).filter(|_| t.chars().count() == 1 && !ctrl) else {
                    return false;
                };
                let d = d as i32;
                let max = self.song.as_ref().and_then(|s| s.tracks.get(c.track)).map_or(24, |t| {
                    if t.percussion { 127 } else if t.fret_count > 0 { t.fret_count.min(99) } else { 24 }
                });
                self.as_mut().rust_mut().anchor = None;
                let combine = self.typed.filter(|(tc, prev, at)| *tc == c && at.elapsed().as_millis() < 900 && prev * 10 + d <= max);
                let fret = combine.map_or(d, |(_, prev, _)| prev * 10 + d);
                self.as_mut().mutate(if combine.is_none() { Undo::Bars(c.measure, c.measure) } else { Undo::No }, move |s, c| s.set_fret(c, fret));
                self.as_mut().rust_mut().typed = Some((c, fret, std::time::Instant::now()));
                self.preview(fret);
                return true;
            }
        }
        self.as_mut().set_edit(c);
        // Jumps also move the playback position (like a click), so Play starts there.
        if matches!(key, KEY_HOME | KEY_END) {
            self.as_mut().seek_to_edit();
        }
        true
    }

    /// Move playback to the edit cursor's beat, the first time its bar plays.
    fn seek_to_edit(mut self: Pin<&mut Self>) {
        let (Some(song), Some(p)) = (&self.song, &self.player) else { return };
        let c = self.edit;
        let h = &song.measure_headers[c.measure];
        let frac = song.beat_at(c).map_or(0.0, |b| b.start.saturating_sub(h.start) as f64 / h.length().max(1) as f64);
        if let Some(m) = self.sched.measures.iter().find(|m| m.header == c.measure) {
            p.seek(m.start + frac * (m.end - m.start));
        }
        self.as_mut().tick();
        self.update();
    }

    fn edit_op(mut self: Pin<&mut Self>, op: &QString) {
        let op = op.to_string();
        // On/off flags: one rule for every palette button (see Song::toggle_flag_all).
        if let Some(level) = flag_level(&op) {
            let t = self.targets(level);
            let (m0, m1) = self.sel_measures();
            self.as_mut().mutate(Undo::Bars(m0, m1), move |s, _| s.toggle_flag_all(&t, &op));
            return;
        }
        let beats = self.sel_beats();
        let notes = self.targets(FlagLevel::Note);
        let (m0, m1) = self.sel_measures();
        let m = self.edit.measure;
        match op.as_str() {
            "longer" | "shorter" => {
                let longer = op == "longer";
                self.mutate(Undo::Bars(m0, m1), move |s, _| for &c in &beats { s.change_duration(c, longer) });
            }
            d if d.starts_with("dur:") => {
                let v: u8 = d[4..].parse().unwrap_or(4);
                self.mutate(Undo::Bars(m0, m1), move |s, _| for &c in &beats { s.set_duration(c, v) });
            }
            // instr:N sets an instrument change at the cursor's beat, instr:-1 removes it.
            d if d.starts_with("instr:") => {
                let p = d[6..].parse::<i32>().ok().filter(|&p| p >= 0);
                self.mutate(Undo::Bars(m, m), move |s, c| s.set_instrument_change(c, p));
            }
            // marker:TEXT sets the cursor bar's section marker; "marker:" removes it.
            d if d.starts_with("marker:") => {
                let t = d[7..].trim().to_string();
                self.mutate(Undo::Bars(m, m), move |s, _| s.set_marker(m, Some(t)));
            }
            // text:TEXT sets the free text at the cursor's beat; "text:" removes it.
            d if d.starts_with("text:") => {
                let t = d[5..].trim().to_string();
                self.mutate(Undo::Bars(m, m), move |s, c| s.set_beat_text(c, t));
            }
            d if d.starts_with("dyn:") => {
                let v: i32 = d[4..].parse().unwrap_or(6);
                self.mutate(Undo::Bars(m0, m1), move |s, _| for &c in &notes { s.set_dynamic(c, v) });
            }
            "semiUp" | "semiDown" | "octUp" | "octDown" => {
                let st = match op.as_str() { "semiUp" => 1, "semiDown" => -1, "octUp" => 12, _ => -12 };
                self.mutate(Undo::Bars(m0, m1), move |s, _| for &c in &notes { s.transpose_note(c, st) });
            }
            "tripletFeel" => self.mutate(Undo::Bars(m0, m1), move |s, _| for k in m0..=m1 { s.cycle_triplet_feel(k) }),
            "tieBeat" => self.mutate(Undo::Bars(m0, m1), |s, c| s.tie_beat(c)),
            "stringUp" | "stringDown" => {
                let dir = if op == "stringUp" { -1 } else { 1 };
                let mut moved = None;
                self.as_mut().mutate(Undo::Bars(m0, m1), |s, c| moved = s.shift_string(c, dir));
                if let Some(c) = moved {
                    self.set_edit(c);
                }
            }
            "insertBeat" => self.mutate(Undo::Bars(m0, m1), |s, c| s.insert_beat(c)),
            "deleteBeat" => {
                let first = beats.first().copied();
                self.as_mut().rust_mut().anchor = None;
                self.as_mut().mutate(Undo::Bars(m0, m1), move |s, _| for &c in beats.iter().rev() { s.delete_beat(c) });
                if let Some(c) = first {
                    self.set_edit(c);
                }
            }
            "insertBar" => self.mutate(Undo::Song, move |s, _| s.insert_measure(m)),
            "appendBar" => self.mutate(Undo::Song, move |s, _| s.insert_measure(m + 1)),
            "deleteBar" => {
                self.as_mut().rust_mut().anchor = None;
                self.mutate(Undo::Song, move |s, _| for k in (m0..=m1).rev() { s.delete_measure(k) });
            }
            _ => {}
        }
    }

    fn undo(self: Pin<&mut Self>) {
        self.step_history(true);
    }

    fn redo(self: Pin<&mut Self>) {
        self.step_history(false);
    }

    /// Restore the newest undo (or redo) step; what it replaces goes onto the other stack.
    fn step_history(mut self: Pin<&mut Self>, undo: bool) {
        {
            let mut r = self.as_mut().rust_mut();
            let r = &mut *r;
            let (from, to) = if undo { (&mut r.undo_stack, &mut r.redo_stack) } else { (&mut r.redo_stack, &mut r.undo_stack) };
            let (Some(snap), Some(song)) = (from.pop(), r.song.as_mut()) else { return };
            to.push(snap.restore(song));
        }
        self.after_edit();
    }
}

fn mix(a: &QColor, b: &QColor, t: f64) -> QColor {
    let m = |x: i32, y: i32| (x as f64 * (1.0 - t) + y as f64 * t).round() as i32;
    QColor::from_rgb(m(a.red(), b.red()), m(a.green(), b.green()), m(a.blue(), b.blue()))
}

/// Music-font size: one em = four staff spaces (Noto Music, SMuFL-style metrics).
const MUSIC_PX: i32 = (layout::NOTE_GAP * 4.0) as i32;
/// Note-head glyph offsets from its centre to the text origin.
const HEAD_DX: f64 = 4.2;
const HEAD_DY: f64 = 0.0;

const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

struct Painter<'a> {
    p: Pin<&'a mut QPainter>,
    r: &'a ScoreRust,
    fg: QColor,
    bg: QColor,
    dim: QColor,
    faint: QColor,
    accent: QColor,
}

impl<'a> Painter<'a> {
    fn new(p: Pin<&'a mut QPainter>, r: &'a ScoreRust) -> Self {
        Self {
            fg: r.fg.clone(),
            bg: r.bg.clone(),
            dim: mix(&r.fg, &r.bg, 0.45),
            faint: mix(&r.fg, &r.bg, 0.75),
            accent: r.accent.clone(),
            p,
            r,
        }
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, c: &QColor, w: i32) {
        let mut pen = QPen::from(c);
        pen.set_width(w);
        self.p.as_mut().set_pen(&pen);
        self.p.as_mut().draw_linef(&QLineF::new(QPointF::new(x1, y1), QPointF::new(x2, y2)));
    }

    fn fill(&mut self, x: f64, y: f64, w: f64, h: f64, c: &QColor) {
        self.p.as_mut().fill_rect(&QRectF::new(x, y, w, h), c);
    }

    fn font(&mut self, px: i32, bold: bool) {
        let mut f = QFont::default();
        f.set_pixel_size(px);
        f.set_bold(bold);
        self.p.as_mut().set_font(&f);
    }

    /// Text with its centre at x and vertical middle at y (approximate metrics).
    fn text_c(&mut self, x: f64, y: f64, s: &str, c: &QColor, px: i32, erase: bool) {
        let w = s.chars().count() as f64 * px as f64 * 0.6;
        if erase {
            let bg = self.bg.clone();
            self.fill(x - w / 2.0 - 1.5, y - px as f64 / 2.0, w + 3.0, px as f64, &bg);
        }
        self.font(px, false);
        self.p.as_mut().set_pen(&QPen::from(c));
        self.p.as_mut().draw_text(&QPoint::new((x - w / 2.0).round() as i32, (y + px as f64 * 0.36).round() as i32), &QString::from(s));
    }

    fn text(&mut self, x: f64, y: f64, s: &str, c: &QColor, px: i32, bold: bool) {
        self.font(px, bold);
        self.p.as_mut().set_pen(&QPen::from(c));
        self.p.as_mut().draw_text(&QPoint::new(x.round() as i32, y.round() as i32), &QString::from(s));
    }

    fn draw(mut self, song: &Song, top: f64, bottom: f64) {
        let r = self.r;
        let lay = &r.layout;
        let Some(tr) = song.tracks.get(r.track as usize) else { return };
        let staff = lay.staff_height();
        let (fg, dim, faint, accent) = (self.fg.clone(), self.dim.clone(), self.faint.clone(), self.accent.clone());

        for (si_idx, sys) in lay.systems.iter().enumerate() {
            let y0 = sys.y;
            // Bar numbers, markers, endings and texts sit above the notation block.
            let hy = y0 - lay.note_block;
            if y0 + staff + layout::BELOW < top || hy - layout::ABOVE > bottom {
                continue;
            }
            if lay.note_block > 0.0 {
                self.notation_system(song, tr, sys);
            }
            let x_start = sys.measures.first().map_or(layout::LEFT, |m| m.x);
            let x_end = sys.measures.last().map_or(layout::LEFT, |m| m.x + m.w);

            if si_idx == 0 {
                self.text(x_start, hy - layout::ABOVE + 2.0, &format!("♩ = {}", song.tempo), &dim, 11, true);
            }
            for (si, s) in tr.strings.iter().enumerate() {
                let y = y0 + si as f64 * layout::STRING_GAP;
                self.line(x_start, y, x_end, y, &faint, 1);
                if !tr.percussion {
                    let n = NOTE_NAMES[(s.tuning.rem_euclid(12)) as usize];
                    self.text_c(layout::LEFT - 14.0, y, n, &dim, 10, false);
                }
            }

            for m in &sys.measures {
                let h = &song.measure_headers[m.header];
                self.line(m.x, y0, m.x, y0 + staff, &dim, 1);
                self.line(m.x + m.w, y0, m.x + m.w, y0 + staff, &dim, 1);
                self.text(m.x + 2.0, hy - 22.0, &(m.header + 1).to_string(), &dim, 9, false);
                if let Some(mk) = &h.marker {
                    let c = QColor::from_rgb(mk.color.r as i32, mk.color.g as i32, mk.color.b as i32);
                    let c = if mk.color == Color::default() { accent.clone() } else { c };
                    self.fill(m.x + 18.0, hy - 30.0, 3.0, 10.0, &c);
                    self.text(m.x + 24.0, hy - 21.0, &mk.title, &fg, 10, true);
                }
                if h.double_bar {
                    self.line(m.x + m.w - 3.0, y0, m.x + m.w - 3.0, y0 + staff, &dim, 1);
                }
                let prev_feel = m.header.checked_sub(1).map_or(TripletFeel::None, |p| song.measure_headers[p].triplet_feel);
                if h.triplet_feel != prev_feel {
                    let t = match h.triplet_feel {
                        TripletFeel::None => "straight",
                        TripletFeel::Eighth => "triplet feel ♪",
                        TripletFeel::Sixteenth => "triplet feel ♬",
                    };
                    self.text(m.x + m.w / 2.0, hy - 22.0, t, &dim, 9, false);
                }
                if h.repeat_open {
                    self.line(m.x + 2.0, y0, m.x + 2.0, y0 + staff, &fg, 3);
                    let mid = y0 + staff / 2.0;
                    self.fill(m.x + 6.0, mid - 7.0, 3.0, 3.0, &fg);
                    self.fill(m.x + 6.0, mid + 4.0, 3.0, 3.0, &fg);
                }
                if h.repeat_close > 0 {
                    let xe = m.x + m.w;
                    self.line(xe - 2.0, y0, xe - 2.0, y0 + staff, &fg, 3);
                    let mid = y0 + staff / 2.0;
                    self.fill(xe - 9.0, mid - 7.0, 3.0, 3.0, &fg);
                    self.fill(xe - 9.0, mid + 4.0, 3.0, 3.0, &fg);
                    self.text(xe - 18.0, y0 - 12.0, &format!("x{}", h.repeat_close + 1), &fg, 9, false);
                }
                if h.repeat_alternative != 0 {
                    let nums: Vec<String> = (0..8).filter(|b| h.repeat_alternative & (1 << b) != 0).map(|b| (b + 1).to_string()).collect();
                    self.line(m.x, hy - 30.0, m.x + m.w - 4.0, hy - 30.0, &fg, 1);
                    self.line(m.x, hy - 30.0, m.x, hy - 22.0, &fg, 1);
                    self.text(m.x + 4.0, hy - 20.0, &format!("{}.", nums.join(", ")), &fg, 9, false);
                }
                if m.show_ts {
                    let ts = h.time_signature;
                    self.text_c(m.x + m.prefix + 12.0, y0 + staff * 0.28, &ts.numerator.to_string(), &fg, 15, false);
                    self.text_c(m.x + m.prefix + 12.0, y0 + staff * 0.72, &ts.denominator.to_string(), &fg, 15, false);
                }
                if m.show_clef {
                    for (k, ch) in ["T", "A", "B"].iter().enumerate() {
                        self.text_c(m.x + 11.0, y0 + staff * (0.2 + 0.3 * k as f64), ch, &fg, 13, false);
                    }
                }

                let Some(measure) = tr.measures.get(m.header) else { continue };
                let len = h.length().max(1) as f64;
                let cur = r.cursor.filter(|c| c.0 == m.header).map(|c| c.1 * len);
                for (vi, voice) in measure.voices.iter().enumerate() {
                    let base = if vi == 0 { fg.clone() } else { dim.clone() };
                    let mut rhythm: Vec<(f64, u32, &Beat)> = Vec::new();
                    for b in &voice.beats {
                        if b.status == BeatStatus::Empty {
                            continue;
                        }
                        let rel = b.start.saturating_sub(h.start);
                        let bx = m.x_at(rel as f64 / len);
                        let active = cur.is_some_and(|c| c >= rel as f64 && c < (rel + b.duration.ticks()) as f64);
                        let col = if active { accent.clone() } else { base.clone() };
                        self.beat(b, bx, y0, hy, &col, tr.percussion);
                        rhythm.push((bx, rel, b));
                    }
                    if vi == 0 {
                        if rhythm.is_empty() {
                            self.rest(m.x + m.prefix + m.w / 2.0, y0 + staff + 8.0, 1, &dim);
                        }
                        self.rhythm(&rhythm, h, y0 + staff + 8.0, &base);
                    }
                }
            }
        }

        // Range selection, drawn over the notes as a translucent band (GP style).
        let band = {
            let mut c = accent.clone();
            c.set_alpha_f(0.28);
            c
        };
        // Range selection: a band from the first to the last selected beat in each visible bar.
        let selected = r.anchor.map(|a| song.beats_between(a, r.edit));
        for sys in &lay.systems {
            let y0 = sys.y;
            if y0 + staff + layout::BELOW < top || y0 - layout::ABOVE > bottom {
                continue;
            }
            if let Some(beats) = &selected {
                for m in &sys.measures {
                    let h = &song.measure_headers[m.header];
                    let len = h.length().max(1) as f64;
                    let xs: Vec<(f64, f64)> = beats.iter().filter(|c| c.measure == m.header)
                        .filter_map(|&c| song.beat_at(c))
                        .map(|b| {
                            let s0 = b.start.saturating_sub(h.start) as f64;
                            (m.x_at(s0 / len), m.x_at((s0 + b.duration.ticks() as f64) / len))
                        })
                        .collect();
                    if let (Some(f), Some(l)) = (xs.first(), xs.last()) {
                        let x0 = f.0 - 10.0;
                        let x1 = (l.0 + 10.0).max(l.1 - 10.0).min(m.x + m.w);
                        self.fill(x0, y0 - 8.0, x1 - x0, staff + 16.0, &band);
                    }
                }
            }
        }

        // Edit cursor: a box around the current beat/string.
        let ec = r.edit;
        if let (Some((sys, m)), Some(b)) = (lay.find(ec.measure), song.beat_at(ec)) {
            let h = &song.measure_headers[ec.measure];
            let x = m.x_at(b.start.saturating_sub(h.start) as f64 / h.length().max(1) as f64);
            let y = sys.y + (ec.string.max(1) - 1) as f64 * layout::STRING_GAP;
            let (x0, y0, x1, y1) = (x - 9.0, y - 7.0, x + 9.0, y + 7.0);
            for (a, b, c, d) in [(x0, y0, x1, y0), (x1, y0, x1, y1), (x1, y1, x0, y1), (x0, y1, x0, y0)] {
                self.line(a, b, c, d, &accent, 2);
            }
        }

        if let Some((h, frac)) = r.cursor {
            if let Some((sys, m)) = lay.find(h) {
                let x = m.x_at(frac);
                self.fill(x - 1.0, sys.y - 12.0, 2.5, staff + 24.0, &accent);
            }
        }
    }

    fn beat(&mut self, b: &Beat, bx: f64, y0: f64, hy: f64, col: &QColor, drums: bool) {
        let dim = self.dim.clone();
        let mut fx: Vec<String> = Vec::new();
        let mut push = |s: &str| {
            if !fx.iter().any(|x| x == s) {
                fx.push(s.to_string());
            }
        };
        if b.effect.vibrato { push("~"); }
        if let Some(tb) = &b.effect.tremolo_bar {
            push(&format!("w/bar {}", bend_amount(tb)));
        }
        // Strum arrow left of the chord, GP-style: it points the way the strings sound on the page
        // (down stroke = low string first = bottom first, so it points up).
        let ys = b.notes.iter().map(|n| y0 + (n.string.max(1) - 1) as f64 * layout::STRING_GAP);
        let (top, bot) = ys.fold((f64::MAX, f64::MIN), |(a, z), y| (a.min(y), z.max(y)));
        if b.effect.stroke.direction != StrokeDirection::None && top <= bot {
            let (x, top, bot) = (bx - 12.0, top - 6.0, bot + 6.0);
            let (tip, d) = if b.effect.stroke.direction == StrokeDirection::Down { (top, 4.0) } else { (bot, -4.0) };
            self.line(x, top, x, bot, col, 1);
            self.line(x, tip, x - 3.0, tip + d, col, 1);
            self.line(x, tip, x + 3.0, tip + d, col, 1);
        }
        if b.effect.fade_in { push("<"); }
        if b.effect.rasgueado { push("rasg."); }
        for n in &b.notes {
            let y = y0 + (n.string.max(1) - 1) as f64 * layout::STRING_GAP;
            let e = &n.effect;
            let f = n.fret.to_string();
            let s = match n.kind {
                NoteType::Dead => "x".to_string(),
                NoteType::Tie => format!("({f})"),
                NoteType::Normal if e.ghost => format!("({f})"),
                NoteType::Normal if e.harmonic.is_some() => format!("<{f}>"),
                NoteType::Normal => f,
            };
            self.text_c(bx, y, &s, col, 11, true);
            if let Some(g) = e.grace {
                self.text_c(bx - 10.0, y - 4.0, &g.fret.to_string(), &dim, 8, true);
            }
            if let Some(bd) = &e.bend {
                push(&format!("↗{}", bend_amount(bd)));
            }
            if e.hammer { push("H/P"); }
            if e.vibrato { push("~"); }
            if e.palm_mute { push("P.M."); }
            if e.let_ring { push("let ring"); }
            for sl in &e.slides {
                push(match sl {
                    SlideType::OutDown | SlideType::IntoFromAbove => "\\",
                    _ => "/",
                });
            }
            if e.trill.is_some() { push("tr"); }
            if e.tremolo_picking.is_some() { push("≡"); }
            if e.heavy_accentuated { push("^"); } else if e.accentuated { push(">"); }
            if e.staccato { push("·"); }
            if let Some(hm) = e.harmonic {
                push(match hm {
                    Harmonic::Natural => "N.H.",
                    Harmonic::Artificial { .. } => "A.H.",
                    Harmonic::Tapped { .. } => "T.H.",
                    Harmonic::Pinch => "P.H.",
                    Harmonic::Semi => "S.H.",
                });
            }
        }
        match b.effect.slap {
            SlapEffect::Tapping => push("T"),
            SlapEffect::Slapping => push("S"),
            SlapEffect::Popping => push("P"),
            SlapEffect::None => {}
        }
        if !fx.is_empty() {
            self.text_c(bx, y0 - 9.0, &fx.join(" "), &dim, 8, false);
        }
        let mut above = Vec::new();
        if let Some(c) = &b.chord {
            if !c.name.is_empty() { above.push(c.name.clone()); }
        }
        if let Some(t) = &b.text {
            above.push(t.clone());
        }
        let mut x = bx - 4.0;
        if let Some(mc) = &b.mix_change {
            // Instrument change: a tag in the accent colour, so it never reads as a text comment.
            if let Some(p) = mc.instrument.filter(|_| !drums) {
                let name = format!("♪ {}", gp_core::GM_NAMES[p.clamp(0, 127) as usize]);
                let mut f = QFont::default();
                f.set_pixel_size(9);
                let mut path = QPainterPath::default();
                path.add_text(&QPointF::new(0.0, 0.0), &f, &QString::from(&name));
                let w = path.bounding_rect().width();
                let (accent, bg) = (self.accent.clone(), self.bg.clone());
                self.fill(x - 2.0, hy - 31.0, w + 5.0, 12.0, &accent);
                self.text(x, hy - 22.0, &name, &bg, 9, false);
                x += w + 8.0;
            }
            if let Some(t) = mc.tempo {
                if !mc.hide_tempo { above.push(format!("♩ = {}", t.value)); }
            }
        }
        if !above.is_empty() {
            self.text(x, hy - 22.0 + 1.0, &above.join("  "), &self.fg.clone(), 10, true);
        }
    }

    /// Stems, beams, flags, rests and tuplet numbers below the staff.
    fn rhythm(&mut self, beats: &[(f64, u32, &Beat)], h: &MeasureHeader, ys: f64, col: &QColor) {
        const STEM: f64 = 18.0;
        let ts = h.time_signature;
        let group = beam_unit(ts);
        let level = |b: &Beat| beam_level(b.duration.value);
        let beamable = |b: &Beat| b.status != BeatStatus::Rest && level(b) > 0;
        let dim = self.dim.clone();

        // Partition into beam groups.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (i, &(_, rel, b)) in beats.iter().enumerate() {
            let joins = i > 0 && beamable(b) && beamable(beats[i - 1].2) && rel / group == beats[i - 1].1 / group && !b.display.break_beam;
            if joins {
                groups.last_mut().unwrap().push(i);
            } else {
                groups.push(vec![i]);
            }
        }
        for g in &groups {
            let (x0, _, b0) = beats[g[0]];
            if b0.status == BeatStatus::Rest {
                self.rest(x0, ys, b0.duration.value, &dim);
                continue;
            }
            for &i in g {
                let (x, _, b) = beats[i];
                let v = b.duration.value;
                if v >= 2 {
                    let top = if v == 2 { ys + STEM / 2.0 } else { ys };
                    self.line(x, top, x, ys + STEM, col, 1);
                }
                if b.duration.dotted {
                    self.fill(x + 3.0, ys + STEM - 4.0, 2.0, 2.0, col);
                }
            }
            if g.len() == 1 {
                for l in 0..level(b0) {
                    let y = ys + STEM - l as f64 * 4.0;
                    self.line(x0, y, x0 + 5.0, y - 5.0, col, 1);
                }
            } else {
                let stems: Vec<(f64, u8)> = g.iter().map(|&i| (beats[i].0, level(beats[i].2))).collect();
                self.beams(&stems, ys + STEM, -4.0, 2, col);
            }
        }
        // Tuplet numbers: once per run of equal tuplets.
        let mut i = 0;
        while i < beats.len() {
            let t = beats[i].2.duration.tuplet;
            if t.enters > 1 {
                let mut j = i;
                while j + 1 < beats.len() && beats[j + 1].2.duration.tuplet == t && j + 1 - i < t.enters as usize {
                    j += 1;
                }
                let x = (beats[i].0 + beats[j].0) / 2.0;
                self.text_c(x, ys + STEM + 8.0, &t.enters.to_string(), &dim, 9, false);
                i = j + 1;
            } else {
                i += 1;
            }
        }
    }

    /// Beams over one group of stems `(x, beam count)`: the first beam at `y`,
    /// further ones `step` apart; a level only one stem has gets a short stub.
    fn beams(&mut self, stems: &[(f64, u8)], y: f64, step: f64, width: i32, col: &QColor) {
        let max = stems.iter().map(|s| s.1).max().unwrap_or(1);
        for l in 1..=max {
            let y = y + (l - 1) as f64 * step;
            for (k, &(x, lv)) in stems.iter().enumerate() {
                if lv < l {
                    continue;
                }
                match stems.get(k + 1) {
                    Some(&(nx, nl)) if nl >= l => self.line(x, y, nx, y, col, width),
                    _ if k > 0 && stems[k - 1].1 >= l => {}
                    _ => {
                        let stub = if k + 1 < stems.len() { 5.0 } else { -5.0 };
                        self.line(x, y, x + stub, y, col, width);
                    }
                }
            }
        }
    }

    /// Text in the music font (Noto Music), baseline at y.
    fn glyph(&mut self, x: f64, y: f64, s: &str, c: &QColor, px: i32) {
        let mut f = QFont::default();
        f.set_family(&QString::from("Noto Music"));
        f.set_pixel_size(px);
        self.p.as_mut().set_font(&f);
        self.p.as_mut().set_pen(&QPen::from(c));
        self.p.as_mut().draw_text(&QPoint::new(x.round() as i32, y.round() as i32), &QString::from(s));
    }

    /// Note head (Noto Music glyph) centred at (x, y).
    fn head(&mut self, x: f64, y: f64, filled: bool, c: &QColor) {
        self.glyph(x - HEAD_DX, y + HEAD_DY, if filled { "𝅘" } else { "𝅗" }, c, MUSIC_PX);
    }

    /// Accidental glyph left of a note head at height y.
    fn accidental(&mut self, x: f64, y: f64, acc: i8, c: &QColor) {
        let g = match acc { 1 => "♯", -1 => "♭", _ => "♮" };
        self.glyph(x, y + HEAD_DY, g, c, MUSIC_PX);
    }

    /// Standard-notation staff for one system: staff, clef, key and time
    /// signatures, note heads with accidentals and ledger lines, stems,
    /// beams/flags, rests, dots and ties (voice 1; voice 2 heads only).
    fn notation_system(&mut self, song: &Song, tr: &Track, sys: &layout::System) {
        use crate::notation::*;
        const G: f64 = layout::NOTE_GAP;
        let top = self.r.layout.note_top(sys);
        let bottom = top + 4.0 * G;
        let bass = (32..=39).contains(&tr.channel.instrument);
        let ypos = |p: i32| bottom - p as f64 * G / 2.0;
        let (fg, dim) = (self.fg.clone(), self.dim.clone());
        let (Some(first), Some(last)) = (sys.measures.first(), sys.measures.last()) else { return };
        for i in 0..5 {
            let y = top + i as f64 * G;
            self.line(first.x, y, last.x + last.w, y, &dim, 1);
        }
        let mut ties: std::collections::HashMap<u8, (f64, f64)> = Default::default();
        for m in &sys.measures {
            let h = &song.measure_headers[m.header];
            self.line(m.x, top, m.x, bottom, &dim, 1);
            self.line(m.x + m.w, top, m.x + m.w, bottom, &dim, 1);
            let mut x = m.x + 3.0;
            if m.show_clef {
                // Clef with "8" below (written an octave above sounding).
                let (g, gy) = if bass { ("𝄤", top + 2.2 * G) } else { ("𝄠", top + 3.9 * G) };
                self.glyph(x, gy, g, &fg, 30);
                x += layout::CLEF_W;
            }
            if m.show_key {
                for p in key_positions(h.key, bass) {
                    self.accidental(x, ypos(p), h.key.signum(), &fg);
                    x += layout::KEY_ACC_W;
                }
            }
            if m.show_ts {
                let ts = h.time_signature;
                self.text(m.x + m.prefix + 7.0, top + G + 6.0, &ts.numerator.to_string(), &fg, 16, true);
                self.text(m.x + m.prefix + 7.0, top + 3.0 * G + 6.0, &ts.denominator.to_string(), &fg, 16, true);
            }
            let Some(measure) = tr.measures.get(m.header) else { continue };
            let len = h.length().max(1) as f64;
            if measure.voices.first().is_none_or(|v| v.beats.iter().all(|b| b.status == BeatStatus::Empty)) {
                // Empty bar: one whole-bar rest in the middle, as notation does.
                self.glyph(m.x + m.prefix + m.w / 2.0 - 5.0, top + 3.5 * G, "𝄻", &dim, MUSIC_PX);
            }
            for (vi, voice) in measure.voices.iter().enumerate().take(2) {
                let col = if vi == 0 { fg.clone() } else { dim.clone() };
                // Accidentals stay valid until the end of the bar.
                let mut bar_acc: std::collections::HashMap<i32, i8> = Default::default();
                // (x, stem x, far head y, near-beam y, up, beam level, beat)
                let mut stems: Vec<(f64, f64, f64, f64, bool, u8, &Beat)> = Vec::new();
                for b in voice.beats.iter().filter(|b| b.status != BeatStatus::Empty) {
                    let bx = m.x_at(b.start.saturating_sub(h.start) as f64 / len);
                    let v = b.duration.value;
                    if b.status == BeatStatus::Rest || b.notes.is_empty() {
                        if vi == 0 {
                            let g = match v { 1 => "𝄻", 2 => "𝄼", 4 => "𝄽", 8 => "𝄾", 16 => "𝄿", 32 => "𝅀", _ => "𝅁" };
                            // Whole rest hangs from the 2nd line, half rest sits on the middle line.
                            let gy = match v { 1 => top + 3.5 * G, 2 => top + 4.4 * G, _ => top + 3.2 * G };
                            self.glyph(bx - 5.0, gy, g, &dim, MUSIC_PX);
                        }
                        continue;
                    }
                    let mut ps: Vec<i32> = Vec::new();
                    for n in &b.notes {
                        let pitch = tr.string_tuning(n.string).unwrap_or(40) + n.fret + tr.capo + 12;
                        let sp = spell(pitch, h.key);
                        let p = staff_pos(sp.step, bass);
                        let y = ypos(p);
                        // Ledger lines.
                        let mut l = -2;
                        while l >= p { let ly = ypos(l); self.line(bx - 7.0, ly, bx + 7.0, ly, &col, 1); l -= 2; }
                        let mut l = 10;
                        while l <= p { let ly = ypos(l); self.line(bx - 7.0, ly, bx + 7.0, ly, &col, 1); l += 2; }
                        if n.kind == NoteType::Tie {
                            if let Some(&(px, py)) = ties.get(&n.string) {
                                let segs = 8;
                                for i in 0..segs {
                                    let t0 = i as f64 / segs as f64;
                                    let t1 = (i + 1) as f64 / segs as f64;
                                    let curve = |t: f64| py.max(y) + 3.0 + 4.0 * (1.0 - (2.0 * t - 1.0).powi(2));
                                    self.line(px + 5.0 + (bx - px - 10.0) * t0, curve(t0), px + 5.0 + (bx - px - 10.0) * t1, curve(t1), &col, 1);
                                }
                            }
                        } else {
                            let expected = *bar_acc.get(&sp.step).unwrap_or(&key_acc(h.key, sp.step.rem_euclid(7)));
                            if sp.acc != expected {
                                self.accidental(bx - 13.0, y, sp.acc, &col);
                                bar_acc.insert(sp.step, sp.acc);
                            }
                        }
                        if n.kind == NoteType::Dead {
                            self.text_c(bx, y, "x", &col, 11, true);
                        } else {
                            self.head(bx, y, v >= 4, &col);
                        }
                        if b.duration.dotted {
                            self.fill(bx + 7.0, y - 1.0 - if p % 2 == 0 { G / 2.0 } else { 0.0 }, 2.0, 2.0, &col);
                        }
                        if vi == 0 {
                            ties.insert(n.string, (bx, y));
                        }
                        ps.push(p);
                    }
                    if v < 2 {
                        continue;
                    }
                    let (lo, hi) = (*ps.iter().min().unwrap(), *ps.iter().max().unwrap());
                    let up = if vi == 1 { false } else { (lo + hi) as f64 / 2.0 < 4.0 };
                    let sx = if up { bx + 4.2 } else { bx - 4.2 };
                    let (far, near) = if up { (ypos(lo), ypos(hi) - 3.5 * G) } else { (ypos(hi), ypos(lo) + 3.5 * G) };
                    stems.push((bx, sx, far, near, up, beam_level(v), b));
                }
                // Beam groups per beat unit, like the tab rhythm lane.
                let unit = beam_unit(h.time_signature);
                let mut i = 0;
                while i < stems.len() {
                    let mut j = i;
                    let g0 = stems[i].6.start.saturating_sub(h.start) / unit;
                    while vi == 0 && stems[i].5 > 0 && j + 1 < stems.len() && stems[j + 1].5 > 0
                        && stems[j + 1].4 == stems[i].4
                        && stems[j + 1].6.start.saturating_sub(h.start) / unit == g0
                        && !stems[j + 1].6.display.break_beam
                    {
                        j += 1;
                    }
                    let grp = &stems[i..=j];
                    let up = grp[0].4;
                    let end = if grp.len() == 1 {
                        grp[0].3
                    } else if up {
                        grp.iter().map(|s| s.3).fold(f64::MAX, f64::min)
                    } else {
                        grp.iter().map(|s| s.3).fold(f64::MIN, f64::max)
                    };
                    for s in grp {
                        self.line(s.1, s.2, s.1, end, &col, 1);
                    }
                    let dir = if up { 1.0 } else { -1.0 };
                    if grp.len() == 1 {
                        for l in 0..grp[0].5 {
                            let y = end + dir * l as f64 * 4.0;
                            self.line(grp[0].1, y, grp[0].1 + 6.0, y + dir * 6.0, &col, 1);
                        }
                    } else {
                        let xs: Vec<(f64, u8)> = grp.iter().map(|s| (s.1, s.5)).collect();
                        self.beams(&xs, end, dir * 4.0, 3, &col);
                    }
                    i = j + 1;
                }
            }
        }
    }

    fn rest(&mut self, x: f64, ys: f64, value: u8, c: &QColor) {
        let y = ys + 6.0;
        match value {
            1 => self.fill(x - 4.0, y, 8.0, 3.0, c),
            2 => self.fill(x - 4.0, y + 2.0, 8.0, 3.0, c),
            4 => {
                self.line(x - 2.0, y - 2.0, x + 2.0, y + 3.0, c, 1);
                self.line(x + 2.0, y + 3.0, x - 2.0, y + 7.0, c, 2);
                self.line(x - 2.0, y + 7.0, x + 2.0, y + 11.0, c, 1);
            }
            _ => {
                let flags = match value { 8 => 1, 16 => 2, 32 => 3, _ => 4 };
                self.line(x + 2.0, y, x - 1.0, y + 9.0, c, 1);
                for f in 0..flags {
                    self.fill(x - 2.0, y + f as f64 * 3.0, 2.0, 2.0, c);
                }
            }
        }
    }
}

/// Beam grouping unit: a dotted quarter in compound time (6/8, 9/8, 12/8), else one beat.
fn beam_unit(ts: TimeSignature) -> u32 {
    if ts.denominator == 8 && ts.numerator % 3 == 0 { QUARTER * 3 / 2 } else { QUARTER * 4 / ts.denominator.max(1) as u32 }
}

/// Beams (or flags) a duration gets: eighth 1 … sixty-fourth 4.
fn beam_level(value: u8) -> u8 {
    match value { 8 => 1, 16 => 2, 32 => 3, 64 => 4, _ => 0 }
}

fn bend_amount(b: &Bend) -> String {
    let max = b.points.iter().map(|p| p.cents.abs()).max().unwrap_or(0);
    let tones = max as f64 / 200.0;
    let s = match (tones * 4.0).round() as i32 {
        0 => String::new(),
        1 => "¼".into(),
        2 => "½".into(),
        3 => "¾".into(),
        4 => "full".into(),
        q if q % 4 == 0 => format!("{}", q / 4),
        q if q % 4 == 2 => format!("{}½", q / 4),
        _ => format!("{:.2}", tones),
    };
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn json_escape() {
        assert_eq!(super::esc("a\"b\\c\td\n"), "a\\\"b\\\\c d ");
    }
}
