// Rejoue dans le DOM les écrans d'interface exportés par la commande « ui » de flash-toolkit.
// Chaque clip Flash devient un <div> positionné par sa matrice ; les formes et textes fixes
// sont des <img> SVG ; les champs de texte, des <div> avec la police d'origine.
// On pilote l'interface par les noms d'instance du jeu original :
//   ui.get('unit1.total').text = '8/8';  ui.get('hero.life.bar').scaleX = 0.5;
//   ui.get('unit1.icon').gotoAndStop(10); ui.get('spell1').visible = false;

type Mat = [number, number, number, number, number, number];
interface Placed { d: number; c: number; n?: string; m?: Mat; cx?: number[]; mask?: number }
interface UiJson {
  symbols: Record<string, number>;
  /** stops : images (1..n) où le script de la timeline appelle stop() */
  sprites: Record<string, { frames: (Placed[] | null)[]; labels: Record<string, number>; button?: boolean; stops?: number[] }>;
  shapes: Record<string, [number, number, number, number]>;
  /** formes faites seulement d'images (img/<image>.avif) : [image (numéro du bitmap, ou chemin nommé), x, y, w, h] */
  bitmaps?: Record<string, [number | string, number, number, number, number][]>;
  /**
   * textes fixes : boîte [x, y, l, h], matrice du texte, lignes (police, taille, couleur,
   * opacité, ligne de base, position de chaque lettre, texte)
   */
  statics: Record<string, { b: [number, number, number, number]; m?: Mat; r: { f: number; s: number; c: string; a?: number; y: number; x: number[]; t: string }[] }>;
  texts: Record<string, { b: [number, number, number, number]; font: number; size: number; color: string; align: string; html: boolean; text: string; multiline: boolean; wordWrap: boolean }>;
  fonts: Record<string, { family: string; file: string; bold: boolean; italic: boolean }>;
}

const IDENTITY: Mat = [1, 0, 0, 1, 0, 0];

/** Horloge commune des clips qui jouent leur animation (22 images/s comme le Flash). */
const playing = new Set<Clip>();
let ticking = false;
let lastTick = 0;
function tick(now: number) {
  const steps = Math.min(5, Math.floor((now - lastTick) / (1000 / 22)));
  if (steps > 0) {
    lastTick += steps * (1000 / 22);
    for (const c of [...playing]) c.advance(steps);
  }
  if (playing.size) requestAnimationFrame(tick); else ticking = false;
}

export class FlashUi {
  private constructor(private data: UiJson, private base: string) {}

  static async load(base = '/assets/ui'): Promise<FlashUi> {
    const data: UiJson = await (await fetch(`${base}/ui.json`)).json();
    // Polices embarquées du jeu
    await Promise.all(Object.values(data.fonts).map(async (f) => {
      try {
        const face = new FontFace(f.family, `url(${base}/${f.file})`);
        document.fonts.add(await face.load());
      } catch (e) {
        console.warn('Police non chargée', f.family, e);
      }
    }));
    return new FlashUi(data, base);
  }

  /** Crée une instance d'un symbole exporté (ex. « battle_mc »). */
  create(symbol: string): Clip {
    const id = this.data.symbols[symbol];
    if (id === undefined) throw new Error(`Symbole non exporté : ${symbol}`);
    return new Clip(this, id, IDENTITY);
  }

  /** Crée une instance d'un sprite par son numéro (ex. un élément répété plus souvent que dans l'original). */
  createSprite(id: number): Clip {
    if (!this.data.sprites[id]) throw new Error(`Sprite inconnu : ${id}`);
    return new Clip(this, id, IDENTITY);
  }

  /** @internal */ sprite(id: number) { return this.data.sprites[id]; }

