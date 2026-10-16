//! Écran titre, portage de `src/ui/cover/` (CoverScreen.vue, coverEmbers.ts).
//!
//! L'illustration élargie remplit l'écran (cadrée en haut), avec un bouton Play sobre (même
//! plaque que le choix de l'illustration) à la place de celui d'origine sur la scène 700 × 476. Effets de la version HD : braises qui
//! montent des flammes du démon, lueurs bleu-blanc qui tombent côté ange (les plus grosses avec
//! un éclat en croix), lueur du foyer et œil du démon qui pulsent. Au clic sur Play : zoom et
//! fondu au noir, puis le choix du héros. Deux illustrations au choix (bouton en bas à droite,
//! choix gardé) : l'originale élargie et une version repeinte.
//! L'air qui tremble et les cheveux de l'ange qui ondulent (coverWarp.ts) ne sont pas repris.

use std::f64::consts::PI;

use super::{GameCtx, Nav, Screen};
use crate::bricks::Ui;
use crate::fonts::{Face, TextStyle};
use crate::paint::{cubic_bezier, ease_in, Rect, Stop};
use crate::storage;
use crate::ui::UiRequest;

/// Taille de l'illustration élargie (px).
const IMG_W: f64 = 4387.0;
const IMG_H: f64 = 1880.0;
/// Scène d'origine.
const STAGE_W: f64 = 700.0;
const STAGE_H: f64 = 476.0;
/// Bouton Play : centre sur la scène d'origine, taille du texte et marges (unités de la scène).
const PLAY_CENTER: (f64, f64) = (350.0, 398.0);
const PLAY_SIZE: f64 = 22.0;
const PLAY_PAD: (f64, f64) = (34.0, 9.0);
/// Choix de l'illustration, gardé sous cette clé.
const ART_KEY: &str = "ew5-cover-art";
/// Durée de la sortie (s).
const LEAVE_S: f64 = 0.8;

/// Un émetteur de particules (positions en fractions de l'image).
struct Emitter {
    /// zone de départ
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    /// dégradé de hauteur de gauche à droite : haut de la zone et part de la durée de vie au
    /// bord gauche (y0 et 1 au bord droit)
    slope: Option<(f64, f64)>,
    /// particules par seconde, nombre maximal
    rate: f64,
    max: usize,
    /// vitesse de départ (fractions par seconde) : moyenne et écart
    vx: f64,
    vy: f64,
    spread: f64,
    /// ondulation latérale
    sway: f64,
    /// durée de vie (s) et taille (px de l'image) : minimum et étendue
    life: (f64, f64),
    size: (f64, f64),
    /// dégradé du sprite : centre, milieu (à 30 %), bord
    colors: [[f64; 4]; 3],
    /// part des particules avec un éclat en croix
    flare: f64,
}

/// Braises des flammes du démon, à partir du milieu de l'épée ; près de l'épée elles naissent
/// bas et vivent peu, à droite elles montent haut.
const EMBERS: Emitter = Emitter {
    x0: 0.7,
    x1: 0.98,
    y0: 0.45,
    y1: 1.02,
    slope: Some((0.85, 0.45)),
    rate: 110.0,
    max: 360,
    vx: -0.004,
    vy: -0.035,
    spread: 0.02,
    sway: 0.008,
    life: (2.4, 3.0),
    size: (3.0, 10.0),
    colors: [
        [1.0, 245.0 / 255.0, 200.0 / 255.0, 1.0],
        [1.0, 150.0 / 255.0, 40.0 / 255.0, 0.8],
        [1.0, 40.0 / 255.0, 0.0, 0.0],
    ],
    flare: 0.0,
};

/// Lueurs côté ange : nées en haut de l'aile, elles tombent très lentement sur toute sa hauteur.
const SPARKLES: Emitter = Emitter {
    x0: 0.0,
    x1: 0.3,
    y0: -0.05,
    y1: 0.04,
    slope: None,
    rate: 12.0,
    max: 260,
    vx: 0.004,
    vy: 0.04,
    spread: 0.006,
    sway: 0.003,
    life: (12.0, 8.0),
    size: (3.0, 11.0),
    colors: [
        [1.0, 1.0, 1.0, 1.0],
        [170.0 / 255.0, 215.0 / 255.0, 1.0, 0.75],
        [80.0 / 255.0, 150.0 / 255.0, 1.0, 0.0],
    ],
    flare: 0.22,
};

