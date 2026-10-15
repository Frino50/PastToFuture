//! Texte de l'interface : Cinzel (titres) et Libre Caslon Text (texte), polices variables `.ttf`.
//!
//! Chaque lettre est dessinée par `ab_glyph` à sa taille réelle à l'écran (en pixels de la
//! carte graphique), une seule fois, dans une zone réservée d'une page RGBA (`glyph_area`) ; le
//! texte est ensuite une suite de pièces du même appel de dessin que le reste, posées sur des
//! pixels entiers : net à toutes les tailles de fenêtre. Si la zone est pleine (beaucoup de
//! tailles différentes), elle est vidée et les lettres sont redessinées à la demande.
//!
//! La mise en page suit celle du navigateur (CSS) : approche et crénage de la police (tables
//! GPOS, par `rustybuzz`, le moteur de mise en forme des navigateurs porté en Rust),
//! `letter-spacing` après chaque lettre, `text-transform: uppercase`, ombres (`text-shadow`,
//! floues ou non), coupure des lignes aux espaces.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ab_glyph::{point, Font, FontVec, GlyphId, ScaleFont, VariableFont};

use crate::area::DynArea;
use crate::assets::Assets;
use crate::atlas::AtlasImage;
use crate::draw::push_quad;
use crate::gpu::{Instance, Renderer};
use crate::text::{em_scale, load_font};

pub const TITLE_FONT: &str = "ui/fonts/cinzel.ttf";
pub const TEXT_FONT: &str = "ui/fonts/libre-caslon-text.ttf";
/// Côté de la zone des lettres dans sa page RGBA.
pub const GLYPH_AREA: u32 = 1024;

/// Police et graisse.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    /// Cinzel 800 : titres, boutons, bannières
    Title,
    /// Libre Caslon Text 400
    Text,
    /// Libre Caslon Text 700
    TextBold,
}

/// Ombre portée (`text-shadow`) : décalage, flou (rayon CSS) et couleur, en unités de l'interface.
#[derive(Clone, Copy, Debug)]
pub struct Shadow {
    pub dx: f64,
    pub dy: f64,
    pub blur: f64,
    pub color: [f64; 4],
}

/// Style d'un texte, en unités de l'interface (px de la scène 1920 × 824).
#[derive(Clone, Debug)]
pub struct TextStyle {
    pub face: Face,
    pub size: f64,
    /// letter-spacing
    pub spacing: f64,
    /// text-transform: uppercase
    pub upper: bool,
    pub color: [f64; 4],
    pub shadows: Vec<Shadow>,
}

impl TextStyle {
    pub fn new(face: Face, size: f64, color: [f64; 4]) -> Self {
        Self {
            face,
            size,
            spacing: 0.0,
            upper: false,
            color,
            shadows: Vec::new(),
        }
    }
    pub fn spacing(mut self, px: f64) -> Self {
        self.spacing = px;
        self
    }
    pub fn upper(mut self) -> Self {
        self.upper = true;
        self
    }
    pub fn shadow(mut self, dx: f64, dy: f64, blur: f64, color: [f64; 4]) -> Self {
        self.shadows.push(Shadow { dx, dy, blur, color });
        self
    }
}

/// Couleur CSS `#rrggbb` → [r, g, b, 1].
pub fn rgb(hex: u32) -> [f64; 4] {
    [
        f64::from((hex >> 16) & 255) / 255.0,
        f64::from((hex >> 8) & 255) / 255.0,
        f64::from(hex & 255) / 255.0,
        1.0,
    ]
}

/// Place d'une lettre dessinée dans la zone : position (px de la zone), taille, et décalage
/// de son coin haut-gauche par rapport au point de départ sur la ligne de base.
#[derive(Clone, Copy)]
struct Slot {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    left: i32,
    top: i32,
}

/// Lettre à dessiner : police, glyphe, taille en 1/4 de pixel, flou en 1/4 de pixel.
type Key = (Face, GlyphId, u32, u32);

/// Lettre d'un texte mis en forme : glyphe, avance et décalage (unités).
#[derive(Clone, Copy)]
struct Placed {
    id: GlyphId,
    advance: f64,
    dx: f64,
    dy: f64,
}

/// Mise en forme déjà calculée : police, taille, espacement, majuscules, texte.
type ShapeKey = (Face, u64, u64, bool, String);

