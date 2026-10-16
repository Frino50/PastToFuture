//! Brouillard de guerre et météo, portage de `src/game/render/fog.ts` et `weather.ts`.
//! Ni l'un ni l'autre ne touchent à la simulation : le brouillard ne fait qu'interdire ordres
//! et sorts au-delà de son bord, la météo est un décor (hasard non déterministe).

use ew5_sim::battle::FF;
use ew5_sim::random::Random;

use crate::atlas::{pack_region, AtlasImage, RgbaImage, UnitAnimData, INST_STRIDE, I_A, I_B, I_C, I_D, I_TX, I_TY};
use crate::draw::push_quad;
use crate::gpu::Instance;

// --- Brouillard (BackgroundMgr : fog_of_war_mc, fogUpdate, isInsideFog) ----------------------
// - x_fog : position de l'unité alliée la plus avancée (jamais en recul) ;
// - le brouillard avance de 10 px par image jusqu'à rester à 700 px de x_fog ;
// - son bord commence à fog.x + 945 : dégradé transparent → noir sur 390 px, puis noir ;
// - aucun ordre ni sort au-delà de fog.x + 1100 ;
// - certains niveaux le lèvent entièrement (x_fog = 3600 : niveaux 10 et 12, épreuves 3 et 5).

const FOG_DISTANCE: f64 = 700.0;
/// bord gauche de la forme (fog_of_war_mc)
const EDGE: f64 = 945.0;
/// largeur du dégradé : moitié opaque à 145 px, opaque à 390 px
const GRADIENT: f64 = 390.0;
const NO_ORDER: f64 = 1100.0;
/// niveaux où BattleControlEnemy met x_fog = 3600
const REVEALED: [i64; 4] = [10, 12, 53, 55];
const COLS: u32 = 64;

/// Image du dégradé (COLS × 4 px, noir, alpha croissant, prémultiplié), rangée dans l'atlas.
pub fn fog_image() -> RgbaImage {
    let mut pixels = Vec::with_capacity((COLS * 4 * 4) as usize);
    let row: Vec<u8> = (0..COLS)
        .flat_map(|c| {
            let d = (f64::from(c) + 0.5) / f64::from(COLS) * GRADIENT;
            let a = if d < 145.0 {
                0.5 * d / 145.0
            } else {
                (0.5 + 0.5 * (d - 145.0) / (GRADIENT - 145.0)).min(1.0)
            };
            // noir prémultiplié : seul l'alpha compte (arrondi comme toFixed(3) puis × 255)
            let a = ((a * 1000.0).round() / 1000.0 * 255.0).round() as u8;
            [0, 0, 0, a]
        })
        .collect();
    for _ in 0..4 {
        pixels.extend_from_slice(&row);
    }
    RgbaImage {
        width: COLS,
        height: 4,
        pixels,
    }
}

pub struct Fog {
    /// fog.x
    pub x: f64,
    /// bSys.x_fog
    reach: f64,
    move_to: f64,
    gradient: [u32; 4],
    solid: [u32; 4],
}

impl Fog {
    pub fn new(image: &AtlasImage, page: u32, stage_id: i64) -> Self {
        let [u0, v0, u1, v1] = image.uv;
        let half = 0.5 / f64::from(page);
        let white = [1.0; 4];
        Self {
            x: 0.0,
            reach: if REVEALED.contains(&stage_id) { 3600.0 } else { 0.0 },
            move_to: 0.0,
            gradient: pack_region([u0 + half, v0 + half, u1 - half, v1 - half], image.layer, white, [0.0; 3]),
            // dernière colonne (opaque), étirée pour le noir
            solid: pack_region([u1 - half * 2.0, v0 + half, u1 - half, v1 - half], image.layer, white, [0.0; 3]),
        }
    }

    /// Unité alliée en x (CharacterBase : x_fog = max(x_fog, x)).
    pub fn ally(&mut self, x: f64) {
        self.reach = self.reach.max(x);
    }

    /// fogUpdate, une fois par pas de simulation.
    pub fn step(&mut self) {
        if self.reach > FOG_DISTANCE + self.x {
            self.move_to = self.reach;
        }
        if self.move_to > FOG_DISTANCE + self.x {
            self.x = (self.x + 10.0 * FF).min(self.move_to - FOG_DISTANCE + 10.0);
        }
    }

    /// isInsideFog : pas d'ordre ni de sort ici.
    pub fn inside(&self, x: f64) -> bool {
        x > self.x + NO_ORDER
    }

    /// Au-dessus des unités, effets et chiffres (contFOG), sur toute la hauteur visible.
    pub fn draw(&self, out: &mut Vec<Instance>, view_right: f64, top: f64, bottom: f64) {
        let edge = self.x + EDGE;
        if edge > view_right {
            return;
        }
        let h = bottom - top;
        push_quad(out, self.gradient, edge, top, GRADIENT, h);
        let solid_x = edge + GRADIENT;
        if solid_x < view_right {
            push_quad(out, self.solid, solid_x, top, view_right - solid_x + 10.0, h);
        }
    }
}

