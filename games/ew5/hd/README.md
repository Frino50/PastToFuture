# EW5 Remake

Refonte complète d'Epic War 5 **en HD et en 21:9**, propre de bout en bout.

`../faithful` reste la version fidèle au jeu d'origine : elle sert de référence (règles, données, comportement). Ici, on garde le même jeu, mais tout ce qui s'affiche est refait pour les écrans d'aujourd'hui.

> Les assets de `public/assets/` sont extraits du jeu original (© Rudy Sudarto). Ils sont réservés à un usage personnel et ne doivent pas être publiés.

## Objectifs

| Objectif | Ce que ça veut dire |
|---|---|
| **HD** | Aucune image floue ou pixelisée, même sur un écran 4K. Les unités et décors vectoriels de Flash sont redessinés à haute résolution ; les illustrations (bitmaps) sont agrandies par IA. |
| **21:9 natif** | Tous les écrans sont pensés pour le 21:9 et s'adaptent au 16:9 et aux fenêtres du navigateur sans bandes noires. Plus de scène 700 × 476 mise à l'échelle. |
| **Propre** | Interface écrite en Vue, sans l'interprète Flash (`flash.ts`). Code lisible, typé, organisé par écran. |
| **Même jeu** | Mêmes règles, mêmes données (`game.json`), mêmes sons. Les combats ne changent pas. |
| **Rapide** | 60 fps ou plus avec des milliers d'unités, comme `ew5` : un seul appel de dessin WebGL2, aucune allocation dans la boucle. |

## Ce qui est repris d'ew5 tel quel

Le cœur du jeu est déjà propre et indépendant de Flash ; il est conservé :

- **Simulation** (`src/game/world.ts`, `stage.ts`, `effects.ts`…) : unités, IA, projectiles, sorts, états, brouillard, météo.
- **Rendu** (`flash-toolkit/runtime/renderer`, moteur commun) : WebGL2 instancié, tableau de textures, un seul appel de dessin.
- **Sauvegarde, données, sons** (`save.ts`, `gameData.ts`, `flash-toolkit/runtime/audio`).

## Ce qui est refait

### 1. Interface en Vue, en 21:9

Tous les écrans sont des composants Vue (`src/ui/`), avec les images HD : la version HD n'utilise plus l'interprète des écrans Flash (`flash-toolkit/runtime/flash.ts`, gardé pour la version fidèle). Les textes, positions et animations repris de l'original sont de simples données (`data/cutscenes.json`, `ui/battle/<victory|defeat>/animation.json`, `src/ui/map/mapLayout.ts`). Aucune fenêtre surgissante : les messages de la carte (aide après le premier niveau, note de fin), « Achievement … Unlocked! » et « saving completed » de l'original sont supprimés.

