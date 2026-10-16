//! Formation, compétences et accessoires, portage de `src/ui/formation/` (FormationScreen.vue,
//! SkillsScreen.vue, AccessoryScreen.vue, StatBoard.vue).
//!
//! Formation (WorldMapFormation.as) : à gauche le grand portrait de l'unité choisie, au centre
//! la rangée du héros et des 6 unités équipées puis la réserve en 3 pages (12, 8 et 12 unités,
//! flèches qui bouclent), à droite la fiche de l'unité et son accessoire. On choisit une unité
//! équipée (Remove) ou une unité débloquée de la réserve (Equip) ; Accessory et Skill ouvrent
//! les deux écrans de l'unité choisie, par-dessus (la sélection reste au retour).
//!
//! Compétences (WorldMapFormationSkill.as) : 9 compétences en 3 chaînes de 3 ; la première de
//! chaque chaîne est toujours accessible, les suivantes après la précédente ; une compétence
//! coûte rang × 15 points d'expérience.
//!
//! Accessoires (WorldMapFormationAcc.as) : réserve d'un objet = valeur − 1 (0 : jamais trouvé) ;
//! Equip rend l'objet porté à la réserve ; les écarts de la fiche comparent l'objet choisi à
//! l'objet porté. Tous les objets sont montrés, ceux qu'on n'a pas en réserve assombris, avec 0.
//!
//! Compétences et accessoires : cases rondes cerclées d'acier (`Ui::ring_frame`), sans engrenage.

use ew5_sim::data::{total_stats, AbilityRow, GameData, PlayerBonus};
use ew5_sim::setup::AttackType;

use super::{js_number, GameCtx, Nav, Screen};
use crate::bricks::{ink, Band, GearLook, GearStyle, Ground, Layers, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::menu_data::{
    item_image, portrait_of, request, skill_image, tall_portrait_of, ITEM_BG, ITEM_FAMILIES, ITEM_SPECIALS, ROSTER, ROSTER_PAGES,
};
use crate::paint::{ease, Rect, Stop};
use crate::save::Save;
use crate::ui::{draw_image_part, UiRequest};

/// Fondu entre deux portraits (s).
const SWAP_S: f64 = 0.28;
/// Petits losanges des engrenages : objet porté, compétence à apprendre (SVG à 4 fois 26 px).
const MARK_PX: u32 = 104;

/// `clamp(lo, v, hi)` CSS.
fn clamp(lo: f64, v: f64, hi: f64) -> f64 {
    v.min(hi).max(lo)
}

// --- Fiche d'une unité ---------------------------------------------------------------------

/// Ligne de la fiche : nom, valeur (et écart), précision (type d'attaque, résistance).
struct StatLine {
    k: &'static str,
    v: String,
    x: String,
    delta: String,
}

/// CharTotalStat.getResistanceStr
fn resist_str(v: Option<f64>) -> &'static str {
    match v.map(|v| v as i64) {
        Some(0) => "normal",
        Some(1) => "strong",
        Some(2) => "block",
        Some(-1) => "weak",
        Some(-2) => "vulnerable",
        Some(-3) => "death",
        _ => "undefined",
    }
}

/// Fiche d'une unité (CharTotalStat + unlockAbilityPlayer) : nom et lignes, vides si aucune.
fn unit_sheet(data: &GameData, save: &Save, id: i64) -> (String, Vec<StatLine>) {
    let row = data.units.iter().find(|u| u.id == id);
    let st = row.map(|r| total_stats(data, r, Some(&save.bonus(data, &r.name_id))));
    let v = |f: fn(&ew5_sim::data::TotalStats) -> f64| st.as_ref().map_or(String::new(), |s| js_number(f(s)));
    let res = |r: &str| {
        st.as_ref()
            .map_or("", |s| resist_str(s.resist.of(AttackType::parse(r))))
            .to_string()
    };
    let line = |k, v: String, x: String| StatLine {
        k,
        v,
        x,
        delta: String::new(),
    };
    let lines = vec![
        line("Health", v(|s| s.health), String::new()),
        line("Power", v(|s| s.attack), row.map_or(String::new(), |r| r.attack_type.clone())),
        line("Pop. Size", v(|s| s.pop), String::new()),
        line("Resist Strike", String::new(), res("strike")),
        line("Resist Slash", String::new(), res("slash")),
        line("Resist Pierce", String::new(), res("pierce")),
        line("Resist Magic", String::new(), res("magic")),
    ];
    (row.map_or(String::new(), |r| r.name_str.clone()), lines)
}

/// Fiche sur plaque noire (StatBoard, grande taille), dans la largeur `w` ; `h` : hauteur
/// imposée (sinon celle du contenu). Renvoie sa hauteur.
fn stat_board(ui: &mut Ui, x: f64, y: f64, w: f64, h: Option<f64>, name: Option<&str>, stats: &[StatLine]) -> f64 {
    let k_st = TextStyle::new(Face::TextBold, 20.0, rgb(0xe6dcc4));
    let v_st = TextStyle::new(Face::TextBold, 21.0, rgb(0xffffff));
    let name_st = TextStyle::new(Face::TextBold, 25.0, rgb(0xffffff));
    let (klh, kb) = ui.text.line_box(Face::TextBold, 20.0, None);
    let (vlh, vb) = ui.text.line_box(Face::TextBold, 21.0, None);
    let (nlh, nb) = ui.text.line_box(Face::TextBold, 25.0, None);
    // lignes alignées sur leur ligne de base
    let base = kb.max(vb);
    let lh = base + (klh - kb).max(vlh - vb);
    let content = name.map_or(0.0, |_| nlh + 4.0 + 11.0) + stats.len() as f64 * lh + (stats.len() as f64 - 1.0) * 11.0;
    let height = h.unwrap_or(content + 32.0);
    ui.board([x, y, w, height]);
    let (cx, cw) = (x + 20.0, w - 40.0);
    // chaque ligne est sa propre grille (160px 1fr auto) : la colonne du milieu garde au moins
    // sa valeur, la dernière est calée à droite, quitte à déborder de la plaque
    let mut cy = y + 16.0;
    if let Some(n) = name {
        ui.label(&name_st, n, cx, cy + nb);
        cy += nlh + 4.0 + 11.0;
    }
    for s in stats {
        ui.label(&k_st, s.k, cx, cy + base);
        let vw = ui.label(&v_st, &s.v, cx + 168.0, cy + base);
        if !s.delta.is_empty() {
            let color = if s.delta.starts_with('-') { 0xff7a5c } else { 0x7ddc6a };
            let d = TextStyle {
                color: rgb(color),
                ..v_st.clone()
            };
            ui.label(&d, &format!(" {}", s.delta), cx + 168.0 + vw, cy + base);
        }
        let xw = ui.measure(&k_st, &s.x);
        ui.label(&k_st, &s.x, cx + (cw - xw).max(168.0 + ui.measure(&v_st, &s.v) + 8.0), cy + base);
        cy += lh + 11.0;
    }
    height
}

