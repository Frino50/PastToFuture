# flash-toolkit

Utilitaire pour refaire un jeu Flash pour le web, en deux temps :

1. **Version fidèle** : le jeu tel qu'il était (mêmes images, sons, écrans, règles), mais en TypeScript/WebGL, rapide et sans Flash.
2. **Version HD** : la même base, avec des images agrandies par IA, des fonds élargis en 21:9 et des écrans refaits.

L'utilitaire ne contient **rien de propre à un jeu**. Chaque jeu a son dossier (`games/<jeu>/`) avec sa configuration ; voir `games/ew5/` pour un exemple complet.

## Contenu

```
flash-toolkit/
├─ cli.mjs        point d'entrée : node flash-toolkit/cli.mjs <dossier du jeu> <commande>
├─ tools/         outils d'extraction et de HD (Node.js)
├─ runtime/       moteur commun importé par les jeux (TypeScript)
└─ vendor/        outils tiers : ffdec (JPEXS), Real-ESRGAN (téléchargé au premier « hd »)
```

## Prérequis

- Node.js, Java (pour ffdec), pnpm.
- `pnpm install` une fois à la racine (espace de travail pnpm).

## Organisation d'un jeu

```
games/<jeu>/
├─ game.config.mjs   ce qu'il faut extraire et comment (voir plus bas)
├─ tools/            outils propres au jeu (données, décors…)
├─ flash/            le SWF d'origine (+ XML, model.json, export/ produits par ffdec)
├─ art/              images HD faites à la main (<bitmap>.png, <bitmap>_wide.png, dossiers d'images nommées)
├─ faithful/         version fidèle (Vite + Vue), assets dans public/assets
├─ hd/               version HD (Vite + Vue), assets dans public/assets
└─ .cache/           cache de l'extraction (se recrée tout seul)
```

## Commandes

À la racine, chaque jeu a un raccourci (`"ew5": "node flash-toolkit/cli.mjs games/ew5"` dans `package.json`) : `pnpm ew5 <commande>`.

| Commande | Produit |
|---|---|
| `flash:xml` | XML du SWF (`ffdec -swf2xml`), lu par tous les outils. À lancer une fois |
| `flash:export` | Scripts ActionScript, sons et classes exportées (`flash/export/`). À lancer une fois |
| `explore [id\|classe]` | Sans argument : la liste des classes exportées (point de départ de la config). Avec : l'arbre d'un symbole |
| `atlas [symboles…]` | Planches d'unités et d'effets (`units/`) : symboles de `atlas.symbols`, ou ceux donnés en argument. `--hd` : version HD (échelle `hd.atlasScale`, IA sur les formes à bitmap, pages `hd.page`) |
| `ui [symboles…]` | Écrans d'interface (`ui/`) : écrans de `ui.screens`, ou ceux donnés en argument |
| `sounds` | Sons et musiques (`sfx/`) |
| `compress-textures.py <source> <destination>` | Textures compressées pour la carte graphique : `.ktx2` en BC7 (alpha prémultiplié, 5 mipmaps, niveaux compressés en zlib, taille complétée à un multiple de 64 px). Source : une image ou un dossier, dont l'arborescence est recréée dans la destination. Python : `pip install pillow pillow-avif-plugin etcpak numpy`. Pour Epic War 5 HD, l'outil Rust `ew5-textures` (`games/ew5/hd/tools/textures/`) fait le même format sans Python, à partir de PNG |
| `compress` | Planches et décors PNG → AVIF (`--hd` : ceux de la version HD) |
| `hd-sync` | Copie les assets de la version fidèle dans la version HD (base de la version HD) |
| `hd` | Images HD ×4 (Real-ESRGAN) des écrans de `hd.screens` (`'all'` : tous ceux de `ui.screens`) ; versions larges de `art/` |
| `art` | Images faites à la main rangées par nom (`art.folders`, `art.bitmaps`) : `art/<dossier>/…/<nom>.png` → `ui/<dossier>/<nom>.avif` |
| `anim` | Animations d'interface pré-calculées en HD (`hd.anims`) |

