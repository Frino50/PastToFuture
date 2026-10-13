//! Animation de fin de bataille (clear_mc « Victory!!! », defeat_mc « Defeat!!! »), portage de
//! `src/ui/battle/BattleEndBanner.vue` : les lettres tombent une à une, une gerbe éclate, puis
//! le mot repart. Jouée une fois à 22 images/s, par-dessus la bataille.
//!
//! Chaque animation est un dossier `ui/battle/<victory|defeat>/` : `animation.json` et les
//! images des éclats (`effect-NN.svg`). Dans `animation.json`, repris de l'animation d'origine :
//! `parts` (une image : fichier et boîte ; ou une lettre : texte, police, graisse, taille,
//! couleur, ligne de base) et `frames` (pour chaque image, les morceaux affichés
//! [morceau, a, b, c, d, tx, ty], ou null si rien ne change). Scène d'origine de 700 × 476
//! unités, à l'échelle de la fenêtre et centrée.

use serde::Deserialize;

use crate::assets::Assets;
use crate::bricks::Ui;
use crate::fonts::{Face, TextStyle};
use crate::gpu::Instance;
use crate::ui::{UiImage, UiRequest};

/// Pixels par unité de la scène de l'animation, pour les éclats dessinés au chargement.
const EFFECT_RES: f64 = 2.0;

#[derive(Deserialize, Clone)]
struct Part {
    img: Option<String>,
    #[serde(default)]
    x: f64,
    #[serde(default)]
    y: f64,
    #[serde(default)]
    w: f64,
    #[serde(default)]
    h: f64,
    text: Option<String>,
    weight: Option<f64>,
    #[serde(default)]
    size: f64,
    color: Option<String>,
}

#[derive(Deserialize, Clone)]
struct Flipbook {
    fps: f64,
    width: f64,
    height: f64,
    parts: Vec<Part>,
    frames: Vec<Option<Vec<Vec<f64>>>>,
}

/// Les deux animations, chargées avec la bataille (on ne sait pas d'avance laquelle servira).
pub struct Banners {
    victory: Flipbook,
    defeat: Flipbook,
}

/// Couleur CSS `#rrggbb`.
fn css_color(c: &str) -> [f64; 4] {
    let v = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    crate::fonts::rgb(v)
}

impl Banners {
    pub async fn load(assets: &Assets) -> Result<Self, String> {
        Ok(Self {
            victory: assets.json("ui/battle/victory/animation.json").await?,
            defeat: assets.json("ui/battle/defeat/animation.json").await?,
        })
    }

    /// Images des éclats à charger avec l'interface.
    pub fn requests(&self) -> Vec<UiRequest> {
        let mut v = Vec::new();
        for (kind, book) in [("victory", &self.victory), ("defeat", &self.defeat)] {
            for p in &book.parts {
                if let Some(img) = &p.img {
                    let path = format!("battle/{kind}/{img}");
                    if v.iter().all(|r: &UiRequest| r.name != path) {
                        v.push(UiRequest::svg(
                            &path,
                            (p.w * EFFECT_RES).ceil() as u32,
                            (p.h * EFFECT_RES).ceil() as u32,
                        ));
                    }
                }
            }
        }
        v
    }

    /// L'animation de victoire ou de défaite, au départ.
    pub fn start(&self, win: bool) -> Banner {
        let (kind, book) = if win {
            ("victory", &self.victory)
        } else {
            ("defeat", &self.defeat)
        };
        Banner {
            kind,
            book: book.clone(),
            time: 0.0,
            at: -1,
            shown: Vec::new(),
        }
    }
}

/// Une animation en cours.
pub struct Banner {
    kind: &'static str,
    book: Flipbook,
    time: f64,
    /// dernière image appliquée
    at: isize,
    shown: Vec<Vec<f64>>,
}

impl Banner {
    /// Avance de `dt` secondes (les images sans changement gardent les morceaux d'avant).
    pub fn update(&mut self, dt: f64) {
        self.time += dt;
        let last = self.book.frames.len() as isize - 1;
        let f = ((self.time * self.book.fps).floor() as isize).min(last);
        while self.at < f {
            self.at += 1;
            if let Some(fr) = &self.book.frames[self.at as usize] {
                self.shown = fr.clone();
            }
        }
    }

    /// Dessine l'image en cours, centrée dans la fenêtre (scène 700 × 476, « meet »).
    pub fn draw(&self, ui: &mut Ui) {
        let b = &self.book;
        let s = (ui.w / b.width).min(ui.h / b.height);
        let (ox, oy) = ((ui.w - b.width * s) / 2.0, (ui.h - b.height * s) / 2.0);
        for m in &self.shown {
            let Some(part) = b.parts.get(m[0] as usize) else { continue };
            // matrice du morceau, puis celle de la scène
            let mm = [m[1] * s, m[2] * s, m[3] * s, m[4] * s, m[5] * s + ox, m[6] * s + oy];
            if let Some(img) = &part.img {
                if let Some(im) = ui.images.get(&format!("battle/{}/{img}", self.kind)) {
                    push_matrix(&mut ui.out, im, [part.x, part.y, part.w, part.h], mm);
                }
            } else if let Some(text) = &part.text {
                let face = if part.weight.unwrap_or(400.0) >= 600.0 {
                    Face::Title
                } else {
                    Face::Text
                };
                let st = TextStyle::new(face, part.size, css_color(part.color.as_deref().unwrap_or("#ffffff")));
                let k = ui.k;
                ui.text.draw_matrix(&mut ui.out, &st, text, part.x, part.y, mm, k);
            }
        }
    }
}

/// Une image (une seule tuile) dans la boîte `r`, transformée par la matrice Flash `m`.
fn push_matrix(out: &mut Vec<Instance>, im: &UiImage, [x, y, w, h]: [f64; 4], m: [f64; 6]) {
    let Some(t) = im.tiles.first() else { return };
    let [a, b, c, d, tx, ty] = m;
    let p = crate::atlas::pack_region(t.uv, t.layer, [1.0; 4], [0.0; 3]);
    out.push(Instance {
        m: [
            (a * w) as f32,
            (b * w) as f32,
            (c * h) as f32,
            (d * h) as f32,
            (a * x + c * y + tx) as f32,
            (b * x + d * y + ty) as f32,
        ],
        uv0: p[0],
        uv1: p[1],
        mul: p[2],
        add: p[3],
    });
}
