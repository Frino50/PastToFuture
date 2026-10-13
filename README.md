# PastToFuture

Des jeux Flash refaits pour le web, chacun en deux versions :

- **fidèle** : le jeu tel qu'il était, sans Flash, en TypeScript/WebGL et à 60 fps ou plus ;
- **HD** : le même jeu en haute définition et en 21:9, avec des écrans refaits, en Rust (WebAssembly dans le navigateur, `.exe` sur PC).

> Le contenu des jeux d'origine (SWF, images, sons, données extraites) appartient à leurs auteurs : usage personnel uniquement, jamais publié.

## Organisation

```
PastToFuture/
├─ flash-toolkit/      l'utilitaire, commun à tous les jeux : extraction, outils HD, moteur
└─ games/
   └─ ew5/             Epic War 5 : version fidèle, version HD, images faites à la main, scripts d'origine
```

| Dossier | README |
|---|---|
| `flash-toolkit/` | [Commandes, configuration d'un jeu, parcours pour un nouveau jeu, moteur commun](flash-toolkit/README.md) |
| `games/ew5/` | [Epic War 5 : lancer, images faites à la main, origine des données](games/ew5/README.md) |
| `games/ew5/faithful/` | [Version fidèle : règles, commandes, architecture](games/ew5/faithful/README.md) |
| `games/ew5/hd/` | [Version HD 21:9 : objectifs, avancement](games/ew5/hd/README.md) |

## Démarrer

Prérequis : Node.js et pnpm ; Rust pour la version HD (voir son [README](games/ew5/hd/README.md#lancer)) ; Java pour extraire un nouveau jeu avec flash-toolkit.

```bash
pnpm install
```

```bash
pnpm ew5:dev
```

| Commande (à la racine) | Effet |
|---|---|
| `pnpm ew5:dev` | Version fidèle d'EW5 sur http://localhost:5173 |
| `pnpm ew5-hd:dev` | Version HD d'EW5 (en Rust, servie par Trunk) sur http://localhost:5174, recompilée à chaque changement |
| `pnpm ew5-hd:exe` | La version HD pour PC en un seul fichier, à copier n'importe où : `games/ew5/hd/exe/EpicWar5HD.exe` |
| `pnpm ew5-hd:build` | Le site de la version HD à publier, dans `games/ew5/hd/dist/` (demande Rust et Trunk, voir le [README de la version HD](games/ew5/hd/README.md#lancer)) |
| `pnpm typecheck` | Vérification TypeScript de tous les jeux |

## Ajouter un jeu

Créer `games/<jeu>/` avec son SWF et un `game.config.mjs`, ajouter son raccourci dans `package.json` (`"<jeu>": "node flash-toolkit/cli.mjs games/<jeu>"`), puis suivre le parcours du [README de flash-toolkit](flash-toolkit/README.md#nouveau-jeu--le-parcours).
