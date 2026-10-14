//! Carte du monde et écrans des zones, portage de `src/ui/map/` (WorldMapScreen.vue,
//! mapLayout.ts, WorldMapBar.vue, LevelDialog.vue).
//!
//! Carte du monde : la carte peinte en plein écran, un drapeau par zone débloquée (clic : la
//! zone) et le drapeau vert du niveau bonus. Zone : la même carte agrandie sur le quart de la
//! zone, ses niveaux animés (« CLEAR ! » sous ceux déjà gagnés), le portail en zone 4.
//! Drapeaux et niveaux gardent leur taille d'origine à l'échelle de la scène d'origine
//! (700 × 476) et restent ancrés sur la carte. Un niveau choisi ouvre sa fenêtre (Back, Start).

use serde::Deserialize;

use super::{split_title, GameCtx, Nav, Screen};
use crate::bricks::{ink, Heading, Layers, Ring, RuleKind, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::gpu::SOLID;
use crate::menu_data::portrait_of;
use crate::paint::{grow, push_rotated, Rect};
use crate::ui::{Filter, UiRequest};

/// Scène du jeu d'origine.
const STAGE_W: f64 = 700.0;
const STAGE_H: f64 = 476.0;
const MAP_RATIO: f64 = 16.0 / 9.0;
/// Pied du mât de chaque drapeau de zone sur la carte peinte (fractions de l'image).
const AREA_FLAGS: [(f64, f64); 4] = [(0.76, 0.72), (0.365, 0.4), (0.235, 0.8), (0.735, 0.46)];
const BONUS_FLAG: (f64, f64) = (0.52, 0.6);
/// Drapeau d'origine : 103 unités de haut, pied du mât à 29 unités du bord gauche.
const FLAG_H: f64 = 103.0;
const FLAG_FOOT: f64 = 29.0;
/// La carte peinte reprend la carte d'origine (1400 × 940) : même hauteur, largeur réduite à
/// 83,78 % et décalée de 8,09 %.
const OLD_MAP: (f64, f64, f64, f64) = (1400.0, 940.0, 0.0809, 0.8378);
/// Coin haut gauche du quart de carte de chaque zone (unités de la carte d'origine).
const AREA_ORIGIN: [(f64, f64); 4] = [(700.0, 476.05), (0.0, 0.0), (0.0, 470.0), (700.0, 0.0)];
/// Part de la hauteur de la carte visible dans une zone.
const AREA_VIEW: f64 = 0.5;
/// Portail de la zone 4 : boîte dans l'écran de la zone.
const PORTAL: (f64, f64, f64, f64) = (80.0, 208.05, 117.0, 116.0);
/// Niveau bonus de la version HD (id 90) : forêt en pixel art à calques.
const BONUS: (i64, &str, &str, &str) = (
    90,
    "Bonus - The Twilight Forest",
    "A forest that appears on no map of the Realms, where dusk never ends. Something still guards its paths. \nDifficulty: Medium",
    "Defeat the guardian of the forest",
);

/// Place des niveaux dans l'écran de chaque zone (unités de la scène d'origine).
fn node_pos(area: u8, button: &str) -> Option<(f64, f64)> {
    let table: &[(&str, f64, f64)] = match area {
        1 => &[
            ("level1", 269.35, 260.05),
            ("level2", 373.1, 190.05),
            ("level3", 354.1, 54.05),
            ("extra1", 504.5, 157.05),
            ("trial1", 583.5, 332.05),
            ("extra2", 580.15, 54.05),
        ],
        2 => &[
            ("level1", 638.1, 312.05),
            ("level2", 527.85, 192.0),
            ("level3", 430.85, 344.15),
            ("extra1", 159.1, 278.1),
            ("trial1", 214.0, 111.0),
            ("extra2", 463.85, 69.05),
        ],
        3 => &[
            ("level1", 130.0, 200.95),
            ("level2", 261.75, 267.95),
            ("level3", 398.8, 310.0),
            ("extra1", 167.1, 304.95),
            ("trial1", 88.05, 89.9),
            ("extra2", 588.8, 89.9),
        ],
        4 => &[
            ("level1", 434.05, 361.05),
            ("level2", 259.75, 337.05),
            ("level3", 136.1, 270.05),
            ("extra1", 285.1, 30.0),
            ("trial1", 263.1, 170.05),
            ("extra2", 456.05, 218.05),
            ("trial2", 569.85, 170.05),
        ],
        _ => &[],
    };
    table.iter().find(|(b, ..)| *b == button).map(|&(_, x, y)| (x, y))
}

/// Images de l'animation d'un niveau, boîte autour de son point, place de « CLEAR ! ».
struct NodeArt {
    images: [&'static str; 3],
    boxes: [[f64; 4]; 3],
    clear: (f64, f64),
}

fn node_art(button: &str) -> NodeArt {
    if button.starts_with("trial") {
        NodeArt {
            images: ["level-trial-1", "level-trial-2", "level-trial-3"],
            boxes: [[-40.5, -51.0, 81.0, 76.0], [-42.25, -49.0, 85.0, 74.0], [-43.25, -46.0, 89.0, 71.0]],
            clear: (-33.0, 30.0),
        }
    } else if button.starts_with("extra") {
        NodeArt {
            images: ["level-extra-1", "level-extra-2", "level-extra-3"],
            boxes: [[-21.5, -34.5, 50.0, 61.0], [-21.5, -33.5, 50.0, 60.0], [-21.5, -30.5, 50.0, 57.0]],
            clear: (-30.0, 28.65),
        }
    } else {
        NodeArt {
            images: ["level-1", "level-2", "level-3"],
            boxes: [
                [-22.15, -35.0, 45.0, 60.0],
                [-21.1, -33.75, 44.0, 59.0],
                [-22.25, -33.0, 45.0, 58.0],
            ],
            clear: (-34.0, 28.65),
        }
    }
}
/// L'animation joue 1, 2, 3, 2, chaque image 9 images Flash.
const NODE_FRAMES: [usize; 4] = [0, 1, 2, 1];
const NODE_FRAME_S: f64 = 9.0 / 22.0;

#[derive(Deserialize, Clone, Debug)]
struct MapArea {
    area: u8,
    nodes: Vec<MapNode>,
}

#[derive(Deserialize, Clone, Debug)]
struct MapNode {
    button: String,
    stage: i64,
    title: String,
    desc: String,
    target: String,
    unlock: Option<String>,
}

/// Le niveau proposé (LevelInfo).
#[derive(Clone, Debug)]
struct LevelInfo {
    stage: i64,
    title: String,
    desc: String,
    target: String,
    cleared: bool,
    boss: Option<(i64, String)>,
}

/// Position sur la carte peinte (fractions) d'un point de la carte d'origine.
fn on_map(x: f64, y: f64) -> (f64, f64) {
    (OLD_MAP.2 + OLD_MAP.3 * x / OLD_MAP.0, y / OLD_MAP.1)
}

/// Échelle de la scène d'origine dans la fenêtre.
fn stage_scale(w: f64, h: f64) -> f64 {
    (w / STAGE_W).min(h / STAGE_H)
}

pub struct MapScreen {
    area: u8,
    areas: Vec<MapArea>,
    level: Option<LevelInfo>,
}

impl MapScreen {
    pub fn new(ctx: &GameCtx, area: u8) -> Self {
        let areas = serde_json::from_value(ctx.data.world_map.clone()).unwrap_or_default();
        Self { area, areas, level: None }
    }

    fn nodes(&self) -> &[MapNode] {
        self.areas.iter().find(|a| a.area == self.area).map_or(&[], |a| a.nodes.as_slice())
    }

    /// WorldMap.init : zones 2, 3, 4 débloquées après les niveaux 3, 6, 9.
    fn unlocked_areas(ctx: &GameCtx) -> [bool; 4] {
        let s = &ctx.save;
        [true, s.stage_value(3) >= 1, s.stage_value(6) >= 1, s.stage_value(9) >= 1]
    }

    /// Boss d'un niveau (première unité « boss ») ; une variante ennemie montre le médaillon de
    /// son unité de base.
    fn boss_of(ctx: &GameCtx, stage: i64) -> Option<(i64, String)> {
        let data = &ctx.data;
        let boss = data
            .stages
            .iter()
            .find(|s| s.id == stage)?
            .units
            .iter()
            .find(|u| u.role == "boss")?;
        let sym = data.unit_symbols.get(&boss.unit);
        let unit = data
            .units
            .iter()
            .find(|u| u.name_id == boss.unit)
            .or_else(|| {
                sym.and_then(|s| {
                    data.units
                        .iter()
                        .find(|u| u.name_id != s.base && data.unit_symbols.get(&u.name_id).is_some_and(|o| o.symbol == s.symbol))
                })
            })
            .or_else(|| sym.and_then(|s| data.units.iter().find(|u| u.name_id == s.base)))?;
        Some((unit.id, unit.name_str.clone()))
    }

    fn open(&mut self, ctx: &GameCtx, stage: i64, title: &str, desc: &str, target: &str) {
        self.level = Some(LevelInfo {
            stage,
            title: title.to_string(),
            desc: desc.to_string(),
            target: target.to_string(),
            cleared: ctx.save.stage_value(stage) >= 1,
            boss: Self::boss_of(ctx, stage),
        });
    }

    /// Carte en plein écran (« cover »), centrée.
    fn world_layout(w: f64, h: f64) -> Rect {
        let iw = w.max(h * MAP_RATIO);
        let ih = iw / MAP_RATIO;
        [(w - iw) / 2.0, (h - ih) / 2.0, iw, ih]
    }

    /// Carte d'une zone : la moitié de sa hauteur remplit l'écran, centrée sur le quart de la
    /// zone, sans montrer le bord de l'image.
    fn area_layout(area: u8, w: f64, h: f64) -> Rect {
        let origin = AREA_ORIGIN[usize::from(area) - 1];
        let ih = (h / AREA_VIEW).max(w / MAP_RATIO);
        let iw = ih * MAP_RATIO;
        let c = on_map(origin.0 + STAGE_W / 2.0, origin.1 + STAGE_H / 2.0);
        let x = (w / 2.0 - c.0 * iw).max(w - iw).min(0.0);
        let y = (h / 2.0 - c.1 * ih).max(h - ih).min(0.0);
        [x, y, iw, ih]
    }

    /// Point de l'écran d'origine de la zone → unités de la fenêtre.
    fn to_screen(&self, l: Rect, sx: f64, sy: f64) -> (f64, f64) {
        let origin = AREA_ORIGIN[usize::from(self.area) - 1];
        let (u, v) = on_map(origin.0 + sx, origin.1 + sy);
        (l[0] + u * l[2], l[1] + v * l[3])
    }

    /// Drapeau planté au point `at` de la carte peinte ; renvoie sa boîte et le clic.
    fn flag(ui: &mut Ui, l: Rect, at: (f64, f64), s: f64, bonus: bool) -> bool {
        let Some(im) = ui.image("map/flag") else { return false };
        let h = FLAG_H * s;
        let w = h * im.width / im.height;
        let r = [l[0] + at.0 * l[2] - FLAG_FOOT * s, l[1] + at.1 * l[3] - h, w, h];
        let base = if ui.hovered(r) { "map/flag-hover" } else { "map/flag" };
        // le drapeau levé a le même mât au même endroit, mais sa bannière flotte plus loin à
        // droite : image plus large, dessinée à sa propre largeur (même coin, même hauteur)
        let dw = ui.image(base).map_or(w, |im| h * im.width / im.height);
        let name = format!("{base}{}", if bonus { "-bonus" } else { "" });
        ui.draw_named(&name, [r[0], r[1], dw, h], [1.0; 4], 0);
        ui.clicked(r)
    }

    /// Barre du bas (WorldMapBar.vue) : Formation, Achievement, Options, Credits, puis Quit
    /// (carte) ou Back (zone).
    fn bar(ui: &mut Ui, area: u8) -> Option<Nav> {
        let r = [(ui.w - 1620.0) / 2.0, ui.h - 22.0 - 84.0, 1620.0, 84.0];
        ui.panel(r);
        let (x, y) = (r[0] + 22.0 + 30.0, r[1] + 22.0 + (40.0 - 54.0) / 2.0);
        let mut nav = None;
        for (i, (label, to)) in [
            ("Formation", Nav::Formation),
            ("Achievement", Nav::Achievements),
            ("Options", Nav::Options),
            ("Credits", Nav::Credits),
        ]
        .into_iter()
        .enumerate()
        {
            if ui.button([x + i as f64 * 272.0, y, 250.0, 54.0], i as u8 + 1, label, 22.0, true) {
                nav = Some(to);
            }
        }
        let (label, to) = if area == 0 { ("Quit", Nav::Cover) } else { ("Back", Nav::Map(0)) };
        if ui.button([r[0] + 1620.0 - 22.0 - 30.0 - 250.0, y, 250.0, 54.0], 2, label, 22.0, true) {
            nav = Some(to);
        }
        nav
    }
}

impl Screen for MapScreen {
    fn requests(&self, ctx: &GameCtx) -> Vec<UiRequest> {
        let mut v = vec![UiRequest::new("backgrounds/world-map.ktx2").named("world-map")];
        // drapeau du niveau bonus : filter: hue-rotate(95deg) saturate(1.2)
        for n in ["flag", "flag-hover"] {
            v.push(
                UiRequest::new(&format!("map/{n}.ktx2"))
                    .named(&format!("map/{n}-bonus"))
                    .filter(Filter::HueRotate(95.0))
                    .filter(Filter::Saturate(1.2)),
            );
        }
        for n in ["flag", "flag-hover", "portal"].iter().chain(&[
            "level-1",
            "level-2",
            "level-3",
            "level-extra-1",
            "level-extra-2",
            "level-extra-3",
            "level-trial-1",
            "level-trial-2",
            "level-trial-3",
        ]) {
            v.push(UiRequest::new(&format!("map/{n}.ktx2")).named(&format!("map/{n}")));
        }
        // médaillons des boss de la zone (et du niveau bonus), pour la fenêtre du niveau
        let stages: Vec<i64> = self.nodes().iter().map(|n| n.stage).chain([BONUS.0]).collect();
        for st in stages {
            if let Some((id, _)) = Self::boss_of(ctx, st) {
                for p in portrait_of(id).into_iter().flatten() {
                    if v.iter().all(|r| r.name != p) {
                        v.push(UiRequest::new(&p));
                    }
                }
            }
        }
        v
    }

    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        let (w, h) = (ui.w, ui.h);
        let s = stage_scale(w, h);
        ui.fill([0.0, 0.0, w, h], [0.0, 0.0, 0.0, 1.0]);
        let mut nav = None;
        let level_open = self.level.is_some();
        if self.area == 0 {
            let l = Self::world_layout(w, h);
            ui.draw_named("world-map", l, [1.0; 4], 0);
            for (a, &open) in Self::unlocked_areas(ctx).iter().enumerate() {
                if open && Self::flag(ui, l, AREA_FLAGS[a], s, false) && !level_open {
                    nav = Some(Nav::Map(a as u8 + 1));
                }
            }
            // niveau ajouté par la version HD : drapeau d'une autre teinte
            if Self::flag(ui, l, BONUS_FLAG, s, true) && !level_open {
                self.open(ctx, BONUS.0, BONUS.1, BONUS.2, BONUS.3);
            }
        } else {
            let l = Self::area_layout(self.area, w, h);
            ui.draw_named("world-map", l, [1.0; 4], 0);
            if self.area == 4 {
                let (x, y) = self.to_screen(l, PORTAL.0 + PORTAL.2 / 2.0, PORTAL.1 + PORTAL.3 / 2.0);
                ui.draw_named(
                    "map/portal",
                    [x - PORTAL.2 / 2.0 * s, y - PORTAL.3 / 2.0 * s, PORTAL.2 * s, PORTAL.3 * s],
                    [1.0; 4],
                    0,
                );
            }
            let frame = NODE_FRAMES[((ui.time / NODE_FRAME_S) as usize) % NODE_FRAMES.len()];
            let clear = ink(TextStyle::new(Face::Title, 18.0 * s, rgb(0xffffff)));
            let clear = TextStyle {
                shadows: Vec::new(),
                ..clear
            };
            for n in self.nodes().to_vec() {
                let Some(pos) = node_pos(self.area, &n.button) else { continue };
                if !ctx.save.unlocked(n.unlock.as_deref()) {
                    continue;
                }
                let (x, y) = self.to_screen(l, pos.0, pos.1);
                let art = node_art(&n.button);
                let b = art.boxes[frame];
                let r = [x + b[0] * s, y + b[1] * s, b[2] * s, b[3] * s];
                ui.draw_named(&format!("map/{}", art.images[frame]), r, [1.0; 4], 0);
                if ctx.save.stage_value(n.stage) >= 1 {
                    ui.label(&clear, "CLEAR !", x + art.clear.0 * s, y + art.clear.1 * s);
                }
                if ui.clicked(r) && !level_open {
                    self.open(ctx, n.stage, &n.title, &n.desc, &n.target);
                }
            }
        }
        if let Some(to) = Self::bar(ui, self.area) {
            if !level_open {
                nav = Some(to);
            }
        }
        if let Some(level) = self.level.clone() {
            // ouverte par ce clic : le même relâchement de la souris, à côté du panneau, ne la
            // referme pas
            match level_dialog(ui, &level) {
                Some(true) if level_open => nav = Some(Nav::Battle(level.stage)),
                Some(false) if level_open => self.level = None,
                _ => {}
            }
        }
        nav
    }

    fn dev(&mut self, arg: &str, ctx: &GameCtx) {
        // « level:N » : ouvre la fenêtre du niveau N de la zone (ou du niveau bonus)
        let Some(stage) = arg.strip_prefix("level:").and_then(|n| n.parse::<i64>().ok()) else {
            return;
        };
        if stage == BONUS.0 {
            self.open(ctx, BONUS.0, BONUS.1, BONUS.2, BONUS.3);
        } else if let Some(n) = self.nodes().iter().find(|n| n.stage == stage).cloned() {
            self.open(ctx, n.stage, &n.title, &n.desc, &n.target);
        }
    }

    fn key(&mut self, code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        if code == "Escape" && self.level.take().is_none() && self.area > 0 {
            return Some(Nav::Map(0));
        }
        None
    }
}

/// Les cinq difficultés du jeu, de la plus facile à la plus dure, et leur couleur.
fn grade(name: &str) -> (usize, u32) {
    match name {
        "Easy" => (1, 0x8fe07f),
        "Medium" => (2, 0xffe08a),
        "Hard" => (3, 0xffab4a),
        "Very Hard" => (4, 0xff7a5c),
        "Extremely Hard" => (5, 0xe0457a),
        _ => (0, 0xe6dcc4),
    }
}

/// Choix d'un niveau (LevelDialog.vue) : rang, titre, difficulté, description, boss, victoire
/// et défaite, Back et Start. Renvoie Some(true) pour Start, Some(false) pour Back.
fn level_dialog(ui: &mut Ui, level: &LevelInfo) -> Option<bool> {
    let (kind, name) = split_title(&level.title);
    let (text, grade_name) = match level.desc.split_once("Difficulty:") {
        Some((t, g)) => (t.trim().to_string(), g.trim().to_string()),
        None => (level.desc.trim().to_string(), String::new()),
    };
    let (rank, color) = grade(&grade_name);
    let cw = 1040.0 - 44.0 - 72.0;
    // hauteurs
    let desc_st = TextStyle::new(Face::TextBold, 22.0, rgb(0xe6dcc4));
    let lines = ui.text.wrap(&desc_st, &text, cw);
    let desc_h = (lines.len() as f64 * 33.0).max(132.0);
    let (kicker_lh, kicker_base) = ui.text.line_box(Face::Title, 19.0, None);
    let kicker_h = kicker_lh.max(24.0);
    let title_h = (46.0f64 * 1.15).floor();
    let (lbl_lh, lbl_base) = ui.text.line_box(Face::TextBold, 14.0, None);
    let aside_h = if grade_name.is_empty() {
        0.0
    } else {
        lbl_lh + 7.0 + 26.0 + 7.0 + 22.0 + 6.0
    };
    let top_h = (kicker_h + 4.0 + title_h).max(aside_h);
    let head_h = top_h + 12.0 + 4.0;
    let goal_k = TextStyle::new(Face::Title, 21.0, rgb(0xffe04a)).spacing(2.0).upper();
    let goal_v = TextStyle::new(Face::TextBold, 23.0, rgb(0xffffff));
    let gk_w = ui.measure(&goal_k, "Victory").max(ui.measure(&goal_k, "Defeat"));
    // cadre du boss : 190 de contenu plus 12 de marge de chaque côté (box-sizing: content-box)
    const BOSS_W: f64 = 214.0;
    let goals_x = if level.boss.is_some() { BOSS_W + 26.0 } else { 0.0 };
    let gv_w = cw - 18.0 - goals_x - 48.0 - gk_w - 28.0;
    let target_lines = ui.text.wrap(&goal_v, &level.target, gv_w);
    let (gv_lh, gv_base) = ui.text.line_box(Face::TextBold, 23.0, None);
    let (gk_lh, gk_base) = ui.text.line_box(Face::Title, 21.0, None);
    let row1 = (gv_lh * target_lines.len() as f64).max(gk_lh);
    let goals_h = 16.0 + row1 + 10.0 + gv_lh.max(gk_lh) + 16.0;
    let boss_name_st = TextStyle::new(Face::TextBold, 21.0, rgb(0xffffff));
    let boss_lines = level
        .boss
        .as_ref()
        .map(|b| ui.text.wrap(&boss_name_st, &b.1, 166.0))
        .unwrap_or_default();
    let boss_h = if level.boss.is_some() {
        14.0 + 104.0 + 6.0 + 4.0 + lbl_lh + 4.0 + boss_lines.len() as f64 * (21.0f64 * 1.15).floor() + 14.0
    } else {
        0.0
    };
    let brief_h = goals_h.max(boss_h);
    let height = 44.0 + 26.0 + head_h + 20.0 + desc_h + 20.0 + brief_h + 20.0 + 4.0 + 54.0 + 30.0;
    let (p, close) = ui.dialog(1040.0, height, 0.6);
    let (cx, mut y) = (p[0] + 22.0 + 36.0, p[1] + 22.0 + 26.0);

    // en-tête : rang (et « Clear ! »), titre, filet ; difficulté à droite, en bas
    let kick = TextStyle::new(Face::Title, 19.0, rgb(0xb9b2a2)).spacing(4.0).upper();
    let kb = y + (kicker_h - kicker_lh) / 2.0 + kicker_base;
    let kw = ui.label(&kick, &kind, cx, kb);
    if level.cleared {
        let st = TextStyle::new(Face::Title, 15.0, rgb(0xffe08a)).spacing(2.0).upper();
        let (lh, _) = ui.text.line_box(Face::Title, 15.0, None);
        let r = [
            cx + kw + 16.0,
            y + (kicker_h - lh - 4.0) / 2.0,
            ui.measure(&st, "Clear !") + 24.0,
            lh + 4.0,
        ];
        ui.board_rings(r, &[(2.0, 0x8f959a), (5.0, 0x07080a)]);
        ui.fill(r, rgb(0x08090a));
        ui.label_centered(&st, "Clear !", r);
    }
    let text_top = y + top_h - (kicker_h + 4.0 + title_h);
    let hd = Heading {
        kicker: String::new(),
        title_gap: 0.0,
        ..Heading::new(&name)
    };
    ui.heading(cx, text_top + kicker_h + 4.0, cw, &hd);
    if !grade_name.is_empty() {
        let right = cx + cw;
        let lbl = TextStyle::new(Face::TextBold, 14.0, rgb(0xb9b2a2)).spacing(2.5).upper();
        let ay = y + top_h - aside_h;
        ui.label(&lbl, "Difficulty", right - ui.measure(&lbl, "Difficulty"), ay + lbl_base);
        let py = ay + lbl_lh + 7.0 + 4.0;
        for n in 0..5 {
            let px = right - 6.0 - 18.0 - (4 - n) as f64 * 30.0;
            let r = [px, py, 18.0, 18.0];
            let fillc = if n < rank { rgb(color) } else { rgb(0x1c1f22) };
            for (rr, c) in [(grow(r, 1.0), rgb(0x8f959a)), (r, rgb(0x140a04)), (grow(r, -3.0), fillc)] {
                push_rotated(&mut ui.out, crate::atlas::pack_region([0.0; 4], SOLID, c, [0.0; 3]), rr, 45.0);
            }
        }
        let gst = TextStyle::new(Face::TextBold, 22.0, rgb(color));
        let (_, gbase) = ui.text.line_box(Face::TextBold, 22.0, Some(22.0));
        ui.label(
            &gst,
            &grade_name,
            right - ui.measure(&gst, &grade_name),
            py + 26.0 - 4.0 + 7.0 + gbase,
        );
    }
    // filet sous l'en-tête
    ui.rule(cx, y + top_h + 12.0, cw, RuleKind::Left, None);
    y += head_h + 20.0;

    // description
    let (_, desc_base) = ui.text.line_box(Face::TextBold, 22.0, Some(33.0));
    for (i, line) in lines.iter().enumerate() {
        ui.label(&desc_st, line, cx, y + i as f64 * 33.0 + desc_base);
    }
    y += desc_h + 20.0;

    // boss et conditions
    let bx = cx + 9.0;
    if let Some((id, _)) = &level.boss {
        let b = [bx, y, BOSS_W, brief_h];
        ui.board(b);
        let content = 104.0 + 6.0 + 4.0 + lbl_lh + 4.0 + boss_lines.len() as f64 * (21.0f64 * 1.15).floor();
        let mut by = y + (brief_h - content) / 2.0;
        let paths = portrait_of(*id).map(|p| p.to_vec()).unwrap_or_default();
        let layers = Layers {
            images: paths.iter().map(String::as_str).collect(),
            cover: false,
        };
        let mid = bx + BOSS_W / 2.0;
        ui.medallion([mid - 52.0, by, 104.0, 104.0], &layers, true, Some(Ring::Red));
        by += 104.0 + 6.0 + 4.0;
        let bk = TextStyle::new(Face::TextBold, 14.0, rgb(0xff5a44)).spacing(2.5).upper();
        ui.label(&bk, "Boss", mid - ui.measure(&bk, "Boss") / 2.0, by + lbl_base);
        by += lbl_lh + 4.0;
        let (_, nb) = ui.text.line_box(Face::TextBold, 21.0, Some((21.0f64 * 1.15).floor()));
        for line in &boss_lines {
            ui.label(&boss_name_st, line, mid - ui.measure(&boss_name_st, line) / 2.0, by + nb);
            by += (21.0f64 * 1.15).floor();
        }
    }
    let g = [bx + goals_x, y, cw - 18.0 - goals_x, brief_h];
    ui.board(g);
    let gx = g[0] + 24.0;
    let mut gy = y + 16.0;
    let base1 = gk_base.max(gv_base);
    ui.label(&goal_k, "Victory", gx, gy + base1);
    for (i, line) in target_lines.iter().enumerate() {
        ui.label(&goal_v, line, gx + gk_w + 28.0, gy + base1 + i as f64 * gv_lh);
    }
    // lignes de la grille étirées sur la hauteur du cadre (la place en trop partagée)
    let extra = (brief_h - goals_h).max(0.0);
    gy += row1 + extra / 2.0 + 10.0;
    let defeat = TextStyle {
        color: rgb(0xff5a44),
        ..goal_k.clone()
    };
    ui.label(&defeat, "Defeat", gx, gy + base1);
    ui.label(&goal_v, "Hero Killed.", gx + gk_w + 28.0, gy + base1);
    y += brief_h + 20.0 + 4.0;

    // Back, Start
    let back = ui.button([cx + 9.0, y, 300.0, 54.0], 1, "Back", 22.0, true);
    let start = ui.button([cx + cw - 9.0 - 300.0, y, 300.0, 54.0], 3, "Start", 22.0, true);
    if start {
        Some(true)
    } else if back || close {
        Some(false)
    } else {
        None
    }
}
