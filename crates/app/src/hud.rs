//! Interface de bataille : barre du bas, menu de bataille, résultats, chargement, faits des
//! briques d'interface (`bricks.rs`). Ces fonctions dessinent et renvoient ce que le joueur a demandé (`HudAction`) :
//! la scène de bataille l'applique.

use ew5_sim::data::GameData;
use ew5_sim::setup::Squad;

use crate::bricks::{Gauge, Heading, Layers, Ring, RuleKind, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::menu_data::{item_image, portrait_of, skill_image, ITEM_BG};
use crate::paint::{grow, Rect};
use crate::ui::UiRequest;

/// Hauteur de la barre, en px de la scène 1920 × 824.
pub const BAR_H: f64 = 150.0;

const LABEL: u32 = 0xb9b2a2;
const STEEL: u32 = 0x8f959a;
const INK: u32 = 0x07080a;
const MANA: u32 = 0x7fc4ff;

/// Un groupe d'unités de la barre.
#[derive(Clone, Debug)]
pub struct HudSlot {
    pub unit_id: i64,
    pub name: String,
    pub pop: f64,
    /// unité (son id de type), pour ses sorts
    pub type_id: String,
}

/// Un sort proposé.
#[derive(Clone, Debug)]
pub struct HudSpell {
    /// nom dans le jeu (s_shield…)
    pub name: String,
    pub ability_id: i64,
    pub title: String,
    pub cost: f64,
}

/// Ce qui ne change pas pendant la bataille : héros, groupes, sorts de chaque unité.
#[derive(Clone, Debug, Default)]
pub struct HudData {
    pub hero_id: i64,
    pub hero_type: String,
    pub slots: Vec<HudSlot>,
    /// sorts (4 au plus) de chaque unité, par id de type
    pub spells: Vec<(String, Vec<HudSpell>)>,
    /// les héros d'une bataille à bases (identifiant, sorte) ; vide : un seul héros, comme avant
    pub heroes: Vec<(i64, String)>,
    /// sorts communs à tous (le premier jeu de `spells`), montrés sans rien choisir
    pub global_spells: bool,
}

/// L'état de la bataille que la barre affiche, à cette image.
#[derive(Clone, Debug, Default)]
pub struct HudState {
    pub hero_hp: f64,
    pub danger: bool,
    /// groupes choisis (-1 : héros), dans l'ordre du choix
    pub selected: Vec<Squad>,
    /// sort choisi
    pub spell: Option<String>,
    /// pour chaque groupe : nombre en vie, renfort (0 à 1)
    pub counts: Vec<(i32, f64)>,
    pub mana: f64,
    pub mana_max: f64,
    pub speed: u8,
    /// pour chaque héros : vie (0 à 1) et, mort, part du retour écoulée
    pub heroes: Vec<(f64, Option<f64>)>,
    /// PV des bases : joueur, ennemie
    pub bases: [Option<(f64, f64)>; 2],
}

/// Ce que le joueur a demandé dans l'interface.
#[derive(Clone, Debug, PartialEq)]
pub enum HudAction {
    /// choisit ou retire le héros ou un groupe
    Toggle(Squad),
    /// choisit ou retire le sort n de la liste affichée
    Spell(usize),
    AllForward,
    AllRetreat,
    SelForward,
    SelRetreat,
    Menu,
    Resume,
    Speed(u8),
    GiveUp,
    CloseResult,
}

/// Résultats d'une bataille (ResultInfo).
#[derive(Clone, Debug, Default)]
pub struct ResultInfo {
    pub win: bool,
    pub exp: f64,
    pub bonus: f64,
    pub unit_id: i64,
    pub unit_name: String,
    pub item_id: i64,
    pub item_name: String,
    /// campagne à bases : le gain est de l'or
    pub gold: bool,
}

impl HudData {
    /// Sorts de l'unité `type_id`.
    pub fn spells_of(&self, type_id: &str) -> &[HudSpell] {
        self.spells
            .iter()
            .find(|(t, _)| t == type_id)
            .map(|(_, v)| v.as_slice())
            .unwrap_or(&[])
    }

    /// Sorts de la dernière unité choisie (showSpellList).
    pub fn shown_spells(&self, selected: &[Squad]) -> &[HudSpell] {
        if self.global_spells {
            return self.spells.first().map_or(&[], |(_, v)| v.as_slice());
        }
        let ty = match selected.last() {
            Some(Squad::Hero(_)) => Some(self.hero_type.as_str()),
            Some(&Squad::Slot(n)) => self.slots.get(n).map(|s| s.type_id.as_str()),
            None => None,
        };
        ty.map_or(&[], |t| self.spells_of(t))
    }

    /// Images à charger pour l'interface de cette bataille (portraits, sorts, récompenses).
    pub fn requests(&self, data: &GameData, unit_reward: Option<&str>, item_reward: Option<&str>) -> Vec<UiRequest> {
        let mut paths: Vec<String> = Vec::new();
        let mut add = |p: Option<[String; 2]>| paths.extend(p.into_iter().flatten());
        add(portrait_of(self.hero_id));
        for (id, _) in &self.heroes {
            add(portrait_of(*id));
        }
        for s in &self.slots {
            add(portrait_of(s.unit_id));
        }
        for (_, list) in &self.spells {
            for sp in list {
                add(skill_image(sp.ability_id));
            }
        }
        if let Some(u) = unit_reward.and_then(|n| data.units.iter().find(|u| u.name_id == n)) {
            add(portrait_of(u.id));
        }
        if let Some(it) = item_reward.and_then(|n| data.items.iter().find(|i| i.name_id == n)) {
            paths.push(ITEM_BG.to_string());
            paths.extend(item_image(it.id));
        }
        let mut v: Vec<UiRequest> = Vec::new();
        for p in paths {
            if v.iter().all(|r| r.name != p) {
                v.push(crate::menu_data::request(&p));
            }
        }
        v
    }
}

fn portrait_layers(id: i64) -> Vec<String> {
    portrait_of(id).map(|p| p.to_vec()).unwrap_or_default()
}

fn layers(paths: &[String], cover: bool) -> Layers<'_> {
    Layers {
        images: paths.iter().map(String::as_str).collect(),
        cover,
    }
}

