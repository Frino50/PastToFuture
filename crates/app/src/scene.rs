//! La bataille à l'écran : chargement du niveau, pas de simulation fixes (DT) à la vitesse
//! choisie, caméra (460 unités de haut au-dessus de la barre, défilement horizontal borné au
//! terrain), ordres du joueur, barre de bataille, menu, fin de bataille et résultats.

use ew5_sim::battle::{Event, DT};
use ew5_sim::data::{prepare_battle, required_assets, BattleParty, GameData, PlayerBonus, StageData};
use ew5_sim::setup::Squad;
use ew5_sim::{Battle, Outcome};

use crate::assets::Assets;
use crate::atlas::{load_unit_atlas, Sheet, UnitAtlas};
use crate::banner::{Banner, Banners};
use crate::bricks::{Input, Ui, UiLoad};
use crate::draw::{Background, WorldArt, EMERGE_S};
use crate::fx::{fog_image, Fog, Weather};
use crate::gpu::{Renderer, View};
use crate::hud::{
    battle_bar, battle_menu, cursor_requests, order_cursor, result_dialog, HudAction, HudData, HudSlot, HudSpell, HudState, OrderCursor,
    ResultInfo,
};
use crate::text::{glyph_sheet, load_font, DamageTexts, DAMAGE_FONT};

/// Pages des planches HD (unités ×2, décors ×2).
pub const TEXTURE_PAGE: u32 = 4096;
pub use crate::hud::BAR_H;
/// Hauteur de monde visible au-dessus de la barre (l'écran Flash en montrait 380).
const VIEW_H: f64 = 460.0;
/// Bas de la zone de jeu (repère du jeu), juste au-dessus de la barre de bataille.
const VIEW_BOTTOM: f64 = 60.0;
const MIN_ZOOM: f64 = 0.3;
const MAX_ZOOM: f64 = 4.0;
pub const MARCH_X: f64 = 3500.0;
pub const RETREAT_X: f64 = 100.0;
/// Sélection : -1 = héros, 0..5 = groupes.
/// Délai entre la fin de la bataille et les résultats : 24 × 5 images Flash.
const RESULT_DELAY: f64 = 24.0 * 5.0 / 22.0;

/// Échelle de la scène 1920 × 824 dans une fenêtre w × h.
pub fn scene_scale(w: f64, h: f64) -> f64 {
    (w / 1920.0).min(h / 824.0)
}

/// Ce que le joueur emmène : héros, formation, sorts appris de chacun, compétences et objets.
#[derive(Clone, Debug, Default)]
pub struct GameSetup {
    pub stage: i64,
    pub hero: String,
    /// les héros de la bataille (3 au plus ; les emplacements 2 h et 2 h + 1 de la formation sont
    /// à celui de rang h) ; vide : le héros `hero` seul
    pub heroes: Vec<String>,
    pub formation: Vec<String>,
    /// sorts appris, par unité (héros et formation)
    pub spells: Vec<(String, Vec<String>)>,
    pub bonus: Vec<(String, PlayerBonus)>,
}

impl GameSetup {
    /// Les héros de la bataille.
    pub fn hero_list(&self) -> Vec<String> {
        if self.heroes.is_empty() {
            vec![self.hero.clone()]
        } else {
            self.heroes.clone()
        }
    }

    /// Tous les sorts (ce qui doit être chargé).
    pub fn all_spells(&self) -> Vec<String> {
        self.spells.iter().flat_map(|(_, v)| v.iter().cloned()).collect()
    }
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
    texts: DamageTexts,
    pub fog: Fog,
    weather: Weather,
    pub ui: Ui,
    hud: HudData,
    banners: Banners,
    banner: Option<Banner>,
    pub cam: Camera,
    /// taille de la fenêtre en px (logiques)
    pub win: (f64, f64),
    acc: f64,
    pub speed: f64,
    /// menu de bataille ouvert : la bataille est en pause
    pub paused: bool,
    pub selected: Vec<Squad>,
    pub spell: Option<(String, f64)>,
    pub keys: Vec<String>,
    scroll_accel: f64,
    pub time: f64,
    /// pointeur (px logiques), s'il est dans la fenêtre
    pub mouse: Option<(f64, f64)>,
    /// bouton gauche enfoncé ; enfoncé / relâché depuis la dernière image (pour l'interface)
    down: bool,
    pressed: bool,
    released: bool,
    /// glisser pour faire défiler : dernier x et distance parcourue
    drag: Option<(f64, f64)>,
    /// fin de bataille : temps avant les résultats
    ending: Option<f64>,
    pub result: Option<ResultInfo>,
    /// résultats demandés (victoire ?) : le jeu les compte dans la sauvegarde et remplace
    /// `result` par ce qu'elle donne (`game.rs`)
    pub result_request: Option<bool>,
    /// résultats fermés : la bataille est finie
    pub finished: bool,
    /// sons émis par la bataille (nom, volume), joués par le jeu
    pub sounds: Vec<(String, f64)>,
    reward: (i64, String, i64, String),
    /// temps écoulé depuis la dernière image (animations de l'interface)
    frame_dt: f64,
}

