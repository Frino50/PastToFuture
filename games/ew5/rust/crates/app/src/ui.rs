//! Images de l'interface : `.ktx2` (BC7, réencodés une fois depuis les images AVIF de l'ancienne
//! version Vue) et `.svg` dessinés au chargement par `resvg`. Elles sont rangées dans les pages de texture avec le reste
//! (`load_unit_atlas`, images en plus), et dessinées comme n'importe quelle pièce : même appel de
//! dessin que la bataille.
//!
//! Un SVG peut être demandé en variantes, calculées une fois au chargement : filtres CSS
//! (`brightness`, `grayscale`, `sepia`, `saturate` : survol, bouton grisé, engrenage doré), ombre
//! (silhouette floue, à teinter au dessin : `filter: drop-shadow`), ou une région seulement
//! (bandes de la bordure d'acier). Le SVG peut aussi être écrit par le jeu (anneaux, cadenas).
//!
//! Une image plus grande qu'une page (la carte du monde, 5120 × 2880) est découpée en tuiles :
//! le BC7 se découpe sans décodage, par blocs de 4 × 4, à des multiples de 64 px pour que les 5
//! niveaux de mipmap restent alignés. Les tuiles se chevauchent de 64 px et chacune n'affiche
//! que sa partie intérieure : le filtrage ne lit jamais le bord de la tuile (pas de couture).

use std::collections::HashMap;

use crate::assets::Assets;
use crate::atlas::{pack_region, parse_ktx2, AtlasImage, Bc7Texture, RgbaImage, Sheet};
use crate::draw::push_quad;
use crate::fonts::gaussian;
use crate::gpu::Instance;

/// Chevauchement des tuiles (multiple de 64 : alignement des mipmaps).
const OVERLAP: u32 = 64;

/// Filtre CSS appliqué à un SVG au chargement (spécification Filter Effects).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filter {
    Brightness(f32),
    Grayscale(f32),
    Sepia(f32),
    Saturate(f32),
    /// angle en degrés
    HueRotate(f32),
}

