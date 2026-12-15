//! Dessin de l'interface en unités de la scène (px de la scène 1920 × 824) : rectangles et disques
//! unis, à bord net ou flou (fonds, cadres, anneaux et ombres des `box-shadow` CSS), pièces
//! tournées, dégradés. Tout passe par les formes du shader (`gpu::SOLID`, `gpu::ELLIPSE`) : pas
//! d'image, sauf pour les dégradés, dessinés à la demande dans une petite zone réservée.
//!
//! `k` : pixels réels par unité. Les bords nets tombent sur des pixels entiers, comme ceux que
//! dessine le navigateur.

use std::collections::HashMap;

use crate::area::DynArea;
use crate::atlas::pack_region;
use crate::draw::push_quad;
use crate::gpu::{Instance, ELLIPSE, SOLID};

pub type Rect = [f64; 4];
pub type Color = [f64; 4];

/// Rectangle agrandi de `d` de chaque côté (rétréci si d < 0).
pub fn grow([x, y, w, h]: Rect, d: f64) -> Rect {
    [x - d, y - d, w + 2.0 * d, h + 2.0 * d]
}

/// Bords du rectangle sur des pixels entiers.
pub fn snap([x, y, w, h]: Rect, k: f64) -> Rect {
    let (x0, y0) = ((x * k).round() / k, (y * k).round() / k);
    let (x1, y1) = (((x + w) * k).round() / k, ((y + h) * k).round() / k);
    [x0, y0, x1 - x0, y1 - y0]
}

/// Couleur avec une autre opacité.
pub fn alpha([r, g, b, a]: Color, f: f64) -> Color {
    [r, g, b, a * f]
}

fn solid(color: Color, shape: u32, soft: [f64; 2]) -> [u32; 4] {
    pack_region([0.0; 4], shape, color, [soft[0], soft[1], 0.0])
}

/// Rectangle uni, bords nets.
pub fn fill(out: &mut Vec<Instance>, k: f64, r: Rect, color: Color) {
    let [x, y, w, h] = snap(r, k);
    push_quad(out, solid(color, SOLID, [0.0; 2]), x, y, w, h);
}

/// Ombre d'un rectangle, flou de rayon CSS `blur` (box-shadow, drop-shadow).
pub fn soft_rect(out: &mut Vec<Instance>, k: f64, r: Rect, blur: f64, color: Color) {
    if blur <= 0.0 {
        return fill(out, k, r, color);
    }
    let [x, y, w, h] = grow(r, blur);
    push_quad(out, solid(color, SOLID, [2.0 * blur / w, 2.0 * blur / h]), x, y, w, h);
}

/// Disque uni de centre (cx, cy), bord lissé sur un pixel.
pub fn disc(out: &mut Vec<Instance>, cx: f64, cy: f64, r: f64, color: Color) {
    push_quad(out, solid(color, SOLID | ELLIPSE, [0.0; 2]), cx - r, cy - r, 2.0 * r, 2.0 * r);
}

/// Disque flou : bord à mi-hauteur en r, étalé sur ± blur (box-shadow sur une case ronde).
pub fn soft_disc(out: &mut Vec<Instance>, cx: f64, cy: f64, r: f64, blur: f64, color: Color) {
    if blur <= 0.0 {
        return disc(out, cx, cy, r, color);
    }
    let outer = r + blur;
    push_quad(
        out,
        solid(color, SOLID | ELLIPSE, [2.0 * blur / outer, 0.0]),
        cx - outer,
        cy - outer,
        2.0 * outer,
        2.0 * outer,
    );
}

/// Trait plein de (x1, y1) à (x2, y2), d'épaisseur `w`.
pub fn line(out: &mut Vec<Instance>, (x1, y1): (f64, f64), (x2, y2): (f64, f64), w: f64, color: Color) {
    let len = (x2 - x1).hypot(y2 - y1);
    if len <= 0.0 {
        return;
    }
    let deg = (y2 - y1).atan2(x2 - x1).to_degrees();
    let (cx, cy) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
    push_rotated(out, solid(color, SOLID, [0.0; 2]), [cx - len / 2.0, cy - w / 2.0, len, w], deg);
}

