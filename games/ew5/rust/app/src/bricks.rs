//! Briques d'interface, portage de `src/ui/common/` : les écrans ne sont qu'un assemblage de ces
//! briques. Mêmes images, mêmes tailles et mêmes couleurs que les composants Vue ; les effets CSS
//! sont refaits par les formes du shader (`paint.rs`), des SVG calculés au chargement (filtres,
//! ombres : `ui.rs`) et des dégradés.
//!
//! Les briques (méthodes de `Ui`) : `menu_screen` (gabarit des écrans plein écran : fond bois,
//! poutres du titre et des boutons), `dialog` (fenêtre par-dessus l'écran), `panel` (panneau de
//! tôle bordé d'acier), `button` (bouton parchemin), `gear` et `gear_frame` (engrenages,
//! médaillons ronds), `medallion` (image en couches dans un anneau), `heading` (en-tête d'un
//! panneau), `board` et `tag` (plaques et étiquettes), `progress` (jauges).
//!
//! Interface « immédiate » : chaque image, l'écran appelle les briques avec leur place (en px de
//! la scène 1920 × 824, voir `Ui::begin`) ; un bouton dit s'il a été cliqué.

use crate::atlas::{AtlasImage, Sheet};
use crate::fonts::{rgb, Face, TextStyle, UiText};
use crate::gpu::{Instance, Renderer, View, ELLIPSE};
use crate::paint::{alpha, disc, fill, grow, push_rotated, snap, soft_disc, soft_rect, Color, Gradients, Rect, Stop};
use crate::ui::{
    draw_image_part, draw_image_with, filter_color, load_ui_images, Filter, ImageCache, UiImage, UiImages, UiRequest, UiSheets,
};

use crate::assets::Assets;

/// Scène des écrans : 1920 × 824 (21:9).
pub const SCENE_W: f64 = 1920.0;
pub const SCENE_H: f64 = 824.0;
/// Pixels par unité des SVG dessinés au chargement (nets jusqu'à une fenêtre de 3840 × 1648).
pub const RES: f64 = 2.0;

const INK: Color = [0x07 as f64 / 255.0, 0x08 as f64 / 255.0, 0x0a as f64 / 255.0, 1.0];
const STEEL: u32 = 0x8f959a;
const BLACK: Color = [0.0, 0.0, 0.0, 1.0];

/// Souris et clavier pour une image, en unités de la scène.
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub mouse: Option<(f64, f64)>,
    /// bouton gauche enfoncé, enfoncé pendant cette image, relâché pendant cette image
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
}

/// Aspect de l'engrenage d'un GearFrame : normal, choisi (doré), éteint, assombri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearLook {
    Normal,
    Selected,
    Off,
    Dim,
}

/// Fond du médaillon d'un GearFrame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    Color(Color),
    /// radial-gradient(circle at x% y%, …) : centre (fractions du médaillon), rayon jusqu'au
    /// coin le plus loin
    Radial(&'static [Stop], (f64, f64)),
}

/// Réglages d'un GearFrame : aspect de l'anneau, cadenas, fond et opacité du médaillon, anneau
/// orné à la place de l'engrenage.
#[derive(Clone, Copy, Debug)]
pub struct GearStyle {
    pub look: GearLook,
    pub locked: bool,
    pub ground: Option<Ground>,
    pub fade: f64,
    pub band: Option<Band>,
}

impl Default for GearStyle {
    fn default() -> Self {
        Self {
            look: GearLook::Normal,
            locked: false,
            ground: None,
            fade: 1.0,
            band: None,
        }
    }
}

impl GearStyle {
    pub fn look(look: GearLook) -> Self {
        Self { look, ..Self::default() }
    }
}

/// Anneau orné à la place de l'engrenage (écran Formation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// acier et or à quatre pointes (unités équipées)
    Crown,
    /// acier riveté (réserve)
    Studs,
    /// plaque à huit pans (boutons)
    Plate,
}

/// Anneau d'une case ronde (Medallion).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Steel,
    Gold,
    Red,
    /// rouge qui bat (danger)
    Danger,
}

/// Aspect d'une jauge (ProgressBar).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gauge {
    Gold,
    Life,
    Spawn,
    Mana,
    Loading,
}

/// Contenu d'un médaillon : couches d'images (noms des images chargées), du fond vers le
/// dessus, recadrées pour couvrir la case (portraits) ou étirées.
#[derive(Clone, Debug, Default)]
pub struct Layers<'a> {
    pub images: Vec<&'a str>,
    pub cover: bool,
}

/// En-tête d'un panneau (Heading).
#[derive(Clone, Debug)]
pub struct Heading {
    pub kicker: String,
    pub kicker_size: f64,
    pub title: String,
    pub size: f64,
    pub color: Color,
    pub tracking: f64,
    pub center: bool,
    pub title_gap: f64,
    pub rule: Option<RuleKind>,
    pub rule_color: Option<Color>,
    pub rule_gap: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKind {
    /// fondu vers la droite
    Left,
    /// fondu des deux côtés
    Center,
}

impl Heading {
    pub fn new(title: &str) -> Self {
        Self {
            kicker: String::new(),
            kicker_size: 19.0,
            title: title.to_string(),
            size: 46.0,
            color: rgb(0xffffff),
            tracking: 1.5,
            center: false,
            title_gap: 4.0,
            rule: None,
            rule_color: None,
            rule_gap: 12.0,
        }
    }
    pub fn kicker(mut self, k: &str) -> Self {
        self.kicker = k.to_string();
        self
    }
    pub fn rule(mut self, r: RuleKind) -> Self {
        self.rule = Some(r);
        self
    }
}

/// Texte cerclé d'encre (classe ew-ink).
pub fn ink(st: TextStyle) -> TextStyle {
    let c = rgb(0x1a0c03);
    st.shadow(2.0, 2.0, 0.0, c)
        .shadow(-1.0, -1.0, 0.0, c)
        .shadow(1.0, -1.0, 0.0, c)
        .shadow(-1.0, 1.0, 0.0, c)
}

/// Caractères dessinés en triangles (voir `Ui::label`).
const ARROWS: [char; 2] = ['◀', '▶'];
const ARROW_ADVANCE: f64 = 0.95;

/// Engrenage : côté de l'image (px), taille d'affichage pour laquelle l'ombre est calculée.
const GEAR_PX: u32 = 420;
const GEAR_NOMINAL: f32 = 150.0;
/// Anneaux ornés : côté de l'image (px) pour un GearFrame de 150.
const BAND_PX: u32 = 300;

/// Images dont les briques sont faites, avec leurs variantes.
pub fn brick_requests() -> Vec<UiRequest> {
    // le curseur dessiné par le jeu (web), sur tous les écrans
    let mut v = crate::cursor::soft_requests();
    for n in 1..=4 {
        let path = format!("frames/button-{n}.svg");
        let (w, h) = (540, 108);
        v.push(UiRequest::svg(&path, w, h).named(&format!("button-{n}")));
        v.push(
            UiRequest::svg(&path, w, h)
                .filter(Filter::Brightness(1.12))
                .named(&format!("button-{n}:hover")),
        );
        v.push(
            UiRequest::svg(&path, w, h)
                .filter(Filter::Grayscale(0.6))
                .filter(Filter::Brightness(0.7))
                .named(&format!("button-{n}:off")),
        );
        // drop-shadow(0 4px 3px) pour un bouton de 54 de haut : écart type 3 px × 108 / 54
        v.push(UiRequest::svg(&path, w, h).shadow(6.0).named(&format!("button-{n}:shadow")));
        // plaques des options (190 × 58) : valeur choisie dorée (drop-shadow 4 px et 7 px),
        // les autres assombries
        v.push(
            UiRequest::svg(&path, w, h)
                .filter(Filter::Brightness(0.55))
                .named(&format!("button-{n}:dim")),
        );
        for blur in [4, 7] {
            v.push(
                UiRequest::svg(&path, w, h)
                    .shadow(blur as f32 * 2.0)
                    .named(&format!("button-{n}:glow{blur}")),
            );
        }
    }
    let gear = |name: &str| UiRequest::svg("frames/gear.svg", GEAR_PX, GEAR_PX).named(name);
    let per_unit = GEAR_PX as f32 / GEAR_NOMINAL;
    v.push(gear("gear"));
    v.push(
        gear("gear:selected")
            .filter(Filter::Sepia(1.0))
            .filter(Filter::Saturate(2.4))
            .filter(Filter::Brightness(1.1)),
    );
    v.push(gear("gear:off").filter(Filter::Brightness(0.4)));
    v.push(gear("gear:dim").filter(Filter::Brightness(0.55)));
    v.push(gear("gear:shadow").shadow(3.0 * per_unit));
    v.push(gear("gear:glow").filter(Filter::Sepia(1.0)).shadow(4.0 * per_unit));
    // bordure d'acier : bandes de 40 unités du SVG (1360 × 1360), à 44 px (22 unités × RES)
    let border = |name: &str, r: [f32; 4], w: u32, h: u32| UiRequest::svg("frames/steel-border.svg", w, h).region(r).named(name);
    v.push(border("border-top", [0.0, 0.0, 1360.0, 40.0], 1496, 44));
    v.push(border("border-bottom", [0.0, 1320.0, 1360.0, 40.0], 1496, 44));
    v.push(border("border-left", [0.0, 40.0, 40.0, 1280.0], 44, 1408));
    v.push(border("border-right", [1320.0, 40.0, 40.0, 1280.0], 44, 1408));
    v.push(UiRequest::svg("frames/steel-plate.svg", 1600, 420).named("plate"));
    v.push(UiRequest::svg("frames/corner-bracket.svg", 88, 88).named("corner"));
    v.push(UiRequest::new("backgrounds/wood.ktx2").named("wood"));
    v.push(UiRequest::inline("lock", LOCK_SVG.to_string(), 68, 68));
    // flèches ◀ ▶ des boutons de marche (absentes des polices du jeu : le navigateur les prend
    // dans une police de secours)
    let tri = |pts: &str| {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><path d="{pts}" fill="#fff"/></svg>"##
        )
    };
    v.push(UiRequest::inline("arrow-left", tri("M10 0 L10 10 L0 5Z"), 48, 48));
    v.push(UiRequest::inline("arrow-right", tri("M0 0 L0 10 L10 5Z"), 48, 48));
    for band in [Band::Crown, Band::Studs, Band::Plate] {
        for look in [GearLook::Normal, GearLook::Selected, GearLook::Off] {
            v.push(UiRequest::inline(&band_name(band, look), band_svg(band, look), BAND_PX, BAND_PX));
        }
        v.push(
            UiRequest::inline(
                &format!("{}:shadow", band_name(band, GearLook::Normal)),
                band_svg(band, GearLook::Normal),
                BAND_PX,
                BAND_PX,
            )
            .shadow(6.0),
        );
        v.push(
            UiRequest::inline(
                &format!("{}:glow", band_name(band, GearLook::Normal)),
                band_svg(band, GearLook::Selected),
                BAND_PX,
                BAND_PX,
            )
            .shadow(8.0),
        );
    }
    v
}

