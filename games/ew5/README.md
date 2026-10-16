# Epic War 5

Epic War 5 (Rudy Sudarto), refait en deux versions. Le jeu a été extrait une fois pour toutes du jeu Flash d'origine avec [flash-toolkit](../../flash-toolkit/README.md) : les fichiers de `public/assets` sont définitifs et se modifient directement.

| Dossier | Contenu |
|---|---|
| `faithful/` | Version fidèle, identique au jeu d'origine, en TypeScript ([README](faithful/README.md)) |
| `rust/` | Version Rust, en HD et 21:9 ([README](rust/README.md)) |
| `art/` | Sources des images refaites à la main (voir plus bas) |
| `reference/scripts/` | Code ActionScript décompilé du jeu d'origine : la référence des règles |

## Lancer

À la racine du projet :

```bash
pnpm install
```

```bash
pnpm ew5:dev
```

```bash
pnpm ew5-rust:dev
```

La version fidèle s'ouvre sur http://localhost:5173, la version Rust sur http://localhost:5174 (les deux peuvent tourner en même temps). La version Rust demande Rust et Trunk : voir son [README](rust/README.md#installer-une-fois).

## Images refaites à la main

Le jeu ne lit jamais les PNG de `art/` : ce sont les sources, en pleine qualité. Il lit des textures compressées (`.ktx2`), faites par l'outil du jeu. Dans `games/ew5/rust` :

```bash
cargo run --release -p ew5-textures -- ../art/fonds/ruine-sol.png public/assets/backgrounds/ruin-ground.ktx2
```

Sans cette étape, le jeu garde l'ancienne image. L'outil ne lit que le PNG ; il accepte aussi un dossier entier et donne la qualité de chaque texture. Sur le web, recharger la page suffit ; le `.exe` est à refaire (`pnpm ew5-rust:exe`).