/// Petite étiquette (touche, coût…) : boîte noire de largeur au moins `min_w`, cerclée
/// (`rings` : épaisseur, couleur), texte centré. `r` : x, y, et la largeur est calculée.
#[allow(clippy::too_many_arguments)]
fn chip(
    ui: &mut Ui,
    x: f64,
    y: f64,
    min_w: f64,
    pad_x: f64,
    pad_y: f64,
    text: &str,
    st: &TextStyle,
    rings: &[(f64, u32)],
    align_right: bool,
) -> Rect {
    let (lh, _) = ui.text.line_box(st.face, st.size, None);
    let w = (ui.measure(st, text) + 2.0 * pad_x).max(min_w);
    let x = if align_right { x - w } else { x };
    let r = [x, y, w, lh + 2.0 * pad_y];
    for &(d, c) in rings.iter().rev() {
        ui.fill(grow(r, d), rgb(c));
    }
    ui.fill(r, rgb(0x08090a));
    ui.label_centered(st, text, r);
    r
}

// --- Barre de bataille ----------------------------------------------------------------------

/// Barre de bataille, collée en bas de la fenêtre : 1920 × 150 centrée, fond sur toute la
/// largeur. Renvoie ce que le joueur a cliqué.
pub fn battle_bar(ui: &mut Ui, data: &HudData, st: &HudState) -> Vec<HudAction> {
    let mut actions = Vec::new();
    let (w, h) = (ui.w, ui.h);
    let top = h - BAR_H;
    // box-shadow: 0 -3px 0 #07080a, 0 -7px 0 #8f959a, 0 -10px 0 #07080a, 0 -16px 14px rgba(0,0,0,.55)
    crate::paint::soft_rect(&mut ui.out, ui.k, [0.0, top - 16.0, w, BAR_H], 14.0, [0.0, 0.0, 0.0, 0.55]);
    ui.fill([0.0, top - 10.0, w, BAR_H], rgb(INK));
    ui.fill([0.0, top - 7.0, w, BAR_H], rgb(STEEL));
    ui.fill([0.0, top - 3.0, w, BAR_H], rgb(INK));
    ui.fill([0.0, top, w, BAR_H], rgb(0x1c1f22));
    // fond : steel-plate.svg, center / auto 100% (répété en largeur)
    if let Some(plate) = ui.images.get("plate").cloned() {
        let tw = plate.width * BAR_H / plate.height;
        let mut x = w / 2.0 - tw / 2.0;
        while x > 0.0 {
            x -= tw;
        }
        while x < w {
            crate::ui::draw_image_with(&mut ui.out, &plate, [x, top, tw, BAR_H], [1.0; 4], 0);
            x += tw;
        }
    }

    // rangée : padding 0 40, éléments centrés, écart 26
    let multi = data.heroes.len() > 1;
    let n = data.slots.len() as f64;
    let who_st = TextStyle::new(Face::Title, 14.0, rgb(LABEL)).spacing(2.0).upper();
    let who_w = ui.measure(&who_st, "All").max(ui.measure(&who_st, "Selected"));
    let groups = data.heroes.len() as f64;
    let (hero_w, gap) = if multi { (0.0, 20.0) } else { (124.0, 26.0) };
    let slots_w = if multi {
        groups * 252.0 + (groups - 1.0) * 22.0
    } else if n > 0.0 {
        n * 96.0 + (n - 1.0) * 12.0
    } else {
        0.0
    };
    let ob_w = if multi { 100.0 } else { 124.0 };
    let orders_w = 14.0 + who_w + 12.0 + ob_w + 12.0 + ob_w + 14.0;
    let (spell_n, spell_step, spell_sz) = if multi { (3usize, 76.0, 64.0) } else { (4, 84.0, 70.0) };
    let spells_w = spell_n as f64 * spell_step - (spell_step - spell_sz);
    let total = hero_w + slots_w + orders_w + spells_w + 220.0 + 4.0 * gap;
    let row_x = (w - 1920.0) / 2.0;
    let mut x = row_x + 40.0 + (1840.0 - total) / 2.0;

    let key_st = TextStyle::new(Face::TextBold, 14.0, rgb(LABEL));
    let ring = |selected: bool, danger: bool| {
        if danger {
            Ring::Danger
        } else if selected {
            Ring::Gold
        } else {
            Ring::Steel
        }
    };

    if multi {
        // trois groupes : héros puis ses deux unités, touches 1 à 9
        let count_st = TextStyle::new(Face::TextBold, 15.0, rgb(0xffffff));
        for (g, (hero_id, _)) in data.heroes.iter().enumerate() {
            let gx = x + g as f64 * (252.0 + 22.0);
            let (hp, back) = st.heroes.get(g).copied().unwrap_or((0.0, None));
            let hb = [gx, top, 84.0, BAR_H];
            let face = [gx + 7.0, top + 20.0, 70.0, 70.0];
            let paths = portrait_layers(*hero_id);
            let sel = st.selected.contains(&Squad::Hero(g));
            ui.medallion(face, &layers(&paths, false), true, Some(ring(sel, st.danger && hp > 0.0 && hp < 0.4)));
            if back.is_some() {
                // mort : voile sombre jusqu'au retour
                ui.fill(face, [0.0, 0.0, 0.0, 0.55]);
            }
            if ui.hovered(hb) {
                ui.lighten_disc(face[0] + 35.0, face[1] + 35.0, 35.0);
            }
            chip(ui, gx, top + 6.0, 22.0, 0.0, 1.0, &(3 * g + 1).to_string(), &key_st, &[(2.0, STEEL)], false);
            match back {
                Some(p) => ui.progress(gx + 4.0, top + 100.0, 76.0, p, Gauge::Spawn, 0.0),
                None => ui.progress(gx + 4.0, top + 100.0, 76.0, hp, Gauge::Life, 0.0),
            };
            if ui.clicked(hb) {
                actions.push(HudAction::Toggle(Squad::Hero(g)));
            }
            for s in 0..2 {
                let i = g * 2 + s;
                let Some(slot) = data.slots.get(i) else { continue };
                let sx = gx + 84.0 + s as f64 * 84.0;
                if slot.unit_id == 0 {
                    // emplacement vide : un disque sombre, rien à choisir
                    ui.board_rings([sx + 7.0, top + 20.0, 70.0, 70.0], &[(3.0, INK), (6.0, STEEL), (9.0, INK)]);
                    ui.fill([sx + 7.0, top + 20.0, 70.0, 70.0], rgb(0x08090a));
                    continue;
                }
                let b = [sx, top, 84.0, BAR_H];
                let (count, spawn) = st.counts.get(i).copied().unwrap_or((0, 0.0));
                let face = [sx + 7.0, top + 20.0, 70.0, 70.0];
                let paths = portrait_layers(slot.unit_id);
                ui.medallion(face, &layers(&paths, false), true, Some(ring(st.selected.contains(&Squad::Slot(i)), false)));
                if back.is_some() {
                    ui.fill(face, [0.0, 0.0, 0.0, 0.55]);
                }
                if ui.hovered(b) {
                    ui.lighten_disc(face[0] + 35.0, face[1] + 35.0, 35.0);
                }
                chip(ui, sx, top + 6.0, 22.0, 0.0, 1.0, &(3 * g + 2 + s).to_string(), &key_st, &[(2.0, STEEL)], false);
                ui.progress(sx + 4.0, top + 100.0, 76.0, spawn, Gauge::Spawn, 0.0);
                let text = format!("{count}/{}", slot.pop);
                let cw = (ui.measure(&count_st, &text) + 10.0).max(52.0);
                chip(ui, sx + (84.0 - cw) / 2.0, top + 114.0, 52.0, 5.0, 0.0, &text, &count_st, &[(2.0, STEEL), (4.0, INK)], false);
                if ui.clicked(b) {
                    actions.push(HudAction::Toggle(Squad::Slot(i)));
                }
            }
        }
        x += slots_w + gap;
    } else {
    // héros : touche 1
    let hero_box = [x, top, 124.0, BAR_H];
    let hero_sel = st.selected.contains(&Squad::Hero(0));
    let face = [x + 10.0, top + 11.0, 104.0, 104.0];
    let paths = portrait_layers(data.hero_id);
    ui.medallion(face, &layers(&paths, false), true, Some(ring(hero_sel, st.danger)));
    if ui.hovered(hero_box) {
        ui.lighten_disc(face[0] + 52.0, face[1] + 52.0, 52.0);
    }
    chip(ui, x, top + 6.0, 22.0, 0.0, 1.0, "1", &key_st, &[(2.0, STEEL)], false);
    ui.progress(x, top + 127.0, 124.0, st.hero_hp, Gauge::Life, 0.0);
    if ui.clicked(hero_box) {
        actions.push(HudAction::Toggle(Squad::Hero(0)));
    }
    x += 124.0 + 26.0;

    // groupes d'unités : touches 2 à 7
    let count_st = TextStyle::new(Face::TextBold, 17.0, rgb(0xffffff));
    let (count_lh, _) = ui.text.line_box(Face::TextBold, 17.0, None);
    for (i, slot) in data.slots.iter().enumerate() {
        let sx = x + i as f64 * (96.0 + 12.0);
        let b = [sx, top, 96.0, BAR_H];
        let (count, spawn) = st.counts.get(i).copied().unwrap_or((0, 0.0));
        let col = 7.0 + 9.0 + 78.0 + 9.0 + count_lh + 2.0;
        let y = top + (BAR_H - col) / 2.0;
        ui.progress(sx + 13.0, y, 70.0, spawn, Gauge::Spawn, 0.0);
        let face = [sx + 9.0, y + 16.0, 78.0, 78.0];
        let paths = portrait_layers(slot.unit_id);
        ui.medallion(
            face,
            &layers(&paths, false),
            true,
            Some(ring(st.selected.contains(&Squad::Slot(i)), false)),
        );
        if ui.hovered(b) {
            ui.lighten_disc(face[0] + 39.0, face[1] + 39.0, 39.0);
        }
        chip(
            ui,
            sx,
            top + 14.0,
            22.0,
            0.0,
            1.0,
            &(i + 2).to_string(),
            &key_st,
            &[(2.0, STEEL)],
            false,
        );
        let text = format!("{count}/{}", slot.pop);
        let cw = (ui.measure(&count_st, &text) + 12.0).max(64.0);
        chip(
            ui,
            sx + (96.0 - cw) / 2.0,
            y + 103.0,
            64.0,
            6.0,
            1.0,
            &text,
            &count_st,
            &[(2.0, STEEL), (4.0, INK)],
            false,
        );
        if ui.clicked(b) {
            actions.push(HudAction::Toggle(Squad::Slot(i)));
        }
    }
    x += slots_w + 26.0;
    }

    // ordres de marche
    let ob = [x, top + 18.0, orders_w, 114.0];
    ui.board(ob);
    let (who_lh, who_base) = ui.text.line_box(Face::Title, 14.0, None);
    let any = !st.selected.is_empty();
    for (row, (who, back, fwd, enabled)) in [
        ("All", "◀◀ Retreat", "Advance ▶▶", true),
        ("Selected", "◀ Retreat", "Advance ▶", any),
    ]
    .into_iter()
    .enumerate()
    {
        let ry = ob[1] + 10.0 + row as f64 * 52.0;
        ui.label(&who_st, who, ob[0] + 14.0, ry + (42.0 - who_lh) / 2.0 + who_base);
        let bx = ob[0] + 14.0 + who_w + 12.0;
        if ui.button([bx, ry, ob_w, 42.0], 1, back, if multi { 14.0 } else { 16.0 }, enabled) {
            actions.push(if row == 0 { HudAction::AllRetreat } else { HudAction::SelRetreat });
        }
        if ui.button([bx + ob_w + 12.0, ry, ob_w, 42.0], 1, fwd, if multi { 14.0 } else { 16.0 }, enabled) {
            actions.push(if row == 0 { HudAction::AllForward } else { HudAction::SelForward });
        }
    }
    x += orders_w + gap;

    // sorts de la dernière unité choisie
    let spells = data.shown_spells(&st.selected).to_vec();
    let cost_st = TextStyle::new(Face::TextBold, 15.0, rgb(MANA));
    for n in 0..spell_n {
        let c = [x + n as f64 * spell_step, top + 40.0, spell_sz, spell_sz];
        let start = ui.out.len();
        let Some(sp) = spells.get(n) else {
            ui.board_rings(c, &[(3.0, INK), (6.0, STEEL), (9.0, INK)]);
            ui.fill(c, rgb(0x08090a));
            ui.fade_since(start, 0.35);
            continue;
        };
        let on = st.spell.as_deref() == Some(sp.name.as_str());
        if on {
            crate::paint::soft_rect(&mut ui.out, ui.k, grow(c, 8.0), 16.0, [1.0, 210.0 / 255.0, 63.0 / 255.0, 0.55]);
            ui.board_rings(c, &[(3.0, INK), (7.0, 0xffd23f), (10.0, INK)]);
        } else {
            ui.board_rings(c, &[(3.0, INK), (6.0, STEEL), (9.0, INK)]);
        }
        ui.fill(c, rgb(0x08090a));
        let paths = skill_image(sp.ability_id).map(|p| p.to_vec()).unwrap_or_default();
        ui.medallion(c, &layers(&paths, false), false, None);
        if ui.hovered(c) {
            ui.fill(c, [1.0, 1.0, 1.0, 0.1]);
        }
        let (cost_lh, _) = ui.text.line_box(Face::TextBold, 15.0, None);
        chip(
            ui,
            c[0] + 76.0,
            c[1] + 78.0 - cost_lh,
            30.0,
            4.0,
            0.0,
            &format!("{}", sp.cost),
            &cost_st,
            &[(2.0, STEEL)],
            true,
        );
        if st.mana < sp.cost {
            ui.fade_since(start, 0.45);
        }
        if ui.clicked(c) {
            actions.push(HudAction::Spell(n));
        }
    }
    x += spells_w + gap;

    // mana et menu
    let mana_k = TextStyle::new(Face::Title, 14.0, rgb(LABEL)).spacing(2.0).upper();
    let mana_v = TextStyle::new(Face::TextBold, 19.0, rgb(MANA));
    let (klh, kbase) = ui.text.line_box(Face::Title, 14.0, None);
    let (vlh, vbase) = ui.text.line_box(Face::TextBold, 19.0, None);
    let row_h = klh.max(vlh).max(14.0);
    let col = row_h + 14.0 + 46.0;
    let y = top + (BAR_H - col) / 2.0;
    let kw = ui.measure(&mana_k, "Mana");
    ui.label(&mana_k, "Mana", x, y + (row_h - klh) / 2.0 + kbase);
    let value = format!("{}", st.mana.floor());
    let vw = ui.measure(&mana_v, &value).max(34.0);
    ui.label(
        &mana_v,
        &value,
        x + 220.0 - ui.measure(&mana_v, &value),
        y + (row_h - vlh) / 2.0 + vbase,
    );
    let pw = 220.0 - kw - vw - 20.0;
    ui.progress(
        x + kw + 10.0,
        y + (row_h - 14.0) / 2.0,
        pw,
        st.mana / st.mana_max.max(1.0),
        Gauge::Mana,
        0.0,
    );
    if ui.button([x, y + row_h + 14.0, 220.0, 46.0], 3, "Menu", 20.0, true) {
        actions.push(HudAction::Menu);
    }
    actions
}