/// D'où vient l'image : un fichier de `ui/`, un SVG écrit par le jeu, ou un PNG dans le
/// programme.
#[derive(Clone, Debug)]
pub enum Source {
    File(String),
    Svg(String),
    Png(&'static [u8]),
}

/// Image demandée, retrouvée ensuite par son nom (`UiImages::get`).
#[derive(Clone, Debug)]
pub struct UiRequest {
    pub name: String,
    pub source: Source,
    /// taille en px du SVG dessiné (sinon sa taille propre)
    pub size: Option<(u32, u32)>,
    /// région du SVG (x, y, w, h, dans ses unités) dessinée seule à `size`
    pub region: Option<[f32; 4]>,
    pub filters: Vec<Filter>,
    /// silhouette floue (ombre) si positif : écart type du flou en px de l'image ; en CSS, la
    /// valeur de flou de `filter: drop-shadow()` est déjà un écart type
    pub shadow: f32,
}

impl UiRequest {
    /// Fichier de `ui/` : `.ktx2` (BC7), `.svg` → dessiné à sa taille propre.
    pub fn new(path: &str) -> Self {
        Self {
            name: path.to_string(),
            source: Source::File(path.to_string()),
            size: None,
            region: None,
            filters: Vec::new(),
            shadow: 0.0,
        }
    }
    /// SVG de `ui/` dessiné à w × h px.
    pub fn svg(path: &str, w: u32, h: u32) -> Self {
        Self {
            size: Some((w, h)),
            ..Self::new(path)
        }
    }
    /// SVG écrit par le jeu, dessiné à w × h px.
    pub fn inline(name: &str, svg: String, w: u32, h: u32) -> Self {
        Self {
            name: name.to_string(),
            source: Source::Svg(svg),
            size: Some((w, h)),
            region: None,
            filters: Vec::new(),
            shadow: 0.0,
        }
    }
    /// PNG du programme (`include_bytes!`), à sa taille propre.
    pub fn png(name: &str, bytes: &'static [u8]) -> Self {
        Self {
            name: name.to_string(),
            source: Source::Png(bytes),
            size: None,
            region: None,
            filters: Vec::new(),
            shadow: 0.0,
        }
    }
    pub fn named(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }
    pub fn filter(mut self, f: Filter) -> Self {
        self.filters.push(f);
        self
    }
    pub fn shadow(mut self, sigma_px: f32) -> Self {
        self.shadow = sigma_px;
        self
    }
    pub fn region(mut self, r: [f32; 4]) -> Self {
        self.region = Some(r);
        self
    }
}

/// Partie d'une image : ce qu'elle montre (en px de l'image) et où le prendre dans les pages.
#[derive(Clone, Copy, Debug)]
pub struct Tile {
    /// partie visible, en px de l'image
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    /// uv de cette partie visible
    pub uv: [f64; 4],
    pub layer: u32,
}

#[derive(Clone, Debug)]
pub struct UiImage {
    pub width: f64,
    pub height: f64,
    /// marge ajoutée autour de l'image (px de l'image, de chaque côté) : étalement d'une ombre
    pub pad: f64,
    pub tiles: Vec<Tile>,
}

/// Images chargées, pas encore rangées : les planches à passer à `load_unit_atlas`, puis
/// `resolve` avec les `extras` de l'atlas.
pub struct UiSheets {
    pub sheets: Vec<Sheet>,
    layout: Vec<Layout>,
}

/// Place d'une image dans les planches : son nom, la première planche, sa taille, sa marge,
/// l'origine de chaque tuile.
struct Layout {
    name: String,
    first: usize,
    size: (f64, f64),
    pad: f64,
    origins: Vec<(u32, u32)>,
}

/// Images déjà préparées (SVG dessinés, textures lues), gardées d'un écran à l'autre : un
/// changement d'écran ne redessine que ce qui est nouveau.
#[derive(Default)]
pub struct ImageCache(HashMap<String, Cached>);

#[derive(Clone)]
struct Cached {
    sheets: Vec<Sheet>,
    size: (f64, f64),
    pad: f64,
    origins: Vec<(u32, u32)>,
}

/// Images de l'interface rangées dans les pages, par nom.
#[derive(Default)]
pub struct UiImages(HashMap<String, UiImage>);

impl UiImages {
    pub fn get(&self, name: &str) -> Option<&UiImage> {
        self.0.get(name)
    }
}

/// Lit les images demandées (dans l'ordre) ; `page` : taille maximale d'une tuile. Celles déjà
/// dans `cache` (même nom) n'en sont que recopiées.
pub async fn load_ui_images(assets: &Assets, requests: &[UiRequest], page: u32, cache: &mut ImageCache) -> Result<UiSheets, String> {
    let mut sheets = Vec::new();
    let mut layout = Vec::new();
    let mut files: HashMap<String, Vec<u8>> = HashMap::new();
    // les fichiers à lire, téléchargés ensemble (web)
    let paths: Vec<String> = requests
        .iter()
        .filter(|r| !cache.0.contains_key(&r.name))
        .filter_map(|r| match &r.source {
            Source::File(path) if path.ends_with(".svg") => Some(format!("ui/{path}")),
            Source::File(path) => Some(format!("ui/{}.ktx2", path.trim_end_matches(".ktx2"))),
            Source::Svg(_) | Source::Png(_) => None,
        })
        .collect();
    assets.prefetch(&paths).await;
    for r in requests {
        let first = sheets.len();
        if let Some(c) = cache.0.get(&r.name) {
            sheets.extend(c.sheets.iter().cloned());
            layout.push(Layout {
                name: r.name.clone(),
                first,
                size: c.size,
                pad: c.pad,
                origins: c.origins.clone(),
            });
            continue;
        }
        let svg = match &r.source {
            Source::Svg(text) => Some(text.as_bytes().to_vec()),
            Source::File(path) if path.ends_with(".svg") => {
                if !files.contains_key(path) {
                    files.insert(path.clone(), assets.read(&format!("ui/{path}")).await?);
                }
                Some(files[path].clone())
            }
            Source::File(_) | Source::Png(_) => None,
        };
        // image en RGBA : SVG dessiné ou PNG décodé
        let image = match (&r.source, svg) {
            (Source::Png(bytes), _) => Some(png_image(bytes).ok_or_else(|| format!("{} : PNG illisible", r.name))?),
            (_, Some(bytes)) => Some(rasterize_svg(&bytes, r.size, r.region).map_err(|e| format!("{} : {e}", r.name))?),
            _ => None,
        };
        if let Some(mut im) = image {
            apply_filters(&mut im, &r.filters);
            let mut pad = 0.0;
            if r.shadow > 0.0 {
                let p;
                (im, p) = silhouette(&im, r.shadow);
                pad = f64::from(p);
            }
            let size = (f64::from(im.width), f64::from(im.height));
            sheets.push(Sheet::Rgba(im));
            layout.push(Layout {
                name: r.name.clone(),
                first,
                size,
                pad,
                origins: vec![(0, 0)],
            });
        } else {
            let Source::File(path) = &r.source else { unreachable!() };
            let path = format!("ui/{}.ktx2", path.trim_end_matches(".ktx2"));
            let t = parse_ktx2(&assets.read(&path).await?).ok_or_else(|| format!("Texture illisible : {path}"))?;
            let size = (f64::from(t.width), f64::from(t.height));
            if !r.filters.is_empty() || r.shadow > 0.0 {
                // filtre CSS ou ombre d'une texture : décodée (petites images seulement), filtrée,
                // en RGBA ; l'ombre est floutée à une taille réduite (le flou efface le détail)
                let mut im = decode_bc7(&t);
                apply_filters(&mut im, &r.filters);
                let (mut size, mut pad) = (size, 0.0);
                if r.shadow > 0.0 {
                    let f = (r.shadow / 4.0).floor().max(1.0) as u32;
                    let p;
                    (im, p) = silhouette(&downscale(&im, f), r.shadow / f as f32);
                    size = (f64::from(im.width), f64::from(im.height));
                    pad = f64::from(p);
                }
                sheets.push(Sheet::Rgba(im));
                layout.push(Layout {
                    name: r.name.clone(),
                    first,
                    size,
                    pad,
                    origins: vec![(0, 0)],
                });
                let l = layout.last().expect("image rangée");
                cache.0.insert(
                    r.name.clone(),
                    Cached {
                        sheets: sheets[first..].to_vec(),
                        size: l.size,
                        pad: l.pad,
                        origins: l.origins.clone(),
                    },
                );
                continue;
            }
            let mut origins = Vec::new();
            for (x, y, tile) in split_bc7(t, page) {
                origins.push((x, y));
                sheets.push(Sheet::Bc7(tile));
            }
            layout.push(Layout {
                name: r.name.clone(),
                first,
                size,
                pad: 0.0,
                origins,
            });
        }
        let l = layout.last().expect("image rangée");
        cache.0.insert(
            r.name.clone(),
            Cached {
                sheets: sheets[first..].to_vec(),
                size: l.size,
                pad: l.pad,
                origins: l.origins.clone(),
            },
        );
    }
    Ok(UiSheets { sheets, layout })
}

impl UiSheets {
    /// Les images rangées : `extras` de l'atlas à partir de `offset` (place de la première).
    pub fn resolve(&self, extras: &[AtlasImage], offset: usize) -> UiImages {
        UiImages(self.layout.iter().map(|l| (l.name.clone(), l.resolve(extras, offset))).collect())
    }
}

impl Layout {
    fn resolve(&self, extras: &[AtlasImage], offset: usize) -> UiImage {
        let (w, h) = self.size;
        let n = self.origins.len();
        let tiles = self
            .origins
            .iter()
            .enumerate()
            .map(|(k, &(ox, oy))| {
                let im = &extras[offset + self.first + k];
                let (ox, oy) = (f64::from(ox), f64::from(oy));
                // partie intérieure : la moitié du chevauchement de chaque côté partagé
                let half = f64::from(OVERLAP / 2);
                let inner = |o: f64, size: f64, total: f64| {
                    let lo = if o > 0.0 { o + half } else { 0.0 };
                    let hi = if o + size < total { o + size - half } else { total };
                    (lo, hi)
                };
                let (x0, x1) = if n > 1 { inner(ox, im.width, w) } else { (0.0, w) };
                let (y0, y1) = if n > 1 { inner(oy, im.height, h) } else { (0.0, h) };
                let [u0, v0, u1, v1] = im.uv;
                let (du, dv) = ((u1 - u0) / im.width, (v1 - v0) / im.height);
                let u = |x: f64| u0 + (x - ox) * du;
                let v = |y: f64| v0 + (y - oy) * dv;
                // bords extérieurs rentrés d'un demi-texel : le voisin dans la page ne bave pas
                // (seulement ceux de l'image : entre deux tuiles, le chevauchement suffit)
                let edge = |at_edge: bool, d: f64| if at_edge { d / 2.0 } else { 0.0 };
                let uv = [
                    u(x0) + edge(x0 == 0.0, du),
                    v(y0) + edge(y0 == 0.0, dv),
                    u(x1) - edge(x1 == w, du),
                    v(y1) - edge(y1 == h, dv),
                ];
                Tile {
                    x0,
                    y0,
                    x1,
                    y1,
                    uv,
                    layer: im.layer,
                }
            })
            .collect();
        UiImage {
            width: w,
            height: h,
            pad: self.pad,
            tiles,
        }
    }
}

/// PNG → RGBA 8 bits (non prémultiplié), largeur, hauteur.
pub fn decode_png(png_bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(|e| log::warn!("PNG : {e}")).ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).map_err(|e| log::warn!("PNG : {e}")).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        log::warn!("PNG RGBA 8 bits attendu");
        return None;
    }
    buf.truncate(info.buffer_size());
    Some((buf, info.width, info.height))
}

