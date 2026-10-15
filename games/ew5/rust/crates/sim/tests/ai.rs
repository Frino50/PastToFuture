//! commandAI : un ennemi touché part vers le héros, même s'il était posté loin (unités placées
//! par le niveau, boss).

use ew5_sim::{Battle, Setup};
use serde::Deserialize;

#[derive(Deserialize)]
struct Dump {
    stage: i64,
    setup: Setup,
}

#[test]
fn hit_boss_marches_to_hero() {
    let text = std::fs::read_to_string("../../references/setups-real.json").expect("references/setups-real.json absent");
    let dumps: Vec<Dump> = serde_json::from_str(&text).unwrap();
    let mut setup = dumps.into_iter().find(|d| d.stage == 12).expect("niveau 12 absent").setup;
    // le boss seul, immobile à son poste tant qu'on ne le touche pas
    setup.stage.units.retain(|u| u.role == "boss");
    setup.stage.portals.clear();
    setup.stage.waves.clear();
    let boss_x = setup.stage.units[0].x;
    let mut b = Battle::new(setup, 1);
    let boss = (0..b.high()).find(|&i| b.units().team[i] == 1).unwrap();
    for _ in 0..200 {
        b.step();
    }
    assert_eq!(b.units().x[boss] as f64, boss_x, "le boss ne doit pas bouger avant d'être touché");
    assert!(b.cast_spell("s_meteor", boss_x, 0.0));
    for _ in 0..600 {
        b.step();
    }
    let x = b.units().x[boss] as f64;
    assert!(x < boss_x - 300.0, "le boss touché doit marcher vers le héros (x = {x}, poste {boss_x})");
}
