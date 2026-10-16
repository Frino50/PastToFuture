//! Polices et chiffres de dégâts, portage de `src/game/render/damageText.ts`.
//!
//! Les polices du jeu sont des `.woff` : ce ne sont que les tables TrueType compressées
//! (zlib), décompressées ici en mémoire puis lues par `ab_glyph`.
//!
//! Chiffres de dégâts et textes d'état (DamageText.as, CharacterBase.setHitDamageText) :
//! « -42 », « +120 », « BURN », « FREEZE »… dans la police du jeu (xscale gras 16 px, contour
//! noir), en 6 couleurs. Ils partent vers le haut, retombent et disparaissent après 20 images.
//! Les glyphes sont dessinés une fois au chargement dans une planche rangée dans l'atlas, et
//! chaque lettre est une pièce du même appel de dessin que les unités.

use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use ew5_sim::battle::FF;
use ew5_sim::random::Random;

use crate::atlas::{pack_region, AtlasImage, RgbaImage};
use crate::draw::push_quad;
use crate::gpu::Instance;

/// Police d'un fichier `.woff` (WOFF 1) ou `.ttf` / `.otf`.
pub fn load_font(bytes: &[u8]) -> Result<FontVec, String> {
    let sfnt = if bytes.starts_with(b"wOFF") {
        woff_to_sfnt(bytes)?
    } else {
        bytes.to_vec()
    };
    FontVec::try_from_vec(sfnt).map_err(|e| format!("police illisible : {e}"))
}

