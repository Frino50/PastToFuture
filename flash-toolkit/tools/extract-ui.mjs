// Exporte des écrans d'interface du jeu original (ex. battle_mc, worldmap_mc) tels quels :
//   - l'arbre des clips : pour chaque sprite et chaque image, les enfants (profondeur,
//     caractère, nom d'instance, matrice, couleur) — le jeu les pilote par leur nom ;
//   - les formes et textes fixes en SVG (nets à toutes les tailles) ;
//   - les champs de texte dynamiques (police, taille, couleur, alignement, texte initial) ;
//   - les polices embarquées en WOFF.
// Sortie : public/assets/ui/ (ui.json + svg/ + fonts/).
// Usage : cli.mjs <jeu> ui   (écrans de config.ui.screens ; ou les symboles donnés en argument)
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';
import { minifySvg } from './svg.mjs';
import { ASSETS, CACHE as CACHE_ROOT, EXPORT, config, ffdecExport, loadModel, loadSymbols } from './context.mjs';

const OUT = path.join(ASSETS, 'ui');
const CACHE = path.join(CACHE_ROOT, 'ui');
const args = process.argv.slice(2);
const roots = args.length ? args : config.ui?.screens ?? [];
if (!roots.length) { console.error('Aucun écran : config.ui.screens est vide, ou donne les symboles en argument.'); process.exit(1); }

const symbols = loadSymbols({ stripDocument: true });
/** Scripts des classes du document principal (export/scripts/<Document>_fla/) */
const SCRIPTS = path.join(EXPORT, 'scripts');
const docDirs = fs.existsSync(SCRIPTS) ? fs.readdirSync(SCRIPTS).filter((d) => d.endsWith('_fla')).map((d) => path.join(SCRIPTS, d)) : [];
// Images où le script de la timeline appelle stop() (addFrameScript(n, this.frameN) → frameN() { stop(); })
const classOf = Object.fromEntries(Object.entries(symbols).map(([n, id]) => [id, n]));
function frameStops(id) {
  const name = classOf[id];
  if (!name) return undefined;
  const file = [SCRIPTS, ...docDirs].map((d) => path.join(d, `${name}.as`)).find((p) => fs.existsSync(p));
  if (!file) return undefined;
  const src = fs.readFileSync(file, 'utf8');
  const stops = [];
  for (const m of src.matchAll(/function (frame(\d+))\(\)[^{]*\{([^}]*)\}/g)) {
    if (/\bstop\(\)/.test(m[3])) stops.push(Number(m[2]));
  }
  return stops.length ? stops.sort((a, b) => a - b) : undefined;
}
const model = await loadModel();
const r3 = (v) => Math.round(v * 1000) / 1000;

