# PastToFuture

Des jeux Flash refaits pour aujourd'hui, chacun en deux versions :

- **fidèle** : le jeu tel qu'il était, sans Flash, en TypeScript/WebGL2 ;
- **Rust** : le même jeu en haute définition et en 21:9, avec des écrans refaits (dans le navigateur et en `.exe` sur PC).

> Le contenu des jeux d'origine (images, sons, données extraites) appartient à leurs auteurs : usage personnel uniquement, jamais publié.

| Dossier | Contenu |
|---|---|
| `flash-toolkit/` | L'utilitaire commun : extraction d'un jeu Flash, moteur des versions fidèles ([README](flash-toolkit/README.md)) |
| `games/ew4/` | Epic War 4 : ses unités seulement, extraites pour s'en servir ailleurs ([README](games/ew4/README.md)) |
| `games/ew5/` | Epic War 5 : images refaites à la main, origine des données ([README](games/ew5/README.md)) |
| `games/ew5/faithful/` | Sa version fidèle ([README](games/ew5/faithful/README.md)) |
| `games/ew5/rust/` | Sa version Rust, en HD et 21:9 ([README](games/ew5/rust/README.md)) |

## Démarrer

Il faut Node.js et pnpm, et Rust pour la version Rust (installation : voir son [README](games/ew5/rust/README.md#installer-une-fois)).

```bash
pnpm install
```

| Commande (à la racine) | Effet |
|---|---|
| `pnpm ew5:dev` | Version fidèle sur http://localhost:5173 |
| `pnpm ew5-rust:dev` | Version Rust sur http://localhost:5174, recompilée à chaque changement |
| `pnpm ew5-rust:exe` | Version Rust pour PC en un seul fichier : `games/ew5/rust/exe/EpicWar5Rust.exe` |
| `pnpm ew5-rust:build` | Site de la version Rust à publier, dans `games/ew5/rust/dist/` |
| `pnpm ew5-rust:deploy` | Compile ce site et le met en ligne sur Cloudflare Pages : https://ew5-rust.pages.dev (une fois avant : `npx wrangler login`) |
| `pnpm typecheck` | Vérification TypeScript |

Pour ajouter un jeu : voir le [parcours de flash-toolkit](flash-toolkit/README.md#nouveau-jeu--le-parcours).
