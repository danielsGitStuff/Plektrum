//! cargo run -p gp-core --example dump -- FILE...
fn main() {
    let mut ok = 0;
    let mut bad = 0;
    let verbose = std::env::args().len() == 2;
    for path in std::env::args().skip(1) {
        match gp_core::load(&path) {
            Ok(s) => {
                ok += 1;
                let mut badm = 0;
                for t in &s.tracks {
                    for (m, h) in t.measures.iter().zip(&s.measure_headers) {
                        for v in &m.voices {
                            let len: u32 = v.beats.iter().filter(|b| b.status != gp_core::BeatStatus::Empty).map(|b| b.duration.ticks()).sum();
                            if len > h.length() { badm += 1; }
                        }
                    }
                }
                if badm > 0 { println!("WARN {path}: {badm} overfull voices"); }
                if verbose {
                    println!("{} — {} ({}), tempo {}", s.title, s.artist, s.version, s.tempo);
                    println!("{} measures", s.measure_headers.len());
                    for (i, t) in s.tracks.iter().enumerate() {
                        let notes: usize = t.measures.iter().flat_map(|m| &m.voices).flat_map(|v| &v.beats).map(|b| b.notes.len()).sum();
                        println!("  track {} {:?} ch{} prog{} strings{:?} notes {}", i + 1, t.name, t.channel.channel, t.channel.instrument, t.strings.iter().map(|s| s.tuning).collect::<Vec<_>>(), notes);
                    }
                }
            }
            Err(e) => {
                bad += 1;
                println!("FAIL {path}: {e}");
            }
        }
    }
    println!("{ok} ok, {bad} failed");
}