pub struct UiText {
    fonts: [FontVec; 3],
    /// fichiers des polices (Cinzel, Libre Caslon), pour la mise en forme
    bytes: [Vec<u8>; 2],
    shaped: RefCell<HashMap<ShapeKey, Rc<Vec<Placed>>>>,
    /// zone des lettres (une image vide rangée dans les pages, voir `area`)
    pub area: DynArea,
    cache: HashMap<Key, Option<Slot>>,
}

impl UiText {
    pub async fn load(assets: &Assets) -> Result<Self, String> {
        let title_bytes = assets.read(TITLE_FONT).await?;
        let title = load_font(&title_bytes)?;
        let text_bytes = assets.read(TEXT_FONT).await?;
        let (text, bold) = (load_font(&text_bytes)?, load_font(&text_bytes)?);
        let weight = |mut f: FontVec, w: f32| {
            f.set_variation(b"wght", w);
            f
        };
        Ok(Self {
            fonts: [weight(title, 800.0), weight(text, 400.0), weight(bold, 700.0)],
            bytes: [title_bytes, text_bytes],
            shaped: RefCell::new(HashMap::new()),
            area: DynArea::new(GLYPH_AREA),
            cache: HashMap::new(),
        })
    }

    /// La zone réservée, une fois l'atlas chargé (`area.blank()` parmi ses images en plus).
    pub fn attach(&mut self, im: &AtlasImage, page: u32) {
        self.area.attach(im, page);
        self.cache.clear();
    }

    fn font(&self, face: Face) -> &FontVec {
        &self.fonts[face as usize]
    }

    fn chars(st: &TextStyle, text: &str) -> String {
        if st.upper {
            text.to_uppercase()
        } else {
            text.to_string()
        }
    }

