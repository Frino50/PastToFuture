//! Transforme l'état de la bataille en pièces pour le GPU : portage de
//! `src/game/render/drawWorld.ts` (décor, unités, barres de vie) et de `Effects.draw`.
//! - Ordre de profondeur (y) mis en cache : on ne retrie que lorsqu'une unité apparaît.
//! - Interpolation : position entre deux pas de simulation, et matrices des pièces entre deux
//!   images d'animation (22 images/s à l'origine → fluide à 60/120/144 Hz).

use std::collections::HashMap;

use ew5_sim::battle::{Mode, State, DT, FF};
use ew5_sim::Battle;

use crate::atlas::{
    pack_region, AnimRange, AtlasImage, BackgroundData, UnitAnimData, UnitAtlas, INST_STRIDE, I_A, I_B, I_C, I_D, I_NEXT, I_TX, I_TY,
};
use crate::gpu::Instance;

/// Animations de la simulation (world.ts) dans l'ordre de ses numéros, avec les mêmes
/// remplacements quand un symbole n'en a pas.
const ANIM_NAMES: [&str; 8] = ["standby", "move", "attack", "hit", "dead", "fly", "recover", "hit_stun"];

pub fn resolved_anims(data: &UnitAnimData) -> [AnimRange; 8] {
    let get = |n: &str| data.anims.get(n).copied();
    let fallback = get("standby").or_else(|| get("all")).unwrap_or(AnimRange {
        start: 0.0,
        length: 1.0,
        r#loop: false,
    });
    std::array::from_fn(|k| {
        get(ANIM_NAMES[k])
            .or_else(|| get(if k >= 5 { "hit" } else { "standby" }))
            .unwrap_or(fallback)
    })
}

/// Dessine l'image n d'un clip avec une matrice Flash [a, b, c, d, tx, ty].
pub fn draw_clip(out: &mut Vec<Instance>, data: &UnitAnimData, frame: usize, m: [f64; 6]) {
    let count = data.frame_count[frame] as usize;
    let first = data.frame_start[frame] as usize;
    let [ma, mb, mc, md, mx, my] = m;
    for k in first..first + count {
        let p = k * INST_STRIDE;
        let f = |o: usize| data.inst[p + o] as f64;
        let (a, b, c, d, tx, ty) = (f(I_A), f(I_B), f(I_C), f(I_D), f(I_TX), f(I_TY));
        out.push(Instance {
            m: [
                (ma * a + mc * b) as f32,
                (mb * a + md * b) as f32,
                (ma * c + mc * d) as f32,
                (mb * c + md * d) as f32,
                (ma * tx + mc * ty + mx) as f32,
                (mb * tx + md * ty + my) as f32,
            ],
            uv0: data.packed[k * 4],
            uv1: data.packed[k * 4 + 1],
            mul: data.packed[k * 4 + 2],
            add: data.packed[k * 4 + 3],
        });
    }
}

/// Une image entière, à la position (x, y), de taille w × h (h négatif : retournée).
pub fn push_quad(out: &mut Vec<Instance>, p: [u32; 4], x: f64, y: f64, w: f64, h: f64) {
    out.push(Instance {
        m: [w as f32, 0.0, 0.0, h as f32, x as f32, y as f32],
        uv0: p[0],
        uv1: p[1],
        mul: p[2],
        add: p[3],
    });
}

/// Région encodée d'une image, un texel à l'intérieur sur chaque bord (sinon le filtrage
/// mélange le bord avec le vide voisin de la page), éventuellement réduite à une ligne.
fn packed_image(im: &AtlasImage, page: u32, row: Option<&str>) -> [u32; 4] {
    let mut uv = im.uv;
    let texel = 1.0 / page as f64;
    uv[0] += texel;
    uv[1] += texel;
    uv[2] -= texel;
    uv[3] -= texel;
    match row {
        Some("top") => uv[3] = uv[1],
        Some("bottom") => uv[1] = uv[3],
        _ => {}
    }
    pack_region(uv, im.layer, [1.0; 4], [0.0; 3])
}

