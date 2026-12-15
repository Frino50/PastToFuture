//! Le jeu entier : enchaînement des écrans.
//!   écran titre → choix du héros → carte du monde → zone → choix du niveau →
//!   bataille → résultats → carte du monde.
//! Chaque écran charge ses images en arrivant (les briques et les images déjà préparées restent
//! en cache) ; la bataille charge ses planches. La sauvegarde est tenue ici : résultats des
//! batailles, succès (au plus un par passage sur la carte, sans fenêtre surgissante).

use std::collections::HashMap;

use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::keyboard::PhysicalKey;

use crate::assets::Assets;
use crate::atlas::{load_unit_atlas, UnitAtlas};
use crate::audio::Audio;
use crate::bricks::{Input, Ui};
use crate::fonts::UiText;
use crate::gpu::Renderer;
use crate::hud::ResultInfo;
use crate::save::Save;
use crate::scene::{scene_scale, BattleScene, GameSetup, TEXTURE_PAGE};
use crate::screens::camp::CampScreen;
use crate::screens::cover::CoverScreen;
use crate::screens::cutscene::{parse_cutscenes, CutsceneScreen, Page};
use crate::screens::formation::FormationScreen;
use crate::screens::hero::HeroScreen;
use crate::screens::map::MapScreen;
use crate::screens::menus::{AchievementScreen, CreditsScreen, OptionsScreen};
use crate::screens::{GameCtx, Nav, Screen};
use crate::ui::ImageCache;

pub struct Game {
    pub ctx: GameCtx,
    ui: Ui,
    cache: ImageCache,
    screen: Option<Box<dyn Screen>>,
    battle: Option<BattleScene>,
    /// fin du héros à montrer après les résultats (première victoire au niveau 12)
    finale: bool,
    /// planches de l'écran à envoyer à la carte graphique
    atlas: Option<UnitAtlas>,
    /// l'écran affiché, ou celui à charger avant la prochaine image
    pub nav: Nav,
    pending: Option<Nav>,
    /// bataille tout juste chargée : ses planches sont à envoyer à la carte graphique
    fresh: bool,
    /// carte ou zone d'où les menus de la barre ont été ouverts (et où ils reviennent)
    map_area: u8,
    /// textes des cinématiques, lus à la première
    cutscenes: Option<HashMap<String, Vec<Page>>>,
    /// rideau noir qui s'efface (début, temps de l'interface) : l'écran titre finit sur du noir
    curtain: Option<f64>,
    /// fenêtre (px logiques)
    win: (f64, f64),
    mouse: Option<(f64, f64)>,
    down: bool,
    pressed: bool,
    released: bool,
    pub quit: bool,
}

impl Game {
    /// Données du jeu et polices ; le premier écran se charge à la première image.
    pub async fn new(assets: Assets, first: Nav) -> Result<Self, String> {
        let data = ew5_sim::data::parse_game_data(&assets.read("data/game.json").await?)?;
        let mut save = Save::new(&data);
        // départ direct sur la carte ou une bataille (outils de vérification) : la partie du
        // héros 1, le choix du héros étant sauté
        if !matches!(first, Nav::Cover | Nav::HeroSelect) && !save.load(&data, 1) {
            save.equip_starting();
            save.write();
        }
        let ui = Ui::new(UiText::load(&assets).await?);
        let audio = Audio::new(&assets).await;
        Ok(Self {
            ctx: GameCtx { assets, data, save, audio },
            ui,
            cache: ImageCache::default(),
            screen: None,
            battle: None,
            finale: false,
            atlas: None,
            map_area: 0,
            cutscenes: None,
            curtain: None,
            nav: first.clone(),
            pending: Some(first),
            fresh: false,
            win: (1280.0, 720.0),
            mouse: None,
            down: false,
            pressed: false,
            released: false,
            quit: false,
        })
    }

    /// Héros, formation, sorts et bonus de la sauvegarde pour une bataille (setupOf).
    pub fn setup_of(&self, stage: i64) -> GameSetup {
        if crate::war::is_war(stage) {
            return self.ctx.save.war_setup(&self.ctx.data, stage);
        }
        let (data, save) = (&self.ctx.data, &self.ctx.save);
        let hero = save.hero_name(data);
        let formation = save.formation(data);
        let units: Vec<String> = std::iter::once(hero.clone()).chain(formation.iter().cloned()).collect();
        GameSetup {
            heroes: Vec::new(),
            stage,
            spells: units.iter().map(|u| (u.clone(), save.spells_of(data, u))).collect(),
            bonus: units.iter().map(|u| (u.clone(), save.bonus(data, u))).collect(),
            hero,
            formation,
        }
    }