/// PNG → image RGBA prémultipliée, à sa taille propre.
fn png_image(bytes: &[u8]) -> Option<RgbaImage> {
    let (mut pixels, width, height) = decode_png(bytes)?;
    for p in pixels.as_chunks_mut::<4>().0 {
        let a = u16::from(p[3]);
        for c in &mut p[..3] {
            *c = ((u16::from(*c) * a + 127) / 255) as u8;
        }
    }
    Some(RgbaImage { width, height, pixels })
}

/// SVG → image RGBA prémultipliée, à `size` px (étirée) ou à sa taille propre ; avec `region`
/// (x, y, w, h dans les unités du SVG), cette partie seule, étirée à `size`.
pub fn rasterize_svg(bytes: &[u8], size: Option<(u32, u32)>, region: Option<[f32; 4]>) -> Result<RgbaImage, String> {
    let tree = resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default()).map_err(|e| e.to_string())?;
    let s = tree.size();
    let [rx, ry, rw, rh] = region.unwrap_or([0.0, 0.0, s.width(), s.height()]);
    let (w, h) = size.unwrap_or((rw.ceil() as u32, rh.ceil() as u32));
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or("taille nulle")?;
    let (sx, sy) = (w as f32 / rw, h as f32 / rh);
    let t = resvg::tiny_skia::Transform::from_row(sx, 0.0, 0.0, sy, -rx * sx, -ry * sy);
    resvg::render(&tree, t, &mut pixmap.as_mut());
    // tiny-skia range déjà l'alpha prémultiplié, comme les pages RGBA
    Ok(RgbaImage {
        width: pixmap.width(),
        height: pixmap.height(),
        pixels: pixmap.take(),
    })
}

