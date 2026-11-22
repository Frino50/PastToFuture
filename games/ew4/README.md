# Epic War 4

Seules les **unités** d'Epic War 4 sont extraites, avec `flash-toolkit`, dans le même format que celles d'EW5. Il n'y a pas de version jouable.

> Le contenu du jeu d'origine appartient à ses auteurs : usage personnel uniquement, jamais publié.

| Fichier | Contenu |
|---|---|
| `game.config.mjs` | Configuration : SWF, liste des unités, noms des boîtes |
| `flash/Epic_War_4.swf` | Le jeu d'origine |
| `assets/units/` | Les 29 unités : `<unité>.json` (animations) + `<unité>_<n>.png` (planches) |
| `assets-hd/units/` | Les mêmes, agrandies × 2 par IA (`pnpm ew4 atlas --hd`) ; déjà faites : `yeti_mc` et `phantom_mc` (unités 70 et 71 d'EW5), `hero2_mc`, `hero3_mc` et `hero4_mc` (héros 4 à 6 d'EW5 : Popo, Simon, Cassandra), `spike_ball_mc` et `thunder_arrow` (leurs projectiles) |
| `apercu-unites.png` | Aperçu : chaque unité en `standby`, `move`, `attack` et `dead` |

## Les unités

- **Unités** : goblin, elves, centaur, tigre, gorilla, paladin, valkyrie, succubus, pixie, sylph, taurus, yeti, enginer, bomber, tank, black_knight, phantom, angel, trojan, mrBoom
- **Boss et titans** : dragon, devil, diablos, balrog
- **Héros** : hero1 à hero5

Les nains jouables sont `enginer`, `bomber` et `tank` : les symboles `dwarf_part_*` ne servent qu'à l'écran de chargement.

Animations : `standby`, `move`, `attack`, `hit`, `hit_freeze`, `hit_shock`, `fly`, `hit_jatuh`, `dead` (les titans et machines n'en ont qu'une partie), plus `all` (le clip entier). `standby` et `move` bouclent.

Boîtes : EW4 les nomme `bodyBox`, `hitBox`, `rangeBox` ; elles sont écrites dans le JSON sous `boxBody`, `boxHit`, `boxRange` (un rectangle `[x0, y0, x1, y1]` par image).

## Unités jouables dans la version Rust

Le Yeti, le Phantom et les héros 4 à 6 sont dans le jeu depuis la première version ; `units-to-add.json` décrit les sept suivantes (Centaur, Black Knight, Holy Paladin = `paladin_mc`, Pixie, Sylph, Tiger Rider = `tigre_mc`, Valkyrie), ajoutées avec `node flash-toolkit/tools/add-unit.mjs games/ew4/units-to-add.json`. Leurs statistiques et leur attaque sont reprises d'unités d'EW5 (champ `like`) : à régler dans `game.json`.

## Refaire l'extraction

Il faut Java (pour ffdec).

```bash
pnpm ew4 flash:xml        # une fois : SWF → XML (recrée flash/*.xml et flash/model.json)
pnpm ew4 atlas            # assets/units/
pnpm ew4 atlas --hd       # assets-hd/units/ : × 2, images agrandies par IA (Real-ESRGAN, téléchargé au premier lancement)
pnpm ew4 explore          # liste des classes du SWF ; « explore goblin_mc » : arbre d'un symbole
```

Les effets (sorts, projectiles : `fireball_mc`, `meteor_mc`, `tornado_mc`…) peuvent s'extraire de la même façon : `pnpm ew4 atlas fireball_mc@0.5`.
