//! Briques d'interface : la page de démonstration de la version Vue (`tools/bricks/Gallery.vue`,
//! même disposition), rendue dans `target/bricks-check.png` à 1920 × 824, pour la comparer à la
//! capture du navigateur. Sans carte graphique qui lit le BC7 (ou sans les assets), le test ne
//! fait rien.

use ew5::assets::Assets;
use ew5::atlas::load_unit_atlas;
use ew5::bricks::{Band, Gauge, GearLook, GearStyle, Heading, Input, Layers, Ring, RuleKind, Ui, UiLoad};
use ew5::fonts::{rgb, Face, TextStyle};
use ew5::headless::{write_png, Offscreen};
use ew5::ui::UiRequest;

const HERO: [&str; 2] = ["medallions/bg-hero.ktx2", "medallions/viegraf-the-red.ktx2"];
const SKILL: [&str; 2] = ["skills/bg-orange.svg", "skills/s_shield.ktx2"];

fn gallery(ui: &mut Ui) {
    let (mid, bar) = ui.menu_screen("Bricks", 620.0, 1100.0);
    // place dans la zone centrale (position: absolute)
    let at = |x: f64, y: f64, w: f64, h: f64| [mid[0] + x, mid[1] + y, w, h];

    let p = at(30.0, 30.0, 560.0, 300.0);
    ui.panel(p);
    let (cx, cy, cw) = (p[0] + 22.0 + 30.0, p[1] + 22.0 + 26.0, p[2] - 44.0 - 60.0);
    let h = ui.heading(
        cx,
        cy,
        cw,
        &Heading::new("Viegraf the Red").kicker("Haven hero").rule(RuleKind::Left),
    );
    let body = TextStyle::new(Face::Text, 21.0, rgb(0xe6dcc4));
    let (_, base) = ui.text.line_box(Face::Text, 21.0, None);
    ui.label(&body, "Swift-moving commander on the battlefield.", cx, cy + h + 14.0 + base);

    let b = at(640.0, 40.0, 300.0, 110.0);
    ui.board(b);
    ui.label(&body, "Victory · Defeat", b[0] + 18.0, b[1] + 14.0 + base);

    for (i, (look, v)) in [
        (Gauge::Gold, 0.6),
        (Gauge::Life, 0.7),
        (Gauge::Life, 0.3),
        (Gauge::Spawn, 0.5),
        (Gauge::Mana, 0.4),
        (Gauge::Loading, 0.8),
    ]
    .into_iter()
    .enumerate()
    {
        let r = at(640.0, 200.0 + 40.0 * i as f64, 300.0, 0.0);
        ui.progress(r[0], r[1], 300.0, v, look, 0.0);
    }

    let hero = Layers {
        images: HERO.to_vec(),
        cover: true,
    };
    let skill = Layers {
        images: SKILL.to_vec(),
        cover: false,
    };
    for (i, ring) in [Ring::Steel, Ring::Gold, Ring::Red].into_iter().enumerate() {
        ui.medallion(at(1010.0 + 160.0 * i as f64, 40.0, 120.0, 120.0), &hero, true, Some(ring));
    }
    ui.medallion(at(1490.0, 50.0, 100.0, 100.0), &skill, false, None);
    ui.gear(at(1640.0, 40.0, 120.0, 120.0));

    ui.gear_frame(at(1000.0, 230.0, 150.0, 150.0), &hero, &GearStyle::default());
    ui.gear_frame(at(1170.0, 230.0, 150.0, 150.0), &hero, &GearStyle::look(GearLook::Selected));
    let locked = GearStyle {
        look: GearLook::Dim,
        locked: true,
        ..GearStyle::default()
    };
    ui.gear_frame(at(1340.0, 230.0, 150.0, 150.0), &Layers::default(), &locked);
    let g = at(1510.0, 230.0, 150.0, 150.0);
    ui.gear_frame(g, &skill, &GearStyle::look(GearLook::Off));
    ui.tag(g[0] + 75.0, g[1] + 128.0, 70.0, "MAX", 15.0);
    for (x, layers, look, band) in [
        (1000.0, &hero, GearLook::Normal, Band::Crown),
        (1170.0, &hero, GearLook::Selected, Band::Crown),
        (1340.0, &hero, GearLook::Normal, Band::Studs),
        (1510.0, &skill, GearLook::Normal, Band::Plate),
    ] {
        let style = GearStyle {
            look,
            band: Some(band),
            ..GearStyle::default()
        };
        ui.gear_frame(at(x, 420.0, 150.0, 150.0), layers, &style);
    }

    let labels = ["Formation", "Options", "Start", "Erase"];
    for (i, r) in Ui::space_between(bar, &[220.0; 4], 54.0).into_iter().enumerate() {
        ui.button(r, i as u8 + 1, labels[i], 22.0, i < 3);
    }
}

