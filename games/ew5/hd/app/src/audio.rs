//! Sons et musiques, portage de `flash-toolkit/runtime/audio.ts` (SoundManager du jeu) avec
//! `kira`. Tous les fichiers sont en Ogg Vorbis (`audio/<nom>.ogg`, liste dans
//! `audio/index.json`).
//!
//! - Volumes à 4 crans comme l'original (0, 1/4, 1/2, 1), musique à 60 % ; réglés par la
//!   sauvegarde (bgm_volume, se_volume).
//! - Bruitages lus d'avance, au démarrage ; limiteur : un même son au plus 4 fois à la fois,
//!   et pas deux fois en moins de 40 ms (avec des centaines d'unités, ce serait une bouillie).
//! - Musique lue au fil de l'eau (une seule décodée à la fois), en boucle, avec un fondu
//!   enchaîné de 0,6 s quand le morceau change.
//! - Sans carte son (machine de test), le jeu tourne en silence.

use std::collections::HashMap;
use std::io::Cursor;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::sound::{FromFileError, PlaybackState};
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween};

use crate::assets::Assets;

/// Un même son : au plus MAX_SAME à la fois, pas plus d'une fois toutes les MIN_GAP secondes.
const MAX_SAME: usize = 4;
const MIN_GAP: f64 = 0.04;
/// Crans de volume (bgm_volume, se_volume : 0..3).
const LEVELS: [f64; 4] = [0.0, 0.25, 0.5, 1.0];
/// La musique est un peu plus basse que les bruitages.
const BGM_GAIN: f64 = 0.6;
/// Fondu enchaîné entre deux musiques (s).
const BGM_FADE: f64 = 0.6;

/// Amplitude (0..1) → décibels.
fn decibels(a: f64) -> Decibels {
    if a <= 0.0 {
        Decibels::SILENCE
    } else {
        Decibels((20.0 * a.log10()) as f32)
    }
}

fn tween(seconds: f64) -> Tween {
    Tween {
        duration: Duration::from_secs_f64(seconds),
        ..Tween::default()
    }
}

struct Playing {
    name: String,
    handle: StreamingSoundHandle<FromFileError>,
}

pub struct Audio {
    out: Option<Output>,
    assets: Assets,
    /// sons connus (index.json)
    names: Vec<String>,
    sounds: HashMap<String, StaticSoundData>,
    /// sons en cours de chaque nom, et l'instant du dernier lancé
    playing: HashMap<String, (Vec<StaticSoundHandle>, f64)>,
    bgm: Option<Playing>,
    /// musique demandée (gardée même sans carte son)
    pub wanted_bgm: Option<String>,
    levels: (usize, usize),
    /// horloge des limiteurs (s)
    time: f64,
}

struct Output {
    /// gardé ouvert tant que le jeu tourne (le son s'arrête avec lui)
    _manager: AudioManager,
    sfx: TrackHandle,
    music: TrackHandle,
}

impl Audio {
    /// Ouvre la sortie son (s'il y en a une) et lit les bruitages d'avance.
    pub async fn new(assets: &Assets) -> Self {
        let names: Vec<String> = assets
            .json::<HashMap<String, String>>("audio/index.json")
            .await
            .map(|m| m.into_keys().collect())
            .unwrap_or_default();
        let out = Self::open().map_err(|e| log::warn!("Pas de son : {e}")).ok();
        let mut audio = Self {
            out,
            assets: assets.clone(),
            names,
            sounds: HashMap::new(),
            playing: HashMap::new(),
            bgm: None,
            wanted_bgm: None,
            levels: (1, 3),
            time: 0.0,
        };
        if audio.out.is_some() {
            for name in audio.names.clone() {
                if name.starts_with("bgm_") {
                    continue;
                }
                match assets.read(&format!("audio/{name}.ogg")).await {
                    Ok(bytes) => match StaticSoundData::from_cursor(Cursor::new(bytes)) {
                        Ok(d) => {
                            audio.sounds.insert(name, d);
                        }
                        Err(e) => log::warn!("{name}.ogg : {e}"),
                    },
                    Err(e) => log::warn!("{e}"),
                }
            }
        }
        audio.apply_levels();
        audio
    }