/// WOFF 1 → tables TrueType / OpenType (en-tête, répertoire des tables, tables alignées sur 4).
fn woff_to_sfnt(b: &[u8]) -> Result<Vec<u8>, String> {
    let u16_at = |o: usize| b.get(o..o + 2).map(|s| u16::from_be_bytes([s[0], s[1]])).ok_or("woff tronqué");
    let u32_at = |o: usize| {
        b.get(o..o + 4)
            .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
            .ok_or("woff tronqué")
    };
    let flavor = u32_at(4)?;
    let n = u16_at(12)? as usize;
    let mut tables = Vec::with_capacity(n);
    for k in 0..n {
        let e = 44 + k * 20;
        let (tag, offset, comp, orig, check) = (
            u32_at(e)?,
            u32_at(e + 4)? as usize,
            u32_at(e + 8)? as usize,
            u32_at(e + 12)? as usize,
            u32_at(e + 16)?,
        );
        let raw = b.get(offset..offset + comp).ok_or("woff tronqué")?;
        let data = if comp < orig {
            miniz_oxide::inflate::decompress_to_vec_zlib(raw).map_err(|e| format!("woff : {e:?}"))?
        } else {
            raw.to_vec()
        };
        tables.push((tag, check, data));
    }
    let entry_selector = (n as f64).log2().floor() as u16;
    let search_range = (1u16 << entry_selector) * 16;
    let mut out = Vec::new();
    out.extend_from_slice(&flavor.to_be_bytes());
    out.extend_from_slice(&(n as u16).to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&((n as u16) * 16 - search_range).to_be_bytes());
    let mut offset = 12 + n * 16;
    for (tag, check, data) in &tables {
        out.extend_from_slice(&tag.to_be_bytes());
        out.extend_from_slice(&check.to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        offset += data.len().div_ceil(4) * 4;
    }
    for (_, _, data) in &tables {
        out.extend_from_slice(data);
        out.resize(out.len().div_ceil(4) * 4, 0);
    }
    Ok(out)
}

/// Taille en px du carré em → échelle `ab_glyph` (qui compte en hauteur ascendante − descendante).
pub fn em_scale(font: &impl Font, px: f32) -> PxScale {
    let em = font.units_per_em().unwrap_or(1000.0);
    PxScale::from(px * font.height_unscaled() / em)
}

// --- Chiffres de dégâts ---------------------------------------------------------------------

/// damage_mc, damage_burn_mc, damage_heal_mc, damage_poison_mc, damage_freeze_mc, damage_shock_mc
const COLORS: [[u8; 3]; 6] = [
    [0xd7, 0x00, 0x00],
    [0xe5, 0x99, 0x00],
    [0x33, 0xcc, 0x00],
    [0x9a, 0x66, 0xff],
    [0x66, 0xcc, 0xff],
    [0xff, 0xe7, 0x6d],
];
/// caractères utilisés : chiffres, signes, lettres de BURN POISON FREEZE STUN RAGE SHIELD REGEN
const CHARS: &str = "0123456789-+ABDEFGHILNOPRSTUZ";
const FONT_SIZE: f32 = 16.0;
/// rendu des glyphes à 2× : nets quand on zoome
const RES: f32 = 2.0;
const PAD: f32 = 3.0;
const MAX_CHARS: usize = 8;
const MAX_TEXTS: usize = 1000;
/// police des chiffres (EW XScale)
pub const DAMAGE_FONT: &str = "ui/fonts/xscale.woff";

#[derive(Clone, Copy)]
pub struct Glyph {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    adv: f64,
}

/// Planche des glyphes (6 styles × CHARS) et leur place, à passer à `load_unit_atlas`.
pub fn glyph_sheet(font: &FontVec) -> (RgbaImage, Vec<Vec<Glyph>>) {
    let scale = em_scale(font, FONT_SIZE * RES);
    let sf = font.as_scaled(scale);
    let pad = (PAD * RES) as u32;
    let cell_h = (FONT_SIZE * 1.3 * RES).ceil() as u32 + pad * 2;
    let widths: Vec<f32> = CHARS.chars().map(|c| sf.h_advance(font.glyph_id(c))).collect();
    let row_w: u32 = widths.iter().map(|w| w.ceil() as u32 + pad * 2).sum();
    // couverture des lettres (une rangée, la même pour chaque couleur)
    let mut cover = vec![0f32; (row_w * cell_h) as usize];
    // textBaseline « top » du canvas : haut du carré em (ascendante ramenée à 1 em), sous la marge
    let (asc, desc) = (font.ascent_unscaled(), font.descent_unscaled());
    let top = FONT_SIZE * RES * asc / (asc - desc);
    let mut x = 0u32;
    let mut row = Vec::new();
    for (k, c) in CHARS.chars().enumerate() {
        let w = widths[k].ceil() as u32 + pad * 2;
        let g = font
            .glyph_id(c)
            .with_scale_and_position(scale, point((x + pad) as f32, pad as f32 + top));
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|gx, gy, v| {
                let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                if px >= 0 && py >= 0 && (px as u32) < row_w && (py as u32) < cell_h {
                    let i = (py as u32 * row_w + px as u32) as usize;
                    cover[i] = (cover[i] + v).min(1.0);
                }
            });
        }
        row.push(Glyph {
            x,
            y: 0,
            w,
            h: cell_h,
            adv: f64::from(widths[k] / RES),
        });
        x += w;
    }
    // GLOWFILTER noir (flou 2, force 10) : contour épais aux angles ronds (trait de 3 px)
    let r = 1.5 * RES;
    let reach = r.ceil() as i32 + 1;
    let mut stroke = vec![0f32; cover.len()];
    for py in 0..cell_h as i32 {
        for px in 0..row_w as i32 {
            let mut m = 0f32;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (qx, qy) = (px + dx, py + dy);
                    if qx < 0 || qy < 0 || qx >= row_w as i32 || qy >= cell_h as i32 {
                        continue;
                    }
                    let c = cover[(qy as u32 * row_w + qx as u32) as usize];
                    if c > 0.0 {
                        let d = ((dx * dx + dy * dy) as f32).sqrt();
                        m = m.max(c * (r + 0.5 - d).clamp(0.0, 1.0));
                    }
                }
            }
            stroke[(py as u32 * row_w + px as u32) as usize] = m;
        }
    }
    let height = cell_h * COLORS.len() as u32;
    let mut pixels = vec![0u8; (row_w * height * 4) as usize];
    let mut glyphs = Vec::new();
    for (s, color) in COLORS.iter().enumerate() {
        let y0 = s as u32 * cell_h;
        for i in 0..cover.len() {
            let (f, k) = (cover[i], stroke[i]);
            let a = f + k * (1.0 - f);
            let o = ((y0 * row_w) as usize + i) * 4;
            for ch in 0..3 {
                pixels[o + ch] = (f32::from(color[ch]) * f).round() as u8;
            }
            pixels[o + 3] = (a * 255.0).round() as u8;
        }
        glyphs.push(row.iter().map(|g| Glyph { y: y0, ..*g }).collect());
    }
    (
        RgbaImage {
            width: row_w,
            height,
            pixels,
        },
        glyphs,
    )
}