impl BattleScene {
    pub async fn load(assets: &Assets, data: &GameData, setup: &GameSetup, seed: u32) -> Result<Self, String> {
        let spells = setup.all_spells();
        let (symbols, bg) = required_assets(data, setup.stage, &setup.hero_list(), &setup.formation, &spells)?;
        let font = load_font(&assets.read(DAMAGE_FONT).await?)?;
        let (sheet, glyphs) = glyph_sheet(&font);
        // ce que la barre affiche, connu avant le chargement des planches
        let bonus = |n: &str| setup.bonus.iter().find(|(k, _)| k == n).map(|(_, b)| b.clone());
        let unit_row = |name: &str| data.units.iter().find(|u| u.name_id == name);
        let stage = ew5_sim::data::stage_data(data, setup.stage)?.clone();
        let mut hud = HudData {
            hero_id: unit_row(&setup.hero).map_or(0, |u| u.id),
            hero_type: setup.hero.clone(),
            ..Default::default()
        };
        let multi = stage.player_base.is_some() && stage.enemy_base.is_some();
        if multi {
            hud.global_spells = true;
            hud.heroes = setup.hero_list().iter().map(|h| (unit_row(h).map_or(0, |u| u.id), h.clone())).collect();
        }
        for (unit, names) in &setup.spells {
            let list = names
                .iter()
                .take(4)
                .filter_map(|n| data.abilities.iter().find(|a| &a.name_id == n))
                .map(|a| HudSpell {
                    name: a.name_id.clone(),
                    ability_id: a.id,
                    title: a.name_str.clone(),
                    cost: a.spell_manacost.unwrap_or(0.0),
                })
                .collect();
            hud.spells.push((unit.clone(), list));
        }
        for unit in &setup.formation {
            if unit.is_empty() {
                // emplacement vide (campagne) : gardé pour que les suivants restent à leur héros
                hud.slots.push(HudSlot {
                    unit_id: 0,
                    name: String::new(),
                    pop: 0.0,
                    type_id: String::new(),
                });
            } else if let Some(u) = unit_row(unit) {
                hud.slots.push(HudSlot {
                    unit_id: u.id,
                    name: u.name_str.clone(),
                    pop: u.pop,
                    type_id: unit.clone(),
                });
            }
        }
        let banners = Banners::load(assets).await?;
        let mut requests = hud.requests(data, stage.unit_reward.as_deref(), stage.item_reward.as_deref());
        requests.extend(banners.requests());
        requests.extend(cursor_requests());
        let mut ui_load = UiLoad::new(assets, requests, TEXTURE_PAGE).await?;
        let mut extras = vec![Sheet::Rgba(sheet), Sheet::Rgba(fog_image())];
        extras.extend(ui_load.take_sheets());
        let atlas = load_unit_atlas(assets, &symbols, Some(&bg), extras, TEXTURE_PAGE).await?;
        let ui = ui_load.finish(&atlas.extras, 2, atlas.rgba_page);
        let heroes = setup.hero_list();
        let party = BattleParty {
            heroes: &heroes,
            formation: &setup.formation,
            bonus: &bonus,
        };
        let prepared = prepare_battle(data, setup.stage, &party, atlas.fps, &|s| atlas.units.get(s).map(crate::anim_info))?;
        // groupes : ceux que la bataille a vraiment (même ordre que la formation)
        hud.slots.truncate(prepared.setup.slots.len());
        for (slot, s) in hud.slots.iter_mut().zip(&prepared.setup.slots) {
            slot.pop = s.pop;
        }
        let kinds = prepared.types.iter().map(|t| (t.symbol.clone(), t.structure)).collect();
        let battle = Battle::new(prepared.setup, seed);
        let art = WorldArt::new(&atlas, kinds, &battle);
        let background = Background::new(atlas.background.as_ref().ok_or("Décor non chargé")?, atlas.page);
        let texts = DamageTexts::new(&glyphs, &atlas.extras[0], seed);
        let fog = Fog::new(&atlas.extras[1], atlas.rgba_page, prepared.stage.id);
        let weather = Weather::new(prepared.stage.background_variant.unwrap_or(0.0), seed);
        // récompenses du niveau (la sauvegarde dira plus tard si l'unité était déjà débloquée)
        let unit = stage.unit_reward.as_deref().and_then(unit_row);
        let item = stage
            .item_reward
            .as_deref()
            .and_then(|n| data.items.iter().find(|i| i.name_id == n));
        let reward = (
            unit.map_or(0, |u| u.id),
            unit.map_or(String::new(), |u| u.name_str.clone()),
            item.map_or(0, |i| i.id),
            item.map_or(String::new(), |i| i.name_str.clone()),
        );
        Ok(Self {
            atlas,
            battle,
            stage: prepared.stage,
            background,
            art,
            texts,
            fog,
            weather,
            ui,
            hud,
            banners,
            banner: None,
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
            mouse: None,
            down: false,
            pressed: false,
            released: false,
            drag: None,
            ending: None,
            result: None,
            result_request: None,
            finished: false,
            sounds: Vec::new(),
            reward,
            frame_dt: 0.0,
        })
    }