/// Lueur pulsante sur le foyer du démon (centre et rayon en fractions de l'image).
const GLOW: (f64, f64, f64) = (0.85, 0.68, 0.15);
/// Œil du démon : centre (fractions) et rayon du halo (px de l'image).
const EYE: (f64, f64, f64) = (0.6108, 0.353, 70.0);

#[derive(Clone, Copy, Default)]
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    age: f64,
    life: f64,
    size: f64,
    bright: f64,
    phase: f64,
    flare: bool,
}

/// Petit générateur pseudo-aléatoire (xorshift) : 0..1.
struct Rng(u64);

impl Rng {
    fn next_f64(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

struct System {
    e: &'static Emitter,
    parts: Vec<Particle>,
    acc: f64,
}

impl System {
    fn new(e: &'static Emitter) -> Self {
        Self {
            e,
            parts: Vec::with_capacity(e.max),
            acc: 0.0,
        }
    }

    fn spawn(&mut self, rng: &mut Rng) {
        let e = self.e;
        if self.parts.len() >= e.max {
            return;
        }
        let u = rng.next_f64();
        let top = e.slope.map_or(e.y0, |(y0, _)| y0 + (e.y0 - y0) * u);
        let size = e.size.0 + rng.next_f64() * rng.next_f64() * e.size.1;
        let mut p = Particle {
            x: e.x0 + (e.x1 - e.x0) * u,
            y: top + (e.y1 - top) * rng.next_f64(),
            vx: e.vx + (rng.next_f64() - 0.5) * e.spread,
            vy: e.vy * (0.6 + rng.next_f64() * 0.8),
            age: 0.0,
            life: (e.life.0 + rng.next_f64() * e.life.1) * e.slope.map_or(1.0, |(_, l)| l + (1.0 - l) * u),
            size,
            bright: rng.next_f64(),
            phase: rng.next_f64() * PI * 2.0,
            flare: false,
        };
        p.flare = rng.next_f64() < e.flare && size > e.size.0 + e.size.1 * 0.25;
        self.parts.push(p);
    }

    /// L'écran rempli dès le départ.
    fn prefill(&mut self, rng: &mut Rng) {
        let e = self.e;
        let n = (e.rate * (e.life.0 + e.life.1 / 2.0) * 0.8).round() as usize;
        for _ in 0..n {
            self.spawn(rng);
        }
        for p in &mut self.parts {
            p.age = rng.next_f64() * p.life;
            p.x += p.vx * p.age;
            p.y += p.vy * p.age;
        }
    }

    fn update(&mut self, dt: f64, rng: &mut Rng) {
        self.acc += dt * self.e.rate;
        while self.acc >= 1.0 {
            self.spawn(rng);
            self.acc -= 1.0;
        }
        let sway = self.e.sway;
        self.parts.retain_mut(|p| {
            p.age += dt;
            if p.age >= p.life {
                return false;
            }
            p.x += (p.vx + (p.age * 2.3 + p.phase).sin() * sway) * dt;
            p.y += p.vy * dt;
            true
        });
    }

    /// `t` : temps (ms) ; `k` : unités par px de l'image ; `grow` : grossissement des sprites.
    fn draw(&self, ui: &mut Ui, t: f64, (ox, k): (f64, f64), grow: f64) {
        let c = self.e.colors;
        let stops: [Stop; 3] = [(0.0, c[0]), (0.3, c[1]), (1.0, c[2])];
        let clear = [180.0 / 255.0, 220.0 / 255.0, 1.0, 0.0];
        let flare: [Stop; 3] = [(0.0, clear), (0.5, [235.0 / 255.0, 245.0 / 255.0, 1.0, 0.9]), (1.0, clear)];
        for p in &self.parts {
            let f = p.age / p.life;
            // apparition rapide, extinction lente, scintillement propre à chaque particule
            let fade = (f * 6.0).min(1.0) * (1.0 - f) * (1.0 - f);
            let twinkle = 0.65 + 0.35 * (t / 90.0 + p.phase * 5.0).sin();
            let a = (fade * twinkle * (0.7 + 0.6 * p.bright)).min(1.0);
            let (x, y) = (ox + p.x * IMG_W * k, p.y * IMG_H * k);
            let r = p.size * (1.0 - 0.4 * f) * grow;
            ui.grad
                .sprite(&mut ui.out, [x - r, y - r, 2.0 * r, 2.0 * r], &stops, [1.0, 1.0, 1.0, a]);
            if p.flare {
                // éclat en croix qui palpite lentement : deux barres de 4/128 de son côté
                let fr = r * (2.5 + 1.5 * (t / 400.0 + p.phase).sin());
                let (side, bar) = (2.0 * fr, 2.0 * fr * 4.0 / 128.0);
                let mid = 2.0 * fr * 62.0 / 128.0;
                ui.grad
                    .linear(&mut ui.out, [x - fr, y - fr + mid, side, bar], &flare, false, a * 0.8);
                ui.grad
                    .linear(&mut ui.out, [x - fr + mid, y - fr, bar, side], &flare, true, a * 0.8);
            }
        }
    }
}

pub struct CoverScreen {
    painted: bool,
    systems: [System; 2],
    rng: Rng,
    /// survol de Play (0..1, fondu de 0,25 s)
    hover: f64,
    /// début de la sortie (temps de l'interface)
    leaving: Option<f64>,
    /// Play demandé au clavier
    key_play: bool,
}

impl CoverScreen {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng(seed | 1);
        let mut systems = [System::new(&EMBERS), System::new(&SPARKLES)];
        for s in &mut systems {
            s.prefill(&mut rng);
        }
        Self {
            painted: storage::read(ART_KEY).is_some_and(|v| v.trim() == "painted"),
            systems,
            rng,
            hover: 0.0,
            leaving: None,
            key_play: false,
        }
    }

    fn art(&self) -> &'static str {
        if self.painted {
            "title-screen-painted"
        } else {
            "title-screen"
        }
    }

