//! Choix du héros, portage de `src/ui/hero/HeroScreen.vue` (cover_hero_select_mc,
//! CoverHeroSelect.as), en « héros en vedette » : à gauche les trois héros en médaillons ronds,
//! au centre le grand portrait du héros affiché, à droite sa fiche (faction, nom, description,
//! sort et construction, progression), puis Back, Erase et Start.
//!
//! Règles d'origine : chaque héros a son emplacement de sauvegarde ; cliquer un héros le choisit
//! et charge son emplacement ; Erase n'est actif que s'il a une sauvegarde (après confirmation) ;
//! une nouvelle partie reçoit ses deux unités de départ et commence par le prologue. Le premier
//! héros est choisi dès l'arrivée (l'original n'en choisit aucun).

use super::{GameCtx, Nav, Screen};
use crate::bricks::Gauge;
use crate::bricks::{ink, GearLook, Heading, Layers, Ring, RuleKind, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::gpu::ELLIPSE;
use crate::menu_data::{request, skill_image, tall_portrait_of};
use crate::paint::{ease, Color, Rect, Stop};
use crate::save::Save;
use crate::ui::{draw_image_part, UiRequest};

/// Compétence citée par la fiche : son identifiant (image), sa sorte, son nom, son effet.
struct Power {
    id: i64,
    kind: &'static str,
    name: &'static str,
    text: &'static str,
}

struct Hero {
    id: i64,
    /// couleur du héros : filet sous le nom
    ground: u32,
    /// cadrage du grand portrait (object-position, fractions)
    focus: (f64, f64),
    /// recadrage sur le visage dans le médaillon : largeur de l'image et décalages, en % du
    /// médaillon
    face: (f64, f64, f64),
    faction: &'static str,
    name: &'static str,
    desc: &'static str,
    powers: [Power; 2],
}

/// Les trois héros : nom et description de l'écran d'origine, faction de la fiche d'unité,
/// sort et construction cités par la description.
const HEROES: [Hero; 3] = [
    Hero {
        id: 1,
        ground: 0x3f74b8,
        focus: (0.5, 0.3),
        face: (124.0, -13.0, -13.0),
        faction: "Haven",
        name: "Viegraf the Red",
        desc: "Swift-moving commander on the battlefield with a defensive, dynamic playstyle. His Shield spell and Wall summoning will assist your units in hit-and-run assaults and retreats.",
        powers: [
            Power {
                id: 58,
                kind: "Spell",
                name: "Shield",
                text: "Temporary increase defense",
            },
            Power {
                id: 76,
                kind: "Summoning",
                name: "Wall",
                text: "Build Wall",
            },
        ],
    },
    Hero {
        id: 2,
        ground: 0x8a4fc0,
        focus: (0.5, 0.0),
        face: (152.0, -24.0, -11.0),
        faction: "Necropolis",
        name: "Queen Etheriea",
        desc: "A queen that watches from behind and attacks with a devastating aerial lunge. Her Regen spell and Altar summoning will relieve your units with reliable healing.",
        powers: [
            Power {
                id: 59,
                kind: "Spell",
                name: "Regen",
                text: "Temporary increase regeneration",
            },
            Power {
                id: 75,
                kind: "Summoning",
                name: "Altar",
                text: "Build Altar (Healing)",
            },
        ],
    },
    Hero {
        id: 3,
        ground: 0xc2441c,
        focus: (0.5, 0.0),
        face: (139.0, -21.0, -24.0),
        faction: "Underworld",
        name: "Skull Knight",
        desc: "The lone wolf Skull Knight inspires terror in both his allies and enemies. His Rage spell and Fortress summoning will support your units for offensive assaults and sieges.",
        powers: [
            Power {
                id: 57,
                kind: "Spell",
                name: "Rage",
                text: "Temporary increase attack power",
            },
            Power {
                id: 77,
                kind: "Summoning",
                name: "Fortress",
                text: "Build Castle Defense (Attack+Healing)",
            },
        ],
    },
];

/// Fondu entre deux portraits (s).
const SWAP_S: f64 = 0.28;

/// `clamp(lo, v, hi)` CSS.
fn clamp(lo: f64, v: f64, hi: f64) -> f64 {
    v.min(hi).max(lo)
}

fn portrait(id: i64) -> String {
    tall_portrait_of(id).unwrap_or_default()
}

pub struct HeroScreen {
    /// héros choisi, et héros affiché en grand
    hero: i64,
    shown: i64,
    /// portrait précédent, qui s'efface depuis cet instant
    previous: Option<(i64, f64)>,
    /// le héros choisi a une sauvegarde (Erase actif ; sinon Start commence une nouvelle partie)
    has_save: bool,
    /// progression de chaque emplacement (None : pas de sauvegarde)
    progress: [Option<usize>; 3],
    confirming: bool,
}

impl HeroScreen {
    pub fn new(ctx: &mut GameCtx) -> Self {
        let mut s = Self {
            hero: 0,
            shown: 1,
            previous: None,
            has_save: false,
            progress: [1, 2, 3].map(Save::progress_of),
            confirming: false,
        };
        s.select(ctx, 1, None);
        s
    }

    fn select(&mut self, ctx: &mut GameCtx, id: i64, now: Option<f64>) {
        if self.shown != id {
            self.previous = now.map(|t| (self.shown, t));
        }
        self.shown = id;
        if self.hero == id {
            return;
        }
        self.hero = id;
        self.has_save = ctx.save.load(&ctx.data, id);
    }

    fn erase(&mut self, ctx: &mut GameCtx) {
        self.confirming = false;
        // le héros reste choisi, sans sauvegarde : Start commence une nouvelle partie
        ctx.save.erase(&ctx.data, self.hero);
        self.has_save = false;
        self.progress = [1, 2, 3].map(Save::progress_of);
    }

    fn start(&mut self, ctx: &mut GameCtx) -> Nav {
        if self.has_save {
            return Nav::Map(0);
        }
        ctx.save.equip_starting();
        ctx.save.write();
        Nav::Cutscene(format!("prologue-{}", self.hero), Box::new(Nav::Map(0)))
    }

    /// Les trois médaillons (colonne centrée) ; renvoie le héros cliqué.
    fn picks(&self, ui: &mut Ui, x: f64, y: f64, h: f64, d: f64) -> Option<i64> {
        let gap = d * 0.2;
        let mut top = y + (h - 3.0 * d - 2.0 * gap) / 2.0;
        let mut clicked = None;
        for (i, hero) in HEROES.iter().enumerate() {
            let r = [x + 20.0, top, d, d];
            let selected = self.hero == hero.id;
            ui.medallion(r, &Layers::default(), true, Some(if selected { Ring::Gold } else { Ring::Steel }));
            // visage recadré dans le médaillon
            let name = portrait(hero.id);
            if let Some(im) = ui.image(&name).cloned() {
                let (fw, fx, fy) = hero.face;
                let iw = fw / 100.0 * d;
                let ih = iw * im.height / im.width;
                let (ix, iy) = (fx / 100.0 * d, fy / 100.0 * d);
                let s = im.width / iw;
                let src = [-ix * s, -iy * s, d * s, d.min(ih + iy) * s];
                let dst = [r[0], r[1], d, d.min(ih + iy)];
                let a = if selected || hero.id == self.shown { 1.0 } else { 0.7 };
                draw_image_part(&mut ui.out, &im, src, dst, [1.0, 1.0, 1.0, a], ELLIPSE);
            }
            let hover = !self.confirming && ui.hovered(r);
            if hover {
                ui.lighten_disc(r[0] + d / 2.0, r[1] + d / 2.0, d / 2.0);
            }
            // étiquette : bottom: -10px
            let (lh, _) = ui.text.line_box(Face::TextBold, 16.0, None);
            let tag_top = r[1] + d + 10.0 - (lh + 4.0);
            match self.progress[i] {
                None => ui.tag_colored(r[0] + d / 2.0, tag_top, 78.0, "New", 16.0, rgb(0xffe08a)),
                Some(p) => ui.tag(r[0] + d / 2.0, tag_top, 78.0, &format!("{p} %"), 16.0),
            }
            if !self.confirming && ui.clicked(r) {
                clicked = Some(hero.id);
            }
            top += d + gap;
        }
        clicked
    }

    /// Grand portrait dans son cadre, engrenage au-dessus.
    fn showcase(&self, ui: &mut Ui, r: Rect) {
        ui.gear([r[0] + r[2] / 2.0 - 54.0, r[1] - 46.0, 108.0, 108.0]);
        ui.panel(r);
        let inner = [r[0] + 22.0, r[1] + 22.0, r[2] - 44.0, r[3] - 44.0];
        let fade = self.previous.map_or(1.0, |(_, t)| ease(((ui.time - t) / SWAP_S).min(1.0)));
        if let Some((old, _)) = self.previous.filter(|_| fade < 1.0) {
            Self::art(ui, old, inner, 1.0 - fade);
        }
        Self::art(ui, self.shown, inner, fade);
        // ombre intérieure : inset 0 0 0 3px #07080a, inset 0 0 26px rgba(0, 0, 0, 0.75)
        inset_shadow(ui, inner, 13.0, [0.0, 0.0, 0.0, 0.75]);
        let ink = rgb(0x07080a);
        let [x, y, w, h] = inner;
        for side in [
            [x, y, w, 3.0],
            [x, y + h - 3.0, w, 3.0],
            [x, y + 3.0, 3.0, h - 6.0],
            [x + w - 3.0, y + 3.0, 3.0, h - 6.0],
        ] {
            ui.fill(side, ink);
        }
    }

    /// Portrait d'un héros dans `r` (object-fit: cover, cadré sur `focus`).
    fn art(ui: &mut Ui, id: i64, r: Rect, alpha: f64) {
        let Some(hero) = HEROES.iter().find(|h| h.id == id) else { return };
        let Some(im) = ui.image(&portrait(id)).cloned() else { return };
        let s = (r[2] / im.width).max(r[3] / im.height);
        let (sw, sh) = (r[2] / s, r[3] / s);
        let src = [(im.width - sw) * hero.focus.0, (im.height - sh) * hero.focus.1, sw, sh];
        draw_image_part(&mut ui.out, &im, src, r, [1.0, 1.0, 1.0, alpha], 0);
    }

    /// Fiche du héros affiché ; `ch` : hauteur de la zone centrale (unités cqh).
    fn sheet(&self, ui: &mut Ui, r: Rect, ch: f64) {
        let Some(hero) = HEROES.iter().find(|h| h.id == self.shown) else {
            return;
        };
        ui.panel(r);
        let cqh = ch / 100.0;
        let (cx, cw) = (r[0] + 22.0 + 30.0, r[2] - 44.0 - 60.0);
        let (top, bottom) = (r[1] + 22.0 + 22.0, r[1] + r[3] - 22.0 - 26.0);

        // en-tête et description
        let hd = Heading {
            kicker: format!("{} hero", hero.faction),
            kicker_size: 17.0,
            size: clamp(50.0, 7.4 * cqh, 58.0),
            title_gap: 2.0,
            rule: Some(RuleKind::Left),
            rule_color: Some(rgb(hero.ground)),
            rule_gap: 10.0,
            ..Heading::new(hero.name)
        };
        let desc_size = clamp(21.0, 3.3 * cqh, 26.0);
        let desc_st = TextStyle::new(Face::TextBold, desc_size, rgb(0xe6dcc4));
        let desc_lh = desc_size * 1.5;
        let lines = ui.text.wrap(&desc_st, hero.desc, cw);
        let desc_gap = clamp(18.0, 4.5 * cqh, 40.0);
        let head_h = ui.heading_height(&hd) + desc_gap + lines.len() as f64 * desc_lh;

        // compétences
        let g = clamp(104.0, 17.0 * cqh, 136.0);
        let pw = (cw - 22.0) / 2.0;
        let tw = pw - g - 12.0;
        let kind_st = TextStyle::new(Face::TextBold, 14.0, rgb(0xb9b2a2)).spacing(2.5).upper();
        let name_size = clamp(25.0, 3.8 * cqh, 30.0);
        let name_st = TextStyle::new(Face::TextBold, name_size, rgb(0xffffff));
        let pdesc_size = clamp(16.0, 2.5 * cqh, 19.0);
        let pdesc_st = TextStyle::new(Face::TextBold, pdesc_size, rgb(0xe6dcc4));
        let pdesc_st = TextStyle {
            face: Face::Text,
            ..pdesc_st
        };
        let (kind_lh, kind_base) = ui.text.line_box(Face::TextBold, 14.0, None);
        let (name_lh, name_base) = ui.text.line_box(Face::TextBold, name_size, Some(name_size * 1.2));
        let (pdesc_lh, pdesc_base) = ui.text.line_box(Face::Text, pdesc_size, Some(pdesc_size * 1.3));
        let texts: Vec<_> = hero
            .powers
            .iter()
            .map(|p| (ui.text.wrap(&name_st, p.name, tw), ui.text.wrap(&pdesc_st, p.text, tw)))
            .collect();
        let text_h = |(n, d): &(Vec<String>, Vec<String>)| kind_lh + n.len() as f64 * name_lh + d.len() as f64 * pdesc_lh;
        let powers_h = texts.iter().map(text_h).fold(g, f64::max);

        // justify-content: space-between : en-tête en haut, état en bas, compétences entre
        let status_h = 54.0 + 3.0;
        let free = (bottom - top - head_h - powers_h - status_h).max(28.0);
        let mut y = top;
        y += ui.heading(cx, y, cw, &hd) + desc_gap;
        let (_, desc_base) = ui.text.line_box(Face::TextBold, desc_size, Some(desc_lh));
        for line in &lines {
            ui.label(&desc_st, line, cx, y + desc_base);
            y += desc_lh;
        }
        y += free / 2.0;
        for (i, (p, t)) in hero.powers.iter().zip(&texts).enumerate() {
            let px = cx + i as f64 * (pw + 22.0);
            let gear = [px, y + (powers_h - g) / 2.0, g, g];
            let images = skill_image(p.id).map(|v| v.to_vec()).unwrap_or_default();
            let layers = Layers {
                images: images.iter().map(String::as_str).collect(),
                cover: false,
            };
            ui.gear_frame(gear, &layers, false, GearLook::Normal, None, 1.0, None);
            let tx = px + g + 12.0;
            let mut ty = y + (powers_h - text_h(t)) / 2.0;
            ui.label(&kind_st, p.kind, tx, ty + kind_base);
            ty += kind_lh;
            for line in &t.0 {
                ui.label(&name_st, line, tx, ty + name_base);
                ty += name_lh;
            }
            for line in &t.1 {
                ui.label(&pdesc_st, line, tx, ty + pdesc_base);
                ty += pdesc_lh;
            }
        }

        // état de la sauvegarde
        let b = [cx + 9.0, bottom - 3.0 - 54.0, cw - 18.0, 54.0];
        ui.board(b);
        let (bx, bw) = (b[0] + 20.0, b[2] - 40.0);
        let mid = b[1] + 27.0;
        let line = |ui: &Ui, face: Face, size: f64| {
            let (lh, base) = ui.text.line_box(face, size, None);
            mid - lh / 2.0 + base
        };
        let label = TextStyle::new(Face::TextBold, 22.0, rgb(0xffffff));
        let label_y = line(ui, Face::TextBold, 22.0);
        match self.progress[(self.shown - 1) as usize] {
            None => {
                let w = ui.label(&label, "New game", bx, label_y);
                let note = TextStyle::new(Face::Text, 18.0, rgb(0xb9b2a2));
                let note_y = line(ui, Face::Text, 18.0);
                ui.label(&note, "No saved data", bx + w + 18.0, note_y);
            }
            Some(p) => {
                let w = ui.label(&label, "Progress", bx, label_y);
                let value = TextStyle {
                    color: rgb(0xffe08a),
                    ..label.clone()
                };
                let text = format!("{p} %");
                let vw = ui.measure(&value, &text);
                ui.label(&value, &text, bx + bw - vw, label_y);
                let gx = bx + w + 18.0;
                let gw = bw - w - 18.0 - 18.0 - vw.max(74.0);
                ui.progress(gx, mid - 8.0, gw, p as f64 / 100.0, Gauge::Gold, 0.0);
            }
        }
    }

    /// Fenêtre « Delete data ? » (en px de la fenêtre) : Some(true) pour Yes, Some(false) pour No.
    fn confirm(ui: &mut Ui) -> Option<bool> {
        let px = ui.begin_px();
        let w = 560f64.min(ui.w * 0.9);
        let title = ink(TextStyle::new(Face::TextBold, 28.0, rgb(0xe6dcc4)));
        let text = TextStyle::new(Face::TextBold, 22.0, rgb(0xffffff));
        let h = 44.0 + 22.0 + 28.0 * 1.4 + 16.0 + 22.0 * 1.4 + 16.0 + 6.0 + 54.0 + 26.0;
        let (p, _) = ui.dialog(w, h, 0.55);
        let mid = p[0] + w / 2.0;
        let mut y = p[1] + 22.0 + 22.0;
        let (lh, base) = ui.text.line_box(Face::TextBold, 28.0, Some(28.0 * 1.4));
        ui.label(&title, "Confirmation", mid - ui.measure(&title, "Confirmation") / 2.0, y + base);
        y += lh + 16.0;
        let (lh, base) = ui.text.line_box(Face::TextBold, 22.0, Some(22.0 * 1.4));
        ui.label(&text, "Delete data ?", mid - ui.measure(&text, "Delete data ?") / 2.0, y + base);
        y += lh + 16.0 + 6.0;
        let yes = ui.button([mid - 203.0, y, 190.0, 54.0], 1, "Yes", 22.0, true);
        let no = ui.button([mid + 13.0, y, 190.0, 54.0], 4, "No", 22.0, true);
        ui.end_px(px);
        if yes {
            Some(true)
        } else if no {
            Some(false)
        } else {
            None
        }
    }
}

/// Ombre intérieure floue (box-shadow: inset 0 0 <2σ> couleur) : une bande dégradée sur chaque
/// bord ; aux coins, les deux bandes se superposent.
pub fn inset_shadow(ui: &mut Ui, [x, y, w, h]: Rect, sigma: f64, color: Color) {
    let depth = (3.0 * sigma).min(w / 2.0).min(h / 2.0);
    // part de l'extérieur (l'ombre) qui bave à la distance d du bord
    let stops: Vec<Stop> = (0..=6)
        .map(|i| {
            let t = f64::from(i) / 6.0;
            let a = 0.5 * erfc(t * depth / (sigma * std::f64::consts::SQRT_2));
            (t, [color[0], color[1], color[2], color[3] * a])
        })
        .collect();
    let rev: Vec<Stop> = stops.iter().rev().map(|&(t, c)| (1.0 - t, c)).collect();
    ui.grad.linear(&mut ui.out, [x, y, w, depth], &stops, true, 1.0);
    ui.grad.linear(&mut ui.out, [x, y + h - depth, w, depth], &rev, true, 1.0);
    ui.grad.linear(&mut ui.out, [x, y, depth, h], &stops, false, 1.0);
    ui.grad.linear(&mut ui.out, [x + w - depth, y, depth, h], &rev, false, 1.0);
}

/// Fonction d'erreur complémentaire (Abramowitz et Stegun 7.1.26, à 1,5e-7 près).
fn erfc(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let p = t * (0.254_829_592 + t * (-0.284_496_736 + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let e = p * (-x * x).exp();
    if x >= 0.0 {
        e
    } else {
        2.0 - e
    }
}

impl Screen for HeroScreen {
    fn requests(&self, _ctx: &GameCtx) -> Vec<UiRequest> {
        let mut v: Vec<UiRequest> = HEROES.iter().map(|h| UiRequest::new(&portrait(h.id))).collect();
        for h in &HEROES {
            for p in &h.powers {
                for path in skill_image(p.id).into_iter().flatten() {
                    if v.iter().all(|r| r.name != path) {
                        v.push(request(&path));
                    }
                }
            }
        }
        v
    }

    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        let (mid, bar) = ui.menu_screen("Hero", 520.0, 1340.0);
        // zone centrale : padding 40px 0 16px ; ses hauteurs en cqh
        let ch = mid[3] - 56.0;
        let top = mid[1] + 40.0;
        let d = clamp(150.0, 0.27 * ch, 210.0);
        let sw = 0.63 * ch;
        let total = d + 40.0 + 44.0 + sw + 44.0 + 760.0;
        let x = mid[0] + (mid[2] - total) / 2.0;
        let mut nav = None;
        if let Some(id) = self.picks(ui, x, top, ch, d) {
            self.select(ctx, id, Some(ui.time));
        }
        let show = [x + d + 40.0 + 44.0, top, sw, ch];
        self.showcase(ui, show);
        if !self.confirming && ui.clicked(show) {
            let id = self.shown;
            self.select(ctx, id, Some(ui.time));
        }
        self.sheet(ui, [show[0] + sw + 44.0, top, 760.0, ch], ch);

        // .buttons { padding: 0 30px } dans la poutre
        let bar = [bar[0] + 30.0, bar[1], bar[2] - 60.0, bar[3]];
        let b = Ui::space_between(bar, &[280.0, 280.0, 280.0], 54.0);
        let live = !self.confirming;
        if ui.button(b[0], 1, "Back", 22.0, true) && live {
            nav = Some(Nav::Cover);
        }
        if ui.button(b[1], 2, "Erase", 22.0, self.has_save) && live {
            self.confirming = true;
        }
        if ui.button(b[2], 3, "Start", 22.0, true) && live {
            nav = Some(self.start(ctx));
        }
        if self.confirming {
            match Self::confirm(ui) {
                Some(true) => self.erase(ctx),
                Some(false) => self.confirming = false,
                None => {}
            }
        }
        nav
    }

    fn key(&mut self, code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        if code == "Escape" {
            self.confirming = false;
        }
        None
    }

    fn dev(&mut self, arg: &str, ctx: &GameCtx) {
        // « hero:N » : affiche le héros N (sans charger sa sauvegarde) ; « confirm » : la fenêtre
        match arg {
            "confirm" => self.confirming = true,
            _ => {
                if let Some(id) = arg.strip_prefix("hero:").and_then(|n| n.parse::<i64>().ok()) {
                    self.shown = id;
                    self.hero = id;
                    self.has_save = Save::progress_of(id).is_some();
                    let _ = ctx;
                }
            }
        }
    }
}
