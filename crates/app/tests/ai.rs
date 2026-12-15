//! IA des ennemis : un ennemi touché part vers le héros, même s'il était posté loin (unités
//! placées par le niveau, boss).

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::data::{parse_game_data, PlayerBonus};

#[test]
fn hit_boss_marches_to_hero() {
    let assets = Assets::new();
    let Ok(bytes) = pollster::block_on(assets.read("data/game.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let data = parse_game_data(&bytes).unwrap();
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: 12,
        hero: "viegraf".into(),
        formation: vec!["hobbit".into()],
        spells: vec![("viegraf".into(), vec!["s_thunder".into()])],
        bonus: vec![(
            "viegraf".into(),
            PlayerBonus {
                abilities: vec![],
                item: 0,
            },
        )],
    };
    let mut setup = pollster::block_on(BattleScene::load(&assets, &data, &setup, 1))
        .unwrap()
        .battle
        .setup()
        .clone();
    // le boss seul, immobile à son poste tant qu'on ne le touche pas
    setup.stage.units.retain(|u| u.role == "boss");
    setup.stage.portals.clear();
    setup.stage.waves.clear();
    let boss_x = setup.stage.units[0].x;
    let mut b = ew5_sim::Battle::new(setup, 1);
    let boss = (0..b.high()).find(|&i| b.units().team[i] == 1).unwrap();
    for _ in 0..200 {
        b.step();
    }
    assert_eq!(
        f64::from(b.units().x[boss]),
        boss_x,
        "le boss ne doit pas bouger avant d'être touché"
    );
    assert!(b.cast_spell("s_thunder", boss_x, 0.0));
    for _ in 0..600 {
        b.step();
    }
    let x = f64::from(b.units().x[boss]);
    assert!(
        x < boss_x - 300.0,
        "le boss touché doit marcher vers le héros (x = {x}, poste {boss_x})"
    );
}
