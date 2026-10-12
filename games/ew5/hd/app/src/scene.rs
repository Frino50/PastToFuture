//! La bataille à l'écran : portage de la boucle et de la caméra de `src/game/battle.ts`.
//! Chargement du niveau, pas de simulation fixes (DT) à la vitesse choisie, caméra (460 unités
//! de haut au-dessus de la barre, défilement horizontal borné au terrain), ordres du joueur.

use ew5_sim::battle::DT;
use ew5_sim::data::{prepare_battle, required_assets, BattleParty, GameData, PlayerBonus, StageData};
use ew5_sim::{Battle, Outcome};

use crate::assets::Assets;
use crate::atlas::{load_unit_atlas, UnitAtlas};
use crate::draw::{Background, WorldArt};
use crate::gpu::{Renderer, View};

/// Pages des planches HD (unités ×2, décors ×2).
pub const TEXTURE_PAGE: u32 = 4096;
/// Hauteur de la barre de bataille, en px de la scène 1920 × 824.
pub const BAR_H: f64 = 150.0;
/// Hauteur de monde visible au-dessus de la barre (l'écran Flash en montrait 380).
const VIEW_H: f64 = 460.0;
const MIN_ZOOM: f64 = 0.3;
const MAX_ZOOM: f64 = 4.0;
pub const MARCH_X: f64 = 3500.0;
pub const RETREAT_X: f64 = 100.0;
/// Sélection : -1 = héros, 0..5 = groupes.
pub const HERO: i32 = -1;

/// Échelle de la scène 1920 × 824 dans une fenêtre w × h.
pub fn scene_scale(w: f64, h: f64) -> f64 {
    (w / 1920.0).min(h / 824.0)
}

/// Ce que le joueur emmène : héros, formation, sorts débloqués, compétences et objets.
#[derive(Clone, Debug, Default)]
pub struct GameSetup {
    pub stage: i64,
    pub hero: String,
    pub formation: Vec<String>,
    /// sorts du héros et des unités (tous ensemble : ce qui doit être chargé)
    pub spells: Vec<String>,
    pub bonus: Vec<(String, PlayerBonus)>,
}

pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

pub struct BattleScene {
    pub atlas: UnitAtlas,
    pub battle: Battle,
    pub stage: StageData,
    background: Background,
    art: WorldArt,
    pub cam: Camera,
    /// taille de la fenêtre en px (logiques)
    pub win: (f64, f64),
    acc: f64,
    pub speed: f64,
    pub paused: bool,
    pub selected: Vec<i32>,
    pub spell: Option<(String, f64)>,
    pub keys: Vec<String>,
    scroll_accel: f64,
    pub time: f64,
}

impl BattleScene {
    pub async fn load(assets: &Assets, data: &GameData, setup: &GameSetup, seed: u32) -> Result<Self, String> {
        let (symbols, bg) = required_assets(data, setup.stage, &setup.hero, &setup.formation, &setup.spells)?;
        let atlas = load_unit_atlas(assets, &symbols, Some(&bg), Vec::new(), TEXTURE_PAGE).await?;
        let bonus = |n: &str| setup.bonus.iter().find(|(k, _)| k == n).map(|(_, b)| b.clone());
        let party = BattleParty {
            hero: &setup.hero,
            formation: &setup.formation,
            bonus: &bonus,
        };
        let prepared = prepare_battle(data, setup.stage, &party, atlas.fps, &|s| atlas.units.get(s).map(crate::anim_info))?;
        let kinds = prepared.types.iter().map(|t| (t.symbol.clone(), t.structure)).collect();
        let battle = Battle::new(prepared.setup, seed);
        let art = WorldArt::new(&atlas, kinds, &battle);
        let background = Background::new(atlas.background.as_ref().ok_or("Décor non chargé")?, atlas.page);
        Ok(Self {
            atlas,
            battle,
            stage: prepared.stage,
            background,
            art,
            cam: Camera { x: 0.0, y: 0.0, zoom: 1.0 },
            win: (1280.0, 640.0),
            acc: 0.0,
            speed: 1.0,
            paused: false,
            selected: Vec::new(),
            spell: None,
            keys: Vec::new(),
            scroll_accel: 1.0,
            time: 0.0,
        })
    }

    /// Envoie les planches du niveau à la carte graphique.
    pub fn upload(&self, r: &mut Renderer) {
        let a = &self.atlas;
        r.set_sheets(a.page, a.layers, a.compressed_layers, a.rgba_page, &a.sheets);
    }

    fn bar_h(&self) -> f64 {
        BAR_H * scene_scale(self.win.0, self.win.1)
    }

    /// Cadrage à la taille de la fenêtre (fitCamera) : hauteur fixe, début du terrain à gauche.
    pub fn fit(&mut self, w: f64, h: f64, first: bool) {
        self.win = (w, h);
        let visible = (h - self.bar_h()).max(100.0);
        self.cam.zoom = (visible / VIEW_H).clamp(MIN_ZOOM, MAX_ZOOM);
        if first {
            self.cam.x = -60.0 + w / self.cam.zoom / 2.0;
        }
        self.clamp_camera();
    }

    /// La vue ne défile qu'horizontalement, entre 0 et la longueur du niveau ; le bas de la
    /// zone de jeu (y = 60) reste au-dessus de la barre.
    pub fn clamp_camera(&mut self) {
        let (w, h) = self.win;
        let half = w / self.cam.zoom / 2.0;
        let (left, right) = (0.0, self.battle.setup().length);
        self.cam.x = self.cam.x.min(right - half).max(left + half);
        if half * 2.0 > right - left {
            self.cam.x = (left + right) / 2.0;
        }
        let hud_top = h - self.bar_h();
        self.cam.y = 60.0 - (hud_top - h / 2.0) / self.cam.zoom;
    }

