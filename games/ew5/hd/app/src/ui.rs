//! Images de l'interface : `.ktx2` (BC7, réencodés depuis les `.avif` des écrans Vue) et `.svg`
//! dessinés au chargement par `resvg`, à la taille où ils seront affichés. Elles sont rangées
//! dans les pages de texture avec le reste (`load_unit_atlas`, images en plus), et dessinées
//! comme n'importe quelle pièce : même appel de dessin que la bataille.
//!
//! Une image plus grande qu'une page (la carte du monde, 5120 × 2880) est découpée en tuiles :
//! le BC7 se découpe sans décodage, par blocs de 4 × 4, à des multiples de 64 px pour que les 5
//! niveaux de mipmap restent alignés. Les tuiles se chevauchent de 64 px et chacune n'affiche
//! que sa partie intérieure : le filtrage ne lit jamais le bord de la tuile (pas de couture).

use crate::assets::Assets;
use crate::atlas::{pack_region, parse_ktx2, AtlasImage, Bc7Texture, RgbaImage, Sheet};
use crate::draw::push_quad;
use crate::gpu::Instance;

/// Chevauchement des tuiles (multiple de 64 : alignement des mipmaps).
const OVERLAP: u32 = 64;

/// Image demandée : chemin dans `ui/` (`.avif` ou `.ktx2` → `.ktx2`, `.svg` → dessiné à
/// `size` px, ou à sa taille propre).
#[derive(Clone, Debug)]
pub struct UiRequest {
    pub path: String,
    pub size: Option<(u32, u32)>,
}

impl UiRequest {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
            size: None,
        }
    }
    pub fn svg(path: &str, w: u32, h: u32) -> Self {
        Self {
            path: path.to_string(),
            size: Some((w, h)),
        }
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
    pub tiles: Vec<Tile>,
}

/// Images chargées, pas encore rangées : les planches à passer à `load_unit_atlas`, puis
/// `resolve` avec les `extras` de l'atlas.
pub struct UiSheets {
    pub sheets: Vec<Sheet>,
    layout: Vec<Layout>,
}

/// Place d'une image dans les planches : la première, sa taille, l'origine de chaque tuile.
struct Layout {
    first: usize,
    size: (f64, f64),
    origins: Vec<(u32, u32)>,
}

/// Lit les images demandées (dans l'ordre) ; `page` : taille maximale d'une tuile.
pub async fn load_ui_images(assets: &Assets, requests: &[UiRequest], page: u32) -> Result<UiSheets, String> {
    let mut sheets = Vec::new();
    let mut layout = Vec::new();
    for r in requests {
        let first = sheets.len();
        if r.path.ends_with(".svg") {
            let im = rasterize_svg(&assets.read(&format!("ui/{}", r.path)).await?, r.size).map_err(|e| format!("{} : {e}", r.path))?;
            let size = (f64::from(im.width), f64::from(im.height));
            sheets.push(Sheet::Rgba(im));
            layout.push(Layout {
                first,
                size,
                origins: vec![(0, 0)],
            });
        } else {
            let path = format!("ui/{}.ktx2", r.path.trim_end_matches(".avif").trim_end_matches(".ktx2"));
            let t = parse_ktx2(&assets.read(&path).await?).ok_or_else(|| format!("Texture illisible : {path}"))?;
            let size = (f64::from(t.width), f64::from(t.height));
            let mut origins = Vec::new();
            for (x, y, tile) in split_bc7(t, page) {
                origins.push((x, y));
                sheets.push(Sheet::Bc7(tile));
            }
            layout.push(Layout { first, size, origins });
        }
    }
    Ok(UiSheets { sheets, layout })
}

impl UiSheets {
    /// Les images rangées : `extras` de l'atlas à partir de `offset` (place de la première).
    pub fn resolve(&self, extras: &[AtlasImage], offset: usize) -> Vec<UiImage> {
        self.layout
            .iter()
            .map(
                |Layout {
                     first,
                     size: (w, h),
                     origins,
                 }| {
                    let n = origins.len();
                    let tiles = origins
                        .iter()
                        .enumerate()
                        .map(|(k, &(ox, oy))| {
                            let im = &extras[offset + first + k];
                            let (ox, oy) = (f64::from(ox), f64::from(oy));
                            // partie intérieure : la moitié du chevauchement de chaque côté partagé
                            let half = f64::from(OVERLAP / 2);
                            let inner = |o: f64, size: f64, total: f64| {
                                let lo = if o > 0.0 { o + half } else { 0.0 };
                                let hi = if o + size < total { o + size - half } else { total };
                                (lo, hi)
                            };
                            let (x0, x1) = if n > 1 { inner(ox, im.width, *w) } else { (0.0, *w) };
                            let (y0, y1) = if n > 1 { inner(oy, im.height, *h) } else { (0.0, *h) };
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
                                u(x1) - edge(x1 == *w, du),
                                v(y1) - edge(y1 == *h, dv),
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
                        width: *w,
                        height: *h,
                        tiles,
                    }
                },
            )
            .collect()
    }
}

/// SVG → image RGBA prémultipliée, à `size` px (étirée) ou à sa taille propre.
pub fn rasterize_svg(bytes: &[u8], size: Option<(u32, u32)>) -> Result<RgbaImage, String> {
    let tree = resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default()).map_err(|e| e.to_string())?;
    let s = tree.size();
    let (w, h) = size.unwrap_or((s.width().ceil() as u32, s.height().ceil() as u32));
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or("taille nulle")?;
    let t = resvg::tiny_skia::Transform::from_scale(w as f32 / s.width(), h as f32 / s.height());
    resvg::render(&tree, t, &mut pixmap.as_mut());
    // tiny-skia range déjà l'alpha prémultiplié, comme les pages RGBA
    Ok(RgbaImage {
        width: pixmap.width(),
        height: pixmap.height(),
        pixels: pixmap.take(),
    })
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
    let (sx, sy) = (w / im.width, h / im.height);
    for t in &im.tiles {
        let p = pack_region(t.uv, t.layer, [1.0, 1.0, 1.0, alpha], [0.0; 3]);
        push_quad(out, p, x + t.x0 * sx, y + t.y0 * sy, (t.x1 - t.x0) * sx, (t.y1 - t.y0) * sy);
    }
}