// --- Petits éléments -----------------------------------------------------------------------

/// Images d'un portrait d'unité dans un médaillon (fond de famille, portrait), recadrées.
fn portrait_layers(id: i64) -> Vec<String> {
    portrait_of(id).map(|p| p.to_vec()).unwrap_or_default()
}

/// GearFrame avec le portrait d'une unité (`id` 0 : médaillon vide).
fn unit_gear(ui: &mut Ui, r: Rect, id: i64, style: &GearStyle) -> Rect {
    let images = if id > 0 { portrait_layers(id) } else { Vec::new() };
    let layers = Layers {
        images: images.iter().map(String::as_str).collect(),
        cover: true,
    };
    ui.gear_frame(r, &layers, style)
}

/// Médaillon cerclé d'acier avec le portrait d'une unité (compétences, accessoires).
fn unit_ring(ui: &mut Ui, r: Rect, id: i64) -> Rect {
    let images = portrait_layers(id);
    let layers = Layers {
        images: images.iter().map(String::as_str).collect(),
        cover: true,
    };
    ui.ring_frame(r, &layers, &GearStyle::default())
}

/// Losange (18 px tourné de 45°) : bordure #140a04, dégradé du blanc à `mid` puis `dark`.
fn mark_svg(mid: &str, dark: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="26" height="26" viewBox="0 0 26 26"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff"/><stop offset="0.45" stop-color="{mid}"/><stop offset="1" stop-color="{dark}"/></linearGradient></defs><g transform="rotate(45 13 13)"><rect x="4" y="4" width="18" height="18" fill="#140a04"/><rect x="7" y="7" width="12" height="12" fill="url(#g)"/></g></svg>"##
    )
}

/// Flèche des pages de la réserve (viewBox 24), dans sa couleur.
fn arrow_svg(path: &str, fill: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{path}" fill="{fill}" stroke="#1a0c03" stroke-width="2" stroke-linejoin="round"/></svg>"##
    )
}
const ARROWS: [(&str, &str); 2] = [("prev", "M16 3 6 12l10 9z"), ("next", "M8 3l10 9-10 9z")];

/// Losanges d'un engrenage de côté `r` : objet porté (en haut à gauche), compétence à apprendre
/// (en haut à droite) ; opacité `alpha` pour le premier.
fn marks(ui: &mut Ui, r: Rect, item: bool, learn: bool, alpha: f64) {
    let top = r[1] + r[3] * 0.07 + 9.0;
    if item {
        let cx = r[0] + r[2] * 0.07 + 9.0;
        ui.draw_named("mark-item", [cx - 13.0, top - 13.0, 26.0, 26.0], [1.0, 1.0, 1.0, alpha], 0);
    }
    if learn {
        let cx = r[0] + r[2] * 0.93 - 9.0;
        ui.draw_named("mark-learn", [cx - 13.0, top - 13.0, 26.0, 26.0], [1.0; 4], 0);
    }
}

/// Coût d'une compétence en expérience (rang × 15).
fn skill_cost(ab: Option<&AbilityRow>) -> f64 {
    ab.map_or(0.0, |a| a.rank) * 15.0
}

fn ability<'a>(data: &'a GameData, name: &str) -> Option<&'a AbilityRow> {
    data.abilities.iter().find(|a| a.name_id == name)
}

/// WorldMapFormation.testSurplusExp : assez d'expérience pour apprendre une compétence
/// accessible (la première non apprise de chaque chaîne) ?
fn surplus_exp(data: &GameData, save: &Save, id: i64) -> bool {
    if id <= 0 {
        return false;
    }
    let Some(row) = data.units.iter().find(|u| u.id == id) else {
        return false;
    };
    let u = save.unit_ref(id);
    for line in [0, 3, 6] {
        for k in line..line + 3 {
            if u.abilities.get(k).copied().unwrap_or(0) > 0 {
                continue;
            }
            let Some(name) = row.abilities.get(k).filter(|n| !n.is_empty()) else {
                break;
            };
            if u.exp >= skill_cost(ability(data, name)) {
                return true;
            }
            break;
        }
    }
    false
}

/// Texte de la barre du bas (encre, retours à la ligne), centré en hauteur, à gauche.
fn bar_info(ui: &mut Ui, text: &str, size: f64, [x, y, w, h]: Rect) {
    let st = ink(TextStyle::new(Face::TextBold, size, rgb(0xe6dcc4)));
    let lines = ui.text.wrap(&st, text, w);
    let (lh, base) = ui.text.line_box(Face::TextBold, size, None);
    let mut ty = y + (h - lh * lines.len() as f64) / 2.0;
    for line in &lines {
        ui.label(&st, line, x, ty + base);
        ty += lh;
    }
}

