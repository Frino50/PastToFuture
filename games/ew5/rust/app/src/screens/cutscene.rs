//! Prologues et fins des héros, portage de `src/ui/cutscene/CutsceneScreen.vue` (CutScene.as) :
//! une page de texte à la fois, qui monte du bas dans une bande sur le fond de bois ; « Next »
//! passe à la page suivante (à la dernière, ferme), la croix ferme. Textes, place de chaque page
//! et hauteur de sa bande : `data/cutscenes.json`, repris des écrans d'origine. Scène d'origine
//! de 700 × 476 unités, à l'échelle de la fenêtre et centrée ; le bois couvre tout l'écran.

use std::collections::HashMap;

use serde::Deserialize;

use super::{GameCtx, Nav, Screen};
use crate::bricks::Ui;
use crate::fonts::{rgb, Face, TextStyle};
use crate::paint::Rect;
use crate::ui::UiRequest;

/// Une page : haut du texte (unités de la scène), bande où il apparaît (haut, hauteur), et ses
/// lignes (ligne de base depuis le haut du texte ; centrées, comme dans l'original).
#[derive(Deserialize, Clone, Debug)]
pub struct Page {
    y: f64,
    band: [f64; 2],
    lines: Vec<Line>,
}

#[derive(Deserialize, Clone, Debug)]
struct Line {
    y: f64,
    text: String,
}

/// Toutes les cinématiques, par nom (prologue-1..3, ending-1..3).
pub fn parse_cutscenes(json: &[u8]) -> Result<HashMap<String, Vec<Page>>, String> {
    serde_json::from_slice(json).map_err(|e| format!("cutscenes.json : {e}"))
}

const STAGE_W: f64 = 700.0;
const STAGE_H: f64 = 476.0;
/// Le texte part de y = 345 et monte à sa place en 16 images Flash.
const START_Y: f64 = 345.0;
const RISE_S: f64 = 16.0 / 22.0;
/// Boutons : boîte sur la scène.
const CLOSE: Rect = [648.05, 15.35, 36.55, 34.0];
const NEXT: Rect = [623.85, 423.65, 60.75, 28.75];
/// Les boutons SVG sont dessinés à 4 fois leur taille d'origine.
const BUTTON_RES: f64 = 4.0;

pub struct CutsceneScreen {
    pages: Vec<Page>,
    index: usize,
    /// début de la page affichée (temps de l'interface ; None : à prendre à la prochaine image)
    since: Option<f64>,
    then: Nav,
    leave: bool,
}

impl CutsceneScreen {
    pub fn new(pages: Vec<Page>, then: Nav) -> Self {
        let leave = pages.is_empty();
        Self {
            pages,
            index: 0,
            since: None,
            then,
            leave,
        }
    }

    fn next(&mut self) {
        if self.index + 1 >= self.pages.len() {
            self.leave = true;
        } else {
            self.index += 1;
            self.since = None;
        }
    }

    /// Bouton SVG de la scène, avec sa variante de survol ; renvoie le clic.
    fn button(ui: &mut Ui, name: &str, b: Rect, (sx, sy, s): (f64, f64, f64)) -> bool {
        let r = [sx + b[0] * s, sy + b[1] * s, b[2] * s, b[3] * s];
        let image = if ui.hovered(r) { format!("{name}-hover") } else { name.to_string() };
        ui.draw_named(&format!("buttons/{image}.svg"), r, [1.0; 4], 0);
        ui.clicked(r)
    }
}

impl Screen for CutsceneScreen {
    fn requests(&self, _ctx: &GameCtx) -> Vec<UiRequest> {
        let mut v = Vec::new();
        for (name, b) in [("close", CLOSE), ("next", NEXT)] {
            for n in [name.to_string(), format!("{name}-hover")] {
                let (w, h) = ((b[2] * BUTTON_RES).round() as u32, (b[3] * BUTTON_RES).round() as u32);
                v.push(UiRequest::svg(&format!("buttons/{n}.svg"), w, h));
            }
        }
        v
    }

    fn frame(&mut self, ui: &mut Ui, _ctx: &mut GameCtx) -> Option<Nav> {
        if self.leave {
            return Some(self.then.clone());
        }
        let (w, h) = (ui.w, ui.h);
        ui.fill([0.0, 0.0, w, h], [0.0, 0.0, 0.0, 1.0]);
        // bois : object-fit: cover
        if let Some(wood) = ui.image("wood").cloned() {
            let s = (w / wood.width).max(h / wood.height);
            let (dw, dh) = (wood.width * s, wood.height * s);
            crate::ui::draw_image_with(&mut ui.out, &wood, [(w - dw) / 2.0, (h - dh) / 2.0, dw, dh], [1.0; 4], 0);
        }
        let s = (w / STAGE_W).min(h / STAGE_H);
        let (sx, sy) = ((w - STAGE_W * s) / 2.0, (h - STAGE_H * s) / 2.0);
        let since = *self.since.get_or_insert(ui.time);
        if let Some(page) = self.pages.get(self.index) {
            // le texte monte de START_Y à sa place, sans dépasser de sa bande
            let f = ((ui.time - since) / RISE_S).min(1.0);
            let top = page.y + (START_Y - page.y) * (1.0 - f);
            let st = TextStyle::new(Face::Text, 17.0 * s, rgb(0xffcc00));
            let start = ui.out.len();
            for line in &page.lines {
                let tw = ui.measure(&st, &line.text);
                ui.label(&st, &line.text, sx + (STAGE_W / 2.0) * s - tw / 2.0, sy + (top + line.y) * s);
            }
            ui.clip_since(start, [sx, sy + page.band[0] * s, STAGE_W * s, page.band[1] * s]);
        }
        let stage = (sx, sy, s);
        if Self::button(ui, "close", CLOSE, stage) {
            return Some(self.then.clone());
        }
        if Self::button(ui, "next", NEXT, stage) {
            self.next();
        }
        None
    }

    fn key(&mut self, code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        match code {
            "Escape" => return Some(self.then.clone()),
            "Enter" | "NumpadEnter" | "Space" | "ArrowRight" => self.next(),
            _ => {}
        }
        None
    }

    fn dev(&mut self, arg: &str, _ctx: &GameCtx) {
        // « page:N » : la page N, texte déjà en place
        if let Some(n) = arg.strip_prefix("page:").and_then(|n| n.parse::<usize>().ok()) {
            self.index = n.min(self.pages.len().saturating_sub(1));
            self.since = Some(-RISE_S - 1.0);
        }
    }
}