/// Rivets des anneaux (repris du composant Vue).
const STUDS_RIVETS: &str = r#"<circle cx="88.2" cy="50.0" r="1.9" class="rivet"/><circle cx="83.1" cy="69.1" r="1.9" class="rivet"/><circle cx="69.1" cy="83.1" r="1.9" class="rivet"/><circle cx="50.0" cy="88.2" r="1.9" class="rivet"/><circle cx="30.9" cy="83.1" r="1.9" class="rivet"/><circle cx="16.9" cy="69.1" r="1.9" class="rivet"/><circle cx="11.8" cy="50.0" r="1.9" class="rivet"/><circle cx="16.9" cy="30.9" r="1.9" class="rivet"/><circle cx="30.9" cy="16.9" r="1.9" class="rivet"/><circle cx="50.0" cy="11.8" r="1.9" class="rivet"/><circle cx="69.1" cy="16.9" r="1.9" class="rivet"/><circle cx="83.1" cy="30.9" r="1.9" class="rivet"/>"#;
const PLATE_RIVETS: &str = r#"<circle cx="87.6" cy="65.2" r="1.7" class="rivet"/><circle cx="65.8" cy="87.3" r="1.7" class="rivet"/><circle cx="34.8" cy="87.6" r="1.7" class="rivet"/><circle cx="12.7" cy="65.8" r="1.7" class="rivet"/><circle cx="12.4" cy="34.8" r="1.7" class="rivet"/><circle cx="34.2" cy="12.7" r="1.7" class="rivet"/><circle cx="65.2" cy="12.4" r="1.7" class="rivet"/><circle cx="87.3" cy="34.2" r="1.7" class="rivet"/>"#;

const LOCK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="34" height="34" viewBox="0 0 24 24" fill="#5b5148" stroke="#0b0908" stroke-width="1.5" stroke-linejoin="round"><path d="M8 11V8a4 4 0 0 1 8 0v3" fill="none" stroke="#7a6f63" stroke-width="2.5"/><rect x="5" y="11" width="14" height="10" rx="1"/></svg>"##;

fn band_name(band: Band, look: GearLook) -> String {
    let look = match look {
        GearLook::Selected => "selected",
        GearLook::Off | GearLook::Dim => "off",
        GearLook::Normal => "normal",
    };
    format!("band-{band:?}:{look}").to_lowercase()
}

