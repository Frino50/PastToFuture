# Epic War 5

Epic War 5 (Rudy Sudarto), refait pour le web. Le jeu a été extrait une fois pour toutes du jeu Flash d'origine avec [flash-toolkit](../../flash-toolkit/README.md) : il n'est plus régénéré, les fichiers de `public/assets` sont définitifs et se modifient directement.

> Le contenu du jeu (`reference/`, `art/`, les `public/assets`) est © Rudy Sudarto : usage personnel uniquement, jamais publié.

| Dossier | Contenu |
|---|---|
| `faithful/` | Version fidèle : identique au jeu d'origine ([README](faithful/README.md)) |
| `hd/` | Version HD 21:9, refonte propre ([README](hd/README.md)) |
| `art/` | Sources des images faites à la main, rangées par nom (le jeu lit leur version compressée dans `hd/public/assets`). `fonds/` : `accueil-21x9.png` et `bois-21x9.png` (élargis en 21:9 avec Adobe Firefly), `accueil-21x9-peint.png` (version repeinte de l'accueil), `carte-du-monde-hd.png` (carte peinte en haute définition, celle du jeu : carte du monde et les 4 zones), `foret-sol.png`, `foret-brume.png` et `foret-eau.png` (décor de forêt redessiné : sol, arrière-plan, animation de l'eau). `accueil/` : bouton Play peint, repos et survol. `sprites/` : planches d'unités redessinées (`goblin.png`, `hobbit.png`, `troll-1` à `troll-3.png`, `grotte.png`). `textures/` : originaux (AVIF) des planches d'unités (`sprites/`, mêmes sous-dossiers que dans le jeu) et des décors de bataille (`backgrounds/`), dont le jeu lit la version compressée `.ktx2`. `icone.png` : icône du jeu (source de `hd/public/favicon.ico`, `icon-192.png`, `icon-512.png`, `apple-touch-icon.png`). `portraits/` : grands portraits 9:16 retravaillés avec Adobe Firefly (`heros/`, `unites/`) |
| `reference/scripts/` | Code ActionScript décompilé du jeu d'origine : référence des règles pour les écrans qui restent à refaire |

## Lancer

À la racine du projet :

```bash
pnpm install
```

```bash
pnpm ew5:dev
```

```bash
pnpm ew5-hd:dev
```

La version fidèle tourne sur http://localhost:5173, la version HD sur http://localhost:5174 (les deux en même temps pour comparer). La version HD est en Rust, servie par Trunk (à installer : voir son [README](hd/README.md#lancer)).

## Images faites à la main

Le jeu ne lit jamais les PNG de `art/` : ce sont les sources, en pleine qualité. Chaque image est convertie en texture compressée BC7 (`.ktx2`) dans `hd/public/assets/ui/`, par l'outil du jeu, dans `games/ew5/hd` : `cargo run --release -p ew5-textures -- ../art/accueil/play.png public/assets/ui/buttons/play.ktx2` (voir `hd/tools/textures/`) :

| Source | Fichier lu par le jeu |
|---|---|
| `art/fonds/<nom>.png` | `ui/backgrounds/<name>.ktx2` (`wood`, `title-screen`, `title-screen-painted`, `world-map`) |
| `art/fonds/foret-sol.png`, `foret-brume.png` | `backgrounds/forest-ground.ktx2`, `forest-backdrop.ktx2` (décor des niveaux de forêt, via `art/textures/backgrounds/`) |
| `art/fonds/foret-eau.png` | `sprites/decor/decor_5208_0.ktx2` (eau animée de la forêt, 6 images, via `art/textures/sprites/decor/`) |
| `art/accueil/play.png`, `play-survol.png` | `ui/buttons/play.ktx2`, `play-hover.ktx2` |
| `art/sprites/<unité>.png` | planche de l'unité dans `sprites/` (voir « Redessiner une unité » plus bas) |
| `art/portraits/<dossier>/<nom>.png` | `ui/portraits/<nom>.ktx2` : grand portrait 9:16 |
| le même portrait, découpé au carré sur le visage (680 × 680) | `ui/medallions/<nom>.ktx2` : médaillon des engrenages (table `UNIT_FILES` de `hd/app/src/menu_data.rs`) |

### Style des portraits (à respecter pour chaque nouvelle unité)

Le modèle à suivre est le Goblin et le Tank (`goblin.png`, `tank.png`) : **gros plan en buste** qui remplit le cadre et déborde, **trait de contour sombre** autour des formes, matière peinte à l'intérieur. Tous les portraits sont **peints** : coups de pinceau visibles, texture de peinture, couleurs en couches, ombres et lumières peintes, bords un peu irréguliers. Référence : `art/portraits/unites/elf-hunter.png` et `goblin.png`. Jamais d'aplats lisses façon dessin vectoriel ou cel-shading, de trait noir uniforme, de rendu 3D ni de photoréalisme.

