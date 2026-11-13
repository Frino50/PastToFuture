# Epic War 5 — version Rust

Le même jeu qu'Epic War 5 (mêmes règles, données et sons), refait en **HD et en 21:9**, en **Rust** : un seul code pour le navigateur (WebAssembly) et pour PC (`.exe`). La version fidèle en TypeScript et le code ActionScript décompilé de l'original (qui faisait foi pour les règles) ont été retirés du dépôt ; ils restent dans l'historique git, au commit `12bf878`.

Ce qui change d'une version à l'autre, pour les joueurs : [CHANGELOG.md](CHANGELOG.md).

## Installer (une fois)

Installer [Rust](https://rustup.rs), puis :

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install trunk --locked
```

```bash
cargo install wasm-bindgen-cli --version 0.2.129
```

## Commandes

| Commande | Effet |
|---|---|
| `pnpm ew5-rust:dev` (à la racine) | Le jeu dans le navigateur sur http://localhost:5174 (`trunk serve`), recompilé à chaque changement |
| `cargo run --release -p ew5` | Le jeu sur PC, dans une fenêtre (`-- --stage 3` : directement ce niveau) |
| `pnpm ew5-rust:exe` | Le jeu pour PC en un seul fichier à copier n'importe où : `exe/EpicWar5Rust.exe` (environ 250 Mo, pas dans git). Il contient ses assets : à refaire après chaque changement d'asset. Sauvegardes dans `%APPDATA%\EpicWar5Rust` |
| `pnpm ew5-rust:build` | Le site à publier, dans `dist/` |
| `cargo test` | Toutes les vérifications (voir [Vérifier](#vérifier)) |

À savoir :

- Le programme PC s'appelle `epicwar5` (`target/release/epicwar5.exe`), pas `ew5` comme la bibliothèque : sous Windows, leurs fichiers se marchaient dessus et l'édition de liens échouait au hasard.
- Pour essayer avec tout débloqué (niveaux, unités, compétences, objets) : `?unlockall` à la fin de l'adresse dans le navigateur (http://localhost:5174/?unlockall), ou `EW5_UNLOCK_ALL=1` sur PC. Le héros choisi a alors sa partie terminée à 100 %, enregistrée dans sa sauvegarde (sans retour arrière : effacer la sauvegarde du héros pour repartir de zéro).
- Si Trunk répond `invalid value '1' for '--no-color'`, retirer la variable d'environnement `NO_COLOR`.

## Dossiers

| Dossier | Contenu |
|---|---|
| `crates/sim/` | La simulation de bataille (crate `ew5-sim`) : les règles seules, sans dessin ni son, déterministe |
| `crates/app/` | Le jeu (crate `ew5`) : écrans, dessin, son, sauvegarde ; version web et `.exe` |
| `crates/textures/` | L'outil des textures (crate `ew5-textures`) : PNG → `.ktx2` (BC7, RDO, zstd) |
| `public/` | Assets du jeu et fichiers du site |
| `references/` | Batailles de référence, rejouées par les tests |
| `art/` | Sources des images refaites à la main ([README](art/README.md)) |
| `flash-toolkit/` | L'outil d'extraction Node.js de l'original Flash (voir [flash-toolkit](flash-toolkit/README.md)) |
| `games/ew4/` | Epic War 4 : ses unités extraites, dont le Yeti et le Phantom ([README](games/ew4/README.md)) |

## Où modifier quoi

| Pour… | Fichier |
|---|---|
| Règles de bataille (IA, déplacements, coups, sorts, projectiles) | `crates/sim/src/battle/` (unités, combat, comportement, effets, niveau) |
| Réglages de règles (`Rules`), ordres du joueur, format des données de bataille | `crates/sim/src/setup.rs` |
| Lecture de `game.json`, préparation d'une bataille (unités, effets, niveau) | `crates/sim/src/data/` |
| Règles, statistiques et attaques des unités, projectiles, magies, sorts, niveaux, réserves d'ennemis | `public/assets/data/game.json` (voir plus bas) |
| Enchaînement des écrans, clavier et souris | `crates/app/src/game.rs` |
| Un écran hors bataille (accueil, héros, carte et fenêtre de niveau, formation, menus, prologues) | `crates/app/src/screens/` (un fichier par écran) |
| Bataille : caméra, commandes, touches | `crates/app/src/scene.rs` |
| Barre de bataille, menu de pause, résultats, curseur d'ordre | `crates/app/src/hud.rs` |
| Dessin du décor et des unités ; brouillard et météo | `crates/app/src/draw.rs` ; `crates/app/src/fx.rs` |
| Briques d'interface (boutons, panneaux, fenêtres…) | `crates/app/src/bricks.rs` |
| Rendu, textures, chargement des planches | `crates/app/src/gpu.rs`, `crates/app/src/atlas.rs` |
| Fichiers du jeu (disque, `.exe` ou réseau), sauvegarde, son | `crates/app/src/assets.rs`, `crates/app/src/save.rs` et `storage.rs`, `crates/app/src/audio.rs` |
| Version web (page, chargement, curseur dessiné par le jeu) | `crates/app/src/web.rs`, `index.html`, `crates/app/src/cursor.rs` |
| Fichiers des portraits et médaillons de chaque unité | `crates/app/src/menu_data.rs` (`UNIT_FILES`) |
| Place et échelle des images d'un décor | `public/assets/backgrounds/<décor>.json` |

## Ce qui change par rapport à l'original

- **21:9** : vue de bataille plus large et plus haute (`VIEW_H`, `scene.rs`), écrans qui s'adaptent à la fenêtre sans bandes noires, image nette à toute résolution.
- **Écrans refaits** : accueil, choix du héros, carte, formation, menus, résultats. **Repeints** : Goblin, Little Hobbit, Troll, la grotte, les décors de forêt et des ruines, la goutte de pluie.
- **Bataille** : une unité ne dépasse plus un ennemi pendant la recharge de son attaque. Au corps à corps elle avance jusqu'à le toucher, à distance elle reste à portée de tir. Les élans d'un coup (chevalier, taureau, démon) s'arrêtent aussi au contact : ils ne traversent plus une unité, une caverne ou un bâtiment.
- **Grottes** : les ennemis sortent par l'entrée de la grotte, d'abord dans l'ombre, puis vont se poster devant, tout au long de la bataille et pas seulement quand le joueur approche ; une grotte par décor (forêt, ruines, désert, glace, lave).
- **Vitesse** × 1, × 2 ou × 3, réglée dans les Options ou en bataille (touche M, menu), et gardée d'une bataille à l'autre ; pas de fenêtres surgissantes (aide, succès, « saving completed »).
- **Pas de prologue** : une nouvelle partie commence directement sur la carte du monde.
- **Unités en plus**, débloquées sans succès (`achievement_update`, `save.rs`) : le Devil Goblin après le niveau 7, les Power Goblins après l'Extra 6 (un seul emplacement qui fait sortir les 5 goblins de ce niveau, un de chaque : rouge feu, vert poison, bleu glace, jaune foudre, rose ténèbres ; `team` de leur ligne dans `game.json`), le Dark Angel après l'Extra 7, l'Undying Primal (poison) après l'Épreuve 4 ; deux unités d'Epic War 4 : le Phantom après le niveau 10, le Yeti après l'Extra 4 (planches extraites avec `flash-toolkit`, voir `games/ew4`). Réserve de la formation : 5 unités par ligne, 3 lignes par page.
- **Héros en plus**, venus d'Epic War 4 et jouables dès le début : Popo the Epic Dwarf (4, tire au canon, en cloche, une boule à pointes qui explose en l'air et projette 11 aiguilles en étoile), Simon the Magician (5, sur son dragon, fait jaillir des pics de glace : trois coups), Cassandra the Queen (6, sur sa licorne, tire trois flèches de foudre). Chacun a son emplacement de sauvegarde ; l'écran des héros les range en deuxième colonne. Ils reprennent les thèmes musicaux des héros d'origine (`hero_theme`, `menu_data.rs`) et n'ont pas de fin écrite (la dernière victoire ramène à la carte).
- **Brouillard et météo** calculés pour la largeur de l'écran ; la pluie et la neige tombent jusqu'à la barre du bas.
- **Curseur** peint (pointe de lance, qui s'illumine sur ce qui est cliquable).

Les touches de bataille sont celles de l'original (elles sont décrites dans le README de la version fidèle, retiré du dépôt : voir l'historique git).

## Version web

- Dessin en WebGPU, sinon en WebGL2 (`?webgl` dans l'adresse force WebGL2).
- Sauvegarde dans le stockage du navigateur.
- Site publié (`pnpm ew5-rust:build`) : un manifeste (`assets/manifest.json`, fait par `asset-manifest.mjs`) donne l'empreinte de chaque fichier. Le jeu demande chaque fichier avec son empreinte dans l'adresse et le garde dans le cache du navigateur (Cache API) : une deuxième visite ne retélécharge rien. Une image remplacée change d'empreinte, donc d'adresse : elle est prise au rechargement suivant, et l'ancienne quitte le cache.
- En développement (`trunk serve`, sans manifeste), le jeu redemande au serveur si chaque fichier a changé : une image remplacée est prise au rechargement de la page.
- Le son s'ouvre au premier clic ou à la première touche, comme le veut le navigateur.
- Essayé dans Chrome et Firefox sous Windows ; pas encore dans Safari.

## Assets

Tout est nommé en anglais et rangé par usage. Les images sont des **textures compressées BC7** (`.ktx2`), chaque niveau de mipmap compressé en zstd, après un passage « RDO » qui rend le BC7 plus compressible (un tiers de place en moins, écart invisible). Pour faire ou refaire une texture : `cargo run --release -p ew5-textures -- <image.png | dossier> <sortie>` (options et réglages en tête de `crates/textures/src/main.rs`) ; un dossier de `.ktx2` encore en zlib peut lui être donné tel quel (`public/assets public/assets` : converties sur place). Une carte graphique qui ne lit pas le BC7 (téléphones, tablettes, certains navigateurs en WebGL2) reçoit les textures décodées au chargement, à demi-résolution (2e niveau de mipmap des fichiers) : même mémoire, image un peu plus douce. Pour l'essayer sur une carte qui lit le BC7 : `EW5_NO_BC7=1` sur PC, `?nobc7` dans l'adresse sur le web. Les sons sont en Ogg Vorbis.

| Dossier | Contenu |
|---|---|
| `data/` | `game.json` (tout le contenu du jeu : règles, unités, projectiles, magies, sorts, niveaux, carte) et `cutscenes.json` (textes des prologues et fins) |
| `audio/` | Musiques (`bgm_*`) et bruitages |
| `sprites/` | Planches animées, rangées par type (`units/`, `buildings/`, `projectiles/`, `effects/`, `decor/`, `hud/`) : pour chaque symbole, une fiche `<symbole>.json` (poses, animations) et ses images `<symbole>_0.ktx2`… |
| `backgrounds/` | Décors de bataille : `<décor>.json` et ses images `<décor>-ground.ktx2` (devant) et `<décor>-backdrop.ktx2` (derrière) |
| `ui/` | Interface : fonds, boutons, carte, curseurs d'ordre, cadres, polices, portraits, médaillons, compétences, objets, succès |

Les assets ont été extraits une fois du jeu Flash, puis agrandis par IA (× 2 pour les unités et les décors, × 4 pour l'interface). Ils ne sont plus régénérés : on les modifie ou on les remplace directement. Pour remplacer une image, voir [art/README.md](art/README.md#images-refaites-à-la-main).

### `game.json`

Tout le contenu du jeu, lisible et modifiable à la main, sans recompiler :

| Section | Contenu |
|---|---|
| `rules` | mana maximale, position de départ des drapeaux, bâtiments en même temps, unités par portail et par vague |
| `units` | statistiques de chaque unité (PV, attaque, résistances, protections, vitesse, population…) |
| `items`, `abilities` | objets et compétences, et ce qu'ils ajoutent aux statistiques (`health`, `attack`, `resist_slash`, `attack_elemental`…) |
| `kinds` | ce que fait chaque sorte d'unité (voir ci-dessous) |
| `ammo` | projectiles : planche, gravité, `bomb` (explose au sol, frappe à cette image), élément, coup, impact dessiné, sons ; `burst` : la bombe explose aussi en l'air après `fuse` images de vol et, au lieu de frapper, lance `count` projectiles `ammo` en étoile tous les `step` degrés (boule de Popo) ; `stick` : le projectile reste planté au sol ce nombre d'images ; `ceiling` : il disparaît au-dessus de cette hauteur |
| `magic` | magies des unités, par élément : coups aux images de l'animation, sons ; `atCaster` : sur l'unité plutôt que sur sa cible |
| `spells` | sorts du joueur : `kind` (`heal`, `rage`, `shield`, `regen`, `firstaid`, `damage`, `tornado`, `meteor`, `arrows`, `build`), images où il frappe, `power` (dégâts ou soins), élément, coup, `parts` (animations décalées de `dx`, retardées de `delay` images, à l'échelle `scale`), bâtiment construit, sons |
| `blood` | sang de chaque couleur : giclée, grande giclée, flaque |
| `bodyParts` | morceaux du corps quand une unité éclate |
| `enemyVariants`, `wavePools` | ennemis renforcés, réserves des portails et des vagues |
| `stages`, `worldMap` | niveaux et carte du monde |

Un coup (dans `kinds`, `ammo`, `magic`, `spells`) frappe au plus `targets` ennemis, dégâts × `mult` ; avec la chance `chance` (moins la protection de la cible), il donne l'effet `stun` (recul, sonnée) ou `fly` (projetée), recul `knock` ; `fatality` : chance que la cible tuée éclate en morceaux.

`kinds`, ce que fait chaque sorte d'unité, image par image de sa planche. Une image de l'animation d'attaque joue pendant l'attaque, une image du repos à chaque tour de cette animation, une image de la mort pendant que l'unité meurt :

```json
"viegraf": {
  "symbol": "viegraf_mc",
  "hits": [{ "frames": [68, 86], "targets": 2, "mult": 0.2, "effect": "stun", "chance": 0.8, "knock": 2, "fatality": 0.2,
             "fx": { "kind": "fatal", "dx": -60, "dy": -50, "scale": 1.2 }, "sounds": [{ "name": "hit_slash2", "volume": 0.6 }] }],
  "sounds": [{ "frames": [64], "name": "voice_heroknight", "volume": 0.7 }]
}
```

- `base` : la ligne de `units` dont elle prend les statistiques (par défaut, son propre nom) ; `symbol` : sa planche ;
- `hits` : coups portés aux images `frames` : au plus `targets` ennemis dans la zone de frappe de l'image (ou le corps de l'unité avec `area: "body"`, comme la brûlure du phénix au repos), le coup lui-même (`targets`, `mult`, `effect`, `chance`, `knock`, `fatality`, voir plus haut) ; `fx` : impact dessiné si le coup touche (`slash`, `pierce`, `strike`, `crush`, `fatal`, `magic`, `impact`), décalé de `dx`, `dy` (`dx` < 0 : devant l'unité) ; `sounds` : joués si le coup touche ;
- `shots` : tirs (`ammo` : `ARROW`, `SPEAR`, `STONE`, `BOMB`…, hauteur `dy`, `dx` devant l'unité, vitesse `speed` plus un tirage jusqu'à `speedRandom`, `aimed` : vers l'ennemi visé, `lift` : tir en cloche, vitesse verticale de départ, `speed` étant alors toute horizontale) ;
- `magic` : images où l'unité lance sa magie ; `sounds` : sons joués aux images `frames` ;
- `heals` : soins de `amount` PV (± 10 %) aux alliés dans la zone de frappe de l'image (autels, châteaux) ;
- `spawns` : unités qui sortent d'un bâtiment (`unit`), une toutes les `every` images (tirage entre les deux), au plus `max` en vie (châteaux) ;
- `walk` : marche par à-coups, l'unité n'avance que pendant ces images de sa marche, à `speed` px par image (Golem, Earth Dragon, les bonds de l'Iron Fortress) ;
- `dashes` : élans, l'unité avance de `speed` px par image entre deux images (`[76, 101]`), jusqu'à toucher un ennemi (sauf pendant la mort : le bomber fonce dans le tas) ;
- `dies` : images où l'unité se tue : le bomber passe ainsi à son animation de mort, où il fonce puis explose.

Les batailles de référence (`cargo test`) disent si une modification change le déroulement des batailles.

## Vérifier

`cargo test` vérifie :

- **les batailles** (`crates/app/tests/battles.rs`) : 10 scénarios (`references/battles.json` : niveau, héros, armée, sorts, graine, 100 ordres) sont préparés comme en jeu, rejoués, et doivent retrouver tous les 100 pas la même empreinte de l'état visible (unités, positions, points de vie, mana, résultat). Une réorganisation du code ne doit rien y changer. Après un changement voulu des règles, réécrire les empreintes : `EW5_WRITE_REFERENCES=1 cargo test --release -p ew5 --test battles` ;
- ce que font les unités hors de leurs coups (`crates/app/tests/moves.rs`) : le bomber qui se tue, fonce et explose, le phénix qui brûle au repos, la marche du Golem et de l'Iron Fortress, les sorts de construction, les hobbits du château, les soins de l'autel ;
- l'IA, les écrans, la sauvegarde, les sons, les fonctions mathématiques et le hasard de la simulation.

Captures sans fenêtre, pour regarder un écran ou une bataille :

```bash
cargo run --release -p ew5 -- --capture image.png --screen map
```

```bash
cargo run --release -p ew5 -- --capture image.png --stage 3 --formation hobbit,dwarf --steps 600
```

Autres options en tête de `crates/app/src/main.rs` (`--show victory`, `--mouse`, `--cast`, `--size`…).

## Reste à faire

- Reprendre dans le `.exe` la sauvegarde du jeu web.
- Précharger le niveau dès l'ouverture de sa fenêtre, pour que les batailles démarrent sans attente.
- Baisser la résolution sur les machines lentes ; afficher les images par seconde.
- Repeindre les décors de glace, de lave, de sable et du village.
- Goblins recolorés dans le style du goblin redessiné, objets et succès plus nets, grand portrait du paladin, accueil repeint plus défini, taille du Devil Goblin et des boss.
- Signer le `.exe`, pour éviter l'avertissement de Windows SmartScreen.
- Vérifier en vraie bataille l'animation Victory / Defeat.