/// Anneaux ornés de GearFrame (dessin SVG du composant Vue, styles en ligne).
fn band_svg(band: Band, look: GearLook) -> String {
    let (steel, gold) = match look {
        GearLook::Selected => ("#ffd23f", "#fff3b0"),
        GearLook::Off | GearLook::Dim => ("#4a4f54", "#6b5a2c"),
        GearLook::Normal => ("#8f959a", "#d9a93a"),
    };
    let style = format!(
        ".steel{{fill:{steel};stroke:#07080a;stroke-width:1.4;stroke-linejoin:round}}\
         .wide{{fill:none;stroke:{steel};stroke-width:7;filter:url(#o)}}\
         .gold{{fill:{gold};stroke:#07080a;stroke-width:1.4;stroke-linejoin:round}}\
         .line{{fill:none;stroke-width:1.3;stroke:{gold}}}\
         .groove{{fill:none;stroke:#4b5055;stroke-width:1.2}}\
         .ticks{{fill:none;stroke:#2c3034;stroke-width:3;stroke-dasharray:0.7 3.3;opacity:0.75}}\
         .fine{{stroke-width:5;stroke-dasharray:0.5 9.5;opacity:0.5}}\
         .hi{{fill:none;stroke:#fff;stroke-width:1.1;stroke-linecap:round;opacity:0.6}}\
         .lo{{fill:none;stroke:#000;stroke-width:1.3;stroke-linecap:round;opacity:0.45}}\
         .scratch{{fill:none;stroke:#23272a;stroke-width:0.7;stroke-linecap:round;opacity:0.8}}\
         .rivet{{fill:#dfe3e5;stroke:#07080a;stroke-width:0.9}}"
    );
    let body = match band {
        Band::Crown => {
            let points: String = (0..8)
                .map(|i| {
                    let (d, class) = if i % 2 == 0 {
                        ("M50 1.5 L55 9.5 L50 14 L45 9.5Z", "gold")
                    } else {
                        ("M50 6.5 L53 11 L50 13.5 L47 11Z", "steel")
                    };
                    format!(r#"<path transform="rotate({} 50 50)" d="{d}" class="{class}"/>"#, i * 45)
                })
                .collect();
            format!(
                r#"<circle cx="50" cy="50" r="38.5" class="steel wide"/>{points}<circle cx="50" cy="50" r="38.5" class="ticks"/><path d="M9.1 50 A40.9 40.9 0 0 1 90.9 50" class="hi"/><path d="M13.9 50 A36.1 36.1 0 0 0 86.1 50" class="lo"/><path d="M22 26 l4 -3 M73 79 l5 -2 M80 31 l-3 -4 M19 68 l3 4 M61 12.5 l4 1.5" class="scratch"/><circle cx="50" cy="50" r="42" class="line"/><circle cx="50" cy="50" r="35" class="line"/>"#
            )
        }
        Band::Studs => format!(
            r#"<circle cx="50" cy="50" r="38.2" class="steel wide"/><circle cx="50" cy="50" r="38.2" class="groove"/><circle cx="50" cy="50" r="38.2" class="ticks fine"/><path d="M9.4 50 A40.6 40.6 0 0 1 90.6 50" class="hi"/><path d="M14.2 50 A35.8 35.8 0 0 0 85.8 50" class="lo"/><path d="M22 26 l4 -3 M73 79 l5 -2 M80 31 l-3 -4 M19 68 l3 4 M61 12.5 l4 1.5" class="scratch"/>{}"#,
            STUDS_RIVETS
        ),
        Band::Plate => format!(
            r#"<path fill-rule="evenodd" class="steel" d="M92.7,67.2 L68.0,92.3 L32.8,92.7 L7.7,68.0 L7.3,32.8 L32.0,7.7 L67.2,7.3 L92.3,32.0Z M50 16 a34 34 0 1 0 0.01 0Z"/><circle cx="50" cy="50" r="34.8" class="line"/><circle cx="50" cy="50" r="37.5" class="groove"/><path d="M14 36 L36 14 M64 14 L86 36" class="hi"/><path d="M14 64 L36 86 M64 86 L86 64" class="lo"/><path d="M24 30 l5 -4 M70 80 l6 -3 M78 24 l-3 -5 M22 74 l4 3" class="scratch"/>{}"#,
            PLATE_RIVETS
        ),
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100"><defs><style>{style}</style><filter id="o" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="0" stdDeviation="0.4" flood-color="#07080a"/><feDropShadow dx="0" dy="0" stdDeviation="0.4" flood-color="#07080a"/></filter></defs>{body}</svg>"##
    )
}

/// Ce qu'il faut charger pour l'interface, avant de connaître sa place dans les pages : le texte,
/// les dégradés et les images (`take_sheets` à ranger avec `load_unit_atlas`, puis `finish`).
pub struct UiLoad {
    ui: Ui,
}

impl UiLoad {
    /// Les images des briques et celles de l'écran (`extra`).
    pub async fn new(assets: &Assets, extra: Vec<UiRequest>, page: u32) -> Result<Self, String> {
        let mut ui = Ui::new(UiText::load(assets).await?);
        ui.reload(assets, extra, page, &mut ImageCache::default()).await?;
        Ok(Self { ui })
    }

    /// Les planches à ranger dans les pages, dans cet ordre : zone des lettres, zone des
    /// dégradés, images.
    pub fn take_sheets(&mut self) -> Vec<Sheet> {
        self.ui.take_sheets()
    }

    /// L'interface prête, une fois les planches rangées : `extras[offset..]` sont les leurs.
    pub fn finish(mut self, extras: &[AtlasImage], offset: usize, rgba_page: u32) -> Ui {
        self.ui.attach(extras, offset, rgba_page);
        self.ui
    }
}

/// État gardé pendant un passage en px CSS (`Ui::begin_px`).
pub struct PxMode {
    k: f64,
    size: (f64, f64),
    mouse: Option<(f64, f64)>,
    press: Option<(f64, f64)>,
    start: usize,
}

/// L'interface : ses images, son texte, et ce qui est dessiné pendant l'image en cours.
pub struct Ui {
    pub images: UiImages,
    /// images chargées pour le prochain écran, pas encore rangées dans les pages
    pending: Option<UiSheets>,
    pub text: UiText,
    pub grad: Gradients,
    /// pièces de l'image en cours
    pub out: Vec<Instance>,
    /// pixels réels par unité de la scène
    pub k: f64,
    /// taille de la fenêtre en unités de la scène (au moins 1920 × 824 sur un des côtés)
    pub w: f64,
    pub h: f64,
    /// taille de la fenêtre en pixels réels
    px: (f64, f64),
    /// pixels réels par px CSS (`k / dpr` : px CSS par unité)
    pub dpr: f64,
    pub input: Input,
    /// où le bouton gauche a été enfoncé
    press: Option<(f64, f64)>,
    /// temps écoulé (s), pour les animations, et durée de l'image en cours
    pub time: f64,
    pub dt: f64,
    /// message qui s'efface en haut des écrans de menu, et son début
    toast: Option<(String, f64)>,
    /// intérieur des panneaux dessinés pendant l'image (fond d'un médaillon transparent)
    panels: Vec<Rect>,
    /// le pointeur est sur un élément cliquable pendant cette image (`hot`)
    hot: std::cell::Cell<bool>,
}

impl Ui {
    /// Interface sans images (`reload` puis `attach` les donnent).
    pub fn new(text: UiText) -> Self {
        Ui {
            images: UiImages::default(),
            pending: None,
            text,
            grad: Gradients::default(),
            out: Vec::new(),
            k: 1.0,
            w: SCENE_W,
            h: SCENE_H,
            px: (SCENE_W, SCENE_H),
            dpr: 1.0,
            input: Input::default(),
            press: None,
            time: 0.0,
            dt: 0.0,
            toast: None,
            panels: Vec::new(),
            hot: std::cell::Cell::new(false),
        }
    }

    /// Prépare les images des briques et celles d'un écran (`extra`), à ranger dans les pages :
    /// `take_sheets`, puis `attach` une fois l'atlas fait.
    pub async fn reload(&mut self, assets: &Assets, extra: Vec<UiRequest>, page: u32, cache: &mut ImageCache) -> Result<(), String> {
        let mut requests = brick_requests();
        for r in extra {
            if requests.iter().all(|q| q.name != r.name) {
                requests.push(r);
            }
        }
        self.pending = Some(load_ui_images(assets, &requests, page, cache).await?);
        Ok(())
    }

    /// Les planches à ranger dans les pages, dans cet ordre : zone des lettres, zone des
    /// dégradés, images de `reload`.
    pub fn take_sheets(&mut self) -> Vec<Sheet> {
        let mut v = vec![Sheet::Rgba(self.text.area.blank()), Sheet::Rgba(self.grad.area.blank())];
        if let Some(p) = &mut self.pending {
            v.extend(std::mem::take(&mut p.sheets));
        }
        v
    }

    /// Les planches rangées : `extras[offset..]` sont celles de `take_sheets`, pages RGBA de
    /// `rgba_page`. Lettres et dégradés repartent de zéro.
    pub fn attach(&mut self, extras: &[AtlasImage], offset: usize, rgba_page: u32) {
        self.text.attach(&extras[offset], rgba_page);
        self.grad.attach(&extras[offset + 1], rgba_page);
        if let Some(p) = self.pending.take() {
            self.images = p.resolve(extras, offset + 2);
        }
    }

    /// Début d'une image dans une fenêtre de w × h pixels réels (`dpr` pixels réels par px) :
    /// la scène 1920 × 824 y tient entière, sans bandes (le côté en trop s'allonge).
    pub fn begin(&mut self, w: f64, h: f64, dpr: f64, input: Input, dt: f64) {
        let (lw, lh) = (w / dpr, h / dpr);
        let s = (lw / SCENE_W).min(lh / SCENE_H);
        self.k = s * dpr;
        (self.w, self.h) = (lw / s, lh / s);
        self.px = (w, h);
        self.dpr = dpr;
        if input.pressed {
            self.press = input.mouse;
        }
        self.input = input;
        self.time += dt;
        self.dt = dt;
        self.out.clear();
        self.panels.clear();
        self.hot.set(false);
    }

    /// Fin de l'image : lettres et dégradés nouveaux envoyés, pièces passées au rendu.
    pub fn end(&mut self, r: &mut Renderer) -> View {
        // le curseur dessiné par le jeu (web), au-dessus de tout
        crate::cursor::draw_soft(self);
        self.text.upload(r);
        self.grad.area.upload(r);
        r.data.clear();
        r.data.append(&mut self.out);
        if self.input.released {
            self.press = None;
        }
        let (w, h) = self.px;
        View {
            sx: (2.0 * self.k / w) as f32,
            sy: (-2.0 * self.k / h) as f32,
            ox: -1.0,
            oy: 1.0,
        }
    }

    /// Rend plus transparent tout ce qui a été dessiné depuis `start` (`ui.out.len()` noté avant) :
    /// opacité CSS d'un groupe.
    pub fn fade_since(&mut self, start: usize, f: f64) {
        for p in &mut self.out[start..] {
            let a = f64::from(p.mul >> 24) * f;
            p.mul = (p.mul & 0x00ff_ffff) | ((a.round().clamp(0.0, 255.0) as u32) << 24);
        }
    }

    /// Message qui s'efface en haut de l'écran de menu (UtilityManager.messagePop).
    pub fn clear_toast(&mut self) {
        self.toast = None;
    }

    pub fn toast(&mut self, text: &str) {
        self.toast = Some((text.to_string(), self.time));
    }

    /// Le message, s'il y en a un : 100 images à 22 par seconde, puis fondu de 0,9 s ; en px
    /// de la fenêtre, à 13 % de sa hauteur.
    pub fn draw_toast(&mut self) {
        let Some((text, since)) = self.toast.clone() else { return };
        let t = self.time - since - 100.0 / 22.0;
        if t >= 0.9 {
            self.toast = None;
            return;
        }
        let px = self.begin_px();
        let size = (self.w * 0.022).clamp(16.0, 34.0);
        let st = ink(TextStyle::new(Face::TextBold, size, rgb(0xffe08a)));
        let (_, base) = self.text.line_box(Face::TextBold, size, None);
        let start = self.out.len();
        let w = self.measure(&st, &text);
        let x = (self.w - w) / 2.0;
        self.label(&st, &text, x, self.h * 0.13 + base);
        if t > 0.0 {
            self.fade_since(start, 1.0 - t / 0.9);
        }
        self.end_px(px);
    }

    /// Unités de la scène par px CSS : les tailles données en px de la fenêtre.
    pub fn css(&self) -> f64 {
        self.dpr / self.k
    }

    /// Passe en px CSS (éléments non mis à l'échelle de la scène, comme une fenêtre `scaled:
    /// false`) : une unité vaut un px de la fenêtre jusqu'à `end_px`.
    pub fn begin_px(&mut self) -> PxMode {
        let css = self.css();
        let saved = PxMode {
            k: self.k,
            size: (self.w, self.h),
            mouse: self.input.mouse,
            press: self.press,
            start: self.out.len(),
        };
        let to_px = |p: Option<(f64, f64)>| p.map(|(x, y)| (x / css, y / css));
        self.k = self.dpr;
        (self.w, self.h) = (self.w / css, self.h / css);
        self.input.mouse = to_px(self.input.mouse);
        self.press = to_px(self.press);
        saved
    }

    /// Retour aux unités de la scène ; ce qui a été dessiné en px est remis à l'échelle.
    pub fn end_px(&mut self, m: PxMode) {
        let z = m.k / self.k;
        self.scale_since(m.start, (0.0, 0.0), 1.0 / z);
        self.k = m.k;
        (self.w, self.h) = m.size;
        self.input.mouse = m.mouse;
        self.press = m.press;
    }

    /// Agrandit `z` fois, autour du point `o`, tout ce qui a été dessiné depuis `start`
    /// (transform: scale d'un groupe).
    pub fn scale_since(&mut self, start: usize, (ox, oy): (f64, f64), z: f64) {
        let (ox, oy, z) = (ox as f32, oy as f32, z as f32);
        for p in &mut self.out[start..] {
            for v in &mut p.m[..4] {
                *v *= z;
            }
            p.m[4] = ox + (p.m[4] - ox) * z;
            p.m[5] = oy + (p.m[5] - oy) * z;
        }
    }

    /// Coupe à `r` tout ce qui a été dessiné depuis `start` (overflow: hidden) : pièces droites
    /// seulement (texte, images, aplats), leur texture recadrée avec elles.
    pub fn clip_since(&mut self, start: usize, [cx, cy, cw, ch]: Rect) {
        let (cx, cy, cx1, cy1) = (cx as f32, cy as f32, (cx + cw) as f32, (cy + ch) as f32);
        let uv = |v: u32| [(v & 0xffff) as f32 / 65535.0, (v >> 16) as f32 / 65535.0];
        let pack = |u: f32, v: f32| ((u.clamp(0.0, 1.0) * 65535.0).round() as u32) | (((v.clamp(0.0, 1.0) * 65535.0).round() as u32) << 16);
        self.out.splice(
            start..,
            self.out[start..]
                .iter()
                .filter_map(|p| {
                    let [w, b, c, h, x, y] = p.m;
                    if b != 0.0 || c != 0.0 || w <= 0.0 || h <= 0.0 {
                        return Some(*p);
                    }
                    let (x0, y0, x1, y1) = (x.max(cx), y.max(cy), (x + w).min(cx1), (y + h).min(cy1));
                    if x1 <= x0 || y1 <= y0 {
                        return None;
                    }
                    // les formes (disque, bord flou) se calculent sur la pièce entière : gardées
                    if (p.add >> 24) >= 64 && (x0, y0, x1, y1) != (x, y, x + w, y + h) {
                        return Some(*p);
                    }
                    let ([u0, v0], [u1, v1]) = (uv(p.uv0), uv(p.uv1));
                    let fu = |t: f32| u0 + (u1 - u0) * (t - x) / w;
                    let fv = |t: f32| v0 + (v1 - v0) * (t - y) / h;
                    let mut q = *p;
                    q.m = [x1 - x0, 0.0, 0.0, y1 - y0, x0, y0];
                    q.uv0 = pack(fu(x0), fv(y0));
                    q.uv1 = pack(fu(x1), fv(y1));
                    Some(q)
                })
                .collect::<Vec<_>>(),
        );
    }

    /// Ombre intérieure d'un cadre de portrait, par-dessus l'image : inset 0 0 0 3px #07080a,
    /// inset 0 0 26px rgba(0, 0, 0, 0.75).
    pub fn frame_shade(&mut self, inner: Rect) {
        crate::paint::inset_shadow(&mut self.grad, &mut self.out, inner, 13.0, [0.0, 0.0, 0.0, 0.75]);
        let ink = rgb(0x07080a);
        let [x, y, w, h] = inner;
        for side in [
            [x, y, w, 3.0],
            [x, y + h - 3.0, w, 3.0],
            [x, y + 3.0, 3.0, h - 6.0],
            [x + w - 3.0, y + 3.0, 3.0, h - 6.0],
        ] {
            self.fill(side, ink);
        }
    }

    /// Survol d'un médaillon (filter: brightness(1.15)) : voile clair sur le disque.
    pub fn lighten_disc(&mut self, cx: f64, cy: f64, r: f64) {
        disc(&mut self.out, cx, cy, r, [1.0, 1.0, 1.0, 0.1]);
    }

    pub fn image(&self, name: &str) -> Option<&UiImage> {
        self.images.get(name)
    }

    /// Le pointeur est-il sur le rectangle ? Seuls les éléments cliquables le demandent : le
    /// pointeur y prend le curseur du survol (`hot`).
    pub fn hovered(&self, [x, y, w, h]: Rect) -> bool {
        let on = self
            .input
            .mouse
            .is_some_and(|(mx, my)| mx >= x && mx < x + w && my >= y && my < y + h);
        if on {
            self.hot.set(true);
        }
        on
    }

    /// Clic : bouton relâché sur le rectangle, après y avoir été enfoncé.
    pub fn clicked(&self, r: Rect) -> bool {
        let inside = |p: Option<(f64, f64)>| p.is_some_and(|(mx, my)| mx >= r[0] && mx < r[0] + r[2] && my >= r[1] && my < r[1] + r[3]);
        if inside(self.input.mouse) {
            self.hot.set(true);
        }
        self.input.released && inside(self.input.mouse) && inside(self.press)
    }

    /// Le pointeur est-il sur un élément cliquable, dans l'image qui vient d'être dessinée ?
    pub fn hot(&self) -> bool {
        self.hot.get()
    }

    /// Dessine l'image chargée `name` dans `r`, couleur multipliée `mul`, forme `shape`.
    pub fn draw_named(&mut self, name: &str, r: Rect, mul: Color, shape: u32) {
        if let Some(im) = self.images.get(name) {
            draw_image_with(&mut self.out, im, r, mul, shape);
        }
    }

    /// Texte sur une ligne, ligne de base en y ; renvoie sa largeur. Les flèches ◀ ▶ sont
    /// dessinées en triangles.
    pub fn label(&mut self, st: &TextStyle, s: &str, x: f64, y: f64) -> f64 {
        if !s.contains(ARROWS) {
            return self.text.draw(&mut self.out, st, s, x, y, self.k);
        }
        let mut pen = x;
        for part in s.split_inclusive(ARROWS) {
            let (word, arrow) = match part.char_indices().last() {
                Some((at, c)) if ARROWS.contains(&c) => (&part[..at], Some(c)),
                _ => (part, None),
            };
            pen += self.text.draw(&mut self.out, st, word, pen, y, self.k);
            if let Some(c) = arrow {
                // ◀ ▶ de la police de secours : avance de 0,95 em, triangle de 0,8 em
                let (adv, side) = (ARROW_ADVANCE * st.size, 0.8 * st.size);
                let name = if c == '◀' { "arrow-left" } else { "arrow-right" };
                let r = [pen + (adv - side) / 2.0, y - 0.75 * st.size, side, side];
                self.draw_named(name, r, st.color, 0);
                pen += adv;
            }
        }
        pen - x
    }

    /// Largeur d'un texte (flèches ◀ ▶ comprises).
    pub fn measure(&self, st: &TextStyle, s: &str) -> f64 {
        let arrows = s.chars().filter(|c| ARROWS.contains(c)).count() as f64;
        let rest: String = s.chars().filter(|c| !ARROWS.contains(c)).collect();
        self.text.measure(st, &rest) + arrows * ARROW_ADVANCE * st.size
    }

    /// Texte centré dans le rectangle (ligne normale centrée en hauteur).
    pub fn label_centered(&mut self, st: &TextStyle, s: &str, r: Rect) {
        let w = self.measure(st, s);
        let (lh, base) = self.text.line_box(st.face, st.size, None);
        let y = r[1] + (r[3] - lh) / 2.0 + base;
        self.label(st, s, r[0] + (r[2] - w) / 2.0, y);
    }

    pub fn fill(&mut self, r: Rect, color: Color) {
        fill(&mut self.out, self.k, r, color);
    }

    /// Cadres de box-shadow sans flou autour d'un rectangle : (épaisseur, couleur), du premier
    /// (dessus) au dernier, comme en CSS.
    fn rings(&mut self, r: Rect, rings: &[(f64, Color)]) {
        for &(d, c) in rings.iter().rev() {
            fill(&mut self.out, self.k, grow(r, d), c);
        }
    }

    /// Cadres de box-shadow d'une couleur `0xrrggbb` chacun (voir `rings`).
    pub fn board_rings(&mut self, r: Rect, rings: &[(f64, u32)]) {
        for &(d, c) in rings.iter().rev() {
            fill(&mut self.out, self.k, grow(r, d), rgb(c));
        }
    }

    // --- Panel ------------------------------------------------------------------------------

    /// Panneau de tôle bordé d'acier, une équerre à chaque coin (Panel). `r` : sa boîte,
    /// bordure de 22 comprise.
    pub fn panel(&mut self, r: Rect) {
        let k = self.k;
        let [x, y, w, h] = snap(r, k);
        // filter: drop-shadow(0 8px 10px rgba(0, 0, 0, 0.75)) : écart type 10, bord étalé sur ± 20
        soft_rect(&mut self.out, k, [x, y + 8.0, w, h], 20.0, [0.0, 0.0, 0.0, 0.75]);
        let inner = [x + 22.0, y + 22.0, w - 44.0, h - 44.0];
        self.panels.push(inner);
        fill(&mut self.out, k, inner, rgb(0x1c1f22));
        // fond : steel-plate.svg, center / cover
        if let Some(plate) = self.images.get("plate") {
            let (pw, ph) = (plate.width, plate.height);
            let s = (inner[2] / pw).max(inner[3] / ph);
            let (sw, sh) = (inner[2] / s, inner[3] / s);
            draw_image_part(&mut self.out, plate, [(pw - sw) / 2.0, (ph - sh) / 2.0, sw, sh], inner, [1.0; 4], 0);
        }
        self.border(x, y, w, h);
        for n in 0..4 {
            let left = n == 0 || n == 3;
            let top = n <= 1;
            // left / right / top / bottom: -26px, comptés depuis l'intérieur de la bordure
            let cx = if left { x + 22.0 - 26.0 } else { x + w - 22.0 + 26.0 - 44.0 };
            let cy = if top { y + 22.0 - 26.0 } else { y + h - 22.0 + 26.0 - 44.0 };
            if let Some(im) = self.images.get("corner") {
                let t = &im.tiles[0];
                let p = crate::atlas::pack_region(t.uv, t.layer, [1.0; 4], [0.0; 3]);
                push_rotated(&mut self.out, p, [cx, cy, 44.0, 44.0], f64::from(n) * 90.0);
            }
        }
    }

    /// Le fond du dernier panneau sous le disque inscrit dans `r`, opacité `a` : ce qui est
    /// dessiné dessous paraît à 1 − `a` (opacité d'un groupe opaque posé sur un panneau).
    fn backdrop(&mut self, r: Rect, a: f64) {
        let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        let Some(inner) = self
            .panels
            .iter()
            .rev()
            .copied()
            .find(|p| cx >= p[0] && cx < p[0] + p[2] && cy >= p[1] && cy < p[1] + p[3])
        else {
            return;
        };
        disc(&mut self.out, cx, cy, r[2] / 2.0, alpha(rgb(0x1c1f22), a));
        if let Some(plate) = self.images.get("plate") {
            // même cadrage que le fond du panneau (center / cover)
            let (pw, ph) = (plate.width, plate.height);
            let s = (inner[2] / pw).max(inner[3] / ph);
            let (ox, oy) = ((pw - inner[2] / s) / 2.0, (ph - inner[3] / s) / 2.0);
            let src = [ox + (r[0] - inner[0]) / s, oy + (r[1] - inner[1]) / s, r[2] / s, r[3] / s];
            draw_image_part(&mut self.out, plate, src, r, [1.0, 1.0, 1.0, a], ELLIPSE);
        }
    }

    /// border-image: url(steel-border.svg) 40 / 22px round : coins de 22, bords répétés en
    /// un nombre entier de motifs, étirés pour tomber juste.
    fn border(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let (b, s) = (22.0, 44.0);
        let edge = 1408.0;
        let tile = edge * b / s;
        let (top, bottom, left, right) = ("border-top", "border-bottom", "border-left", "border-right");
        let mut part = |name: &str, src: Rect, dst: Rect| {
            if let Some(im) = self.images.get(name) {
                draw_image_part(&mut self.out, im, src, dst, [1.0; 4], 0);
            }
        };
        part(top, [0.0, 0.0, s, s], [x, y, b, b]);
        part(top, [s + edge, 0.0, s, s], [x + w - b, y, b, b]);
        part(bottom, [0.0, 0.0, s, s], [x, y + h - b, b, b]);
        part(bottom, [s + edge, 0.0, s, s], [x + w - b, y + h - b, b, b]);
        let (lw, lh) = (w - 2.0 * b, h - 2.0 * b);
        let nx = (lw / tile).round().max(1.0);
        let ny = (lh / tile).round().max(1.0);
        for i in 0..nx as usize {
            let tx = x + b + lw * i as f64 / nx;
            part(top, [s, 0.0, edge, s], [tx, y, lw / nx, b]);
            part(bottom, [s, 0.0, edge, s], [tx, y + h - b, lw / nx, b]);
        }
        for i in 0..ny as usize {
            let ty = y + b + lh * i as f64 / ny;
            part(left, [0.0, 0.0, s, edge], [x, ty, b, lh / ny]);
            part(right, [0.0, 0.0, s, edge], [x + w - b, ty, b, lh / ny]);
        }
    }

    // --- MenuButton -------------------------------------------------------------------------

    /// Bouton parchemin (MenuButton) : teinte 1 à 4, texte de `font_size` px. Renvoie vrai s'il
    /// vient d'être cliqué.
    pub fn button(&mut self, r: Rect, variant: u8, text: &str, font_size: f64, enabled: bool) -> bool {
        let hover = enabled && self.hovered(r);
        let base = format!("button-{variant}");
        // filter: drop-shadow(0 4px 3px rgba(0, 0, 0, 0.7))
        self.draw_named(&format!("{base}:shadow"), [r[0], r[1] + 4.0, r[2], r[3]], [0.0, 0.0, 0.0, 0.7], 0);
        let name = if !enabled {
            format!("{base}:off")
        } else if hover {
            format!("{base}:hover")
        } else {
            base
        };
        self.draw_named(&name, r, [1.0; 4], 0);
        // le filtre du bouton s'applique aussi au texte
        let mut color = if enabled { [0x1c, 0x14, 0x0a] } else { [0x4a, 0x42, 0x36] }.map(|v| v as f32 / 255.0);
        let filters: &[Filter] = if !enabled {
            &[Filter::Grayscale(0.6), Filter::Brightness(0.7)]
        } else if hover {
            &[Filter::Brightness(1.12)]
        } else {
            &[]
        };
        for f in filters {
            color = filter_color(*f, color);
        }
        let st = TextStyle::new(
            Face::TextBold,
            font_size,
            [f64::from(color[0]), f64::from(color[1]), f64::from(color[2]), 1.0],
        );
        self.label_centered(&st, text, r);
        enabled && self.clicked(r)
    }

    /// Place des boutons dans une barre (`display: flex; justify-content: space-between;
    /// align-items: center`) : rectangles de largeurs `widths` et de hauteur `h`.
    pub fn space_between(inner: Rect, widths: &[f64], h: f64) -> Vec<Rect> {
        let total: f64 = widths.iter().sum();
        let n = widths.len();
        let gap = if n > 1 { (inner[2] - total) / (n - 1) as f64 } else { 0.0 };
        let mut x = inner[0];
        widths
            .iter()
            .map(|&w| {
                let r = [x, inner[1] + (inner[3] - h) / 2.0, w, h];
                x += w + gap;
                r
            })
            .collect()
    }

    /// Plaque d'un choix (options) : la valeur choisie a un halo doré, les autres sont
    /// assombries ; pas d'ombre ni de survol. Renvoie vrai si elle vient d'être cliquée.
    pub fn choice_button(&mut self, r: Rect, variant: u8, text: &str, font_size: f64, on: bool) -> bool {
        let base = format!("button-{variant}");
        let mut color = [0x1c, 0x14, 0x0a].map(|v| f64::from(v) / 255.0);
        if on {
            // drop-shadow(0 0 4px #ffd24a) drop-shadow(0 0 7px #ffb000) : la seconde ombre
            // entoure aussi la première
            for _ in 0..2 {
                self.draw_named(&format!("{base}:glow7"), r, [1.0, 176.0 / 255.0, 0.0, 1.0], 0);
            }
            self.draw_named(&format!("{base}:glow4"), r, [1.0, 210.0 / 255.0, 74.0 / 255.0, 1.0], 0);
            self.draw_named(&base, r, [1.0; 4], 0);
        } else {
            self.draw_named(&format!("{base}:dim"), r, [1.0; 4], 0);
            color = color.map(|c| c * 0.55);
        }
        let st = TextStyle::new(Face::TextBold, font_size, [color[0], color[1], color[2], 1.0]);
        self.label_centered(&st, text, r);
        self.clicked(r)
    }

    // --- Board ------------------------------------------------------------------------------

    /// Plaque noire cerclée d'acier (Board).
    pub fn board(&mut self, r: Rect) {
        self.rings(r, &[(3.0, INK), (6.0, rgb(STEEL)), (9.0, INK)]);
        self.fill(r, rgb(0x08090a));
    }

    /// Petite étiquette noire (Board tag), centrée en `cx`, haut en `top`, largeur `w`.
    pub fn tag(&mut self, cx: f64, top: f64, w: f64, text: &str, size: f64) {
        self.tag_colored(cx, top, w, text, size, rgb(0xffffff), 2.0);
    }

    /// Étiquette au texte d'une autre couleur, marge `pad` au-dessus et au-dessous du texte.
    #[allow(clippy::too_many_arguments)]
    pub fn tag_colored(&mut self, cx: f64, top: f64, w: f64, text: &str, size: f64, color: Color, pad: f64) {
        let (lh, _) = self.text.line_box(Face::TextBold, size, None);
        let r = [cx - w / 2.0, top, w, lh + 2.0 * pad];
        self.rings(r, &[(2.0, rgb(STEEL)), (5.0, INK)]);
        self.fill(r, rgb(0x08090a));
        self.label_centered(&TextStyle::new(Face::TextBold, size, color), text, r);
    }

    // --- ProgressBar ------------------------------------------------------------------------

    /// Jauge remplie de gauche à droite (ProgressBar) : place (x, y), largeur, remplissage 0..1,
    /// remplissage minimal affiché. Renvoie sa hauteur.
    pub fn progress(&mut self, x: f64, y: f64, w: f64, value: f64, look: Gauge, min: f64) -> f64 {
        let f = min.max(value.clamp(0.0, 1.0));
        let k = self.k;
        let steel = rgb(STEEL);
        let vertical = |a: u32, b: u32, mid: f64, c: u32| -> Vec<Stop> { vec![(0.0, rgb(a)), (mid, rgb(b)), (1.0, rgb(c))] };
        match look {
            Gauge::Gold => {
                let r = [x, y, w, 16.0];
                self.rings(r, &[(2.0, steel), (4.0, INK)]);
                self.fill(r, rgb(0x1c1f22));
                let fr = snap([x, y, w * f, 16.0], k);
                self.grad
                    .linear(&mut self.out, fr, &vertical(0xffe08a, 0xd99a1c, 0.55, 0x9c6410), true, 1.0);
                16.0
            }
            Gauge::Life | Gauge::Spawn | Gauge::Mana => {
                let (h, outer, color) = match look {
                    Gauge::Life => (12.0, 4.0, if value < 0.4 { 0xff4a34 } else { 0x5fd04a }),
                    Gauge::Spawn => (7.0, 3.0, 0xffe04a),
                    _ => (14.0, 4.0, 0x4aa3ff),
                };
                let r = [x, y, w, h];
                self.rings(r, &[(2.0, INK), (outer, steel)]);
                self.fill(r, rgb(0x08090a));
                self.fill([x, y, w * f, h], rgb(color));
                h
            }
            Gauge::Loading => {
                let r = snap([x, y, w, 16.0], k);
                soft_rect(&mut self.out, k, [r[0], r[1] + 4.0, r[2], r[3]], 10.0, [0.0, 0.0, 0.0, 0.6]);
                self.rings(r, &[(1.0, BLACK)]);
                self.fill(r, rgb(0x8a6a2e));
                let inner = grow(r, -2.0);
                self.grad
                    .linear(&mut self.out, inner, &[(0.0, rgb(0x0d0a07)), (1.0, rgb(0x1e1710))], true, 1.0);
                // inset 0 1px 3px #000 : ombre en haut du creux
                self.grad.linear(
                    &mut self.out,
                    [inner[0], inner[1], inner[2], 4.0],
                    &[(0.0, alpha(BLACK, 0.8)), (1.0, alpha(BLACK, 0.0))],
                    true,
                    1.0,
                );
                let content = grow(r, -5.0);
                let fr = snap([content[0], content[1], content[2] * f, content[3]], k);
                soft_rect(&mut self.out, k, fr, 6.0, [242.0 / 255.0, 207.0 / 255.0, 122.0 / 255.0, 0.5]);
                self.grad
                    .linear(&mut self.out, fr, &vertical(0xffe08a, 0xd8a54a, 0.55, 0x9a6d28), true, 1.0);
                16.0
            }
        }
    }

    // --- Medallion, Gear, GearFrame ---------------------------------------------------------

    /// Couches d'images dans le rectangle (rond : découpées en disque).
    fn layers(&mut self, r: Rect, layers: &Layers, round: bool, fade: f64) {
        let shape = if round { ELLIPSE } else { 0 };
        for name in &layers.images {
            let Some(im) = self.images.get(name) else { continue };
            let mul = [1.0, 1.0, 1.0, fade];
            if layers.cover {
                // object-fit: cover
                let s = (r[2] / im.width).max(r[3] / im.height);
                let (sw, sh) = (r[2] / s, r[3] / s);
                draw_image_part(
                    &mut self.out,
                    im,
                    [(im.width - sw) / 2.0, (im.height - sh) / 2.0, sw, sh],
                    r,
                    mul,
                    shape,
                );
            } else {
                draw_image_with(&mut self.out, im, r, mul, shape);
            }
        }
    }

    /// Image en couches dans une case carrée ou ronde, avec ou sans anneau (Medallion).
    pub fn medallion(&mut self, r: Rect, layers: &Layers, round: bool, ring: Option<Ring>) {
        let (cx, cy, rad) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0, r[2] / 2.0);
        let ring = match ring {
            // anneau qui bat : de l'acier au rouge, 0,7 s dans chaque sens
            Some(Ring::Danger) => {
                let t = (self.time / 0.7) % 2.0;
                let t = if t > 1.0 { 2.0 - t } else { t };
                let t = t * t * (3.0 - 2.0 * t);
                let mix = |a: u32, b: u32| {
                    let (a, b) = (rgb(a), rgb(b));
                    [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t)
                };
                soft_disc(
                    &mut self.out,
                    cx,
                    cy,
                    rad + 10.0 * t,
                    18.0 * t,
                    [1.0, 74.0 / 255.0, 52.0 / 255.0, 0.7 * t],
                );
                Some([(3.0, INK), (7.0 + t, mix(STEEL, 0xff4a34)), (10.0 + t, INK)])
            }
            Some(Ring::Gold) => {
                soft_disc(&mut self.out, cx, cy, rad + 8.0, 16.0, [1.0, 210.0 / 255.0, 63.0 / 255.0, 0.55]);
                Some([(3.0, INK), (8.0, rgb(0xffd23f)), (11.0, INK)])
            }
            Some(Ring::Steel) => Some([(3.0, INK), (7.0, rgb(STEEL)), (10.0, INK)]),
            Some(Ring::Red) => Some([(3.0, INK), (7.0, rgb(0xff5a44)), (10.0, INK)]),
            None => None,
        };
        if round {
            for &(d, c) in ring.iter().flatten().rev() {
                disc(&mut self.out, cx, cy, rad + d, c);
            }
            disc(&mut self.out, cx, cy, rad, rgb(0x08090a));
        }
        self.layers(r, layers, round, 1.0);
    }

    /// Médaillon rond cerclé d'acier, sans engrenage (mêmes réglages qu'un GearFrame, sauf
    /// `band`) : anneau doré et halo s'il est choisi, sombre s'il est éteint ou assombri. `r` est
    /// sa case carrée, l'anneau tient dedans. Renvoie la case du médaillon.
    pub fn ring_frame(&mut self, r: Rect, layers: &Layers, style: &GearStyle) -> Rect {
        let medal = grow(r, -12.0);
        let (cx, cy, rad) = (medal[0] + medal[2] / 2.0, medal[1] + medal[3] / 2.0, medal[2] / 2.0);
        let ring = match style.look {
            GearLook::Selected => {
                soft_disc(&mut self.out, cx, cy, rad + 8.0, 16.0, [1.0, 210.0 / 255.0, 63.0 / 255.0, 0.55]);
                [(3.0, INK), (8.0, rgb(0xffd23f)), (11.0, INK)]
            }
            GearLook::Off | GearLook::Dim => [(3.0, INK), (7.0, rgb(0x4a4f54)), (10.0, INK)],
            GearLook::Normal => [(3.0, INK), (7.0, rgb(STEEL)), (10.0, INK)],
        };
        for &(d, c) in ring.iter().rev() {
            disc(&mut self.out, cx, cy, rad + d, c);
        }
        self.medal_inside(medal, layers, style);
        medal
    }

    /// Intérieur d'un médaillon rond (GearFrame, anneau) : fond, images, cadenas, opacité.
    fn medal_inside(&mut self, medal: Rect, layers: &Layers, style: &GearStyle) {
        let (cx, cy) = (medal[0] + medal[2] / 2.0, medal[1] + medal[3] / 2.0);
        // le médaillon (fond, images, cadenas) est opaque : son opacité de groupe se fait en
        // le dessinant entier, puis le panneau dessous par-dessus, à 1 − opacité
        match style.ground {
            Some(Ground::Radial(stops, (fx, fy))) => {
                let d = medal[2];
                let c = (medal[0] + fx * d, medal[1] + fy * d);
                let radius = (fx.max(1.0 - fx).powi(2) + fy.max(1.0 - fy).powi(2)).sqrt() * d;
                self.grad.radial_in(&mut self.out, medal, c, radius, stops, ELLIPSE);
            }
            Some(Ground::Color(c)) => disc(&mut self.out, cx, cy, medal[2] / 2.0, c),
            None => disc(&mut self.out, cx, cy, medal[2] / 2.0, rgb(0x0b0908)),
        }
        self.layers(medal, layers, true, 1.0);
        if style.locked {
            self.draw_named("lock", [cx - 17.0, cy - 17.0, 34.0, 34.0], [1.0; 4], 0);
        }
        if style.fade < 1.0 {
            self.backdrop(medal, 1.0 - style.fade);
        }
    }

    /// Engrenage d'acier fixe (Gear).
    pub fn gear(&mut self, r: Rect) {
        self.draw_named("gear", r, [1.0; 4], 0);
    }

    /// Médaillon rond dans un engrenage ou un anneau orné (GearFrame) : `r` est sa case carrée ;
    /// le médaillon en occupe les 68 % du centre. Renvoie la case du médaillon.
    pub fn gear_frame(&mut self, r: Rect, layers: &Layers, style: &GearStyle) -> Rect {
        let (look, band) = (style.look, style.band);
        let medal = [r[0] + r[2] * 0.16, r[1] + r[3] * 0.16, r[2] * 0.68, r[3] * 0.68];
        self.medal_inside(medal, layers, style);
        match band {
            Some(band) => {
                let normal = band_name(band, GearLook::Normal);
                if look == GearLook::Selected {
                    // drop-shadow(0 0 4px #ffd24a) drop-shadow(0 0 5px #ffb000)
                    // la seconde ombre s'applique aussi à la première : halo plus large, plus fort
                    self.draw_named(&format!("{normal}:glow"), r, [1.0, 176.0 / 255.0, 0.0, 1.0], 0);
                    self.draw_named(&format!("{normal}:glow"), r, [1.0, 176.0 / 255.0, 0.0, 1.0], 0);
                    self.draw_named(&format!("{normal}:glow"), r, [1.0, 210.0 / 255.0, 74.0 / 255.0, 1.0], 0);
                } else {
                    // drop-shadow(0 2px 3px rgba(0, 0, 0, 0.8))
                    self.draw_named(&format!("{normal}:shadow"), [r[0], r[1] + 2.0, r[2], r[3]], [0.0, 0.0, 0.0, 0.8], 0);
                }
                self.draw_named(&band_name(band, look), r, [1.0; 4], 0);
            }
            None => {
                let name = match look {
                    GearLook::Normal => "gear",
                    GearLook::Selected => {
                        self.draw_named("gear:glow", r, [1.0, 176.0 / 255.0, 0.0, 1.0], 0);
                        self.draw_named("gear:glow", r, [1.0, 176.0 / 255.0, 0.0, 1.0], 0);
                        self.draw_named("gear:glow", r, [1.0, 210.0 / 255.0, 74.0 / 255.0, 1.0], 0);
                        "gear:selected"
                    }
                    GearLook::Off => "gear:off",
                    GearLook::Dim => "gear:dim",
                };
                if look != GearLook::Selected {
                    // drop-shadow(0 0 3px rgba(0, 0, 0, 0.95))
                    self.draw_named("gear:shadow", r, [0.0, 0.0, 0.0, 0.95], 0);
                }
                self.draw_named(name, r, [1.0; 4], 0);
            }
        }
        medal
    }

    // --- Heading ----------------------------------------------------------------------------

    /// Hauteur d'un en-tête (Heading), sans le dessiner.
    pub fn heading_height(&self, hd: &Heading) -> f64 {
        let kicker = if hd.kicker.is_empty() {
            0.0
        } else {
            self.text.line_box(Face::Title, hd.kicker_size, None).0
        };
        let rule = if hd.rule.is_some() { hd.rule_gap + 4.0 } else { 0.0 };
        kicker + hd.title_gap + (hd.size * 1.15).floor() + rule
    }

    /// En-tête d'un panneau (Heading) en (x, y), sur la largeur w ; renvoie sa hauteur.
    pub fn heading(&mut self, x: f64, y: f64, w: f64, hd: &Heading) -> f64 {
        let mut top = y;
        if !hd.kicker.is_empty() {
            let st = TextStyle::new(Face::Title, hd.kicker_size, rgb(0xb9b2a2)).spacing(4.0).upper();
            let (lh, base) = self.text.line_box(Face::Title, hd.kicker_size, None);
            let tw = self.text.measure(&st, &hd.kicker);
            let tx = if hd.center { x + (w - tw) / 2.0 } else { x };
            self.label(&st, &hd.kicker, tx, top + base);
            top += lh;
        }
        top += hd.title_gap;
        let st = ink(TextStyle::new(Face::Title, hd.size, hd.color).spacing(hd.tracking));
        let (lh, base) = self.text.line_box(Face::Title, hd.size, Some((hd.size * 1.15).floor()));
        let tw = self.text.measure(&st, &hd.title);
        let tx = if hd.center { x + (w - tw) / 2.0 } else { x };
        self.label(&st, &hd.title, tx, top + base);
        top += lh;
        if let Some(rule) = hd.rule {
            top += hd.rule_gap;
            self.rule(x, top, w, rule, hd.rule_color);
            top += 4.0;
        }
        top - y
    }

    /// Filet d'acier d'un en-tête (4 de haut, ombre de 2 dessous), fondu vers la droite ou des
    /// deux côtés ; `color` : couleur de son début (filet à gauche).
    pub fn rule(&mut self, x: f64, y: f64, w: f64, rule: RuleKind, color: Option<Color>) {
        // box-shadow: 0 2px 0 #07080a (visible sous le filet)
        self.fill([x, y + 4.0, w, 2.0], INK);
        let steel = rgb(STEEL);
        let clear = [0.0; 4];
        let stops: Vec<Stop> = match (rule, color) {
            (RuleKind::Center, _) => vec![(0.0, clear), (0.3, steel), (0.7, steel), (1.0, clear)],
            (RuleKind::Left, Some(c)) => vec![(0.0, c), (0.45, steel), (1.0, clear)],
            (RuleKind::Left, None) => vec![(0.0, steel), (0.4, steel), (1.0, clear)],
        };
        let r = snap([x, y, w, 4.0], self.k);
        self.grad.linear(&mut self.out, r, &stops, false, 1.0);
    }

    // --- Dialog, MenuScreen -----------------------------------------------------------------

    /// Fenêtre par-dessus l'écran (Dialog) : calque assombri, panneau de w × h centré. Renvoie
    /// la boîte du panneau et vrai si l'on a cliqué à côté (fermer).
    pub fn dialog(&mut self, w: f64, h: f64, shade: f64) -> (Rect, bool) {
        self.fill([0.0, 0.0, self.w, self.h], [0.0, 0.0, 0.0, shade]);
        let r = [(self.w - w) / 2.0, (self.h - h) / 2.0, w, h];
        self.panel(r);
        let outside = |p: Option<(f64, f64)>| p.is_some_and(|(mx, my)| !(mx >= r[0] && mx < r[0] + w && my >= r[1] && my < r[1] + h));
        let close = self.input.released && outside(self.input.mouse) && outside(self.press);
        (r, close)
    }

    /// Gabarit des écrans plein écran (MenuScreen) : fond bois, poutre du titre, poutre des
    /// boutons. Renvoie la zone centrale et l'intérieur de la poutre des boutons.
    pub fn menu_screen(&mut self, title: &str, title_width: f64, bar_width: f64) -> (Rect, Rect) {
        let (w, h) = (self.w, self.h);
        let screen = [0.0, 0.0, w, h];
        self.fill(screen, rgb(0x17120d));
        // bois : center / cover
        if let Some(wood) = self.images.get("wood") {
            let s = (w / wood.width).max(h / wood.height);
            let (dw, dh) = (wood.width * s, wood.height * s);
            draw_image_with(&mut self.out, wood, [(w - dw) / 2.0, (h - dh) / 2.0, dw, dh], [1.0; 4], 0);
        }
        // radial-gradient(ellipse at 50% 45%, transparent 40%, rgba(0, 0, 0, 0.75) 100%) :
        // ellipse jusqu'au coin le plus loin, de mêmes proportions que les côtés les plus proches
        let f = (1.0 + (0.55f64 / 0.45).powi(2)).sqrt();
        let stops = [(0.4, [0.0; 4]), (1.0, [0.0, 0.0, 0.0, 0.75])];
        self.grad
            .radial(&mut self.out, (w * 0.5, h * 0.45), (w * 0.5 * f, h * 0.45 * f), &stops, screen);
        // poutre du titre
        let title_box = [(w - title_width) / 2.0, 22.0, title_width, 74.0];
        self.panel(title_box);
        let st = ink(TextStyle::new(Face::Title, 34.0, rgb(0xe6dcc4)).spacing(3.0).upper());
        let content = grow(title_box, -22.0);
        let (lh, base) = self.text.line_box(Face::Title, 34.0, Some(34.0));
        let tw = self.text.measure(&st, title);
        self.label(
            &st,
            title,
            content[0] + (content[2] - tw) / 2.0,
            content[1] + (content[3] - lh) / 2.0 + base,
        );
        // poutre des boutons
        let bar = [(w - bar_width) / 2.0, h - 22.0 - 84.0, bar_width, 84.0];
        self.panel(bar);
        let middle = [22.0, 22.0 + 74.0 + 10.0, w - 44.0, h - 44.0 - 74.0 - 84.0 - 20.0];
        (middle, [bar[0] + 22.0 + 30.0, bar[1] + 22.0, bar_width - 44.0 - 60.0, 84.0 - 44.0])
    }
}
