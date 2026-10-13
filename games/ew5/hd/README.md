# EW5 Remake

Refonte complète d'Epic War 5 **en HD et en 21:9**, propre de bout en bout, en **Rust** : le même jeu dans le navigateur (WebAssembly) et sur PC (`.exe`).

`../faithful` reste la version fidèle au jeu d'origine : elle sert de référence (règles, données, comportement). Ici, on garde le même jeu, mais tout ce qui s'affiche est refait pour les écrans d'aujourd'hui.

> Les assets de `public/assets/` sont extraits du jeu original (© Rudy Sudarto). Ils sont réservés à un usage personnel et ne doivent pas être publiés.

## Objectifs

| Objectif | Ce que ça veut dire |
|---|---|
| **HD** | Aucune image floue ou pixelisée, même sur un écran 4K. Les unités et décors vectoriels de Flash sont redessinés à haute résolution ; les illustrations (bitmaps) sont agrandies par IA. |
| **21:9 natif** | Tous les écrans sont pensés pour le 21:9 et s'adaptent au 16:9 et aux fenêtres du navigateur sans bandes noires. Plus de scène 700 × 476 mise à l'échelle. |
| **Propre** | Un seul jeu en Rust, sans l'interprète Flash ni DOM : le même code dessine dans le navigateur et dans la fenêtre du `.exe`. |
| **Même jeu** | Mêmes règles, mêmes données (`game.json`), mêmes sons. Les combats ne changent pas. |
| **Rapide** | 60 fps ou plus avec des milliers d'unités : un seul appel de dessin (`wgpu`), textures compressées, aucune allocation dans la boucle. |

## Lancer

