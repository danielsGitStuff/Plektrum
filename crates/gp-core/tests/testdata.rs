//! Every file in /testdata must parse strictly and have no overfull measures.
//! testdata/ is not in git (copyrighted tabs): without it these tests pass without checking.
use gp_core::*;
use std::path::PathBuf;

/// The tab files in testdata/, or none (with a note) if the folder is missing.
fn testdata() -> Vec<PathBuf> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");
    let Ok(rd) = std::fs::read_dir(dir) else {
        eprintln!("testdata/ missing: skipped");
        return vec![];
    };
    rd.flatten().map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["gp3", "gp4", "gp5"].contains(&e.to_lowercase().as_str())))
        .collect()
}

#[test]
fn parse_all_testdata() {
    for p in testdata() {
        let song = load(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(!song.tracks.is_empty(), "{}", p.display());
        for t in &song.tracks {
            assert_eq!(t.measures.len(), song.measure_headers.len());
            for (m, h) in t.measures.iter().zip(&song.measure_headers) {
                for v in &m.voices {
                    let len: u32 = v.beats.iter().filter(|b| b.status != BeatStatus::Empty).map(|b| b.duration.ticks()).sum();
                    assert!(len <= h.length(), "{}: overfull measure", p.display());
                }
            }
        }
    }
}

#[test]
fn gp4_details() {
    let Ok(s) = load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/incubus-sick_sad_little_world.gp4")) else {
        eprintln!("testdata/ file missing: skipped");
        return;
    };
    assert_eq!(s.tempo, 157);
    assert_eq!(s.tracks.len(), 4);
    assert!(s.tracks[1].percussion);
    assert_eq!(s.tracks[2].strings.len(), 4);
}

#[test]
fn gp5_save_round_trip() {
    for p in testdata() {
        let a = load(&p).unwrap();
        let b = read_gp(&io::gp5_write::write(&a)).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let c = read_gp(&io::gp5_write::write(&b)).unwrap();
        assert_eq!(format!("{:?}", b.tracks), format!("{:?}", c.tracks), "{}", p.display());
        if a.version.ends_with("5.10") {
            assert_eq!(format!("{:?}", a.tracks), format!("{:?}", b.tracks), "{}", p.display());
            assert_eq!(format!("{:?}", a.measure_headers), format!("{:?}", b.measure_headers));
        }
    }
}

/// A damaged file must give an error, never a panic: flip every byte of a
/// small file to a few extreme values (tests run with overflow checks on).
#[test]
fn corrupt_bytes_never_panic() {
    // A real small file if there is one, else a freshly made blank song.
    let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/method-01-01.gp5")).unwrap_or_else(|_| {
        let spec = TrackSpec { name: "Guitar".into(), percussion: false, tuning: vec![64, 59, 55, 50, 45, 40], capo: 0, frets: 24, program: 27, color: Color::default(), twelve_string: false };
        io::gp5_write::write(&Song::blank(&spec))
    });
    for i in 0..d.len() {
        for v in [0x00, 0x7f, 0x80, 0xff] {
            let mut e = d.clone();
            e[i] = v;
            if let Ok(s) = read_gp(&e) {
                let _ = read_gp(&io::gp5_write::write(&s));
            }
        }
    }
}
