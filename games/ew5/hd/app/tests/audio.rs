//! Sons : chaque son de `audio/index.json` est un Ogg Vorbis que kira lit, et le jeu démarre
//! même sans carte son (machines de test).

use std::collections::HashMap;
use std::io::Cursor;

use ew5::assets::Assets;
use ew5::audio::Audio;
use kira::sound::static_sound::StaticSoundData;

#[test]
fn every_sound_decodes() {
    let assets = Assets::new();
    let Ok(index) = pollster::block_on(assets.json::<HashMap<String, String>>("audio/index.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    assert_eq!(index.len(), 65);
    for (name, ext) in &index {
        assert_eq!(ext, "ogg", "{name}");
        let bytes = pollster::block_on(assets.read(&format!("audio/{name}.ogg"))).unwrap();
        let data = StaticSoundData::from_cursor(Cursor::new(bytes)).unwrap_or_else(|e| panic!("{name} : {e}"));
        let s = data.duration().as_secs_f64();
        assert!(s > 0.1, "{name} : {s} s");
    }
}

#[test]
fn silent_without_device() {
    let assets = Assets::new();
    let mut audio = pollster::block_on(Audio::new(&assets));
    audio.set_levels(0.0, 3.0);
    audio.play("hit_slash", 1.0);
    audio.play_bgm("bgm_cover", true);
    audio.update(0.1);
    assert_eq!(audio.wanted_bgm.as_deref(), Some("bgm_cover"));
}