    pub fn screen_to_world_x(&self, sx: f64) -> f64 {
        (sx - self.win.0 / 2.0) / self.cam.zoom + self.cam.x
    }

    /// Fait avancer la bataille de `elapsed` secondes (borné) : défilement, puis pas fixes.
    pub fn update(&mut self, elapsed: f64) {
        let elapsed = elapsed.clamp(0.0, 0.25);
        self.time += elapsed;
        let right = self.keys.iter().any(|k| k == "ArrowRight" || k == "KeyD");
        let left = self.keys.iter().any(|k| k == "ArrowLeft" || k == "KeyA" || k == "KeyQ");
        let pan = f64::from(i8::from(right) - i8::from(left));
        if pan != 0.0 && !self.paused {
            let frames = elapsed * 22.0;
            self.cam.x += pan * 5.0 * self.scroll_accel * frames;
            self.scroll_accel = (self.scroll_accel * 1.05f64.powf(frames)).min(40.0);
            self.clamp_camera();
        } else {
            self.scroll_accel = 1.0;
        }
        if !self.paused {
            self.acc += elapsed * self.speed;
            let mut guard = 0;
            while self.acc >= DT && guard < 40 {
                self.battle.step();
                self.battle.take_events();
                self.acc -= DT;
                guard += 1;
            }
        }
    }

    /// Fraction du pas en cours (interpolation du dessin).
    pub fn alpha(&self) -> f64 {
        if self.paused {
            0.0
        } else {
            (self.acc / DT).min(1.0)
        }
    }

    /// Dessine la bataille dans `target` (w × h pixels réels, `dpr` pixels par px logique).
    pub fn render(&mut self, r: &mut Renderer, target: &wgpu::TextureView, w: f64, h: f64, dpr: f64) {
        let k = self.cam.zoom * dpr;
        let view = View {
            sx: (2.0 * k / w) as f32,
            sy: (-2.0 * k / h) as f32,
            ox: ((-self.cam.x * k + w / 2.0) * 2.0 / w - 1.0) as f32,
            oy: (1.0 - (-self.cam.y * k + h / 2.0) * 2.0 / h) as f32,
        };
        let half_w = self.win.0 / self.cam.zoom / 2.0;
        let half_h = self.win.1 / self.cam.zoom / 2.0;
        let alpha = self.alpha();
        let mut out = std::mem::take(&mut r.data);
        out.clear();
        self.background.draw(
            &mut out,
            &self.atlas.units,
            self.cam.x - half_w,
            self.cam.x + half_w,
            self.cam.y - half_h,
            self.cam.y + half_h,
            self.cam.x,
            self.time,
        );
        self.art.draw_effects(&mut out, &self.atlas, &self.battle, alpha, true);
        self.art.draw_units(&mut out, &self.atlas, &self.battle, alpha);
        self.art.draw_effects(&mut out, &self.atlas, &self.battle, alpha, false);
        r.data = out;
        r.draw(target, view, [0.2, 0.3, 0.28]);
    }

    /// Groupes que le joueur commande avec « tout le monde » : le héros et ses groupes.
    pub fn all(&self) -> Vec<i32> {
        std::iter::once(HERO)
            .chain((0..self.battle.setup().slots.len() as i32).collect::<Vec<_>>())
            .collect()
    }

    /// Ordre aux unités choisies, ou sort, au point x du monde (clic, Espace).
    pub fn click(&mut self, x: f64) {
        if let Some((name, cost)) = self.spell.take() {
            if self.battle.mana >= cost {
                self.battle.cast_spell(&name, x, cost);
            }
        } else {
            for s in std::mem::take(&mut self.selected) {
                self.battle.set_flag(s, x);
            }
        }
    }

    /// Raccourcis de l'original (BattleSystem.update).
    pub fn key_down(&mut self, code: &str) {
        if !self.keys.iter().any(|k| k == code) {
            self.keys.push(code.to_string());
        }
        if self.paused || self.battle.result.is_some() {
            return;
        }
        let digit = code
            .strip_prefix("Digit")
            .or_else(|| code.strip_prefix("Numpad"))
            .and_then(|d| d.parse::<i32>().ok());
        if let Some(n @ 1..=7) = digit {
            self.selected = vec![if n == 1 { HERO } else { n - 2 }];
            self.spell = None;
            return;
        }
        match code {
            "Escape" => {
                self.selected.clear();
                self.spell = None;
            }
            "KeyX" => {
                for s in self.all() {
                    self.battle.set_flag(s, MARCH_X);
                }
            }
            "KeyZ" => {
                for s in self.all() {
                    self.battle.set_flag(s, RETREAT_X);
                }
            }
            "KeyC" => self.selected = (0..self.battle.setup().slots.len() as i32).collect(),
            "KeyV" => self.selected = self.all(),
            "KeyN" => {
                for s in std::mem::take(&mut self.selected) {
                    self.battle.set_flag(s, MARCH_X);
                }
            }
            "KeyB" => {
                for s in std::mem::take(&mut self.selected) {
                    self.battle.set_flag(s, RETREAT_X);
                }
            }
            "KeyM" => self.speed = self.speed % 3.0 + 1.0,
            _ => {}
        }
    }

    pub fn key_up(&mut self, code: &str) {
        self.keys.retain(|k| k != code);
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.battle.result
    }
}
