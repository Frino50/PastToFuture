# EW5 — version fidèle

Remake fidèle d'Epic War 5 (mêmes niveaux, mêmes règles, même interface), optimisé : rendu WebGL2 en un seul appel de dessin, animations lissées à la fréquence de l'écran.

> Les assets de `public/assets/` sont extraits du jeu original (© Rudy Sudarto). Ils sont réservés à un usage personnel et ne doivent pas être publiés.

## Lancer

À la racine du projet :

```bash
pnpm install
```

```bash
pnpm ew5:dev
```

Ouvre ensuite http://localhost:5173.

## Jouer

Règles de l'original : **le héros est ta base**. S'il meurt, la bataille est perdue ; tue le **boss** du niveau pour gagner. Tes unités réapparaissent toutes seules (délai `wait_spawn`) jusqu'à leur population maximale. Le mana monte de 1 par seconde (100 au maximum) et sert aux sorts de l'unité sélectionnée.

| Commande | Effet |
|---|---|
| Clic sur le portrait, `1` | Sélectionne le héros (affiche ses sorts) |
| Clic sur une unité, `2` à `7` | Sélectionne un groupe (clic : sélection multiple possible ; touche : ce groupe seul) |
| `C` / `V` | Tous les groupes / tous les groupes et le héros |
| Clic sur le terrain, `Espace` | Les groupes sélectionnés y vont et tiennent la position, ou le sort y est lancé (repère `cursor_mc`, barré dans le brouillard) |
| Clic sur un sort puis sur le terrain | Lance le sort (coût en mana) |
| ► / ◄, `X` / `Z` | Tout le monde en avant / en arrière |
| ►► / ◄◄, `N` / `B` | La sélection en avant / en arrière |
| `S` | Le héros recule |
| `Échap` | Annule la sélection |
| MENU, `P` | Menu d'origine : Reprendre, Quitter, accélérateur ×4 |
| `M` | Accélérateur ×4 |
| Bandes aux bords, flèches, `Q`/`D`, glisser | Défilement de la vue |
| `F3` | Statistiques de performance |

### Déroulement (écrans d'origine)

Écran titre (`cover_mc`) → choix du héros (`cover_hero_select_mc` : un emplacement de sauvegarde par héros, « Progress X % », Effacer) → prologue du héros pour une nouvelle partie (`prologue_hero1..3_mc`, une page par `stop()` de la timeline) → carte du monde (`worldmap_mc`) → zone (`worldmap_area1..4_mc`) → confirmation (titre, description, objectif) → bataille → animation Victoire ou Défaite (`clear_mc` / `defeat_mc`) → résultats (`battle_result_mc` : expérience, bonus, unité débloquée, objet) → retour à la carte.

Les déblocages suivent le code d'origine : zones 2, 3 et 4 après les niveaux 3, 6 et 9 ; chaque niveau après le précédent ; Extras après les 12 niveaux ; Épreuves après les 8 Extras. La sauvegarde (`src/game/save.ts`, calquée sur `DataManager`) est gardée dans le navigateur, une par héros comme `EW5_SAVE_01..03`. Chaque héros démarre avec sa première compétence et ses deux unités.

### Formation

`worldmap_formation_mc` (bouton Formation de la carte et des zones), avec les règles de `WorldMapFormation*.as` :

