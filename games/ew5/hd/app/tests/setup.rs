//! La préparation d'une bataille en Rust (symboles à charger, données de la simulation) doit
//! donner exactement celle du TypeScript, écrite par `pnpm --filter ew5-hd check:sim` dans
//! tools/dist/setups-real.json avec les vraies planches (test ignoré sans elle).

use std::collections::HashMap;

use ew5::assets::Assets;
use ew5::atlas::load_unit_atlas;
use ew5_sim::data::{parse_game_data, prepare_battle, required_assets, BattleParty, PlayerBonus};
use ew5_sim::Setup;
use serde::Deserialize;

#[derive(Deserialize)]
struct Bonus {
    abilities: Vec<i64>,
    item: i64,
}

#[derive(Deserialize)]
struct Dump {
    stage: i64,
    hero: String,
    formation: Vec<String>,
    spells: Vec<String>,
    bonus: HashMap<String, Bonus>,
    symbols: Vec<String>,
    background: String,
    setup: Setup,
}

#[test]
fn same_setup_as_typescript() {
    let Ok(text) = std::fs::read_to_string("../tools/dist/setups-real.json") else {
        eprintln!("setups-real.json absent : lancer `pnpm --filter ew5-hd check:sim` (avec les assets)");
        return;
    };
    let dumps: Vec<Dump> = serde_json::from_str(&text).unwrap();
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json")).unwrap()).unwrap();
    for d in dumps {
        let (symbols, background) = required_assets(&data, d.stage, &d.hero, &d.formation, &d.spells).unwrap();
        assert_eq!(symbols, d.symbols, "niveau {} : symboles à charger", d.stage);
        assert_eq!(background, d.background);
        let atlas = pollster::block_on(load_unit_atlas(&assets, &symbols, Some(&background), Vec::new(), 4096)).unwrap();
        let bonus = |n: &str| {
            d.bonus.get(n).map(|b| PlayerBonus {
                abilities: b.abilities.clone(),
                item: b.item,
            })
        };
        let party = BattleParty {
            hero: &d.hero,
            formation: &d.formation,
            bonus: &bonus,
        };
        let prepared = prepare_battle(&data, d.stage, &party, atlas.fps, &|s| atlas.units.get(s).map(ew5::anim_info)).unwrap();
        let ours = serde_json::to_value(&prepared.setup).unwrap();
        let theirs = serde_json::to_value(&d.setup).unwrap();
        if ours != theirs {
            for key in ours.as_object().unwrap().keys() {
                if ours[key] != theirs[key] {
                    let (a, b) = (ours[key].to_string(), theirs[key].to_string());
                    let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(0);
                    panic!(
                        "niveau {} : « {key} » diffère vers\n  Rust       …{}\n  TypeScript …{}",
                        d.stage,
                        &a[at.saturating_sub(150)..(at + 150).min(a.len())],
                        &b[at.saturating_sub(150)..(at + 150).min(b.len())]
                    );
                }
            }
        }
        println!(
            "niveau {} : {} symboles, {} sortes d'unités, {} effets identiques",
            d.stage,
            symbols.len(),
            prepared.setup.kinds.len(),
            prepared.setup.fx_kinds.len()
        );
    }
}
