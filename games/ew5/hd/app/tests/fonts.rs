//! Texte de l'interface : quelques lignes dans les styles des écrans, rendues dans
//! `target/text-check.png` (à comparer avec le même texte dans le navigateur). Sans carte
//! graphique qui lit le BC7 (ou sans les assets), le test ne fait rien.

use ew5::assets::Assets;
use ew5::atlas::{load_unit_atlas, Sheet};
use ew5::fonts::{glyph_area, rgb, Face, TextStyle, UiText};
use ew5::gpu::View;
use ew5::headless::{write_png, Offscreen};

/// Les lignes de l'essai : style, texte, x, ligne de base (le navigateur reçoit les mêmes).
pub fn samples() -> Vec<(TextStyle, &'static str, f64, f64)> {
    vec![
        (
            TextStyle::new(Face::Title, 14.0, rgb(0xb9b2a2)).spacing(4.0).upper(),
            "Haven hero",
            20.0,
            30.0,
        ),
        (
            TextStyle::new(Face::Title, 48.0, rgb(0xffffff)).spacing(1.0),
            "Viegraf the Red",
            20.0,
            84.0,
        ),
        (
            TextStyle::new(Face::Text, 21.0, rgb(0xe6dcc4)),
            "Swift-moving commander on the battlefield with a defensive,",
            20.0,
            124.0,
        ),
        (
            TextStyle::new(Face::TextBold, 21.0, rgb(0xe6dcc4)),
            "New game · No saved data",
            20.0,
            158.0,
        ),
        (
            TextStyle::new(Face::Title, 21.0, rgb(0xffe08a)).spacing(2.0).upper(),
            "Victory",
            20.0,
            196.0,
        ),
        (
            TextStyle::new(Face::Text, 17.0, rgb(0xffcc00)),
            "For thousands of years, the human race was ruled by the Eternal Queen",
            20.0,
            228.0,
        ),
        (
            TextStyle::new(Face::TextBold, 26.0, rgb(0xffffff)).shadow(0.0, 2.0, 4.0, [0.0, 0.0, 0.0, 1.0]),
            "Ombre floue",
            20.0,
            272.0,
        ),
        (
            TextStyle::new(Face::Title, 26.0, rgb(0xffe08a))
                .shadow(2.0, 2.0, 0.0, rgb(0x1a0c03))
                .shadow(-1.0, -1.0, 0.0, rgb(0x1a0c03))
                .shadow(1.0, -1.0, 0.0, rgb(0x1a0c03))
                .shadow(-1.0, 1.0, 0.0, rgb(0x1a0c03)),
            "Contour",
            260.0,
            272.0,
        ),
    ]
}

#[test]
fn ui_text_sample() {
    let assets = Assets::new();
    let Ok(mut text) = pollster::block_on(UiText::load(&assets)) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let (w, h) = (720, 300);
    let Ok(mut off) = Offscreen::new(w, h) else {
        eprintln!("pas de carte graphique lisant le BC7 : test ignoré");
        return;
    };
    let atlas = pollster::block_on(load_unit_atlas(&assets, &[], None, vec![Sheet::Rgba(glyph_area())], 4096)).unwrap();
    text.attach(&atlas.extras[0], atlas.rgba_page);
    let r = &mut off.renderer;
    r.set_sheets(atlas.page, atlas.layers, atlas.compressed_layers, atlas.rgba_page, &atlas.sheets);
    let mut out = Vec::new();
    for (st, s, x, y) in samples() {
        let width = text.draw(&mut out, &st, s, x, y, 1.0);
        assert!((width - text.measure(&st, s)).abs() < 1e-9);
    }
    text.upload(r);
    r.data = out;
    let view = View {
        sx: 2.0 / w as f32,
        sy: -2.0 / h as f32,
        ox: -1.0,
        oy: 1.0,
    };
    let target = off.view();
    off.renderer.draw(&target, view, [0.1, 0.1, 0.12]);
    let px = off.read().unwrap();
    write_png(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/text-check.png"), w, h, &px).unwrap();
    // du texte a bien été dessiné : des pixels clairs sur la ligne du titre
    let bright = (60..90)
        .flat_map(|y| (20..300).map(move |x| ((y * w + x) * 4) as usize))
        .filter(|&o| px[o] > 200)
        .count();
    assert!(bright > 200, "titre non dessiné ({bright} pixels clairs)");
    // le retour à la ligne coupe aux espaces sans dépasser la largeur
    let st = TextStyle::new(Face::Text, 21.0, rgb(0xffffff));
    for line in text.wrap(
        &st,
        "Swift-moving commander on the battlefield with a defensive, dynamic playstyle.",
        300.0,
    ) {
        assert!(text.measure(&st, &line) <= 300.0 || !line.contains(' '));
    }
}
