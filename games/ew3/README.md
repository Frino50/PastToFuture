# Epic War 3

Seules les **unités** d'Epic War 3 sont extraites, avec `flash-toolkit`, dans le même format que celles d'EW4 et d'EW5. Il n'y a pas de version jouable.

> Le contenu du jeu d'origine appartient à ses auteurs : usage personnel uniquement, jamais publié.

| Fichier | Contenu |
|---|---|
| `game.config.mjs` | Configuration : SWF, liste des unités, noms des boîtes |
| `flash/Epic_War_3.swf` | Le jeu d'origine |
| `flash/export/` | Scripts ActionScript, sons et table des symboles (`pnpm ew3 flash:export`) |
| `assets/units/` | Les 22 unités : `<unité>.json` (animations) + `<unité>_<n>.png` (planches) |
| `apercu-unites.png` | Aperçu : chaque unité en `standby`, `move`, `attack` et `dead` |

## Les unités

- **Unités** : goblin, dwarf (l'ingénieur), centaur, paladin, witch, succubus, taurus, yetti, zombie, healer, mermaid, bomberman, canon, flyingArmor, piramid, dragonRider
- **Boss et démons** : dragon, devil, diablos, demon
- **Héros** : hero_player, hero_enemy

Les classes de ces unités sont dans `flash/export/scripts/FZGame/Defender3/Unit/` (`Goblin.as`, `Centaur.as`…) : les images où chaque unité frappe, tire ou soigne y sont écrites. Les boîtes portent les mêmes noms qu'en EW4 (`bodyBox`, `hitBox`, `rangeBox`).

## Refaire l'extraction

Il faut Java (pour ffdec).

```bash
pnpm ew3 flash:xml        # une fois : SWF → XML (recrée flash/*.xml)
pnpm ew3 flash:export     # une fois : scripts, sons et classes (flash/export/)
pnpm ew3 atlas            # assets/units/
pnpm ew3 atlas --hd       # assets-hd/units/ : × 2, images agrandies par IA (Real-ESRGAN)
node flash-toolkit/tools/preview-units.mjs games/ew3    # apercu-unites.png
```