  /**
   * @internal Masque Flash (clipDepth) : un conteneur à la taille de la forme du masque,
   * découpé par son SVG (mask-image), et un contenu décalé pour garder le repère du parent.
   * Renvoie [conteneur, contenu]. Les masques du jeu sont des formes sans rotation.
   */
  maskGroup(o: Placed, reuse?: [HTMLDivElement, HTMLDivElement]): [HTMLDivElement, HTMLDivElement] {
    const [outer, inner] = reuse ?? [document.createElement('div'), document.createElement('div')];
    if (!reuse) {
      outer.className = 'fl mask';
      inner.className = 'fl';
      outer.appendChild(inner);
    }
    const b = this.data.shapes[o.c] ?? this.data.statics[o.c]?.b ?? [0, 0, 0, 0];
    const m = o.m ?? IDENTITY;
    const x0 = m[0] * b[0] + m[4], y0 = m[3] * b[1] + m[5];
    const w = b[2] * m[0], h = b[3] * m[3];
    const key = `${o.c}:${x0}:${y0}:${w}:${h}`;
    if (outer.dataset.mask !== key) {
      outer.dataset.mask = key;
      Object.assign(outer.style, {
        width: `${w}px`, height: `${h}px`, transform: `translate(${x0}px, ${y0}px)`, overflow: 'hidden',
        maskSize: '100% 100%', webkitMaskSize: '100% 100%', maskRepeat: 'no-repeat', webkitMaskRepeat: 'no-repeat',
      });
      void this.maskUrl(o.c).then((url) => {
        if (outer.dataset.mask === key) Object.assign(outer.style, { maskImage: url, webkitMaskImage: url });
      });
      inner.style.transform = `translate(${-x0}px, ${-y0}px)`;
    }
    return [outer, inner];
  }

  private maskUrls = new Map<number, Promise<string>>();
  /**
   * Image de masque d'une forme. Flash n'utilise que la silhouette d'un masque : sa couleur
   * et sa transparence sont ignorées (ex. masque à 20 % d'opacité des cinématiques). Le SVG
   * est donc rendu opaque, et étirable librement (masque redimensionné sans garder ses
   * proportions).
   */
  private maskUrl(c: number) {
    let p = this.maskUrls.get(c);
    if (!p) {
      p = fetch(`${this.base}/svg/${c}.svg`).then((r) => r.text()).then((svg) => {
        svg = svg.replace(/(fill-opacity|stop-opacity|opacity)="[^"]*"/g, '$1="1"')
          .replace('<svg ', '<svg preserveAspectRatio="none" ');
        return `url("${URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }))}")`;
      });
      this.maskUrls.set(c, p);
    }
    return p;
  }

  /**
   * Texte fixe (DefineText) : un SVG intégré à la page, une ligne <text> par enregistrement,
   * chaque lettre à sa position d'origine, dans la police du jeu (chargée une seule fois).
   */
  private staticText(st: UiJson['statics'][string]): SVGSVGElement {
    const NS = 'http://www.w3.org/2000/svg';
    const [x, y, w, h] = st.b;
    const svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('width', String(w));
    svg.setAttribute('height', String(h));
    svg.setAttribute('viewBox', `${x} ${y} ${w} ${h}`);
    svg.style.cssText = `position:absolute;left:${x}px;top:${y}px;overflow:visible`;
    const g = document.createElementNS(NS, 'g');
    if (st.m) g.setAttribute('transform', `matrix(${st.m.join(' ')})`);
    for (const r of st.r) {
      const t = document.createElementNS(NS, 'text');
      t.setAttribute('x', r.x.join(' '));
      t.setAttribute('y', String(r.y));
      t.setAttribute('fill', r.c);
      if (r.a !== undefined) t.setAttribute('fill-opacity', String(r.a));
      t.style.cssText = `font-family:'${this.data.fonts[r.f]?.family ?? 'serif'}',serif;font-size:${r.s}px;font-weight:normal;white-space:pre`;
      t.textContent = r.t;
      g.appendChild(t);
    }
    svg.appendChild(g);
    return svg;
  }

  /** Famille CSS d'une police embarquée du jeu (déjà chargée), par identifiant Flash. */
  fontFamily(fontId: number): string | undefined { return this.data.fonts[fontId]?.family; }

