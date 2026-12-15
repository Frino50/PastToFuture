# Epic War 2

Seules les **unités** d'Epic War 2 sont extraites, avec `flash-toolkit`, dans le même format que celles d'EW3, d'EW4 et d'EW5. Il n'y a pas de version jouable.

> Le contenu du jeu d'origine appartient à ses auteurs : usage personnel uniquement, jamais publié.

| Fichier | Contenu |
|---|---|
| `game.config.mjs` | Configuration : SWF, liste des unités, noms des boîtes |
| `flash/Epic_War_2.swf` | Le jeu d'origine |
| `flash/export/` | Scripts ActionScript, sons et table des symboles (`pnpm ew2 flash:export`) |
| `assets/units/` | Les 34 unités : `<unité>.json` (animations) + `<unité>_<n>.png` (planches) |
| `apercu-unites.png` | Aperçu : chaque unité en `move`, `attack`, `hit` et `dead` |

## Les unités

- **Humains** : squire, archer, crossbowman, knight, paladin, cleric, wizard
- **Elfes** : fighter, hunter, assasin, protector, healer, dryad, phantom_archer
- **Orcs** : goblin, fighter, archer, beast_rider, ogre, troll, totem
- **Spéciaux** : angel, black_dragon, red_dragon, bomberman, devil, dwarf, hobbit
- **Titans et boss** : titan_human, titan_elf, titan_orc, boss_lord_frog, boss_balrog, boss_the_end

Contrairement à EW3 et EW4, EW2 n'a pas d'animation de repos : l'unité marche en place (`move`). Les animations sont `move`, `attack_1`, `hit_stun`, `hit_freeze`, `hit_shock`, `fly`, `recover` et `dead` (les titans et boss n'en ont qu'une partie). Les classes de chaque unité sont dans `flash/export/scripts/FZGame/EpicWar2/Character/` (`UnitElfFighter.as`…) : les images où l'unité frappe ou tire y sont écrites.

## Refaire l'extraction

Il faut Java (pour ffdec).

```bash
pnpm ew2 flash:xml        # une fois : SWF → XML (recrée flash/*.xml)
pnpm ew2 flash:export     # une fois : scripts, sons et classes (flash/export/)
pnpm ew2 atlas            # assets/units/
pnpm ew2 atlas --hd       # assets-hd/units/ : × 2, images agrandies par IA (Real-ESRGAN)
node flash-toolkit/tools/preview-units.mjs games/ew2    # apercu-unites.png
```
