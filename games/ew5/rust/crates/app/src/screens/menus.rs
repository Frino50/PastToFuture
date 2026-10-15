//! Succès, options et crédits, portage de `src/ui/menus/` (AchievementScreen.vue,
//! OptionsScreen.vue, CreditsScreen.vue). Chacun s'ouvre depuis la barre de la carte et y revient
//! (carte du monde ou zone d'où il a été ouvert).

use super::{js_number, GameCtx, Nav, Screen};
use crate::bricks::{ink, GearLook, GearStyle, Ground, Layers, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::paint::{Rect, Stop};
use crate::save::ACHIEVEMENTS;
use crate::ui::UiRequest;

/// Bouton Back seul au milieu de la poutre (barre de 520).
fn back_button(ui: &mut Ui, bar: Rect) -> bool {
    let r = [bar[0] + (bar[2] - 280.0) / 2.0, bar[1] + (bar[3] - 54.0) / 2.0, 280.0, 54.0];
    ui.button(r, 4, "Back", 22.0, true)
}

/// Le panneau au centre de la zone centrale, de largeur `w`, sur toute sa hauteur.
fn center_panel(ui: &mut Ui, mid: Rect, w: f64) -> Rect {
    let r = [mid[0] + (mid[2] - w) / 2.0, mid[1], w, mid[3]];
    ui.panel(r);
    r
}

// --- Succès --------------------------------------------------------------------------------

/// Fonds des médailles : disque jaune (obtenue) ou noir, plus clair au centre.
const GOLD: [Stop; 4] = [
    (0.0, [1.0, 224.0 / 255.0, 74.0 / 255.0, 1.0]),
    (0.4, [1.0, 224.0 / 255.0, 74.0 / 255.0, 1.0]),
    (0.41, [224.0 / 255.0, 168.0 / 255.0, 15.0 / 255.0, 1.0]),
    (1.0, [224.0 / 255.0, 168.0 / 255.0, 15.0 / 255.0, 1.0]),
];
const DARK: [Stop; 4] = [
    (0.0, [28.0 / 255.0, 31.0 / 255.0, 34.0 / 255.0, 1.0]),
    (0.4, [28.0 / 255.0, 31.0 / 255.0, 34.0 / 255.0, 1.0]),
    (0.41, [11.0 / 255.0, 9.0 / 255.0, 8.0 / 255.0, 1.0]),
    (1.0, [11.0 / 255.0, 9.0 / 255.0, 8.0 / 255.0, 1.0]),
];

/// Illustration HD d'une médaille : `achievements/<rang>-<nom>.ktx2`.
fn medal_image(n: usize) -> String {
    let slug: String = ACHIEVEMENTS[n - 1]
        .0
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    format!("achievements/{n:02}-{slug}.ktx2")
}

/// Succès (WorldMapAchievement.as) : les dix médailles en deux rangées de cinq, cerclées
/// d'acier (sans engrenage) ; comme dans l'original, toute médaille se choisit, obtenue ou non, et la barre du
/// bas donne son nom, sa condition et sa récompense. Non obtenue : fond noir et cadenas.
pub struct AchievementScreen {
    back: u8,
    /// médaille choisie (1..10), 0 si aucune
    selected: usize,
}

impl AchievementScreen {
    pub fn new(back: u8) -> Self {
        Self { back, selected: 0 }
    }

    fn info(&self, ctx: &GameCtx) -> String {
        let Some(&(name, desc, reward)) = self.selected.checked_sub(1).and_then(|k| ACHIEVEMENTS.get(k)) else {
            return String::new();
        };
        // le succès n° 5 rappelle le nombre d'unités déjà tuées
        let kills = if self.selected == 5 {
            format!(" (kills {})", js_number(ctx.save.total_kill()))
        } else {
            String::new()
        };
        format!("{name} - {desc}{kills}. Reward : {}", reward.trim())
    }
}

impl Screen for AchievementScreen {
    fn requests(&self, _ctx: &GameCtx) -> Vec<UiRequest> {
        (1..=ACHIEVEMENTS.len()).map(|n| UiRequest::new(&medal_image(n))).collect()
    }

    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        let (mid, bar) = ui.menu_screen("Achievement", 620.0, 1340.0);
        let p = center_panel(ui, mid, 1340.0);
        // grille de 5 colonnes (padding 0 60px), rangées de 176 espacées de 40, centrées
        let (gx, gw) = (p[0] + 22.0 + 60.0, 1340.0 - 44.0 - 120.0);
        let col = gw / 5.0;
        let top = p[1] + 22.0 + (p[3] - 44.0 - 2.0 * 176.0 - 40.0) / 2.0;
        for n in 1..=ACHIEVEMENTS.len() {
            let (i, j) = ((n - 1) % 5, (n - 1) / 5);
            let r = [
                gx + col * i as f64 + (col - 176.0) / 2.0,
                top + j as f64 * (176.0 + 40.0),
                176.0,
                176.0,
            ];
            let got = ctx.save.achievement(n) > 0;
            let image = medal_image(n);
            let layers = Layers {
                images: if got { vec![image.as_str()] } else { Vec::new() },
                cover: false,
            };
            let style = GearStyle {
                look: if self.selected == n {
                    GearLook::Selected
                } else if got {
                    GearLook::Normal
                } else {
                    GearLook::Off
                },
                locked: !got,
                ground: Some(Ground::Radial(if got { &GOLD } else { &DARK }, (0.5, 0.35))),
                ..GearStyle::default()
            };
            ui.ring_frame(r, &layers, &style);
            if ui.clicked(r) {
                self.selected = n;
            }
        }
        // barre : texte de la médaille, Back à droite
        let info = self.info(ctx);
        let st = ink(TextStyle::new(Face::TextBold, 20.0, rgb(0xe6dcc4)));
        let lines = ui.text.wrap(&st, &info, bar[2] - 280.0 - 24.0);
        let (lh, base) = ui.text.line_box(Face::TextBold, 20.0, None);
        let mut y = bar[1] + (bar[3] - lh * lines.len() as f64) / 2.0;
        for line in &lines {
            ui.label(&st, line, bar[0], y + base);
            y += lh;
        }
        let r = [bar[0] + bar[2] - 280.0, bar[1] + (bar[3] - 54.0) / 2.0, 280.0, 54.0];
        ui.button(r, 4, "Back", 22.0, true).then_some(Nav::Map(self.back))
    }

    fn key(&mut self, code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        (code == "Escape").then_some(Nav::Map(self.back))
    }

    fn dev(&mut self, arg: &str, _ctx: &GameCtx) {
        if let Some(n) = arg.strip_prefix("medal:").and_then(|n| n.parse().ok()) {
            self.selected = n;
        }
    }
}

