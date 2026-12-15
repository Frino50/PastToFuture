// Ajoute des unités à la version Rust d'Epic War 5 à partir de planches déjà extraites
// (par exemple celles d'Epic War 4 : games/ew4/assets/units), en une seule commande.
//
//   node flash-toolkit/tools/add-unit.mjs <spec.json> [--dry] [--portraits]
//     --dry         montre ce qui serait fait, sans rien écrire
//     --portraits   refait aussi les portraits déjà générés (par défaut : gardés)
//
// Pour chaque unité de la spec, l'outil :
//   1. convertit ses planches PNG en textures .ktx2 (BC7) → public/assets/sprites/units/, copie
//      leur JSON (sans les boîtes inutiles), les range dans sprites/index.json et garde une
//      copie AVIF dans art/textures/sprites/units/ ;
//   2. ajoute son entrée dans `units` et `kinds` de public/assets/data/game.json : statistiques,
//      compétences et attaque reprises d'une unité d'EW5 (`like`), avec les images de l'attaque,
//      des sons et des tirs recalées sur les animations de la nouvelle planche ;
//   3. fait ses portraits et médaillons (image de repos sur un fond sombre : provisoires,
//      à remplacer par un dessin dans art/portraits/unites/<file>.png) ;
//   4. l'ajoute au Rust : crates/app/src/menu_data.rs (fichiers de portraits, réserve de la
//      formation) et save.rs (niveau qui la débloque).
// Relancer l'outil sur une unité déjà ajoutée la met à jour (sprites, statistiques, attaque) ;
// le Rust n'est jamais modifié deux fois pour la même unité.
//
// Spec (voir games/ew4/units-to-add.json) :
//   { "from": "games/ew4",                 // dossier du jeu : assets[-hd]/units/<symbole>.json
//     "units": [{
//       "symbol": "centaur_mc",            // symbole extrait
//       "as": "centaur_mc",                // nom dans le jeu (défaut : symbol) ; changer s'il existe déjà
//       "id": 72, "key": "centaur",        // numéro de l'unité, nom_id (clé de `kinds`)
//       "name": "Centaur", "file": "centaur",   // nom affiché, nom des portraits
//       "desc": "Haven unit",
//       "like": "centaurion",              // unité d'EW5 dont on reprend statistiques et compétences
//       "likeKind": "elf",                 // unité d'EW5 dont on reprend l'attaque (défaut : like)
//       "stats": { "health": 200 },        // changements de statistiques
//       "attack": { "at": 0.45,            // moment du coup dans l'animation (0..1), sinon proportionnel
//                   "merge": { "targets": 3 } }, // ajouté à chaque coup / tir (fusion en profondeur)
//       "unlock": { "stage": 4 }           // niveau à finir pour la débloquer
//     }] }
import fs from 'node:fs';
import os from 'node:os';
import crypto from 'node:crypto';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import sharp from 'sharp';
import { eraseShadows, eraseBySignature, shadowSignature, shadowWorldRect, eraseInWorldRect, eraseSpecks, clearRegionRims, addShadowParts } from './solid-shadows.mjs';

const ROOT = path.resolve(import.meta.dirname, '..', '..');
const args = process.argv.slice(2);
const DRY = args.includes('--dry');
const FORCE_PORTRAITS = args.includes('--portraits');
const specFile = args.find((a) => !a.startsWith('--'));
if (!specFile) {
  console.error('Usage : node flash-toolkit/tools/add-unit.mjs <spec.json> [--dry] [--portraits]');
  process.exit(1);
}
const spec = JSON.parse(fs.readFileSync(path.resolve(specFile), 'utf8'));
const P = (...p) => path.join(ROOT, ...p);
const log = (...m) => console.log(...m);

// ───────────────────────── fichiers (la fin de ligne d'origine est gardée)
const readText = (f) => fs.readFileSync(f, 'utf8');
const crlf = (t) => t.includes('\r\n');
const writeText = (f, t) => { if (!DRY) fs.writeFileSync(f, t); };
/** modifie un fichier texte ligne à ligne en \n puis le remet dans sa fin de ligne */
function editText(file, fn) {
  const raw = readText(file), eol = crlf(raw) ? '\r\n' : '\n';
  const out = fn(raw.split('\r\n').join('\n'));
  if (out !== undefined) writeText(file, out.split('\n').join(eol));
}

