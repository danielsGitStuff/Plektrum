//! cargo run -p gp-audio --example render -- song.gp5 out.wav [max_secs]
use gp_audio::seq::{EvKind, METRONOME};
use gp_audio::{Schedule, Synth};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let song = gp_core::load(&a[1]).expect("load");
    let mut sched = gp_audio::build(&song);
    if let Ok(t) = std::env::var("ONLY_TRACK") {
        let t: u16 = t.parse().unwrap();
        sched.events.retain(|e| e.track == t || !matches!(e.kind, EvKind::NoteOn(..)));
    }
    println!("{} events, {:.1}s, {} measures played", sched.events.len(), sched.length, sched.measures.len());
    let sf = gp_audio::find_soundfont().expect("no SoundFont found");
    let synth = Synth::new(&sf, false).expect("synth");
    let max = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    render_wav(&sched, &synth, a[2].as_ref(), max).expect("wav");
}

/// Render a schedule offline to a 16-bit stereo WAV (metronome off).
fn render_wav(sched: &Schedule, synth: &Synth, path: &std::path::Path, max_secs: f64) -> std::io::Result<()> {
    use std::io::Write;
    const BLOCK: usize = 64;
    let sr = gp_audio::synth::SAMPLE_RATE;
    let len = (sched.length + 2.0).min(max_secs);
    let frames = (len * sr) as usize;
    let mut pcm: Vec<i16> = Vec::with_capacity(frames * 2);
    let mut buf = [0f32; BLOCK * 2];
    let mut next = 0;
    let mut done = 0;
    while done < frames {
        let t = done as f64 / sr;
        while let Some(e) = sched.events.get(next) {
            if e.t > t {
                break;
            }
            if e.track != METRONOME || !matches!(e.kind, EvKind::NoteOn(..)) {
                synth.send(e);
            }
            next += 1;
        }
        synth.render(&mut buf);
        pcm.extend(buf.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16));
        done += BLOCK;
    }
    let data_len = (pcm.len() * 2) as u32;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data_len).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&(sr as u32).to_le_bytes())?;
    f.write_all(&(sr as u32 * 4).to_le_bytes())?;
    f.write_all(&4u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&data_len.to_le_bytes())?;
    for s in pcm {
        f.write_all(&s.to_le_bytes())?;
    }
    f.flush()
}
