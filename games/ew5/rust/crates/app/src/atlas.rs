//! Planches des unités, effets et décors.
//!
//! Chaque symbole a son JSON (animations : pièces, matrices, couleurs, boîtes) et ses planches
//! en `.ktx2` (BC7, mipmaps compris). On ne charge que les symboles d'un niveau, puis on range
//! les planches dans des pages carrées (couches d'un tableau de textures) : tout le niveau se
//! dessine en un seul appel.

use std::collections::HashMap;

use serde::Deserialize;

use crate::assets::Assets;

/// Valeurs par pièce dans le JSON : région, matrice a b c d tx ty, couleur × (4), couleur + (3),
/// pièce de l'image suivante (interpolation).
pub const INST_STRIDE: usize = 15;
pub const I_REGION: usize = 0;
pub const I_A: usize = 1;
pub const I_B: usize = 2;
pub const I_C: usize = 3;
pub const I_D: usize = 4;
pub const I_TX: usize = 5;
pub const I_TY: usize = 6;
pub const I_MUL: usize = 7;
pub const I_ADD: usize = 11;
pub const I_NEXT: usize = 14;

/// Alignement des images RGBA dans leurs pages (5 niveaux de mipmap propres).
pub const RGBA_ALIGN: u32 = 16;

/// Rectangle (x0, y0, x1, y1) dans le repère de l'unité, dessin tourné vers la gauche.
pub type Box4 = [f64; 4];

#[derive(Deserialize, Clone, Copy, Debug, Default)]
pub struct AnimRange {
    pub start: f64,
    pub length: f64,
    #[serde(default)]
    pub r#loop: bool,
}

/// Animation d'un symbole, prête pour le rendu.
pub struct UnitAnimData {
    pub anims: HashMap<String, AnimRange>,
    pub frame_start: Vec<u32>,
    pub frame_count: Vec<u16>,
    /// pièces à plat, INST_STRIDE flottants chacune
    pub inst: Vec<f32>,
    /// partie fixe de chaque pièce au format GPU : uv0, uv1, couleur ×, couleur + et page
    pub packed: Vec<u32>,
    pub body: Box4,
    pub reach: Box4,
    pub hit_boxes: Vec<Option<Box4>>,
}

/// Image du décor ou générée, dans une page : u0 v0 u1 v1, page, et taille affichée.
#[derive(Clone, Copy, Debug)]
pub struct AtlasImage {
    pub uv: [f64; 4],
    pub layer: u32,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug)]
pub struct BackgroundLayer {
    pub im: AtlasImage,
    pub y: f64,
    pub parallax: f64,
    pub fill: Option<String>,
}

/// Décor d'un niveau : fond, sol, animations d'ambiance (ou décor en calques).
pub struct BackgroundData {
    pub ground: AtlasImage,
    pub ground_y: f64,
    pub back: AtlasImage,
    pub back_y: f64,
    pub layers: Option<Vec<BackgroundLayer>>,
    pub decor: Vec<(String, [f64; 6])>,
    pub back_decor: Vec<(String, [f64; 6])>,
    /// animations du fond dessinées une seule fois, pas à chaque répétition du fond
    pub back_once: Vec<(String, [f64; 6])>,
}

/// Texture BC7 lue d'un `.ktx2` : taille de l'image, taille complétée (multiple de 4 / 64), niveaux.
#[derive(Clone)]
pub struct Bc7Texture {
    pub width: u32,
    pub height: u32,
    pub pw: u32,
    pub ph: u32,
    pub levels: Vec<Vec<u8>>,
}

/// Image en RGBA (alpha prémultiplié), générée par le jeu (chiffres de dégâts, brouillard).
#[derive(Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Clone)]
pub enum Sheet {
    Bc7(Bc7Texture),
    Rgba(RgbaImage),
}

/// Une planche à copier dans une page.
pub struct PlacedSheet {
    pub sheet: Sheet,
    pub layer: u32,
    pub x: u32,
    pub y: u32,
}

