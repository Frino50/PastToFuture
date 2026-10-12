// Affiche l'arbre d'un symbole du SWF (sprites, formes, étiquettes) : cli.mjs <jeu> explore <id|classe>
// Sans argument : liste les classes exportées (nom → id), point de départ pour écrire la config.
import { loadModel, loadSymbols } from './context.mjs';
const m = await loadModel();
console.log('frameRate', m.frameRate, 'sprites', Object.keys(m.sprites).length, 'shapes', Object.keys(m.shapes).length);
const symbols = loadSymbols({ stripDocument: true });
const arg = process.argv[2];
if (!arg) {
  for (const [name, id] of Object.entries(symbols).sort((a, b) => a[0].localeCompare(b[0]))) console.log(`${String(id).padStart(6)}  ${name}`);
  process.exit(0);
}
const root = /^\d+$/.test(arg) ? Number(arg) : symbols[arg];
const seen = new Set();
function show(id, ind) {
  const s = m.sprites[id];
  if (!s) { const sh = m.shapes[id]; console.log(ind + 'shape ' + id + (sh ? ' bmp=' + sh.bitmaps.join(',') + ' b=' + JSON.stringify(sh.bounds) : ' (autre)')); return; }
  const kids = [...new Set(s.tags.filter(t => t.ch !== undefined).map(t => t.ch))];
  const labels = s.tags.filter(t => t.label).map(t => t.label);
  console.log(ind + 'sprite ' + id + ' frames=' + s.frameCount + ' kids=' + kids.length + (labels.length ? ' labels=' + labels.join(',') : ''));
  if (seen.has(id)) return; seen.add(id);
  if (ind.length < 8) kids.forEach(k => show(k, ind + '  '));
}
show(root, '');