/// Tête des fiches des compétences et des accessoires : carte de 430 à gauche, contenu
/// (padding 8px 14px 14px). Renvoie le contenu et la place à droite.
fn card(ui: &mut Ui, mid: Rect) -> (Rect, Rect) {
    let c = [mid[0], mid[1], 430.0, mid[3]];
    ui.panel(c);
    let inner = [c[0] + 22.0 + 14.0, c[1] + 22.0 + 8.0, 430.0 - 44.0 - 28.0, mid[3] - 44.0 - 22.0];
    (inner, [mid[0] + 430.0 + 14.0, mid[1], mid[2] - 444.0, mid[3]])
}

// --- Écran -----------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sub {
    Skills,
    Accessory,
}

pub struct FormationScreen {
    back: u8,
    /// selectEquipNum (99 : héros, 1..6), selectEquipID, selectSlotNum (1..32), selectSlotID
    equip_num: usize,
    equip_id: i64,
    slot_num: usize,
    slot_id: i64,
    /// page de la réserve (0..2)
    page: usize,
    sub: Option<Sub>,
    /// portrait affiché (unité, assombri) et le précédent, qui s'efface depuis cet instant
    art: (i64, bool),
    previous: Option<((i64, bool), f64)>,
    /// compétence choisie (1..9) dans l'écran des compétences
    skill: usize,
    /// accessoires : objet porté choisi, objet de la réserve choisi
    acc_worn: bool,
    acc_item: i64,
}

impl FormationScreen {
    pub fn new(ctx: &GameCtx, back: u8) -> Self {
        Self {
            back,
            equip_num: 0,
            equip_id: 0,
            slot_num: 0,
            slot_id: 0,
            page: 0,
            sub: None,
            art: (ctx.save.data.hero_id, true),
            previous: None,
            skill: 0,
            acc_worn: false,
            acc_item: 0,
        }
    }

    fn equip_id_of(save: &Save, n: usize) -> i64 {
        if n == 99 {
            save.data.hero_id
        } else {
            save.data.equip.get(n.wrapping_sub(1)).copied().unwrap_or(0)
        }
    }

    /// unité choisie (rangée du haut ou réserve), 0 si aucune
    fn selected(&self) -> i64 {
        if self.equip_num > 0 {
            self.equip_id
        } else if self.slot_num > 0 {
            self.slot_id
        } else {
            0
        }
    }

    fn select_equip(&mut self, save: &Save, n: usize) {
        (self.equip_num, self.equip_id) = (0, 0);
        let id = Self::equip_id_of(save, n);
        if id > 0 {
            (self.equip_num, self.equip_id) = (n, id);
            (self.slot_num, self.slot_id) = (0, 0);
        }
    }

    fn select_slot(&mut self, save: &Save, k: usize) {
        self.slot_num = 0;
        let id = ROSTER[k - 1];
        if save.unit_ref(id).stat == 1 {
            (self.slot_num, self.slot_id) = (k, id);
            (self.equip_num, self.equip_id) = (0, 0);
        }
    }

    fn equip(&mut self, ui: &mut Ui, save: &mut Save) {
        if self.slot_num > 0 {
            if let Some(free) = save.data.equip.iter().position(|&e| e == 0) {
                save.data.equip[free] = self.slot_id;
                save.unit(self.slot_id).stat = 2;
                (self.slot_num, self.slot_id) = (0, 0);
            } else {
                ui.toast("no equip slot available !");
            }
        }
    }

    fn remove(&mut self, ui: &mut Ui, save: &mut Save) {
        if self.equip_id > 0 && (1..=6).contains(&self.equip_num) {
            save.data.equip[self.equip_num - 1] = 0;
            save.unit(self.equip_id).stat = 1;
            (self.equip_num, self.equip_id) = (0, 0);
        } else {
            ui.toast("empty slot !");
        }
    }

    /// Nom de l'image du grand portrait (assombri : la variante filtrée).
    fn art_name((id, idle): (i64, bool)) -> String {
        let path = tall_portrait_of(id).unwrap_or_default();
        if idle {
            format!("{path}:idle")
        } else {
            path
        }
    }

    /// Grand portrait dans son cadre (engrenage au-dessus, ombre, plaque du nom).
    fn showcase(&mut self, ui: &mut Ui, ctx: &GameCtx, r: Rect) {
        let selected = self.selected();
        let art = (if selected > 0 { selected } else { ctx.save.data.hero_id }, selected == 0);
        if art != self.art {
            self.previous = Some((self.art, ui.time));
            self.art = art;
        }
        ui.panel(r);
        let inner = [r[0] + 22.0, r[1] + 22.0, r[2] - 44.0, r[3] - 44.0];
        let fade = self.previous.map_or(1.0, |(_, t)| ease(((ui.time - t) / SWAP_S).min(1.0)));
        if let Some((old, _)) = self.previous.filter(|_| fade < 1.0) {
            draw_cover(ui, &Self::art_name(old), inner, 1.0 - fade);
        }
        draw_cover(ui, &Self::art_name(self.art), inner, fade);
        ui.frame_shade(inner);
        // plaque du nom, en bas : padding 46px 14px 14px sur un dégradé vers le noir
        let (name, _) = unit_sheet(&ctx.data, &ctx.save, selected);
        if name.is_empty() {
            return;
        }
        let kind = ctx.data.units.iter().find(|u| u.id == selected).map_or("", |u| u.desc.as_str());
        let name_st = ink(TextStyle::new(Face::Title, 27.0, rgb(0xffffff)).spacing(1.0));
        let kind_st = TextStyle::new(Face::TextBold, 15.0, rgb(0xb9b2a2)).spacing(2.5).upper();
        let lines = ui.text.wrap(&name_st, &name, inner[2] - 28.0);
        let nlh = 27.0 * 1.15;
        let (_, nb) = ui.text.line_box(Face::Title, 27.0, Some(nlh));
        let (klh, kb) = ui.text.line_box(Face::TextBold, 15.0, None);
        let h = 46.0 + lines.len() as f64 * nlh + if kind.is_empty() { 0.0 } else { 2.0 + klh } + 14.0;
        let p = [inner[0], inner[1] + inner[3] - h, inner[2], h];
        let ink7 = |a: f64| [7.0 / 255.0, 8.0 / 255.0, 10.0 / 255.0, a];
        let stops: [Stop; 3] = [(0.0, ink7(0.0)), (0.46, ink7(0.82)), (1.0, ink7(0.94))];
        ui.grad.linear(&mut ui.out, p, &stops, true, 1.0);
        let mid = p[0] + p[2] / 2.0;
        let mut y = p[1] + 46.0;
        for line in &lines {
            ui.label(&name_st, line, mid - ui.measure(&name_st, line) / 2.0, y + nb);
            y += nlh;
        }
        if !kind.is_empty() {
            ui.label(&kind_st, kind, mid - ui.measure(&kind_st, kind) / 2.0, y + 2.0 + kb);
        }
    }

