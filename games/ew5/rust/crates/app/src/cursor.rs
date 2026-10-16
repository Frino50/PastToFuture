//! Curseur de la souris aux couleurs du jeu, sur tous les écrans : un gantelet doré qui pointe
//! l'index, main ouverte sur un élément cliquable (`Ui::hot`), poing fermé tant que le bouton
//! gauche est enfoncé. Images dans le programme
//! (`crates/app/cursors/`, 144 px ; sources dans `games/ew5/art/curseur/`), à `SIZE` px logiques.
//!
//! - Sur PC, c'est le curseur du système (`Pointer`) : il suit la souris sans retard ; affiché en
//!   pixels de l'écran, il est réduit à SIZE × échelle de l'écran.
//! - Dans le navigateur, le jeu le dessine lui-même, par-dessus tout, à la fin de chaque image
//!   (`draw_soft`), et cache celui du système : un navigateur remplace un curseur de plus de 32 px
//!   par la flèche de base dès qu'il déborderait de la page (bas et droite de l'écran).

#[cfg(not(target_arch = "wasm32"))]
use winit::event::{MouseButton, WindowEvent};
#[cfg(not(target_arch = "wasm32"))]
use winit::event_loop::ActiveEventLoop;
#[cfg(not(target_arch = "wasm32"))]
use winit::window::{CustomCursor, Window};

use crate::bricks::Ui;
use crate::ui::UiRequest;

const NORMAL: &[u8] = include_bytes!("../cursors/pointer.png");
const HOT: &[u8] = include_bytes!("../cursors/pointer-hot.png");
const DOWN: &[u8] = include_bytes!("../cursors/pointer-down.png");
/// Taille du curseur (px logiques), et place du bout de l'index dans les images de 144 px.
const SIZE: f64 = 72.0;
const TIP: f64 = 8.0;
const SOURCE: f64 = 144.0;
/// Noms des images du curseur dessiné par le jeu (web).
const SOFT_NORMAL: &str = "cursor/pointer";
const SOFT_HOT: &str = "cursor/pointer-hot";
const SOFT_DOWN: &str = "cursor/pointer-down";

/// Images du curseur dessiné par le jeu, chargées avec chaque écran (web ; rien sur PC).
pub fn soft_requests() -> Vec<UiRequest> {
    if cfg!(target_arch = "wasm32") {
        vec![
            UiRequest::png(SOFT_NORMAL, NORMAL),
            UiRequest::png(SOFT_HOT, HOT),
            UiRequest::png(SOFT_DOWN, DOWN),
        ]
    } else {
        Vec::new()
    }
}