- **Unités** : le héros, 6 emplacements équipés et 3 pages d'unités débloquées. Équiper, retirer ; le symbole « learn » signale une unité qui a assez d'expérience pour une compétence.
- **Compétences** : 3 lignes de 3, chacune débloquée après la précédente, pour un coût de rang × 15 exp. Les sorts appris apparaissent en bataille.
- **Objets** : 3 pages ; un objet par unité, avec l'écart de PV, d'attaque et de population affiché avant de l'équiper.
- **Stats en bataille** (`totalStats`, d'après `CharTotalStat`) : PV, attaque, population, vitesse, résistances, élément, réduction de dégâts, régénération et dégâts aux bâtiments tiennent compte des compétences et de l'objet. Les unités du joueur ont leur propre type (clé `+nom`), distinct de celui des ennemis du même nom.

### Succès, options, crédits

- **Succès** (`worldmap_achievement_mc`) : les 10 de `DataManager.achievementUpdate`, vérifiés à chaque retour sur la carte et à la fermeture de la formation (un seul par vérification, comme l'original), avec leurs récompenses : objets (Portable Mjolnir, Phoenix Badge, Omega Seal, Artlogic's Badge) et unités (Black Dragon, Lord of Hell, White Tiger, Golem, Iron Fortress, Inferno). Le total d'ennemis tués est gardé pour « The Doombringer ».
- **Options** (`worldmap_option_mc`) : volume de la musique et des effets (4 crans), sang, barres de vie.
- **Crédits** (`worldmap_credit_mc`).

**Fatalité** (`setHitState`, `bodyBreakPart`) : un coup mortel peut détruire l'unité sur-le-champ, avec la probabilité « fatalité du coup − résistance », en une gerbe de sang et 3 morceaux du corps qui s'envolent en tournant (15 unités en ont, 45 morceaux extraits). Désactivé avec l'option sang, comme l'original.

En bataille, les **barres de vie** (`player_hbar_mc` / `enemy_hbar_mc`) sont dessinées au-dessus de chaque unité dans le même appel de dessin, et le **sang** suit `EffectManager` : giclée à chaque coup (rouge, violet ou noir selon l'unité) et flaque au sol qui reste quelques secondes (400 au plus à la fois).

Les **chiffres de dégâts** suivent `DamageText` : « -42 » à chaque coup, brûlure et poison en orange et violet, soins « +120 » en vert, et les états (BURN, POISON, FREEZE, STUN, RAGE, SHIELD, REGEN) dans leurs couleurs, avec la police du jeu (xscale) et un contour noir. Ils montent, retombent et disparaissent en 20 images. Pour rester rapides avec des centaines de coups par seconde, les glyphes sont dessinés une fois au chargement dans une planche rangée dans l'atlas : chaque lettre est une instance du même appel de dessin que les unités.

L'interface reproduit aussi les **masques** Flash (portraits et icônes ronds) avec `mask-image`.

**Météo** (`BackgroundMgr.weatherUpdate`, variante du décor de chaque niveau) : neige (Extra 4), pluie (niveaux 3 et 10, épreuve 5) et pluie de sang (épreuve 4), avec les particules d'origine dessinées dans le même appel de dessin. La quantité suit la largeur visible (l'original couvre un écran de 700 px).

**Aides et fin** : aide de la toute première bataille (`ingame_help_mc`, 5 parties, jeu en pause), popup sur la carte après la première victoire, **cinématique de fin du héros** à la première victoire au niveau 12 (`ending_hero1..3_mc`, avec son thème), puis la note de fin sur la carte (`worldmap_ending_note_mc`), dans l'ordre de `help_battle`.

**Brouillard de guerre** (`fog_of_war_mc`) : bande noire à droite qui avance de 10 px par image pour rester environ 240 px devant ton unité la plus avancée ; il cache les ennemis au-delà, et on ne peut ni donner d'ordre ni lancer de sort dedans (repère barré). Les niveaux 10 et 12 et les épreuves 3 et 5 le lèvent entièrement, comme l'original.

**Vue** : bandes de défilement aux bords gauche et droit (`scrollmap`, défilement qui accélère comme l'original, aussi avec les flèches ou A/D). Pas de zoom : le cadrage est celui de l'écran d'origine, mis à l'échelle de la fenêtre. Pas d'écran de chargement entre les écrans : la carte reste affichée pendant le chargement du niveau. « Continue » sur l'écran titre ne fait rien, comme dans l'original. Les liens vers des sites externes (publicités, autres jeux, réseaux sociaux) sont masqués.

### Sons

Les 65 sons et musiques joués par l'original (`public/assets/sfx/`, `flash-toolkit/runtime/audio`) : sons des scripts d'unités (ceux placés dans le bloc « si le coup touche » ne jouent que s'il touche, les autres à chaque attaque), cri de mort des héros et boss, atterrissage selon la taille, des projectiles, magies et sorts, musique propre à chaque niveau (bataille, boss, héroïque), carte du monde, victoire et défaite. Le volume suit les 4 crans de l'original, et un limiteur évite qu'un même son se superpose des dizaines de fois.


### Combat à distance et sorts

- **Projectiles** (`castArrow`) : flèche, javelot, pierre, bombes (normale, feu, glace, foudre), avec la physique d'origine (frottement 0,98, gravité 0,3 ou 2) et les tirs visés des tours.
- **Magies d'unités** (`castMagic`) : feu, glace, foudre, poison, ténèbres, posées sur la cible et frappant aux images d'origine.
- **Sorts du joueur** : les 27 de `SpellMgr` (Premiers soins, Soins 1 à 5, Rage, Bouclier, Régénération, Pluie de flèches, Feu 1 à 3, Glace 1 et 2, Foudre, Poison, Tornade, Météores 1 et 2, tours, mur, autel).
- **États** : brûlure et poison (dégâts réguliers), gel et foudre (paralysie de 5 s), rage (attaque ×1,5), bouclier (dégâts ÷2), régénération, avec les teintes d'origine.

## Assets

Le jeu lit uniquement `public/assets` (unités, décors, interface, sons, données), produit à partir du jeu Flash d'origine par [flash-toolkit](../../../flash-toolkit/README.md) (extraction faite une fois pour toutes : ces fichiers sont définitifs, voir le [README d'EW5](../README.md)). Environ 22 Mo au total.

### Chargement par niveau

Chaque symbole a sa planche (`public/assets/units/<symbole>_<n>.avif`, en colonnes de 512 px) et ses animations (`<symbole>.json`). Au lancement d'un niveau, `requiredAssets` (`src/game/stage.ts`) liste ce qu'il faut : héros, formation, ennemis placés, réserves des portails et des vagues, leurs projectiles et magies, les sorts équipés, les bâtiments des sorts de construction, et le décor. Seules ces planches sont téléchargées, puis rangées (méthode « skyline ») dans des pages de 2048² du tableau de textures. Le rendu reste en un seul appel de dessin. Les titans sont rastérisés à 0,75 et les effets de sorts à 0,5.

| Niveau | Mémoire de texture |
|---|---|
| 1 (forêt) | 2 pages, environ 42 Mo |
| 7 (lave) | 3 pages, environ 63 Mo |
| 12 (Baal, Golem) | 6 pages, environ 126 Mo |

## Interface d'origine

Les écrans Flash exportés (`public/assets/ui/`) sont rejoués dans le DOM par le moteur commun (`flash-toolkit/runtime/flash`), et le jeu les pilote par les mêmes noms que le code d'origine, par exemple `hud.get('unit1.total').text = '7/8'` ou `hud.get('hero.life.bar').scaleX = 0.5`. Les boutons Flash gèrent leurs états repos, survol et appui, ainsi que leur zone de clic. Comme dans Flash, les clips placés dans un écran jouent leur animation tout seuls, en boucle (par exemple les reflets de PLAY au survol, l'alerte `danger` de la bataille), jusqu'à un `stop()` de leur timeline ou un `gotoAndStop` du code. Les `stop()` des scripts de timeline sont repris (`gotoAndPlay` s'y arrête), et `width` / `height` sont calculés sur les données Flash.

