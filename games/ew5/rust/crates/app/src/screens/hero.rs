//! Choix du héros (cover_hero_select_mc, CoverHeroSelect.as), en « héros en vedette » : à gauche les héros en médaillons ronds
//! (les trois d'origine, puis en deuxième colonne les trois venus d'Epic War 4),
//! au centre le grand portrait du héros affiché, à droite sa fiche (faction, nom, description,
//! sort et construction, progression), puis Back, Erase et Start.
//!
//! Règles d'origine : chaque héros a son emplacement de sauvegarde ; cliquer un héros le choisit
//! et charge son emplacement ; Erase n'est actif que s'il a une sauvegarde (après confirmation) ;
//! une nouvelle partie reçoit ses deux unités de départ. Le premier héros est choisi dès
//! l'arrivée (l'original n'en choisit aucun) ; la partie commence sur la carte, sans le prologue
//! de l'original.

use super::{GameCtx, Nav, Screen};
use crate::bricks::{ink, Gauge, GearStyle, Heading, Layers, Ring, RuleKind, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::gpu::ELLIPSE;
use crate::menu_data::{hero_theme, request, skill_image, tall_portrait_of};
use crate::paint::{ease, Rect};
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

/// Les héros : nom et description de l'écran d'origine (les trois d'Epic War 4 : leur nom dans
/// ce jeu), faction de la fiche d'unité, sort et construction cités par la description.
const HEROES: [Hero; 6] = [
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
    // héros venus d'Epic War 4 (Hero2Dwarf, Hero3Wizard, Hero4Unicorn)
    Hero {
        id: 4,
        ground: 0xb07a2a,
        focus: (0.5, 0.0),
        face: (170.0, -4.0, -80.0),
        faction: "Haven",
        name: "Popo the Epic Dwarf",
        desc: "A stubborn dwarf gunner who shells the enemy from afar with his spiked cannonballs. His Volcanic Burst spell and Fire Tower summoning will break the toughest enemy lines.",
        powers: [
            Power {
                id: 61,
                kind: "Spell",
                name: "Volcanic Burst",
                text: "Fire spell",
            },
            Power {
                id: 72,
                kind: "Summoning",
                name: "Fire Tower",
                text: "Build Fire Tower (Attack)",
            },
        ],
    },
    Hero {
        id: 5,
        ground: 0x3aa0c8,
        focus: (0.5, 0.0),
        face: (170.0, -51.0, -29.0),
        faction: "Haven",
        name: "Simon the Magician",
        desc: "An old magician riding a young dragon, who raises spikes of ice beneath his foes. His Ice Blast spell and Ice Tower summoning will freeze any assault in its tracks.",
        powers: [
            Power {
                id: 64,
                kind: "Spell",
                name: "Ice Blast",
                text: "Ice spell",
            },
            Power {
                id: 73,
                kind: "Summoning",
                name: "Ice Tower",
                text: "Build Ice Tower (Attack)",
            },
        ],
    },
    Hero {
        id: 6,
        ground: 0xd8c25a,
        focus: (0.5, 0.0),
        face: (190.0, -57.0, -2.0),
        faction: "Haven",
        name: "Cassandra the Queen",
        desc: "A queen on her white unicorn who strikes from afar with volleys of thunder arrows. Her Rain of Arrow spell and Thunder Tower summoning will cover your army from a distance.",
        powers: [
            Power {
                id: 60,
                kind: "Spell",
                name: "Rain of Arrow",
                text: "Shoot rain of arrows",
            },
            Power {
                id: 74,
                kind: "Summoning",
                name: "Thunder Tower",
                text: "Build Thunder Tower (Attack)",
            },
        ],
    },
];

/// Médaillons par colonne dans la colonne des héros.
const PICKS_PER_COLUMN: usize = 3;
/// Colonnes de médaillons.
const PICK_COLUMNS: usize = HEROES.len().div_ceil(PICKS_PER_COLUMN);
/// Écart entre deux colonnes de médaillons (px).
const PICK_COLUMN_GAP: f64 = 24.0;

/// Progression de l'emplacement de chaque héros, dans l'ordre de `HEROES`.
fn all_progress() -> Vec<Option<usize>> {
    HEROES.iter().map(|h| Save::progress_of(h.id)).collect()
}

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
    /// progression de chaque emplacement, dans l'ordre de `HEROES` (None : pas de sauvegarde)
    progress: Vec<Option<usize>>,
    confirming: bool,
}