    /// Lueur du foyer et œil du démon (dégradés radiaux qui pulsent).
    fn glows(ui: &mut Ui, t: f64, (ox, k): (f64, f64)) {
        // foyer : pulsation lente et irrégulière (somme de deux sinus)
        let pulse = 0.55 + 0.25 * (t / 700.0).sin() + 0.2 * (t / 263.0 + 1.3).sin();
        let (gx, gy, gr) = (ox + GLOW.0 * IMG_W * k, GLOW.1 * IMG_H * k, GLOW.2 * IMG_W * k);
        let stops = [
            (0.0, [1.0, 110.0 / 255.0, 20.0 / 255.0, 0.22]),
            (1.0, [1.0, 60.0 / 255.0, 0.0, 0.0]),
        ];
        ui.grad.sprite(
            &mut ui.out,
            [gx - gr, gy - gr, 2.0 * gr, 2.0 * gr],
            &stops,
            [1.0, 1.0, 1.0, pulse.max(0.0)],
        );
        // œil : rougeoiement lent (période ~3,5 s), cœur jaune et halo rouge ; le dégradé change
        // avec la pulsation : mélange des deux extrêmes
        let eye = 0.5 + 0.5 * (t / 560.0).sin();
        let (ex, ey, er) = (ox + EYE.0 * IMG_W * k, EYE.1 * IMG_H * k, EYE.2 * k * (1.0 + 0.25 * eye));
        let r = [ex - er, ey - er, 2.0 * er, 2.0 * er];
        let at = |e: f64| -> [Stop; 3] {
            [
                (0.0, [1.0, 230.0 / 255.0, 140.0 / 255.0, 0.35 + 0.45 * e]),
                (0.25, [1.0, 90.0 / 255.0, 20.0 / 255.0, 0.25 + 0.35 * e]),
                (1.0, [1.0, 0.0, 0.0, 0.0]),
            ]
        };
        ui.grad.sprite(&mut ui.out, r, &at(0.0), [1.0, 1.0, 1.0, 1.0 - eye]);
        ui.grad.sprite(&mut ui.out, r, &at(1.0), [1.0, 1.0, 1.0, eye]);
    }