    /// Rangée du haut : le héros puis les 6 emplacements.
    fn top_row(&mut self, ui: &mut Ui, ctx: &GameCtx, side: Rect) {
        let save = &ctx.save;
        let x0 = side[0] + (side[2] - 882.0) / 2.0;
        let y = side[1];
        let hero = save.data.hero_id;
        let look = |on: bool| if on { GearLook::Selected } else { GearLook::Normal };
        let crown = |on: bool| GearStyle {
            look: look(on),
            band: Some(Band::Crown),
            ..GearStyle::default()
        };
        let r = [x0, y, 156.0, 156.0];
        unit_gear(ui, r, hero, &crown(self.equip_num == 99));
        marks(ui, r, save.unit_ref(hero).item > 0, surplus_exp(&ctx.data, save, hero), 1.0);
        let mut click = ui.clicked(r).then_some(99);
        for n in 1..=6 {
            let id = Self::equip_id_of(save, n);
            let r = [x0 + 147.0 + (n - 1) as f64 * 121.0, y + 13.0, 130.0, 130.0];
            unit_gear(ui, r, id, &crown(self.equip_num == n));
            marks(ui, r, id > 0 && save.unit_ref(id).item > 0, surplus_exp(&ctx.data, save, id), 1.0);
            if id > 0 && ui.clicked(r) {
                click = Some(n);
            }
        }
        if let Some(n) = click {
            self.select_equip(save, n);
        }
    }

    /// Réserve : flèches, 12 emplacements, numéro de page.
    fn roster(&mut self, ui: &mut Ui, ctx: &GameCtx, r: Rect) {
        let save = &ctx.save;
        ui.panel(r);
        let c = [r[0] + 22.0 + 10.0, r[1] + 22.0 + 6.0, r[2] - 44.0 - 20.0, r[3] - 44.0 - 14.0];
        let page_st = TextStyle::new(Face::TextBold, 19.0, rgb(0xe6dcc4));
        let (plh, pb) = ui.text.line_box(Face::TextBold, 19.0, None);
        let row_h = c[3] - plh;
        let text = format!("Page {} / {}", self.page + 1, ROSTER_PAGES.len());
        ui.label(
            &page_st,
            &text,
            c[0] + (c[2] - ui.measure(&page_st, &text)) / 2.0,
            c[1] + row_h + pb,
        );
        // flèches qui bouclent
        for (i, (name, _)) in ARROWS.iter().enumerate() {
            let x = if i == 0 { c[0] } else { c[0] + c[2] - 84.0 };
            let b = [x, c[1] + (row_h - 84.0) / 2.0, 84.0, 84.0];
            let style = GearStyle {
                band: Some(Band::Plate),
                ..GearStyle::default()
            };
            ui.gear_frame(b, &Layers::default(), &style);
            let hover = ui.hovered(b);
            let a = 84.0 * 0.46;
            let image = format!("arrow-{name}{}", if hover { "-hover" } else { "" });
            ui.draw_named(&image, [b[0] + (84.0 - a) / 2.0, b[1] + (84.0 - a) / 2.0, a, a], [1.0; 4], 0);
            if ui.clicked(b) {
                let n = ROSTER_PAGES.len();
                self.page = if i == 0 { (self.page + n - 1) % n } else { (self.page + 1) % n };
            }
        }
        // emplacements : 6 × 2 quand la place est large, 4 × 3 quand elle est haute
        let well = [c[0] + 90.0, c[1], c[2] - 180.0, row_h];
        let (cqw, cqh) = (well[2] / 100.0, well[3] / 100.0);
        let (cols, cell) = if well[2] / well[3] <= 1.6 {
            (4, clamp(96.0, (25.0 * cqw).min(33.3 * cqh) - 10.0, 190.0))
        } else {
            (6, clamp(96.0, (16.6 * cqw).min(50.0 * cqh) - 10.0, 190.0))
        };
        let rows = 12 / cols;
        let col_w = well[2] / cols as f64;
        let top = well[1] + (well[3] - rows as f64 * cell - (rows - 1) as f64 * 8.0) / 2.0;
        let ids = ROSTER_PAGES[self.page];
        let first = ROSTER_PAGES[..self.page].iter().map(|p| p.len()).sum::<usize>();
        let mut click = None;
        for (i, &id) in ids.iter().enumerate() {
            let (cx, cy) = (i % cols, i / cols);
            let b = [
                well[0] + col_w * cx as f64 + (col_w - cell) / 2.0,
                top + cy as f64 * (cell + 8.0),
                cell,
                cell,
            ];
            let stat = save.unit_ref(id).stat;
            let (locked, equipped) = (stat <= 0, stat == 2);
            let k = first + i + 1;
            let style = GearStyle {
                look: if locked {
                    GearLook::Off
                } else if self.slot_num == k {
                    GearLook::Selected
                } else {
                    GearLook::Normal
                },
                locked,
                fade: if equipped { 0.5 } else { 1.0 },
                band: Some(Band::Studs),
                ..GearStyle::default()
            };
            unit_gear(ui, b, if locked { 0 } else { id }, &style);
            let item = !locked && save.unit_ref(id).item > 0;
            marks(ui, b, item, surplus_exp(&ctx.data, save, id), if equipped { 0.5 } else { 1.0 });
            if !locked && !equipped && ui.clicked(b) {
                click = Some(k);
            }
        }
        if let Some(k) = click {
            self.select_slot(save, k);
        }
    }