  /**
   * Boîte englobante d'un sprite à une image donnée, dans son repère (calculée sur les
   * données, sans dépendre de la mise en page) : [x0, y0, x1, y1].
   */
  bounds(id: number, frame = 1, m: Mat = IDENTITY): [number, number, number, number] {
    const out: [number, number, number, number] = [Infinity, Infinity, -Infinity, -Infinity];
    const sp = this.data.sprites[id];
    let k = Math.min(frame, sp.frames.length) - 1;
    while (k > 0 && !sp.frames[k]) k--;
    for (const o of sp.frames[k] ?? []) {
      if (o.mask) continue;
      const om = o.m ?? IDENTITY;
      const mm: Mat = [
        m[0] * om[0] + m[2] * om[1], m[1] * om[0] + m[3] * om[1],
        m[0] * om[2] + m[2] * om[3], m[1] * om[2] + m[3] * om[3],
        m[0] * om[4] + m[2] * om[5] + m[4], m[1] * om[4] + m[3] * om[5] + m[5],
      ];
      let b: [number, number, number, number] | null = null;
      if (this.data.sprites[o.c]) {
        if (this.data.sprites[o.c].button) continue; // la zone de clic n'est pas dessinée
        b = this.bounds(o.c, 1, mm);
      } else {
        const r = this.data.shapes[o.c] ?? this.data.statics[o.c]?.b ?? this.data.texts[o.c]?.b;
        if (r) {
          b = [Infinity, Infinity, -Infinity, -Infinity];
          for (const [x, y] of [[r[0], r[1]], [r[0] + r[2], r[1]], [r[0], r[1] + r[3]], [r[0] + r[2], r[1] + r[3]]]) {
            const px = mm[0] * x + mm[2] * y + mm[4], py = mm[1] * x + mm[3] * y + mm[5];
            b = [Math.min(b[0], px), Math.min(b[1], py), Math.max(b[2], px), Math.max(b[3], py)];
          }
        }
      }
      if (b) { out[0] = Math.min(out[0], b[0]); out[1] = Math.min(out[1], b[1]); out[2] = Math.max(out[2], b[2]); out[3] = Math.max(out[3], b[3]); }
    }
    return out;
  }
  private preloaded = new Set<number>();
  /** images préchargées et décodées, gardées en mémoire */
  private preloadedImages: HTMLImageElement[] = [];
  /**
   * @internal Précharge toutes les images d'une animation (formes et bitmaps de toutes ses
   * images, clips imbriqués compris) : sans ça, chaque forme n'est téléchargée qu'à sa
   * première apparition et la première lecture saute des images.
   */
  preload(spriteId: number) {
    const walk = (id: number) => {
      if (this.preloaded.has(id)) return;
      this.preloaded.add(id);
      const urls: string[] = [];
      if (this.data.shapes[id]) urls.push(`${this.base}/svg/${id}.svg`);
      for (const [bmp] of this.data.bitmaps?.[id] ?? []) urls.push(`${this.base}/img/${bmp}.avif`);
      for (const url of urls) {
        const img = new Image();
        img.src = url;
        img.decode().catch(() => {});
        this.preloadedImages.push(img);
      }
      for (const fr of this.data.sprites[id]?.frames ?? []) for (const o of fr ?? []) walk(o.c);
    };
    walk(spriteId);
  }

  /** @internal */ build(o: Placed): Node_ {
    const node = this.buildNode(o);
    node.charId = o.c;
    node.depth = o.d;
    node.setColor(o.cx);
    return node;
  }