/// PV des deux bases, en haut de la fenêtre : la nôtre à gauche, celle de l'ennemi à droite.
pub fn base_bars(ui: &mut Ui, st: &HudState) {
    let w = (ui.w * 0.34).clamp(260.0, 560.0);
    let lab = TextStyle::new(Face::Title, 13.0, rgb(LABEL)).spacing(2.0).upper();
    for (team, (name, x)) in [("Your fortress", 24.0), ("Enemy fortress", ui.w - 24.0 - w)].into_iter().enumerate() {
        let Some((hp, max)) = st.bases[team] else { continue };
        ui.fill([x - 6.0, 10.0, w + 12.0, 50.0], [0.03, 0.03, 0.04, 0.6]);
        ui.label(&lab, &format!("{name}  {}", hp.ceil()), x, 28.0);
        ui.progress(x, 36.0, w, hp / max.max(1.0), Gauge::Life, 0.0);
    }
}

/// Hauteur d'une barre en haut de la fenêtre réservée à la barre : le reste est le champ de
/// bataille (en px de la scène).
pub fn bar_top(ui: &Ui) -> f64 {
    ui.h - BAR_H
}

// --- Curseur d'ordre ------------------------------------------------------------------------

/// Images du curseur d'ordre (`ui/battle/`), et leur place autour du point visé, en px de la
/// scène d'origine (mis à l'échelle de la caméra) : x, y, largeur, hauteur.
const CURSOR_FLAG: (&str, Rect) = ("battle/cursor-flag.ktx2", [-87.1, -117.65, 95.0, 118.0]);
const CURSOR_SPEAR: (&str, Rect) = ("battle/cursor-spear.ktx2", [-29.5, -112.5, 41.0, 116.0]);
const CURSOR_FORBIDDEN: (&str, Rect) = ("battle/cursor-forbidden.ktx2", [-51.5, -79.3, 95.0, 93.0]);

