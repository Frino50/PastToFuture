# Epic War 5 — version Rust

Le même jeu qu'Epic War 5 (mêmes règles, données et sons), refait en **HD et en 21:9**, en **Rust** : dans le navigateur (WebAssembly) et sur PC (`.exe`). La version fidèle (`../faithful`) reste la référence du jeu d'origine.

> Les assets de `public/assets/` viennent du jeu original (© Rudy Sudarto) : usage personnel uniquement, jamais publiés.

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
| `pnpm ew5-rust:dev` (à la racine) | Le jeu dans le navigateur sur http://localhost:5174, recompilé à chaque changement |
| `cargo run --release -p ew5` (dans `games/ew5/rust`) | Le jeu sur PC, dans une fenêtre (`-- --stage 3` : directement ce niveau) |
| `pnpm ew5-rust:exe` | Le jeu pour PC en un seul fichier à copier n'importe où : `exe/EpicWar5Rust.exe` (environ 250 Mo, pas dans git). Il contient ses images : à refaire après chaque changement d'asset. Sauvegardes dans `%APPDATA%\EpicWar5Rust` |
| `pnpm ew5-rust:build` | Le site à publier, dans `dist/` |
| `cargo test` (dans `games/ew5/rust`) | Toutes les vérifications |

Si Trunk répond `invalid value '1' for '--no-color'`, retirer la variable d'environnement `NO_COLOR`.

## Dossiers

| Dossier | Contenu |
|---|---|
| `app/` | Le jeu (crate `ew5`) : `main.rs` pour PC, `web.rs` pour le navigateur, `game.rs` l'enchaînement des écrans, `screens/` un fichier par écran, `scene.rs` et `hud.rs` la bataille et sa barre, `draw.rs` et `fx.rs` le dessin (décor, unités, brouillard, météo), `bricks.rs` les briques d'interface, `gpu.rs` et `atlas.rs` le rendu et les textures |
| `sim/` | La simulation de bataille et les données du jeu (crate `ew5-sim`) |
| `tools/textures/` | L'outil qui fait les textures du jeu à partir de PNG (crate `ew5-textures`, voir le [README du jeu](../README.md#images-refaites-à-la-main)) |
| `references/` | Batailles de référence, figées, pour les tests |
| `public/assets/` | Les assets du jeu (voir [Assets](#assets)) |
| `index.html`, `Trunk.toml` | La page web et sa compilation |

## Ce qui change par rapport à l'original

- **21:9** : vue de bataille plus large et plus haute, tous les écrans s'adaptent à la fenêtre sans bandes noires, image nette à toute résolution.
- **Écrans refaits** : accueil, choix du héros, carte, formation, menus, résultats ; les unités et les décors principaux repeints.
- **Bataille** : une unité ne dépasse plus un ennemi pendant la recharge de son attaque. Au corps à corps elle avance jusqu'à le toucher, à distance elle reste à portée de tir (règle `HOLD_IN_REACH`, `sim/src/battle.rs`).
- **Vitesse** × 1, × 2 ou × 3 (touche M) ; pas de fenêtres surgissantes (aide, succès, « saving completed »).
- **Brouillard et météo** calculés pour la largeur de l'écran ; la pluie et la neige tombent jusqu'à la barre du bas.
- **Curseur** peint (pointe de lance, qui s'illumine sur ce qui est cliquable).
- **Niveau bonus** « The Twilight Forest » (drapeau vert de la carte du monde).

## Version web

- Dessin en WebGPU, sinon en WebGL2 (`?webgl` dans l'adresse force WebGL2). La carte graphique doit lire les textures BC7 : sinon le jeu le dit au lieu de démarrer.
- Sauvegarde dans le stockage du navigateur.
- Le jeu demande toujours au serveur si un fichier a changé : une image remplacée est prise au rechargement suivant de la page.
- Le son s'ouvre au premier clic ou à la première touche, comme le veut le navigateur.
- Essayé dans Chrome sous Windows ; pas encore dans Firefox ni Safari.

## Assets

Tout est nommé en anglais et rangé par usage. Les images sont des **textures compressées BC7** (`.ktx2`) ; les sons sont en Ogg Vorbis.

| Dossier | Contenu |
|---|---|
| `data/` | `game.json` (unités, objets, compétences, niveaux, carte) et `cutscenes.json` (textes des prologues et fins) |
| `audio/` | Musiques (`bgm_*`) et bruitages |
| `sprites/` | Planches animées, rangées par type (`units/`, `buildings/`, `projectiles/`, `effects/`, `decor/`, `hud/`) : pour chaque symbole, une fiche `<symbole>.json` (poses, animations) et ses images `.ktx2` |
| `backgrounds/` | Décors de bataille : `<décor>.json` (place et échelle de chaque image) et ses images `<décor>-ground.ktx2` (devant) et `<décor>-backdrop.ktx2` (derrière) |
| `ui/` | Interface : fonds, boutons, carte, curseurs, cadres, polices, portraits, médaillons, compétences, objets, succès |

Les assets ont été extraits une fois du jeu Flash, puis agrandis par IA (× 2 pour les unités et les décors, × 4 pour l'interface). Ils ne sont plus régénérés : on les modifie ou on les remplace directement. Les images refaites à la main ont leur source dans `../art/` (voir le [README du jeu](../README.md)).

## Vérifier

`cargo test` vérifie :

- que la simulation rejoue les batailles de `references/` à l'identique (elles ont été enregistrées par l'ancienne version TypeScript ; les règles ajoutées depuis y sont désactivées) ;
- la préparation des batailles, les écrans, la sauvegarde et les sons.

Captures sans fenêtre, pour regarder un écran ou une bataille :

```bash
cargo run --release -p ew5 -- --capture image.png --screen map
```

```bash
cargo run --release -p ew5 -- --capture image.png --stage 3 --formation hobbit,dwarf --steps 600
```

Autres options en tête de `app/src/main.rs` (`--show victory`, `--mouse`, `--cast`, `--size`…).

## Reste à faire

- Reprendre dans le `.exe` la sauvegarde du jeu web.
- Précharger le niveau dès l'ouverture de sa fenêtre, pour que les batailles démarrent sans attente.
- Baisser la résolution sur les machines lentes ; afficher les images par seconde.
- Repeindre les décors de glace, de lave, de sable et du village (forêt et ruines sont faites).
- Goblins recolorés dans le style du goblin redessiné, objets et succès plus nets, grand portrait du paladin, accueil repeint plus défini, taille du Devil Goblin et des boss.
- Signer le `.exe`, pour éviter l'avertissement de Windows SmartScreen.
- Citer edermunizz (décor du niveau bonus) dans les crédits.
- Vérifier en vraie bataille l'animation Victory / Defeat.
