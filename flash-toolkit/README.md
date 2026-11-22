# flash-toolkit

Utilitaire pour refaire un jeu Flash pour le web : il extrait d'un SWF les images, les écrans, les sons et le code ActionScript, et fournit le moteur commun des versions fidèles (TypeScript/WebGL2).

Il ne contient **rien de propre à un jeu** : chaque jeu a son dossier `games/<jeu>/` et sa configuration. Epic War 5 a été extrait ainsi, une fois pour toutes ; ses assets sont maintenant définitifs.

```
flash-toolkit/
├─ cli.mjs        point d'entrée : node flash-toolkit/cli.mjs <dossier du jeu> <commande>
├─ tools/         outils d'extraction et de HD (Node.js)
├─ runtime/       moteur commun des versions fidèles (TypeScript)
└─ vendor/        outils tiers : ffdec (JPEXS), Real-ESRGAN (téléchargé au premier « hd »)
```

Prérequis : Node.js, pnpm (`pnpm install` à la racine) et Java (pour ffdec).

## Commandes

À la racine, chaque jeu a un raccourci dans `package.json` (`"<jeu>": "node flash-toolkit/cli.mjs games/<jeu>"`) : `pnpm <jeu> <commande>`.

| Commande | Produit |
|---|---|
| `flash:xml`, `flash:export` | Le SWF en XML, puis ses scripts, sons et classes (`flash/export/`). Une fois, au début |
| `explore [symbole]` | La liste des classes exportées, ou l'arbre d'un symbole : le point de départ de la configuration |
| `atlas [symboles…]` | Planches animées des unités et des effets (`--hd` : agrandies × 2, avec IA) |
| `ui [symboles…]` | Écrans d'interface |
| `sounds` | Sons et musiques |
| `compress` | Planches et décors PNG → AVIF |
| `hd` | Images des écrans agrandies × 4 (Real-ESRGAN) |
| `art` | Images faites à la main, rangées par nom (`art/<dossier>/<nom>.png` → `ui/<dossier>/<nom>.avif`) |
| `anim` | Animations d'interface précalculées en HD |
| `hd-sync` | Copie les assets de la version fidèle dans une version HD faite avec le moteur commun (la version Rust ne s'en sert pas) |

**Aperçu des unités extraites d'un jeu** : `node flash-toolkit/tools/preview-units.mjs games/<jeu> [--hd]` écrit `apercu-unites.png` (une ligne par unité, en `standby`, `move`, `attack` et `dead`).

**Ajouter des unités à la version Rust** (une commande, pas de code à écrire) : décrire les unités dans un fichier JSON (voir `games/ew4/units-to-add.json` : planche, numéro, nom, unité d'EW5 dont on reprend statistiques et attaque, niveau qui la débloque), puis `node flash-toolkit/tools/add-unit.mjs <spec.json> [--dry]`. L'outil fait les textures, `game.json`, les portraits provisoires et le Rust (`menu_data.rs`, `save.rs`) ; relancer `cargo test -p ew5 --test ew4_units` ensuite. Détails en tête de `tools/add-unit.mjs`.

`compress-textures.py <source> <destination>` fait des textures BC7 (`.ktx2`) ; pour la version Rust, l'outil Rust `ew5-textures` fait le même format sans Python.

## Configuration (`games/<jeu>/game.config.mjs`)

```js
export default {
  name: 'Mon jeu',
  swf: 'jeu.swf',                                     // dans flash/
  atlas: {
    symbols: ['hero_mc', 'goblin_mc@0.75', 'decor:5208'],  // symbole[@échelle] ou alias:id
    boxes: ['boxBody', 'boxHit'],                     // boîtes de corps et de frappe
                                                      // ou { bodyBox: 'boxBody' } : nom dans le SWF → clé du JSON
    looping: ['standby', 'move'],                     // animations qui bouclent
  },
  ui: { screens: ['menu_mc', 'battle_mc'] },
  sounds: { musicPrefix: 'bgm_', musicBitrate: '80k' },
  hd: { screens: ['menu_mc'], atlasScale: 2, atlasAi: true, page: 4096 },
  commands: { data: 'tools/extract-data.mjs' },      // outils propres au jeu
  pipelines: { assets: ['atlas', 'sounds', 'data', 'ui', 'compress'] },
};
```

## Nouveau jeu : le parcours

1. Mettre le SWF dans `games/<jeu>/flash/` et écrire une configuration minimale (`name`, `swf`).
2. `flash:xml` puis `flash:export`.
3. `explore` : repérer les unités, les écrans et les sons, et compléter la configuration.
4. `atlas`, `ui`, `sounds`, `compress` : images, écrans et sons sortent tout seuls.
5. Écrire l'outil des données du jeu (stats, niveaux…) dans `games/<jeu>/tools/` : **c'est la partie sur mesure**.
6. Écrire la version fidèle avec le moteur commun, en portant les règles depuis l'ActionScript.

## Moteur commun (`runtime/`)

| Module | Rôle |
|---|---|
| `renderer.ts` | Rendu WebGL2 : toutes les pièces (unités, effets, décor) en un seul appel de dessin |
| `unitData.ts` | Chargement à la demande des planches et rangement dans les pages de texture |
| `audio.ts` | Sons et musiques (Web Audio), volumes à crans, limite de sons superposés |
| `flash.ts` | Rejoue les écrans Flash exportés : clips, timelines, boutons, masques, textes |

> Les fichiers produits restent la propriété des auteurs des jeux d'origine : usage personnel uniquement.