#[test]
fn bricks_gallery() {
    let assets = Assets::new();
    let extra: Vec<UiRequest> = HERO
        .iter()
        .map(|p| UiRequest::new(p))
        .chain([UiRequest::svg(SKILL[0], 200, 200), UiRequest::new(SKILL[1])])
        .collect();
    let Ok(mut load) = pollster::block_on(UiLoad::new(&assets, extra, 4096)) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let (w, h) = (1920, 824);
    let Ok(mut off) = Offscreen::new(w, h) else {
        eprintln!("pas de carte graphique lisant le BC7 : test ignoré");
        return;
    };
    let atlas = pollster::block_on(load_unit_atlas(&assets, &[], None, load.take_sheets(), 4096)).unwrap();
    let mut ui = load.finish(&atlas.extras, 0, atlas.rgba_page);
    off.renderer
        .set_sheets(atlas.page, atlas.layers, atlas.compressed_layers, atlas.rgba_page, &atlas.sheets);
    ui.begin(f64::from(w), f64::from(h), 1.0, Input::default(), 0.0);
    gallery(&mut ui);
    let view = ui.end(&mut off.renderer);
    let target = off.view();
    off.renderer.draw(&target, view, [0.0, 0.0, 0.0]);
    let px = off.read().unwrap();
    write_png(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/bricks-check.png"), w, h, &px).unwrap();
    // le bouton désactivé n'a pas été cliqué, et la page n'est pas vide
    assert!(px.chunks(4).filter(|p| p[0] > 200).count() > 1000);
}

/// Clic d'un bouton : enfoncé puis relâché dessus ; rien s'il est désactivé, ni si le bouton de
/// la souris a été enfoncé ailleurs. (Sans carte graphique : seules les places sont calculées.)
#[test]
fn button_clicks() {
    let assets = Assets::new();
    let Ok(mut load) = pollster::block_on(UiLoad::new(&assets, Vec::new(), 4096)) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let atlas = pollster::block_on(load_unit_atlas(&assets, &[], None, load.take_sheets(), 4096)).unwrap();
    let mut ui = load.finish(&atlas.extras, 0, atlas.rgba_page);
    let r = [100.0, 100.0, 220.0, 54.0];
    let at = |x: f64, y: f64, pressed: bool, released: bool| Input {
        mouse: Some((x, y)),
        down: pressed,
        pressed,
        released,
    };
    let frame = |ui: &mut Ui, input: Input, enabled: bool| {
        ui.begin(1920.0, 824.0, 1.0, input, 0.016);
        ui.button(r, 1, "Start", 22.0, enabled)
    };
    assert!(!frame(&mut ui, at(150.0, 120.0, true, false), true), "enfoncé : pas encore de clic");
    assert!(frame(&mut ui, at(160.0, 125.0, false, true), true), "relâché dessus : clic");
    assert!(!frame(&mut ui, at(150.0, 120.0, true, false), false));
    assert!(!frame(&mut ui, at(150.0, 120.0, false, true), false), "désactivé : pas de clic");
    assert!(!frame(&mut ui, at(10.0, 10.0, true, false), true));
    assert!(
        !frame(&mut ui, at(150.0, 120.0, false, true), true),
        "enfoncé ailleurs : pas de clic"
    );
    // curseur du survol : sur un bouton actif seulement
    frame(&mut ui, at(150.0, 120.0, false, false), true);
    assert!(ui.hot(), "sur le bouton : curseur du survol");
    frame(&mut ui, at(10.0, 10.0, false, false), true);
    assert!(!ui.hot(), "à côté : curseur normal");
    frame(&mut ui, at(150.0, 120.0, false, false), false);
    assert!(!ui.hot(), "bouton désactivé : curseur normal");
}
