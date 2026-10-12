//! Sauvegarde : une sauvegarde écrite par la version web se relit et se réécrit à l'identique ;
//! conditions de déblocage de la carte ; résultats d'une victoire. Sans les assets, rien.

use ew5::save::{Save, SaveData};
use ew5_sim::data::parse_game_data;

#[test]
fn web_save_round_trip_and_rules() {
    let Ok(bytes) = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../public/assets/data/game.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let game = parse_game_data(&bytes).unwrap();
    // sauvegarde telle que la version web l'écrit (JSON.stringify)
    let web = r#"{"version":1,"heroId":2,"units":{"1":{"stat":0,"exp":0,"item":0,"abilities":[51,0,0,0,0,0,0,0,0]},"16":{"stat":2,"exp":45,"item":3,"abilities":[1,0,0,0,0,0,0,0,0]},"18":{"stat":2,"exp":12.5,"item":0,"abilities":[0,0,0,0,0,0,0,0,0]}},"equip":[18,16,0,0,0,0],"items":[0,0,2,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"stageNormal":[1,2,0,0,0,0,0,0,0,0,0,0],"stageExtra":[0,0,0,0,0,0,0,0],"stageTrial":[0,0,0,0,0],"stageBonus":{"90":1},"bgmVolume":1,"seVolume":3,"helpBattle":1,"showBlood":0,"achiev":[0,0,0,0,0,0,0,0,0,0],"totalKill":120}"#;
    let d: SaveData = serde_json::from_str(web).unwrap();
    let back: serde_json::Value = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
    assert_eq!(
        back,
        serde_json::from_str::<serde_json::Value>(web).unwrap(),
        "relue et réécrite à l'identique"
    );

    let mut s = Save { data: d };
    assert_eq!(s.stage_value(2), 2);
    assert_eq!(s.stage_value(90), 1);
    assert_eq!(s.progress(), 8); // 2 niveaux sur 25
    assert!(s.unlocked(Some(r#"stageGetValue("normal",1) >= 1"#)));
    assert!(!s.unlocked(Some(r#"stageGetValue("normal",1) >= 1 && getStageNormalClear() >= 12"#)));
    assert!(s.unlocked(None));
    let names: Vec<String> = [18, 16].iter().map(|&id| Save::unit_name(&game, id)).collect();
    assert_eq!(s.formation(&game), names);
    assert!(!s.show_blood() && s.show_health_bar());

    // victoire au niveau 3 : expérience au héros et aux unités équipées, niveau compté
    let stage = game.stages.iter().find(|st| st.id == 3).unwrap().clone();
    std::env::set_var("EW5_SAVE_DIR", std::env::temp_dir().join("ew5-save-test"));
    let before = s.unit_ref(16).exp;
    let r = s.apply_result(&game, &stage, true, 40.0);
    assert_eq!(r.exp, stage.exp_reward.unwrap_or(0.0));
    assert_eq!(r.bonus, 12.0);
    assert_eq!(s.unit_ref(16).exp, before + r.exp + r.bonus);
    assert_eq!(s.stage_value(3), 1);
    assert_eq!(s.total_kill(), 160.0);
    // relue depuis le disque
    let mut again = Save::new(&game);
    assert!(again.load(&game, 2));
    assert_eq!(again.data, s.data);
}