/// Dessine le curseur à la souris, par-dessus tout ce qui a été dessiné dans l'image (web ; rien
/// sur PC) : le poing si le bouton gauche est enfoncé, sinon la version du survol si un élément
/// cliquable a été survolé pendant l'image.
pub fn draw_soft(ui: &mut Ui) {
    if !cfg!(target_arch = "wasm32") || ui.input.mouse.is_none() {
        return;
    }
    let px = ui.begin_px();
    if let Some((x, y)) = ui.input.mouse {
        let tip = TIP / SOURCE * SIZE;
        let name = if ui.input.down {
            SOFT_DOWN
        } else if ui.hot() {
            SOFT_HOT
        } else {
            SOFT_NORMAL
        };
        ui.draw_named(name, [x - tip, y - tip, SIZE, SIZE], [1.0; 4], 0);
    }
    ui.end_px(px);
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Pointer {
    normal: CustomCursor,
    hot: CustomCursor,
    down: CustomCursor,
    /// sur un élément cliquable
    on_hot: bool,
    /// bouton gauche enfoncé (poing affiché, il l'emporte sur le survol)
    pressed: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl Pointer {
    /// Les trois curseurs, pour une fenêtre à cette échelle ; `None` si l'image est illisible.
    pub fn new(el: &ActiveEventLoop, scale: f64) -> Option<Self> {
        let px = (SIZE * scale).round().max(1.0) as u32;
        let make = |png: &[u8]| -> Option<CustomCursor> {
            let (rgba, w, h) = crate::ui::decode_png(png)?;
            let small = shrink(&rgba, w, h, px);
            let tip = (TIP / SOURCE * f64::from(px)).round() as u16;
            let source = CustomCursor::from_rgba(small, px as u16, px as u16, tip, tip)
                .map_err(|e| log::warn!("Curseur : {e}"))
                .ok()?;
            Some(el.create_custom_cursor(source))
        };
        Some(Self {
            normal: make(NORMAL)?,
            hot: make(HOT)?,
            down: make(DOWN)?,
            on_hot: false,
            pressed: false,
        })
    }

    /// Le curseur du moment sur la fenêtre (au démarrage).
    pub fn apply(&self, window: &Window) {
        let c = if self.pressed {
            &self.down
        } else if self.on_hot {
            &self.hot
        } else {
            &self.normal
        };
        window.set_cursor(c.clone());
    }

    /// Après chaque image : le curseur du survol sur un élément cliquable, le normal ailleurs.
    pub fn set_hot(&mut self, window: &Window, hot: bool) {
        if hot != self.on_hot {
            self.on_hot = hot;
            self.apply(window);
        }
    }

    /// Poing dès l'appui du bouton gauche, sans attendre l'image suivante ; refait les curseurs si
    /// l'échelle de l'écran change (fenêtre passée sur un autre écran).
    pub fn window_event(&mut self, el: &ActiveEventLoop, window: &Window, event: &WindowEvent) {
        let pressed = match event {
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => state.is_pressed(),
            // bouton relâché hors de la fenêtre : on ne le saura pas
            WindowEvent::Focused(false) | WindowEvent::CursorLeft { .. } => false,
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(mut p) = Self::new(el, *scale_factor) {
                    p.on_hot = self.on_hot;
                    p.pressed = self.pressed;
                    *self = p;
                    self.apply(window);
                }
                return;
            }
            _ => return,
        };
        if pressed != self.pressed {
            self.pressed = pressed;
            self.apply(window);
        }
    }
}

/// Réduit une image RGBA carrée de w × h à n × n : moyenne des pixels couverts par chaque pixel
/// d'arrivée (couleurs pondérées par leur opacité, pour ne pas assombrir les bords).
#[cfg(not(target_arch = "wasm32"))]
fn shrink(rgba: &[u8], w: u32, h: u32, n: u32) -> Vec<u8> {
    let (sx, sy) = (f64::from(w) / f64::from(n), f64::from(h) / f64::from(n));
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (x0, x1) = (f64::from(x) * sx, f64::from(x + 1) * sx);
            let (y0, y1) = (f64::from(y) * sy, f64::from(y + 1) * sy);
            let mut sum = [0.0f64; 4];
            let mut area = 0.0;
            for py in y0.floor() as u32..(y1.ceil() as u32).min(h) {
                let fy = (y1.min(f64::from(py + 1)) - y0.max(f64::from(py))).max(0.0);
                for px in x0.floor() as u32..(x1.ceil() as u32).min(w) {
                    let f = fy * (x1.min(f64::from(px + 1)) - x0.max(f64::from(px))).max(0.0);
                    let i = ((py * w + px) * 4) as usize;
                    let a = f64::from(rgba[i + 3]) / 255.0;
                    for c in 0..3 {
                        sum[c] += f * a * f64::from(rgba[i + c]);
                    }
                    sum[3] += f * a;
                    area += f;
                }
            }
            let a = if area > 0.0 { sum[3] / area } else { 0.0 };
            for c in 0..3 {
                let v = if sum[3] > 0.0 { sum[c] / sum[3] } else { 0.0 };
                out.push(v.round().clamp(0.0, 255.0) as u8);
            }
            out.push((a * 255.0).round().clamp(0.0, 255.0) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_decode_and_shrink() {
        for png in [NORMAL, HOT, DOWN] {
            let (rgba, w, h) = crate::ui::decode_png(png).expect("PNG lisible");
            assert_eq!((w, h), (144, 144));
            let small = shrink(&rgba, w, h, 45);
            assert_eq!(small.len(), 45 * 45 * 4);
            // le gantelet, au milieu, est opaque ; le coin en haut à droite, transparent
            let at = |x: usize, y: usize| small[(y * 45 + x) * 4 + 3];
            assert!(at(22, 22) > 128, "gantelet");
            assert_eq!(at(44, 0), 0, "coin vide");
        }
    }
}
