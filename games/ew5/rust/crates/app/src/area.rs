//! Zone réservée d'une page RGBA, remplie en cours de jeu : lettres du texte (`fonts.rs`),
//! dégradés de l'interface (`paint.rs`). L'image vide (`AreaImage::blank`) est rangée dans les
//! pages avec les autres images au chargement ; on y dessine ensuite à la demande, rangé en
//! étagères, et les pixels partent vers la carte graphique avec `upload`. Pleine, elle se vide
//! (`alloc` renvoie None : le cache de l'appelant se vide et redessine à la demande).

use crate::atlas::{pack_region, AtlasImage, RgbaImage, RGBA_ALIGN};
use crate::gpu::Renderer;

pub struct DynArea {
    size: u32,
    /// page, coin de la zone dans la page, taille de la page
    place: Option<(u32, u32, u32, u32)>,
    /// rangement en étagères : x, y, hauteur de l'étagère en cours
    shelf: (u32, u32, u32),
    /// pixels pas encore envoyés : x, y (dans la page), w, h
    pending: Vec<(u32, u32, u32, u32, Vec<u8>)>,
}

impl DynArea {
    pub fn new(size: u32) -> Self {
        Self {
            size,
            place: None,
            shelf: (0, 0, 0),
            pending: Vec::new(),
        }
    }

    /// Image vide à ranger dans les pages (avec les images en plus de `load_unit_atlas`).
    pub fn blank(&self) -> RgbaImage {
        RgbaImage {
            width: self.size,
            height: self.size,
            pixels: vec![0; (self.size * self.size * 4) as usize],
        }
    }

    /// Sa place dans les pages, une fois l'atlas chargé ; la zone repart vide.
    pub fn attach(&mut self, im: &AtlasImage, page: u32) {
        let pf = f64::from(page);
        self.place = Some((im.layer, (im.uv[0] * pf).round() as u32, (im.uv[1] * pf).round() as u32, page));
        self.reset();
    }

    pub fn attached(&self) -> bool {
        self.place.is_some()
    }

    pub fn reset(&mut self) {
        self.shelf = (0, 0, 0);
    }

    /// Place pour w × h pixels (coin dans la zone), ou None si elle est pleine. Places et tailles
    /// sur des multiples de 16 px : ce qui y est dessiné a ses niveaux de mipmap (`write`).
    pub fn alloc(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let (w, h) = (w.next_multiple_of(RGBA_ALIGN), h.next_multiple_of(RGBA_ALIGN));
        let (mut x, mut y, mut row) = self.shelf;
        if x + w > self.size {
            (x, y, row) = (0, y + row, 0);
        }
        if y + h > self.size || w > self.size {
            return None;
        }
        self.shelf = (x + w, y, row.max(h));
        Some((x, y))
    }

    /// Pixels RGBA prémultipliés à écrire en (x, y) de la zone (une place donnée par `alloc`) ;
    /// complétés de vide jusqu'à des multiples de 16 px, pour les niveaux de mipmap.
    pub fn write(&mut self, x: u32, y: u32, w: u32, h: u32, pixels: Vec<u8>) {
        let Some((_, ax, ay, _)) = self.place else { return };
        let (pw, ph) = (w.next_multiple_of(RGBA_ALIGN), h.next_multiple_of(RGBA_ALIGN));
        let mut padded = vec![0u8; (pw * ph * 4) as usize];
        for row in 0..h as usize {
            let (src, dst) = (row * w as usize * 4, row * pw as usize * 4);
            padded[dst..dst + w as usize * 4].copy_from_slice(&pixels[src..src + w as usize * 4]);
        }
        self.pending.push((ax + x, ay + y, pw, ph, padded));
    }

    /// Région encodée (uv, page) d'un rectangle de la zone, en pixels (fractionnaires possibles),
    /// avec sa couleur.
    pub fn region(&self, x: f64, y: f64, w: f64, h: f64, color: [f64; 4], shape: u32) -> Option<[u32; 4]> {
        let (layer, ax, ay, page) = self.place?;
        let pf = f64::from(page);
        let (u0, v0) = ((f64::from(ax) + x) / pf, (f64::from(ay) + y) / pf);
        Some(pack_region([u0, v0, u0 + w / pf, v0 + h / pf], layer | shape, color, [0.0; 3]))
    }

    /// Envoie à la carte graphique ce qui a été dessiné depuis la dernière fois.
    pub fn upload(&mut self, r: &Renderer) {
        let Some((layer, ..)) = self.place else { return };
        for (x, y, w, h, px) in self.pending.drain(..) {
            r.write_rgba(layer, x, y, w, h, &px);
        }
    }
}