    /// Un écran est demandé : il se charge avant la prochaine image (`load`).
    pub fn loading(&self) -> bool {
        self.pending.is_some()
    }

    /// Charge l'écran demandé. Sur PC, `frame` l'attend lui-même ; sur le web, la page attend
    /// ce chargement entre deux images (les fichiers arrivent par le réseau).
    pub async fn load(&mut self) {
        if let Some(nav) = self.pending.take() {
            if let Err(e) = self.go(nav).await {
                log::error!("{e}");
            }
            self.fresh = true;
        }
    }

    /// Va à un écran : le construit et charge ses images (ou la bataille et ses planches).
    async fn go(&mut self, nav: Nav) -> Result<(), String> {
        self.battle = None;
        self.screen = None;
        if !matches!(nav, Nav::Cover | Nav::HeroSelect | Nav::Quit) {
            self.ctx.save.ensure_war(&self.ctx.data);
        }
        self.ui.clear_toast();
        self.music(&nav);
        if let Nav::Battle(stage) = nav {
            self.finale = stage == 12 && self.ctx.save.stage_value(12) == 0;
            let setup = self.setup_of(stage);
            let seed = (self.ui.time * 1000.0) as u32 ^ 0x9e37_79b9;
            let mut b = BattleScene::load(&self.ctx.assets, &self.ctx.data, &setup, seed).await?;
            b.fit(self.win.0, self.win.1, true);
            // vitesse des Options, gardée d'une bataille à l'autre
            b.speed = f64::from(self.ctx.save.game_speed());
            self.nav = nav;
            self.battle = Some(b);
            return Ok(());
        }
        let screen: Box<dyn Screen> = match &nav {
            Nav::Map(area) => {
                // GameFramework.achievementCheck : au plus un succès par arrivée sur la carte du
                // monde (pas au retour d'un menu de la barre, ouvert par-dessus dans l'original)
                let from_menu = matches!(self.nav, Nav::Achievements | Nav::Options | Nav::Credits | Nav::Formation | Nav::Camp(_));
                if *area == 0 && !from_menu && self.ctx.save.achievement_update(&self.ctx.data) > 0 {
                    self.ctx.save.write();
                }
                self.map_area = *area;
                Box::new(MapScreen::new(&self.ctx, *area))
            }
            Nav::Formation => Box::new(FormationScreen::new(&self.ctx, self.map_area)),
            Nav::Camp(_) => Box::new(CampScreen::new(self.map_area)),
            Nav::Achievements => Box::new(AchievementScreen::new(self.map_area)),
            Nav::Options => Box::new(OptionsScreen::new(self.map_area)),
            Nav::Credits => Box::new(CreditsScreen::new(self.map_area)),
            Nav::Cover => Box::new(CoverScreen::new((self.ui.time * 1000.0) as u64 ^ 0x2545_f491_4f6c_dd1d)),
            Nav::HeroSelect => {
                if self.nav == Nav::Cover {
                    self.curtain = Some(f64::NAN);
                }
                Box::new(HeroScreen::new(&mut self.ctx))
            }
            Nav::Cutscene(name, then) => {
                if self.cutscenes.is_none() {
                    let json = self.ctx.assets.read("data/cutscenes.json").await?;
                    self.cutscenes = Some(parse_cutscenes(&json)?);
                }
                let pages = self.cutscenes.as_ref().and_then(|c| c.get(name)).cloned().unwrap_or_default();
                Box::new(CutsceneScreen::new(pages, (**then).clone()))
            }
            Nav::Quit => {
                self.quit = true;
                return Ok(());
            }
            // écrans pas encore portés : la carte
            _ => return Box::pin(self.go(Nav::Map(0))).await,
        };
        let requests = screen.requests(&self.ctx);
        self.ui.reload(&self.ctx.assets, requests, TEXTURE_PAGE, &mut self.cache).await?;
        let atlas = load_unit_atlas(&self.ctx.assets, &[], None, self.ui.take_sheets(), TEXTURE_PAGE).await?;
        self.ui.attach(&atlas.extras, 0, atlas.rgba_page);
        self.atlas = Some(atlas);
        self.screen = Some(screen);
        self.nav = nav;
        Ok(())
    }

