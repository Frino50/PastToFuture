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
            rest: rest_letters(book),
            book: book.clone(),
            time: 0.0,
            at: -1,
            shown: Vec::new(),
        }
    }
}

/// Lettres du mot posé (morceau, tx, échelle), dans l'ordre de l'animation : l'image où le plus
/// de lettres sont affichées (celle du milieu de ces images, quand le mot ne bouge plus).
fn rest_letters(book: &Flipbook) -> Vec<(usize, f64, f64)> {
    let letters = |shown: &[Vec<f64>]| -> Vec<(usize, f64, f64)> {
        shown
            .iter()
            .filter(|m| book.parts.get(m[0] as usize).is_some_and(|p| p.text.is_some()))
            .map(|m| (m[0] as usize, m[5], m[1]))
            .collect()
    };
    let mut shown: &[Vec<f64>] = &[];
    let mut frames = Vec::new();
    for fr in book.frames.iter() {
        if let Some(f) = fr {
            shown = f;
        }
        frames.push(letters(shown));
    }
    let most = frames.iter().map(Vec::len).max().unwrap_or(0);
    let full: Vec<_> = frames.into_iter().filter(|l| l.len() == most).collect();
    full.get(full.len() / 2).cloned().unwrap_or_default()
}

/// Style d'une lettre de l'animation.
fn letter_style(part: &Part) -> TextStyle {
    let face = if part.weight.unwrap_or(400.0) >= 600.0 {
        Face::Title
    } else {
        Face::Text
    };
    TextStyle::new(face, part.size, css_color(part.color.as_deref().unwrap_or("#ffffff")))
}

/// Une animation en cours.
pub struct Banner {
    kind: &'static str,
    /// lettres du mot posé (voir `rest_letters`)
    rest: Vec<(usize, f64, f64)>,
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

    /// Décalage en x de chaque lettre du mot posé (même ordre que `rest`). Les places d'origine
    /// suivent les largeurs de la police du Flash : avec la nôtre, la grande initiale et les
    /// « ! » restaient écartés du mot. Les lettres sont remises côte à côte avec nos largeurs
    /// (initiale resserrée, une espace avant les « ! »), le mot gardant son centre.
    fn letter_shifts(&self, ui: &Ui) -> Vec<f64> {
        let parts = &self.book.parts;
        let text = |i: usize| parts[self.rest[i].0].text.as_deref().unwrap_or("");
        let width = |i: usize, t: &str| ui.measure(&letter_style(&parts[self.rest[i].0]), t) * self.rest[i].2;
        let mut order: Vec<usize> = (0..self.rest.len()).collect();
        order.sort_by(|&a, &b| self.rest[a].1.total_cmp(&self.rest[b].1));
        let (Some(&first), Some(&last)) = (order.first(), order.last()) else {
            return Vec::new();
        };
        let mut x = vec![0.0; self.rest.len()];
        let size = |i: usize| parts[self.rest[i].0].size * self.rest[i].2;
        for w in order.windows(2) {
            let (prev, cur) = (w[0], w[1]);
            let gap = if text(cur) == "!" && text(prev) != "!" {
                width(cur, " ")
            } else if size(prev) > size(cur) {
                // la grande initiale (« V ») s'approche du reste du mot
                -0.15 * size(prev)
            } else {
                0.0
            };
            x[cur] = x[prev] + width(prev, text(prev)) + gap;
        }
        let span = x[last] + width(last, text(last));
        let center = (self.rest[first].1 + self.rest[last].1 + width(last, text(last))) / 2.0;
        (0..self.rest.len()).map(|i| x[i] + center - span / 2.0 - self.rest[i].1).collect()
    }

    /// Dessine l'image en cours, centrée dans la fenêtre (scène 700 × 476, « meet »).
    pub fn draw(&self, ui: &mut Ui) {
        let b = &self.book;
        let s = (ui.w / b.width).min(ui.h / b.height);
        let (ox, oy) = ((ui.w - b.width * s) / 2.0, (ui.h - b.height * s) / 2.0);
        let shifts = self.letter_shifts(ui);
        // n-ième apparition de chaque lettre dans l'image (les trois « ! » sont le même morceau)
        let mut seen: Vec<usize> = Vec::new();
        for m in &self.shown {
            let Some(part) = b.parts.get(m[0] as usize) else { continue };
            if let Some(img) = &part.img {
                let mm = [m[1] * s, m[2] * s, m[3] * s, m[4] * s, m[5] * s + ox, m[6] * s + oy];
                if let Some(im) = ui.images.get(&format!("battle/{}/{img}", self.kind)) {
                    push_matrix(&mut ui.out, im, [part.x, part.y, part.w, part.h], mm);
                }
            } else if let Some(text) = &part.text {
                let n = seen.iter().filter(|&&p| p == m[0] as usize).count();
                seen.push(m[0] as usize);
                let dx = self
                    .rest
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.0 == m[0] as usize)
                    .nth(n)
                    .map_or(0.0, |(i, _)| shifts[i]);
                // matrice du morceau, puis celle de la scène
                let mm = [m[1] * s, m[2] * s, m[3] * s, m[4] * s, (m[5] + dx) * s + ox, m[6] * s + oy];
                let k = ui.k;
                ui.text.draw_matrix(&mut ui.out, &letter_style(part), text, part.x, part.y, mm, k);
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
