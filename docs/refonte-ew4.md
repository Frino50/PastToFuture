# Refonte du gameplay façon Epic War 4

Document de travail : ce qui est décidé, ce qui est supposé, et où on en est. À tenir à jour au fil du chantier.

## Décisions de l'utilisateur

- **Objectif de bataille** : une base de chaque côté ; on gagne en **détruisant la base ennemie**, on perd si la nôtre tombe. Plus de boss à tuer, plus de héros à protéger.
- **3 héros, 2 unités par héros** : si un héros meurt, ses unités ne sortent plus jusqu'à ce qu'il réapparaisse (comme en EW4).
- **Les 3 héros** sont choisis parmi les 6 d'EW5 ; **toute unité peut aller sur n'importe quel héros**.
- **Mana** : uniquement pour les sorts. Les unités sortent gratuitement et toutes seules.
- **Compétences** : une liste de sorts **globaux**, dont **3 équipés au maximum**, sans lien avec les unités.
- **Progression** : unités et objets se débloquent dans un **arbre**, comme en EW4 (or, niveaux par nœud, un nœud à 1 débloque les suivants).
- **Rythme** : plus lent, comme EW3 et EW4.
- **Niveaux** : de **nouveaux niveaux, sans rapport avec les anciens, bien plus durs**.
- **Méthode** : tout en un seul bloc.

## Ce que fait EW4 (code d'origine, retiré du dépôt ; voir l'historique git)

| Sujet | Règle | Source |
|---|---|---|
| Terrain | 2000 de large ; base joueur à x = 0, base ennemie à x = 2000 | `Defender4Game/BattleManager.as` |
| Base joueur | 5000 PV + 500 / 1000 / 1500 par niveau de porte / muraille / forteresse | idem |
| Base ennemie | 2000 PV au niveau 1, jusqu'à 16000 | idem |
| Groupes | 3 groupes : 1 héros + 2 emplacements d'unités | `Battle/ControlPlayerHeroSpawn.as`, `ControlPlayerUnitSpawn.as` |
| Unités | sortent seules toutes les `_build_time` images, jusqu'à `_stock` vivantes ; gratuit | `StatDef/UnitStatus.as` |
| Héros mort | ses emplacements sont grisés (rien ne sort) ; il revient seul après 200 images, délai × 1,5 à chaque mort | `ControlPlayerHeroSpawn.as` |
| Argent | de l'or ; chaque héros, unité, compétence et amélioration de base a un niveau, avec un coût | `Interface/Upgrade.as`, `UnitStatus.as` |
| Arbre | un nœud passé au niveau 1 débloque les suivants ; 3 branches (une par héros de départ) ; le 4e héros demande un héros au niveau 3 | `Interface/Upgrade.as` (lignes ≈ 470 à 600) |
| Sorts | 12 sorts globaux, 3 équipés (`equip_spell1..3`) | `Manager/DataManager.as` |

## Ce que fait le jeu Rust aujourd'hui (`crates/`)

- `crates/sim/src/battle/stage.rs` : un seul héros (`Role::Hero`), des **emplacements** (`Slot` : `pop`, `spawn_delay`) qui sortent déjà seuls, des portails et des vagues pour l'ennemi, un boss (`Outcome::Win` à sa mort), la mort du héros = défaite.
- Le mana paie les drapeaux, les sorts et les constructions.
- Les compétences sont rattachées aux unités (9 `abilities` par unité) ; la progression passe par l'expérience.

## Modèle visé

### Simulation (`crates/sim`)
- `Setup.heroes` : 3 héros, chacun avec ses 2 `Slot`. Le héros est une unité `Role::Hero` apparue près de la base joueur.
- Un héros mort : minuteur de retour (base 200 images Flash, × 1,5 par mort) ; tant qu'il est mort, les minuteurs de ses emplacements sont arrêtés (les unités déjà sorties restent).
- Deux **bases** (`Role::Structure`) : joueur à gauche, ennemie à droite, avec leurs PV. Victoire = base ennemie à 0, défaite = base joueur à 0. Les unités attaquent la base ennemie quand elles n'ont rien d'autre à frapper.
- Le mana ne sert plus qu'aux sorts ; drapeaux et constructions sont gratuits (ou supprimés).
- Un facteur de rythme global ralentit la marche et les attaques.

### Données (`public/assets/data/game.json`)
- `stages` : nouveau format (PV des bases, vagues de l'ennemi, récompense en or), 25 niveaux plus durs.
- `tree` : les nœuds (unité, objet, sort, héros), leurs prérequis, leurs niveaux et leurs coûts.
- `units` : pour chaque unité, durée de sortie, nombre maximal (`stock`) et statistiques par niveau.

### Application (`crates/app`)
- Sauvegarde v2 : or, niveau de chaque nœud, 3 héros choisis, 2 unités par héros, 3 sorts équipés. Les anciennes sauvegardes ne sont pas reprises.
- HUD : 3 groupes (héros + 2 emplacements, compteur et minuteur), barres de PV des deux bases, 3 sorts équipés, mana.
- Écrans : choix des 3 héros et des unités, arbre de déblocage, sorts équipés ; la carte garde ses 25 niveaux.

## Hypothèses à confirmer en cours de route

- Rythme : facteur de départ ≈ 0,6 sur les vitesses ; champ de bataille ≈ 2000.
- Un seul sort par emplacement parmi les 3 équipés, au clic (comme aujourd'hui), coût en mana.
- Les 6 héros sont tous débloquables dans l'arbre ; les 3 premiers sont gratuits.
- Les unités, les sorts et les objets d'EW3 / EW4 déjà ajoutés entrent dans l'arbre.

## Avancement

- [x] Simulation : bases, objectif, 3 héros, retour des héros, mana des sorts, rythme
- [x] Données : nouveaux niveaux (101 à 125), arbre, niveaux d'unités (passives)
- [x] Application : sauvegarde (champs ajoutés, anciennes parties gardées à part)
- [x] Application : HUD de bataille (3 groupes, bases, 3 sorts)
- [x] Application : écran Camp (équipe, arbre, sorts) — en texte, sans portraits
- [ ] Équilibrage et essais