/// Pièce tournée de `deg` degrés (sens horaire, écran) autour du centre du rectangle.
pub fn push_rotated(out: &mut Vec<Instance>, p: [u32; 4], [x, y, w, h]: Rect, deg: f64) {
    let (s, c) = deg.to_radians().sin_cos();
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let (ax, ay) = (w * c, w * s);
    let (bx, by) = (-h * s, h * c);
    out.push(Instance {
        m: [
            ax as f32,
            ay as f32,
            bx as f32,
            by as f32,
            (cx - (ax + bx) / 2.0) as f32,
            (cy - (ay + by) / 2.0) as f32,
        ],
        uv0: p[0],
        uv1: p[1],
        mul: p[2],
        add: p[3],
    });
}

/// Arrêt d'un dégradé : position (0..1) et couleur.
pub type Stop = (f64, Color);

/// Couleur d'un dégradé en t, interpolée en couleurs prémultipliées (comme CSS).
fn sample(stops: &[Stop], t: f64) -> Color {
    let pre = |c: Color| [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
    let first = stops[0];
    if t <= first.0 {
        return pre(first.1);
    }
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t <= t1 {
            let f = if t1 > t0 { (t - t0) / (t1 - t0) } else { 1.0 };
            let (a, b) = (pre(c0), pre(c1));
            return [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * f);
        }
    }
    pre(stops[stops.len() - 1].1)
}

fn to_px(c: Color) -> [u8; 4] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Pixels d'un dégradé radial de n × n : t = 1 sur le cercle inscrit.
fn radial_pixels(stops: &[Stop], n: u32) -> Vec<u8> {
    let half = f64::from(n) / 2.0;
    (0..n * n)
        .flat_map(|i| {
            let (px, py) = ((f64::from(i % n) + 0.5 - half) / half, (f64::from(i / n) + 0.5 - half) / half);
            to_px(sample(stops, (px * px + py * py).sqrt()))
        })
        .collect()
}

/// Longueur d'une bande de dégradé (px) et côté d'un dégradé radial.
const STRIP: u32 = 64;
const RADIAL: u32 = 128;
/// Épaisseur d'une bande : toute la largeur d'une place alignée, pour que ses niveaux de mipmap
/// (lus quand la bande est réduite à l'écran) gardent la couleur.
const THICK: u32 = 16;

/// Dégradés dessinés à la demande dans une zone réservée (`area.blank()` à ranger dans les
/// pages), puis étirés : la carte graphique interpole entre les pixels.
pub struct Gradients {
    pub area: DynArea,
    /// place de chaque dégradé déjà dessiné (x, y, w, h dans la zone)
    cache: HashMap<String, (u32, u32, u32, u32)>,
}

impl Default for Gradients {
    fn default() -> Self {
        Self {
            area: DynArea::new(512),
            cache: HashMap::new(),
        }
    }
}

impl Gradients {
    /// La zone, une fois l'atlas chargé ; les dégradés seront redessinés à la demande.
    pub fn attach(&mut self, im: &crate::atlas::AtlasImage, page: u32) {
        self.area.attach(im, page);
        self.cache.clear();
    }

    fn place(&mut self, key: String, w: u32, h: u32, pixels: impl FnOnce() -> Vec<u8>) -> Option<(u32, u32, u32, u32)> {
        if let Some(&p) = self.cache.get(&key) {
            return Some(p);
        }
        let (x, y) = match self.area.alloc(w, h) {
            Some(p) => p,
            None => {
                self.cache.clear();
                self.area.reset();
                self.area.alloc(w, h)?
            }
        };
        self.area.write(x, y, w, h, pixels());
        self.cache.insert(key, (x, y, w, h));
        Some((x, y, w, h))
    }