    /// Lettres du texte mis en forme (unités), espacement compris.
    fn shape(&self, st: &TextStyle, text: &str) -> Rc<Vec<Placed>> {
        let key = (st.face, st.size.to_bits(), st.spacing.to_bits(), st.upper, text.to_string());
        if let Some(v) = self.shaped.borrow().get(&key) {
            return v.clone();
        }
        let (bytes, weight) = match st.face {
            Face::Title => (&self.bytes[0], 800.0),
            Face::Text => (&self.bytes[1], 400.0),
            Face::TextBold => (&self.bytes[1], 700.0),
        };
        let mut placed = Vec::new();
        if let Some(mut face) = rustybuzz::Face::from_slice(bytes, 0) {
            face.set_variations(&[rustybuzz::Variation {
                tag: rustybuzz::ttf_parser::Tag::from_bytes(b"wght"),
                value: weight,
            }]);
            let mut buf = rustybuzz::UnicodeBuffer::new();
            buf.push_str(&Self::chars(st, text));
            // comme le navigateur : pas de ligatures avec un espacement des lettres
            let no_liga = [rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(b"liga"), 0, ..)];
            let features: &[rustybuzz::Feature] = if st.spacing != 0.0 { &no_liga } else { &[] };
            let out = rustybuzz::shape(&face, features, buf);
            let k = st.size / f64::from(face.units_per_em());
            for (info, pos) in out.glyph_infos().iter().zip(out.glyph_positions()) {
                placed.push(Placed {
                    id: GlyphId(info.glyph_id as u16),
                    advance: f64::from(pos.x_advance) * k + st.spacing,
                    dx: f64::from(pos.x_offset) * k,
                    dy: -f64::from(pos.y_offset) * k,
                });
            }
        }
        let v = Rc::new(placed);
        let mut cache = self.shaped.borrow_mut();
        if cache.len() > 4096 {
            cache.clear();
        }
        cache.insert(key, v.clone());
        v
    }

    /// Largeur du texte sur une ligne (comme le navigateur : espacement après chaque lettre).
    pub fn measure(&self, st: &TextStyle, text: &str) -> f64 {
        self.shape(st, text).iter().map(|p| p.advance).sum()
    }

    /// Hauteur au-dessus de la ligne de base et en dessous (unités), pour placer une ligne.
    pub fn metrics(&self, face: Face, size: f64) -> (f64, f64) {
        let font = self.font(face);
        let sf = font.as_scaled(em_scale(font, size as f32));
        (f64::from(sf.ascent()), f64::from(-sf.descent()))
    }

    /// Boîte d'une ligne comme le navigateur (`line-height`, `None` : normal) : hauteur de la
    /// ligne et place de la ligne de base depuis son haut. Montée, descente et interligne de la
    /// police sont arrondis au pixel, comme Chrome.
    pub fn line_box(&self, face: Face, size: f64, line_height: Option<f64>) -> (f64, f64) {
        let font = self.font(face);
        let sf = font.as_scaled(em_scale(font, size as f32));
        let (asc, desc, gap) = (
            f64::from(sf.ascent()).round(),
            f64::from(-sf.descent()).round(),
            f64::from(sf.line_gap()).round(),
        );
        let lh = line_height.unwrap_or(asc + desc + gap);
        (lh, ((lh - (asc + desc)) / 2.0).floor() + asc)
    }

    /// Coupe le texte en lignes d'au plus `max` unités (aux espaces ; `\n` force une ligne).
    pub fn wrap(&self, st: &TextStyle, text: &str, max: f64) -> Vec<String> {
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                // coupures possibles aussi après un trait d'union entre deux lettres (« hit-|and-|run »)
                let mut parts = Vec::new();
                let mut start = 0;
                let chars: Vec<(usize, char)> = word.char_indices().collect();
                for (i, &(at, c)) in chars.iter().enumerate() {
                    let between = i > 0 && chars[i - 1].1.is_alphabetic() && chars.get(i + 1).is_some_and(|n| n.1.is_alphabetic());
                    if c == '-' && between {
                        parts.push(&word[start..at + 1]);
                        start = at + 1;
                    }
                }
                parts.push(&word[start..]);
                for (i, part) in parts.into_iter().enumerate() {
                    let sep = if i == 0 && !line.is_empty() { " " } else { "" };
                    let candidate = format!("{line}{sep}{part}");
                    if !line.is_empty() && self.measure(st, candidate.trim_end()) > max {
                        lines.push(std::mem::replace(&mut line, part.to_string()));
                    } else {
                        line = candidate;
                    }
                }
            }
            lines.push(line);
        }
        lines
    }

    /// Dessine le texte, ligne de base en y, à partir de x ; `k` : pixels réels par unité.
    /// Renvoie sa largeur.
    pub fn draw(&mut self, out: &mut Vec<Instance>, st: &TextStyle, text: &str, x: f64, y: f64, k: f64) -> f64 {
        let placed = self.shape(st, text);
        for sh in &st.shadows {
            self.draw_run(out, st.face, st.size, &placed, x + sh.dx, y + sh.dy, k, sh.blur, sh.color);
        }
        self.draw_run(out, st.face, st.size, &placed, x, y, k, 0.0, st.color)
    }

    /// Dessine le texte transformé par la matrice Flash `m` (a, b, c, d, tx, ty) : ligne de base
    /// en (x, y) dans le repère du texte. Les lettres sont dessinées à leur taille à l'écran.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_matrix(&mut self, out: &mut Vec<Instance>, st: &TextStyle, text: &str, x: f64, y: f64, m: [f64; 6], k: f64) {
        if !self.area.attached() {
            return;
        }
        let [a, b, c, d, tx, ty] = m;
        let ks = k * (a * d - b * c).abs().sqrt();
        if ks <= 0.0 {
            return;
        }
        let placed = self.shape(st, text);
        let px_size = ((st.size * ks) * 4.0).round() as u32;
        let mut pen = 0.0;
        for g in placed.iter() {
            if let Some(s) = self.slot((st.face, g.id, px_size, 0)) {
                let Some(p) = self
                    .area
                    .region(f64::from(s.x), f64::from(s.y), f64::from(s.w), f64::from(s.h), st.color, 0)
                else {
                    continue;
                };
                let (gx, gy) = (x + pen + g.dx + f64::from(s.left) / ks, y + g.dy + f64::from(s.top) / ks);
                let (gw, gh) = (f64::from(s.w) / ks, f64::from(s.h) / ks);
                out.push(Instance {
                    m: [
                        (a * gw) as f32,
                        (b * gw) as f32,
                        (c * gh) as f32,
                        (d * gh) as f32,
                        (a * gx + c * gy + tx) as f32,
                        (b * gx + d * gy + ty) as f32,
                    ],
                    uv0: p[0],
                    uv1: p[1],
                    mul: p[2],
                    add: p[3],
                });
            }
            pen += g.advance;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_run(
        &mut self,
        out: &mut Vec<Instance>,
        face: Face,
        size: f64,
        placed: &[Placed],
        x: f64,
        y: f64,
        k: f64,
        blur: f64,
        color: [f64; 4],
    ) -> f64 {
        if !self.area.attached() {
            return 0.0;
        }
        let px_size = ((size * k) * 4.0).round() as u32;
        let blur_q = ((blur * k) * 4.0).round() as u32;
        let base_y = (y * k).round();
        let mut pen = 0.0;
        for g in placed {
            if let Some(s) = self.slot((face, g.id, px_size, blur_q)) {
                let gx = ((x + pen + g.dx) * k).round() + f64::from(s.left);
                let gy = base_y + (g.dy * k).round() + f64::from(s.top);
                let Some(p) = self
                    .area
                    .region(f64::from(s.x), f64::from(s.y), f64::from(s.w), f64::from(s.h), color, 0)
                else {
                    continue;
                };
                push_quad(out, p, gx / k, gy / k, f64::from(s.w) / k, f64::from(s.h) / k);
            }
            pen += g.advance;
        }
        pen
    }

    /// Place de la lettre dans la zone, dessinée si besoin (None : rien à dessiner).
    fn slot(&mut self, key: Key) -> Option<Slot> {
        if let Some(s) = self.cache.get(&key) {
            return *s;
        }
        let (face, id, px_q, blur_q) = key;
        let font = self.font(face);
        let scale = em_scale(font, px_q as f32 / 4.0);
        let Some(outline) = font.outline_glyph(id.with_scale_and_position(scale, point(0.0, 0.0))) else {
            self.cache.insert(key, None);
            return None;
        };
        let b = outline.px_bounds();
        let blur = blur_q as f32 / 4.0;
        // marge : 1 px vide (le filtrage ne lit pas la voisine) plus l'étalement du flou
        let pad = 1 + (blur * 1.5).ceil() as u32;
        let (gw, gh) = (b.width() as u32, b.height() as u32);
        let (w, h) = (gw + 2 * pad, gh + 2 * pad);
        let mut cover = vec![0f32; (w * h) as usize];
        outline.draw(|x, y, c| {
            let i = ((y + pad) * w + x + pad) as usize;
            cover[i] = (cover[i] + c).min(1.0);
        });
        if blur > 0.0 {
            gaussian(&mut cover, w as usize, h as usize, blur / 2.0);
        }
        let Some((sx, sy)) = self.area.alloc(w, h) else {
            // zone pleine : on la vide, les lettres seront redessinées à la demande
            self.cache.clear();
            self.area.reset();
            return self.slot(key);
        };
        let pixels = cover.iter().flat_map(|&c| [(c * 255.0).round() as u8; 4]).collect();
        self.area.write(sx, sy, w, h, pixels);
        let s = Slot {
            x: sx,
            y: sy,
            w,
            h,
            left: b.min.x as i32 - pad as i32,
            top: b.min.y as i32 - pad as i32,
        };
        self.cache.insert(key, Some(s));
        Some(s)
    }

    /// Envoie à la carte graphique les lettres dessinées depuis la dernière fois.
    pub fn upload(&mut self, r: &Renderer) {
        self.area.upload(r);
    }
}