/// Images du curseur d'ordre, à charger avec la bataille.
pub fn cursor_requests() -> Vec<UiRequest> {
    [CURSOR_FLAG, CURSOR_SPEAR, CURSOR_FORBIDDEN]
        .iter()
        .map(|(path, _)| UiRequest::new(path))
        .collect()
}

/// Ce que montre le curseur d'ordre.
pub struct OrderCursor {
    /// point visé à l'écran (px CSS) : x de la souris, 30 au-dessus du sol
    pub x: f64,
    pub y: f64,
    /// échelle de la caméra
    pub zoom: f64,
    /// sort choisi (lance) plutôt qu'unités (drapeau)
    pub spell: bool,
    /// zone d'effet du sort autour du point visé (Effects.spellArea) : x0, x1, sort de soutien
    pub area: Option<(f64, f64, bool)>,
    /// point dans le brouillard : l'ordre n'y sera pas donné
    pub forbidden: bool,
}

/// Curseur d'ordre (BattleControlPlayer.showCursor : cursor_mc) : quand des unités ou un sort
/// sont choisis, un drapeau (unités) ou une lance (sort) suit la souris au niveau du sol, avec
/// « interdit » par-dessus dans le brouillard et, sous la lance, la zone d'effet du sort (ajout
/// de la version HD). Dessiné en px de la fenêtre, à l'échelle de la caméra, sous la barre.
pub fn order_cursor(ui: &mut Ui, c: &OrderCursor) {
    let px = ui.begin_px();
    let z = c.zoom;
    let at = |[x, y, w, h]: Rect| [c.x + x * z, c.y + y * z, w * z, h * z];
    if let Some((x0, x1, ally)) = c.area {
        // .spell-area : ellipse de 44 de haut, 22 sous le point visé
        spell_area(ui, at([x0, 22.0, x1 - x0, 44.0]), z, ally);
    }
    let (image, place) = if c.spell { CURSOR_SPEAR } else { CURSOR_FLAG };
    ui.draw_named(image, at(place), [1.0; 4], 0);
    if c.forbidden {
        ui.draw_named(CURSOR_FORBIDDEN.0, at(CURSOR_FORBIDDEN.1), [1.0; 4], 0);
    }
    ui.end_px(px);
}