| Écran | Fichier | Ce qu'il fait |
|---|---|---|
| Accueil | `cover/CoverScreen.vue` | Illustration 21:9 plein écran, bouton Play peint (repos et survol en fondu), sans logo. Deux versions de l'illustration au choix (bouton en bas à droite, choix retenu par le navigateur) : l'originale élargie et une version repeinte. Animé : braises et œil du démon, lueurs côté ange (`coverEmbers.ts`), cheveux de l'ange et air qui tremble au-dessus des flammes (`coverWarp.ts`, WebGL2). Au clic : zoom et fondu au noir |
| Choix du héros | `hero/HeroScreen.vue` | Trois médaillons ronds (visage du héros, cerclé d'or pour le héros choisi) pour changer de héros, grand portrait 9:16, fiche (faction, nom, description, sort et construction, progression) |
| Carte du monde et zones | `map/WorldMapScreen.vue`, `mapLayout.ts` | Carte peinte 16:9 en plein écran ; carte du monde : un drapeau par zone débloquée et le drapeau vert du niveau bonus ; zone : la carte agrandie sur son quart, niveaux animés (« CLEAR ! » sous ceux gagnés), portail de la zone 4. Drapeaux et niveaux gardent leur taille d'origine et restent ancrés sur la carte quelle que soit la fenêtre |
| Barre de la carte | `map/WorldMapBar.vue` | Formation, Achievement, Options, Credits, et Quit (carte) ou Back (zone) |
| Choix d'un niveau | `map/LevelDialog.vue` | Titre, difficulté, description, boss, victoire et défaite, Back et Start. Le niveau se charge dès l'ouverture (et dès le survol de son point sur la carte) : Start est immédiat ; s'il n'est pas encore prêt, une barre de chargement s'affiche (`battle/LoadingBar.vue`) |
| Formation | `formation/FormationScreen.vue` | Grand portrait 9:16 de l'unité choisie, rangée du héros et des 6 unités équipées, fiche, réserve en 3 pages de 12 |
| Compétences, accessoires | `formation/SkillsScreen.vue`, `AccessoryScreen.vue` | Ouverts depuis la formation pour l'unité choisie |
| Succès, options, crédits | `menus/` | Ouverts depuis la barre de la carte |
| Barre de bataille | `battle/BattleBar.vue` | Héros et sa vie, six groupes (renfort, nombre en vie), ordres All / Selected, sorts, mana, Menu |
| Menu de bataille | `battle/BattleMenu.vue` | Resume, vitesse × 1, × 2 ou × 3 (l'original n'avait que × 1 et × 4 ; touche M : vitesse suivante), Give Up |
| Fin de bataille | `battle/BattleEndBanner.vue` | « Victory!!! » ou « Defeat!!! » de l'original (lettres qui tombent, gerbe d'éclats), joué une fois à 22 images/s par-dessus la bataille, puis les résultats |
| Résultats | `battle/ResultDialog.vue` | Victoire ou défaite, expérience et total, unité débloquée et accessoire avec leur image |
| Prologues et fins | `cutscene/CutsceneScreen.vue` | Fond de bois plein écran, une page de texte à la fois qui monte du bas ; Next (ou Entrée, Espace, flèche droite) et la croix (ou Échap) |
| Curseur de bataille | `game/battle.ts` | Drapeau (unité) ou lance (sort) qui suit la souris au sol, barré dans le brouillard (`ui/battle/cursor-*`) |


### 2. Bataille en 21:9