/// Flou gaussien d'écart type `sigma` (px), approché par trois flous en boîte.
pub fn gaussian(v: &mut [f32], w: usize, h: usize, sigma: f32) {
    // largeur des boîtes pour trois passes (Kovesi)
    let ideal = (12.0 * sigma * sigma / 3.0 + 1.0).sqrt();
    let mut lo = ideal.floor() as i32;
    if lo % 2 == 0 {
        lo -= 1;
    }
    let m = ((12.0 * sigma * sigma - 3.0 * (lo * lo) as f32 - 12.0 * lo as f32 - 9.0) / (-4.0 * lo as f32 - 4.0)).round() as i32;
    let mut tmp = vec![0f32; v.len()];
    for pass in 0..3 {
        let r = (if pass < m { lo } else { lo + 2 } - 1) / 2;
        if r <= 0 {
            continue;
        }
        box_blur(v, &mut tmp, w, h, r as usize, true);
        box_blur(&tmp, v, w, h, r as usize, false);
    }
}

fn box_blur(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize, horizontal: bool) {
    let (n, lines) = if horizontal { (w, h) } else { (h, w) };
    let at = |line: usize, i: usize| if horizontal { line * w + i } else { i * w + line };
    let k = 1.0 / (2 * r + 1) as f32;
    for line in 0..lines {
        let mut sum: f32 = (0..=r.min(n - 1)).map(|i| src[at(line, i)]).sum();
        for i in 0..n {
            dst[at(line, i)] = sum * k;
            if i + r + 1 < n {
                sum += src[at(line, i + r + 1)];
            }
            if i >= r {
                sum -= src[at(line, i - r)];
            }
        }
    }
}