  private buildNode(o: Placed): Node_ {
    const m = o.m ?? IDENTITY;
    if (this.data.sprites[o.c]) return new Clip(this, o.c, m, o.n, true);
    const el = document.createElement('div');
    el.className = 'fl';
    const bmps = this.data.bitmaps?.[o.c];
    if (bmps) {
      for (const [bmp, x, y, w, h] of bmps) {
        const img = document.createElement('img');
        img.src = `${this.base}/img/${bmp}.avif`;
        img.draggable = false;
        img.style.cssText = `position:absolute;left:${x}px;top:${y}px;width:${w}px;height:${h}px`; // agrandissement lissé (les bitmaps font 700 px de large au plus)
        el.appendChild(img);
      }
      return new Leaf(el, m, o.n);
    }
    const st = this.data.statics[o.c];
    if (st) {
      el.appendChild(this.staticText(st));
      return new Leaf(el, m, o.n);
    }
    const shape = this.data.shapes[o.c];
    if (shape) {
      const img = document.createElement('img');
      img.src = `${this.base}/svg/${o.c}.svg`;
      img.draggable = false;
      img.style.cssText = `position:absolute;left:${shape[0]}px;top:${shape[1]}px;width:${shape[2]}px;height:${shape[3]}px`;
      el.appendChild(img);
      return new Leaf(el, m, o.n);
    }
    const t = this.data.texts[o.c];
    if (t) {
      const font = this.data.fonts[t.font];
      const span = document.createElement('div');
      span.style.cssText = [
        'position:absolute', `left:${t.b[0]}px`, `top:${t.b[1]}px`, `width:${t.b[2]}px`, `height:${t.b[3]}px`,
        `font-family:'${font?.family ?? 'sans-serif'}', sans-serif`, `font-size:${t.size}px`, `line-height:${t.size * 1.15}px`,
        `color:${t.color}`, `text-align:${t.align}`, `white-space:${t.multiline ? 'pre-line' : 'nowrap'}`,
        font?.bold || /<b>/.test(t.text) ? 'font-weight:bold' : '', 'overflow:visible', 'padding-top:2px',
      ].filter(Boolean).join(';');
      span.textContent = t.text.replace(/<[^>]+>/g, '');
      el.appendChild(span);
      return new TextNode(el, m, o.n, span);
    }
    return new Leaf(el, m, o.n); // caractère non exporté (bouton, son…) : vide
  }
}

abstract class Node_ {
  readonly el: HTMLDivElement;
  readonly name?: string;
  /** caractère Flash d'origine (un enfant nommé est gardé d'une image à l'autre s'il ne change pas) */
  charId = -1;
  protected m: Mat;
  private _sx = NaN;
  private _sy = NaN;
  private _x = NaN;
  private _y = NaN;

  constructor(el: HTMLDivElement, m: Mat, name?: string) {
    this.el = el;
    this.m = m;
    this.name = name;
    this.applyTransform();
  }

  protected applyTransform() {
    const [a, b, c, d, tx, ty] = this.m;
    const sx = Number.isNaN(this._sx) ? 1 : this._sx / Math.hypot(a, b) || 0;
    const sy = Number.isNaN(this._sy) ? 1 : this._sy / Math.hypot(c, d) || 0;
    const x = Number.isNaN(this._x) ? tx : this._x, y = Number.isNaN(this._y) ? ty : this._y;
    this.el.style.transform = `matrix(${a * sx},${b * sx},${c * sy},${d * sy},${x},${y})`;
  }

  /** @internal profondeur dans le parent (avec charId : identifie l'instance d'une image à l'autre) */
  depth = -1;
  private cxKey = '';

  /**
   * @internal transformation de couleur : on reproduit l'opacité (alpha × mult + add) et la
   * luminosité
   */
  setColor(cx?: number[]) {
    const key = cx ? cx.join(',') : '';
    if (key === this.cxKey) return;
    this.cxKey = key;
    let opacity = '', filter = '';
    if (cx) {
      const [rm, gm, bm, am, ra, ga, ba, aa] = cx;
      const alpha = Math.max(0, Math.min(1, am + aa / 255));
      if (alpha < 1) opacity = String(alpha);
      const bright = (rm + gm + bm) / 3 + (ra + ga + ba) / 3 / 255;
      if (Math.abs(bright - 1) > 0.02) filter = `brightness(${bright.toFixed(2)})`;
    }
    this.el.style.opacity = opacity;
    this.el.style.filter = filter;
  }

  /** @internal matrice de l'image courante du parent (un enfant gardé peut bouger) */
  setMatrix(m: Mat) {
    if (m.every((v, k) => v === this.m[k])) return;
    this.m = m;
    this.applyTransform();
  }