| Source (`art/`) | Lue par le jeu (`rust/public/assets/`) |
|---|---|
| `fonds/accueil-21x9.png`, `accueil-21x9-peint.png`, `bois-21x9.png`, `carte-du-monde-hd.png` | `ui/backgrounds/` : `title-screen`, `title-screen-painted`, `wood`, `world-map` |
| `fonds/foret-sol.png`, `foret-brume.png`, `foret-eau.png` | Décor de forêt : `backgrounds/forest-ground`, `forest-backdrop`, et l'eau animée `sprites/decor/decor_5208_0` |
| `fonds/ruine-sol.png`, `ruine-fond.png` | Décor des ruines : `backgrounds/ruin-ground`, `ruin-backdrop` |
| `fonds/sable-sol.png`, `sable-fond.png` | Décor du désert : `backgrounds/sand-ground`, `sand-backdrop` |
| `fonds/lave-sol.png`, `lave-fond.png`, `lave-tourbillon.png` | Décor de la lave : `backgrounds/lava-ground` (bulles de lave animées posées sur ses 5 bassins), `lava-backdrop` (fond sans le tourbillon), et le tourbillon de feu seul `sprites/decor/lava_vortex_0`, posé une seule fois dans le ciel avec ses éclairs animés |
| `fonds/village-sol.png`, `village-fond.png` | Décor du village en flammes : `backgrounds/village-ground` (fumées posées sur la tour et la cheminée de droite), `village-backdrop` |
| `fonds/glace-sol.png`, `glace-fond.png` | Décor de glace : `backgrounds/ice-ground` (pingouins et baleine animés posés dessus), `ice-backdrop` |
| `curseur/curseur.png`, `curseur-survol.png`, `curseur-clic.png` | `rust/crates/app/cursors/pointer.png`, `pointer-hot.png`, `pointer-down.png` (réduits à 144 px, bout de l'index au même endroit) |
| `sprites/<unité>.png` | Planches des unités redessinées (voir [Redessiner une unité](#redessiner-une-unité)) |
| `sprites/pingouin.png` | Pingouin du décor de glace : `sprites/decor/decor_5218_0` (6 poses réduites à 2 px par unité, bords nets, puis agrandies ×2 sans lissage pour garder un léger aspect pixelisé ; pieds et taille de l'original dans `decor_5218.json`) |
| `sprites/grotte.png`, `grotte-ruine.png`, `grotte-sable.png`, `grotte-glace.png`, `grotte-lave.png` | Grotte d'où sortent les ennemis, une par décor : `sprites/buildings/portal_cave_mc_1` (forêt) et `portal_cave_mc_1_ruin`, `_sand`, `_ice`, `_lava`, choisies d'après le décor du niveau (`byBackground` dans `portal_cave_mc.json`). Ramenées à 1657 × 940 px, le bas de la grotte sur le bord du bas ; l'entrée doit rester à gauche, entre 20 et 40 % de la largeur (les unités en sortent : `CAVE_MOUTH` dans `rust/crates/sim/src/battle.rs`) |
| `sprites/baleine.png` | Baleine du décor de glace : `sprites/decor/decor_5238_0` (19 images dans l'ordre de l'animation, grille 5 × 4 ; chacune recentrée sur l'image d'origine, même rendu que le pingouin) |
| `sprites/goutte-pluie.png` | `sprites/effects/rain_drop_mc_0` (réduite à 32 × 148 px) |
| `portraits/heros/`, `portraits/unites/` | `ui/portraits/<nom>` (grand portrait 9:16) et `ui/medallions/<nom>` (carré de 680 px découpé sur le visage) ; le nom de fichier de chaque unité est dans `UNIT_FILES` (`rust/crates/app/src/menu_data.rs`) |
| `icone.png` | Icônes du site (`rust/public/`) et du `.exe` (`rust/crates/app/icon.ico`) |
| `textures/` | Copie AVIF de chaque planche (`sprites/`) et de chaque image de décor (`backgrounds/`) du jeu : la source d'une texture qui n'a pas de PNG ailleurs dans `art/` (la convertir en PNG avant l'outil). La tenir à jour quand on remplace une texture |

### Repeindre un décor de bataille

Un décor est fait d'une image de devant (le sol, transparente en haut) et d'une image de derrière (le fond), qui se répètent en largeur. `rust/public/assets/backgrounds/<décor>.json` donne pour chacune `y` (son haut, en unités du monde ; les unités marchent vers `y` = 0) et `scale` (pixels de l'image par unité du monde). Si une nouvelle image n'a pas la même taille que l'ancienne, ajuster ces deux valeurs pour que le sol plat reste à la même hauteur. Dans le prompt, demander :

- les bords gauche et droit qui se raccordent ;
- pour le sol : le haut transparent, et le bas dégagé et plat (les unités y marchent) ;
- pour le fond : un ciel uni tout en haut (le jeu prolonge la première ligne de l'image vers le haut).

Certains décors portent des animations (l'eau de la forêt, le corbeau des ruines) placées sur un élément du sol (`decor` du `.json`), espacées de la largeur du sol. Si cette largeur change, recaler leur `x` sur le même élément de chaque répétition (le corbeau des ruines se pose sur le petit rocher pointu au pied du gros rocher moussu). Un élément du fond qui ne doit apparaître qu'une fois (le tourbillon de la lave) se sort de l'image du fond et devient une animation de `backDecor` avec `"once": true` : elle est dessinée une seule fois, au même défilement que le fond, `x` compté depuis le début de la première répétition du fond. Les IA raccordent rarement les bords parfaitement : la jonction se reprend ensuite, en la recousant là où les deux bords se ressemblent le plus.

### Style des décors

Modèle : `art/fonds/ruine-sol.png` (et `ruine-fond.png` pour un fond). **Style jeu Flash** : formes **lissées**, **contour sombre marqué** autour de chaque élément, ombres peintes en dégradés doux, texture simplifiée (fissures, mousse, touffes d'herbe dessinées, pas détaillées au brin près), couleurs riches, lumière en haut à gauche. Plus lisse qu'une illustration détaillée, plus dessiné qu'une peinture. Le fond suit le même style, en plus clair et moins contrasté pour rester lointain.

**Jamais le mot « pixel » dans le prompt, même en négation** (« no pixel art ») : il attire ChatGPT vers de faux gros pixels irréguliers, qui deviennent des pavés baveux une fois agrandis à l'écran. Décrire seulement le rendu voulu. Pour refaire un décor trop pixelisé, ne pas le joindre (ChatGPT garde le rendu des images qu'il redessine) : décrire son contenu en texte et ne joindre que le modèle de style.

Pour en faire un : joindre l'image actuelle du décor si son rendu est déjà lisse (sinon décrire son contenu), le modèle ci-dessus en référence de style et, pour un sol, le fond du même niveau (ambiance). Décrire le thème et l'ambiance du niveau, puis ajouter au prompt, pour un sol :

```
Art style: same as the attached reference ("ruine-sol.png"): a classic Adobe Flash game, vector-style illustration. Smooth, clean, rounded shapes with bold dark outlines around each element, flat colour areas with soft smooth gradients for shading, crisp anti-aliased edges, very little texture: only a few drawn cracks, ripples, moss patches and grass tufts. Rich colours, light from the upper left. Clean cel-shaded cartoon look. No noise, no grain, no stippling, no tiny repeated details, no photorealism, no 3D render.
Layout: a dense skyline band of scenery at the top; the bottom ~60% is a wide, mostly flat walkable ground where units march left to right, calm and readable in the middle.
Everything above the skyline fully TRANSPARENT (PNG with alpha), clean edge, no halo or colour fringe. Left and right edges tile seamlessly (same ground level and skyline height on both sides). Wide panoramic strip (about 3:1), flat orthographic side view, no perspective tilt, no vignette, no frame, no text, no characters or animals.
```

et pour un fond :

```
Same art style as the attached ground layer: a classic 2D Flash game look, smooth clean shapes, dark outlines on the main ridges, soft smooth gradients, vector-style illustration, no noise or grain, no photorealism. It is the FAR layer: lighter, less contrast and less saturation than the ground, simpler shapes and thinner, softer outlines, a little atmospheric haze toward the bottom.
Layout: top ~30% clear sky; ~30% to ~60% a distant range (mountains, dunes...) with peaks around 30-35% from the top; bottom ~40% simple, it is hidden behind the ground.
The very top rows are a flat, even sky colour (no clouds or gradient touching the top edge). Left and right edges tile seamlessly. Fully opaque, no buildings, no characters, no text, no frame, no vignette, flat side view, about 1.8:1.
```

Une fois l'image reçue : vérifier de près (agrandie ×2) qu'elle n'a ni blocs ni traînées, retirer la bande transparente vide au-dessus du sol, recoudre la jonction, puis caler `scale` pour que les éléments gardent à peu près leur taille d'avant et `y` pour que la limite du terrain plat tombe au même endroit. Dans le ciel d'un fond, la jonction se fond progressivement : une coupure nette y laisse une trace verticale.

### Style des portraits

Modèle : `art/portraits/unites/goblin.png` et `elf-hunter.png`. **Gros plan en buste** qui remplit le cadre, **contour sombre**, matière **peinte** (coups de pinceau, couleurs en couches, ombres peintes). Jamais d'aplats façon dessin vectoriel, de trait noir uniforme, de rendu 3D ni de photoréalisme.

Pour en faire un : le médaillon d'origine en référence de personnage, un portrait validé en référence de style, format vertical 9:16, visage dans le tiers haut. Regarder d'abord l'unité en bataille : l'arme et la tenue ne se voient que sur son sprite. Ajouter au prompt :

```
repainted in high definition as a hand-painted fantasy illustration: visible brush strokes, painterly texture, rich layered colors, soft painted shading with warm highlights and deep shadows, slightly rough painted edges, in the style of a painted fantasy game splash art.
Not flat cel-shading, no vector look, no thick uniform black outlines, no smooth clean lines, no 3D render, no photorealism, no text, no frame, no border.
```

## Redessiner une unité

Les poses d'une unité sont sur sa planche (`rust/public/assets/sprites/<type>/<symbole>_0.ktx2`, original dans `art/textures/sprites/`) ; sa fiche `<symbole>.json` dit où est chaque pose.

1. **Extraire les poses** sur une grille fixe, fond transparent, sans l'ombre ni les traînées de coups. Au-delà d'une vingtaine de poses, faire plusieurs planches.
2. **Faire redessiner** chaque planche (ChatGPT) avec la planche en référence, en imposant la même grille. Le prompt doit contenir :

```
CRITICAL: this is a precise clean-up, not a redesign. Trace over each sprite exactly like an inker tracing a pencil drawing: identical outline, identical body size and proportions, identical head size, identical arm and leg lengths, identical weapon length and angle, identical position of every sprite in its cell. Do not reinterpret, restyle, enlarge, slim down or re-pose anything. Only improve line quality, shading and texture inside the existing silhouette.
```

3. **Intégrer sans déformer** : chaque pose est seulement agrandie ou réduite, jamais étirée, puis placée là où elle recouvre le mieux l'ancienne (85 % ou plus). Vérifier l'attente, la marche, l'attaque et la mort à côté de l'original.
4. **Détourer** : les IA rendent souvent un damier au lieu de la transparence. Le retirer sans éroder le contour ni effacer les reflets clairs du dessin.
5. **Refaire la texture** avec `ew5-textures` (voir plus haut), garder la planche redessinée dans `art/sprites/` et mettre à jour sa copie dans `art/textures/sprites/`.

Attention aux animations faites de poses presque identiques (l'attente surtout) : si l'IA les redessine trop différemment, l'unité tremble. Viegraf the Red a été remis à l'original pour cette raison.

## D'où viennent les données

`public/assets/data/game.json` a été extrait du code ActionScript d'origine (`reference/scripts`), sans ressaisie :

| Contenu | Source |
|---|---|
| 41 unités et bâtiments (PV, attaque, résistances, vitesse, population, compétences) | `CharBaseStat.as` |
| 30 objets, 75 compétences dont 20 sorts | `CharItemStat.as`, `CharAbilityStat.as` |
| Attaques de chaque unité, image par image (coups, projectiles, sons, effets) | `<Unité>.as` |
| 79 variantes d'ennemis et 9 réserves de vagues | `CharacterMgr.as` |
| 25 batailles (décor, météo, longueur, unités, portails, vagues, récompenses) | `BattleControlEnemy.as` |
| Carte du monde : 4 zones, titres, descriptions, objectifs, déblocages | `WorldMapArea1-4.as` |

La version Rust a sa propre copie (`rust/public/assets/data/game.json`), où les attaques sont écrites en données claires plutôt qu'en appels ActionScript (`kinds`, voir le [README Rust](rust/README.md#gamejson)).
