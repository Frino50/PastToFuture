//! Déroulement d'une bataille sans carte graphique : choix d'un groupe et d'un sort par la
//! barre, pause du menu, fin de bataille (bannière puis résultats après 120 images Flash),
//! fermeture. Sans les assets, le test ne fait rien.

use ew5::assets::Assets;
use ew5::hud::HudAction;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use ew5_sim::setup::Squad;

#[test]
fn battle_flow() {
    let assets = Assets::new();
    let Ok(bytes) = pollster::block_on(assets.read("data/game.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let data = parse_game_data(&bytes).unwrap();
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: 1,
        hero: "viegraf".into(),
        formation: vec!["hobbit".into(), "dwarf".into()],
        spells: vec![("viegraf".into(), vec!["s_firstaid".into(), "s_shield".into()])],
        bonus: vec![(
            "viegraf".into(),
            PlayerBonus {
                abilities: vec![],
                item: 0,
            },
        )],
    };
    let mut scene = pollster::block_on(BattleScene::load(&assets, &data, &setup, 7)).unwrap();
    scene.fit(1920.0, 824.0, true);

    // choix d'un groupe, puis du héros : les sorts sont ceux du héros
    scene.act(HudAction::Toggle(Squad::Slot(0)));
    scene.act(HudAction::Toggle(Squad::Hero(0)));
    assert_eq!(scene.selected, vec![Squad::Slot(0), Squad::Hero(0)]);
    scene.battle.mana = 100.0;
    scene.act(HudAction::Spell(1));
    assert_eq!(scene.spell.as_ref().map(|s| s.0.as_str()), Some("s_shield"));
    scene.act(HudAction::Spell(1));
    assert!(scene.spell.is_none(), "un second clic retire le sort");

    // menu : la bataille ne bouge plus
    scene.act(HudAction::Menu);
    let steps = scene.battle.steps;
    scene.update(0.2);
    assert_eq!(scene.battle.steps, steps);
    scene.act(HudAction::Speed(3));
    scene.act(HudAction::Resume);
    scene.update(0.2);
    assert!(scene.battle.steps > steps);
    assert_eq!(scene.speed, 3.0);

    // fin : bannière, puis résultats 120 images Flash plus tard
    scene.battle.result = Some(ew5_sim::Outcome::Win);
    scene.update(0.05);
    assert!(scene.result.is_none() && scene.selected.is_empty());
    for _ in 0..60 {
        scene.update(0.1);
    }
    let r = scene.result.clone().expect("résultats affichés");
    assert!(r.win);
    assert_eq!(r.exp, scene.stage.exp_reward.unwrap_or(0.0));
    scene.act(HudAction::CloseResult);
    assert!(scene.finished);
}