// --- Météo (BackgroundMgr.weatherUpdate, SnowParticle.as, RainParticle.as) -----------------
//   variante 1 : neige — un flocon toutes les 1 à 2 images, qui ondule en tombant ;
//   variante 2 : pluie — 200 gouttes toutes les 6 images, réparties sur la hauteur ;
//   variante 3 : pluie de sang (blood_drop_mc), comme la pluie.
// Dans l'original, les particules couvrent l'écran de 700 px ; ici la zone visible peut être
// plus large (écrans larges, zoom) : la quantité suit la largeur visible. Elles tombent jusqu'au
// bas de la zone de jeu (sous la ligne des unités, jusqu'à la barre), et la pluie apparaît sur
// toute cette hauteur, aussi dense que les 200 gouttes de l'original sur 400 de haut.

const SCREEN_W: f64 = 700.0;
/// haut de la vue de bataille dans le repère du jeu ; l'écran Flash s'arrêtait à -320
const TOP: f64 = -400.0;
/// hauteur sur laquelle l'original répartissait ses 200 gouttes
const RAIN_H: f64 = 400.0;
/// une goutte descend jusqu'à 26 sous son point d'accroche : elle disparaît une fois cachée
const DROP_TAIL: f64 = 30.0;
const LIFE: f64 = 120.0;
const MAX: usize = 4000;

#[derive(Clone, Copy, Default)]
struct Particle {
    x: f64,
    y: f64,
    prev_x: f64,
    prev_y: f64,
    scale: f64,
    vy: f64,
    k: f64,
    rad: f64,
    life: f64,
}

pub struct Weather {
    /// symbole des particules (aucun : pas de météo)
    symbol: Option<&'static str>,
    snow: bool,
    particles: Vec<Particle>,
    delay: f64,
    random: Random,
}

impl Weather {
    pub fn new(variant: f64, seed: u32) -> Self {
        Self {
            symbol: ew5_sim::data::weather_symbol(variant),
            snow: variant as i64 == 1,
            particles: Vec::new(),
            delay: 0.0,
            random: Random::new(seed ^ 0x5eed_f0f0),
        }
    }

    /// Un pas de simulation ; [left, right] : zone visible, `bottom` : bas de la zone de jeu
    /// (repère du jeu).
    pub fn step(&mut self, left: f64, right: f64, bottom: f64) {
        if self.symbol.is_none() {
            return;
        }
        let (snow, rnd) = (self.snow, &mut self.random);
        self.particles.retain_mut(|p| {
            if p.y > bottom + DROP_TAIL {
                return false; // sous la barre
            }
            p.prev_x = p.x;
            p.prev_y = p.y;
            if snow {
                p.rad += p.k / 180.0 * std::f64::consts::PI * FF;
                p.x -= p.rad.cos() * FF;
                p.y += p.vy * FF;
            } else {
                p.x -= 5.0 * FF;
                p.y += rnd.next_f64() * 50.0 * FF;
            }
            p.life -= FF;
            p.life > 0.0
        });
        // apparitions (compteur en images Flash)
        self.delay -= FF;
        if self.delay > 0.0 {
            return;
        }
        let w = right - left;
        if snow {
            self.delay = 2.0 * self.random.next_f64();
            let n = (w / SCREEN_W).round().max(1.0) as usize;
            for _ in 0..n {
                let x = left + self.random.next_f64() * w;
                self.add(x, TOP - 10.0);
            }
        } else {
            self.delay = 6.0;
            let h = bottom - TOP;
            let n = (200.0 * w / SCREEN_W * h / RAIN_H).round() as usize;
            for _ in 0..n {
                let x = left + self.random.next_f64() * w;
                let y = TOP + self.random.next_f64() * h;
                self.add(x, y);
            }
        }
    }

    fn add(&mut self, x: f64, y: f64) {
        if self.particles.len() >= MAX {
            return;
        }
        let mut p = Particle {
            x,
            y,
            prev_x: x,
            prev_y: y,
            life: LIFE,
            ..Default::default()
        };
        if self.snow {
            p.scale = 0.5 + self.random.next_f64();
            p.vy = 1.0 + self.random.next_f64() * 2.0;
            p.k = -std::f64::consts::PI + self.random.next_f64() * std::f64::consts::PI;
        } else {
            p.scale = ((self.random.next_f64() * 0.8 + 0.3) * 10.0).round() / 10.0;
        }
        self.particles.push(p);
    }

    pub fn draw(&self, out: &mut Vec<Instance>, units: &std::collections::HashMap<String, UnitAnimData>, alpha: f64) {
        let Some(data) = self.symbol.and_then(|s| units.get(s)) else {
            return;
        };
        let first = data.frame_start[0] as usize;
        let pieces = data.frame_count[0] as usize;
        for pt in &self.particles {
            let s = pt.scale;
            let px = pt.prev_x + (pt.x - pt.prev_x) * alpha;
            let py = pt.prev_y + (pt.y - pt.prev_y) * alpha;
            for k in first..first + pieces {
                let p = k * INST_STRIDE;
                let f = |o: usize| f64::from(data.inst[p + o]) * s;
                out.push(Instance {
                    m: [
                        f(I_A) as f32,
                        f(I_B) as f32,
                        f(I_C) as f32,
                        f(I_D) as f32,
                        (f(I_TX) + px) as f32,
                        (f(I_TY) + py) as f32,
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