// --- Options -------------------------------------------------------------------------------

const VOLUME: [&str; 4] = ["Off", "Low", "Medium", "High"];
const SWITCH: [&str; 2] = ["Off", "On"];
const SPEED: [&str; 3] = ["× 1", "× 2", "× 3"];

/// Options (WorldMapOption.as) : les quatre réglages de l'original et la vitesse des batailles,
/// chaque valeur sur une plaque ; la valeur active a un halo doré. Back enregistre.
pub struct OptionsScreen {
    back: u8,
}

impl OptionsScreen {
    pub fn new(back: u8) -> Self {
        Self { back }
    }
}

impl Screen for OptionsScreen {
    fn requests(&self, _ctx: &GameCtx) -> Vec<UiRequest> {
        Vec::new()
    }

    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        let (mid, bar) = ui.menu_screen("Options", 520.0, 520.0);
        let p = center_panel(ui, mid, 1340.0);
        let s = &ctx.save;
        let rows: [(&str, &[&str], usize); 5] = [
            ("Sound BGM", &VOLUME, s.data.bgm_volume as usize),
            ("Sound FX", &VOLUME, s.data.se_volume as usize),
            ("Blood and Gore", &SWITCH, usize::from(s.show_blood())),
            ("Health Bar", &SWITCH, usize::from(s.show_health_bar())),
            ("Game Speed", &SPEED, usize::from(s.game_speed()) - 1),
        ];
        // lignes réparties (space-evenly) dans le panneau (padding 0 50px)
        let (x, w) = (p[0] + 22.0 + 50.0, p[2] - 44.0 - 100.0);
        let label = ink(TextStyle::new(Face::TextBold, 34.0, rgb(0xffffff)));
        let (lh, base) = ui.text.line_box(Face::TextBold, 34.0, None);
        let line_h = lh.max(58.0);
        let n = rows.len() as f64;
        let gap = (p[3] - 44.0 - n * line_h) / (n + 1.0);
        let mut picked = None;
        for (i, (name, choices, value)) in rows.iter().enumerate() {
            let y = p[1] + 22.0 + gap + i as f64 * (line_h + gap);
            ui.label(&label, name, x, y + (line_h - lh) / 2.0 + base);
            let cx = x + w - 820.0;
            for (j, c) in choices.iter().enumerate() {
                let r = [cx + j as f64 * 210.0, y + (line_h - 58.0) / 2.0, 190.0, 58.0];
                // teintes des boutons en diagonale : 1, 2, 3, 4, 1…
                if ui.choice_button(r, ((i + j) % 4 + 1) as u8, c, 23.0, *value == j) {
                    picked = Some((i, j));
                }
            }
        }
        if let Some((i, j)) = picked {
            let s = &mut ctx.save;
            match i {
                0 => s.data.bgm_volume = j as f64,
                1 => s.data.se_volume = j as f64,
                2 => s.set_show_blood(j > 0),
                3 => s.set_show_health_bar(j > 0),
                _ => s.set_game_speed(j as u8 + 1),
            }
        }
        if back_button(ui, bar) {
            ctx.save.write();
            return Some(Nav::Map(self.back));
        }
        None
    }

    fn key(&mut self, code: &str, ctx: &mut GameCtx) -> Option<Nav> {
        if code == "Escape" {
            ctx.save.write();
            return Some(Nav::Map(self.back));
        }
        None
    }
}

