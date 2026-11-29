#[test]
fn schedules_all_testdata() {
    // testdata/ is not in git (copyrighted tabs): without it this passes without checking.
    let Ok(rd) = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata")) else { return };
    for e in rd {
        let song = gp_core::load(e.unwrap().path()).unwrap();
        let s = gp_audio::build(&song);
        assert!(s.length > 0.0 && !s.measures.is_empty());
        assert!(s.events.windows(2).all(|w| w[0].t <= w[1].t));
        let ons = s.events.iter().filter(|e| matches!(e.kind, gp_audio::seq::EvKind::NoteOn(..))).count();
        let offs = s.events.iter().filter(|e| matches!(e.kind, gp_audio::seq::EvKind::NoteOff(..))).count();
        assert_eq!(ons, offs);
    }
}

#[test]
fn repeats_and_endings_play_in_order() {
    use gp_audio::seq::playback_order;
    use gp_core::MeasureHeader;
    let h = |open: bool, close: i32, alt: u8| MeasureHeader { repeat_open: open, repeat_close: close, repeat_alternative: alt, ..Default::default() };
    let plain = h(false, 0, 0);
    // No repeats.
    assert_eq!(playback_order(&[plain.clone(), plain.clone()]), vec![0, 1]);
    // |: a | 1. b :| 2. c |
    assert_eq!(playback_order(&[h(true, 0, 0), h(false, 1, 1), h(false, 0, 2)]), vec![0, 1, 0, 2]);
    // Two repeats in a row, the second played three times.
    assert_eq!(playback_order(&[h(true, 0, 0), h(false, 1, 0), h(true, 0, 0), h(false, 2, 0)]), vec![0, 1, 0, 1, 2, 3, 2, 3, 2, 3]);
    // A repeat end without a start goes back to the beginning.
    assert_eq!(playback_order(&[plain.clone(), h(false, 1, 0), plain]), vec![0, 1, 0, 1, 2]);
}

/// GP3/GP4 files put tempo and instrument changes on empty beats too.
#[test]
fn mix_change_on_empty_beat_is_played() {
    use gp_core::*;
    let mut song = Song { tempo: 120, ..Default::default() };
    song.tracks.push(Track { strings: vec![GuitarString { number: 1, tuning: 64 }], ..Default::default() });
    song.insert_measure(0);
    song.insert_measure(1);
    let tempo = MixValue { value: 60, duration: 0, all_tracks: false };
    song.tracks[0].measures[1].voices[0].beats = vec![Beat {
        status: BeatStatus::Empty,
        mix_change: Some(MixTableChange { tempo: Some(tempo), ..Default::default() }),
        ..Default::default()
    }];
    song.compute_starts();
    // Bar 1 at 120 BPM (2 s) + bar 2 at 60 BPM (4 s).
    assert!((gp_audio::build(&song).length - 6.0).abs() < 0.01);
}