- Vue de bataille élargie et reculée : 460 unités de haut au lieu de 380 (`VIEW_H`, `src/game/battle.ts`), le bas reste au-dessus de la barre ; on voit plus de terrain en hauteur et sur les côtés.
- Rendu calé sur les vrais pixels de l'écran (zoom du navigateur et mise à l'échelle de Windows compris, relus à chaque redimensionnement) : net à 100 %. La résolution automatique ne descend sous la résolution native que si le jeu tombe sous 50 images/s.
- Déplacements entre deux attaques : une unité au corps à corps continue d'avancer vers sa cible pendant son délai d'attaque ; une unité à distance (tirs, magie) reste sur place tant qu'un ennemi est à sa portée (`World.step`, `src/game/world.ts`).
- Brouillard de guerre, bandes de défilement et quantité de météo recalculés pour la largeur réelle (dans l'original, ils sont calés sur 700 px).
- Décors étendus aux nouveaux bords si besoin.
- Simulation calculée par le module Rust (`sim/`, WebAssembly) ; la version TypeScript (`src/game/world.ts`, `effects.ts`, `stage.ts`) reste la référence, en secours si le module ne se charge pas.
- Simulation déterministe : hasard à graine (`src/game/random.ts`) ; la graine et les ordres du joueur suffisent à rejouer une bataille à l'identique (`StageBattle.replay`). Les écarts des météores autour du point visé sont fixes (tirés une fois avec une graine fixe). Le sang est toujours simulé ; l'option « Blood and Gore » ne fait que le cacher.

### 3. Assets HD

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

Mémoire de texture : les planches d'unités et les décors de bataille sont uniquement en **textures compressées BC7** (`.ktx2`, produits par `flash-toolkit/tools/compress-textures.py` à partir des originaux de `../art/textures/`). Elles restent compressées sur la carte graphique, 4 fois plus légères que des images décodées, sans décodage au chargement : toutes les planches du jeu tiennent en environ 300 Mo au lieu de 1,1 Go. Elles sont rangées dans des pages de 4096² (`TEXTURE_PAGE`, `src/game/battle.ts`), avec 5 niveaux de mipmap précalculés. La carte graphique doit donc lire le BC7 (tous les PC Windows et Linux avec accélération graphique) : sinon, ou en rendu logiciel (SwiftShader), le jeu affiche un message demandant d'activer l'accélération graphique. Les images générées (chiffres de dégâts, brouillard) restent dans une page RGBA à part.

Sons (`public/assets/audio/`) : les 65 musiques, bruitages et voix sont en Ogg Vorbis (`.ogg`, qualité 6, fréquence et canaux d'origine), le seul format lu par le jeu Rust et par le navigateur ; convertis une fois depuis les `.mp3`, `.wav` et `.webm` (Opus) d'origine, départ des musiques recalé à 0 pour qu'elles bouclent sans coupure. `audio/index.json` donne le format de chacun.

Images de l'interface (`public/assets/ui/`) : chaque `.avif` a son `.ktx2` (BC7) à côté, réencodé une fois par `python3 flash-toolkit/tools/compress-textures.py games/ew5/hd/public/assets/ui games/ew5/hd/public/assets/ui` (à relancer si une image change). Les écrans Vue lisent les `.avif`, la version Rust les `.ktx2` ; les `.avif` seront supprimés avec les écrans Vue. Écart avec l'AVIF invisible (PSNR médian 48 dB, 38 dB au pire sur les petites icônes de la carte). Les `.svg` sont gardés tels quels : la version Rust les dessine au chargement (`resvg`), à la taille voulue.

## Lancer

Le jeu est en Rust (`app/`) : il demande [Rust](https://rustup.rs) avec la cible WebAssembly (`rustup target add wasm32-unknown-unknown`) et `wasm-bindgen` (`cargo install wasm-bindgen-cli --version 0.2.129`, la version de `Cargo.lock`). À la racine du projet :

```bash
pnpm install
```

```bash
pnpm ew5-hd:web
```

```bash
pnpm ew5-hd:dev
```

`pnpm ew5-hd:web` compile le jeu pour le navigateur (dans `pkg/`, environ 1 min la première fois), à relancer après chaque changement du Rust. Le jeu s'ouvre ensuite sur http://localhost:5174 ; la version Vue/TypeScript, gardée le temps de comparer les écrans, sur http://localhost:5174/vue/. La version fidèle (`pnpm ew5:dev`, port 5173) peut tourner en même temps.

| Commande | Effet |
|---|---|
| `cargo run --release -p ew5` (dans `games/ew5/hd`) | Le jeu sur PC, dans une fenêtre |
| `pnpm --filter ew5-hd build` | Le site à publier, dans `dist/` : le jeu (compilé d'abord), la version Vue sur `/vue/`, les assets ; `pnpm --filter ew5-hd preview` le sert tel quel pour l'essayer |

## Règles et commandes

Identiques à l'original : voir le [README de la version fidèle](../faithful/README.md).

## Organisation

| Dossier | Rôle |
|---|---|
| `flash-toolkit/runtime` | Moteur commun (rendu WebGL2, planches, audio), partagé avec la version fidèle |
| `src/App.vue`, `main.ts`, `style.css` | Démarrage : chargement, puis un composant par écran ouvert |
| `src/game/` | La bataille : `battle.ts` (boucle, caméra, commandes), `stage.ts` (niveau), `world.ts` et `effects.ts` (simulation), `gameData.ts` (données du jeu), `save.ts` (sauvegarde) |
| `src/game/render/` | Dessin de la bataille : unités et décor, chiffres de dégâts, brouillard, météo |
| `src/ui/navigation.ts`, `store.ts` | Enchaînement des écrans, et état partagé entre le jeu et les composants |
| `src/ui/cover/`, `hero/`, `map/`, `formation/`, `menus/`, `battle/`, `cutscene/` | Un dossier par partie du jeu, avec ses écrans Vue |
| `src/ui/common/` | Les briques d'interface dont tous les écrans sont faits (voir ci-dessous), base commune des écrans (`screen.css`), noms des images (`menuData.ts`), message qui s'efface (`menuState.ts`) |
| `sim/` | Simulation de bataille en Rust (crate `ew5-sim`), compilée en WebAssembly (`src/game/ew5_sim.wasm`, reconstruit par `pnpm --filter ew5-hd build:sim`) : c'est elle qui calcule les batailles du jeu (`src/game/rustSim.ts`). `cargo test` y rejoue les batailles de référence de la version TypeScript (`references/reference*.json`) et vérifie qu'elles sont identiques au bit près, sons et textes compris |
| `app/` | Le jeu en Rust (crate `ew5`) : rendu `wgpu`, fenêtre `winit`, pour PC (`main.rs`) et pour le web (`web.rs`, compilé dans `pkg/`). `cargo test` y vérifie que la préparation des batailles est identique à celle du TypeScript (`references/setups-real.json`), et rend des essais (carte du monde en tuiles, texte) à comparer au navigateur. Les essais rendus sans fenêtre demandent une carte graphique qui lit le BC7 (sous Linux sans écran : `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`, sinon ils ne font rien) |
| `references/` | Batailles de référence de la version TypeScript, gardées dans git pour que `cargo test` vérifie toujours le Rust, même sans le TypeScript : `reference.json` (5 batailles, animations factices), `reference-real.json` et `setups-real.json` (5 batailles avec les vraies planches, et leur préparation). Écrites par `pnpm --filter ew5-hd check:sim`, à relancer seulement si les règles changent exprès des deux côtés ; les tests échouent si elles manquent |
| `index.html`, `pkg/` | La page du jeu ; `pkg/`, le jeu compilé en WebAssembly, est fait par `pnpm ew5-hd:web` (pas dans git) |
| `vue/index.html` | La page de la version Vue/TypeScript (`src/`), gardée le temps de comparer les écrans |
| `tools/` | Outils hors du jeu : `bricks/` (page de démonstration des briques d'interface, référence de la version Rust), `sim-check.ts` (`pnpm --filter ew5-hd check:sim`) vérifie le déterminisme de la simulation, que le module WebAssembly donne la même bataille que le TypeScript, et écrit les batailles de référence pour `cargo test` (`references/`) |
| `public/assets/` | Assets définitifs, nommés en anglais et rangés par usage : voir le [README du jeu](../README.md#assets-de-la-version-hd-hdpublicassets) |

## Briques d'interface

Tous les écrans Vue sont assemblés à partir des briques de `src/ui/common/` : un écran ne dessine lui-même que ce qui lui est propre (la carte, les losanges de difficulté…). Les mêmes briques existent en Rust (`app/src/bricks.rs`, méthodes de `Ui`), avec les mêmes images, tailles et couleurs. Les tailles sont en px de la scène 1920 × 824, mise à l'échelle de la fenêtre.

| Brique | Rôle | Props | Rust (`Ui::…`) |
|---|---|---|---|
| `MenuScreen` | Gabarit des écrans plein écran (héros, formation, compétences, accessoires, succès, options, crédits) : fond bois, poutre du titre, zone centrale (slot), poutre des boutons (slot `bar`), message qui s'efface | `title`, `barWidth`, `titleWidth` (620) | `menu_screen` : renvoie la zone centrale et l'intérieur de la poutre des boutons |
| `Dialog` | Fenêtre par-dessus l'écran : calque assombri et `Panel` centré, à l'échelle de la scène, contenu en colonne ; un clic à côté émet `close` | `label`, `width`, `padding`, `gap`, `center`, `shade` (0,6), `scaled` (oui) | `dialog` : renvoie la boîte du panneau et le clic à côté |
| `Panel` | Panneau de tôle bordé d'acier, une équerre à chaque coin | aucune (taille et disposition par l'écran) | `panel` |
| `MenuButton` | Bouton parchemin, plus clair au survol, grisé si désactivé | `variant` (1 à 4), `width`, `height` (54), `fontSize` (22) ; `disabled`, `title`, `@click` passent au bouton | `button` : renvoie le clic ; `Ui::space_between` place les boutons d'une barre |
| `Gear` | Engrenage d'acier fixe (au-dessus des grands portraits, anneau de `GearFrame`) | `size` (sinon donnée par l'écran) | `gear` |
| `GearFrame` | Médaillon rond dans un engrenage (ou un anneau orné) : portrait d'une unité, compétence, objet, succès, cadenas | `unit`, `layers`, `locked`, `look` (`normal` / `selected` / `off` / `dim`), `ground`, `fade`, `ring` (`crown` / `studs` / `plate`) ; slots par défaut et `over` | `gear_frame` (`Layers`, `GearLook`, `Band`) : renvoie la case du médaillon |
| `Medallion` | Image en couches (fond puis portrait, disque puis icône…) dans une case carrée ou ronde, avec un anneau ; têtes des héros dans le choix du héros | `layers`, `size` (sinon remplit le parent), `round`, `ring` (`steel` / `gold` / `red` / `danger`), `cover` ; slot par-dessus les couches (image recadrée) | `medallion` (`Layers`, `Ring`) |
| `Heading` | En-tête d'un panneau : petite ligne en capitales, grand titre cerclé d'encre, filet d'acier | `kicker`, `kickerSize` (19), `title`, `size` (46), `color`, `tracking`, `center`, `titleGap`, `rule` (`left` / `center`), `ruleColor`, `ruleGap` ; slots `kicker` et `aside` | `heading` (`Heading`) : renvoie sa hauteur |
| `Board` | Plaque noire cerclée d'acier (fiches, objectifs, ordres) ; avec `tag`, petite étiquette posée sous un engrenage | `tag` | `board`, `tag` |
| `ProgressBar` | Jauge : progression d'une partie, vie du héros, renfort, mana, chargement | `value` (0 à 1), `look` (`gold` / `life` / `spawn` / `mana` / `loading`), `min`, `label` | `progress` (`Gauge`) : renvoie sa hauteur |

Hors dessin, `useScene.ts` regroupe ce que les écrans recopiaient chacun : `useScene()` (échelle de la scène 1920 × 824 dans la fenêtre, suivie au redimensionnement), `useWindowSize()` et `useKeydown()` (touches tant que l'écran est affiché). La fiche de statistiques des écrans de formation (`formation/StatBoard.vue`) est faite d'un `Board`.

Page de démonstration : `tools/bricks/` (`pnpm --filter ew5-hd dev`, puis `/tools/bricks/` dans une fenêtre de 1920 × 824) montre toutes les briques Vue ; `cargo test` (dans `app/`, test `bricks`) dessine la même page en Rust dans `target/bricks-check.png`, à comparer. Écart mesuré : 3 sur 255 en moyenne par pixel, 1,2 % des pixels visiblement différents (bords des images et des ombres).

En Rust, les effets CSS des briques sont refaits ainsi : anneaux et ombres (`box-shadow`), cases rondes, halos par les formes du shader (`gpu::SOLID`, `gpu::ELLIPSE` : rectangles et disques à bord net ou flou, image découpée en rond ; `paint.rs`) ; dégradés dessinés à la demande dans une zone réservée (`paint.rs`, `area.rs`) ; filtres CSS (`brightness`, `grayscale`, `sepia`, `saturate`) et ombres d'images (`filter: drop-shadow`, dont la valeur est un écart type) calculés une fois au chargement des SVG (`ui.rs`) ; `border-image` de la bordure d'acier en 9 morceaux, bords répétés comme `round`.

## Outils de développement (console du navigateur)

- `__launch(niveau)`, `__map()`, `__cover()`, `__formation()`, `__options()`, `__achievements()`, `__credits()`, `__area(zone)`, `__cutscene(nom)` (`prologue-1` à `3`, `ending-1` à `3`) : ouvrir un écran.
- `__save` : la sauvegarde ; `__battle`, `__cam`, `__hud`, `__fog` : jeu et interface.
- `__advance(secondes)` : fait avancer le jeu, même si l'onglet est en arrière-plan.
- `__replayCheck()` : rejoue la bataille en cours depuis sa graine et ses ordres, et vérifie qu'on retombe sur le même état.
- `__sim` : simulation de la bataille en cours (Rust ou TypeScript) ; `__useRust(false)` passe à la simulation TypeScript (retenu par le navigateur), `__useRust()` revient au Rust.
- `__simReference()` : télécharge la bataille en cours comme bataille de référence (`reference-<niveau>.json`) ; copiée dans `references/`, `cargo test` (dans `sim/`) vérifie que la version Rust la rejoue à l'identique.
- `F3` : statistiques de performance.

## Feuille de route

Ce qu'il reste à faire, et pourquoi. Le but à terme : un portage en Rust (plus léger, un `.exe` sans rien à installer, une base saine pour du multijoueur). Chaque étape ci-dessous rapproche le code actuel de ce qu'un moteur Rust saurait reprendre directement, tout en restant utile pour la version web.

### Vers la version Rust

Le même code Rust, compilé en WebAssembly pour la version web et en `.exe` pour la version PC ; le dessin passe par `wgpu` (WebGL2 / WebGPU dans le navigateur, natif sur PC). On y va pas à pas : chaque étape laisse un jeu qui marche, et la partie la plus risquée (la simulation) est vérifiable par comparaison avec la version actuelle.

| Étape | Tâche | Pourquoi |
|---|---|---|
| ✅ | ~~**Un seul jeu de briques d'interface**~~ : voir [Briques d'interface](#briques-dinterface) | Il n'y a qu'elles à réécrire en Rust, au lieu de chaque écran |
| ✅ 1 | ~~**Simulation de bataille déterministe**~~ : hasard à graine (`src/game/random.ts`), journal des ordres du joueur et empreinte de l'état (`StageBattle.commands`, `replay`, `checksum`, `src/game/stage.ts`), sang toujours simulé (l'option ne fait que le cacher) ; vérifié par `pnpm --filter ew5-hd check:sim` et, en jeu, `__replayCheck()` | Mêmes graine et ordres → même bataille, pas à pas : base des replays et du multijoueur, et référence pour vérifier la simulation Rust |
| ✅ 2 | ~~**Simulation en Rust, compilée en WebAssembly**~~ (`world.ts`, `effects.ts`, `stage.ts`), appelée par le jeu web actuel à la place du TypeScript. Fait dans `sim/` : toute la simulation (unités, effets, règles du niveau), qui reçoit les données de la bataille préparées par `src/game/simSetup.ts`, compilée en WebAssembly et branchée sur le jeu (`src/game/rustSim.ts` : l'état est recopié après chaque pas dans les tableaux que le rendu lit) ; 5 batailles de référence identiques au bit près, sons et textes compris (animations factices). Simulation TypeScript gardée comme référence et en secours (`__useRust(false)`) | La partie la plus risquée, vérifiée en comparant les empreintes avec la version TypeScript pour les mêmes graines et ordres. Mêmes calculs en `f32` là où le TypeScript range dans des `Float32Array` ; `sin`, `cos`, `atan2` de la simulation écrits à la main dans les deux langages (`src/game/simMath.ts`, `sim/src/simmath.rs`), car ceux de V8 et de Rust diffèrent parfois d'un bit |
| ✅ 3 | ~~**Bataille en Rust avec `wgpu`**~~, dans `app/` (crate `ew5`, `wgpu` + `winit`) : chargement des planches et décors `.ktx2` (`atlas.rs`), rendu (`gpu.rs`, port de `flash-toolkit/runtime/renderer.ts`), décor, unités, barres de vie et effets (`draw.rs`), brouillard et météo (`fx.rs`), chiffres de dégâts dans la police du jeu (`text.rs`, `.woff` lu directement), caméra, pas de simulation et commandes clavier/souris (`scene.rs`). `cargo run --release -p ew5` ouvre une bataille dans une fenêtre (`-- --stage 3 --hero heroknight --formation hobbit,dwarf`), `-- --capture image.png` la rend sans fenêtre (`headless.rs`) | Même principe que le rendu WebGL (quads instanciés, un appel de dessin, textures BC7) ; un seul moteur de rendu sur web et sur PC |
| ✅ 4 | ~~**Briques d'interface en Rust**~~ : images de l'interface (`ui.rs` : `.ktx2` réencodés depuis les `.avif`, découpés en tuiles au-delà d'une page, sans couture ; `.svg` dessinés par `resvg`, avec variantes), texte (`fonts.rs` : Cinzel et Libre Caslon mis en forme par `rustybuzz`, lettres dessinées à leur taille réelle, ombres ; à moins d'un pixel du navigateur), et les dix briques de `src/ui/common/` (`bricks.rs`, voir [Briques d'interface](#briques-dinterface)), avec survol et clic | Les écrans ne sont qu'un assemblage de ces briques ; `cargo test` rend chaque essai à comparer au navigateur (`target/bricks-check.png`, `target/text-check.png`, `target/ui-check.png`) |
| ✅ 5 | ~~**Interface de bataille**~~ (`hud.rs`, `banner.rs`) : barre du bas (héros et vie, groupes avec renfort et nombre en vie, ordres de marche, sorts de la dernière unité choisie, mana, menu), menu de bataille (reprendre, vitesse, abandonner), bannière Victory / Defeat, résultats (expérience, récompenses), barre de chargement ; clics de la barre sans effet sur la bataille, raccourcis de la version web. `cargo run --release -p ew5 -- --capture image.png --show menu` (ou `victory`, `defeat`, `banner`) rend chaque écran. Les résultats ne touchent pas encore à la sauvegarde (étape 6) | Une bataille complète jouable en Rust, du chargement aux résultats ; comparée à la version web à la même taille de fenêtre |
| ✅ 6 | ~~**Écrans, enchaînement, sauvegarde**~~ : sauvegarde (`save.rs`, même format JSON et mêmes clés que la version web, un fichier par héros dans le dossier des données de l'utilisateur, `storage.rs`), enchaînement (`game.rs` : chaque écran charge ses images, gardées en cache ; le jeu part de l'écran titre), écran titre (`screens/cover.rs` : braises, lueurs côté ange, foyer et œil du démon, Play en fondu, choix de l'illustration gardé, zoom et fondu au noir à la sortie), choix du héros avec la confirmation d'effacement (`screens/hero.rs`), prologues et fins (`screens/cutscene.rs`), carte du monde et zones avec la fenêtre du niveau et la barre du bas (`screens/map.rs`), formation, compétences et accessoires (`screens/formation.rs`, avec le message qui s'efface en haut de l'écran), succès, options et crédits (`screens/menus.rs` ; les menus de la barre reviennent à la carte ou à la zone d'où ils ont été ouverts), bataille lancée depuis la sauvegarde et résultats comptés dedans. Chaque écran comparé au navigateur (même rendu au pixel près, à quelques décalages d'un pixel). `cargo run --release -p ew5` lance le jeu ; `-- --capture image.png --screen cover` (ou `hero`, `hero:confirm`, `prologue-1:page:2`, `map`, `area1:level:1`, `formation:equip:1,skills`, `formation:slot:3,accessory`, `achievements:medal:5`, `options`, `credits`) rend un écran. Pas repris : l'air qui tremble et les cheveux qui ondulent de l'écran titre (`coverWarp.ts`) | Le jeu entier jouable en `.exe` |
| ✅ 7 | ~~**Son**~~ (`audio.rs`, `kira`) : tous les sons en Ogg Vorbis (voir [Ce qui est refait](#ce-qui-est-refait)) ; musique de chaque écran en boucle avec fondu enchaîné (titre, thème du héros au choix du héros et dans la formation, carte, bataille, victoire ou défaite, fin du héros), bruitages de la bataille (plus bas hors de l'écran, limiteur : 4 fois le même son au plus), volumes à 4 crans de la sauvegarde, appliqués tout de suite depuis les options. Sans carte son, le jeu tourne en silence | Musiques et bruitages sur PC comme dans le navigateur |
| ✅ 8 | ~~**Version web du jeu Rust**~~ (`web.rs`, page `index.html`) : le jeu compilé en WebAssembly (`pnpm ew5-hd:web`, dans `pkg/`), dessiné dans un canvas avec WebGPU, sinon WebGL2 si le navigateur n'a pas WebGPU ou que sa carte graphique n'y lit pas le BC7 (`?webgl` dans l'adresse force WebGL2) ; assets lus par `fetch` (`assets.rs`) ; chaque écran se charge entre deux images (`Game::load`), même page cachée, la dernière restant affichée avec « Chargement… » par-dessus (après 0,4 s), ses fichiers téléchargés tous ensemble (`Assets::prefetch`) ; sauvegarde dans le stockage du navigateur, mêmes clés que la version Vue (une partie se reprend de l'une à l'autre) ; bruitages par `kira`, musiques par le lecteur du navigateur (`<audio>`, lues au fil de l'eau, ce que `kira` ne fait pas sur le web), son ouvert au premier clic ou à la première touche comme le veut le navigateur ; écran tactile (le doigt fait la souris, aussi sur PC). Essayé dans Chrome sous Windows, en WebGPU et en WebGL2 : de l'écran titre à la bataille et retour à la carte | Le même jeu dans le navigateur |
| 9 | **Fin du portage** : chaque écran comparé à la version Vue, `.exe` Windows avec ses assets, puis suppression du jeu Vue/TypeScript (`src/`), des `.avif` de l'interface et de l'ancien moteur. Déjà fait : batailles de référence gardées dans git (`references/`, pour vérifier le Rust sans le TypeScript) ; le jeu Rust en page principale, la version Vue sur `/vue/`, site à publier par `pnpm --filter ew5-hd build` | Plus de Vue ni de DOM : un seul jeu, en WebAssembly et en `.exe` |

Déjà fait dans ce sens : trois polices pour tout le jeu (Cinzel pour les titres, Libre Caslon Text pour le texte, en `.ttf` officiels que Rust lit directement ; `xscale` du jeu d'origine pour les chiffres de dégâts), textures en un seul format (BC7 `.ktx2` : planches, décors et, pour la version Rust, images de l'interface), plus d'interprète Flash (tous les écrans en Vue, données reprises de l'original en JSON).

### Version PC (`.exe`)

| Tâche | Pourquoi |
|---|---|
| **Import de la sauvegarde du navigateur** | La sauvegarde du jeu web est dans le stockage du navigateur ; le `.exe` (version Rust) la range dans un fichier, il faut pouvoir la reprendre |
| **Préchargement des planches dès l'écran titre** | Les batailles démarrent sans attente, le temps que le joueur choisisse son héros |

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
| Vérifier en vraie bataille l'animation Victory / Defeat et le curseur | Refaits sans le Flash, testés seulement hors bataille |