impl HeroScreen {
    pub fn new(ctx: &mut GameCtx) -> Self {
        let mut s = Self {
            hero: 0,
            shown: 1,
            previous: None,
            has_save: false,
            progress: all_progress(),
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
        // thème musical du héros (SoundManager.playBgmHeroTheme1..3)
        ctx.audio.play_bgm(&hero_theme(id), true);
    }

    fn erase(&mut self, ctx: &mut GameCtx) {
        self.confirming = false;
        // le héros reste choisi, sans sauvegarde : Start commence une nouvelle partie
        ctx.save.erase(&ctx.data, self.hero);
        self.has_save = false;
        self.progress = all_progress();
    }

    fn start(&mut self, ctx: &mut GameCtx) -> Nav {
        if !self.has_save {
            ctx.save.equip_starting();
            ctx.save.write();
        }
        Nav::Map(0)
    }

    /// Les médaillons (colonnes de `PICKS_PER_COLUMN`, centrées en hauteur) ; renvoie le héros
    /// cliqué.
    fn picks(&self, ui: &mut Ui, x: f64, y: f64, h: f64, d: f64) -> Option<i64> {
        let gap = d * 0.2;
        let n = PICKS_PER_COLUMN as f64;
        let top = y + (h - n * d - (n - 1.0) * gap) / 2.0;
        let mut clicked = None;
        for (i, hero) in HEROES.iter().enumerate() {
            let (col, row) = ((i / PICKS_PER_COLUMN) as f64, (i % PICKS_PER_COLUMN) as f64);
            let r = [x + 20.0 + col * (d + PICK_COLUMN_GAP), top + row * (d + gap), d, d];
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
                None => ui.tag_colored(r[0] + d / 2.0, tag_top, 78.0, "New", 16.0, rgb(0xffe08a), 2.0),
                Some(p) => ui.tag(r[0] + d / 2.0, tag_top, 78.0, &format!("{p} %"), 16.0),
            }
            if !self.confirming && ui.clicked(r) {
                clicked = Some(hero.id);
            }
        }
        clicked
    }

    /// Grand portrait dans son cadre.
    fn showcase(&self, ui: &mut Ui, r: Rect) {
        ui.panel(r);
        let inner = [r[0] + 22.0, r[1] + 22.0, r[2] - 44.0, r[3] - 44.0];
        let fade = self.previous.map_or(1.0, |(_, t)| ease(((ui.time - t) / SWAP_S).min(1.0)));
        if let Some((old, _)) = self.previous.filter(|_| fade < 1.0) {
            Self::art(ui, old, inner, 1.0 - fade);
        }
        Self::art(ui, self.shown, inner, fade);
        ui.frame_shade(inner);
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
            let slot = [px, y + (powers_h - g) / 2.0, g, g];
            let images = skill_image(p.id).map(|v| v.to_vec()).unwrap_or_default();
            let layers = Layers {
                images: images.iter().map(String::as_str).collect(),
                cover: false,
            };
            // cerclé d'acier, sans engrenage
            ui.ring_frame(slot, &layers, &GearStyle::default());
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
        match HEROES.iter().position(|h| h.id == self.shown).and_then(|k| self.progress[k]) {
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
        let sw = 0.63 * ch;
        // médaillons : plus petits si leurs colonnes ne tiennent pas dans la largeur
        let cols = PICK_COLUMNS as f64;
        let room = (mid[2] - (40.0 + 44.0 + sw + 44.0 + 760.0) - (cols - 1.0) * PICK_COLUMN_GAP) / cols;
        let d = clamp(150.0, 0.27 * ch, 210.0).min(room).max(96.0);
        let picks_w = cols * d + (cols - 1.0) * PICK_COLUMN_GAP;
        let total = picks_w + 40.0 + 44.0 + sw + 44.0 + 760.0;
        let x = mid[0] + (mid[2] - total) / 2.0;
        let mut nav = None;
        if let Some(id) = self.picks(ui, x, top, ch, d) {
            self.select(ctx, id, Some(ui.time));
        }
        let show = [x + picks_w + 40.0 + 44.0, top, sw, ch];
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