Il faut [Rust](https://rustup.rs), sa cible WebAssembly et [Trunk](https://trunkrs.dev), qui compile le jeu pour le navigateur et le sert (une seule fois, environ 15 min pour Trunk) :

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install trunk --locked
```

```bash
cargo install wasm-bindgen-cli --version 0.2.129
```

(`wasm-bindgen` à la version de `Cargo.lock`, indiquée dans `Trunk.toml` : sans lui, Trunk le téléchargerait.) Puis, à la racine du projet :

```bash
pnpm ew5-hd:dev
```

Le jeu s'ouvre sur http://localhost:5174 (`trunk serve`, dans ce dossier) ; il est recompilé et la page rechargée à chaque changement du Rust (une vingtaine de secondes). La version fidèle (`pnpm ew5:dev`, port 5173) peut tourner en même temps.

| Commande | Effet |
|---|---|
| `cargo run --release -p ew5` (dans `games/ew5/hd`) | Le jeu sur PC, dans une fenêtre (`-- --stage 3` : directement ce niveau) |
| `cargo test` (dans `games/ew5/hd`) | Toutes les vérifications (voir [Vérifier](#vérifier)) |
| `pnpm ew5-hd:build` (ou `trunk build` dans `games/ew5/hd`) | Le site à publier, dans `dist/` : la page, le jeu en WebAssembly et les assets |
| `pnpm ew5-hd:exe` | Le jeu pour PC en un seul fichier, à copier n'importe où : `exe/EpicWar5HD.exe` (environ 250 Mo, pas dans git). Les assets sont rangés à la fin du `.exe` (`ew5-pack`, `assets.rs`) ; pas de fenêtre de console (option `windowed`), les erreurs de démarrage dans une fenêtre de message ; icône du jeu (`app/icon.ico`, `build.rs`). Sauvegardes dans `%APPDATA%\EpicWar5HD` |

Si Trunk répond `invalid value '1' for '--no-color'`, c'est que la variable d'environnement `NO_COLOR` vaut `1`, ce qu'il ne sait pas lire : la retirer (ou lui donner `true`).

## Règles et commandes

Identiques à l'original : voir le [README de la version fidèle](../faithful/README.md).

## Organisation

| Dossier | Rôle |
|---|---|
| `app/` | Le jeu (crate `ew5`) : rendu `wgpu`, fenêtre `winit`, pour PC (`main.rs`) et pour le web (`web.rs`) |
| `app/src/game.rs` | Enchaînement des écrans, sauvegarde des résultats, clavier et souris |
| `app/src/screens/` | Les écrans hors bataille, un fichier par partie du jeu (voir [Écrans](#écrans)) |
| `app/src/scene.rs`, `hud.rs`, `banner.rs` | La bataille : caméra, commandes, pas de simulation ; barre du bas, menu, résultats ; bannière Victory / Defeat |
| `app/src/draw.rs`, `fx.rs`, `text.rs` | Dessin de la bataille : décor, unités, barres de vie, effets ; brouillard et météo ; chiffres de dégâts |
| `app/src/bricks.rs`, `paint.rs`, `area.rs`, `fonts.rs`, `ui.rs` | Les briques d'interface dont les écrans sont faits (voir [Briques d'interface](#briques-dinterface)), leurs formes et dégradés, le texte, les images |
| `app/src/gpu.rs`, `atlas.rs`, `headless.rs` | Rendu (pièces instanciées, un seul appel de dessin), pages de texture, choix de la carte graphique et rendu sans fenêtre |
| `app/src/assets.rs`, `storage.rs`, `save.rs`, `audio.rs` | Fichiers du jeu (disque ou `fetch`), stockage et sauvegarde, sons |
| `sim/` | La simulation de bataille (crate `ew5-sim`) : unités, IA, projectiles, sorts, états, règles du niveau ; données du jeu et préparation d'une bataille (`data.rs`) |
| `references/` | Batailles de référence, figées dans git (voir [Vérifier](#vérifier)) |
| `tools/textures/` | L'outil qui fait les textures du jeu (crate `ew5-textures`) : PNG → `.ktx2` (BC7, alpha prémultiplié, 5 mipmaps, zlib, taille complétée à un multiple de 64 px), le même format que l'ancien `flash-toolkit/tools/compress-textures.py`, sans Python ; donne la qualité de chaque texture (PSNR). `cargo run --release -p ew5-textures -- <image.png ou dossier> <sortie.ktx2 ou dossier>` |
| `index.html`, `Trunk.toml` | La page du jeu et ce que Trunk en fait : le jeu compilé en WebAssembly (sans le programme du `.exe`, option `exe` de `app/Cargo.toml`), les assets copiés, le site dans `dist/` (pas dans git) |
| `public/assets/` | Assets définitifs, nommés en anglais et rangés par usage : voir le [README du jeu](../README.md#assets-de-la-version-hd-hdpublicassets) |

Les commentaires « portage de `….vue` / `….ts` » des fichiers Rust renvoient à l'ancienne version Vue/TypeScript dont ils viennent, supprimée depuis : elle reste lisible dans l'historique git (avant le commit qui l'a supprimée).

## Écrans

Les textes, positions et animations repris de l'original sont de simples données (`data/cutscenes.json`, `ui/battle/<victory|defeat>/animation.json`, places des niveaux dans `screens/map.rs`). Aucune fenêtre surgissante : les messages de la carte (aide après le premier niveau, note de fin), « Achievement … Unlocked! » et « saving completed » de l'original sont supprimés.

| Écran | Fichier | Ce qu'il fait |
|---|---|---|
| Accueil | `screens/cover.rs` | Illustration 21:9 plein écran, bouton Play peint (repos et survol en fondu), sans logo. Deux versions de l'illustration au choix (bouton en bas à droite, choix gardé) : l'originale élargie et une version repeinte. Animé : braises, foyer et œil du démon, lueurs côté ange. Au clic : zoom et fondu au noir |
| Choix du héros | `screens/hero.rs` | Trois médaillons ronds (visage du héros, cerclé d'or pour le héros choisi), grand portrait 9:16, fiche (faction, nom, description, sort et construction, progression), confirmation d'effacement |
| Carte du monde et zones | `screens/map.rs` | Carte peinte 16:9 en plein écran ; carte du monde : un drapeau par zone débloquée et le drapeau vert du niveau bonus ; zone : la carte agrandie sur son quart, niveaux animés (« CLEAR ! » sous ceux gagnés), portail de la zone 4. Drapeaux et niveaux restent ancrés sur la carte quelle que soit la fenêtre. Barre du bas : Formation, Achievement, Options, Credits, et Quit (carte) ou Back (zone) |
| Choix d'un niveau | `screens/map.rs` | Titre, difficulté, description, boss, victoire et défaite, Back et Start |
| Formation, compétences, accessoires | `screens/formation.rs` | Grand portrait 9:16 de l'unité choisie, rangée du héros et des 6 unités équipées, fiche, réserve en 3 pages de 12 ; compétences et accessoires de l'unité choisie |
| Succès, options, crédits | `screens/menus.rs` | Ouverts depuis la barre de la carte, y reviennent |
| Prologues et fins | `screens/cutscene.rs` | Fond de bois plein écran, une page de texte à la fois qui monte du bas ; Next (ou Entrée, Espace, flèche droite) et la croix (ou Échap) |
| Barre de bataille | `hud.rs` | Héros et sa vie, six groupes (renfort, nombre en vie), ordres All / Selected, sorts, mana, Menu |
| Menu de bataille | `hud.rs` | Resume, vitesse × 1, × 2 ou × 3 (l'original n'avait que × 1 et × 4 ; touche M : vitesse suivante), Give Up |
| Fin de bataille | `banner.rs` | « Victory!!! » ou « Defeat!!! » de l'original (lettres qui tombent, gerbe d'éclats), par-dessus la bataille, puis les résultats |
| Résultats | `hud.rs` | Victoire ou défaite, expérience et total, unité débloquée et accessoire avec leur image |
| Curseur d'ordre | `hud.rs` | Quand des unités ou un sort sont choisis : drapeau (unités) ou lance (sort) qui suit la souris au niveau du sol, à l'échelle de la caméra, sous la barre ; « interdit » par-dessus quand le point est dans le brouillard ; sous la lance, la zone d'effet du sort (rouge pour une attaque, verte pour un soutien). Images `ui/battle/cursor-*.ktx2` |

## Bataille en 21:9

- Vue de bataille élargie et reculée : 460 unités de haut au lieu de 380 (`VIEW_H`, `scene.rs`), le bas reste au-dessus de la barre ; on voit plus de terrain en hauteur et sur les côtés.
- Rendu calé sur les vrais pixels de l'écran (zoom du navigateur et mise à l'échelle de Windows compris) : net à 100 %.
- Déplacements entre deux attaques : une unité au corps à corps continue d'avancer vers sa cible pendant son délai d'attaque ; une unité à distance (tirs, magie) reste sur place tant qu'un ennemi est à sa portée (`Battle::step`, `sim/src/battle.rs`).
- Brouillard de guerre, bandes de défilement et quantité de météo recalculés pour la largeur réelle (dans l'original, ils sont calés sur 700 px).
- Décors étendus aux nouveaux bords si besoin.
- Simulation déterministe : hasard à graine (`sim/src/random.rs`) ; la graine et les ordres du joueur suffisent à rejouer une bataille à l'identique. Les écarts des météores autour du point visé sont fixes (tirés une fois avec une graine fixe). Le sang est toujours simulé ; l'option « Blood and Gore » ne fait que le cacher.

## Version web

Le jeu compilé en WebAssembly (`web.rs`, page `index.html`), dessiné dans un canvas avec WebGPU, sinon WebGL2 si le navigateur n'a pas WebGPU ou que sa carte graphique n'y lit pas le BC7 (`?webgl` dans l'adresse force WebGL2).

- Assets lus par `fetch` (`assets.rs`) ; chaque écran télécharge ses fichiers tous ensemble (`Assets::prefetch`) et se charge entre deux images (`Game::load`), même page cachée, la dernière image restant affichée avec « Chargement… » par-dessus (après 0,4 s). Les clics et touches arrivés pendant un chargement sont ignorés.
- Sauvegarde dans le stockage du navigateur (localStorage), mêmes clés que l'ancienne version Vue : ses parties se reprennent.
- Bruitages par `kira`, musiques par le lecteur du navigateur (`<audio>`, lues au fil de l'eau, ce que `kira` ne fait pas sur le web) ; son ouvert au premier clic ou à la première touche, comme le veut le navigateur.
- Écran tactile : le doigt fait la souris (aussi sur PC).
- Curseur aux couleurs du jeu (pointe de lance, qui s'illumine sur un élément cliquable, `cursor.rs`) dessiné par le jeu lui-même, par-dessus tout, à la place de celui du système : un navigateur remplace un curseur de plus de 32 px par la flèche de base dès qu'il déborderait de la page (en bas et à droite de l'écran). Sur PC, c'est le curseur du système, aux mêmes images.

Essayé dans Chrome sous Windows, en WebGPU et en WebGL2. Pas encore essayé : Firefox, Safari (qui lit mal l'Ogg Vorbis des musiques).

## Assets HD

Les assets de `public/assets/` sont définitifs : ils ont été produits une fois à partir du jeu d'origine et ne sont plus régénérés. On les modifie ou on les remplace directement.

| Asset | Comment il a été fait |
|---|---|
| Unités, effets, projectiles | Rastérisés ×2 ; les formes qui contiennent un bitmap (la plupart des unités) agrandies par Real-ESRGAN, le vectoriel pur redessiné nativement. Les effets en demi-résolution sont restés sans IA |
| Décors de bataille | Images de sol et de fond agrandies ×2 par Real-ESRGAN, animations d'ambiance ×2 |
| Interface : illustrations, fonds, boutons (bitmaps) | Real-ESRGAN ×4 sur tous les écrans |
| Fonds plein écran | Adobe Firefly (« Développer un arrière-plan »), sources dans `../art/fonds/`, servis depuis `ui/backgrounds/` |
| Portraits des héros et des unités | Adobe Firefly, sources dans `../art/portraits/` (grands portraits 9:16, servis depuis `ui/portraits/`) ; le médaillon carré de chacun (`ui/medallions/`) y est découpé sur le visage |
| Unités redessinées | Goblin et Little Hobbit (×2), Troll : planches redessinées par IA, intégrées pose par pose sans déformation ; sources dans `../art/sprites/`, méthode dans le [README du jeu](../README.md#redessiner-une-unité) |
| Grotte (base ennemie) | Image redessinée en pleine résolution (`sprites/buildings/portal_cave_mc_1.ktx2`) |
| Décor de forêt | Sol, arrière-plan brumeux et eau animée redessinés (`backgrounds/forest-*.ktx2`, `sprites/decor/decor_5208_0.ktx2`) |

Textures : toutes les images bitmap du jeu (planches d'unités, décors de bataille, images de l'interface) sont des **textures compressées BC7** (`.ktx2`, produites par l'outil `ew5-textures` de `tools/textures/` à partir d'images PNG, voir le [README du jeu](../README.md#images-faites-à-la-main)). Elles restent compressées sur la carte graphique, 4 fois plus légères que des images décodées, sans décodage au chargement : toutes les planches du jeu tiennent en environ 300 Mo au lieu de 1,1 Go. Elles sont rangées dans des pages de 4096² (`TEXTURE_PAGE`, `scene.rs`), avec 5 niveaux de mipmap précalculés. La carte graphique doit donc lire le BC7 (tous les PC Windows et Linux avec accélération graphique) : sinon, le jeu le dit à la place de démarrer. Les images générées (chiffres de dégâts, brouillard, SVG dessinés) restent dans des pages RGBA à part. Les `.svg` de l'interface sont dessinés au chargement (`resvg`), à la taille voulue.

Sons (`public/assets/audio/`) : les 65 musiques, bruitages et voix sont en Ogg Vorbis (`.ogg`, qualité 6, fréquence et canaux d'origine) ; convertis une fois depuis les `.mp3`, `.wav` et `.webm` (Opus) d'origine, départ des musiques recalé à 0 pour qu'elles bouclent sans coupure. `audio/index.json` donne le format de chacun.

## Briques d'interface

Tous les écrans sont assemblés à partir des briques de `bricks.rs` (méthodes de `Ui`) : un écran ne dessine lui-même que ce qui lui est propre (la carte, les losanges de difficulté…). Les tailles sont en px de la scène 1920 × 824, mise à l'échelle de la fenêtre.

| Brique (`Ui::…`) | Rôle |
|---|---|
| `menu_screen` | Gabarit des écrans plein écran (héros, formation, compétences, accessoires, succès, options, crédits) : fond bois, poutre du titre, zone centrale, poutre des boutons, message qui s'efface ; renvoie la zone centrale et l'intérieur de la poutre des boutons |
| `dialog` | Fenêtre par-dessus l'écran : calque assombri et panneau centré ; renvoie la boîte du panneau et le clic à côté |
| `panel` | Panneau de tôle bordé d'acier, une équerre à chaque coin |
| `button` | Bouton parchemin (4 variantes), plus clair au survol, grisé si désactivé ; renvoie le clic. `Ui::space_between` place les boutons d'une barre |
| `gear` | Engrenage d'acier fixe (au-dessus des grands portraits, anneau des médaillons) |
| `gear_frame` | Médaillon rond dans un engrenage ou un anneau orné (`Layers`, `GearLook`, `Band`) : portrait d'une unité, compétence, objet, succès, cadenas ; renvoie la case du médaillon |
| `medallion` | Image en couches (fond puis portrait, disque puis icône…) dans une case carrée ou ronde, avec un anneau (`Layers`, `Ring`) |
| `heading` | En-tête d'un panneau (`Heading`) : petite ligne en capitales, grand titre cerclé d'encre, filet d'acier ; renvoie sa hauteur |
| `board`, `tag` | Plaque noire cerclée d'acier (fiches, objectifs, ordres) ; petite étiquette posée sous un engrenage |
| `progress` | Jauge (`Gauge`) : progression d'une partie, vie du héros, renfort, mana, chargement ; renvoie sa hauteur |

Les effets de l'ancienne interface CSS sont refaits ainsi : anneaux et ombres, cases rondes, halos par les formes du shader (`gpu::SOLID`, `gpu::ELLIPSE` : rectangles et disques à bord net ou flou, image découpée en rond ; `paint.rs`) ; dégradés dessinés à la demande dans une zone réservée (`paint.rs`, `area.rs`) ; filtres (luminosité, gris, sépia, saturation) et ombres d'images calculés une fois au chargement des SVG (`ui.rs`) ; bordure d'acier en 9 morceaux, bords répétés.

## Vérifier

`cargo test` (dans `games/ew5/hd`) :

- **Simulation** (`sim/tests/reference.rs`) : rejoue les 10 batailles de référence de `references/` (`reference.json` : 5 batailles, animations factices ; `reference-real.json` : 5 batailles avec les vraies planches) et vérifie, tous les 100 pas sur 6000, la même empreinte d'état et les mêmes sons et textes, au bit près. Ces références ont été écrites par l'ancienne version TypeScript avant sa suppression : elles sont figées, et le test échoue si elles manquent. Si une règle du jeu change exprès, ce test le dira : il faudra alors refaire des références avec la version Rust, en vérifiant la bataille à la main.
- **Préparation des batailles** (`app/tests/setup.rs`) : symboles à charger et données de la simulation identiques à celles de `references/setups-real.json`.
- **Écrans, briques, texte, sauvegarde, son** (`app/tests/`) : enchaînements d'écrans, clics, aller-retour de la sauvegarde, décodage de tous les sons ; des essais rendus dans `target/` (`bricks-check.png`, `text-check.png`, `ui-check.png`) pour l'œil. Les essais rendus sans fenêtre demandent une carte graphique qui lit le BC7 (sous Linux sans écran : `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`, sinon ils ne font rien).

Captures sans fenêtre, pour vérifier un écran ou une bataille : `cargo run --release -p ew5 -- --capture image.png --screen cover` (ou `hero`, `hero:confirm`, `prologue-1:page:2`, `map`, `area1:level:1`, `formation:equip:1,skills`, `formation:slot:3,accessory`, `achievements:medal:5`, `options`, `credits`) ; `-- --capture image.png --stage 3 --hero heroknight --formation hobbit,dwarf --steps 600` (avec `--show menu`, `victory`, `defeat` ou `banner`) pour une bataille, le héros choisi ; `--mouse 900` y place la souris (x en px, curseur d'ordre) et `--cast s_fire` choisit un sort (à donner aussi dans `--spells`) ; `--size 1600x824` pour la taille.

## Feuille de route

Ce qu'il reste à faire, et pourquoi.

### Le portage en Rust

Fait pas à pas, chaque étape laissant un jeu qui marche, la simulation vérifiée par comparaison avec l'ancienne version TypeScript.

| Étape | Tâche |
|---|---|
| ✅ 1 | ~~**Simulation de bataille déterministe**~~ (en TypeScript) : hasard à graine, journal des ordres du joueur, empreinte de l'état |
| ✅ 2 | ~~**Simulation en Rust**~~ (`sim/`), d'abord appelée par l'ancien jeu web à la place du TypeScript ; batailles identiques au bit près, sons et textes compris. `sin`, `cos`, `atan2` écrits à la main (`sim/src/simmath.rs`), car ceux de V8 et de Rust différaient parfois d'un bit |
| ✅ 3 | ~~**Bataille en Rust avec `wgpu`**~~ (`app/`) : planches et décors `.ktx2`, rendu, décor, unités, effets, brouillard, météo, chiffres de dégâts, caméra et commandes |
| ✅ 4 | ~~**Briques d'interface en Rust**~~ : images, texte (Cinzel et Libre Caslon mis en forme par `rustybuzz`, à moins d'un pixel du navigateur), les dix briques |
| ✅ 5 | ~~**Interface de bataille**~~ : barre du bas, menu, bannière Victory / Defeat, résultats, barre de chargement |
| ✅ 6 | ~~**Écrans, enchaînement, sauvegarde**~~ : tous les écrans, chacun comparé au navigateur (même rendu au pixel près, à quelques décalages d'un pixel) ; sauvegarde (un fichier par héros dans le dossier des données de l'utilisateur sur PC, `storage.rs`) |
| ✅ 7 | ~~**Son**~~ (`kira`) : musique de chaque écran en boucle avec fondu enchaîné, bruitages de la bataille (plus bas hors de l'écran, au plus 4 fois le même son), volumes à 4 crans |
| ✅ 8 | ~~**Version web du jeu Rust**~~ : voir [Version web](#version-web) |
| ✅ 9 | ~~**Fin de la version Vue/TypeScript**~~ : batailles de référence figées dans git (`references/`), jeu Rust en page principale, puis suppression du jeu Vue/TypeScript (`src/`), de ses outils (`tools/`) et des images `.avif` de l'interface (le jeu lit les `.ktx2`) |
| ✅ 10 | ~~**`.exe` Windows avec ses assets**~~ : un seul fichier à distribuer, `pnpm ew5-hd:exe` (voir [Lancer](#lancer)) |

### Pas repris de l'ancienne version Vue

| Tâche | Pourquoi |
|---|---|
| Préchargement du niveau dès l'ouverture de sa fenêtre (et au survol de son point sur la carte), Start immédiat | Les batailles démarrent sans attente |
| Résolution automatique : sous 50 images/s, dessin à une résolution plus basse | Fluidité sur les machines lentes |
| Statistiques de performance (`F3`) | Mesurer les images par seconde en jeu |
| Écran titre : air qui tremble au-dessus des flammes et cheveux de l'ange qui ondulent | Effet de l'ancien écran titre (WebGL2) |
| Outils de la console (ouvrir un écran, rejouer une bataille et vérifier l'état, télécharger une bataille de référence) | Remplacés en partie par les captures et `cargo test` (voir [Vérifier](#vérifier)) |

### Version PC (`.exe`)

| Tâche | Pourquoi |
|---|---|
| **Import de la sauvegarde du navigateur** | La sauvegarde du jeu web est dans le stockage du navigateur ; le `.exe` la range dans un fichier, il faut pouvoir la reprendre |
| **Préchargement des planches dès l'écran titre** | Les batailles démarrent sans attente, le temps que le joueur choisisse son héros |
| Signature du `.exe` (certificat de signature de code) | Téléchargé, un `.exe` non signé déclenche l'avertissement de Windows SmartScreen (« Informations complémentaires » puis « Exécuter quand même ») |

### Graphismes

| Tâche | Pourquoi |
|---|---|
| Goblins recolorés (variantes ennemies) dans le style des nouvelles planches | Les variantes gardent l'ancien style à côté du goblin redessiné |
| Autres bases et décors de bataille ; vérifier que le ciel remplit l'écran avec la caméra plus éloignée (`VIEW_H` 460) | Seuls la forêt et la grotte sont redessinées ; la caméra plus haute peut montrer le haut du décor |
| Objets et succès plus nets | Encore un peu flous à grande taille |
| Portrait du paladin | Il manque son grand portrait 9:16 |
| Accueil repeint en plus haute résolution | La version repeinte est moins définie que l'originale élargie |
| Taille du Devil Goblin, variantes de boss | À ajuster pour qu'ils se distinguent des unités normales |

### Nettoyage et licence

| Tâche | Pourquoi |
|---|---|
| Adapter ou retirer la commande `hd-sync` de flash-toolkit | Elle recopierait dans la version HD les anciens fichiers Flash (`ui.json`, `ui/svg`, `ui/img`) devenus inutiles |
| Mention d'edermunizz dans l'écran des crédits | Les calques du niveau bonus (« Free Pixel Art Forest ») demandent de citer l'auteur |
| Vérifier en vraie bataille l'animation Victory / Defeat | Refaite sans le Flash, testée seulement hors bataille |
