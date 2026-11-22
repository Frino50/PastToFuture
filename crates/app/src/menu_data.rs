//! Noms des images de l'interface (portrait de chaque unité, image de chaque compétence et de
//! chaque objet). Chemins dans `ui/`, à demander avec
//! `ui::UiRequest` ; les SVG (fonds des compétences et des objets) sont dessinés à `SVG_PX`.

use crate::ui::UiRequest;

/// Côté (px) auquel les fonds SVG des médaillons sont dessinés.
pub const SVG_PX: u32 = 200;

/// Nom de fichier de chaque héros et unité (son nom dans le jeu) : médaillon carré
/// `medallions/<nom>.ktx2` et grand portrait `portraits/<nom>.ktx2`.
const UNIT_FILES: [(i64, &str); 59] = [
    (1, "viegraf-the-red"),
    (2, "queen-etheriea"),
    (3, "skull-knight"),
    // héros venus d'Epic War 4 (hero2_mc, hero3_mc, hero4_mc)
    (4, "popo-the-epic-dwarf"),
    (5, "simon-the-magician"),
    (6, "cassandra-the-queen"),
    (10, "little-hobbit"),
    (11, "dwarf-defender"),
    (12, "elf-hunter"),
    (13, "elderly-wizard"),
    (14, "amazon"),
    (15, "paladin"),
    (16, "centaurion"),
    (17, "witch"),
    (18, "vampire-warrior"),
    (19, "anubis-spawn"),
    (20, "goblin"),
    (21, "succubus"),
    (22, "troll"),
    (23, "gorilla"),
    (24, "hell-raider"),
    (25, "dwarf-engineer"),
    (26, "bomber"),
    (27, "taurus-oxen"),
    (28, "tank"),
    (50, "lamia"),
    (51, "golem"),
    (52, "death"),
    (53, "white-tiger"),
    (54, "legendary-phoenix"),
    (55, "divine-angel"),
    (56, "iron-fortress"),
    (57, "earth-dragon"),
    (58, "black-dragon"),
    (59, "inferno"),
    (60, "lord-of-hell"),
    // unité ajoutée par la version HD : le démon du niveau 7 (devilgoblin_mc), jouable
    (61, "devil-goblin"),
    // le boss de l'Extra 7 (darkangel_mc), jouable
    (62, "dark-angel"),
    // les 5 goblins de l'Extra 6 (<couleur>goblin_mc), membres des Power Goblins
    (63, "red-goblin"),
    (64, "green-goblin"),
    (65, "blue-goblin"),
    (66, "yellow-goblin"),
    (67, "pink-goblin"),
    // le boss de l'Épreuve 4 (undyingprimal_mc), jouable
    (68, "undying-primal"),
    // les 5 goblins ensemble, en un seul emplacement (« team » dans game.json)
    (69, "power-goblins"),
    // unités venues d'Epic War 4 (yeti_mc, phantom_mc), jouables
    (70, "yeti"),
    (71, "phantom"),
    (72, "centaur"),
    (73, "black-knight"),
    (74, "holy-paladin"),
    (75, "pixie"),
    (76, "sylph"),
    (77, "tiger-rider"),
    (78, "valkyrie"),
    (79, "zombie"),
    (88, "broom-witch"),
    (89, "barbare"),
    (90, "mermaid"),
    (91, "demon"),
];

/// Unités débloquables, dans l'ordre des 3 pages d'origine (WorldMapFormation.updateView) :
/// 12, 8 et 12 unités, plus celles de la version HD (Devil Goblin, Power Goblins, et le Yeti et
/// le Phantom d'Epic War 4 en page 2, Dark Angel et Undying Primal en page 3).
pub const ROSTER: [i64; 48] = [
    10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 61, 69, 70, 71, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60,
    62, 68, 72, 73, 74, 75, 76, 77, 78, 79, 88, 89, 90, 91,
];
/// La 4e page reçoit les unités ajoutées avec flash-toolkit/tools/add-unit.mjs (15 au plus).
pub const ROSTER_PAGES: [&[i64]; 4] = [
    ROSTER.split_at(12).0,
    ROSTER.split_at(12).1.split_at(11).0,
    ROSTER.split_at(23).1.split_at(13).0,
    ROSTER.split_at(36).1,
];
/// Emplacements d'une page de la réserve : 5 par ligne, 3 lignes.
pub const ROSTER_COLS: usize = 5;
pub const ROSTER_ROWS: usize = 3;

/// Rangement des objets (identifiants 1..30) : une colonne par famille (épées, boucliers,
/// armures, anneaux : du cuivre au platine), les 5 runes sur deux colonnes, puis les spéciaux
/// en 3 × 3.
pub const ITEM_FAMILIES: [&[&[i64]]; 5] = [
    &[&[1, 2, 3, 4]],
    &[&[5, 6, 7, 8]],
    &[&[9, 10, 11, 12]],
    &[&[13, 14, 15], &[16, 17]],
    &[&[18, 19, 20, 21]],
];
pub const ITEM_SPECIALS: [i64; 9] = [22, 23, 24, 25, 26, 27, 28, 29, 30];