// --- Décor ---------------------------------------------------------------------------------

struct Layer {
    im: AtlasImage,
    tile: [u32; 4],
    edge: Option<[u32; 4]>,
    y: f64,
    parallax: f64,
    fill: Option<String>,
}

/// Décor du niveau (BackgroundMgr) : fond en parallaxe, sol répété, animations d'ambiance.
pub struct Background {
    ground: AtlasImage,
    sky: AtlasImage,
    g_tile: [u32; 4],
    s_tile: [u32; 4],
    s_top: [u32; 4],
    ground_top: f64,
    sky_bottom: f64,
    layers: Option<Vec<Layer>>,
    decor: Vec<(String, [f64; 6])>,
    back_decor: Vec<(String, [f64; 6])>,
    back_once: Vec<(String, [f64; 6])>,
}

const PARALLAX: f64 = 0.45;

impl Background {
    pub fn new(bg: &BackgroundData, page: u32) -> Self {
        Self {
            ground: bg.ground,
            sky: bg.back,
            g_tile: packed_image(&bg.ground, page, None),
            s_tile: packed_image(&bg.back, page, None),
            s_top: packed_image(&bg.back, page, Some("top")),
            ground_top: bg.ground_y,
            sky_bottom: bg.back_y + bg.back.height,
            layers: bg.layers.as_ref().map(|ls| {
                ls.iter()
                    .map(|l| Layer {
                        im: l.im,
                        tile: packed_image(&l.im, page, None),
                        edge: l.fill.as_deref().map(|f| packed_image(&l.im, page, Some(f))),
                        y: l.y,
                        parallax: l.parallax,
                        fill: l.fill.clone(),
                    })
                    .collect()
            }),
            decor: bg.decor.clone(),
            back_decor: bg.back_decor.clone(),
            back_once: bg.back_once.clone(),
        }
    }

    /// Dessine le décor visible entre view_x0 et view_x1 (monde), caméra en cam_x, au temps t (s).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        out: &mut Vec<Instance>,
        units: &HashMap<String, UnitAnimData>,
        x0: f64,
        x1: f64,
        y0: f64,
        y1: f64,
        cam_x: f64,
        t: f64,
    ) {
        let huge = 1e4;
        let frame_at = |d: &UnitAnimData| ((t * 22.0).floor() as usize) % d.frame_count.len().max(1);
        if let Some(layers) = &self.layers {
            for l in layers {
                let (w, h, shift) = (l.im.width, l.im.height, cam_x * (1.0 - l.parallax));
                let mut n = ((x0 - shift) / w).floor();
                while n * w + shift < x1 {
                    let x = n * w + shift;
                    push_quad(out, l.tile, x, l.y, w + 0.5, h);
                    if let Some(edge) = l.edge {
                        if l.fill.as_deref() == Some("top") && y0 < l.y {
                            push_quad(out, edge, x, l.y - huge, w + 0.5, huge + 0.5);
                        }
                        if l.fill.as_deref() == Some("bottom") && y1 > l.y + h {
                            push_quad(out, edge, x, l.y + h - 0.5, w + 0.5, huge);
                        }
                    }
                    n += 1.0;
                }
            }
            return;
        }
        // Fond : défile moins vite que le monde (parallaxe), se répète en x
        let (sw, sh) = (self.sky.width, self.sky.height);
        let shift = cam_x * (1.0 - PARALLAX);
        let sky_top = self.sky_bottom - sh;
        let mut n = ((x0 - shift) / sw).floor();
        while n * sw + shift < x1 {
            let sx = n * sw + shift;
            push_quad(out, self.s_tile, sx, sky_top, sw + 0.5, sh);
            if y0 < sky_top {
                push_quad(out, self.s_top, sx, sky_top - huge, sw + 0.5, huge);
            }
            for (sym, m) in &self.back_decor {
                if let Some(d) = units.get(sym) {
                    draw_clip(out, d, frame_at(d), [m[0], m[1], m[2], m[3], m[4] + sx, m[5]]);
                }
            }
            n += 1.0;
        }
        // Animations du fond posées une seule fois, au même défilement que le fond
        for (sym, m) in &self.back_once {
            if let Some(d) = units.get(sym) {
                draw_clip(out, d, frame_at(d), [m[0], m[1], m[2], m[3], m[4] + shift, m[5]]);
            }
        }
        // Sol : bande répétée, prolongée vers le bas par une copie retournée
        let (gw, gh) = (self.ground.width, self.ground.height);
        let bottom = self.ground_top + gh;
        let mut n = (x0 / gw).floor();
        while n * gw < x1 {
            push_quad(out, self.g_tile, n * gw, self.ground_top, gw + 0.5, gh);
            if y1 > bottom {
                push_quad(out, self.g_tile, n * gw, bottom - 1.0 + gh, gw + 0.5, -gh);
            }
            n += 1.0;
        }
        for (sym, m) in &self.decor {
            if m[4] < x0 - 600.0 || m[4] > x1 + 600.0 {
                continue;
            }
            if let Some(d) = units.get(sym) {
                draw_clip(out, d, frame_at(d), *m);
            }
        }
    }
}