    /// Fiche de droite : statistiques et accessoire porté.
    fn sheet(&self, ui: &mut Ui, ctx: &GameCtx, r: Rect) {
        ui.panel(r);
        let (x, w) = (r[0] + 22.0 + 12.0, r[2] - 44.0 - 24.0);
        let mut y = r[1] + 22.0 + 28.0;
        let selected = self.selected();
        let (_, stats) = unit_sheet(&ctx.data, &ctx.save, selected);
        y += stat_board(ui, x, y, w, None, None, &stats) + 26.0;
        let worn = if selected > 0 { ctx.save.unit_ref(selected).item } else { 0 };
        let Some(it) = ctx.data.items.iter().find(|i| i.id == worn) else {
            return;
        };
        // accessoire porté : médaillon de 76 et texte
        let b = [x + 9.0, y, w - 18.0, 0.0];
        let tw = b[2] - 32.0 - 76.0 - 16.0;
        let k_st = TextStyle::new(Face::TextBold, 14.0, rgb(0xb9b2a2)).spacing(2.5).upper();
        let n_st = TextStyle::new(Face::TextBold, 22.0, rgb(0xffffff));
        let d_st = TextStyle::new(Face::Text, 15.0, rgb(0xe6dcc4));
        let (klh, kb) = ui.text.line_box(Face::TextBold, 14.0, None);
        let (nlh, nb) = ui.text.line_box(Face::TextBold, 22.0, None);
        let (dlh, db) = ui.text.line_box(Face::Text, 15.0, Some(15.0 * 1.3));
        let names = ui.text.wrap(&n_st, &it.name_str, tw);
        let descs = ui.text.wrap(&d_st, &it.desc, tw);
        let text_h = klh + 2.0 + names.len() as f64 * nlh + 2.0 + descs.len() as f64 * dlh;
        let h = text_h.max(76.0) + 28.0;
        ui.board([b[0], b[1], b[2], h]);
        let image = item_image(it.id).unwrap_or_default();
        let layers = Layers {
            images: vec![ITEM_BG, image.as_str()],
            cover: false,
        };
        ui.medallion([b[0] + 16.0, b[1] + (h - 76.0) / 2.0, 76.0, 76.0], &layers, false, None);
        let tx = b[0] + 16.0 + 76.0 + 16.0;
        let mut ty = b[1] + (h - text_h) / 2.0;
        ui.label(&k_st, "Accessory", tx, ty + kb);
        ty += klh + 2.0;
        for line in &names {
            ui.label(&n_st, line, tx, ty + nb);
            ty += nlh;
        }
        ty += 2.0;
        for line in &descs {
            ui.label(&d_st, line, tx, ty + db);
            ty += dlh;
        }
    }

    fn formation(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        let (mid, bar) = ui.menu_screen("Formation", 620.0, 1340.0);
        let sh = mid[3] - 18.0;
        let sw = 0.59 * sh;
        let side = [mid[0] + sw + 14.0, mid[1], mid[2] - 2.0 * sw - 28.0, mid[3]];
        self.showcase(ui, ctx, [mid[0], mid[1] + 18.0, sw, sh]);
        self.top_row(ui, ctx, side);
        self.roster(ui, ctx, [side[0], side[1] + 164.0, side[2], side[3] - 164.0]);
        self.sheet(ui, ctx, [mid[0] + mid[2] - sw, mid[1] + 18.0, sw, sh]);

        let b = Ui::space_between(bar, &[280.0; 4], 54.0);
        let selected = self.selected();
        if (1..=6).contains(&self.equip_num) {
            if ui.button(b[0], 1, "Remove", 22.0, true) {
                self.remove(ui, &mut ctx.save);
            }
        } else if ui.button(b[0], 1, "Equip", 22.0, self.slot_num > 0) {
            self.equip(ui, &mut ctx.save);
        }
        if ui.button(b[1], 2, "Accessory", 22.0, selected > 0) {
            self.sub = Some(Sub::Accessory);
            (self.acc_worn, self.acc_item) = (false, 0);
        }
        if ui.button(b[2], 3, "Skill", 22.0, selected > 0) {
            self.sub = Some(Sub::Skills);
            self.skill = 0;
        }
        if ui.button(b[3], 4, "Close", 22.0, true) {
            return Some(self.close(ctx));
        }
        None
    }

    fn close(&self, ctx: &mut GameCtx) -> Nav {
        // achievementCheck, puis requestSave
        ctx.save.achievement_update(&ctx.data);
        ctx.save.write();
        Nav::Map(self.back)
    }

    // --- Compétences --------------------------------------------------------------------------