/// Filtres CSS, dans l'ordre, sur les couleurs (non prémultipliées).
fn apply_filters(im: &mut RgbaImage, filters: &[Filter]) {
    if filters.is_empty() {
        return;
    }
    for px in im.pixels.as_chunks_mut::<4>().0 {
        let a = f32::from(px[3]) / 255.0;
        if a == 0.0 {
            continue;
        }
        let mut c = [px[0], px[1], px[2]].map(|v| f32::from(v) / 255.0 / a);
        for f in filters {
            c = filter_color(*f, c);
        }
        for i in 0..3 {
            px[i] = (c[i].clamp(0.0, 1.0) * a * 255.0).round() as u8;
        }
    }
}

/// Un filtre CSS sur une couleur (0..1) : matrices de la spécification Filter Effects.
pub fn filter_color(f: Filter, [r, g, b]: [f32; 3]) -> [f32; 3] {
    let m = |m: [f32; 9]| {
        [
            m[0] * r + m[1] * g + m[2] * b,
            m[3] * r + m[4] * g + m[5] * b,
            m[6] * r + m[7] * g + m[8] * b,
        ]
    };
    match f {
        Filter::Brightness(v) => [r * v, g * v, b * v],
        Filter::Grayscale(v) => {
            let k = 1.0 - v.min(1.0);
            m([
                0.2126 + 0.7874 * k,
                0.7152 - 0.7152 * k,
                0.0722 - 0.0722 * k,
                0.2126 - 0.2126 * k,
                0.7152 + 0.2848 * k,
                0.0722 - 0.0722 * k,
                0.2126 - 0.2126 * k,
                0.7152 - 0.7152 * k,
                0.0722 + 0.9278 * k,
            ])
        }
        Filter::Sepia(v) => {
            let k = 1.0 - v.min(1.0);
            m([
                0.393 + 0.607 * k,
                0.769 - 0.769 * k,
                0.189 - 0.189 * k,
                0.349 - 0.349 * k,
                0.686 + 0.314 * k,
                0.168 - 0.168 * k,
                0.272 - 0.272 * k,
                0.534 - 0.534 * k,
                0.131 + 0.869 * k,
            ])
        }
        Filter::HueRotate(deg) => {
            let (sn, c) = deg.to_radians().sin_cos();
            m([
                0.213 + c * 0.787 - sn * 0.213,
                0.715 - c * 0.715 - sn * 0.715,
                0.072 - c * 0.072 + sn * 0.928,
                0.213 - c * 0.213 + sn * 0.143,
                0.715 + c * 0.285 + sn * 0.140,
                0.072 - c * 0.072 - sn * 0.283,
                0.213 - c * 0.213 - sn * 0.787,
                0.715 - c * 0.715 + sn * 0.715,
                0.072 + c * 0.928 + sn * 0.072,
            ])
        }
        Filter::Saturate(s) => m([
            0.213 + 0.787 * s,
            0.715 - 0.715 * s,
            0.072 - 0.072 * s,
            0.213 - 0.213 * s,
            0.715 + 0.285 * s,
            0.072 - 0.072 * s,
            0.213 - 0.213 * s,
            0.715 - 0.715 * s,
            0.072 + 0.928 * s,
        ]),
    }
}