#[derive(Clone, Copy, Default)]
struct Text {
    x: f64,
    y: f64,
    prev_x: f64,
    prev_y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    style: usize,
    len: usize,
    chars: [u8; MAX_CHARS],
    width: f64,
}

pub struct DamageTexts {
    /// une région encodée par (style, caractère), sa taille et son avance
    packed: Vec<[u32; 4]>,
    size: Vec<(f64, f64)>,
    adv: Vec<f64>,
    texts: Vec<Text>,
    random: Random,
}

impl DamageTexts {
    pub fn new(glyphs: &[Vec<Glyph>], image: &AtlasImage, seed: u32) -> Self {
        let [u0, v0, u1, v1] = image.uv;
        let (su, sv) = ((u1 - u0) / image.width, (v1 - v0) / image.height);
        let (mut packed, mut size, mut adv) = (Vec::new(), Vec::new(), Vec::new());
        for g in glyphs.iter().flatten() {
            let (x, y, w, h) = (f64::from(g.x), f64::from(g.y), f64::from(g.w), f64::from(g.h));
            packed.push(pack_region(
                [u0 + x * su, v0 + y * sv, u0 + (x + w) * su, v0 + (y + h) * sv],
                image.layer,
                [1.0; 4],
                [0.0; 3],
            ));
            size.push((w / f64::from(RES), h / f64::from(RES)));
            adv.push(g.adv);
        }
        Self {
            packed,
            size,
            adv,
            texts: Vec::new(),
            random: Random::new(seed ^ 0x7e57_7e57),
        }
    }

    /// setHitDamageText(x, y, texte, style) : vitesse de départ -0,5..0,5 et 3..4 vers le haut.
    pub fn spawn(&mut self, text: &str, style: f64, x: f64, y: f64) {
        if self.texts.len() >= MAX_TEXTS {
            return;
        }
        let style = (style as usize).min(COLORS.len() - 1);
        let mut t = Text {
            x,
            y,
            prev_x: x,
            prev_y: y,
            life: 20.0,
            style,
            ..Default::default()
        };
        t.vx = -0.5 + self.random.next_f64();
        t.vy = 3.0 + self.random.next_f64();
        for c in text.chars().take(MAX_CHARS) {
            let Some(k) = CHARS.find(c) else { continue };
            t.chars[t.len] = k as u8;
            t.len += 1;
            t.width += self.adv[style * CHARS.len() + k];
        }
        self.texts.push(t);
    }

    /// DamageText.frameHandle : x += vx ; y -= vy ; vy -= 0,5 ; 20 images de vie.
    pub fn step(&mut self) {
        self.texts.retain_mut(|t| {
            t.prev_x = t.x;
            t.prev_y = t.y;
            t.x += t.vx * FF;
            t.y -= t.vy * FF;
            t.vy -= 0.5 * FF;
            t.life -= FF;
            t.life > 0.0
        });
    }

    /// Lettres en pièces : texte centré, haut du champ à 12,6 px au-dessus du point d'origine.
    pub fn draw(&self, out: &mut Vec<Instance>, alpha: f64) {
        let pad = f64::from(PAD);
        for t in &self.texts {
            let px = t.prev_x + (t.x - t.prev_x) * alpha;
            let py = t.prev_y + (t.y - t.prev_y) * alpha - 12.6 - pad;
            let mut cx = px - t.width / 2.0 - pad;
            for &c in &t.chars[..t.len] {
                let id = t.style * CHARS.len() + c as usize;
                let (w, h) = self.size[id];
                push_quad(out, self.packed[id], cx, py, w, h);
                cx += self.adv[id];
            }
        }
    }
}