  get visible() { return this.el.style.display !== 'none'; }
  set visible(v: boolean) { this.el.style.display = v ? '' : 'none'; }
  set scaleX(v: number) { if (v !== this._sx) { this._sx = v; this.applyTransform(); } }
  set scaleY(v: number) { if (v !== this._sy) { this._sy = v; this.applyTransform(); } }
  get x() { return Number.isNaN(this._x) ? this.m[4] : this._x; }
  set x(v: number) { if (v !== this._x) { this._x = v; this.applyTransform(); } }
  get y() { return Number.isNaN(this._y) ? this.m[5] : this._y; }
  set y(v: number) { if (v !== this._y) { this._y = v; this.applyTransform(); } }
  set alpha(v: number) { this.el.style.opacity = String(v); }

  /** Rend l'élément cliquable (les autres laissent passer les clics vers le jeu). */
  onClick(fn: (e: MouseEvent) => void) {
    // la classe rend cliquables les descendants (sinon le conteneur, sans surface propre, ne reçoit rien)
    this.el.classList.add('clickable');
    this.el.style.cursor = 'pointer';
    // Appui puis relâchement sur le clip : un clip animé peut changer l'image sous la souris
    // entre les deux, et le navigateur n'envoie alors pas de « click ». Le click reste géré
    // (clavier, appels directs) sans déclencher deux fois.
    let armed = false, fired = false;
    this.el.addEventListener('pointerdown', (e) => { e.stopPropagation(); if (e.button === 0) armed = true; });
    this.el.addEventListener('pointerleave', () => { armed = false; });
    this.el.addEventListener('pointerup', (e) => {
      if (!armed) return;
      armed = false;
      fired = true;
      setTimeout(() => { fired = false; }, 0);
      e.stopPropagation();
      fn(e);
    });
    this.el.addEventListener('click', (e) => {
      e.stopPropagation();
      if (fired) { fired = false; return; }
      fn(e);
    });
    // Boutons Flash : images repos / survol / appui
    // (le clip lui-même, ou les boutons qu'il contient : un drapeau de la carte est un clip
    // dont le seul enfant est le bouton)
    const buttons = !(this instanceof Clip) ? [] : this.isButton ? [this]
      : this.childNodes.filter((c): c is Clip => c instanceof Clip && c.isButton);
    if (buttons.length) {
      const go = (n: number) => () => buttons.forEach((c) => c.gotoAndStop(n));
      this.el.addEventListener('pointerenter', go(2));
      this.el.addEventListener('pointerleave', go(1));
      this.el.addEventListener('pointerdown', go(3));
      this.el.addEventListener('pointerup', go(2));
    }
  }
}

class Leaf extends Node_ {}

class TextNode extends Node_ {
  private _text = '';
  constructor(el: HTMLDivElement, m: Mat, name: string | undefined, private span: HTMLDivElement) {
    super(el, m, name);
    this._text = span.textContent ?? '';
  }
  get text() { return this._text; }
  set text(v: string) { if (v !== this._text) { this._text = v; this.span.textContent = v; } }
}

export class Clip extends Node_ {
  private frame = 0;
  private children: Node_[] = [];
  private named = new Map<string, Node_>();

  /**
   * autoplay : clip placé dans un autre (et non créé par le code) ; comme dans Flash, il joue
   * sa timeline tout seul, en boucle, jusqu'à un stop() ou un gotoAndStop du code.
   */
  constructor(private ui: FlashUi, readonly spriteId: number, m: Mat, name?: string, autoplay = false) {
    super(Object.assign(document.createElement('div'), { className: 'fl' }), m, name);
    this.render(1);
    if (autoplay) this.autoplay();
  }

  /** Enfants de l'image courante, nommés ou non (charId : caractère Flash), pour les déplacer. */
  get childNodes(): readonly Node_[] { return this.children; }

  /** Lecture automatique depuis l'image 1 (sauf bouton, image unique ou stop() en image 1). */
  private autoplay() {
    const sp = this.ui.sprite(this.spriteId);
    if (sp.button || sp.frames.length < 2) return;
    this.ui.preload(this.spriteId);
    this.showFrame(1);
    if (sp.stops?.includes(1)) { this.stop(); return; }
    this.play({ loop: true, stops: true });
  }

