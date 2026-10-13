# Epic War 5 — version fidèle

Epic War 5 tel qu'il était (mêmes niveaux, mêmes règles, même interface), sans Flash : en TypeScript et WebGL2, en un seul appel de dessin, à la fréquence de l'écran. C'est la référence du jeu d'origine pour la version Rust.

> Les assets de `public/assets/` viennent du jeu original (© Rudy Sudarto) : usage personnel uniquement, jamais publiés.

Ses assets (images AVIF, sons, `game.json`) sont à part de ceux de la version Rust : modifier l'une ne change pas l'autre.

## Lancer

À la racine du projet :

```bash
pnpm install
```

```bash
pnpm ew5:dev
```

Le jeu s'ouvre sur http://localhost:5173.

## Jouer

**Le héros est ta base** : s'il meurt, la bataille est perdue ; tue le **boss** du niveau pour gagner. Tes unités réapparaissent toutes seules jusqu'à leur population maximale. Le mana monte de 1 par seconde (100 au plus) et sert aux sorts de l'unité sélectionnée.

| Commande | Effet |
|---|---|
| Clic sur le portrait, `1` | Sélectionne le héros (et affiche ses sorts) |
| Clic sur une unité, `2` à `7` | Sélectionne un groupe |
| `C` / `V` | Tous les groupes / tous les groupes et le héros |
| Clic sur le terrain, `Espace` | Les groupes sélectionnés y vont, ou le sort choisi y est lancé |
| ► / ◄, `X` / `Z` | Tout le monde en avant / en arrière |
| ►► / ◄◄, `N` / `B` | La sélection en avant / en arrière |
| `S` | Le héros recule |
| `Échap` | Annule la sélection |
| MENU, `P` | Menu : reprendre, quitter, accélérateur × 4 |
| `M` | Accélérateur × 4 |
| Bords de l'écran, flèches, `Q` / `D`, glisser | Défilement de la vue |
| `F3` | Statistiques de performance |

Déroulement : écran titre → choix du héros (une sauvegarde par héros) → prologue → carte du monde → zone → niveau → bataille → Victoire ou Défaite → résultats → retour à la carte. Les zones 2, 3 et 4 se débloquent après les niveaux 3, 6 et 9, les Extras après les 12 niveaux, les Épreuves après les 8 Extras.

## Ce qui est repris de l'original

- **Formation** : 6 unités équipées, compétences (3 lignes de 3), un objet par unité ; les stats en bataille en tiennent compte.
- **Succès** (les 10 d'origine et leurs récompenses), **options** (volumes, sang, barres de vie), **crédits**.
- **Bataille** : IA d'origine, projectiles, magies, les 27 sorts, états (brûlure, poison, gel, foudre, rage, bouclier, régénération), fatalités, sang, chiffres de dégâts, barres de vie.
- **Brouillard de guerre**, **météo** (neige, pluie, pluie de sang), aides de la première bataille, cinématique de fin du héros.
- **Sons** : les 65 sons et musiques, aux 4 crans de volume de l'original.

Les liens vers des sites externes (publicités, autres jeux) sont masqués.

## Architecture

Le moteur commun (rendu WebGL2, chargement des planches, audio, écrans Flash) est dans [flash-toolkit/runtime](../../../flash-toolkit/README.md#moteur-commun-runtime). Ce dossier contient ce qui est propre à EW5 :

| Fichier | Rôle |
|---|---|
| `src/game/world.ts` | Simulation et IA de l'original |
| `src/game/stage.ts` | Un niveau : héros, boss, unités placées, portails, vagues, mana, réapparition |
| `src/game/effects.ts` | Projectiles, magies, sorts et impacts |
| `src/game/gameData.ts` | Lecture de `game.json` et types d'unités |
| `src/game/drawWorld.ts` | De l'état de la bataille aux images à dessiner, décor en parallaxe |
| `src/game/game.ts` | Boucle de jeu, caméra, commandes, interface de bataille |
| `src/ui/screens.ts` | Les écrans d'origine : titre, héros, prologue, carte, formation, menus |
| `src/ui/App.vue` | Démarrage et panneau de performance |

Les écrans Flash exportés (`public/assets/ui/`) sont rejoués tels quels, et le jeu les pilote par les mêmes noms que le code d'origine (par exemple `hud.get('hero.life.bar').scaleX = 0.5`). Seules les planches utiles au niveau sont téléchargées. Les données viennent de `public/assets/data/game.json` (voir le [README d'EW5](../README.md#doù-viennent-les-données)).

## Outils de la console du navigateur

- `__launch(niveau)`, `__map()`, `__cover()`, `__formation()`, `__options()`, `__achievements()`, `__credits()` : ouvrir un écran.
- `__battle`, `__cam`, `__save` : le jeu, la caméra, la sauvegarde.
- `__advance(secondes)` : faire avancer le jeu, même onglet en arrière-plan.