/// Médaillon d'une unité : le fond de sa famille, puis son portrait (deux couches).
pub fn portrait_of(unit_id: i64) -> Option<[String; 2]> {
    let name = UNIT_FILES.iter().find(|(id, _)| *id == unit_id)?.1;
    let bg = if unit_id < 10 {
        "hero"
    } else if unit_id < 50 || matches!(unit_id, 61 | 63..=67 | 69..) {
        "unit"
    } else {
        "titan"
    };
    Some([format!("medallions/bg-{bg}.ktx2"), format!("medallions/{name}.ktx2")])
}

/// Thème musical d'un héros (`bgm_hero_theme_<n>`) : le sien pour les trois d'origine ; les héros
/// d'Epic War 4 reprennent celui du héros d'origine de la même place dans la colonne (Popo celui de
/// Viegraf, Simon celui d'Etheriea, Cassandra celui du Skull Knight).
pub fn hero_theme(hero: i64) -> String {
    let n = if hero >= 1 { (hero - 1) % 3 + 1 } else { 1 };
    format!("bgm_hero_theme_{n}")
}

/// Grand portrait en hauteur d'une unité ou d'un héros (`portraits/<nom>.ktx2`).
pub fn tall_portrait_of(unit_id: i64) -> Option<String> {
    let name = UNIT_FILES.iter().find(|(id, _)| *id == unit_id)?.1;
    Some(format!("portraits/{name}.ktx2"))
}

/// Images des compétences (identifiants 26 à 77) : leur nom dans le jeu.
const ABILITY_FILES: [(i64, &str); 45] = [
    (26, "p_strike"),
    (27, "p_slash"),
    (28, "p_pierce"),
    (29, "p_magic"),
    (30, "p_fire"),
    (31, "p_ice"),
    (32, "p_thunder"),
    (33, "p_dark"),
    (34, "p_poison"),
    (35, "p_offensive"),
    (36, "p_defensive"),
    (37, "p_haste"),
    (38, "p_resist"),
    (39, "p_regen"),
    (40, "p_berserk"),
    (41, "p_guardian"),
    (42, "p_destroyer"),
    (43, "p_special"),
    (51, "s_firstaid"),
    (52, "s_heal"),
    (53, "s_heal2"),
    (54, "s_heal3"),
    (55, "s_heal4"),
    (56, "s_heal5"),
    (57, "s_rage"),
    (58, "s_shield"),
    (59, "s_regen"),
    (60, "s_arrow"),
    (61, "s_fire"),
    (62, "s_fire2"),
    (63, "s_fire3"),
    (64, "s_ice"),
    (65, "s_ice2"),
    (66, "s_thunder"),
    (67, "s_tornado"),
    (68, "s_poison"),
    (69, "s_meteor"),
    (70, "s_meteor2"),
    (71, "b_towerarrow"),
    (72, "b_towerfire"),
    (73, "b_towerice"),
    (74, "b_towerthunder"),
    (75, "b_altar"),
    (76, "b_wall"),
    (77, "b_castle"),
];

/// Image d'une compétence, en deux couches : le disque de couleur de sa série (SVG : vert pour
/// les passives, orange pour les sorts, bleu pour les constructions), puis son icône (SVG
/// redessiné pour les 30 passives à chiffres, sinon l'image HD du jeu).
pub fn skill_image(id: i64) -> Option<[String; 2]> {
    let bg = |color: &str| format!("skills/bg-{color}.svg");
    if (1..=25).contains(&id) || (46..=50).contains(&id) {
        return Some([bg("green"), format!("skills/skill-{id}.svg")]);
    }
    let name = ABILITY_FILES.iter().find(|(a, _)| *a == id)?.1;
    let color = if id <= 43 {
        "green"
    } else if id <= 70 {
        "orange"
    } else {
        "blue"
    };
    Some([bg(color), format!("skills/{name}.ktx2")])
}

/// Images HD des objets (identifiants 1 à 30), et leur fond commun.
const ITEM_FILES: [&str; 30] = [
    "copper-sword",
    "silver-sword",
    "gold-sword",
    "platinum-sword",
    "copper-shield",
    "silver-shield",
    "gold-shield",
    "platinum-shield",
    "copper-armor",
    "silver-armor",
    "gold-armor",
    "platinum-armor",
    "fire-rune",
    "ice-rune",
    "thunder-rune",
    "dark-rune",
    "poison-rune",
    "ring-of-strike",
    "ring-of-slash",
    "ring-of-pierce",
    "ring-of-magic",
    "hercules-grip",
    "turtle-shield",
    "flaming-chariot",
    "omega-seal",
    "phoenix-badge",
    "devils-pact",
    "super-robo-suit",
    "portable-mjolnir",
    "artlogics-badge",
];
pub const ITEM_BG: &str = "items/background.svg";

pub fn item_image(id: i64) -> Option<String> {
    let k = usize::try_from(id - 1).ok()?;
    ITEM_FILES.get(k).map(|n| format!("items/{n}.ktx2"))
}

/// Demande de chargement d'une image de ces listes (SVG dessinés à `SVG_PX`).
pub fn request(path: &str) -> UiRequest {
    if path.ends_with(".svg") {
        UiRequest::svg(path, SVG_PX, SVG_PX)
    } else {
        UiRequest::new(path)
    }
}