/// Zone d'effet d'un sort (.spell-area) dans `r` : rouge pour un sort d'attaque, vert pour un
/// sort de soutien ; bordure de 2, fond en dégradé radial (`ellipse`, jusqu'aux coins de la
/// boîte comme en CSS), lueur de 10 (box-shadow), le tout à l'échelle `z`.
fn spell_area(ui: &mut Ui, r: Rect, z: f64, ally: bool) {
    use crate::atlas::pack_region;
    use crate::gpu::SOLID;
    let rgb = if ally { [120.0, 230.0, 110.0] } else { [255.0, 90.0, 60.0] };
    let color = |a: f64| [rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0, a];
    let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    let (rx, ry) = (r[2] / 2.0, r[3] / 2.0);
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    // fond et lueur : un dégradé en cercle étiré en ellipse, la lueur dépassant de 10 en haut
    // et en bas (un peu plus sur les côtés : l'ellipse est étirée) ; t = 1 au bout de la lueur
    let glow = 10.0 * z;
    let edge = ry / (ry + glow);
    let corner = 0.12 + 0.26 * std::f64::consts::FRAC_1_SQRT_2;
    let stops = [
        (0.0, color(0.12)),
        (edge, color(corner)),
        (edge, color(0.3)),
        (edge + 0.25 * (1.0 - edge), color(0.12)),
        (edge + 0.5 * (1.0 - edge), color(0.03)),
        (1.0, color(0.0)),
    ];
    let (gx, gy) = (rx / edge, ry / edge);
    let start = ui.out.len();
    ui.grad
        .radial_in(&mut ui.out, [cx - gx, cy - gx, 2.0 * gx, 2.0 * gx], (cx, cy), gx, &stops, 0);
    for p in &mut ui.out[start..] {
        p.m[3] = (2.0 * gy) as f32;
        p.m[5] = (cy - gy) as f32;
    }
    // bordure : segments le long de l'ellipse, même épaisseur tout autour (lissés sur la largeur)
    let width = 2.0 * z;
    let (ex, ey) = (rx - width / 2.0, ry - width / 2.0);
    let piece = pack_region([0.0; 4], SOLID, color(0.95), [0.0, 0.35, 0.0]);
    const N: usize = 64;
    let point = |i: usize| {
        let a = i as f64 / N as f64 * std::f64::consts::TAU;
        (cx + ex * a.cos(), cy + ey * a.sin())
    };
    for i in 0..N {
        let ((x0, y0), (x1, y1)) = (point(i), point(i + 1));
        let len = (x1 - x0).hypot(y1 - y0) + width / 2.0;
        let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let deg = (y1 - y0).atan2(x1 - x0).to_degrees();
        crate::paint::push_rotated(&mut ui.out, piece, [mx - len / 2.0, my - width / 2.0, len, width], deg);
    }
}

