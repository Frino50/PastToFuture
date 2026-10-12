# Tâche : un seul jeu de briques d'interface

Projet : Epic War 5 HD (games/ew5/hd, Vue 3 + TypeScript + Vite). Moteur commun dans flash-toolkit/runtime.
Lis d'abord games/ew5/hd/README.md, en particulier la section « Feuille de route ».

But : tous les écrans Vue construits à partir d'une petite liste de briques réutilisables, au lieu que
chaque écran assemble ses propres éléments. C'est une étape vers un portage Rust : il n'y aura alors
que ces briques à réécrire (wgpu ou egui), pas chaque écran.

## État actuel
- Briques déjà partielles dans src/ui/common/ : MenuPanel.vue (panneau d'acier), GearFrame.vue
  (engrenage), MenuScreen.vue, StatBoard.vue, MenuIcon.vue, menu.css (classes .ew-btn, .ew-b1 à .ew-b4,
  .ew-cw/.ew-ccw pour les engrenages qui tournent, .ew-screen), menuData.ts (chemins des images).
- Images d'habillage : public/assets/ui/frames/ (steel-border, steel-plate, gear, corner-bracket,
  button-1 à button-4, en SVG).
- Écrans à passer en revue : src/ui/cover, hero, map (WorldMapScreen, WorldMapBar, LevelDialog),
  formation (FormationScreen, SkillsScreen, AccessoryScreen), menus (Achievement, Options, Credits),
  battle (BattleBar, BattleMenu, ResultDialog, LoadingBar, BattleEndBanner), cutscene (CutsceneScreen).
- La plupart des écrans sont dessinés pour une scène de 1920 × 824 mise à l'échelle de la fenêtre :
  le calcul d'échelle (resize + ResizeObserver) est recopié dans plusieurs composants.

## À faire
1. Inventaire : relever dans chaque écran les éléments visuels répétés (panneau, bouton et ses
   variantes, cadre, coins, engrenages décoratifs, titre, barre de progression, fiche de stats,
   médaillon, scène mise à l'échelle…) et le code dupliqué (échelle de la scène, Échap pour fermer…).
2. Définir une liste courte de briques (une dizaine au plus), chacune un composant dans
   src/ui/common/ avec des props simples et documentées. Par exemple : Stage (scène 1920 × 824 à
   l'échelle), Panel, Button (variantes 1 à 4), Frame, Gear, Title, ProgressBar, Medallion. Un
   composable pour l'échelle et les touches si c'est plus simple.
3. Réécrire tous les écrans avec ces briques. Retirer le code et le CSS devenus inutiles.
4. Mettre à jour games/ew5/hd/README.md : un tableau des briques (nom, rôle, props), et retirer
   cette tâche de la Feuille de route. Supprimer ce fichier (tasks/ui-kit.md) une fois fini.

## Règles
- Le rendu doit rester IDENTIQUE : même look, mêmes tailles, mêmes animations. C'est un refactor,
  pas une refonte visuelle.
- Ne jamais régénérer ni retoucher d'image avec un outil (pas d'IA, pas de conversion) ; réutiliser
  les fichiers existants.
- Aucune fenêtre surgissante dans le jeu.
- Supprimer directement ce qui ne sert plus, sans copie de sauvegarde.
- Noms de fichiers et de composants lisibles, en anglais. Commentaires et README en français.
- Ne pas toucher à la version fidèle (games/ew5/faithful) ni au moteur flash-toolkit/runtime.
- Les assets (© Rudy Sudarto) sont pour un usage personnel : ne rien publier ni distribuer.

## Vérification
- `node_modules/.bin/vue-tsc --noEmit` dans games/ew5/hd et dans games/ew5/faithful : aucune erreur.
- Lancer le jeu (`pnpm ew5-hd:dev`, port 5174) et comparer chaque écran avant/après par captures à la
  même taille de fenêtre (1280 × 640 et 1920 × 824). Outils de la console pour ouvrir les écrans :
  __cover(), __map(), __area(1), __formation(), __options(), __achievements(), __credits(),
  __cutscene('prologue-1'), __launch(1).
- À la fin : la liste des briques créées et des écrans modifiés.