    /// Bouton du choix de l'illustration, en bas à droite (tailles en px CSS) ; renvoie le clic.
    fn art_switch(&self, ui: &mut Ui, alpha: f64) -> bool {
        let css = ui.css();
        let label = if self.painted { "Original artwork" } else { "Painted artwork" };
        let st = TextStyle::new(Face::Text, 13.0 * css, CREAM).spacing(0.78 * css);
        let (w, h, base) = plaque_size(ui, &st, label, (13.0, 7.0), css);
        let r = [ui.w - 16.0 * css - w, ui.h - 14.0 * css - h, w, h];
        let hover = alpha >= 1.0 && ui.hovered(r);
        let start = ui.out.len();
        draw_plaque(ui, r, &st, label, (13.0, 7.0), base, css, if hover { 1.0 } else { 0.0 });
        ui.fade_since(start, alpha);
        alpha >= 1.0 && ui.clicked(r)
    }
}

/// Texte des plaques au repos et au survol.
const CREAM: [f64; 4] = [242.0 / 255.0, 226.0 / 255.0, 180.0 / 255.0, 0.75];
const CREAM_HOT: [f64; 4] = [1.0, 243.0 / 255.0, 207.0 / 255.0, 1.0];

/// Taille d'une plaque pour ce texte (largeur, hauteur, ligne de base depuis son haut), avec ses
/// marges `pad` ; `s` : px par unité de la plaque.
fn plaque_size(ui: &Ui, st: &TextStyle, label: &str, pad: (f64, f64), s: f64) -> (f64, f64, f64) {
    let (lh, base) = ui.text.line_box(st.face, st.size, None);
    (ui.measure(st, label) + 2.0 * pad.0 * s, lh + 2.0 * pad.1 * s, base)
}

/// Plaque sobre des boutons de l'accueil : cadre doré fin, fond sombre translucide, texte crème à
/// ombre portée ; `hover` (0..1) l'éclaire.
#[allow(clippy::too_many_arguments)]
fn draw_plaque(ui: &mut Ui, r: Rect, st: &TextStyle, label: &str, pad: (f64, f64), base: f64, s: f64, hover: f64) {
    let [x, y, w, h] = r;
    let mix = |a: f64, b: f64| a + (b - a) * hover;
    let gold = [242.0 / 255.0, 207.0 / 255.0, 122.0 / 255.0, mix(0.3, 0.8)];
    for side in [
        [x, y, w, s],
        [x, y + h - s, w, s],
        [x, y + s, s, h - 2.0 * s],
        [x + w - s, y + s, s, h - 2.0 * s],
    ] {
        ui.fill(side, gold);
    }
    ui.fill(
        [x + s, y + s, w - 2.0 * s, h - 2.0 * s],
        [8.0 / 255.0, 6.0 / 255.0, 4.0 / 255.0, mix(0.45, 0.7)],
    );
    let color = [0, 1, 2, 3].map(|c| mix(st.color[c], CREAM_HOT[c]));
    let st = TextStyle { color, ..st.clone() }.shadow(0.0, s, 2.0 * s, [0.0, 0.0, 0.0, 1.0]);
    ui.label(&st, label, x + pad.0 * s, y + pad.1 * s + base);
}

impl Screen for CoverScreen {
    fn requests(&self, _ctx: &GameCtx) -> Vec<UiRequest> {
        vec![
            UiRequest::new("backgrounds/title-screen.ktx2").named("title-screen"),
            UiRequest::new("backgrounds/title-screen-painted.ktx2").named("title-screen-painted"),
        ]
    }