// --- 1. Parcours : sprites atteignables et leurs listes d'affichage -------------------
const sprites = {};
const leaves = { shape: new Set(), static: new Set(), text: new Set() };
function visitButton(id) {
  if (sprites[id]) return;
  const recs = model.buttons[id];
  const frame = (state) => recs.filter((r) => r[state]).sort((a, b) => a.dp - b.dp).map((r) => {
    const o = { d: r.dp, c: r.ch };
    const m = r.m;
    if (m && (m.a !== 1 || m.b || m.c || m.d !== 1 || m.tx || m.ty)) o.m = [r3(m.a), r3(m.b), r3(m.c), r3(m.d), r3(m.tx), r3(m.ty)];
    const c = r.cx;
    if (c && (c.rm !== 1 || c.gm !== 1 || c.bm !== 1 || c.am !== 1 || c.ra || c.ga || c.ba || c.aa)) o.cx = [c.rm, c.gm, c.bm, c.am, c.ra, c.ga, c.ba, c.aa].map(r3);
    return o;
  });
  sprites[id] = { frames: [frame('up'), frame('over'), frame('down'), frame('hit')], labels: { _up: 1, _over: 2, _down: 3, _hit: 4 }, button: true };
  for (const r of recs) addChild(r.ch);
}
function addChild(c) {
  if (model.sprites[c]) visit(c);
  else if (model.buttons[c]) visitButton(c);
  else if (model.shapes[c]) leaves.shape.add(c);
  else if (model.statics[c]) leaves.static.add(c);
  else if (model.texts[c]) leaves.text.add(c);
}
function visit(id) {
  if (sprites[id] || !model.sprites[id]) return;
  const sp = model.sprites[id];
  const frames = [];
  const labels = {};
  let list = new Map();
  const snapshot = () => [...list.entries()].sort((a, b) => a[0] - b[0]).map(([d, v]) => {
    const o = { d, c: v.ch };
    if (v.nm) o.n = v.nm;
    const m = v.m;
    if (m && (m.a !== 1 || m.b || m.c || m.d !== 1 || m.tx || m.ty)) o.m = [r3(m.a), r3(m.b), r3(m.c), r3(m.d), r3(m.tx), r3(m.ty)];
    const c = v.cx;
    if (c && (c.rm !== 1 || c.gm !== 1 || c.bm !== 1 || c.am !== 1 || c.ra || c.ga || c.ba || c.aa)) o.cx = [c.rm, c.gm, c.bm, c.am, c.ra, c.ga, c.ba, c.aa].map(r3);
    if (v.clip) o.mask = v.clip;
    return o;
  });
  for (const t of sp.tags) {
    if (t.t === 'FrameLabel') labels[t.label] = frames.length + 1;
    else if (t.t === 'ShowFrame') frames.push(snapshot());
    else if (t.t.startsWith('RemoveObject')) list.delete(t.dp);
    else if (t.t.startsWith('PlaceObject')) {
      const prev = list.get(t.dp);
      if (!t.mv || !prev) list.set(t.dp, { ch: t.ch, m: t.m, cx: t.cx, nm: t.nm, clip: t.clip });
      else list.set(t.dp, { ...prev, ...(t.ch !== undefined ? { ch: t.ch } : {}), ...(t.m ? { m: t.m } : {}), ...(t.cx ? { cx: t.cx } : {}), ...(t.nm ? { nm: t.nm } : {}) });
    }
  }
  // images identiques consécutives : on ne garde qu'une référence (gain de taille)
  const json = frames.map((f) => JSON.stringify(f));
  sprites[id] = { frames: frames.map((f, i) => (i > 0 && json[i] === json[i - 1] ? null : f)), labels, stops: frameStops(id) };
  for (const f of frames) for (const o of f) addChild(o.c);
}
for (const name of roots) {
  if (!symbols[name]) throw new Error(`Symbole inconnu : ${name}`);
  visit(symbols[name]);
}

// --- 2. Formes et textes fixes en SVG (cache) -----------------------------------------
fs.mkdirSync(path.join(OUT, 'svg'), { recursive: true });
fs.mkdirSync(CACHE, { recursive: true });
async function exportSvg(kind, ids) {
  const missing = [...ids].filter((id) => !fs.existsSync(path.join(CACHE, `${id}.svg`)));
  for (let i = 0; i < missing.length; i += 400) {
    const chunk = missing.slice(i, i + 400);
    const tmp = path.join(CACHE, 'tmp');
    fs.rmSync(tmp, { recursive: true, force: true });
    ffdecExport(kind, `${kind}:svg`, chunk, tmp);
    const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]));
    for (const f of walk(tmp)) {
      const id = /^(\d+)/.exec(path.basename(f))?.[1];
      if (id && f.endsWith('.svg')) fs.copyFileSync(f, path.join(CACHE, `${id}.svg`));
    }
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  for (const id of ids) {
    const src = path.join(CACHE, `${id}.svg`);
    if (!fs.existsSync(src)) continue;
    // viewBox : l'image se redimensionne proprement (net quel que soit le zoom)
    let svg = fs.readFileSync(src, 'utf8');
    const w = /width="([\d.]+)px"/.exec(svg)?.[1], h = /height="([\d.]+)px"/.exec(svg)?.[1];
    if (w && h && !svg.includes('viewBox')) svg = svg.replace('<svg ', `<svg viewBox="0 0 ${w} ${h}" `);
    if (kind === 'shape' && svg.includes('<image ')) {
      const imgs = !maskShapes.has(id) && pureBitmaps(svg);
      if (imgs) {
        // forme = images rectangulaires seulement : un fichier WebP par bitmap, partagé
        for (const im of imgs) await bitmapFile(im.bmp, im.data);
        bitmaps[id] = imgs.map((im) => [im.bmp, r3(im.x), r3(im.y), r3(im.w), r3(im.h)]);
        continue;
      }
      svg = await reencodeSvg(svg);
    }
    fs.writeFileSync(path.join(OUT, 'svg', `${id}.svg`), minifySvg(svg));
  }
}