/// Tout ce qu'un niveau a chargé.
pub struct UnitAtlas {
    pub fps: f64,
    /// taille des pages BC7
    pub page: u32,
    pub layers: u32,
    /// pages BC7 (les premières) ; les suivantes sont en RGBA
    pub compressed_layers: u32,
    pub rgba_page: u32,
    pub sheets: Vec<PlacedSheet>,
    pub units: HashMap<String, UnitAnimData>,
    pub background: Option<BackgroundData>,
    pub extras: Vec<AtlasImage>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SheetJson {
    file: String,
    /// la même planche refaite pour un décor (`"sand": "…"`) : la grotte de chaque terrain
    #[serde(default)]
    by_background: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UnitJson {
    fps: f64,
    sheets: Vec<SheetJson>,
    regions: Vec<[f64; 5]>,
    anims: HashMap<String, AnimRange>,
    frame_start: Vec<u32>,
    frame_count: Vec<u16>,
    inst: Vec<f32>,
    box_body: Vec<Option<Box4>>,
    box_hit: Vec<Option<Box4>>,
}

#[derive(Deserialize, Clone)]
struct BgPart {
    file: String,
    y: f64,
    scale: Option<f64>,
    #[serde(default)]
    parallax: f64,
    fill: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BgJson {
    ground: Option<BgPart>,
    back: Option<BgPart>,
    layers: Option<Vec<BgPart>>,
    decor: Vec<DecorJson>,
    back_decor: Vec<DecorJson>,
}

#[derive(Deserialize)]
struct DecorJson {
    symbol: String,
    m: [f64; 6],
    /// fond : une seule fois (x : depuis le début de la première répétition du fond)
    #[serde(default)]
    once: bool,
}

const KTX2_ID: [u8; 12] = [0xab, 0x4b, 0x54, 0x58, 0x20, 0x32, 0x30, 0xbb, 0x0d, 0x0a, 0x1a, 0x0a];
const VK_FORMAT_BC7_UNORM_BLOCK: u32 = 145;

/// Lit un KTX2 en BC7 (sans supercompression, en zstd ou en zlib) ; None si ce n'en est pas un.
pub fn parse_ktx2(b: &[u8]) -> Option<Bc7Texture> {
    if b.len() < 80 || b[..12] != KTX2_ID {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    let u64_at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()) as usize;
    let (format, pw, ph, level_count, scheme) = (u32_at(12), u32_at(20), u32_at(24), u32_at(40), u32_at(44));
    if format != VK_FORMAT_BC7_UNORM_BLOCK || !matches!(scheme, 0 | 2 | 3) {
        return None;
    }
    // données clé/valeur : « ew5.size » = taille de l'image avant complétion
    let (mut width, mut height) = (pw, ph);
    let (kvd_off, kvd_len) = (u32_at(56) as usize, u32_at(60) as usize);
    let mut o = kvd_off;
    while o < kvd_off + kvd_len {
        let len = u32_at(o) as usize;
        let kv = String::from_utf8_lossy(&b[o + 4..o + 4 + len]).to_string();
        let mut parts = kv.split('\0');
        if parts.next() == Some("ew5.size") {
            let mut wh = parts.next().unwrap_or("").split(' ').map(|v| v.parse::<u32>().unwrap_or(0));
            width = wh.next().unwrap_or(pw);
            height = wh.next().unwrap_or(ph);
        }
        o += 4 + len + ((4 - (4 + len) % 4) % 4);
    }
    let mut levels = Vec::new();
    for n in 0..level_count.max(1) as usize {
        let at = 80 + n * 24;
        let data = &b[u64_at(at)..u64_at(at) + u64_at(at + 8)];
        levels.push(match scheme {
            // taille décompressée du niveau : u64_at(at + 16)
            #[cfg(not(target_arch = "wasm32"))]
            2 => zstd::bulk::decompress(data, u64_at(at + 16)).ok()?,
            #[cfg(target_arch = "wasm32")]
            2 => {
                use std::io::Read;
                let mut out = Vec::with_capacity(u64_at(at + 16));
                ruzstd::decoding::StreamingDecoder::new(data).ok()?.read_to_end(&mut out).ok()?;
                out
            }
            3 => miniz_oxide::inflate::decompress_to_vec_zlib(data).ok()?,
            _ => data.to_vec(),
        });
    }
    Some(Bc7Texture {
        width,
        height,
        pw,
        ph,
        levels,
    })
}

/// Rangement « skyline » de rectangles dans des pages de `page` × `page` : chaque planche (des
/// plus hautes aux plus basses) va au point le plus bas où elle tient. Renvoie (page, x, y)
/// de chacune et le nombre de pages.
pub fn pack_pages(rects: &[(u32, u32)], page: u32) -> (Vec<(u32, u32, u32)>, u32) {
    let mut order: Vec<usize> = (0..rects.len()).collect();
    // tri stable, comme Array.prototype.sort
    order.sort_by(|&p, &q| rects[q].1.cmp(&rects[p].1).then(rects[q].0.cmp(&rects[p].0)));
    let mut pos = vec![(0, 0, 0); rects.len()];
    // segments contigus (x, w, y) couvrant 0..page
    let mut pages: Vec<Vec<(u32, u32, u32)>> = Vec::new();
    fn place(sky: &mut Vec<(u32, u32, u32)>, w: u32, h: u32, page: u32) -> Option<(u32, u32)> {
        let (mut best, mut best_y, mut best_x) = (None, u32::MAX, 0);
        for k in 0..sky.len() {
            let x = sky[k].0;
            if x + w > page {
                break;
            }
            let mut y = 0;
            let mut j = k;
            while j < sky.len() && sky[j].0 < x + w {
                y = y.max(sky[j].2);
                j += 1;
            }
            if y + h <= page && y < best_y {
                best = Some(k);
                best_y = y;
                best_x = x;
            }
        }
        best?;
        let mut next = Vec::new();
        for &(s0, sw, sy) in sky.iter() {
            let s1 = s0 + sw;
            if s1 <= best_x || s0 >= best_x + w {
                next.push((s0, sw, sy));
                continue;
            }
            if s0 < best_x {
                next.push((s0, best_x - s0, sy));
            }
            if s1 > best_x + w {
                next.push((best_x + w, s1 - best_x - w, sy));
            }
        }
        next.push((best_x, w, best_y + h));
        next.sort_by_key(|s| s.0);
        *sky = next;
        Some((best_x, best_y))
    }
    for i in order {
        let (w, h) = rects[i];
        let mut done = false;
        for (p, sky) in pages.iter_mut().enumerate() {
            if let Some((x, y)) = place(sky, w, h, page) {
                pos[i] = (p as u32, x, y);
                done = true;
                break;
            }
        }
        if !done {
            let mut sky = vec![(0, page, 0)];
            let (x, y) = place(&mut sky, w, h, page).unwrap_or((0, 0));
            pages.push(sky);
            pos[i] = (pages.len() as u32 - 1, x, y);
        }
    }
    (pos, (pages.len() as u32).max(1))
}

fn u8c(v: f64) -> u32 {
    (v * 255.0).round().clamp(0.0, 255.0) as u32
}
fn u16c(v: f64) -> u32 {
    (v * 65535.0).round().clamp(0.0, 65535.0) as u32
}

/// Encode uv / couleurs / page d'une région au format du tampon d'instances (packRegion).
pub fn pack_region(uv: [f64; 4], layer: u32, mul: [f64; 4], add: [f64; 3]) -> [u32; 4] {
    [
        u16c(uv[0]) | (u16c(uv[1]) << 16),
        u16c(uv[2]) | (u16c(uv[3]) << 16),
        u8c(mul[0]) | (u8c(mul[1]) << 8) | (u8c(mul[2]) << 16) | (u8c(mul[3]) << 24),
        u8c(add[0]) | (u8c(add[1]) << 8) | (u8c(add[2]) << 16) | (layer << 24),
    ]
}

fn pack_instances(inst: &[f32], regions: &[([f64; 4], u32)]) -> Vec<u32> {
    let n = inst.len() / INST_STRIDE;
    let mut out = Vec::with_capacity(n * 4);
    for k in 0..n {
        let p = k * INST_STRIDE;
        let (uv, layer) = regions[inst[p + I_REGION] as usize];
        let f = |o: usize| inst[p + o] as f64;
        out.extend_from_slice(&pack_region(
            uv,
            layer,
            [f(I_MUL), f(I_MUL + 1), f(I_MUL + 2), f(I_MUL + 3)],
            [f(I_ADD), f(I_ADD + 1), f(I_ADD + 2)],
        ));
    }
    out
}

/// Charge les symboles demandés et le décor du niveau (loadUnitAtlas), plus des images en plus
/// (`extra` : interface, images générées), rangées après dans l'ordre donné (`UnitAtlas::extras`).
/// Les symboles absents sont ignorés avec un avertissement.
pub async fn load_unit_atlas(
    assets: &Assets,
    symbols: &[String],
    background: Option<&str>,
    extra: Vec<Sheet>,
    page: u32,
) -> Result<UnitAtlas, String> {
    let index: HashMap<String, String> = assets.json("sprites/index.json").await.unwrap_or_default();
    let folder = |name: &str| index.get(name).map(|d| format!("{d}/")).unwrap_or_default();
    let mut names: Vec<String> = Vec::new();
    for s in symbols {
        if !names.contains(s) {
            names.push(s.clone());
        }
    }
    let load_unit = |name: String| {
        let dir = folder(&name);
        async move {
            let u: Option<UnitJson> = assets.json(&format!("sprites/{dir}{name}.json")).await.ok();
            u.map(|mut u| {
                for s in &mut u.sheets {
                    let file = background.and_then(|b| s.by_background.get(b)).unwrap_or(&s.file);
                    s.file = format!("{dir}{file}");
                }
                u
            })
        }
    };
    // fiches des symboles et du décor, téléchargées ensemble (web)
    let unit_json = |name: &str| format!("sprites/{}{name}.json", folder(name));
    let early: Vec<String> = names
        .iter()
        .map(|n| unit_json(n))
        .chain(background.map(|b| format!("backgrounds/{b}.json")))
        .collect();
    assets.prefetch(&early).await;
    let mut jsons = Vec::new();
    for n in &names {
        let u = load_unit(n.clone()).await;
        if u.is_none() {
            log::warn!("Symbole non extrait : {n}");
        }
        jsons.push(u);
    }
    let bg: Option<BgJson> = match background {
        Some(b) => Some(assets.json(&format!("backgrounds/{b}.json")).await?),
        None => None,
    };
    if let Some(bg) = &bg {
        let decor: Vec<String> = bg
            .decor
            .iter()
            .chain(&bg.back_decor)
            .filter(|d| !names.contains(&d.symbol))
            .map(|d| unit_json(&d.symbol))
            .collect();
        assets.prefetch(&decor).await;
        for d in bg.decor.iter().chain(&bg.back_decor) {
            if !names.contains(&d.symbol) {
                names.push(d.symbol.clone());
                jsons.push(load_unit(d.symbol.clone()).await);
            }
        }
    }

    // Toutes les planches : celles des symboles, les images du décor, puis les images générées
    let mut files: Vec<String> = Vec::new();
    let sheet_of: Vec<Vec<usize>> = jsons
        .iter()
        .map(|j| {
            j.as_ref()
                .map(|j| {
                    j.sheets
                        .iter()
                        .map(|s| {
                            files.push(format!("sprites/{}", s.file));
                            files.len() - 1
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    let bg_parts: Vec<BgPart> = match &bg {
        Some(bg) => bg
            .layers
            .clone()
            .unwrap_or_else(|| vec![bg.ground.clone().unwrap(), bg.back.clone().unwrap()]),
        None => Vec::new(),
    };
    let bg_sheet: Vec<usize> = bg_parts
        .iter()
        .map(|g| {
            files.push(format!("backgrounds/{}", g.file));
            files.len() - 1
        })
        .collect();
    assets.prefetch(&files).await;
    let mut textures: Vec<Sheet> = Vec::new();
    for f in &files {
        let bytes = assets.read(f).await?;
        let t = parse_ktx2(&bytes).ok_or_else(|| format!("Texture introuvable ou illisible : {f}"))?;
        textures.push(Sheet::Bc7(t));
    }
    let first_extra = textures.len();
    textures.extend(extra);

    // Rangement : BC7 dans leurs pages, images décodées dans des pages RGBA à part, après
    let bc7: Vec<usize> = (0..textures.len()).filter(|&i| matches!(textures[i], Sheet::Bc7(_))).collect();
    let rgba: Vec<usize> = (0..textures.len()).filter(|&i| matches!(textures[i], Sheet::Rgba(_))).collect();
    // images RGBA rangées sur des multiples de 16 px : leurs 5 premiers niveaux de mipmap ne
    // débordent pas sur les voisines (et les zones remplies en cours de jeu en ont aussi)
    let size = |t: &Sheet| match t {
        Sheet::Bc7(t) => (t.pw, t.ph),
        Sheet::Rgba(t) => (t.width.next_multiple_of(RGBA_ALIGN), t.height.next_multiple_of(RGBA_ALIGN)),
    };
    let (pos_bc7, layers_bc7) = pack_pages(&bc7.iter().map(|&i| size(&textures[i])).collect::<Vec<_>>(), page);
    let compressed_layers = if bc7.is_empty() { 0 } else { layers_bc7 };
    // pages RGBA de taille normale s'il y a des planches, sinon juste assez pour les images générées
    let only_extras = rgba.iter().all(|&i| i >= first_extra);
    let mut rgba_page = page;
    if only_extras {
        rgba_page = 256;
        for &i in &rgba {
            let (w, h) = size(&textures[i]);
            while rgba_page < w.max(h) && rgba_page < page {
                rgba_page *= 2;
            }
        }
    }
    let (pos_rgba, layers_rgba) = pack_pages(&rgba.iter().map(|&i| size(&textures[i])).collect::<Vec<_>>(), rgba_page);
    let mut pos = vec![(0u32, 0u32, 0u32, page); textures.len()];
    for (k, &i) in bc7.iter().enumerate() {
        let (l, x, y) = pos_bc7[k];
        pos[i] = (l, x, y, page);
    }
    for (k, &i) in rgba.iter().enumerate() {
        let (l, x, y) = pos_rgba[k];
        pos[i] = (compressed_layers + l, x, y, rgba_page);
    }
    let layers = compressed_layers + if rgba.is_empty() { 0 } else { layers_rgba };
    let real_size = |t: &Sheet| match t {
        Sheet::Bc7(t) => (t.width, t.height),
        Sheet::Rgba(t) => (t.width, t.height),
    };
    let image = |i: usize, scale: f64| {
        let (l, x, y, p) = pos[i];
        let (w, h) = real_size(&textures[i]);
        let pf = p as f64;
        AtlasImage {
            uv: [x as f64 / pf, y as f64 / pf, (x + w) as f64 / pf, (y + h) as f64 / pf],
            layer: l,
            width: w as f64 / scale,
            height: h as f64 / scale,
        }
    };

    let mut units = HashMap::new();
    let mut fps = 22.0;
    for (k, u) in jsons.into_iter().enumerate() {
        let Some(u) = u else { continue };
        fps = u.fps;
        // région (pixels dans sa planche) → UV dans sa page
        let regions: Vec<([f64; 4], u32)> = u
            .regions
            .iter()
            .map(|r| {
                let (l, px, py, p) = pos[sheet_of[k][r[0] as usize]];
                let (x, y, w, h, pf) = (r[1], r[2], r[3], r[4], p as f64);
                (
                    [
                        (px as f64 + x) / pf,
                        (py as f64 + y) / pf,
                        (px as f64 + x + w) / pf,
                        (py as f64 + y + h) / pf,
                    ],
                    l,
                )
            })
            .collect();
        let packed = pack_instances(&u.inst, &regions);
        let body = u.box_body.iter().flatten().next().copied().unwrap_or([-20.0, -50.0, 20.0, 0.0]);
        let reach = u.box_hit.iter().flatten().next().copied().unwrap_or([-40.0, -50.0, 0.0, 0.0]);
        units.insert(
            names[k].clone(),
            UnitAnimData {
                anims: u.anims,
                frame_start: u.frame_start,
                frame_count: u.frame_count,
                inst: u.inst,
                packed,
                body,
                reach,
                hit_boxes: u.box_hit,
            },
        );
    }

    let background = bg.map(|bg| {
        let img = |n: usize| image(bg_sheet[n], bg_parts[n].scale.unwrap_or(1.0));
        let has_layers = bg.layers.is_some();
        let layers = bg.layers.as_ref().map(|ls| {
            ls.iter()
                .enumerate()
                .map(|(n, l)| BackgroundLayer {
                    im: img(n),
                    y: l.y,
                    parallax: l.parallax,
                    fill: l.fill.clone(),
                })
                .collect()
        });
        // décor en calques : le premier et le dernier tiennent lieu de fond et de sol
        let last = bg_parts.len() - 1;
        let (gi, bi) = if has_layers { (last, 0) } else { (0, 1) };
        BackgroundData {
            ground: img(gi),
            ground_y: bg_parts[gi].y,
            back: img(bi),
            back_y: bg_parts[bi].y,
            layers,
            decor: bg.decor.iter().map(|d| (d.symbol.clone(), d.m)).collect(),
            back_decor: bg.back_decor.iter().filter(|d| !d.once).map(|d| (d.symbol.clone(), d.m)).collect(),
            back_once: bg.back_decor.iter().filter(|d| d.once).map(|d| (d.symbol.clone(), d.m)).collect(),
        }
    });
    let extras = (first_extra..textures.len()).map(|i| image(i, 1.0)).collect();
    let sheets = textures
        .into_iter()
        .enumerate()
        .map(|(i, sheet)| PlacedSheet {
            sheet,
            layer: pos[i].0,
            x: pos[i].1,
            y: pos[i].2,
        })
        .collect();
    Ok(UnitAtlas {
        fps,
        page,
        layers,
        compressed_layers,
        rgba_page,
        sheets,
        units,
        background,
        extras,
    })
}
