# Maquettes de l'interface HD (Formation, Skills, Accessory)

Exportées du canevas de design. Écrans en 1920 × 824 (21:9).

## svg/ : dessins utilisables tels quels

| Fichier | Rôle | Adresse dans le code des écrans |
|---|---|---|
| `engrenage.svg` | Cadre denté des portraits, compétences, objets et décor | `/_blob/44237c146f53da5b76d7ff7b4b4c39f3` |
| `cadre-acier.svg` | Bordure des panneaux (`border-image`, tranche 40, largeur 22 px, `round`) | `/_blob/4da46dd088022d1c51105e57a9105947` |
| `equerre.svg` | Équerre de fer des coins (44 px, tournée de 90° par coin) | `/_blob/a22d10bc1fa3ae6915a6f43606617c36` |
| `tole.svg` | Fond des panneaux (`background: center / cover`) | `/_blob/f99874fa626271d1bb8080843a8df6c7` |
| `bouton-1.svg` à `bouton-4.svg` | Plaques parchemin des boutons (`background-size: 100% 100%`) | `/_blob/b647e685…`, `/_blob/401eeb4d…`, `/_blob/cac1403b…`, `/_blob/1094f53c…` |

Le fond général (`/_blob/10351da3…`) est `art/fonds/bois-21x9.png`, réduit en JPEG.

## ecrans/ : code source des trois écrans

Fichiers au format de l'éditeur du canevas : ils ne s'ouvrent pas seuls dans un navigateur.
Ils servent de référence pour recopier la mise en page, les tailles, les couleurs et les
animations (règles CSS dans le bloc `<helmet>`, données et états dans `renderVals()`).

- Les portraits sont des emplacements étiquetés, à remplacer par les vraies images.
- Les icônes de compétences et d'objets sont des SVG en ligne dans le code.
- Les états affichés (formation, compétences apprises, réserve d'objets) sont des exemples.
