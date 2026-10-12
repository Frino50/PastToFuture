// Mini-analyseur pour le code ActionScript 3 décompilé par JPEXS.
// Pas un vrai compilateur : juste assez pour lire des blocs, des instructions,
// des appels et des littéraux dans un code très régulier.

/** Contenu entre l'accolade ouvrante trouvée à partir de `from` et sa fermante. */
export function block(src, from) {
  const open = src.indexOf('{', from);
  if (open < 0) return null;
  let depth = 0;
  for (let i = open; i < src.length; i++) {
    const c = src[i];
    if (c === '"' || c === "'") { i = skipString(src, i); continue; }
    if (c === '{') depth++;
    else if (c === '}' && --depth === 0) return { body: src.slice(open + 1, i), end: i + 1 };
  }
  return null;
}

function skipString(src, i) {
  const q = src[i];
  for (i++; i < src.length; i++) {
    if (src[i] === '\\') i++;
    else if (src[i] === q) return i;
  }
  return i;
}

/** Corps d'une fonction par son nom. */
export function fnBody(src, name) {
  const re = new RegExp(`function ${name}\\s*\\(`);
  const m = re.exec(src);
  return m ? block(src, m.index)?.body ?? null : null;
}

/** Noms de toutes les fonctions d'un fichier. */
export function fnNames(src) {
  return [...src.matchAll(/function (\w+)\s*\(/g)].map((m) => m[1]);
}

/** Découpe au niveau 0 (hors parenthèses, accolades, crochets, chaînes). */
export function splitTop(str, sep) {
  const out = [];
  let depth = 0, cur = '';
  for (let i = 0; i < str.length; i++) {
    const c = str[i];
    if (c === '"' || c === "'") { const j = skipString(str, i); cur += str.slice(i, j + 1); i = j; continue; }
    if ('([{'.includes(c)) depth++;
    if (')]}'.includes(c)) depth--;
    if (c === sep && depth === 0) { out.push(cur); cur = ''; continue; }
    cur += c;
  }
  if (cur.trim()) out.push(cur);
  return out.map((s) => s.trim()).filter(Boolean);
}

/** Littéral AS3 → valeur JS (sinon : l'expression brute, préfixée par « = »). */
export function literal(s) {
  s = s.trim();
  if (/^-?\d+(\.\d+)?(e-?\d+)?$/i.test(s)) return Number(s);
  if (s === 'true') return true;
  if (s === 'false') return false;
  if (s === 'null') return null;
  const q = s[0];
  if ((q === '"' || q === "'") && s.at(-1) === q) {
    return s.slice(1, -1).replace(/\\n/g, '\n').replace(/\\(.)/g, '$1');
  }
  return '=' + s;
}

/** Instructions simples d'un bloc : appels « a.b.c(args) » et affectations « a.b = v ». */
export function statements(body) {
  const out = [];
  for (const st of splitTop(body.replace(/\btrace\([^;]*\);/g, ''), ';')) {
    let m = /^([\w.]+)\s*\(([\s\S]*)\)$/.exec(st);
    if (m) { out.push({ call: m[1].replace(/^this\./, ''), args: splitTop(m[2], ',').map(literal) }); continue; }
    m = /^([\w.]+)\s*=\s*([\s\S]+)$/.exec(st);
    if (m) out.push({ set: m[1].replace(/^this\./, ''), value: literal(m[2]) });
  }
  return out;
}

/**
 * Tables « switch(x) { case K: … break; } » : renvoie [{ key, body }].
 * `from` permet de cibler un switch précis.
 */
export function switchCases(src, from = 0) {
  const sw = src.indexOf('switch', from);
  if (sw < 0) return [];
  const b = block(src, sw);
  const out = [];
  const re = /case ([^:]+):/g;
  const marks = [...b.body.matchAll(re)].map((m) => ({ key: literal(m[1]), at: m.index + m[0].length, start: m.index }));
  marks.forEach((m, i) => {
    const end = i + 1 < marks.length ? marks[i + 1].start : b.body.length;
    out.push({ key: m.key, body: b.body.slice(m.at, end).replace(/\bbreak;\s*$/, '') });
  });
  return out;
}

/**
 * Classe de statistiques (CharBaseStat…) : chaque « case » devient un objet.
 * Les appels de fonctions privées (Status(…)) sont traduits en champs grâce à leur corps
 * (this.health = param2 → l'argument 2 va dans « health »).
 */
export function statTable(src) {
  const setters = {};
  for (const m of src.matchAll(/private function (\w+)\(([^)]*)\)[^{]*/g)) {
    const params = m[2].split(',').map((p) => p.trim().split(':')[0]).filter(Boolean);
    const body = block(src, m.index).body;
    const map = [];
    for (const s of statements(body)) {
      if (s.set && typeof s.value === 'string' && s.value.startsWith('=')) {
        const idx = params.indexOf(s.value.slice(1));
        if (idx >= 0) map[idx] = s.set;
      }
    }
    // valeurs par défaut des paramètres (param3:String = "medium")
    const defaults = m[2].split(',').map((p) => (p.includes('=') ? literal(p.split('=').slice(1).join('=')) : undefined));
    setters[m[1]] = { map, defaults };
  }
  const init = fnBody(src, 'init') ?? src;
  return switchCases(init).map(({ key, body }) => {
    const row = { id: key };
    for (const s of statements(body)) {
      if (s.set) row[s.set] = s.value;
      else if (setters[s.call]) {
        const { map, defaults } = setters[s.call];
        map.forEach((field, i) => { if (field) row[field] = s.args[i] !== undefined ? s.args[i] : defaults[i]; });
      }
    }
    return row;
  });
}
