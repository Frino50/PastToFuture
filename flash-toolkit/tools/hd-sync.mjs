// Base de la version HD : copie des assets de la version fidèle (mêmes données, mêmes sons,
// mêmes images), sur lesquels « hd » et « anim » ajoutent ensuite les versions HD. Les
// dossiers produits uniquement pour la version HD (ui/wide, ui/anim) sont vidés aussi : tout
// est régénéré par l'enchaînement « hd-assets ».
// Usage : cli.mjs <jeu> hd-sync   (après « assets »)
import fs from 'node:fs';
import { ASSETS, HD_ASSETS } from './context.mjs';

if (!fs.existsSync(ASSETS)) throw new Error(`Assets de la version fidèle absents (${ASSETS}) : lance d'abord « assets ».`);
fs.rmSync(HD_ASSETS, { recursive: true, force: true });
fs.cpSync(ASSETS, HD_ASSETS, { recursive: true });
console.log(`Version HD : base copiée depuis la version fidèle → ${HD_ASSETS}`);