// --- Menu de bataille -----------------------------------------------------------------------

/// Menu de bataille : Resume, vitesse, Give Up ; un clic à côté reprend.
pub fn battle_menu(ui: &mut Ui, speed: u8) -> Vec<HudAction> {
    let mut actions = Vec::new();
    let hd = Heading {
        center: true,
        rule_gap: 14.0,
        ..Heading::new("Battle Menu").kicker("Paused").rule(RuleKind::Center)
    };
    let hh = ui.heading_height(&hd);
    // bordure de 22 en haut et en bas, marges intérieures, éléments et écarts de 22
    let height = 44.0 + 26.0 + hh + 8.0 + 22.0 + 54.0 + 22.0 + 60.0 + 22.0 + 54.0 + 34.0;
    let (p, close) = ui.dialog(640.0, height, 0.6);
    let (cx, cw) = (p[0] + 22.0 + 36.0, 640.0 - 44.0 - 72.0);
    let mut y = p[1] + 22.0 + 26.0;
    ui.heading(cx, y, cw, &hd);
    y += hh + 8.0 + 22.0;
    let mid = p[0] + 320.0;
    if ui.button([mid - 170.0, y, 340.0, 54.0], 3, "Resume", 22.0, true) {
        actions.push(HudAction::Resume);
    }
    y += 54.0 + 22.0;
    // vitesse
    let b = [mid - 200.0, y, 400.0, 60.0];
    ui.board(b);
    let k = TextStyle::new(Face::Title, 21.0, rgb(LABEL)).spacing(2.0).upper();
    let (lh, base) = ui.text.line_box(Face::Title, 21.0, None);
    ui.label(&k, "Speed", b[0] + 20.0, b[1] + (60.0 - lh) / 2.0 + base);
    for n in 1..=3u8 {
        let r = [
            b[0] + 400.0 - 14.0 - (3.0 - f64::from(n - 1)) * 82.0 - (3.0 - f64::from(n)) * 12.0,
            b[1] + 10.0,
            82.0,
            40.0,
        ];
        let on = speed == n;
        let hover = ui.hovered(r);
        let (ring, bg, color) = if on {
            (STEEL, 0xffe08a, 0x1c140a)
        } else {
            (0x4a4f54, 0x1c1f22, if hover { 0xe6dcc4 } else { 0x7d7768 })
        };
        ui.fill(grow(r, 2.0), rgb(ring));
        ui.fill(r, rgb(bg));
        ui.label_centered(&TextStyle::new(Face::TextBold, 22.0, rgb(color)), &format!("× {n}"), r);
        if ui.clicked(r) {
            actions.push(HudAction::Speed(n));
        }
    }
    y += 60.0 + 22.0;
    if ui.button([mid - 170.0, y, 340.0, 54.0], 1, "Give Up", 22.0, true) {
        actions.push(HudAction::GiveUp);
    }
    if close {
        actions.push(HudAction::Resume);
    }
    actions
}

