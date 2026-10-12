// Compresse les images produites par l'extraction : planches d'unités et décors en AVIF
// (qualité 70) au lieu de PNG, environ 5 fois plus léger sans différence visible (vérifié
// à 3× d'agrandissement). Les JSON sont mis à jour (nom des fichiers) et les PNG supprimés.
// Usage : cli.mjs <jeu> compress   (à la fin de l'enchaînement « assets »)
//         cli.mjs <jeu> compress --hd   (assets de la version HD)
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';
import { ASSETS as FAITHFUL, HD_ASSETS } from './context.mjs';

const ASSETS = process.argv.includes('--hd') ? HD_ASSETS : FAITHFUL;

const AVIF = { quality: 70, effort: 4 };
let before = 0, after = 0;

async function toAvif(dir, file) {
  const src = path.join(dir, file);
  const dst = src.replace(/\.png$/i, '.avif');
  before += fs.statSync(src).size;
  await sharp(src).avif(AVIF).toFile(dst);
  after += fs.statSync(dst).size;
  fs.rmSync(src);
  return path.basename(dst);
}

// Unités, effets, décors animés : <symbole>.json → sheets[].file
const units = path.join(ASSETS, 'units');
for (const f of (fs.existsSync(units) ? fs.readdirSync(units) : []).filter((n) => n.endsWith('.json'))) {
  const jf = path.join(units, f);
  const j = JSON.parse(fs.readFileSync(jf, 'utf8'));
  let changed = false;
  for (const s of j.sheets ?? []) {
    if (!/\.png$/i.test(s.file) || !fs.existsSync(path.join(units, s.file))) continue;
    s.file = await toAvif(units, s.file);
    changed = true;
  }
  if (changed) fs.writeFileSync(jf, JSON.stringify(j));
}

// Décors : bg/<nom>.json → ground.file, back.file (une image peut servir à plusieurs décors)
const bg = path.join(ASSETS, 'bg');
const done = new Map();
for (const f of (fs.existsSync(bg) ? fs.readdirSync(bg) : []).filter((n) => n.endsWith('.json'))) {
  const jf = path.join(bg, f);
  const j = JSON.parse(fs.readFileSync(jf, 'utf8'));
  for (const part of [j.ground, j.back]) {
    if (!part || !/\.png$/i.test(part.file)) continue;
    if (!done.has(part.file)) done.set(part.file, fs.existsSync(path.join(bg, part.file)) ? await toAvif(bg, part.file) : part.file.replace(/\.png$/i, '.avif'));
    part.file = done.get(part.file);
  }
  fs.writeFileSync(jf, JSON.stringify(j));
}

// anciennes planches WebP remplacées par l'AVIF
for (const dir of [units, bg].filter((d) => fs.existsSync(d))) {
  for (const f of fs.readdirSync(dir)) if (f.endsWith('.webp') && fs.existsSync(path.join(dir, f.replace(/\.webp$/, '.avif')))) fs.rmSync(path.join(dir, f));
}

const mb = (n) => (n / 1048576).toFixed(1);
console.log(`AVIF : ${mb(before)} Mo → ${mb(after)} Mo`);