    /// Envoie les planches du niveau à la carte graphique.
    pub fn upload(&self, r: &mut Renderer) {
        let a = &self.atlas;
        r.set_sheets(a.page, a.layers, a.compressed_layers, a.rgba_page, &a.sheets);
    }

    fn scale(&self) -> f64 {
        scene_scale(self.win.0, self.win.1)
    }

    fn bar_h(&self) -> f64 {
        BAR_H * self.scale()
    }

    /// Le pointeur est-il sur la barre (ou une fenêtre ouverte) : la bataille ne reçoit pas le clic.
    fn over_ui(&self, y: f64) -> bool {
        self.paused || self.result.is_some() || y >= self.win.1 - self.bar_h()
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
        self.cam.y = VIEW_BOTTOM - (hud_top - h / 2.0) / self.cam.zoom;
    }

    pub fn screen_to_world_x(&self, sx: f64) -> f64 {
        (sx - self.win.0 / 2.0) / self.cam.zoom + self.cam.x
    }

    /// Fait avancer la bataille de `elapsed` secondes (borné) : défilement, puis pas fixes, fin
    /// de bataille.
    pub fn update(&mut self, elapsed: f64) {
        let elapsed = elapsed.clamp(0.0, 0.25);
        self.frame_dt += elapsed;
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
        if self.paused || self.result.is_some() {
            return;
        }
        self.acc += elapsed * self.speed;
        let mut guard = 0;
        while self.acc >= DT && guard < 40 {
            self.tick();
            self.acc -= DT;
            guard += 1;
        }
        if let Some(b) = &mut self.banner {
            b.update(elapsed);
        }
        if self.battle.result.is_some() && self.ending.is_none() {
            self.begin_ending();
        }
        if let Some(t) = &mut self.ending {
            *t -= elapsed;
            if *t <= 0.0 && self.result.is_none() {
                self.show_result(self.battle.result == Some(Outcome::Win));
            }
        }
    }