## Données du jeu

Stats, niveaux, vagues et carte du monde viennent de `public/assets/data/game.json`, extrait du code ActionScript d'origine (voir le [README d'EW5](../README.md)).

## Architecture

Le moteur générique (rendu WebGL2, chargement des planches, audio, écrans Flash) est dans [flash-toolkit/runtime](../../../flash-toolkit/README.md#moteur-commun-runtime), partagé avec la version HD et les futurs jeux. Ce dossier contient ce qui est propre à EW5 :

| Fichier | Rôle |
|---|---|
| `src/game/world.ts` | Simulation en « structure de tableaux », IA de l'original (poste, portée de vue 100 px, décision toutes les 12 images), coups de zone, résistances, étourdissement, recul, critiques. |
| `src/game/stage.ts` | Un niveau à partir des données : héros = base, boss = victoire, unités placées, portails, vagues, mana, réapparition des groupes. |
| `src/game/effects.ts` | Projectiles, magies, sorts et impacts : définitions reprises de `Ammo/*.as`, `Spell/*.as`, `SpellMgr.as`, physique et zones de frappe image par image. |
| `src/game/gameData.ts` | Chargement de `game.json` et construction des types d'unités (stats, coups image par image). |
| `src/game/drawWorld.ts` | État → instances GPU (interpolation des positions et des matrices), décor en parallaxe. |
| `src/game/game.ts` | Boucle (simulation à 30 Hz, rendu à la fréquence de l'écran), caméra, commandes du joueur, interface `battle_mc`, résolution dynamique. |
| `src/ui/screens.ts` | Enchaînement des écrans d'origine : titre, héros, prologue, carte, zones, formation, compétences, objets, boîtes de dialogue. |
| `src/ui/App.vue` | Démarrage (chargements, rendu, sauvegarde) et panneau de performance. |

### Pourquoi c'est rapide

- **Mémoire GPU** : 2 pages de 2048² pour 7 unités, 2 châteaux (et leurs ruines) et le décor, soit environ 42 Mo avec les mipmaps. Le 2048 est supporté par tous les GPU WebGL2.
- **GPU** : un seul appel de dessin, quel que soit le nombre d'unités.
- **CPU** : aucune allocation dans la boucle. Le tri par profondeur n'est refait que quand une unité apparaît, et la recherche de cibles se fait sur des listes triées mises à jour de façon incrémentale.
- **Machines modestes** : la résolution dynamique descend jusqu'à 50 % si la fréquence d'images décroche, puis remonte.
- **Mesure** : avec ~3 000 unités en pleine bataille (test fait pendant le développement), une image complète (simulation, rendu, interface) prenait ~2,3 ms sur la machine de développement.

### Outils de développement (console du navigateur)

- `__battle`, `__cam`, `__renderer` : accès direct au jeu.
- `__launch(niveau)`, `__map()`, `__cover()`, `__formation()`, `__options()`, `__achievements()`, `__credits()` : ouvrir un écran ; `__save` : la sauvegarde ; `__hud`, `__fog`, `__screen()`, `__layer` : interface et brouillard.
- `__advance(secondes)` : fait avancer le jeu, même si l'onglet est en arrière-plan.
