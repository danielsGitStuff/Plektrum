//! cargo run -p gp-core --example roundtrip -- FILES...
//! read → write GP5 → read: the models must match (and stay stable on a second pass).
use gp_core::*;

fn norm(mut s: Song) -> String {
    s.version.clear();
    for t in &mut s.tracks {
        for m in &mut t.measures {
            while m.voices.len() > 1 && m.voices.last().unwrap().beats.iter().all(|b| b.status == BeatStatus::Empty) {
                m.voices.pop();
            }
        }
    }
    format!("{:#?}", s)
}

fn main() {
    let (mut ok, mut same_bytes, mut fail) = (0, 0, 0);
    for f in std::env::args().skip(1) {
        let orig = std::fs::read(&f).unwrap();
        let a = match read_gp(&orig) { Ok(s) => s, Err(_) => continue };
        let gp510 = a.version.ends_with("5.10");
        let bytes = io::gp5_write::write(&a);
        if let Ok(o) = std::env::var("OUT") { std::fs::write(o, &bytes).unwrap(); }
        let b = match read_gp(&bytes) {
            Ok(s) => s,
            Err(e) => { fail += 1; eprintln!("FAIL reread {f}: {e}"); continue; }
        };
        let c = read_gp(&io::gp5_write::write(&b)).unwrap();
        let (na, nb, nc) = (norm(a), norm(b), norm(c));
        if nb != nc || (gp510 && na != nb) {
            fail += 1;
            let (x, y) = if gp510 && na != nb { (&na, &nb) } else { (&nb, &nc) };
            let line = x.lines().zip(y.lines()).enumerate().find(|(_, (p, q))| p != q);
            eprintln!("FAIL diff {f}: {:?}", line);
            continue;
        }
        ok += 1;
        if bytes == orig || bytes == orig[..orig.len().min(bytes.len())] { same_bytes += 1; }
    }
    println!("ok {ok}, fail {fail}, byte-identical {same_bytes}");
}