    fn frame(&mut self, ui: &mut Ui, _ctx: &mut GameCtx) -> Option<Nav> {
        let (w, h) = (ui.w, ui.h);
        let t = ui.time * 1000.0;
        let dt = ui.dt.min(0.05);
        if std::mem::take(&mut self.key_play) && self.leaving.is_none() {
            self.leaving = Some(ui.time);
        }
        let left = self.leaving.map_or(0.0, |s| ((ui.time - s) / LEAVE_S).min(1.0));
        ui.fill([0.0, 0.0, w, h], [0.0, 0.0, 0.0, 1.0]);

        // illustration et effets : object-fit: cover, calée en haut ; zooment à la sortie
        let scene = ui.out.len();
        let k = (w / IMG_W).max(h / IMG_H);
        let ox = (w - IMG_W * k) / 2.0;
        ui.draw_named(self.art(), [ox, 0.0, IMG_W * k, IMG_H * k], [1.0; 4], 0);
        Self::glows(ui, t, (ox, k));
        // en px du canevas : r = taille × max(1, 2,2 k') où k' = px du canevas par px de l'image
        let dpr = ui.dpr.min(2.0);
        let canvas_per_unit = ui.k / ui.dpr * dpr;
        let grow = (k * canvas_per_unit * 2.2).max(1.0) / canvas_per_unit;
        for s in &mut self.systems {
            s.update(dt, &mut self.rng);
        }
        for s in &self.systems {
            s.draw(ui, t, (ox, k), grow);
        }
        if left > 0.0 {
            // transform: scale(1.18), cubic-bezier(0.55, 0, 0.75, 0.2), autour de (50 %, 45 %)
            let z = 1.0 + 0.18 * cubic_bezier(0.55, 0.0, 0.75, 0.2, left);
            ui.scale_since(scene, (w * 0.5, h * 0.45), z);
        }

        // scène d'origine : bouton Play
        let u = (h / STAGE_H).min(w / STAGE_W);
        let (sx, sy) = ((w - STAGE_W * u) / 2.0, (h - STAGE_H * u) / 2.0);
        // espacement des lettres : 0,2 em, sans celui qui suit la dernière lettre
        let st = TextStyle::new(Face::Text, PLAY_SIZE * u, CREAM).spacing(0.2 * PLAY_SIZE * u);
        let (pw, ph, base) = plaque_size(ui, &st, "PLAY", PLAY_PAD, u);
        let pw = pw - st.spacing;
        let (cx, cy) = (sx + PLAY_CENTER.0 * u, sy + PLAY_CENTER.1 * u);
        let mut r = [cx - pw / 2.0, cy - ph / 2.0, pw, ph];
        let active = self.leaving.is_none();
        let hovered = active && ui.hovered(r);
        let step = dt / 0.25;
        self.hover = (self.hover + if hovered { step } else { -step }).clamp(0.0, 1.0);
        if hovered && ui.input.down {
            r[1] += ui.css();
        }
        let stage = ui.out.len();
        draw_plaque(ui, r, &st, "PLAY", PLAY_PAD, base, u, crate::paint::ease(self.hover));
        let mut play = active && ui.clicked(r);
        // .stage { transition: opacity 0.35s ease-in }
        let fade = 1.0 - ease_in(self.leaving.map_or(0.0, |s| ((ui.time - s) / 0.35).min(1.0)));
        ui.fade_since(stage, fade);

        let switch_alpha = 1.0 - crate::paint::ease(self.leaving.map_or(0.0, |s| ((ui.time - s) / 0.35).min(1.0)));
        if self.art_switch(ui, switch_alpha) {
            self.painted = !self.painted;
            storage::write(ART_KEY, if self.painted { "painted" } else { "original" });
            play = false;
        }
        if play {
            self.leaving = Some(ui.time);
        }
        // fondu au noir (0,8 s, ease-in)
        if left > 0.0 {
            ui.fill([0.0, 0.0, w, h], [0.0, 0.0, 0.0, ease_in(left)]);
        }
        (left >= 1.0).then_some(Nav::HeroSelect)
    }

    fn key(&mut self, code: &str, _ctx: &mut GameCtx) -> Option<Nav> {
        // Entrée ou Espace : Play (le bouton a le focus au clavier dans la version web)
        if matches!(code, "Enter" | "NumpadEnter" | "Space") {
            self.key_play = true;
        }
        None
    }

    fn dev(&mut self, arg: &str, _ctx: &GameCtx) {
        match arg {
            "painted" => self.painted = true,
            "original" => self.painted = false,
            _ => {}
        }
    }
}