/// Silhouette floue (blanche, prémultipliée) d'une image, flou d'écart type `sigma` px, avec une
/// marge de 3 écarts types autour. Renvoie l'image et sa marge.
fn silhouette(im: &RgbaImage, sigma: f32) -> (RgbaImage, u32) {
    let pad = (sigma * 3.0).ceil() as u32 + 1;
    let (w, h) = (im.width + 2 * pad, im.height + 2 * pad);
    let mut a = vec![0f32; (w * h) as usize];
    for y in 0..im.height {
        for x in 0..im.width {
            a[((y + pad) * w + x + pad) as usize] = f32::from(im.pixels[((y * im.width + x) * 4 + 3) as usize]) / 255.0;
        }
    }
    gaussian(&mut a, w as usize, h as usize, sigma);
    (
        RgbaImage {
            width: w,
            height: h,
            pixels: a.iter().flat_map(|&v| [(v * 255.0).round() as u8; 4]).collect(),
        },
        pad,
    )
}

/// Image réduite `f` fois (moyenne de chaque carré de f × f pixels ; les bords incomplets
/// comptent pour un pixel de plus).
fn downscale(im: &RgbaImage, f: u32) -> RgbaImage {
    if f <= 1 {
        return im.clone();
    }
    let (w, h) = (im.width.div_ceil(f), im.height.div_ceil(f));
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (mut sum, mut n) = ([0u32; 4], 0u32);
            for sy in y * f..((y + 1) * f).min(im.height) {
                for sx in x * f..((x + 1) * f).min(im.width) {
                    let o = ((sy * im.width + sx) * 4) as usize;
                    for (c, v) in sum.iter_mut().enumerate() {
                        *v += u32::from(im.pixels[o + c]);
                    }
                    n += 1;
                }
            }
            let o = ((y * w + x) * 4) as usize;
            for c in 0..4 {
                pixels[o + c] = (sum[c] / n.max(1)) as u8;
            }
        }
    }
    RgbaImage {
        width: w,
        height: h,
        pixels,
    }
}

/// Décode le premier niveau d'une texture BC7 (alpha prémultiplié) en image RGBA, à sa taille.
fn decode_bc7(t: &Bc7Texture) -> RgbaImage {
    let (pw, ph) = (t.pw as usize, t.ph as usize);
    let mut full = vec![0u8; pw * ph * 4];
    let data = &t.levels[0];
    for by in 0..ph / 4 {
        for bx in 0..pw / 4 {
            let o = (by * (pw / 4) + bx) * 16;
            let dst = (by * 4 * pw + bx * 4) * 4;
            bcdec_rs::bc7(&data[o..o + 16], &mut full[dst..], pw * 4);
        }
    }
    let (w, h) = (t.width as usize, t.height as usize);
    let mut pixels = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        pixels.extend_from_slice(&full[y * pw * 4..y * pw * 4 + w * 4]);
    }
    RgbaImage {
        width: t.width,
        height: t.height,
        pixels,
    }
}