S'y ajoutent les commandes propres au jeu (`commands`) et les enchaînements (`pipelines`, une étape peut avoir ses arguments : `'atlas --hd'`), par exemple `pnpm ew5 assets` puis `pnpm ew5 hd-assets` pour tout régénérer.

## Configuration (`game.config.mjs`)

```js
export default {
  name: 'Mon jeu',
  swf: 'jeu.swf',                       // dans flash/
  atlas: {
    symbols: ['hero_mc', 'goblin_mc@0.75', 'decor:5208'],  // symbole[@échelle] ou alias:id
    boxes: ['boxBody', 'boxHit'],        // instances nommées = boîtes de corps / frappe
    looping: ['standby', 'move'],        // étiquettes d'animation qui bouclent
  },
  ui: { screens: ['menu_mc', 'battle_mc'], external: ['btn_sponsor'] },
  sounds: { unused: [], musicPrefix: 'bgm_', musicBitrate: '80k' },
  hd: { screens: ['menu_mc'], anims: [{ name: 'play_shine', sprite: 3244, scale: 4 }],   // ou screens: 'all'
        atlasScale: 2, atlasAi: true, page: 4096 },                                  // atlas --hd
  commands: { data: 'tools/extract-data.mjs' },             // outils propres au jeu
  pipelines: { assets: ['atlas', 'sounds', 'data', 'ui', 'compress'], 'hd-assets': ['hd-sync', 'atlas --hd', 'compress --hd', 'hd', 'anim'] },
  // paths: { flash, faithful, hd, art, cache }              // facultatif : autres dossiers
};
```

Les outils propres au jeu importent le contexte commun : `import { ASSETS, EXPORT, config, loadModel, loadSymbols, ffdecExport } from '../../../flash-toolkit/tools/context.mjs'`.

## Nouveau jeu : le parcours

1. Créer `games/<jeu>/flash/` et y mettre le SWF ; écrire un `game.config.mjs` minimal (`name`, `swf`).
2. `flash:xml` puis `flash:export`.
3. `explore` : repérer les classes (unités, écrans, sons) et remplir la config.
4. `atlas`, `ui`, `sounds`, `compress` : images, écrans et sons sortent tout seuls.
5. Écrire les outils propres au jeu (ses données : stats, niveaux…) dans `games/<jeu>/tools/`. **C'est la partie sur mesure** : chaque jeu a son propre code.
6. Écrire la version fidèle (`faithful/`) avec le moteur commun : les règles du jeu sont à porter à la main depuis son ActionScript.
7. Version HD (`hd/`) : copier la version fidèle, configurer `hd`, déposer les images élargies dans `art/`, lancer `hd-assets`, puis refaire les écrans.

Les jeux en ActionScript 2 (Flash 8 et avant) passent pareil pour les graphismes et les sons ; seul l'outil de données diffère.

## Moteur commun (`runtime/`)