    /// Musique de l'écran (SoundManager) ; les autres écrans gardent celle qui joue.
    fn music(&mut self, nav: &Nav) {
        let hero_theme = crate::menu_data::hero_theme;
        let name = match nav {
            Nav::Cover => "bgm_cover".to_string(),
            Nav::Map(_) => "bgm_worldmap".to_string(),
            Nav::Formation | Nav::Camp(_) => hero_theme(self.ctx.save.data.hero_id),
            Nav::Cutscene(name, _) if name.starts_with("ending-") => hero_theme(self.ctx.save.data.hero_id),
            Nav::Battle(stage) => self
                .ctx
                .data
                .stages
                .iter()
                .find(|s| s.id == *stage)
                .and_then(|s| s.bgm.clone())
                .unwrap_or_else(|| "bgm_battle".to_string()),
            // choix du héros : le thème du héros choisi (HeroScreen)
            _ => return,
        };
        self.ctx.audio.play_bgm(&name, true);
    }

    /// Une image : avance, dessine, applique ce que le joueur a demandé.
    pub fn frame(&mut self, r: &mut Renderer, target: &wgpu::TextureView, w: f64, h: f64, dpr: f64, dt: f64) {
        let (lw, lh) = (w / dpr, h / dpr);
        if self.win != (lw, lh) {
            self.win = (lw, lh);
            if let Some(b) = &mut self.battle {
                b.fit(lw, lh, false);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        pollster::block_on(self.load());
        if std::mem::take(&mut self.fresh) {
            if let Some(b) = &self.battle {
                b.upload(r);
            }
        }
        let s = &self.ctx.save.data;
        self.ctx.audio.set_levels(s.bgm_volume, s.se_volume);
        self.ctx.audio.update(dt);
        if let Some(atlas) = self.atlas.take() {
            r.set_sheets(atlas.page, atlas.layers, atlas.compressed_layers, atlas.rgba_page, &atlas.sheets);
        }
        if let Some(b) = &mut self.battle {
            b.update(dt);
            // vitesse changée en bataille (touche M, menu) : c'est le nouveau réglage
            let speed = b.speed as u8;
            if speed != self.ctx.save.game_speed() {
                self.ctx.save.set_game_speed(speed);
                self.ctx.save.write();
            }
            if let Some(win) = b.result_request.take() {
                let stage = b.stage.clone();
                let kills = f64::from(b.battle.kills()[0]);
                let rw = self.ctx.save.apply_result(&self.ctx.data, &stage, win, kills);
                self.ctx.audio.play_bgm(if win { "bgm_win" } else { "bgm_lose" }, false);
                b.result = Some(ResultInfo {
                    win,
                    exp: rw.exp,
                    bonus: rw.bonus,
                    unit_id: rw.unit_id,
                    unit_name: rw.unit_name,
                    item_id: rw.item_id,
                    item_name: rw.item_name,
                    gold: crate::war::is_war(stage.id),
                });
            }
            for (name, volume) in b.sounds.drain(..) {
                self.ctx.audio.play(&name, volume);
            }
            b.render(r, target, w, h, dpr);
            if b.finished {
                let hero = self.ctx.save.data.hero_id;
                self.pending = Some(if std::mem::take(&mut self.finale) && b.result.as_ref().is_some_and(|r| r.win) {
                    Nav::Cutscene(format!("ending-{hero}"), Box::new(Nav::Map(0)))
                } else {
                    Nav::Map(0)
                });
            }
            return;
        }
        let s = scene_scale(lw, lh);
        let input = Input {
            mouse: self.mouse.map(|(x, y)| (x / s, y / s)),
            down: self.down,
            pressed: self.pressed,
            released: self.released,
        };
        (self.pressed, self.released) = (false, false);
        self.ui.begin(w, h, dpr, input, dt);
        let nav = match &mut self.screen {
            Some(screen) => screen.frame(&mut self.ui, &mut self.ctx),
            None => None,
        };
        self.ui.draw_toast();
        if let Some(t0) = self.curtain {
            // le rideau part de la première image du nouvel écran : 0,6 s, ease-out
            let t0 = if t0.is_nan() { self.ui.time } else { t0 };
            let f = (self.ui.time - t0) / 0.6;
            self.curtain = (f < 1.0).then_some(t0);
            let (w, h) = (self.ui.w, self.ui.h);
            self.ui.fill([0.0, 0.0, w, h], [0.0, 0.0, 0.0, 1.0 - crate::paint::ease_out(f)]);
        }
        let view = self.ui.end(r);
        r.draw(target, view, [0.0, 0.0, 0.0]);
        if let Some(nav) = nav {
            self.pending = Some(nav);
        }
    }

    /// Le pointeur est-il sur un élément cliquable (dernière image) : curseur du survol.
    pub fn hot(&self) -> bool {
        match &self.battle {
            Some(b) => b.hot(),
            None => self.ui.hot(),
        }
    }

    /// La bataille en cours, s'il y en a une.
    pub fn battle_mut(&mut self) -> Option<&mut BattleScene> {
        self.battle.as_mut()
    }

    /// Outil de vérification : état de l'écran affiché (voir `Screen::dev`).
    pub fn dev(&mut self, arg: &str) {
        if let Some(s) = &mut self.screen {
            s.dev(arg, &self.ctx);
        }
    }

    pub fn pointer_move(&mut self, x: f64, y: f64) {
        self.mouse = Some((x, y));
        if let Some(b) = &mut self.battle {
            b.pointer_move(x, y);
        }
    }

    pub fn pointer_left(&mut self) {
        self.mouse = None;
        if let Some(b) = &mut self.battle {
            b.mouse = None;
        }
    }

    pub fn pointer_down(&mut self) {
        self.ctx.audio.unlock();
        let (x, y) = self.mouse.unwrap_or((0.0, 0.0));
        (self.down, self.pressed) = (true, true);
        if let Some(b) = &mut self.battle {
            b.pointer_down(x, y);
        }
    }

    pub fn pointer_up(&mut self) {
        let (x, _) = self.mouse.unwrap_or((0.0, 0.0));
        (self.down, self.released) = (false, true);
        if let Some(b) = &mut self.battle {
            b.pointer_up(x);
        }
    }

    pub fn pointer_secondary(&mut self) {
        if let Some(b) = &mut self.battle {
            b.pointer_secondary();
        }
    }

    pub fn key_down(&mut self, code: &str, repeat: bool) {
        self.ctx.audio.unlock();
        if let Some(b) = &mut self.battle {
            b.key_down(code, repeat);
        } else if !repeat {
            if let Some(nav) = self.screen.as_mut().and_then(|s| s.key(code, &mut self.ctx)) {
                self.pending = Some(nav);
            }
        }
    }

    pub fn key_up(&mut self, code: &str) {
        if let Some(b) = &mut self.battle {
            b.key_up(code);
        }
    }

    /// Clavier et souris de la fenêtre (PC) ou du canvas (web) ; `dpr` : pixels de l'écran par
    /// px logique.
    pub fn window_event(&mut self, event: &WindowEvent, dpr: f64) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                // les noms winit (ArrowLeft, KeyX, Digit1…) sont ceux de KeyboardEvent.code
                if let PhysicalKey::Code(code) = event.physical_key {
                    let code = format!("{code:?}");
                    match event.state {
                        ElementState::Pressed => self.key_down(&code, event.repeat),
                        ElementState::Released => self.key_up(&code),
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => self.pointer_move(position.x / dpr, position.y / dpr),
            WindowEvent::CursorLeft { .. } => self.pointer_left(),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => self.pointer_down(),
                ElementState::Released => self.pointer_up(),
            },
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => self.pointer_secondary(),
            // écran tactile : le doigt fait la souris (et ne laisse pas de survol en partant)
            WindowEvent::Touch(t) => {
                self.pointer_move(t.location.x / dpr, t.location.y / dpr);
                match t.phase {
                    TouchPhase::Started => self.pointer_down(),
                    TouchPhase::Moved => {}
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.pointer_up();
                        self.pointer_left();
                    }
                }
            }
            _ => {}
        }
    }
}
