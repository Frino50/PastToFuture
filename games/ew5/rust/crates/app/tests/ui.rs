//! Images de l'interface : la carte du monde (5120 × 2880, découpée en tuiles) dessinée à
//! l'échelle 1 doit être sans couture ; un SVG doit se dessiner. Sans carte graphique qui lit
//! le BC7 (ou sans les assets), le test ne fait rien. L'image rendue est écrite dans
//! `target/ui-check.png` (à comparer avec l'AVIF d'origine).

use ew5::assets::Assets;
use ew5::atlas::load_unit_atlas;
use ew5::gpu::View;
use ew5::headless::{write_png, Offscreen};
use ew5::ui::{draw_image, load_ui_images, UiRequest};

#[test]
fn world_map_tiles_and_svg() {
    let assets = Assets::new();
    let requests = [
        UiRequest::new("backgrounds/world-map.ktx2"),
        UiRequest::svg("frames/steel-plate.svg", 256, 256),
    ];
    let Ok(mut ui) = pollster::block_on(load_ui_images(&assets, &requests, 4096, &mut Default::default())) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    // 5120 × 2880 → 2 tuiles (0 et 4032), plus le SVG
    assert_eq!(ui.sheets.len(), 3);
    let (w, h) = (5120, 2880);
    let Ok(mut off) = Offscreen::new(w, h) else {
        eprintln!("pas de carte graphique lisant le BC7 : test ignoré");
        return;
    };
    let atlas = pollster::block_on(load_unit_atlas(&assets, &[], None, std::mem::take(&mut ui.sheets), 4096)).unwrap();
    let images = ui.resolve(&atlas.extras, 0);
    let r = &mut off.renderer;
    r.set_sheets(atlas.page, atlas.layers, atlas.compressed_layers, atlas.rgba_page, &atlas.sheets);
    r.data.clear();
    draw_image(
        &mut r.data,
        images.get("backgrounds/world-map.ktx2").unwrap(),
        0.0,
        0.0,
        f64::from(w),
        f64::from(h),
        1.0,
    );
    draw_image(
        &mut r.data,
        images.get("frames/steel-plate.svg").unwrap(),
        100.0,
        100.0,
        256.0,
        256.0,
        1.0,
    );
    let view = View {
        sx: 2.0 / w as f32,
        sy: -2.0 / h as f32,
        ox: -1.0,
        oy: 1.0,
    };
    let target = off.view();
    off.renderer.draw(&target, view, [0.0, 0.0, 0.0]);
    let px = off.read().unwrap();
    write_png(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/ui-check.png"), w, h, &px).unwrap();

    // pas de couture au milieu du chevauchement (x = 4032 + 32) : l'écart entre les deux
    // colonnes de part et d'autre reste de l'ordre de celui entre deux colonnes voisines ailleurs
    let col_diff = |x: u32| -> f64 {
        (0..h)
            .map(|y| {
                let (a, b) = (((y * w + x - 1) * 4) as usize, ((y * w + x) * 4) as usize);
                (0..3).map(|c| (f64::from(px[a + c]) - f64::from(px[b + c])).abs()).sum::<f64>()
            })
            .sum::<f64>()
            / f64::from(h)
    };
    let seam = col_diff(4064);
    let usual = [3000, 3500, 4500, 5000].iter().map(|&x| col_diff(x)).sum::<f64>() / 4.0;
    assert!(seam < usual * 2.0, "couture visible : {seam:.1} contre {usual:.1} ailleurs");
    // la plaque est dessinée (opaque au milieu de sa case)
    let o = ((228 * w + 228) * 4) as usize;
    assert!(px[o..o + 3].iter().any(|&c| c > 0), "SVG non dessiné");
}