// ───────────────────────── game.json : blocs insérés dans le texte (le fichier mélange tableaux sur une
// ligne et sur plusieurs : le réécrire en entier ferait un énorme bruit dans git)
const prim = (v) => v === null || typeof v !== 'object';
function fmt(v, ind = '') {
  if (prim(v)) return JSON.stringify(v);
  const n = ind + '  ';
  if (Array.isArray(v)) {
    if (v.every(prim)) return '[' + v.map((x) => JSON.stringify(x)).join(',') + ']';
    return '[\n' + v.map((x) => n + fmt(x, n)).join(',\n') + '\n' + ind + ']';
  }
  const ks = Object.keys(v);
  if (!ks.length) return '{}';
  return '{\n' + ks.map((k) => `${n}${JSON.stringify(k)}: ${fmt(v[k], n)}`).join(',\n') + '\n' + ind + '}';
}
const GAME_JSON = P('public/assets/data/game.json');
const gameRaw = readText(GAME_JSON);
const gameEol = crlf(gameRaw) ? '\r\n' : '\n';
const game = JSON.parse(gameRaw);
const pendingUnits = new Map(), pendingKinds = new Map(), pendingAmmo = new Map();

// ───────────────────────── outils
const clone = (o) => JSON.parse(JSON.stringify(o));
function deepMerge(a, b) {
  for (const [k, v] of Object.entries(b)) {
    if (v && typeof v === 'object' && !Array.isArray(v) && a[k] && typeof a[k] === 'object') deepMerge(a[k], v);
    else a[k] = v;
  }
  return a;
}
const spritesDir = P('public/assets/sprites/units'), projectilesDir = P('public/assets/sprites/projectiles');
const spriteJson = (sym) => JSON.parse(readText(path.join(spritesDir, `${sym}.json`)));
const ANIMS = ['standby', 'move', 'attack', 'hit', 'hit_stun', 'hit_freeze', 'hit_shock', 'fly', 'recover', 'dead'];

/** Recale une image d'animation de la planche du modèle sur celle de la nouvelle planche : même
 * animation, même position relative. */
function frameMapper(tpl, neu) {
  return (f) => {
    for (const n of ANIMS) {
      const t = tpl.anims[n], m = neu.anims[n];
      if (t && m && f >= t.start && f < t.start + t.length) {
        return Math.round(m.start + ((f - t.start) * m.length) / t.length);
      }
    }
    return f;
  };
}
/** Applique `fn` à chaque liste d'images d'un kind (coups, tirs, magie, sons). */
function mapFrames(kind, fn) {
  for (const h of kind.hits ?? []) h.frames = h.frames.map(fn);
  for (const s of kind.shots ?? []) s.frames = s.frames.map(fn);
  for (const s of kind.sounds ?? []) s.frames = s.frames.map(fn);
  if (kind.magic) kind.magic = kind.magic.map(fn);
}
function shiftAttackFrames(kind, delta, range) {
  const inRange = (f) => f >= range.start && f < range.start + range.length;
  mapFrames(kind, (f) => (inRange(f) ? f + delta : f));
}
function firstAttackFrame(kind) {
  return kind.hits?.[0]?.frames?.[0] ?? kind.shots?.[0]?.frames?.[0] ?? kind.magic?.[0];
}

// ───────────────────────── textures (BC7) : une seule passe par dossier
const exe = P('target', 'release', process.platform === 'win32' ? 'ew5-textures.exe' : 'ew5-textures');
function toKtx2(srcDir, dstDir) {
  if (DRY) return;
  fs.mkdirSync(dstDir, { recursive: true });
  const cmd = fs.existsSync(exe) ? [exe, [srcDir, dstDir]] : ['cargo', ['run', '--release', '-p', 'ew5-textures', '--', srcDir, dstDir]];
  const r = spawnSync(cmd[0], cmd[1], { cwd: ROOT, stdio: 'inherit' });
  if (r.status !== 0) throw new Error('ew5-textures a échoué');
}
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'add-unit-'));
const tmpProj = path.join(tmp, 'projectiles');
fs.mkdirSync(tmpProj, { recursive: true });
const tmpSprites = path.join(tmp, 'sprites'), tmpPortraits = path.join(tmp, 'portraits'), tmpMedallions = path.join(tmp, 'medallions');
for (const d of [tmpSprites, tmpPortraits, tmpMedallions]) fs.mkdirSync(d, { recursive: true });