    fn skills(&mut self, ui: &mut Ui, ctx: &mut GameCtx) {
        let id = self.selected();
        let (mid, bar) = ui.menu_screen("Skills", 620.0, 1340.0);
        let (c, tree) = card(ui, mid);
        // portrait et expérience
        unit_ring(ui, [c[0], c[1], 176.0, 176.0], id);
        let exp = [c[0] + 180.0, c[1] + (176.0 - 58.0) / 2.0, c[2] - 180.0, 58.0];
        ui.draw_named("button-2:shadow", [exp[0], exp[1] + 3.0, exp[2], exp[3]], [0.0, 0.0, 0.0, 0.7], 0);
        ui.draw_named("button-2", exp, [1.0; 4], 0);
        let st = TextStyle::new(Face::TextBold, 22.0, rgb(0x1c140a));
        let text = format!("{} exp", js_number(ctx.save.unit_ref(id).exp));
        let (lh, base) = ui.text.line_box(Face::TextBold, 22.0, None);
        ui.label(
            &st,
            &text,
            exp[0] + exp[2] - 36.0 - ui.measure(&st, &text),
            exp[1] + (58.0 - lh) / 2.0 + base,
        );
        let (name, stats) = unit_sheet(&ctx.data, &ctx.save, id);
        stat_board(ui, c[0], c[1] + 188.0, c[2], Some(c[3] - 188.0), Some(&name), &stats);

        // les 3 chaînes de 3
        ui.panel(tree);
        let row = ctx.data.units.iter().find(|u| u.id == id);
        let names: Vec<String> = row.map(|r| r.abilities.clone()).unwrap_or_default();
        let learned = ctx.save.unit_ref(id).abilities;
        let has = |k: usize| learned.get(k).copied().unwrap_or(0) > 0;
        let inner = [tree[0] + 22.0, tree[1] + 22.0, tree[2] - 44.0, tree[3] - 44.0];
        let gap = (inner[3] - 3.0 * 124.0) / 4.0;
        let x0 = inner[0] + (inner[2] - 830.0) / 2.0;
        let mut click = None;
        for k in 0..9 {
            let ab = names.get(k).and_then(|n| ability(&ctx.data, n));
            let (line, pos) = (k / 3, k % 3);
            let y = inner[1] + gap + line as f64 * (124.0 + gap);
            let x = x0 + pos as f64 * 320.0;
            let open = has(k) || pos == 0 || has(k - 1);
            if pos > 0 {
                let l = [x - 140.0, y + 54.0, 150.0, 16.0];
                let start = ui.out.len();
                ui.board_rings(l, &[(3.0, 0x07080a)]);
                ui.fill([l[0], l[1], l[2], 16.0 * 0.22], rgb(0xe3e6e8));
                ui.fill([l[0], l[1] + 16.0 * 0.22, l[2], 16.0 * 0.42], rgb(0x8f959a));
                ui.fill([l[0], l[1] + 16.0 * 0.64, l[2], 16.0 * 0.36], rgb(0x4b5055));
                if !open {
                    ui.fade_since(start, 0.4);
                }
            }
            let g = [x + 33.0, y, 124.0, 124.0];
            let images = if open {
                skill_image(ab.map_or(0, |a| a.id)).map(|v| v.to_vec()).unwrap_or_default()
            } else {
                Vec::new()
            };
            let layers = Layers {
                images: images.iter().map(String::as_str).collect(),
                cover: false,
            };
            let style = GearStyle {
                look: if self.skill == k + 1 {
                    GearLook::Selected
                } else if open {
                    GearLook::Normal
                } else {
                    GearLook::Off
                },
                locked: !open,
                ground: (!open).then_some(Ground::Radial(&LOCKED_GROUND, (0.5, 0.3))),
                fade: if open && !has(k) { 0.5 } else { 1.0 },
                band: None,
            };
            ui.ring_frame(g, &layers, &style);
            if open {
                let (lh, _) = ui.text.line_box(Face::TextBold, 17.0, None);
                let (tag, color) = if has(k) {
                    ("MAX".to_string(), 0xffffff)
                } else {
                    (js_number(skill_cost(ab)), 0xe6dcc4)
                };
                ui.tag_colored(g[0] + 62.0, g[1] + 124.0 + 8.0 - (lh + 4.0), 74.0, &tag, 17.0, rgb(color), 2.0);
            }
            if open && ui.clicked([x, y, 190.0, 124.0]) {
                click = Some(k + 1);
            }
        }
        if let Some(k) = click {
            self.skill = k;
        }

        // barre : la compétence choisie, Learn, Close
        let current = self
            .skill
            .checked_sub(1)
            .and_then(|k| names.get(k).and_then(|n| ability(&ctx.data, n)).map(|a| (k, a)));
        let info = current.map_or(String::new(), |(_, a)| {
            let cost = match a.spell_manacost {
                Some(m) if m != 0.0 && a.name_id.starts_with("s_") => format!(" (cost:{}mp)", js_number(m)),
                _ => String::new(),
            };
            format!("[{}] {}{cost}", a.name_str, a.desc)
        });
        bar_info(ui, &info, 21.0, [bar[0], bar[1], bar[2] - 600.0 - 24.0, bar[3]]);
        let by = bar[1] + (bar[3] - 54.0) / 2.0;
        let can_learn = current.is_some_and(|(k, _)| !has(k));
        if ui.button([bar[0] + bar[2] - 600.0, by, 280.0, 54.0], 1, "Learn", 22.0, can_learn) {
            if let Some((k, a)) = current {
                let cost = skill_cost(Some(a));
                let u = ctx.save.unit(id);
                if u.exp >= cost {
                    u.abilities[k] = a.id;
                    u.exp = (u.exp - cost).max(0.0);
                    self.skill = 0;
                } else {
                    ui.toast("not enough exp!");
                }
            }
        }
        if ui.button([bar[0] + bar[2] - 280.0, by, 280.0, 54.0], 4, "Close", 22.0, true) {
            self.sub = None;
        }
    }

    // --- Accessoires --------------------------------------------------------------------------