// --- Unités --------------------------------------------------------------------------------

/// Morceaux des barres de vie : fond, cadre, barre alliée, barre ennemie.
const BAR_SYMBOLS: [&str; 4] = ["hbar_back", "hbar_frame", "hbar_ally", "hbar_enemy"];

/// Ce qu'il faut pour dessiner une bataille : animation de chaque sorte d'unité et de chaque
/// effet, et ordre de profondeur.
pub struct WorldArt {
    /// symbole et animations résolues de chaque sorte d'unité (numéros de la simulation)
    kinds: Vec<(String, [AnimRange; 8], bool)>,
    fx_kinds: Vec<String>,
    order: Vec<usize>,
    order_version: Option<u32>,
    /// interpoler les matrices entre images d'animation (sinon 22 images/s comme l'original)
    pub smooth: bool,
    /// barres de vie (option « Health Bar »)
    pub bars: bool,
    /// sang (option « Blood and Gore ») : seulement le dessin
    pub blood: bool,
    /// unités qui sortent d'une grotte : numéro et temps depuis leur apparition (s)
    pub emerging: Vec<(usize, f64)>,
}

/// Durée de la sortie d'une grotte : l'unité passe de l'ombre de l'entrée à ses couleurs.
pub const EMERGE_S: f64 = 0.7;
/// Luminosité d'une unité au fond de l'entrée.
const EMERGE_DARK: f64 = 0.08;

impl WorldArt {
    /// `kinds` : symbole et « bâtiment » de chaque sorte d'unité, dans l'ordre de la simulation.
    pub fn new(atlas: &UnitAtlas, kinds: Vec<(String, bool)>, battle: &Battle) -> Self {
        let kinds = kinds
            .into_iter()
            .map(|(sym, structure)| {
                let anims = atlas.units.get(&sym).map(resolved_anims).unwrap_or([AnimRange::default(); 8]);
                (sym, anims, structure)
            })
            .collect();
        let fx_kinds = battle.setup().fx_kinds.iter().map(|k| k.name.clone()).collect();
        Self {
            kinds,
            fx_kinds,
            order: Vec::new(),
            order_version: None,
            smooth: true,
            bars: true,
            blood: true,
            emerging: Vec::new(),
        }
    }

    fn refresh_order(&mut self, b: &Battle) {
        if self.order_version == Some(b.spawn_version()) {
            return;
        }
        self.order_version = Some(b.spawn_version());
        let u = b.units();
        let mut keys: Vec<f64> = (0..b.high())
            .filter(|&i| u.alive[i] != 0)
            .map(|i| ((u.y[i] as f64 + 100.0) * 16.0 + 0.5).floor() * 1_048_576.0 + i as f64)
            .collect();
        keys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        self.order = keys.into_iter().map(|k| (k % 1_048_576.0) as usize).collect();
    }