Pour en générer un (Adobe Firefly ou autre) : le médaillon d'origine en référence de personnage, un portrait déjà validé en référence de style, format vertical 9:16, cadré des genoux à la tête avec le visage dans le tiers haut (le médaillon y est découpé). Avant d'écrire le prompt, regarder l'unité en bataille : le médaillon ne montre que la tête, l'arme et la tenue se voient sur son sprite (l'Amazon porte une grande lame courbe dentelée, pas une lance). Dans le prompt :

```
repainted in high definition as a hand-painted fantasy illustration: visible brush strokes, painterly texture, rich layered colors, soft painted shading with warm highlights and deep shadows, slightly rough painted edges, in the style of a painted fantasy game splash art.
Not flat cel-shading, no vector look, no thick uniform black outlines, no smooth clean lines, no 3D render, no photorealism, no text, no frame, no border.
```

## Redessiner une unité

Les poses d'une unité sont dans sa planche (original : `art/textures/sprites/<type>/<symbole>_0.avif` ; le jeu lit `hd/public/assets/sprites/<type>/<symbole>_0.ktx2`) ; sa notice (`<symbole>.json`) dit où est chaque pose et comment l'animer. Pour la redessiner :

1. **Extraire les poses** dans l'ordre de la notice, sur une grille fixe (4 à 6 colonnes), fond transparent. Au-delà d'une vingtaine de petites poses ou d'une douzaine de grandes, faire plusieurs planches : l'IA perd sinon la mise en page ou le détail. Laisser de côté l'ombre et les effets blancs (traînées de coups) : on garde ceux d'origine.
2. **Faire redessiner chaque planche** (ChatGPT) avec la planche en référence. Le prompt décrit le personnage et impose la même grille ; il doit contenir :

```
CRITICAL: this is a precise clean-up, not a redesign. Trace over each sprite exactly like an inker tracing a pencil drawing: identical outline, identical body size and proportions, identical head size, identical arm and leg lengths, identical weapon length and angle, identical position of every sprite in its cell. Do not reinterpret, restyle, enlarge, slim down or re-pose anything. Only improve line quality, shading and texture inside the existing silhouette.
```

3. **Intégrer sans déformer** : chaque pose redessinée est seulement agrandie ou réduite (jamais étirée), puis placée là où sa silhouette recouvre le mieux l'ancienne ; si elle dépasse, sa zone est agrandie et la notice corrigée. Contrôle : recouvrement de 85 % ou plus avec l'ancienne pose, et rendu de l'attente, de la marche, de l'attaque et de la mort à côté de l'original.
4. **Détourer sans gratter** : les IA rendent souvent un damier imprimé au lieu de la transparence. Le fond est retiré en séparant, sur chaque pixel du bord, la part du contour noir et celle du damier : le contour garde toute son épaisseur et le liseré blanc disparaît. Ne jamais éroder le bord ni retirer les zones claires à l'intérieur du dessin (ce sont souvent des reflets) ; seuls les grands trous de damier enfermés (entre un bras et la tête…) sont retirés.
5. **Compresser** : on modifie l'original dans `art/textures/` (AVIF), puis on refait la texture du jeu à partir d'un PNG (l'outil ne lit que le PNG ; un AVIF se convertit avec `sharp`), dans `games/ew5/hd` : `cargo run --release -p ew5-textures -- troll_mc_0.png public/assets/sprites/units/troll_mc_0.ktx2` (ou un dossier entier, dont l'arborescence est recréée). Sans ça, le jeu continue d'afficher l'ancienne.

À surveiller : les animations faites de poses presque identiques (l'attente surtout). Si l'IA les redessine trop différemment, l'unité tremble : Viegraf the Red a été remis à l'original pour cette raison. Les images fixes (bâtiments, décors) n'ont pas ce risque.

## Niveau ajouté par la version HD

« The Twilight Forest » (niveau 90 de `game.json`, copie du niveau 5) a son propre drapeau vert sur la carte du monde (`BONUS` et `BONUS_FLAG` dans `hd/app/src/screens/map.rs`). Son décor `twilight-forest` est fait de 9 calques qui défilent chacun à sa vitesse (`hd/public/assets/backgrounds/twilight-forest.json` : `y`, `parallax`, `fill`). Les calques viennent du pack « Free Pixel Art Forest » d'Eder Muniz (edermunizz), utilisable avec mention de l'auteur, sans redistribution des fichiers.

## D'où viennent les données

`public/assets/data/game.json` a été extrait du code ActionScript d'origine (`reference/scripts`), sans ressaisie :

| Contenu | Source d'origine |
|---|---|
| 41 unités et bâtiments (PV, attaque, résistances, vitesse, population, compétences) | `CharBaseStat.as` |
| 30 objets, 75 compétences dont 20 sorts (coût en mana) | `CharItemStat.as`, `CharAbilityStat.as` |
| Script d'attaque de chaque unité, image par image (coups, projectiles, sons, effets) | `<Unité>.as` (`frameHandle`) |
| 79 variantes d'ennemis et 9 réserves de vagues | `CharacterMgr.as` |
| 25 batailles (décor, météo, longueur, unités placées, portails, vagues, récompenses) | `BattleControlEnemy.as` |
| Carte du monde : 4 zones, titres, descriptions, objectifs, conditions de déblocage | `WorldMapArea1-4.as` |

## Poids

| Contenu | Format | Taille |
|---|---|---|
| Unités, effets, décors animés | AVIF qualité 70, sans différence visible à 3× d'agrandissement | ~12 Mo |
| Interface | images AVIF partagées, SVG allégés, textes avec leurs polices | ~4 Mo |
| Musiques | Opus 80 kbps (WebM) | ~2,5 Mo |
| Effets sonores | MP3 / WAV d'origine | ~0,7 Mo |
| Version HD : unités, effets, décors animés | BC7 (`.ktx2`), ×2 (IA sur les formes à bitmap) | ~90 Mo |
| Version HD : décors | BC7 (`.ktx2`), ×2 (IA) | ~15 Mo |
| Version HD : interface | BC7 (`.ktx2`), images ×4 (IA), fonds 21:9, SVG, polices | ~127 Mo |

## Assets de la version HD (`hd/public/assets/`)

Tout est nommé en anglais et rangé par usage.

| Dossier | Contenu |
|---|---|
| `data/` | `game.json` : données du jeu (unités, objets, compétences, niveaux, carte) ; `cutscenes.json` : textes des prologues et fins, page par page (place de chaque lettre, bande où le texte apparaît) |
| `audio/` | Musiques (`bgm_*`) et bruitages, par leur nom dans le jeu ; `index.json` liste les formats |
| `sprites/` | Planches animées, une notice `<symbole>.json` (poses, animations, zones de coup) et ses images, par leur symbole Flash, en textures compressées BC7 (`<symbole>_0.ktx2`, originaux dans `art/textures/sprites/`), rangées par type : `units/` (héros, unités et leurs morceaux `_part`), `buildings/` (portails, châteaux, tours, autels, murs), `projectiles/`, `effects/` (sang, impacts, magie, sorts, météo), `decor/` (animations des décors), `hud/` (barres de vie) ; `index.json` donne le dossier de chaque symbole |
| `backgrounds/` | Décors de bataille : un `<décor>.json` (`forest`, `ice`, `lava`, `ruin`, `sand`, `village`, `twilight-forest`) et ses images `<décor>-ground.ktx2` (sol) et `<décor>-backdrop.ktx2` (arrière-plan), ou ses calques ; originaux dans `art/textures/backgrounds/` |
| `ui/map/` | Carte du monde : drapeau (`flag`, `flag-hover`), images animées des niveaux (`level-1` à `3`, `level-extra-*`, `level-trial-*`), portail |
| `ui/battle/` | Curseurs d'ordre (`cursor-flag`, `cursor-spear`, `cursor-forbidden`) ; `victory/` et `defeat/` : animation de fin de bataille (`animation.json` et ses éclats `effect-NN.svg`) |
| `ui/fonts/` | Les trois polices du jeu : Cinzel (titres, bannières, « CLEAR ! ») et Libre Caslon Text (textes, prologues et fins), polices variables officielles sous licence SIL Open Font (`*-OFL.txt`), et `xscale` du jeu d'origine (chiffres de dégâts) |
| `ui/frames/` | Habillage des menus en SVG : `steel-border`, `steel-plate`, `gear`, `corner-bracket`, `button-1` à `button-4` |
| `ui/backgrounds/` | Fonds plein écran : `title-screen` (et sa version repeinte `title-screen-painted`), `wood`, `world-map` |
| `ui/buttons/` | Bouton Play de l'accueil (`play`, `play-hover`), boutons des prologues et fins (`next`, `close` et leur survol) |
| `ui/portraits/` | Grands portraits 9:16 des héros et des unités |
| `ui/medallions/` | Un médaillon par héros et unité (son nom dans le jeu), et les trois fonds de famille (`bg-hero`, `bg-unit`, `bg-titan`) |
| `ui/skills/` | Une icône par compétence : `skill-<id>.svg` (redessinées) ou `<name_id>.ktx2` (`p_` passive, `s_` sort, `b_` construction), et les trois fonds (`bg-green`, `bg-orange`, `bg-blue`) |
| `ui/items/` | Les 30 objets, par leur nom dans le jeu, et leur fond commun (`background.svg`) |
| `ui/achievements/` | Les 10 succès, numérotés dans l'ordre du jeu |