    /// Dégradé linéaire (linear-gradient) dans le rectangle : de gauche à droite, ou de haut en
    /// bas (`vertical`).
    pub fn linear(&mut self, out: &mut Vec<Instance>, r: Rect, stops: &[Stop], vertical: bool, alpha: f64) {
        let key = format!("l{vertical}{stops:?}");
        let n = STRIP;
        let strip = || {
            (0..n)
                .map(|i| to_px(sample(stops, (f64::from(i) + 0.5) / f64::from(n))))
                .collect::<Vec<_>>()
        };
        let t = THICK;
        let (w, h) = if vertical { (t, n) } else { (n, t) };
        let Some((x, y, ..)) = self.place(key, w, h, || {
            let line = strip();
            if vertical {
                line.iter().flat_map(|p| [*p; THICK as usize]).flatten().collect()
            } else {
                (0..THICK).flat_map(|_| line.iter().flatten().copied()).collect()
            }
        }) else {
            return;
        };
        // le milieu de la bande, des centres du premier au dernier pixel
        let (x, y, nf, half) = (f64::from(x), f64::from(y), f64::from(n), f64::from(THICK) / 2.0);
        let src = if vertical {
            [x + half, y + 0.5, 0.0, nf - 1.0]
        } else {
            [x + 0.5, y + half, nf - 1.0, 0.0]
        };
        if let Some(p) = self.area.region(src[0], src[1], src[2], src[3], [1.0, 1.0, 1.0, alpha], 0) {
            push_quad(out, p, r[0], r[1], r[2], r[3]);
        }
    }

    /// Dégradé radial en disque dans le carré `r` (t = 1 sur le cercle inscrit, dernière couleur
    /// au-delà), couleur multipliée `mul` : lueurs, particules.
    pub fn sprite(&mut self, out: &mut Vec<Instance>, r: Rect, stops: &[Stop], mul: Color) {
        let key = format!("r{stops:?}");
        let n = RADIAL;
        let Some((x, y, ..)) = self.place(key, n, n, || radial_pixels(stops, n)) else {
            return;
        };
        if let Some(p) = self.area.region(
            f64::from(x) + 0.5,
            f64::from(y) + 0.5,
            f64::from(n) - 1.0,
            f64::from(n) - 1.0,
            mul,
            0,
        ) {
            push_quad(out, p, r[0], r[1], r[2], r[3]);
        }
    }

    /// Dégradé radial en cercle de centre `c` et de rayon `radius` (t = 1 sur le cercle), dessiné
    /// dans le rectangle `r` seulement (qui doit tenir dans le carré du cercle), forme `shape`
    /// (`ELLIPSE` : découpé en disque).
    pub fn radial_in(&mut self, out: &mut Vec<Instance>, r: Rect, (cx, cy): (f64, f64), radius: f64, stops: &[Stop], shape: u32) {
        let key = format!("r{stops:?}");
        let n = RADIAL;
        let Some((x, y, ..)) = self.place(key, n, n, || radial_pixels(stops, n)) else {
            return;
        };
        let nf = f64::from(n);
        let to = |v: f64, c: f64| ((v - (c - radius)) / (2.0 * radius) * nf).clamp(0.5, nf - 0.5);
        let (u0, v0, u1, v1) = (to(r[0], cx), to(r[1], cy), to(r[0] + r[2], cx), to(r[1] + r[3], cy));
        if let Some(p) = self
            .area
            .region(f64::from(x) + u0, f64::from(y) + v0, u1 - u0, v1 - v0, [1.0; 4], shape)
        {
            push_quad(out, p, r[0], r[1], r[2], r[3]);
        }
    }