// --- Résultats ------------------------------------------------------------------------------

/// Résultats d'une bataille : expérience gagnée, récompenses, Close.
pub fn result_dialog(ui: &mut Ui, r: &ResultInfo) -> Vec<HudAction> {
    let mut actions = Vec::new();
    let hd = Heading {
        center: true,
        size: 58.0,
        tracking: 3.0,
        color: rgb(if r.win { 0xffe04a } else { 0xff5a44 }),
        rule_gap: 14.0,
        ..Heading::new(if r.win { "Victory" } else { "Defeat" })
            .kicker("Result")
            .rule(RuleKind::Center)
    };
    let hh = ui.heading_height(&hd);
    let head = TextStyle::new(Face::Title, 21.0, rgb(LABEL)).spacing(2.0).upper();
    let (head_lh, head_base) = ui.text.line_box(Face::Title, 21.0, None);
    // tableau de l'expérience : lignes alignées sur leur ligne de base
    let k = TextStyle::new(Face::TextBold, 23.0, rgb(0xe6dcc4));
    let v = TextStyle::new(Face::TextBold, 26.0, rgb(0xffffff));
    let kt = TextStyle::new(Face::Title, 21.0, rgb(0xffe08a)).spacing(2.0).upper();
    let vt = TextStyle::new(Face::TextBold, 32.0, rgb(0xffe08a));
    let row = |ui: &Ui, a: &TextStyle, b: &TextStyle| {
        let (la, ba) = ui.text.line_box(a.face, a.size, None);
        let (lb, bb) = ui.text.line_box(b.face, b.size, None);
        let base = ba.max(bb);
        (base + (la - ba).max(lb - bb), base)
    };
    let (r1, b1) = row(ui, &k, &v);
    let (r3, b3) = row(ui, &kt, &vt);
    let content = r1 + 12.0 + r1 + 12.0 + 11.0 + 12.0 + r3;
    let board_h = (190.0f64).max(content + 36.0);
    let cols_h = head_lh + 16.0 + board_h;
    let height = 44.0 + 26.0 + hh + 22.0 + cols_h + 22.0 + 4.0 + 54.0 + 30.0;
    let (p, _) = ui.dialog(1040.0, height, 0.6);
    let (cx, cw) = (p[0] + 22.0 + 36.0, 1040.0 - 44.0 - 72.0);
    let mut y = p[1] + 22.0 + 26.0;
    ui.heading(cx, y, cw, &hd);
    y += hh + 22.0;
    let col_w = (cw - 18.0 - 40.0) / 2.0;
    let (c1, c2) = (cx + 9.0, cx + 9.0 + col_w + 40.0);
    ui.label(&head, if r.gold { "Gold Earned" } else { "Battle Experience" }, c1, y + head_base);
    ui.label(&head, "Reward", c2, y + head_base);
    let by = y + head_lh + 16.0;
    // expérience
    let eb = [c1, by, col_w, board_h];
    ui.board(eb);
    let (ix, iw) = (eb[0] + 24.0, col_w - 48.0);
    let mut ry = by + 18.0 + (board_h - 36.0 - content) / 2.0;
    for (name, value) in [("Stage Clear", r.exp), ("Enemy Defeat", r.bonus)] {
        ui.label(&k, name, ix, ry + b1);
        let s = format!("{value}");
        let vw = ui.measure(&v, &s);
        ui.label(&v, &s, ix + iw - vw, ry + b1);
        ry += r1 + 12.0;
    }
    ui.fill([ix, ry + 6.0, iw, 3.0], rgb(0x4a4f54));
    ry += 11.0 + 12.0;
    ui.label(&kt, "Total", ix, ry + b3);
    let s = format!("{}", r.exp + r.bonus);
    let vw = ui.measure(&vt, &s);
    ui.label(&vt, &s, ix + iw - vw, ry + b3);
    // récompenses
    let rb = [c2, by, col_w, board_h];
    ui.board(rb);
    let label = TextStyle::new(Face::TextBold, 14.0, rgb(0x8fe07f)).spacing(2.5).upper();
    let title = TextStyle::new(Face::TextBold, 24.0, rgb(0xffffff));
    let mut rewards: Vec<(Vec<String>, &str, &str)> = Vec::new();
    if !r.unit_name.is_empty() {
        rewards.push((portrait_layers(r.unit_id), "New unit", &r.unit_name));
    }
    if !r.item_name.is_empty() {
        let mut l = vec![ITEM_BG.to_string()];
        l.extend(item_image(r.item_id));
        rewards.push((l, "Accessory", &r.item_name));
    }
    if rewards.is_empty() {
        let none = TextStyle::new(Face::TextBold, 23.0, rgb(0x7d7768));
        ui.label_centered(&none, "None", rb);
    } else {
        let n = rewards.len() as f64;
        let mut ry = by + (board_h - (n * 70.0 + (n - 1.0) * 16.0)) / 2.0;
        let (llh, lbase) = ui.text.line_box(Face::TextBold, 14.0, None);
        let (tlh, tbase) = ui.text.line_box(Face::TextBold, 24.0, None);
        for (paths, what, name) in &rewards {
            ui.medallion([rb[0] + 24.0, ry, 70.0, 70.0], &layers(paths, false), false, None);
            let ty = ry + (70.0 - (llh + 2.0 + tlh)) / 2.0;
            let tx = rb[0] + 24.0 + 70.0 + 18.0;
            ui.label(&label, what, tx, ty + lbase);
            ui.label(&title, name, tx, ty + llh + 2.0 + tbase);
            ry += 70.0 + 16.0;
        }
    }
    y += cols_h + 22.0 + 4.0;
    if ui.button([p[0] + 520.0 - 150.0, y, 300.0, 54.0], 3, "Close", 22.0, true) {
        actions.push(HudAction::CloseResult);
    }
    actions
}

// --- Chargement -----------------------------------------------------------------------------

/// Barre de chargement d'un niveau, au milieu de la fenêtre assombrie.
pub fn loading(ui: &mut Ui, progress: f64) {
    ui.fill([0.0, 0.0, ui.w, ui.h], [0.0, 0.0, 0.0, 0.45]);
    let st = TextStyle::new(Face::Title, 20.0, rgb(0xf2cf7a))
        .spacing(4.0)
        .upper()
        .shadow(0.0, 2.0, 4.0, [0.0, 0.0, 0.0, 1.0]);
    let (lh, base) = ui.text.line_box(Face::Title, 20.0, None);
    let total = lh + 10.0 + 16.0;
    let y = (ui.h - total) / 2.0;
    let tw = ui.measure(&st, "Loading");
    ui.label(&st, "Loading", (ui.w - tw) / 2.0, y + base);
    let w = 420.0f64.min(ui.w * 0.7);
    ui.progress((ui.w - w) / 2.0, y + lh + 10.0, w, progress, Gauge::Loading, 0.02);
}