    fn accessory(&mut self, ui: &mut Ui, ctx: &mut GameCtx) {
        let id = self.selected();
        let (mid, bar) = ui.menu_screen("Accessory", 620.0, 1500.0);
        let (c, stock) = card(ui, mid);
        let worn = ctx.save.unit_ref(id).item;
        let count = |save: &Save, it: i64| save.data.items.get((it - 1) as usize).copied().unwrap_or(0);
        // portrait et objet porté
        let x0 = c[0] + (c[2] - 314.0) / 2.0;
        unit_ring(ui, [x0, c[1], 176.0, 176.0], id);
        let wb = [x0 + 186.0, c[1] + 24.0, 128.0, 128.0];
        let image = item_image(worn).unwrap_or_default();
        let layers = Layers {
            images: if worn > 0 { vec![ITEM_BG, image.as_str()] } else { Vec::new() },
            cover: false,
        };
        ui.ring_frame(
            wb,
            &layers,
            &GearStyle::look(if self.acc_worn { GearLook::Selected } else { GearLook::Normal }),
        );
        if worn > 0 && ui.clicked(wb) {
            (self.acc_worn, self.acc_item) = (true, 0);
        }
        // fiche, avec les écarts de l'objet choisi sur l'objet porté
        let (name, mut stats) = unit_sheet(&ctx.data, &ctx.save, id);
        let picked = if self.acc_worn { worn } else { self.acc_item };
        if let Some(row) = ctx.data.units.iter().find(|u| u.id == id).filter(|_| picked > 0) {
            let bonus = PlayerBonus {
                abilities: ctx.save.unit_ref(id).abilities,
                item: 0,
            };
            let base = total_stats(&ctx.data, row, Some(&bonus));
            let of_item = |it: i64| {
                ctx.data
                    .items
                    .iter()
                    .find(|i| i.id == it)
                    .and_then(|i| ability(&ctx.data, &i.ability_name_id))
            };
            let (a0, a1) = (of_item(worn), of_item(self.acc_item));
            let num = |a: Option<&AbilityRow>, k: &str| a.map_or(0.0, |a| a.num(k));
            let signed = |v: f64| {
                if v == 0.0 {
                    String::new()
                } else if v > 0.0 {
                    format!("+{}", js_number(v))
                } else {
                    js_number(v)
                }
            };
            stats[0].delta = signed((base.health * num(a1, "health_boost") - base.health * num(a0, "health_boost")).trunc());
            stats[1].delta = signed((base.attack * num(a1, "damage_mult") - base.attack * num(a0, "damage_mult")).trunc());
            stats[2].delta = signed(num(a1, "pop") - num(a0, "pop"));
        }
        stat_board(ui, c[0], c[1] + 188.0, c[2], Some(c[3] - 188.0), Some(&name), &stats);

        // réserve : familles en colonnes, puis les spéciaux en 3 × 3
        ui.panel(stock);
        let inner = [stock[0] + 22.0, stock[1] + 22.0, stock[2] - 44.0, stock[3] - 44.0];
        let g = clamp(92.0, (inner[3] * 0.25 - 16.0).min((inner[2] - 360.0) / 9.0), 150.0);
        let total_w = 9.0 * g + 296.0;
        let mut x = inner[0] + (inner[2] - total_w) / 2.0;
        let top = inner[1] + (inner[3] - (4.0 * g + 56.0)) / 2.0;
        let mut cells: Vec<(i64, f64, f64)> = Vec::new();
        for fam in ITEM_FAMILIES {
            for col in fam {
                for (i, &it) in col.iter().enumerate() {
                    cells.push((it, x, top + i as f64 * (g + 14.0)));
                }
                x += g + 6.0;
            }
            x += 40.0 - 6.0;
        }
        x += 90.0 - 40.0;
        for (i, &it) in ITEM_SPECIALS.iter().enumerate() {
            cells.push((it, x + (i % 3) as f64 * (g + 20.0), top + (i / 3) as f64 * (g + 14.0)));
        }
        let mut click = None;
        let (tlh, _) = ui.text.line_box(Face::TextBold, 16.0, None);
        for (it, ix, iy) in cells {
            // réserve : valeur − 1 ; jamais trouvé (0) ou épuisé : 0, objet assombri
            let v = count(&ctx.save, it);
            let n = (v - 1).max(0);
            let stock = n > 0;
            let image = item_image(it).unwrap_or_default();
            let layers = Layers {
                images: vec![ITEM_BG, image.as_str()],
                cover: false,
            };
            let style = GearStyle {
                look: if stock && self.acc_item == it && !self.acc_worn {
                    GearLook::Selected
                } else if stock {
                    GearLook::Normal
                } else {
                    GearLook::Dim
                },
                fade: if stock { 1.0 } else { 0.35 },
                ..GearStyle::default()
            };
            ui.ring_frame([ix, iy, g, g], &layers, &style);
            ui.tag_colored(
                ix + g / 2.0,
                iy + g + 14.0 - 2.0 - (tlh + 2.0),
                50.0,
                &n.to_string(),
                16.0,
                if stock { rgb(0xffffff) } else { rgb(0x8a8578) },
                1.0,
            );
            if stock && ui.clicked([ix, iy, g, g + 14.0]) {
                click = Some(it);
            }
        }
        if let Some(it) = click {
            (self.acc_item, self.acc_worn) = (it, false);
        }

        // barre : l'objet décrit (choisi, sinon porté), Equip, Remove, Close
        let none = !self.acc_worn && self.acc_item == 0;
        let shown = ctx
            .data
            .items
            .iter()
            .find(|i| !none && i.id == picked)
            .or_else(|| ctx.data.items.iter().find(|i| i.id == worn));
        let info = shown.map_or(String::new(), |i| format!("{}. {}", i.name_str, i.desc));
        bar_info(ui, &info, 20.0, [bar[0], bar[1], bar[2] - 772.0 - 24.0, bar[3]]);
        let by = bar[1] + (bar[3] - 54.0) / 2.0;
        let bx = bar[0] + bar[2] - 772.0;
        let set = |save: &mut Save, it: i64, v: i64| {
            if let Some(c) = save.data.items.get_mut((it - 1) as usize) {
                *c = v.clamp(0, 99);
            }
        };
        if ui.button([bx, by, 240.0, 54.0], 1, "Equip", 22.0, !self.acc_worn && self.acc_item > 0) {
            let s = &mut ctx.save;
            if worn > 0 {
                let n = count(s, worn);
                set(s, worn, n + 1);
            }
            let n = count(s, self.acc_item);
            set(s, self.acc_item, n - 1);
            s.unit(id).item = self.acc_item;
            self.acc_item = 0;
        }
        if ui.button([bx + 266.0, by, 240.0, 54.0], 2, "Remove", 22.0, self.acc_worn) {
            let s = &mut ctx.save;
            if worn > 0 {
                s.unit(id).item = 0;
                let n = count(s, worn);
                set(s, worn, n + 1);
            }
            self.acc_worn = false;
        }
        if ui.button([bx + 532.0, by, 240.0, 54.0], 4, "Close", 22.0, true) {
            self.sub = None;
        }
    }
}