// --- 2 bis. Images des formes ----------------------------------------------------------
// ffdec intègre chaque bitmap en PNG base64 dans le SVG de chaque forme qui l'utilise :
// lourd (+33 %) et dupliqué. Les formes faites seulement d'images rectangulaires sont
// remplacées par des fichiers img/<bitmap>.avif partagés ; les autres gardent leur SVG,
// avec des images recompressées en AVIF.
/** Images d'interface en AVIF (le plus léger) ; qualité 80 : textes et bords nets des boutons. */
const AVIF = { quality: 80, effort: 4 };
const bitmaps = {};
const maskShapes = new Set();
for (const sp of Object.values(sprites)) for (const fr of sp.frames) for (const o of fr ?? []) if (o.mask) maskShapes.add(o.c);
fs.rmSync(path.join(OUT, 'img'), { recursive: true, force: true });
fs.mkdirSync(path.join(OUT, 'img'), { recursive: true });
const written = new Set();
async function bitmapFile(bmp, data) {
  if (written.has(bmp)) return;
  written.add(bmp);
  await sharp(Buffer.from(data, 'base64')).avif(AVIF).toFile(path.join(OUT, 'img', `${bmp}.avif`));
}
const reencoded = new Map();
async function reencodeSvg(svg) {
  const parts = [];
  let last = 0;
  for (const m of svg.matchAll(/data:image\/png;base64,([A-Za-z0-9+/=]+)/gi)) {
    parts.push(svg.slice(last, m.index));
    let avif = reencoded.get(m[1]);
    if (!avif) { avif = (await sharp(Buffer.from(m[1], 'base64')).avif(AVIF).toBuffer()).toString('base64'); reencoded.set(m[1], avif); }
    parts.push(`data:image/avif;base64,${avif}`);
    last = m.index + m[0].length;
  }
  parts.push(svg.slice(last));
  return parts.join('');
}
const num = (v) => Number(v);
const attr = (tag, name) => new RegExp(`\\b${name}="([^"]*)"`).exec(tag)?.[1];
/**
 * Images d'une forme si elle n'est faite QUE de rectangles remplis par une image entière,
 * sans rotation ni répétition ; sinon null.
 */
function pureBitmaps(svg) {
  const patterns = new Map();
  for (const m of svg.matchAll(/<pattern ([^>]*)>\s*<image ([^>]*?)\/>\s*<\/pattern>/g)) {
    const tr = /matrix\(([^)]*)\)/.exec(attr(m[1], 'patternTransform') ?? 'matrix(1,0,0,1,0,0)')[1].split(',').map(num);
    const data = /base64,([A-Za-z0-9+/=]+)/.exec(m[2])?.[1];
    patterns.set(attr(m[1], 'id'), { tr, w: num(attr(m[2], 'width')), h: num(attr(m[2], 'height')), data });
  }
  const paths = [...svg.matchAll(/<path ([^>]*?)\/>/g)].map((m) => m[1]);
  if (!paths.length || paths.length !== patterns.size) return null;
  if (/<(text|use|image)\b(?![^<]*<\/pattern>)/.test(svg.replace(/<pattern[\s\S]*?<\/pattern>/g, ''))) return null;
  const out = [];
  for (const p of paths) {
    const pid = /url\(#([^)]+)\)/.exec(attr(p, 'style') ?? '')?.[1];
    const pat = patterns.get(pid);
    const bmp = attr(p, 'ffdec:fill-bitmapId');
    if (!pat || !bmp || !pat.data) return null;
    const [a, b, c, d, tx, ty] = pat.tr;
    if (Math.abs(b) > 1e-6 || Math.abs(c) > 1e-6 || a <= 0 || d <= 0) return null;
    const pts = (attr(p, 'd') ?? '').match(/-?[\d.]+/g)?.map(num) ?? [];
    if (pts.length !== 10) return null; // rectangle : 5 points
    const xs = pts.filter((_, k) => k % 2 === 0), ys = pts.filter((_, k) => k % 2 === 1);
    const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
    const near = (u, v) => Math.abs(u - v) < 0.6;
    if (!near(x0, tx) || !near(y0, ty) || !near(x1, tx + pat.w * a) || !near(y1, ty + pat.h * d)) return null;
    out.push({ bmp: Number(bmp), x: tx, y: ty, w: pat.w * a, h: pat.h * d, data: pat.data });
  }
  return out;
}

fs.rmSync(path.join(OUT, 'svg'), { recursive: true, force: true });
fs.mkdirSync(path.join(OUT, 'svg'), { recursive: true });
await exportSvg('shape', leaves.shape);
// Les textes fixes ne sont plus exportés en SVG (chaque fichier recopiait les contours de
// ses lettres) : ils sont décrits ligne par ligne et affichés avec leur police (voir plus bas).