  get totalFrames() { return this.ui.sprite(this.spriteId).frames.length; }
  /** width / height de Flash (image courante, sans les zones de clic) */
  get width() { const b = this.ui.bounds(this.spriteId, this.frame); return b[2] > b[0] ? b[2] - b[0] : 0; }
  get height() { const b = this.ui.bounds(this.spriteId, this.frame); return b[3] > b[1] ? b[3] - b[1] : 0; }
  get isButton() { return this.ui.sprite(this.spriteId).button === true; }
  get currentFrame() { return this.frame; }
  /** currentLabel : dernière étiquette à l'image courante ou avant */
  get currentLabel(): string | null {
    let best: string | null = null, at = 0;
    for (const [name, f] of Object.entries(this.ui.sprite(this.spriteId).labels)) if (f <= this.frame && f >= at) { best = name; at = f; }
    return best;
  }

  /** Affiche l'image n (1..totalFrames) ou l'étiquette donnée, et arrête la lecture (comme Flash). */
  gotoAndStop(frame: number | string) {
    this.stop();
    this.showFrame(frame);
  }

  private showFrame(frame: number | string) {
    const sp = this.ui.sprite(this.spriteId);
    const n = typeof frame === 'string' ? sp.labels[frame] ?? 1 : frame;
    if (n === this.frame) return;
    if (this.buttonLayers) {
      // Bouton : les états sont construits une fois, on les affiche / masque
      // (reconstruire le DOM pendant un clic ferait perdre l'événement au navigateur)
      this.buttonLayers.forEach((l, k) => { l.style.display = k === n - 1 ? '' : 'none'; });
      // les clips animés de l'état affiché repartent de leur image 1, les autres s'arrêtent
      this.buttonClips.forEach((cs, k) => cs.forEach((c) => (k === n - 1 ? c.autoplay() : c.stop())));
      this.frame = n;
      return;
    }
    this.render(Math.max(1, Math.min(sp.frames.length, n)));
  }

  private buttonLayers: HTMLDivElement[] | null = null;
  /** clips de chaque état du bouton (repos, survol, appui) */
  private buttonClips: Clip[][] = [];
  /** conteneurs des masques de l'image courante, par « profondeur:caractère » */
  private masks = new Map<string, [HTMLDivElement, HTMLDivElement]>();

  private renderButton() {
    const sp = this.ui.sprite(this.spriteId);
    // zone de clic (état « hit »), invisible, sous les images
    const hit = document.createElement('div');
    hit.className = 'fl hit';
    for (const o of sp.frames[3] ?? []) hit.appendChild(this.ui.build(o).el);
    this.el.appendChild(hit);
    this.buttonClips = [[], [], []];
    this.buttonLayers = [0, 1, 2].map((k) => {
      const layer = document.createElement('div');
      layer.className = 'fl';
      for (const o of sp.frames[k] ?? []) {
        const node = this.ui.build(o);
        if (node instanceof Clip) {
          this.buttonClips[k].push(node);
          if (k > 0) node.stop(); // état caché : à l'arrêt jusqu'à son affichage
        }
        layer.appendChild(node.el);
      }
      layer.style.display = k === 0 ? '' : 'none';
      this.el.appendChild(layer);
      return layer;
    });
    this.frame = 1;
  }