    /// Unités (et leurs barres de vie), de la plus lointaine à la plus proche.
    pub fn draw_units(&mut self, out: &mut Vec<Instance>, atlas: &UnitAtlas, b: &Battle, alpha: f64) {
        self.refresh_order(b);
        let fps = atlas.fps;
        let u = b.units();
        let bars: Option<Vec<&UnitAnimData>> = if self.bars {
            BAR_SYMBOLS.iter().map(|s| atlas.units.get(*s)).collect()
        } else {
            None
        };
        for &i in &self.order {
            if u.alive[i] == 0 {
                continue; // mort et retiré depuis le dernier tri
            }
            let (sym, anims, structure) = &self.kinds[u.kind[i] as usize];
            let Some(data) = atlas.units.get(sym) else { continue };
            let range = anims[u.anim[i] as usize];
            let t = u.anim_time[i] as f64 + alpha * DT;
            let mut fade = 1.0;
            if u.state[i] == State::Dead && !structure {
                let dur = range.length / fps;
                if t > dur {
                    fade = (1.0 - (t - dur)).max(0.0);
                }
            }
            let mut fpos = t * fps;
            if range.r#loop {
                fpos %= range.length;
            } else if fpos > range.length - 1.0 {
                fpos = range.length - 1.0;
            }
            let fi = fpos.max(0.0).floor();
            let frac = if self.smooth { fpos - fi } else { 0.0 };
            let frame = ((range.start + fi) as usize).min(data.frame_count.len().saturating_sub(1));
            let px = u.prev_x[i] as f64 + (u.x[i] as f64 - u.prev_x[i] as f64) * alpha;
            let py = u.y[i] as f64 + u.prev_lift[i] as f64 + (u.lift[i] as f64 - u.prev_lift[i] as f64) * alpha;
            let tint = b.tint(i);
            let tint_add = tint.map_or(0, |t| t[0] | (t[1] << 8) | (t[2] << 16));
            // sortie d'une grotte : d'abord une ombre dans l'entrée, qui reprend ses couleurs
            let shade = self.emerging.iter().find(|e| e.0 == i).map(|&(_, age)| {
                let k = ((age + alpha * DT) / EMERGE_S).clamp(0.0, 1.0);
                EMERGE_DARK + (1.0 - EMERGE_DARK) * k * k
            });
            let flip = if *structure { 1.0 } else { -(u.dir[i] as f64) };
            let sc = u.scale[i] as f64;
            let count = data.frame_count[frame] as usize;
            let first = data.frame_start[frame] as usize;
            for k in first..first + count {
                let p = k * INST_STRIDE;
                let g = |o: usize| data.inst[p + o] as f64;
                let (mut a, mut bb, mut c, mut d, mut tx, mut ty) = (g(I_A), g(I_B), g(I_C), g(I_D), g(I_TX), g(I_TY));
                let nx = data.inst[p + I_NEXT];
                if frac > 0.0 && nx >= 0.0 {
                    let q = nx as usize * INST_STRIDE;
                    let h = |o: usize| data.inst[q + o] as f64;
                    a += (h(I_A) - a) * frac;
                    bb += (h(I_B) - bb) * frac;
                    c += (h(I_C) - c) * frac;
                    d += (h(I_D) - d) * frac;
                    tx += (h(I_TX) - tx) * frac;
                    ty += (h(I_TY) - ty) * frac;
                }
                let mut mul = data.packed[k * 4 + 2];
                if fade < 1.0 {
                    mul = (mul & 0x00ff_ffff) | ((((mul >> 24) as f64 * fade).round() as u32) << 24);
                }
                if let Some(s) = shade {
                    let ch = |sh: u32| ((((mul >> sh) & 0xff) as f64 * s).round() as u32) << sh;
                    mul = (mul & 0xff00_0000) | ch(0) | ch(8) | ch(16);
                }
                let add = if tint.is_some() {
                    (data.packed[k * 4 + 3] & 0xff00_0000) | tint_add
                } else {
                    data.packed[k * 4 + 3]
                };
                out.push(Instance {
                    m: [
                        (flip * a * sc) as f32,
                        (bb * sc) as f32,
                        (flip * c * sc) as f32,
                        (d * sc) as f32,
                        (flip * tx * sc + px) as f32,
                        (ty * sc + py) as f32,
                    ],
                    uv0: data.packed[k * 4],
                    uv1: data.packed[k * 4 + 1],
                    mul,
                    add,
                });
            }
            // barre de vie au-dessus du corps (au milieu pour les géants), masquée en vol, à la mort
            // et pendant la sortie d'une grotte
            if let Some(bars) = &bars {
                if u.state[i] != State::Dead && u.state[i] != State::Fly && shade.is_none() {
                    let body = data.body;
                    let h = body[3] - body[1];
                    let by = if h * sc > 300.0 { -h * 0.5 } else { -(h + 10.0) };
                    let m = [sc, 0.0, 0.0, sc, px, py + by * sc];
                    draw_clip(out, bars[0], 0, m);
                    let ratio = (u.hp[i] as f64 / u.max_hp[i] as f64).clamp(0.0, 1.0);
                    if ratio > 0.0 {
                        let bar = if u.team[i] == 0 { bars[2] } else { bars[3] };
                        draw_clip(out, bar, 0, [sc * ratio, 0.0, 0.0, sc, px - 15.0 * sc, py + (by - 3.0) * sc]);
                    }
                    draw_clip(out, bars[1], 0, m);
                }
            }
        }
    }

    /// Effets : les flaques (decals, sous les unités) ou le reste (au-dessus).
    pub fn draw_effects(&self, out: &mut Vec<Instance>, atlas: &UnitAtlas, b: &Battle, alpha: f64, decals: bool) {
        let f = b.effects();
        for i in 0..b.fx_count() {
            if f.frame[i] < 0.0 || (f.mode[i] == Mode::Decal) != decals || (f.gore[i] != 0 && !self.blood) {
                continue;
            }
            let Some(data) = atlas.units.get(&self.fx_kinds[f.kind[i] as usize]) else {
                continue;
            };
            let n = data.frame_count.len();
            let fpos = (f.frame[i] as f64 + alpha * FF).max(0.0).min(n as f64 - 1.0);
            let frame = fpos.floor() as usize;
            let px = f.prev_x[i] as f64 + (f.x[i] as f64 - f.prev_x[i] as f64) * alpha;
            let py = f.prev_y[i] as f64 + (f.y[i] as f64 - f.prev_y[i] as f64) * alpha;
            let (s, fl) = (f.scale[i] as f64, f.flip[i] as f64);
            let (c, sn) = ((f.rot[i] as f64).cos(), (f.rot[i] as f64).sin());
            let count = data.frame_count[frame] as usize;
            let first = data.frame_start[frame] as usize;
            for k in first..first + count {
                let p = k * INST_STRIDE;
                let g = |o: usize| data.inst[p + o] as f64;
                let (a, bb, cc, d) = (g(I_A) * fl * s, g(I_B) * s, g(I_C) * fl * s, g(I_D) * s);
                let (tx, ty) = (g(I_TX) * fl * s, g(I_TY) * s);
                out.push(Instance {
                    m: [
                        (c * a - sn * bb) as f32,
                        (sn * a + c * bb) as f32,
                        (c * cc - sn * d) as f32,
                        (sn * cc + c * d) as f32,
                        (c * tx - sn * ty + px) as f32,
                        (sn * tx + c * ty + py) as f32,
                    ],
                    uv0: data.packed[k * 4],
                    uv1: data.packed[k * 4 + 1],
                    mul: data.packed[k * 4 + 2],
                    add: data.packed[k * 4 + 3],
                });
            }
        }
    }
}