// --- 3. Polices des champs de texte ---------------------------------------------------
const fontIds = new Set([
  ...[...leaves.text].map((id) => model.texts[id].fontId),
  ...[...leaves.static].flatMap((id) => (model.statics[id].records ?? []).map((r) => r.font)),
].filter((f) => f >= 0 && model.fonts[f]));
fs.mkdirSync(path.join(OUT, 'fonts'), { recursive: true });
const fonts = {};
{
  const missing = [...fontIds].filter((id) => !fs.readdirSync(CACHE).some((f) => f.startsWith(`font_${id}.`)));
  if (missing.length) {
    const tmp = path.join(CACHE, 'tmp');
    fs.rmSync(tmp, { recursive: true, force: true });
    ffdecExport('font', 'font:woff', missing, tmp);
    const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]));
    for (const f of walk(tmp)) {
      const id = /^(\d+)/.exec(path.basename(f))?.[1];
      if (id) fs.copyFileSync(f, path.join(CACHE, `font_${id}.woff`));
    }
    fs.rmSync(tmp, { recursive: true, force: true });
  }
  for (const id of fontIds) {
    const file = `font_${id}.woff`;
    if (!fs.existsSync(path.join(CACHE, file))) continue;
    fs.copyFileSync(path.join(CACHE, file), path.join(OUT, 'fonts', file));
    const f = model.fonts[id];
    fonts[id] = { family: `swf-${f.name.replace(/\\u0000|\u0000/g, '').replace(/\W+/g, '-')}-${id}`, file: `fonts/${file}`, bold: f.bold, italic: f.italic };
  }
}

// --- 4. Écriture ----------------------------------------------------------------------
const box = (b) => [r3(b.x0), r3(b.y0), r3(b.x1 - b.x0), r3(b.y1 - b.y0)];
const out = {
  symbols: Object.fromEntries(roots.map((n) => [n, symbols[n]])),
  sprites,
  shapes: Object.fromEntries([...leaves.shape].map((id) => [id, box(model.shapes[id].bounds)])),
  /** formes faites seulement d'images : [bitmap, x, y, largeur, hauteur] (repère de la forme) */
  bitmaps,
  /**
   * textes fixes (DefineText) : b = boîte, m = matrice du texte, r = lignes
   * { f: police, s: taille, c: couleur, a?: opacité, y: ligne de base, x: position de chaque lettre, t: texte }
   */
  statics: Object.fromEntries([...leaves.static].filter((id) => model.statics[id].bounds).map((id) => {
    const st = model.statics[id];
    const m = st.m && (st.m.a !== 1 || st.m.b || st.m.c || st.m.d !== 1 || st.m.tx || st.m.ty) ? [st.m.a, st.m.b, st.m.c, st.m.d, st.m.tx, st.m.ty].map(r3) : undefined;
    const r = (st.records ?? []).filter((rec) => rec.glyphs.length).map((rec) => {
      const codes = model.fonts[rec.font]?.codes ?? [];
      let x = rec.x;
      const xs = rec.glyphs.map(([, adv]) => { const at = r3(x); x += adv; return at; });
      const out = { f: rec.font, s: r3(rec.size), c: rec.color, y: r3(rec.y), x: xs, t: String.fromCharCode(...rec.glyphs.map(([g]) => codes[g] ?? 32)) };
      if (rec.alpha !== undefined) out.a = r3(rec.alpha);
      return out;
    });
    return [id, { b: box(st.bounds), ...(m ? { m } : {}), r }];
  })),
  texts: Object.fromEntries([...leaves.text].map((id) => {
    const t = model.texts[id];
    return [id, { b: box(t.bounds), font: t.fontId, size: t.size, color: t.color, align: t.align, html: t.html, text: t.text, multiline: t.multiline, wordWrap: t.wordWrap }];
  })),
  fonts,
};
fs.writeFileSync(path.join(OUT, 'ui.json'), JSON.stringify(out));
const kb = (fs.statSync(path.join(OUT, 'ui.json')).size / 1024).toFixed(0);
console.log(`Sprites : ${Object.keys(sprites).length} · formes : ${leaves.shape.size} · textes fixes : ${leaves.static.size} · champs : ${leaves.text.size} · polices : ${Object.keys(fonts).length} → ui.json ${kb} Ko`);
