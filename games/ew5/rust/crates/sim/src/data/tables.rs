//! Tables des projectiles, magies, sorts, impacts, sang et débris.

use super::*;

pub(super) fn hp(max_targets: usize, mult: f64, effect: &str, impact: f64, push: f64, fatality: f64) -> HitParams {
    HitParams {
        max_targets,
        mult,
        effect: HitEffect::parse(effect),
        impact,
        push,
        fatality,
    }
}

pub(super) fn snd(list: &[(&str, f64)]) -> Option<Sounds> {
    Some(list.iter().map(|(n, v)| (n.to_string(), *v)).collect())
}

/// Projectiles (Ammo/*.as).
pub fn ammo_table() -> HashMap<String, AmmoDef> {
    let a =
        |symbol: &str, gravity: f64, bomb: bool, elemental: &str, hit: HitParams, hit_frame: Option<f64>, sound: Option<Sounds>| AmmoDef {
            symbol: symbol.into(),
            gravity,
            bomb,
            elemental: Element::parse(elemental),
            hit,
            hit_frame,
            sound,
        };
    HashMap::from([
        (
            "ARROW".into(),
            a(
                "arrow_mc",
                0.3,
                false,
                "",
                hp(1, 1.0, "stun", 0.5, 2.0, 0.0),
                None,
                snd(&[("hit_arrow2", 0.3)]),
            ),
        ),
        (
            "SPEAR".into(),
            a(
                "spear_mc",
                0.3,
                false,
                "",
                hp(1, 1.0, "stun", 0.5, 2.0, 0.0),
                None,
                snd(&[("hit_stab2", 0.3)]),
            ),
        ),
        (
            "STONE".into(),
            a(
                "stone_mc",
                0.3,
                false,
                "",
                hp(1, 0.4, "stun", 0.5, 2.0, 0.0),
                None,
                snd(&[("hit_stab2", 0.3), ("hit_strike4", 0.3)]),
            ),
        ),
        (
            "BOMB".into(),
            a(
                "bomb_mc",
                0.3,
                true,
                "",
                hp(3, 1.0, "fly", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_explode", 0.5), ("hit_strike", 0.5)]),
            ),
        ),
        (
            "BOMB_FIRE".into(),
            a(
                "bomb_fire_mc",
                2.0,
                true,
                "fire",
                hp(3, 1.0, "fly", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_explode", 0.4), ("hit_strike", 0.6)]),
            ),
        ),
        (
            "BOMB_ICE".into(),
            a(
                "bomb_ice_mc",
                2.0,
                true,
                "ice",
                hp(3, 1.0, "stun", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_strike", 0.6), ("se_ice", 0.6)]),
            ),
        ),
        (
            "BOMB_THUNDER".into(),
            a(
                "bomb_thunder_mc",
                2.0,
                true,
                "thunder",
                hp(3, 0.5, "stun", 0.7, 2.0, 1.0),
                Some(12.0),
                snd(&[("hit_strike", 0.6), ("se_shock", 1.0)]),
            ),
        ),
    ])
}

/// Ordre des projectiles, des magies et des sorts (ordre de chargement des effets).
pub(super) const AMMO_ORDER: [&str; 7] = ["ARROW", "SPEAR", "STONE", "BOMB", "BOMB_FIRE", "BOMB_ICE", "BOMB_THUNDER"];
pub(super) const MAGIC_ORDER: [&str; 5] = ["fire", "ice", "thunder", "poison", "dark"];
pub const SPELL_ORDER: [&str; 27] = [
    "s_firstaid",
    "s_heal",
    "s_heal2",
    "s_heal3",
    "s_heal4",
    "s_heal5",
    "s_rage",
    "s_regen",
    "s_shield",
    "s_arrow",
    "s_fire",
    "s_fire2",
    "s_fire3",
    "s_ice",
    "s_ice2",
    "s_thunder",
    "s_poison",
    "s_tornado",
    "s_meteor",
    "s_meteor2",
    "b_towerarrow",
    "b_towerfire",
    "b_towerice",
    "b_towerthunder",
    "b_altar",
    "b_wall",
    "b_castle",
];

/// Magies d'unités (castMagic → Ammo/Magic*.as).
pub fn magic_table() -> HashMap<String, MagicDef> {
    let m = |symbol: &str, at_caster: bool, hits: Vec<MagicHits>, cast: &[(&str, f64)]| MagicDef {
        symbol: symbol.into(),
        at_caster,
        hits,
        cast: snd(cast),
        sound: snd(&[(if symbol == "magic_thunder_mc" { "hit_strike" } else { "hit_stab3" }, 0.3)]),
    };
    let h = |frames: &[f64], hit: HitParams| MagicHits {
        frames: frames.to_vec(),
        hit,
    };
    HashMap::from([
        (
            "fire".into(),
            m(
                "magic_fire_mc",
                false,
                vec![h(&[6.0, 8.0, 10.0], hp(3, 0.4, "fly", 1.0, 3.0, 0.0))],
                &[("se_swoosh", 0.3)],
            ),
        ),
        (
            "ice".into(),
            m(
                "magic_ice_mc",
                false,
                vec![h(&[22.0, 29.0, 37.0], hp(3, 0.4, "stun", 1.0, 4.0, 0.0))],
                &[("se_ice", 0.3)],
            ),
        ),
        (
            "thunder".into(),
            m(
                "magic_thunder_mc",
                true,
                vec![h(&[8.0], hp(1, 0.5, "stun", 1.0, 7.0, 0.0))],
                &[("se_shock", 0.5)],
            ),
        ),
        (
            "poison".into(),
            m(
                "magic_poison_mc",
                false,
                vec![h(&[12.0, 15.0], hp(5, 0.5, "stun", 1.0, 2.0, 0.0))],
                &[("se_swoosh", 0.3)],
            ),
        ),
        (
            "dark".into(),
            m(
                "magic_dark_mc",
                false,
                vec![
                    h(&[5.0, 10.0], hp(4, 0.3, "stun", 1.0, 7.0, 0.0)),
                    h(&[22.0], hp(4, 0.4, "stun", 1.0, -6.0, 0.0)),
                ],
                &[("se_swoosh", 0.3)],
            ),
        ),
    ])
}

/// Sorts du joueur (SpellMgr.summonSpell → Spell/*.as), avec leurs sons.
pub fn spell_table() -> HashMap<String, SpellDef> {
    let one = || {
        vec![SpellPart {
            dx: 0.0,
            delay: 0.0,
            scale: 1.0,
        }]
    };
    let s = |kind: &str, symbol: &str, frames: &[f64], damage: f64, elemental: &str, hit: HitParams, parts: Vec<SpellPart>| SpellDef {
        kind: kind.into(),
        symbol: symbol.into(),
        frames: frames.to_vec(),
        damage,
        elemental: Element::parse(elemental),
        hit,
        parts,
        building: None,
        cast: None,
        sound: None,
    };
    #[allow(clippy::too_many_arguments)]
    let dmg = |symbol: &str,
               damage: f64,
               frames: &[f64],
               mult: f64,
               effect: &str,
               elemental: &str,
               impact: f64,
               push: f64,
               fatality: f64,
               parts: Vec<SpellPart>| {
        s(
            "damage",
            symbol,
            frames,
            damage,
            elemental,
            hp(11, mult, effect, impact, push, fatality),
            parts,
        )
    };
    let heal = |power: f64| s("heal", "spell_heal_mc", &[34.0], power, "", hp(11, 1.0, "", 0.0, 0.0, 0.0), one());
    let buff = |kind: &str, symbol: &str, frame: f64| s(kind, symbol, &[frame], 0.0, "", hp(11, 1.0, "", 0.0, 0.0, 0.0), one());
    // écarts des météores : tirés une fois avec une graine fixe
    let mut spread = Random::new(5);
    let mut meteors = |n: usize| {
        (0..n)
            .map(|k| SpellPart {
                dx: -50.0 + spread.next_f64() * 100.0,
                delay: k as f64 * 20.0,
                scale: 1.0,
            })
            .collect::<Vec<_>>()
    };
    let build = |b: &str| SpellDef {
        building: Some(b.into()),
        ..s("build", "", &[], 0.0, "", hp(0, 0.0, "", 0.0, 0.0, 0.0), one())
    };
    let fire = [17.0, 23.0, 28.0, 33.0];
    let p = |dx: f64, delay: f64, scale: f64| SpellPart { dx, delay, scale };
    let meteor3 = meteors(3);
    let meteor5 = meteors(5);
    let mut t: Vec<(&str, SpellDef)> = vec![
        ("s_firstaid", buff("firstaid", "spell_firstaid_mc", 25.0)),
        ("s_heal", heal(100.0)),
        ("s_heal2", heal(320.0)),
        ("s_heal3", heal(750.0)),
        ("s_heal4", heal(1600.0)),
        ("s_heal5", heal(3500.0)),
        ("s_rage", buff("rage", "spell_rage_mc", 44.0)),
        ("s_regen", buff("regen", "spell_regen_mc", 48.0)),
        ("s_shield", buff("shield", "spell_shield_mc", 49.0)),
        (
            "s_arrow",
            s("arrows", "spell_arrow_mc", &[], 20.0, "", hp(1, 1.0, "stun", 1.0, 0.0, 0.0), one()),
        ),
        (
            "s_fire",
            dmg("spell_fire_mc", 500.0, &fire, 0.3, "fly", "fire", 0.8, 2.0, 0.5, one()),
        ),
        (
            "s_fire2",
            dmg(
                "spell_fire_mc",
                500.0,
                &fire,
                0.3,
                "fly",
                "fire",
                0.8,
                2.0,
                0.5,
                vec![p(-100.0, 20.0, 1.0), p(0.0, 0.0, 1.0), p(100.0, 40.0, 1.0)],
            ),
        ),
        (
            "s_fire3",
            dmg(
                "spell_fire_mc",
                500.0,
                &fire,
                0.3,
                "fly",
                "fire",
                0.8,
                2.0,
                0.5,
                vec![
                    p(-200.0, 60.0, 1.0),
                    p(-100.0, 20.0, 1.0),
                    p(0.0, 0.0, 1.0),
                    p(100.0, 40.0, 1.0),
                    p(200.0, 80.0, 1.0),
                ],
            ),
        ),
        (
            "s_ice",
            dmg("spell_ice_mc", 650.0, &[25.0, 30.0, 42.0], 0.4, "stun", "ice", 1.0, 2.0, 0.2, one()),
        ),
        (
            "s_ice2",
            dmg(
                "spell_ice_mc",
                650.0,
                &[25.0, 30.0, 42.0],
                0.4,
                "stun",
                "ice",
                1.0,
                2.0,
                0.2,
                vec![p(0.0, 0.0, 2.0)],
            ),
        ),
        (
            "s_thunder",
            dmg(
                "spell_thunder_mc",
                700.0,
                &[6.0, 10.0, 14.0],
                0.35,
                "stun",
                "thunder",
                0.9,
                3.0,
                0.7,
                one(),
            ),
        ),
        (
            "s_poison",
            dmg("spell_poison_mc", 300.0, &[33.0], 1.0, "stun", "poison", 1.0, 3.0, 0.0, one()),
        ),
        (
            "s_tornado",
            SpellDef {
                kind: "tornado".into(),
                ..dmg("spell_tornado_mc", 120.0, &[29.0, 33.0], 0.5, "fly", "", 0.8, 2.0, 0.5, one())
            },
        ),
        (
            "s_meteor",
            SpellDef {
                kind: "meteor".into(),
                ..dmg(
                    "spell_meteor_mc",
                    800.0,
                    &[16.0, 19.0, 22.0, 25.0, 28.0, 31.0],
                    0.2,
                    "fly",
                    "fire",
                    0.8,
                    2.0,
                    0.5,
                    meteor3,
                )
            },
        ),
        (
            "s_meteor2",
            SpellDef {
                kind: "meteor".into(),
                ..dmg(
                    "spell_meteor_mc",
                    800.0,
                    &[16.0, 19.0, 22.0, 25.0, 28.0, 31.0],
                    0.2,
                    "fly",
                    "fire",
                    0.8,
                    2.0,
                    0.5,
                    meteor5,
                )
            },
        ),
        ("b_towerarrow", build("towerarrow")),
        ("b_towerfire", build("towerfire")),
        ("b_towerice", build("towerice")),
        ("b_towerthunder", build("towerthunder")),
        ("b_altar", build("altar")),
        ("b_wall", build("wall")),
        ("b_castle", build("castle")),
    ];
    // sons au lancement / à l'impact ; les variantes (Feu 2, Soins 3…) prennent ceux du sort de base
    let sounds = |name: &str| -> Option<(Sounds, Sounds)> {
        let l = |v: &[(&str, f64)]| v.iter().map(|(n, x)| (n.to_string(), *x)).collect::<Sounds>();
        let strike = || l(&[("hit_strike", 0.5)]);
        Some(match name {
            "s_firstaid" => (l(&[("hit_heal", 0.3)]), vec![]),
            "s_heal" => (l(&[("se_heal2", 1.0)]), vec![]),
            "s_rage" => (l(&[("se_rage2", 1.0)]), vec![]),
            "s_regen" => (l(&[("se_regen2", 1.0)]), vec![]),
            "s_shield" => (l(&[("se_shield2", 1.0)]), vec![]),
            "s_fire" => (l(&[("se_fire", 1.0)]), strike()),
            "s_ice" => (l(&[("se_ice2", 1.0)]), strike()),
            "s_thunder" => (l(&[("se_thunder", 1.0), ("hit_thunder", 1.0)]), strike()),
            "s_poison" => (l(&[("se_poison", 1.0), ("hit_poison", 1.0)]), strike()),
            "s_tornado" => (l(&[("se_tornado", 1.0), ("se_tornado2", 1.0)]), strike()),
            "s_meteor" => (l(&[("se_meteor", 0.5)]), l(&[("hit_meteor", 1.0), ("hit_strike", 0.5)])),
            "s_arrow" => (l(&[("se_shoot", 0.6)]), l(&[("hit_arrow2", 0.3)])),
            _ => return None,
        })
    };
    for (name, def) in &mut t {
        if let Some((cast, sound)) = sounds(name).or_else(|| sounds(name.trim_end_matches(|c: char| c.is_ascii_digit()))) {
            def.cast = Some(cast);
            def.sound = Some(sound);
        }
    }
    t.into_iter().map(|(n, d)| (n.to_string(), d)).collect()
}

/// Impacts visuels des coups : fonction des scripts d'attaque → symbole.
pub const HIT_FX: [(&str, &str); 7] = [
    ("slashEffect", "hit_slash_mc"),
    ("pierceEffect", "hit_pierce_mc"),
    ("strikeEffect", "hit_strike_mc"),
    ("crushEffect", "hit_crush_mc"),
    ("fatalEffect", "hit_fatal_mc"),
    ("magicEffect", "hit_magic_mc"),
    ("impactEffect", "hit_impact_mc"),
];

/// Sang : giclée, grande giclée, flaque, selon la couleur.
pub const BLOOD: [(&str, [&str; 3]); 3] = [
    ("red", ["blood_spurt_mc", "blood_spurt2_mc", "blood_splat_mc"]),
    (
        "purple",
        ["blood_spurt_purple_mc", "blood_spurt2_purple_mc", "blood_splat_purple_mc"],
    ),
    ("black", ["blood_spurt_black_mc", "blood_spurt2_black_mc", "blood_splat_black_mc"]),
];

/// Morceaux du corps (bodyBreakPart) : préfixe par name_id.
pub(super) const BODY_PARTS: [(&str, &str); 15] = [
    ("anubis", "anubis"),
    ("elf", "archer"),
    ("hobbit", "hobbit"),
    ("dwarf", "dwarf"),
    ("vampire", "vampire"),
    ("valkyrie", "valkyrie"),
    ("cavalry", "cavalry"),
    ("centaurion", "centaur"),
    ("dwarfenginer", "dwarfenginer"),
    ("goblin", "goblin"),
    ("succubus", "succubus"),
    ("tank", "tank"),
    ("taurus", "taurus"),
    ("witch", "witch"),
    ("wizard", "wizard"),
];

pub fn body_part_symbols(name_id: &str) -> Vec<String> {
    BODY_PARTS
        .iter()
        .find(|(n, _)| *n == name_id)
        .map(|(_, p)| (0..3).map(|k| format!("{p}_part{k}")).collect())
        .unwrap_or_default()
}

/// Barres de vie.
pub const HEALTH_BAR_SYMBOLS: [&str; 4] = ["hbar_back", "hbar_frame", "hbar_ally", "hbar_enemy"];

/// Météo du décor : 1 neige, 2 pluie, 3 pluie de sang.
pub fn weather_symbol(variant: f64) -> Option<&'static str> {
    match variant as i64 {
        1 => Some("snow_particle_mc"),
        2 => Some("rain_drop_mc"),
        3 => Some("blood_drop_mc"),
        _ => None,
    }
}