// ───────────────────────── portraits : image de repos de la planche, sur un fond sombre
async function renderFrame(j, sheets, frame) {
  const first = j.frameStart[frame], count = j.frameCount[frame];
  const STRIDE = 15;
  const parts = [];
  let ds = 0, n = 0;
  for (let k = first; k < first + count; k++) {
    const p = k * STRIDE, g = (o) => j.inst[p + o];
    const [sh, rx, ry, rw, rh] = j.regions[g(0)];
    const [a, b, c, d, tx, ty] = [g(1), g(2), g(3), g(4), g(5), g(6)];
    if (Math.abs(a) > 1e-3) { ds += rw / Math.abs(a); n++; }
    parts.push({ sh, rx, ry, rw, rh, a, b, c, d, tx, ty });
  }
  ds = n ? ds / n : 1; // pixels de la planche par unité du monde
  const placed = [];
  let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
  for (const q of parts) {
    const m = [[(ds * q.a) / q.rw, (ds * q.c) / q.rh], [(ds * q.b) / q.rw, (ds * q.d) / q.rh]];
    const corners = [[0, 0], [q.rw, 0], [0, q.rh], [q.rw, q.rh]].map(([u, v]) => [m[0][0] * u + m[0][1] * v, m[1][0] * u + m[1][1] * v]);
    const minX = Math.min(...corners.map((e) => e[0])), minY = Math.min(...corners.map((e) => e[1]));
    const maxX = Math.max(...corners.map((e) => e[0])), maxY = Math.max(...corners.map((e) => e[1]));
    const left = Math.round(ds * q.tx + minX), top = Math.round(ds * q.ty + minY);
    x0 = Math.min(x0, left); y0 = Math.min(y0, top);
    x1 = Math.max(x1, left + Math.ceil(maxX - minX)); y1 = Math.max(y1, top + Math.ceil(maxY - minY));
    placed.push({ q, m, left, top });
  }
  const W = Math.max(1, x1 - x0), H = Math.max(1, y1 - y0);
  const layers = [];
  for (const { q, m, left, top } of placed) {
    let img = sharp(sheets[q.sh]).extract({ left: Math.round(q.rx), top: Math.round(q.ry), width: Math.round(q.rw), height: Math.round(q.rh) });
    img = img.ensureAlpha().affine(m, { background: { r: 0, g: 0, b: 0, alpha: 0 }, interpolator: 'bicubic' });
    layers.push({ input: await img.png().toBuffer(), left: left - x0, top: top - y0 });
  }
  const png = await sharp({ create: { width: W, height: H, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite(layers).png().toBuffer();
  return { png, width: W, height: H };
}
const BG = (w, h) => Buffer.from(
  `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a3f4c"/><stop offset="1" stop-color="#15171d"/></linearGradient></defs><rect width="${w}" height="${h}" fill="url(#g)"/></svg>`);
async function makePortraits(file, sprite) {
  const { png, width, height } = sprite;
  const trimmed = await sharp(png).trim().toBuffer({ resolveWithObject: true });
  const { width: tw, height: th } = trimmed.info;
  // grand portrait 2:3, unité calée en bas, au plus 86 % de la largeur et 80 % de la hauteur
  const PW = 1024, PH = 1536, s = Math.min((PW * 0.86) / tw, (PH * 0.8) / th);
  const w = Math.round(tw * s), h = Math.round(th * s);
  const unit = await sharp(trimmed.data).resize(w, h, { kernel: 'lanczos3' }).toBuffer();
  const portrait = await sharp(BG(PW, PH)).composite([{ input: unit, left: Math.round((PW - w) / 2), top: PH - h - Math.round(PH * 0.08) }]).png().toBuffer();
  // médaillon carré de 680 px : le haut et le centre de l'unité
  const side = Math.round(Math.max(tw, th) * 1.1), MS = 680;
  const flat = await sharp(BG(side, side)).composite([{ input: trimmed.data, left: Math.round((side - tw) / 2), top: Math.max(0, Math.round((side - th) / 2)) }]).png().toBuffer();
  const sq = await sharp(flat).resize(MS, MS).png().toBuffer(); // le redimensionnement se fait avant la composition : deux étapes
  void width; void height;
  return { portrait, medallion: sq };
}

/** Insère (ou remplace) les blocs d'unités et de sortes d'unités dans le texte de game.json. */
function patchGame() {
  let t = gameRaw.split(gameEol).join('\n');
  for (const [id, e] of pendingUnits) {
    // une unité commence par « { » puis « "id": N » : on la retrouve à son numéro
    const from = t.indexOf('\n  "units": '), to = t.indexOf('\n  "items": ');
    const body = t.slice(from, to), mark = `\n    {\n      "id": ${id},\n`;
    const start = body.indexOf(mark);
    if (start >= 0) {
      const end = body.indexOf('\n    }', start + 1) + '\n    }'.length;
      t = t.slice(0, from) + body.slice(0, start + 1) + '    ' + fmt(e, '    ') + body.slice(end) + t.slice(to);
    } else {
      const close = body.lastIndexOf('\n  ]');
      t = t.slice(0, from) + body.slice(0, close) + ',\n    ' + fmt(e, '    ') + body.slice(close) + t.slice(to);
    }
  }
  for (const [k, v] of pendingKinds) {
    const from = t.indexOf('\n  "kinds": '), to = t.indexOf('\n  "ammo": ');
    const body = t.slice(from, to), mark = `\n    "${k}": {`;
    const start = body.indexOf(mark);
    const text = `    "${k}": ${fmt(v, '    ')}`;
    if (start >= 0) {
      const end = body.indexOf('\n    }', start + 1) + '\n    }'.length;
      t = t.slice(0, from) + body.slice(0, start + 1) + text + body.slice(end) + t.slice(to);
    } else {
      const close = body.lastIndexOf('\n  }');
      t = t.slice(0, from) + body.slice(0, close) + ',\n' + text + body.slice(close) + t.slice(to);
    }
  }
  for (const [k, v] of pendingAmmo) {
    const from = t.indexOf('\n  "ammo": '), to = t.indexOf('\n  "magic": ');
    const body = t.slice(from, to), mark = `\n    "${k}": {`;
    const start = body.indexOf(mark);
    const text = `    "${k}": ${fmt(v, '    ')}`;
    if (start >= 0) {
      const end = body.indexOf('\n    }', start + 1) + '\n    }'.length;
      t = t.slice(0, from) + body.slice(0, start + 1) + text + body.slice(end) + t.slice(to);
    } else {
      const close = body.lastIndexOf('\n  }');
      t = t.slice(0, from) + body.slice(0, close) + ',\n' + text + body.slice(close) + t.slice(to);
    }
  }
  JSON.parse(t); // doit rester un JSON valide
  return t.split('\n').join(gameEol);
}

// ───────────────────────── les unités
const report = [];
const rust = { files: [], roster: [], unlocks: [] };
const index = JSON.parse(readText(P('public/assets/sprites/index.json')));
for (const u of spec.units) {
  const sym = u.symbol, as = u.as ?? sym, key = u.key, id = u.id;
  const isProj = !!u.projectile; // un projectile : ses planches seulement, et sa fiche `ammo` dans game.json
  const outDir = isProj ? projectilesDir : spritesDir, tmpOut = isProj ? tmpProj : tmpSprites;
  const fromDir = P(spec.from);
  // Planches d'origine (assets/), nettoyées de leurs ombres peintes (nettes à cette résolution), PUIS
  // agrandies × 2 par Real-ESRGAN : agrandies d'abord, les ombres sortent grises, crénelées et quasi
  // opaques, et on ne peut plus les retirer proprement. (spec : "hdFromFaithful": false pour prendre
  // les planches déjà agrandies d'assets-hd/.)
  const faithDir = path.join(fromDir, 'assets', 'units'), hdDir = path.join(fromDir, 'assets-hd', 'units');
  const useFaithful = !isProj && spec.hdFromFaithful !== false && fs.existsSync(path.join(faithDir, `${sym}.json`));
  const srcDir = useFaithful ? faithDir : fs.existsSync(path.join(hdDir, `${sym}.json`)) ? hdDir : faithDir;
  if (!fs.existsSync(path.join(srcDir, `${sym}.json`))) throw new Error(`${sym} : planche introuvable dans ${srcDir}`);
  const src = JSON.parse(readText(path.join(srcDir, `${sym}.json`)));
  log(`\n== ${u.name} (${id}, ${key}) ← ${path.relative(ROOT, srcDir)}/${sym}`);

  // 1. sprites
  // planches (PNG). Chez EW4 l'ombre est peinte dans le bitmap du personnage (grise ou translucide) ;
  // chez EW5 c'est une pièce à part, la même ellipse noire pour toutes les unités, derrière le
  // personnage. On efface donc l'ombre peinte et on pose la pièce d'ombre d'EW5 à sa place
  // (spec : "shadows": false pour garder l'ombre d'origine).
  const sheetImgs = [], found = [], raws = [];
  const keepShadows = spec.shadows === false || u.shadows === false || isProj;
  for (let n = 0; n < src.sheets.length; n++) {
    const png = path.join(srcDir, src.sheets[n].file);
    if (keepShadows) { sheetImgs.push(fs.readFileSync(png)); continue; }
    raws.push(await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true }));
  }
  let sig = null;
  if (!keepShadows) {
    // passe 1 : la signature (couleur et opacité) de l'ombre de l'unité, mesurée sans rien effacer ;
    // "shadow": {r,g,b,a} dans la spec la remplace quand la mesure est mauvaise
    raws.forEach((r, n) => found.push(...eraseShadows(r.data, r.info.width, r.info.height, src.regions, n, false, useFaithful ? 30 : 120)));
    sig = u.shadow ?? shadowSignature(found);
    log(sig ? `   ombre peinte : rgb ${sig.r},${sig.g},${sig.b}, opacité ${sig.a}/255` : '   ombre peinte : aucune repérée');
    // passe 2 : l'ombre peinte est au même endroit par rapport aux pieds sur toutes les images (« rect »,
    // dans le repère de l'unité) : on y efface, sur chaque image, les pixels sombres et translucides
    // de sa couleur, jamais un pixel opaque ; puis les taches de cette signature encore repérables
    const rect = u.shadowRect ? { global: u.shadowRect, byAnim: {} } : sig ? shadowWorldRect(src, found) : null;
    let erased = 0;
    if (sig) raws.forEach((r, n) => { erased += eraseBySignature(r.data, r.info.width, r.info.height, src.regions, n, sig, useFaithful ? 20 : 80); });
    if (sig && rect) {
      const g = rect.global;
      log(`   zone de l'ombre peinte : x ${g.x0.toFixed(0)}..${g.x1.toFixed(0)}, y ${g.y0.toFixed(0)}..${g.y1.toFixed(0)} (+ ${Object.keys(rect.byAnim).length} animation(s) mesurée(s) à part)`);
      raws.forEach((r, n) => { erased += eraseInWorldRect(r.data, r.info.width, r.info.height, src, n, rect, sig); });
    }
    if (sig) raws.forEach((r, n) => { erased += eraseSpecks(r.data, r.info.width, r.info.height, src.regions, n, useFaithful ? 16 : 60, sig); });
    log(`   ombres peintes effacées : ${erased} (taches, pixels et petits restes)`);
    for (const r of raws) sheetImgs.push(await sharp(r.data, { raw: { width: r.info.width, height: r.info.height, channels: 4 } }).png().toBuffer());
  }
  if (useFaithful) {
    // agrandissement × 2 des planches propres (Real-ESRGAN, gardé en cache : même planche, même résultat)
    const hdCache = path.join(fromDir, '.cache', 'hd-clean'), hdPending = [];
    fs.mkdirSync(hdCache, { recursive: true });
    for (let n = 0; n < sheetImgs.length; n++) {
      const hash = crypto.createHash('sha1').update(sheetImgs[n]).digest('hex').slice(0, 10);
      const cached = path.join(hdCache, `${as}_${n}_${hash}.png`);
      if (!DRY && !fs.existsSync(cached)) {
        const tmpIn = `${cached}.in.png`;
        fs.writeFileSync(tmpIn, sheetImgs[n]);
        process.env.FLASH_GAME ??= fromDir; // esrgan.mjs lit le jeu traité dans cette variable (voir context.mjs)
        const { upscale } = await import('./esrgan.mjs');
        await upscale(tmpIn, cached, 2);
        fs.rmSync(tmpIn);
        log(`   planche ${n} agrandie × 2`);
      }
      if (!DRY) sheetImgs[n] = fs.readFileSync(cached);
      hdPending.push(n);
      src.sheets[n] = { ...src.sheets[n], width: src.sheets[n].width * 2, height: src.sheets[n].height * 2 };
    }
    src.regions = src.regions.map((r) => [r[0], r[1] * 2, r[2] * 2, r[3] * 2, r[4] * 2]);
    // le pourtour de chaque pièce : une ligne fine, presque transparente, déborde de l'agrandissement
    if (!DRY) for (const n of hdPending) {
      const { data, info } = await sharp(sheetImgs[n]).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      clearRegionRims(data, info.width, info.height, src.regions, n);
      sheetImgs[n] = await sharp(data, { raw: { width: info.width, height: info.height, channels: 4 } }).png().toBuffer();
    }
  }
  const out = JSON.parse(JSON.stringify(src));
  delete out.boxRange;
  if (sig) {
    // la pièce d'ombre d'EW5 : le bitmap de celle du Little Hobbit (154 × 28), sa taille la plus nette
    const hobbit = spriteJson('hobbit_mc');
    const sr = hobbit.regions.find((r) => Math.round(r[3]) === 154 && Math.round(r[4]) === 28);
    if (!sr) throw new Error("pièce d'ombre introuvable dans hobbit_mc");
    const shadowPng = await sharp(P('art/textures/sprites/units', `${hobbit.sheets[sr[0]].file.replace('.ktx2', '.avif')}`))
      .extract({ left: Math.round(sr[1]), top: Math.round(sr[2]), width: 154, height: 28 }).png().toBuffer();
    const idx = sheetImgs.length;
    const st = addShadowParts(out, idx, 154, 28, 'shadow');
    sheetImgs.push(shadowPng);
    log(`   ombres : pièce d'EW5 de ${st.w.toFixed(0)} × ${st.h.toFixed(0)} posée sur ${st.framesWith} image(s) sur ${st.framesTotal}`);
  }
  out.sheets = out.sheets.map((s, n) => ({ file: `${as}_${n}.ktx2`, width: s.width, height: s.height }));
  if (u.anims) out.anims = { ...out.anims, ...u.anims }; // ex. une boucle de vol pour un projectile
  if (!DRY) sheetImgs.forEach((buf, n) => fs.writeFileSync(path.join(tmpOut, `${as}_${n}.png`), buf));
  writeText(path.join(outDir, `${as}.json`), JSON.stringify(out));
  index[as] = isProj ? 'projectiles' : 'units';
  if (!DRY) {
    fs.mkdirSync(P('art/textures/sprites/units'), { recursive: true });
    for (let n = 0; n < sheetImgs.length; n++) {
      await sharp(sheetImgs[n]).avif({ quality: 80, effort: 4 }).toFile(P('art/textures/sprites/units', `${as}_${n}.avif`));
    }
  }
  log(`   sprites : ${src.sheets.length} planche(s), ${src.regions.length} régions`);
  if (u.spritesOnly) { log('   (planches seulement : statistiques et attaque inchangées)'); report.push(`${sym} (planches)`); continue; }
  if (isProj) {
    pendingAmmo.set(u.projectile.key, { ...clone(u.projectile.def), symbol: as });
    log(`   projectile : ${u.projectile.key} ajouté à ammo`);
    report.push(`${u.projectile.key} (projectile)`);
    continue;
  }

  // 2. game.json : statistiques (`like`) et attaque (`likeKind`)
  const likeUnit = game.units.find((x) => x.name_id === u.like);
  if (!likeUnit) throw new Error(`${key} : unité modèle « ${u.like} » introuvable dans game.json`);
  const entry = deepMerge({ ...clone(likeUnit), id, name_id: key, name_str: u.name, desc: u.desc ?? likeUnit.desc }, u.stats ?? {});
  pendingUnits.set(id, entry);

  const tplKind = clone(game.kinds[u.likeKind ?? u.like]);
  if (!tplKind) throw new Error(`${key} : attaque modèle « ${u.likeKind ?? u.like} » introuvable dans kinds`);
  const tplJson = spriteJson(tplKind.symbol);
  const kind = tplKind;
  kind.symbol = as;
  mapFrames(kind, frameMapper(tplJson, src));
  const atk = u.attack ?? {};
  const range = src.anims.attack;
  if (atk.at !== undefined && range) {
    const want = range.start + Math.round(atk.at * range.length), have = firstAttackFrame(kind);
    if (have !== undefined) shiftAttackFrames(kind, want - have, range);
  }
  for (const list of [kind.hits, kind.shots]) for (const x of list ?? []) deepMerge(x, atk.merge ?? {});
  if (u.kind) { // attaque décrite à la main (tirs, soins…) : remplace celle du modèle
    for (const k of Object.keys(kind)) if (k !== 'symbol') delete kind[k];
    Object.assign(kind, clone(u.kind));
  }
  pendingKinds.set(key, kind);
  const f0 = firstAttackFrame(kind);
  log(`   attaque : modèle ${u.likeKind ?? u.like}, 1er coup à l'image ${f0} (attaque ${range?.start}–${range ? range.start + range.length - 1 : '?'})`);

  // 3. portraits
  const file = u.file ?? key;
  const art = P('art/portraits/unites', `${file}.png`);
  if (!fs.existsSync(art) || FORCE_PORTRAITS) {
    if (!DRY) {
      const sheets = sheetImgs;
      const frame = src.anims.standby?.start ?? 0;
      const { portrait, medallion } = await makePortraits(file, await renderFrame(src, sheets, frame));
      fs.writeFileSync(art, portrait);
      fs.writeFileSync(path.join(tmpPortraits, `${file}.png`), portrait);
      fs.writeFileSync(path.join(tmpMedallions, `${file}.png`), medallion);
    }
    log(`   portraits : générés (provisoires) → art/portraits/unites/${file}.png`);
  } else {
    if (!DRY) {
      fs.copyFileSync(art, path.join(tmpPortraits, `${file}.png`));
      const m = await sharp(art).metadata();
      const side = Math.round(Math.min(m.width, m.height * 0.6));
      await sharp(art).extract({ left: Math.round((m.width - side) / 2), top: Math.round(m.height * 0.08), width: side, height: side }).resize(680, 680).png().toFile(path.join(tmpMedallions, `${file}.png`));
    }
    log(`   portraits : art/portraits/unites/${file}.png existe déjà, repris`);
  }
  rust.files.push([id, file]);
  rust.roster.push(id);
  if (u.unlock?.stage) rust.unlocks.push([id, u.unlock.stage]);
  report.push(`${u.name} (${id})`);
}

// ───────────────────────── écriture
writeText(P('public/assets/sprites/index.json'), JSON.stringify(index));
writeText(GAME_JSON, patchGame());
toKtx2(tmpSprites, spritesDir);
toKtx2(tmpProj, projectilesDir);
toKtx2(tmpPortraits, P('public/assets/ui/portraits'));
toKtx2(tmpMedallions, P('public/assets/ui/medallions'));
fs.rmSync(tmp, { recursive: true, force: true });

// ───────────────────────── Rust
editText(P('crates/app/src/menu_data.rs'), (t) => {
  let s = t;
  const added = [];
  for (const [id, file] of rust.files) {
    if (new RegExp(`\\(${id}, "`).test(s.slice(s.indexOf('const UNIT_FILES'), s.indexOf('pub const ROSTER')))) continue;
    s = s.replace(/(const UNIT_FILES: \[\(i64, &str\); )(\d+)(\] = \[\n[\s\S]*?\n)(\];)/, (_, a, n, body, end) => `${a}${+n + 1}${body}    (${id}, "${file}"),\n${end}`);
    added.push(id);
  }
  const rosterBlock = s.slice(s.indexOf('pub const ROSTER:'), s.indexOf('pub const ROSTER_PAGES'));
  for (const id of rust.roster) {
    if (new RegExp(`[\\s,\\[]${id}[,\\s\\]]`).test(rosterBlock)) continue;
    s = s.replace(/(pub const ROSTER: \[i64; )(\d+)(\] = \[\n[\s\S]*?)(,?\n\];)/, (_, a, n, body, end) => `${a}${+n + 1}${body.trimEnd().endsWith(',') ? body : body + ','} ${id}${end.startsWith(',') ? end : ',' + end}`);
  }
  return s;
});
editText(P('crates/app/src/save.rs'), (t) => {
  let s = t;
  for (const [id, stage] of rust.unlocks) {
    if (new RegExp(`unlock\\(self, ${id}\\)`).test(s)) continue;
    s = s.replace('        let all = |v: &[i64]|', `        if self.stage_value(${stage}) > 0 {\n            unlock(self, ${id});\n        }\n        let all = |v: &[i64]|`);
  }
  return s;
});

log(`\n${DRY ? '(essai à blanc, rien n\'est écrit) ' : ''}${report.length} unité(s) : ${report.join(', ')}`);
if (!DRY) log('Reste à faire : cargo check, puis lancer le jeu (pnpm ew5-rust:dev) ; les portraits générés sont provisoires.');