    /// Dégradé radial (radial-gradient en ellipse) de centre (cx, cy) et de rayons (rx, ry) : t
    /// = 1 sur l'ellipse ; la dernière couleur continue au-delà, jusqu'au bord du rectangle `clip`.
    pub fn radial(&mut self, out: &mut Vec<Instance>, center: (f64, f64), radii: (f64, f64), stops: &[Stop], clip: Rect) {
        let key = format!("r{stops:?}");
        let n = RADIAL;
        let Some((x, y, ..)) = self.place(key, n, n, || radial_pixels(stops, n)) else {
            return;
        };
        // l'image couvre l'ellipse ; les bords du rectangle hors de l'ellipse prennent la
        // couleur du coin de l'image (dernière couleur, étirée)
        let (cx, cy) = center;
        let (rx, ry) = radii;
        let [qx, qy, qw, qh] = clip;
        let nf = f64::from(n);
        // de l'écran aux px de l'image (bornés à ses pixels extrêmes)
        let to_img = |sx: f64, sy: f64| {
            let u = ((sx - cx) / rx * nf / 2.0 + nf / 2.0).clamp(0.5, nf - 0.5);
            let v = ((sy - cy) / ry * nf / 2.0 + nf / 2.0).clamp(0.5, nf - 0.5);
            (u, v)
        };
        // découpe en 3 × 3 : le centre suit l'ellipse, les bords répètent la couleur extrême
        let xs = [qx, (cx - rx).clamp(qx, qx + qw), (cx + rx).clamp(qx, qx + qw), qx + qw];
        let ys = [qy, (cy - ry).clamp(qy, qy + qh), (cy + ry).clamp(qy, qy + qh), qy + qh];
        for j in 0..3 {
            for i in 0..3 {
                let (x0, x1, y0, y1) = (xs[i], xs[i + 1], ys[j], ys[j + 1]);
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let (u0, v0) = to_img(x0, y0);
                let (u1, v1) = to_img(x1, y1);
                if let Some(p) = self
                    .area
                    .region(f64::from(x) + u0, f64::from(y) + v0, u1 - u0, v1 - v0, [1.0; 4], 0)
                {
                    push_quad(out, p, x0, y0, x1 - x0, y1 - y0);
                }
            }
        }
    }
}

/// Courbe de vitesse CSS `cubic-bezier(x1, y1, x2, y2)` en t (0..1).
pub fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, t: f64) -> f64 {
    // bouts exacts, comme en CSS : la dichotomie ne tombe jamais pile sur 0 ou 1, et
    // 1 - ease(0) < 1 rendrait inactif un bouton testé avec alpha >= 1
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let bez = |a: f64, b: f64, s: f64| 3.0 * a * s * (1.0 - s).powi(2) + 3.0 * b * s * s * (1.0 - s) + s.powi(3);
    // s tel que x(s) = t, par dichotomie (x croît avec s)
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if bez(x1, x2, mid) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bez(y1, y2, (lo + hi) / 2.0)
}

/// Courbes CSS nommées.
pub fn ease(t: f64) -> f64 {
    cubic_bezier(0.25, 0.1, 0.25, 1.0, t)
}
pub fn ease_in(t: f64) -> f64 {
    cubic_bezier(0.42, 0.0, 1.0, 1.0, t)
}
pub fn ease_out(t: f64) -> f64 {
    cubic_bezier(0.0, 0.0, 0.58, 1.0, t)
}

/// Ombre intérieure floue (box-shadow: inset 0 0 <2σ> couleur) : une bande dégradée sur chaque
/// bord ; aux coins, les deux bandes se superposent.
pub fn inset_shadow(g: &mut Gradients, out: &mut Vec<Instance>, [x, y, w, h]: Rect, sigma: f64, color: Color) {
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
    g.linear(out, [x, y, w, depth], &stops, true, 1.0);
    g.linear(out, [x, y + h - depth, w, depth], &rev, true, 1.0);
    g.linear(out, [x, y, depth, h], &stops, false, 1.0);
    g.linear(out, [x + w - depth, y, depth, h], &rev, false, 1.0);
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