/// Fond d'une compétence verrouillée : disque sombre, plus clair au centre.
const LOCKED_GROUND: [Stop; 4] = [
    (0.0, [28.0 / 255.0, 31.0 / 255.0, 34.0 / 255.0, 1.0]),
    (0.34, [28.0 / 255.0, 31.0 / 255.0, 34.0 / 255.0, 1.0]),
    (0.35, [11.0 / 255.0, 9.0 / 255.0, 8.0 / 255.0, 1.0]),
    (1.0, [11.0 / 255.0, 9.0 / 255.0, 8.0 / 255.0, 1.0]),
];

/// Image `name` dans `r` (object-fit: cover, centrée), opacité `alpha`.
fn draw_cover(ui: &mut Ui, name: &str, r: Rect, alpha: f64) {
    let Some(im) = ui.image(name).cloned() else { return };
    let s = (r[2] / im.width).max(r[3] / im.height);
    let (sw, sh) = (r[2] / s, r[3] / s);
    let src = [(im.width - sw) / 2.0, (im.height - sh) / 2.0, sw, sh];
    draw_image_part(&mut ui.out, &im, src, r, [1.0, 1.0, 1.0, alpha], 0);
}

impl Screen for FormationScreen {
    fn requests(&self, ctx: &GameCtx) -> Vec<UiRequest> {
        let save = &ctx.save;
        let hero = save.data.hero_id;
        let mut v: Vec<UiRequest> = Vec::new();
        let add = |v: &mut Vec<UiRequest>, r: UiRequest| {
            if v.iter().all(|q| q.name != r.name) {
                v.push(r);
            }
        };
        // grand portrait du héros, assombri tant que rien n'est choisi :
        // filter: brightness(0.4) saturate(0.6)
        let hero_art = tall_portrait_of(hero).unwrap_or_default();
        add(
            &mut v,
            UiRequest::new(&hero_art)
                .named(&format!("{hero_art}:idle"))
                .filter(crate::ui::Filter::Brightness(0.4))
                .filter(crate::ui::Filter::Saturate(0.6)),
        );
        // le héros et les unités débloquées : médaillon, grand portrait, compétences
        let units: Vec<i64> = std::iter::once(hero)
            .chain(ROSTER.iter().copied().filter(|&id| save.unit_ref(id).stat >= 1))
            .collect();
        for &id in &units {
            for p in portrait_layers(id) {
                add(&mut v, UiRequest::new(&p));
            }
            if let Some(t) = tall_portrait_of(id) {
                add(&mut v, UiRequest::new(&t));
            }
            let names = ctx
                .data
                .units
                .iter()
                .find(|u| u.id == id)
                .map(|u| u.abilities.clone())
                .unwrap_or_default();
            for n in names {
                if let Some(a) = ability(&ctx.data, &n) {
                    for p in skill_image(a.id).into_iter().flatten() {
                        add(&mut v, request(&p));
                    }
                }
            }
        }
        add(&mut v, request(ITEM_BG));
        for it in 1..=30 {
            if let Some(p) = item_image(it) {
                add(&mut v, UiRequest::new(&p));
            }
        }
        add(
            &mut v,
            UiRequest::inline("mark-item", mark_svg("#7fb6e8", "#1f4f86"), MARK_PX, MARK_PX),
        );
        add(
            &mut v,
            UiRequest::inline("mark-learn", mark_svg("#8fe07f", "#1f7a33"), MARK_PX, MARK_PX),
        );
        for (name, path) in ARROWS {
            add(
                &mut v,
                UiRequest::inline(&format!("arrow-{name}"), arrow_svg(path, "#e6dcc4"), 160, 160),
            );
            add(
                &mut v,
                UiRequest::inline(&format!("arrow-{name}-hover"), arrow_svg(path, "#ffe08a"), 160, 160),
            );
        }
        v
    }

    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        match self.sub {
            None => return self.formation(ui, ctx),
            Some(Sub::Skills) => self.skills(ui, ctx),
            Some(Sub::Accessory) => self.accessory(ui, ctx),
        }
        None
    }

    fn key(&mut self, code: &str, ctx: &mut GameCtx) -> Option<Nav> {
        if code != "Escape" {
            return None;
        }
        if self.sub.take().is_none() {
            return Some(self.close(ctx));
        }
        None
    }

    fn dev(&mut self, arg: &str, ctx: &GameCtx) {
        // « slot:N » (réserve) ou « equip:N » (99 : le héros), « page:N », puis « skills » ou
        // « accessory » (« worn » : l'objet porté choisi)
        for part in arg.split(',') {
            match part.split_once(':') {
                Some(("slot", n)) => self.select_slot(&ctx.save, n.parse().unwrap_or(1)),
                Some(("equip", n)) => self.select_equip(&ctx.save, n.parse().unwrap_or(99)),
                Some(("page", n)) => self.page = n.parse::<usize>().unwrap_or(1).clamp(1, 3) - 1,
                _ if part == "skills" => self.sub = Some(Sub::Skills),
                _ if part == "accessory" => self.sub = Some(Sub::Accessory),
                _ if part == "worn" => self.acc_worn = true,
                _ => {}
            }
        }
        // pas de fondu entre portraits dans une capture
        self.previous = None;
        let selected = self.selected();
        self.art = (if selected > 0 { selected } else { ctx.save.data.hero_id }, selected == 0);
    }
}