    /// Un pas fixe : simulation, puis brouillard et météo.
    pub fn tick(&mut self) {
        self.battle.step();
        self.texts.step();
        let u = self.battle.units();
        self.art.emerging.retain_mut(|(i, age)| {
            *age += DT;
            *age < EMERGE_S && u.alive[*i] != 0
        });
        let half = self.win.0 / self.cam.zoom / 2.0;
        for e in self.battle.take_events() {
            match e {
                Event::Emerge(i) => self.art.emerging.push((i, 0.0)),
                Event::Text(text, style, x, y) => self.texts.spawn(&text, style, x, y),
                // un peu plus bas quand c'est hors de l'écran
                Event::Sound(name, volume, x) => {
                    let far = (x - self.cam.x).abs() > half + 100.0;
                    self.sounds.push((name, if far { volume * 0.35 } else { volume }));
                }
            }
        }
        let u = self.battle.units();
        for i in 0..self.battle.high() {
            if u.alive[i] != 0 && u.team[i] == 0 {
                self.fog.ally(f64::from(u.x[i]));
            }
        }
        self.fog.step();
        let hw = self.win.0 / self.cam.zoom / 2.0;
        self.weather.step(self.cam.x - hw, self.cam.x + hw, VIEW_BOTTOM);
    }

    /// Fin de la bataille : sélection vidée, bannière, résultats un peu plus tard.
    fn begin_ending(&mut self) {
        self.selected.clear();
        self.spell = None;
        self.banner = Some(self.banners.start(self.battle.result == Some(Outcome::Win)));
        self.ending = Some(RESULT_DELAY);
    }

    /// Résultats (BattleResult) : expérience du niveau et des ennemis vaincus, récompenses. Sans
    /// sauvegarde (bataille lancée seule), comptés ici ; dans le jeu, `game.rs` les remplace.
    pub fn show_result(&mut self, win: bool) {
        self.banner = None;
        self.ending = Some(0.0);
        self.result_request = Some(win);
        let kills = f64::from(self.battle.kills()[0]);
        let mut bonus = (kills * 0.3).floor();
        if !win {
            bonus = (bonus * 0.5).floor();
        }
        let (unit_id, unit_name, item_id, item_name) = if win {
            self.reward.clone()
        } else {
            (0, String::new(), 0, String::new())
        };
        self.result = Some(ResultInfo {
            win,
            exp: if win { self.stage.exp_reward.unwrap_or(0.0) } else { 0.0 },
            bonus,
            unit_id,
            unit_name,
            item_id,
            item_name,
            gold: false,
        });
    }

    /// Fraction du pas en cours (interpolation du dessin).
    pub fn alpha(&self) -> f64 {
        if self.paused {
            0.0
        } else {
            (self.acc / DT).min(1.0)
        }
    }

    /// Ce que la barre affiche à cette image.
    fn hud_state(&self) -> HudState {
        let b = &self.battle;
        let counts = b
            .setup()
            .slots
            .iter()
            .enumerate()
            .map(|(n, s)| {
                let count = b.group_count(s.group);
                let delay = s.spawn_delay * 24.0 / 22.0;
                let spawn = if f64::from(count) >= s.pop {
                    1.0
                } else {
                    (1.0 - b.slot_timer(n) / delay).clamp(0.0, 1.0)
                };
                (count, spawn)
            })
            .collect();
        HudState {
            hero_hp: b.hero_hp(),
            danger: b.result.is_none() && b.hero_hp() < 0.4,
            selected: self.selected.clone(),
            spell: self.spell.as_ref().map(|s| s.0.clone()),
            counts,
            mana: b.mana,
            mana_max: b.setup().rules.mana_max,
            speed: self.speed as u8,
            heroes: (0..b.hero_count()).map(|h| (b.hero_hp_of(h), b.hero_respawn(h))).collect(),
            bases: [b.base_hp(0), b.base_hp(1)],
        }
    }