/// Découpe une texture BC7 en tuiles d'au plus `page` px (chevauchement OVERLAP), sans décodage.
/// Renvoie l'origine (px) de chaque tuile dans l'image.
pub fn split_bc7(t: Bc7Texture, page: u32) -> Vec<(u32, u32, Bc7Texture)> {
    if t.pw <= page && t.ph <= page {
        return vec![(0, 0, t)];
    }
    let starts = |total: u32| {
        let mut v = vec![0];
        while v.last().unwrap() + page < total {
            v.push(v.last().unwrap() + page - OVERLAP);
        }
        v
    };
    let mut out = Vec::new();
    for &ty in &starts(t.ph) {
        for &tx in &starts(t.pw) {
            let (tw, th) = (page.min(t.pw - tx), page.min(t.ph - ty));
            let levels = t
                .levels
                .iter()
                .enumerate()
                .map(|(n, data)| {
                    // niveau n : blocs de 4 × 4 (16 octets), lignes de blocs de la largeur du niveau
                    let row = ((t.pw >> n) / 4) as usize * 16;
                    let (bx, by) = (((tx >> n) / 4) as usize, ((ty >> n) / 4) as usize);
                    let (bw, bh) = (((tw >> n) / 4) as usize, ((th >> n) / 4) as usize);
                    let mut v = Vec::with_capacity(bw * bh * 16);
                    for r in by..by + bh {
                        let o = r * row + bx * 16;
                        v.extend_from_slice(&data[o..o + bw * 16]);
                    }
                    v
                })
                .collect();
            let tile = Bc7Texture {
                width: t.width.saturating_sub(tx).min(tw),
                height: t.height.saturating_sub(ty).min(th),
                pw: tw,
                ph: th,
                levels,
            };
            out.push((tx, ty, tile));
        }
    }
    out
}

/// Dessine une image dans le rectangle (x, y, w, h) de l'écran, opacité `alpha`.
pub fn draw_image(out: &mut Vec<Instance>, im: &UiImage, x: f64, y: f64, w: f64, h: f64, alpha: f64) {
    draw_image_with(out, im, [x, y, w, h], [1.0, 1.0, 1.0, alpha], 0);
}

/// Dessine une image (marge d'ombre comprise autour du rectangle), couleur multipliée `mul`,
/// forme `shape` (`gpu::ELLIPSE` : découpée en rond).
pub fn draw_image_with(out: &mut Vec<Instance>, im: &UiImage, [x, y, w, h]: [f64; 4], mul: [f64; 4], shape: u32) {
    let (sx, sy) = (w / (im.width - 2.0 * im.pad), h / (im.height - 2.0 * im.pad));
    let (x, y) = (x - im.pad * sx, y - im.pad * sy);
    for t in &im.tiles {
        let p = pack_region(t.uv, t.layer | shape, mul, [0.0; 3]);
        push_quad(out, p, x + t.x0 * sx, y + t.y0 * sy, (t.x1 - t.x0) * sx, (t.y1 - t.y0) * sy);
    }
}

/// Dessine la partie `src` (x, y, w, h en px de l'image, image d'une seule tuile) dans `dst`.
pub fn draw_image_part(out: &mut Vec<Instance>, im: &UiImage, src: [f64; 4], dst: [f64; 4], mul: [f64; 4], shape: u32) {
    let Some(t) = im.tiles.first() else { return };
    let (du, dv) = ((t.uv[2] - t.uv[0]) / (t.x1 - t.x0), (t.uv[3] - t.uv[1]) / (t.y1 - t.y0));
    let [sx, sy, sw, sh] = src;
    let uv = [
        t.uv[0] + (sx - t.x0) * du,
        t.uv[1] + (sy - t.y0) * dv,
        t.uv[0] + (sx + sw - t.x0) * du,
        t.uv[1] + (sy + sh - t.y0) * dv,
    ];
    push_quad(out, pack_region(uv, t.layer | shape, mul, [0.0; 3]), dst[0], dst[1], dst[2], dst[3]);
}
