//! cargo run -p gp-audio --example play -- song.gp5 [secs]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let song = gp_core::load(&a[1]).expect("load");
    let player = gp_audio::Player::new(gp_audio::Synth::new(&gp_audio::find_soundfont().expect("no SoundFont found"), true).expect("synth"));
    player.load(std::sync::Arc::new(gp_audio::build(&song)));
    player.play();
    let secs: f64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(f64::MAX);
    while player.is_playing() && player.position() < secs {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}