    fn open() -> Result<Output, String> {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).map_err(|e| e.to_string())?;
        let sfx = manager.add_sub_track(TrackBuilder::new()).map_err(|e| e.to_string())?;
        let music = manager.add_sub_track(TrackBuilder::new()).map_err(|e| e.to_string())?;
        Ok(Output {
            _manager: manager,
            sfx,
            music,
        })
    }

    /// Crans de volume de la musique et des bruitages (0..3), appliqués s'ils changent.
    pub fn set_levels(&mut self, bgm: f64, sfx: f64) {
        let l = (bgm.clamp(0.0, 3.0) as usize, sfx.clamp(0.0, 3.0) as usize);
        if l != self.levels {
            self.levels = l;
            self.apply_levels();
        }
    }

    fn apply_levels(&mut self) {
        let (bgm, sfx) = self.levels;
        if let Some(o) = &mut self.out {
            o.sfx.set_volume(decibels(LEVELS[sfx]), Tween::default());
            o.music.set_volume(decibels(LEVELS[bgm] * BGM_GAIN), Tween::default());
        }
    }

    /// Avance l'horloge des limiteurs et oublie les sons finis.
    pub fn update(&mut self, dt: f64) {
        self.time += dt;
        for (handles, _) in self.playing.values_mut() {
            handles.retain(|h| h.state() != PlaybackState::Stopped);
        }
    }

    /// playSoundEffect(nom, volume)
    pub fn play(&mut self, name: &str, volume: f64) {
        if self.levels.1 == 0 {
            return;
        }
        let (Some(o), Some(data)) = (&mut self.out, self.sounds.get(name)) else {
            return;
        };
        let (handles, last) = self.playing.entry(name.to_string()).or_insert((Vec::new(), f64::NEG_INFINITY));
        if handles.len() >= MAX_SAME || self.time - *last < MIN_GAP {
            return;
        }
        *last = self.time;
        match o.sfx.play(data.volume(decibels(volume))) {
            Ok(h) => handles.push(h),
            Err(e) => log::warn!("{name} : {e}"),
        }
    }

    /// Musique (en boucle ou non), en fondu enchaîné si un autre morceau jouait.
    pub fn play_bgm(&mut self, name: &str, looped: bool) {
        self.wanted_bgm = Some(name.to_string());
        if self.bgm.as_ref().is_some_and(|b| b.name == name) {
            return;
        }
        self.stop_bgm(BGM_FADE);
        let Some(o) = &mut self.out else { return };
        if !self.names.iter().any(|n| n == name) {
            return;
        }
        let bytes = match pollster::block_on(self.assets.read(&format!("audio/{name}.ogg"))) {
            Ok(b) => b,
            Err(e) => return log::warn!("{e}"),
        };
        let data = match StreamingSoundData::from_cursor(Cursor::new(bytes)) {
            Ok(d) => d,
            Err(e) => return log::warn!("{name}.ogg : {e}"),
        };
        let data = data.fade_in_tween(tween(BGM_FADE));
        let data = if looped { data.loop_region(..) } else { data };
        match o.music.play(data) {
            Ok(handle) => {
                self.bgm = Some(Playing {
                    name: name.to_string(),
                    handle,
                })
            }
            Err(e) => log::warn!("{name} : {e:?}"),
        }
    }

    /// Arrête la musique en fondu de `fade` secondes.
    pub fn stop_bgm(&mut self, fade: f64) {
        if let Some(mut b) = self.bgm.take() {
            b.handle.stop(tween(fade));
        }
    }

    /// Musique en cours, s'il y en a une.
    pub fn bgm(&self) -> Option<&str> {
        self.bgm.as_ref().map(|b| b.name.as_str())
    }
}