  private render(n: number) {
    const sp = this.ui.sprite(this.spriteId);
    if (sp.button) { this.renderButton(); return; }
    let k = n - 1;
    while (k > 0 && !sp.frames[k]) k--; // image identique à la précédente
    const list = sp.frames[k] ?? [];
    // Comme Flash, une instance qui reste à la même profondeur avec le même caractère est
    // gardée d'une image à l'autre (seules sa matrice et sa couleur changent). Le DOM n'est
    // donc pas reconstruit pendant une animation : sinon un clic sur un clip animé se perd
    // (l'élément appuyé n'existe plus au relâchement).
    const old = new Map<string, Node_>();
    for (const c of this.children) old.set(`${c.depth}:${c.charId}:${c.name ?? ''}`, c);
    const next: Node_[] = [];
    this.named.clear();
    // Masques : les objets de profondeur (d, clipDepth] vont dans le conteneur du masque
    const groups = new Map<string, [HTMLDivElement, HTMLDivElement]>();
    const top: HTMLElement[] = [];
    const inside = new Map<HTMLElement, HTMLElement[]>();
    let group: HTMLElement[] | null = null, groupEnd = -1;
    for (const o of list) {
      if (group && o.d > groupEnd) group = null;
      if (o.mask) {
        const gk = `${o.d}:${o.c}`;
        const g = this.ui.maskGroup(o, this.masks.get(gk));
        groups.set(gk, g);
        top.push(g[0]);
        group = [];
        inside.set(g[1], group);
        groupEnd = o.mask;
        continue;
      }
      const key = `${o.d}:${o.c}:${o.n ?? ''}`;
      let node = old.get(key);
      if (node) {
        old.delete(key);
        node.setMatrix(o.m ?? IDENTITY);
        node.setColor(o.cx);
      } else node = this.ui.build(o);
      next.push(node);
      (group ?? top).push(node.el);
      if (o.n) this.named.set(o.n, node);
    }
    for (const c of old.values()) c.el.remove();
    for (const [k, g] of this.masks) if (!groups.has(k)) g[0].remove();
    this.masks = groups;
    // ordre d'affichage : on ne déplace que les éléments mal placés
    const place = (parent: HTMLElement, els: HTMLElement[]) => {
      let ref = parent.firstChild;
      for (const el of els) {
        if (el !== ref) parent.insertBefore(el, ref);
        else ref = ref.nextSibling;
      }
    };
    place(this.el, top);
    for (const [inner, els] of inside) place(inner, els);
    this.children = next;
    this.frame = n;
  }

  private loop = false;
  private onEnd?: () => void;
  private useStops = false;

  /** Joue l'animation du clip (en boucle, ou jusqu'à la dernière image puis onEnd). */
  play(opts: { loop?: boolean; onEnd?: () => void; stops?: boolean } = {}) {
    this.loop = opts.loop ?? true;
    this.useStops = opts.stops ?? false;
    this.onEnd = opts.onEnd;
    playing.add(this);
    if (!ticking) { ticking = true; lastTick = performance.now(); requestAnimationFrame(tick); }
  }

  stop() { playing.delete(this); }

  /** gotoAndPlay : va à l'image n et joue jusqu'au prochain stop() de la timeline (ou la fin). */
  gotoAndPlay(frame: number | string, opts: { onEnd?: () => void } = {}) {
    this.stop();
    this.showFrame(frame);
    if (this.ui.sprite(this.spriteId).stops?.includes(this.frame)) { this.stop(); return; }
    this.play({ loop: false, onEnd: opts.onEnd, stops: true });
  }

  /** @internal avance de n images */
  advance(n: number) {
    if (!this.el.isConnected) { playing.delete(this); return; }
    const total = this.totalFrames;
    let f = this.frame + n;
    if (this.useStops) {
      const s = this.ui.sprite(this.spriteId).stops?.find((k) => k > this.frame && k <= f);
      if (s !== undefined) { playing.delete(this); this.showFrame(s); return; }
    }
    if (f > total) {
      if (this.loop) f = ((f - 1) % total) + 1;
      else { f = total; playing.delete(this); this.showFrame(f); this.onEnd?.(); return; }
    }
    this.showFrame(f);
  }

  /** Enfant par chemin pointé : « unit1.spawn.bar ». */
  get<T extends Node_ = Clip>(path: string): T {
    let node: Node_ | undefined = this;
    for (const part of path.split('.')) {
      node = node instanceof Clip ? node.named.get(part) : undefined;
      if (!node) throw new Error(`Élément d'interface introuvable : ${path}`);
    }
    return node as T;
  }

  /** Comme get, mais sans erreur si absent. */
  find<T extends Node_ = Clip>(path: string): T | null {
    try { return this.get<T>(path); } catch { return null; }
  }
}

export type { TextNode, Node_ as FlashNode };