// --- Crédits -------------------------------------------------------------------------------

/// Textes de l'écran d'origine (formes 3351 et 3352), orthographe comprise.
const CREDITS: [&[(&str, &str)]; 2] = [
    &[
        ("Lead Projects", "Rudy Sudarto"),
        ("Programmer", "Ferry Sugiarto"),
        ("Concept Artist", "Juan Santoso"),
        ("Ilustrator", "Abbey Tejo"),
        ("Animator", "Agus Yunanto, Adam TNY, Ardi"),
    ],
    &[
        ("UI Artist", "Banu Andaru"),
        ("BG Artist", "Jotter Production"),
        ("Sound and Music", "Symphony of Specters"),
        ("Story", "Handy Yuspandi"),
    ],
];

/// Crédits (WorldMapCredit.as) : les neuf rôles du jeu d'origine sur deux colonnes, dans le
/// tableau noir ; rôle en gris clair, nom en blanc plus grand dessous.
pub struct CreditsScreen {
    back: u8,
}

impl CreditsScreen {
    pub fn new(back: u8) -> Self {
        Self { back }
    }
}

impl Screen for CreditsScreen {
    fn requests(&self, _ctx: &GameCtx) -> Vec<UiRequest> {
        Vec::new()
    }

    fn frame(&mut self, ui: &mut Ui, _ctx: &mut GameCtx) -> Option<Nav> {
        let (mid, bar) = ui.menu_screen("Credits", 520.0, 520.0);
        let p = center_panel(ui, mid, 1180.0);
        let b = [p[0] + 22.0 + 16.0, p[1] + 22.0 + 16.0, p[2] - 44.0 - 32.0, p[3] - 44.0 - 32.0];
        ui.board(b);
        let role = TextStyle::new(Face::TextBold, 18.0, rgb(0xa9afb4));
        let name = TextStyle::new(Face::TextBold, 24.0, rgb(0xffffff));
        let (rl, rb) = ui.text.line_box(Face::TextBold, 18.0, None);
        let (nl, nb) = ui.text.line_box(Face::TextBold, 24.0, None);
        let entry = rl + 4.0 + nl;
        let col_h = |n: usize| n as f64 * entry + (n as f64 - 1.0) * 26.0;
        let content = CREDITS.iter().map(|c| col_h(c.len())).fold(0.0, f64::max);
        let (cx, cw) = (b[0] + 40.0, (b[2] - 80.0) / 2.0);
        let top = b[1] + 20.0 + (b[3] - 40.0 - content) / 2.0;
        for (c, col) in CREDITS.iter().enumerate() {
            let mid = cx + cw * c as f64 + cw / 2.0;
            let mut y = top;
            for (r, n) in col.iter() {
                ui.label(&role, r, mid - ui.measure(&role, r) / 2.0, y + rb);
                ui.label(&name, n, mid - ui.measure(&name, n) / 2.0, y + rl + 4.0 + nb);
                y += entry + 26.0;
            }
        }
        back_button(ui, bar).then_some(Nav::Map(self.back))
    }

    fn key(&mut self, code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        (code == "Escape").then_some(Nav::Map(self.back))
    }
}