Importé par les jeux sous `flash-toolkit/runtime/<module>` (paquet de l'espace de travail pnpm) :

| Module | Rôle |
|---|---|
| `renderer.ts` | Rendu WebGL2 instancié : toutes les pièces (unités, effets, décor) en un seul appel de dessin, pages de texture 2048² (4096² pour les assets HD), effacées sur la carte graphique avant d'y copier les planches. Deux tableaux de pages : BC7 (planches `.ktx2`, mipmaps fournis) puis RGBA (images décodées ou générées) ; `supportsBc7` dit si la carte lit le BC7 (désactivé en rendu logiciel SwiftShader) |
| `unitData.ts` | Chargement à la demande des planches de `atlas`, rangement dans les pages, données au format GPU. Cache des planches décodées (300 Mo au plus, l'armée du joueur épinglée), avancement du chargement (`onProgress`). Le format suit l'extension des fichiers : `.ktx2` → texture BC7 (lue sans bibliothèque : zlib via `DecompressionStream`), sinon image décodée (version fidèle). `assetDirs` : dossiers des planches (`units`) et des décors (`bg`) ; avec `spriteIndex`, les planches sont rangées en sous-dossiers par type et `<units>/index.json` donne celui de chaque symbole |
| `audio.ts` | Sons et musiques (Web Audio), volumes à crans, limiteur de sons superposés. Le contexte audio n'est créé qu'au premier clic ou à la première touche (pas d'avertissement d'autoplay) ; `audio.base` : dossier des sons (`/assets/sfx` par défaut) |
| `flash.ts` | Rejoue les écrans exportés par `ui` dans le DOM : clips, timelines (lecture automatique et `stop()`), boutons, masques, textes et polices. Utilisé par la version fidèle ; la version HD d'EW5 n'en a plus besoin (écrans refaits en Vue) |

## Détails des outils

- **atlas** (`extract-unit.mjs`) aplatit les timelines : chaque image devient une liste de pièces (forme, matrice, couleur), avec les boîtes de corps et de frappe. Chaque symbole a sa planche (`units/<symbole>_<n>`, en colonnes de 512 px) et ses animations (`<symbole>.json`). `symbole@0.5` rastérise à une autre échelle (effets flous), `alias:id` extrait un sprite sans classe.
- **ui** (`extract-ui.mjs`) exporte l'arbre des clips avec leurs noms d'instance, les images une fois chacune (`ui/img/<bitmap>.avif`), les autres graphismes en SVG allégés, les textes fixes avec la position de chaque lettre et leur police, les champs de texte, les polices (WOFF) et les `stop()` des timelines.
- **sounds** (`extract-sounds.mjs`) réencode les musiques en Opus (WebM) et copie les effets tels quels.
- **hd** (`upscale-hd.mjs`) agrandit ×4 toutes les images des écrans demandés, y compris celles intégrées dans des formes SVG (résultats gardés dans `.cache/hd_x4`). `art/<bitmap>.png`, ou le fichier nommé dans `art.bitmaps`, remplace l'agrandissement automatique ; `art/<bitmap>_wide.png` (par exemple élargie en 21:9 avec Adobe Firefly, « Développer un arrière-plan ») donne `ui/wide/<bitmap>.avif`.
- **art** (`named-art.mjs`) convertit les images rangées par nom : chaque PNG des dossiers de `art.folders` (sous-dossiers compris, nom unique par dossier) donne `ui/<dossier>/<nom>.avif` ; `art.wide` (`<bitmap>` → fichier de `art/`) donne la version large d'un fond plein écran (`ui/wide/<bitmap>.avif`) ; `art.bitmaps` remplace une image du jeu (`ui/img/<bitmap>.avif`) par un fichier de `art/`, ou par un carré découpé dans une image plus grande (`{ from, crop: [x, y, côté], size }`, en fractions de sa largeur). À lancer après `hd`.
- `esrgan.mjs` : Real-ESRGAN pour `hd`, `atlas --hd` et les décors. Les sources passent d'abord par un aller-retour WebP (les bitmaps Flash en JPEG font sinon lisser l'image par le modèle), chaque image est traitée seule (le mode dossier de Real-ESRGAN mélange parfois les images) avec des tuiles de 128 px, chaque sortie est vérifiée (transparence, ressemblance et silhouette), et un verrou empêche deux calculs en même temps (ils dégradent les images sans erreur).
- **anim** (`bake-anim.mjs`) rend un clip vectoriel image par image à l'échelle voulue, masques compris, dans une planche AVIF (`ui/anim/<nom>.avif`) avec sa description (`<nom>.json` : cadre, colonnes, ordre des images).
- `as3.mjs` : mini-analyseur du code ActionScript 3 décompilé (blocs, appels, littéraux, tables de stats), pour les outils de données des jeux.

> Les fichiers produits restent la propriété des auteurs des jeux d'origine : usage personnel uniquement.