    /// Dessine la bataille puis l'interface dans `target` (w × h pixels réels, `dpr` pixels par
    /// px logique).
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
        self.texts.draw(&mut out, alpha); // contINFO
        self.fog
            .draw(&mut out, self.cam.x + half_w, self.cam.y - half_h, self.cam.y + half_h); // contFOG
        self.weather.draw(&mut out, &self.atlas.units, alpha); // contFILTER, au-dessus du brouillard
        r.data = out;
        r.draw(target, view, [0.2, 0.3, 0.28]);
        self.render_ui(r, target, w, h, dpr);
    }

    /// L'interface, par-dessus la bataille ; applique ce que le joueur y a demandé.
    fn render_ui(&mut self, r: &mut Renderer, target: &wgpu::TextureView, w: f64, h: f64, dpr: f64) {
        let s = self.scale();
        let input = Input {
            mouse: self.mouse.map(|(x, y)| (x / s, y / s)),
            down: self.down,
            pressed: self.pressed,
            released: self.released,
        };
        (self.pressed, self.released) = (false, false);
        let dt = std::mem::take(&mut self.frame_dt);
        self.ui.begin(w, h, dpr, input, dt);
        // sous la barre, comme dans l'original
        if let Some(c) = self.order_cursor() {
            order_cursor(&mut self.ui, &c);
        }
        let state = self.hud_state();
        crate::hud::base_bars(&mut self.ui, &state);
        let mut actions = battle_bar(&mut self.ui, &self.hud, &state);
        if let Some(b) = &self.banner {
            b.draw(&mut self.ui);
        }
        if self.paused {
            actions.extend(battle_menu(&mut self.ui, self.speed as u8));
        }
        if let Some(res) = &self.result {
            // la barre ne répond plus pendant les résultats
            actions = result_dialog(&mut self.ui, res);
        }
        let view = self.ui.end(r);
        r.draw_over(target, view);
        for a in actions {
            self.act(a);
        }
    }

    /// Le pointeur est-il sur un élément cliquable de l'interface (dernière image) ?
    pub fn hot(&self) -> bool {
        self.ui.hot()
    }

    /// Curseur d'ordre à montrer : souris sur la fenêtre, unités ou sort choisis, bataille en
    /// cours (ni pause, ni fin).
    fn order_cursor(&self) -> Option<OrderCursor> {
        let (mx, _) = self.mouse?;
        if self.paused || self.ending.is_some() || self.result.is_some() || (self.selected.is_empty() && self.spell.is_none()) {
            return None;
        }
        let spell = self.spell.as_ref().map(|s| s.0.as_str());
        Some(OrderCursor {
            x: mx,
            // 30 au-dessus du sol (y = 0 du monde), comme le repère de l'original
            y: (-30.0 - self.cam.y) * self.cam.zoom + self.win.1 / 2.0,
            zoom: self.cam.zoom,
            spell: spell.is_some(),
            area: spell.and_then(|n| self.battle.spell_area(n)),
            forbidden: self.fog.inside(self.screen_to_world_x(mx)),
        })
    }

    /// Applique une demande de l'interface.
    pub fn act(&mut self, a: HudAction) {
        let ending = self.ending.is_some();
        match a {
            HudAction::Toggle(sel) if !ending && !self.paused => {
                self.spell = None;
                if let Some(i) = self.selected.iter().position(|&s| s == sel) {
                    self.selected.remove(i);
                } else {
                    self.selected.push(sel);
                }
            }
            HudAction::Spell(n) if !ending && !self.paused => {
                let Some(sp) = self.hud.shown_spells(&self.selected).get(n).cloned() else {
                    return;
                };
                if self.battle.mana < sp.cost {
                    return;
                }
                self.spell = if self.spell.as_ref().is_some_and(|s| s.0 == sp.name) {
                    None
                } else {
                    Some((sp.name, sp.cost))
                };
            }
            HudAction::AllForward | HudAction::AllRetreat if !ending && !self.paused => {
                let x = if a == HudAction::AllForward { MARCH_X } else { RETREAT_X };
                for s in self.all() {
                    self.battle.set_flag(s, x);
                }
            }
            HudAction::SelForward | HudAction::SelRetreat if !ending && !self.paused => {
                let x = if a == HudAction::SelForward { MARCH_X } else { RETREAT_X };
                for s in std::mem::take(&mut self.selected) {
                    self.battle.set_flag(s, x);
                }
                self.spell = None;
            }
            HudAction::Menu if !ending => self.paused = true,
            HudAction::Resume => self.paused = false,
            HudAction::Speed(n) => self.speed = f64::from(n),
            HudAction::GiveUp => {
                self.paused = false;
                self.show_result(false);
            }
            HudAction::CloseResult => self.finished = true,
            _ => {}
        }
    }

    /// Groupes que le joueur commande avec « tout le monde » : le héros et ses groupes.
    pub fn all(&self) -> Vec<Squad> {
        (0..self.battle.hero_count()).map(Squad::Hero).chain(self.slots()).collect()
    }

    /// Les groupes de la formation.
    fn slots(&self) -> impl Iterator<Item = Squad> {
        (0..self.battle.setup().slots.len()).map(Squad::Slot)
    }

    /// Ordre aux unités choisies, ou sort, au point x du monde (clicEXECUTE : rien dans le
    /// brouillard).
    pub fn click(&mut self, x: f64) {
        if self.fog.inside(x) {
            return;
        }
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

    /// Bouton gauche enfoncé en (x, y) px logiques.
    pub fn pointer_down(&mut self, x: f64, y: f64) {
        (self.down, self.pressed) = (true, true);
        if !self.over_ui(y) {
            self.drag = Some((x, 0.0));
        }
    }

    /// Bouton droit : annule la sélection et le sort.
    pub fn pointer_secondary(&mut self) {
        self.selected.clear();
        self.spell = None;
    }

    /// Le pointeur bouge ; bouton enfoncé sur la bataille, la vue suit.
    pub fn pointer_move(&mut self, x: f64, y: f64) {
        self.mouse = Some((x, y));
        if let Some((last, moved)) = self.drag {
            let dx = x - last;
            self.cam.x -= dx / self.cam.zoom;
            self.clamp_camera();
            self.drag = Some((x, moved + dx.abs()));
        }
    }

    /// Bouton relâché : un clic (sans glisser) sur la bataille donne l'ordre ou lance le sort.
    pub fn pointer_up(&mut self, x: f64) {
        (self.down, self.released) = (false, true);
        if let Some((_, moved)) = self.drag.take() {
            if moved < 6.0 && !self.paused && self.ending.is_none() {
                self.click(self.screen_to_world_x(x));
            }
        }
    }

    /// Raccourcis de l'original (BattleSystem.update), inactifs pendant une pause :
    /// 1 héros, 2 à 7 groupes 1 à 6 · C tous les groupes, V avec le héros · X / Z tout le monde
    /// avance / recule · N / B la sélection avance / recule · Espace : ordre ou sort au repère ·
    /// Échap : annule la sélection · P : menu · M : vitesse suivante · S : le héros recule.
    /// Menu ouvert : Échap ou P reprennent, M change la vitesse. Résultats : Entrée ou Échap.
    pub fn key_down(&mut self, code: &str, repeat: bool) {
        if !self.keys.iter().any(|k| k == code) {
            self.keys.push(code.to_string());
        }
        if repeat {
            return;
        }
        if self.result.is_some() {
            if matches!(code, "Enter" | "NumpadEnter" | "Escape") {
                self.act(HudAction::CloseResult);
            }
            return;
        }
        if self.paused {
            match code {
                "Escape" | "KeyP" => self.act(HudAction::Resume),
                "KeyM" => self.speed = self.speed % 3.0 + 1.0,
                _ => {}
            }
            return;
        }
        if self.ending.is_some() {
            return;
        }
        let digit = code
            .strip_prefix("Digit")
            .or_else(|| code.strip_prefix("Numpad"))
            .and_then(|d| d.parse::<usize>().ok());
        if let Some(n @ 1..=9) = digit {
            // 1 : le héros ; 2 à 7 : les groupes ; avec 3 héros : 3 touches par héros
            let sel = if self.hud.heroes.len() > 1 {
                match (n - 1) % 3 {
                    0 => Squad::Hero((n - 1) / 3),
                    r => Squad::Slot((n - 1) / 3 * 2 + r - 1),
                }
            } else if n == 1 {
                Squad::Hero(0)
            } else {
                Squad::Slot(n - 2)
            };
            if self.all().contains(&sel) {
                self.selected = vec![sel];
                self.spell = None;
            }
            return;
        }
        match code {
            "Escape" => {
                self.selected.clear();
                self.spell = None;
            }
            "KeyX" => self.act(HudAction::AllForward),
            "KeyZ" => self.act(HudAction::AllRetreat),
            "KeyC" => self.selected = self.slots().collect(),
            "KeyV" => self.selected = self.all(),
            "KeyN" => self.act(HudAction::SelForward),
            "KeyB" => self.act(HudAction::SelRetreat),
            "KeyS" => {
                self.selected = vec![Squad::Hero(0)];
                self.act(HudAction::SelRetreat);
            }
            "KeyP" => self.act(HudAction::Menu),
            "KeyM" => self.speed = self.speed % 3.0 + 1.0,
            "Space" => {
                if let Some((mx, _)) = self.mouse {
                    self.click(self.screen_to_world_x(mx));
                }
            }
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
