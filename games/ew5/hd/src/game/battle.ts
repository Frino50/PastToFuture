// Écran de bataille : simulation à pas fixe (30/s), rendu à la fréquence de l'écran avec
// interpolation, caméra, commandes du joueur, interface d'origine (battle_mc), sons,
// menu (BattleMenu.vue), fin de bataille (clear_mc / defeat_mc puis ResultDialog.vue).
// Reprend Battle.as, BattleSystem.as, BattleControlPlayer.as, PlayerUnit.as, PlayerSpell.as.
import { audio } from 'flash-toolkit/runtime/audio';
import type { InstancedRenderer, View } from 'flash-toolkit/runtime/renderer';
import { imageCacheBytes, loadUnitAtlas, pinUnits, releaseUnpinned, warmUnits } from 'flash-toolkit/runtime/unitData';
import { BAR_H, barScale, hud, menu as menus, ui } from '../ui/store';
import { Background, drawUnits, healthBarArt, type DrawOptions } from './render/drawWorld';
import { buildGlyphSheet, DamageTexts } from './render/damageText';
import { Weather } from './render/weather';
import { buildFogImage, Fog } from './render/fog';
import type { GameData, PlayerBonus } from './gameData';
import type { Save } from './save';
import { armyAssets, requiredAssets, StageBattle } from './stage';
import { DT } from './world';
import { random } from './random';
import { chooseRust, loadRustSim, rustChosen, RustBattle, type SimEngine } from './rustSim';
import { simSetup } from './simSetup';

export interface AppContext {
  canvas: HTMLCanvasElement;
  renderer: InstancedRenderer;
  hudHost: HTMLElement;
  data: GameData;
  save: Save;
}

export interface GameSetup {
  stage: number;
  hero: string;
  formation: string[];
  /** sorts et constructions débloqués par unité, ex. { heroknight: ['s_firstaid'] } */
  spells: Record<string, string[]>;
  /** compétences apprises et objet porté par unité */
  bonus?: Record<string, PlayerBonus>;
}

/** Pages de texture : les planches HD (unités ×2, décors ×2) sont rangées dans des pages de 4096². */
const TEXTURE_PAGE = 4096;
/** Sélection : -1 = héros, 0..5 = emplacements d'unités. */
const HERO = -1;
const MARCH_X = 3500;
const RETREAT_X = 100;
/** BattleControlPlayer : 24 × 5 images entre l'animation de fin et l'écran de résultats. */
const RESULT_DELAY = (24 * 5) / 22;
/** Police des chiffres de dégâts (xscale du jeu d'origine, ui/fonts/xscale.woff, style.css). */
const DAMAGE_FONT = 'EW XScale';

/**
 * Chargement d'un niveau : seulement les unités, effets, sorts et décor utiles, et la planche
 * des chiffres de dégâts dans la police du jeu (xscale), rangée avec le reste. Lancé dès que le
 * niveau est proposé (preloadBattle) : il est prêt quand le joueur appuie sur Start.
 */
async function loadBattle(ctx: AppContext, setup: GameSetup, onProgress: (p: number) => void) {
  const allSpells = Object.values(setup.spells).flat();
  const need = requiredAssets(ctx.data, setup.stage, setup.hero, setup.formation, allSpells);
  const glyphSheet = await buildGlyphSheet(DAMAGE_FONT);
  const atlas = await loadUnitAtlas('/assets', need.symbols, need.background, [glyphSheet.bitmap, await buildFogImage()], TEXTURE_PAGE, onProgress);
  return { glyphSheet, atlas };
}
/** Dernier chargement lancé, gardé jusqu'au début de la bataille (un seul à la fois). */
let loading: { key: string; load: ReturnType<typeof loadBattle>; progress: number; done: boolean } | null = null;
/** Niveau dont les textures sont déjà sur la carte graphique. */
let uploaded: unknown = null;
function loadOnce(ctx: AppContext, setup: GameSetup) {
  const key = JSON.stringify([setup.stage, setup.hero, setup.formation, setup.spells]);
  if (loading?.key !== key) {
    const entry = { key, load: null as unknown as ReturnType<typeof loadBattle>, progress: 0, done: false };
    const load = loadBattle(ctx, setup, (p) => {
      entry.progress = p;
      // barre de chargement affichée seulement si le joueur attend ce niveau (startBattle)
      if (loading === entry && ui.loadProgress !== null) ui.loadProgress = p;
    });
    entry.load = load;
    loading = entry;
    load.finally(() => { entry.done = true; }).catch(() => {});
    // textures envoyées à la carte graphique dès la fin du chargement (les menus n'utilisent pas
    // le rendu) : il ne reste rien à faire au lancement
    load.then((r) => {
      if (loading?.load !== load) return;
      ctx.renderer.setSheets(r.atlas.page, r.atlas.layers, r.atlas.sheets, { compressedLayers: r.atlas.compressedLayers, rgbaSize: r.atlas.rgbaPage });
      uploaded = r.atlas;
    }, () => { if (loading?.load === load) loading = null; });
  }
  return loading.load;
}
/**
 * Garde en mémoire l'armée du joueur (héros, formation, sorts, effets communs) et la charge à
 * l'avance : elle sert à toutes les batailles. Appelé sur la carte du monde et quand la formation
 * change ; les unités qui n'en font plus partie seront oubliées à la fin de la prochaine bataille.
 */
export function warmArmy(ctx: AppContext, setup: Omit<GameSetup, 'stage'>) {
  const symbols = armyAssets(ctx.data, setup.hero, setup.formation, Object.values(setup.spells).flat());
  pinUnits(symbols);
  void warmUnits('/assets', symbols);
}
/** Charge un niveau à l'avance (fenêtre du choix d'un niveau) ; une erreur sera signalée au lancement. */
export function preloadBattle(ctx: AppContext, setup: GameSetup) {
  loadOnce(ctx, setup).catch(() => {});
}

/** Lance une bataille ; onExit est appelé quand le joueur ferme l'écran de résultats. */
export async function startBattle(ctx: AppContext, setup: GameSetup, onExit: () => void): Promise<() => void> {
  const { canvas, renderer, hudHost, data, save } = ctx;
  const abort = new AbortController();
  const on = <K extends keyof WindowEventMap>(t: Window | HTMLElement, type: K, fn: (e: WindowEventMap[K]) => void, opts: AddEventListenerOptions = {}) =>
    t.addEventListener(type, fn as EventListener, { ...opts, signal: abort.signal });

  ui.loading = true;
  const pending = loadOnce(ctx, setup);
  // niveau pas encore prêt (Start cliqué tout de suite) : barre de chargement
  if (!loading!.done) ui.loadProgress = loading!.progress;
  let loaded: Awaited<typeof pending>;
  try { loaded = await pending; } finally { ui.loadProgress = null; }
  const { atlas, glyphSheet } = loaded;
  loading = null;
  if (uploaded !== atlas) renderer.setSheets(atlas.page, atlas.layers, atlas.sheets, { compressedLayers: atlas.compressedLayers, rgbaSize: atlas.rgbaPage });
  uploaded = null;
  const battle = new StageBattle(data, atlas, setup.stage, setup.hero, setup.formation, (n) => setup.bonus?.[n]);
  const world = battle.world;
  // simulation : Rust (WebAssembly) par défaut, TypeScript si choisi ou si le module manque
  const wasm = rustChosen() ? await loadRustSim() : null;
  const engine: SimEngine = wasm
    ? new RustBattle(wasm, battle)
    : { step: () => battle.step(), setFlag: (s, x) => battle.setFlag(s, x), castSpell: (n, x, c) => battle.castSpell(n, x, c), dispose: () => {} };
  const background = new Background(atlas);
  const texts = new DamageTexts(glyphSheet.glyphs, atlas.extras[0]);
  const fog = new Fog(atlas.extras[1], atlas.rgbaPage, battle.stage.id);
  const weather = new Weather(atlas, battle.stage.backgroundVariant ?? 0);
  world.onText = (text, style, x, y) => texts.spawn(text, style, x, y);
  // options de l'original : barres de vie, sang
  const opts: DrawOptions = { smooth: true, bars: save.showHealthBar ? healthBarArt(atlas) : null };
  world.fx.showBlood = save.showBlood;
  canvas.style.display = '';

  // --- Son -----------------------------------------------------------------------------
  const cam = { x: 0, y: 0, zoom: 1 };
  world.onSound = (name, volume, x) => {
    // un peu plus bas quand c'est hors de l'écran
    const halfW = window.innerWidth / cam.zoom / 2;
    audio.play(name, Math.abs(x - cam.x) > halfW + 100 ? volume * 0.35 : volume);
  };
  audio.playBgm(battle.stage.bgm ?? 'bgm_battle');

  // --- Barre de bataille (BattleBar.vue) ----------------------------------------------
  const unitName = (id: number) => data.units.find((u) => u.id === id)?.name_str ?? '';
  hud.heroId = battle.heroType.num;
  hud.heroHp = 1; hud.heroSelected = false; hud.danger = false; hud.anySelected = false;
  hud.slots = battle.slots.map((s) => ({ id: s.type.num, name: unitName(s.type.num), count: 0, pop: s.type.pop, spawn: 0, selected: false }));
  hud.spells = [];
  hud.mana = battle.mana; hud.manaMax = battle.manaMax;
  /** hauteur de la barre à l'écran */
  const barH = () => BAR_H * barScale();

  // --- Sélection et commandes ---------------------------------------------------------
  const selected = new Set<number>();
  let spellSel: { name: string; cost: number } | null = null;
  let shownSpells: { name: string; cost: number }[] = [];

  function refreshSelection() {
    hud.heroSelected = selected.has(HERO);
    hud.slots.forEach((s, n) => { s.selected = selected.has(n); });
    hud.anySelected = selected.size > 0;
    // Sorts de la dernière unité sélectionnée (showSpellList)
    const last = [...selected].at(-1);
    const type = last === undefined ? null : last === HERO ? battle.heroType : battle.slots[last]?.type;
    const names = type ? setup.spells[type.id] ?? [] : [];
    shownSpells = names.slice(0, 4).map((name) => ({ name, cost: data.abilities.find((a) => a.name_id === name)?.spell_manacost ?? 0 }));
    hud.spells = shownSpells.map((sp) => {
      const ab = data.abilities.find((a) => a.name_id === sp.name)!;
      return { id: ab.id, name: ab.name_str ?? sp.name, cost: sp.cost, selected: spellSel?.name === sp.name };
    });
    canvas.style.cursor = '';
  }
  function toggle(sel: number) {
    spellSel = null;
    if (selected.has(sel)) selected.delete(sel); else selected.add(sel);
    refreshSelection();
  }
  function command(x: number) {
    for (const s of selected) engine.setFlag(s, x);
    selected.clear();
    refreshSelection();
  }
  function castSpell(x: number) {
    if (!spellSel || battle.mana < spellSel.cost) return;
    engine.castSpell(spellSel.name, x, spellSel.cost);
    spellSel = null;
    refreshSelection();
  }

  const all = () => [HERO, ...battle.slots.map((_, n) => n)];
  const moveSelected = (x: number) => { selected.forEach((s) => engine.setFlag(s, x)); selected.clear(); spellSel = null; refreshSelection(); };
  menus.hud = {
    toggle: (sel) => { if (sel === HERO || battle.slots[sel]) toggle(sel); },
    spell: (n) => {
      const sp = shownSpells[n];
      if (!sp || battle.mana < sp.cost) return;
      spellSel = spellSel?.name === sp.name ? null : sp;
      refreshSelection();
    },
    allForward: () => all().forEach((s) => engine.setFlag(s, MARCH_X)),
    allRetreat: () => all().forEach((s) => engine.setFlag(s, RETREAT_X)),
    selForward: () => moveSelected(MARCH_X),
    selRetreat: () => moveSelected(RETREAT_X),
    menu: () => openMenu(),
  };
  refreshSelection();
  hud.active = true;

  // --- Menu de bataille (BattleMenu.vue) -------------------------------------------------
  let paused = false;
  let speed = 1;
  ui.battleSpeed = 1;
  /** vitesses proposées (l'original n'avait que × 1 et × 4) */
  const setSpeed = (n: number) => { speed = n; ui.battleSpeed = n; };
  function openMenu() {
    if (ui.battleMenu || ending) return;
    paused = true;
    // quitClick : affiche directement les résultats (comptés comme une défaite)
    menus.battle = { resume: closeMenu, setSpeed, giveUp: () => { closeMenu(); showResult(false); } };
    ui.battleMenu = true;
  }
  function closeMenu() {
    if (!ui.battleMenu) return;
    ui.battleMenu = false;
    menus.battle = null;
    // au prochain tour : la touche qui ferme le menu (Échap, P) ne doit pas agir sur la bataille
    setTimeout(() => { paused = false; }, 0);
  }

  // --- Fin de bataille ------------------------------------------------------------------
  let ending = false;
  let endTimer = -1;
  function beginEnding() {
    ending = true;
    selected.clear(); spellSel = null; refreshSelection();
    // clear_mc / defeat_mc, puis les résultats 24 × 5 images plus tard
    ui.battleEnd = battle.result === 'win' ? 'victory' : 'defeat';
    endTimer = RESULT_DELAY;
  }
  function showResult(win: boolean) {
    ending = true;
    ui.battleEnd = null;
    // BattleResult : première victoire au niveau 12 → fin du héros (avant de compter la victoire)
    const finale = win && battle.stage.id === 12 && save.stageValue(12) === 0;
    const r = save.applyResult(battle.stage, win, world.kills[0]);
    audio.playBgm(win ? 'bgm_win' : 'bgm_lose', false);
    const show = () => {
      menus.result = { win, ...r, close: () => { ui.result = false; menus.result = null; dispose(); onExit(); } };
      ui.result = true;
    };
    if (finale) {
      // la fin du héros d'abord, les résultats à sa fermeture
      const hero = save.data.heroId;
      audio.playBgm(`bgm_hero_theme_${hero}`);
      ui.cutscene = { name: `ending-${hero}`, close: () => { ui.cutscene = null; show(); } };
    } else show();
  }


  // --- Caméra -----------------------------------------------------------------------
  const MIN_ZOOM = 0.3, MAX_ZOOM = 4;
  /**
   * Hauteur de monde visible au-dessus de la barre. L'écran Flash d'origine en montrait 380 ;
   * un peu plus ici pour voir le champ de bataille de plus loin (le bas reste à y = 60).
   */
  const VIEW_H = 460;
  /** Cadrage fixe : de y = 60 - VIEW_H (haut) à y = 60, mis à l'échelle de la fenêtre. */
  function fitHeight() {
    const visible = Math.max(100, window.innerHeight - barH());
    cam.zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, visible / VIEW_H));
    cam.y = 60 - VIEW_H + window.innerHeight / cam.zoom / 2;
  }
  function fitCamera() {
    fitHeight();
    cam.x = -60 + window.innerWidth / cam.zoom / 2;
    clampCamera();
  }
  /**
   * Comme l'original (BackgroundMgr.scrollX) : la vue ne défile qu'horizontalement, entre
   * 0 et la longueur du niveau. Verticalement elle est fixe : le bas de la zone de jeu
   * (y = 60, soit 380 px sous le haut de l'écran Flash) reste au-dessus de l'interface,
   * même zoomé.
   */
  function clampCamera() {
    const halfW = window.innerWidth / cam.zoom / 2;
    const left = 0, right = battle.length;
    cam.x = Math.max(left + halfW, Math.min(right - halfW, cam.x));
    if (halfW * 2 > right - left) cam.x = (left + right) / 2;
    const hudTop = window.innerHeight - barH();
    cam.y = 60 - (hudTop - window.innerHeight / 2) / cam.zoom;
  }
  const screenToWorld = (sx: number, sy: number) => ({
    x: (sx - window.innerWidth / 2) / cam.zoom + cam.x,
    y: (sy - window.innerHeight / 2) / cam.zoom + cam.y,
  });

  // --- Résolution dynamique -----------------------------------------------------------
  // maxScale : pixels réels de l'écran par pixel CSS (zoom du navigateur × mise à l'échelle de
  // Windows), relu à chaque redimensionnement. À cette valeur, chaque pixel du rendu tombe pile
  // sur un pixel de l'écran (net) ; la résolution auto ne descend en dessous que si le jeu rame.
  const dpr = () => Math.min(window.devicePixelRatio || 1, 2);
  const quality = { scale: dpr(), maxScale: dpr() };
  /** taille exacte du canevas en pixels de l'écran (ResizeObserver), sinon estimée */
  let device: { w: number; h: number } | null = null;
  function resize() {
    const native = quality.scale >= quality.maxScale - 1e-3;
    const w = Math.max(1, native && device ? device.w : Math.round(window.innerWidth * quality.scale));
    const h = Math.max(1, native && device ? device.h : Math.round(window.innerHeight * quality.scale));
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
  }
  if ('ResizeObserver' in window) {
    const ro = new ResizeObserver((entries) => {
      const box = entries[0].devicePixelContentBoxSize?.[0];
      device = box ? { w: box.inlineSize, h: box.blockSize } : null;
      const was = quality.maxScale;
      quality.maxScale = dpr();
      // zoom du navigateur changé : on repart de la pleine résolution
      if (quality.maxScale !== was || quality.scale > quality.maxScale) quality.scale = quality.maxScale;
      resize();
    });
    try { ro.observe(canvas, { box: 'device-pixel-content-box' }); } catch { ro.observe(canvas); }
    abort.signal.addEventListener('abort', () => ro.disconnect());
  }
  // au redimensionnement (et au premier affichage, quand le panneau était masqué) : on recadre la hauteur
  on(window, 'resize', () => { resize(); fitHeight(); clampCamera(); });
  resize();
  fitCamera();

  // --- Entrées ------------------------------------------------------------------------
  // Glisser = déplacer la vue ; clic court = ordre aux unités sélectionnées / lancer le sort
  let drag: { x: number; y: number; moved: number } | null = null;
  on(canvas, 'contextmenu', (e) => e.preventDefault());
  on(canvas, 'pointerdown', (e) => {
    if (e.button === 2) { selected.clear(); spellSel = null; refreshSelection(); return; }
    drag = { x: e.clientX, y: e.clientY, moved: 0 };
    canvas.setPointerCapture(e.pointerId);
  });
  on(canvas, 'pointermove', (e) => {
    if (!drag) return;
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
    drag.moved += Math.abs(dx) + Math.abs(dy);
    cam.x -= dx / cam.zoom;
    clampCamera();
    drag.x = e.clientX;
    drag.y = e.clientY;
  });
  on(canvas, 'pointerup', (e) => {
    if (drag && drag.moved < 6 && !paused && !ending) {
      const x = screenToWorld(e.clientX, e.clientY).x;
      // clickEXECUTE : rien si le repère est dans le brouillard
      if (!fog.inside(x)) { if (spellSel) castSpell(x); else if (selected.size) command(x); }
    }
    drag = null;
  });
  const keys = new Set<string>();
  // Raccourcis de l'original (BattleSystem.update), inactifs pendant une pause :
  //   1 héros, 2 à 7 groupes 1 à 6 (sélection seule) · C tous les groupes, V avec le héros ·
  //   X / Z tout le monde avance / recule · N / B la sélection avance / recule ·
  //   Espace : ordre ou sort à la position du repère · Échap : annule la sélection ·
  //   P : menu · M : vitesse suivante (× 1, × 2, × 3) · S : le héros recule
  const selectOnly = (list: number[]) => {
    selected.clear(); spellSel = null;
    for (const s of list) if (s === HERO || battle.slots[s]) selected.add(s);
    refreshSelection();
  };
  on(window, 'keydown', (e) => {
    keys.add(e.code);
    if (e.code === 'F3') { e.preventDefault(); ui.showPerf = !ui.showPerf; }
    if (ending || paused || e.repeat) return;
    const digit = /^(?:Digit|Numpad)([1-7])$/.exec(e.code);
    if (digit) {
      const n = Number(digit[1]);
      selectOnly([n === 1 ? HERO : n - 2]);
      return;
    }
    switch (e.code) {
      case 'Escape': selected.clear(); spellSel = null; refreshSelection(); break;
      case 'KeyX': all().forEach((s) => engine.setFlag(s, MARCH_X)); break;
      case 'KeyZ': all().forEach((s) => engine.setFlag(s, RETREAT_X)); break;
      case 'KeyC': selectOnly(battle.slots.map((_, n) => n)); break;
      case 'KeyV': selectOnly(all()); break;
      case 'KeyN': moveSelected(MARCH_X); break;
      case 'KeyB': moveSelected(RETREAT_X); break;
      case 'KeyS': selectOnly([HERO]); moveSelected(RETREAT_X); break;
      case 'KeyP': openMenu(); break;
      case 'KeyM': setSpeed(speed % 3 + 1); break;
      case 'Space': {
        e.preventDefault();
        // clickEXECUTE : à la position du repère, sauf dans le brouillard
        if (!mouse.inside) break;
        const x = screenToWorld(mouse.x, 0).x;
        if (fog.inside(x)) break;
        if (spellSel) castSpell(x); else if (selected.size) command(x);
        break;
      }
    }
  });
  on(window, 'keyup', (e) => keys.delete(e.code));
  on(window, 'blur', () => keys.clear());

  // --- Bandes de défilement (battle_mc.scrollmap : left_scroll, right_scroll) ----------
  // 40 px de large, noir à 20 %, aux bords de l'écran : la vue défile tant que la souris y est.
  let scrollDir = 0, scrollAccel = 1;
  const bands = [-1, 1].map((d) => {
    const el = document.createElement('div');
    el.className = `scroll-band ${d < 0 ? 'left' : 'right'}`;
    hudHost.before(el);
    on(el, 'pointerenter', () => { scrollDir = d; scrollAccel = 1; });
    on(el, 'pointerleave', () => { if (scrollDir === d) scrollDir = 0; });
    return el;
  });
  function layoutBands() {
    for (const b of bands) {
      b.style.width = `${60 * barScale()}px`;
      b.style.height = `${Math.max(0, window.innerHeight - barH() - 10)}px`;
    }
  }
  layoutBands();
  on(window, 'resize', layoutBands);

  // --- Curseur d'ordre (BattleControlPlayer.showCursor : cursor_mc) -------------------
  // Pas de drapeaux dans l'original : quand une unité ou un sort est sélectionné, un repère
  // suit la souris au niveau du sol (30 px au-dessus), image « unit » ou « spell ».
  const cursorLayer = document.createElement('div');
  cursorLayer.className = 'battle-cursor';
  hudHost.before(cursorLayer);
  // images et place (px de la scène d'origine, autour du point visé) : drapeau pour une unité,
  // lance pour un sort, signe « interdit » par-dessus quand le point est dans le brouillard
  const cursorImg = (name: string, x: number, y: number, w: number, h: number) => {
    const img = document.createElement('img');
    img.src = `/assets/ui/battle/cursor-${name}.avif`;
    img.alt = '';
    img.draggable = false;
    img.style.cssText = `position:absolute;left:${x}px;top:${y}px;width:${w}px;height:${h}px;max-width:none`;
    cursorLayer.appendChild(img);
    return img;
  };
  const cursorUnit = cursorImg('flag', -87.1, -117.65, 95, 118);
  const cursorSpell = cursorImg('spear', -29.5, -112.5, 41, 116);
  const cursorForbidden = cursorImg('forbidden', -51.5, -79.3, 95, 93);
  // zone d'effet du sort choisi, au sol sous le repère (ajout de la version HD)
  const areaEl = document.createElement('div');
  areaEl.className = 'spell-area';
  cursorLayer.prepend(areaEl);
  let areaOf = '';
  const mouse = { x: 0, inside: false };
  on(canvas, 'pointermove', (e) => { mouse.x = e.clientX; mouse.inside = true; });
  on(canvas, 'pointerleave', () => { mouse.inside = false; });

  // --- Boucle -------------------------------------------------------------------------
  let last = performance.now();
  let acc = 0;
  let uiTimer = 0;
  let running = true;
  const perf = { frames: 0, cpu: 0, simMs: 0, last: performance.now(), intervals: [] as number[] };

  function tick(now: number) {
    // borné : pas de saut après une pause, jamais négatif
    const elapsed = Math.max(0, Math.min(0.25, (now - last) / 1000));
    perf.intervals.push(now - last);
    last = now;
    const t0 = performance.now();

    // BackgroundMgr.scrollUpdate : 5 px par image, × 1,05 à chaque image tant qu'on continue
    const pan = scrollDir
      || (keys.has('ArrowRight') || keys.has('KeyD') ? 1 : 0) - (keys.has('ArrowLeft') || keys.has('KeyA') || keys.has('KeyQ') ? 1 : 0);
    if (pan && !paused) {
      const frames = elapsed * 22;
      cam.x += pan * 5 * scrollAccel * frames;
      scrollAccel = Math.min(scrollAccel * Math.pow(1.05, frames), 40);
      clampCamera();
    } else scrollAccel = 1;

    if (!paused) {
      acc += elapsed * speed;
      let guard = 0;
      while (acc >= DT && guard++ < 40) {
        const s0 = performance.now();
        engine.step();
        texts.step();
        for (let i = 0; i < world.high; i++) if (world.alive[i] && world.team[i] === 0) fog.ally(world.x[i]);
        fog.step();
        { const hw = window.innerWidth / cam.zoom / 2; weather.step(cam.x - hw, cam.x + hw); }
        perf.simMs += performance.now() - s0;
        acc -= DT;
      }
      if (battle.result && !ending) beginEnding();
      if (endTimer > 0) { endTimer -= elapsed; if (endTimer <= 0) showResult(battle.result === 'win'); }
    }
    const alpha = paused ? 0 : Math.min(1, acc / DT);

    resize();
    const w = canvas.width, h = canvas.height;
    const k = cam.zoom * quality.scale;
    const view: View = {
      sx: (2 * k) / w,
      sy: (-2 * k) / h,
      ox: (-cam.x * k + w / 2) * 2 / w - 1,
      oy: 1 - (-cam.y * k + h / 2) * 2 / h,
    };
    const halfW = window.innerWidth / cam.zoom / 2, halfH = window.innerHeight / cam.zoom / 2;
    renderer.begin();
    background.draw(renderer, cam.x - halfW, cam.x + halfW, cam.y - halfH, cam.y + halfH, cam.x, now / 1000);
    world.fx.draw(renderer, alpha, true); // flaques de sang, sous les unités
    drawUnits(renderer, world, alpha, opts);
    world.fx.draw(renderer, alpha);
    texts.draw(renderer, alpha); // contINFO
    fog.draw(renderer, cam.x + halfW, cam.y - halfH, cam.y + halfH); // contFOG
    weather.draw(renderer, alpha); // contFILTER (écran, au-dessus du brouillard)
    renderer.draw(view, [0.2, 0.3, 0.28]);

    const showCursor = mouse.inside && !paused && !ending && (selected.size > 0 || spellSel !== null);
    cursorLayer.style.display = showCursor ? '' : 'none';
    if (showCursor) {
      cursorUnit.style.display = spellSel ? 'none' : '';
      cursorSpell.style.display = spellSel ? '' : 'none';
      const want = spellSel?.name ?? '';
      if (want !== areaOf) {
        areaOf = want;
        const area = want ? world.fx.spellArea(want) : null;
        areaEl.style.display = area ? '' : 'none';
        if (area) {
          areaEl.style.left = `${area.x0.toFixed(1)}px`;
          areaEl.style.width = `${(area.x1 - area.x0).toFixed(1)}px`;
          areaEl.classList.toggle('ally', area.ally);
        }
      }
      cursorForbidden.style.display = fog.inside(screenToWorld(mouse.x, 0).x) ? '' : 'none';
      const sy = (-30 - cam.y) * cam.zoom + window.innerHeight / 2;
      cursorLayer.style.transform = `translate(${mouse.x.toFixed(1)}px, ${sy.toFixed(1)}px) scale(${cam.zoom.toFixed(3)})`;
    }

    perf.cpu += performance.now() - t0;
    perf.frames++;
    uiTimer -= elapsed;
    if (uiTimer <= 0) { uiTimer = 0.1; syncHud(); }
    if (now - perf.last >= 500) updatePerf(now);
  }

  function syncHud() {
    opts.smooth = ui.smooth;
    hud.heroHp = battle.heroHp();
    battle.slots.forEach((s, n) => {
      const el = hud.slots[n];
      const count = world.groupCount[s.group];
      el.count = count;
      const delay = s.type.spawnDelay * 24 / 22;
      el.spawn = count >= s.type.pop ? 1 : Math.max(0, Math.min(1, 1 - s.timer / delay));
    });
    hud.mana = battle.mana;
    hud.manaMax = battle.manaMax;
    hud.danger = !battle.result && battle.heroHp() < 0.4;
  }

  function updatePerf(now: number) {
    const secs = (now - perf.last) / 1000;
    const fps = perf.frames / secs;
    const iv = perf.intervals.sort((a, b) => a - b);
    const p95 = iv[Math.floor(iv.length * 0.95)] ?? 0;
    const refresh = 1000 / (iv[Math.floor(iv.length * 0.1)] || 16.7);
    if (ui.autoQuality) {
      // ne baisse la résolution que si le jeu rame vraiment (sous 50 images/s, ou sous 90 % d'un
      // écran 60 Hz) : un écran 144 Hz qui tourne à 100 images/s reste net
      const target = Math.min(refresh * 0.9, 50);
      const missing = fps < target;
      const prev = quality.scale;
      if (missing && quality.scale > 0.5) quality.scale = Math.max(0.5, quality.scale - 0.15);
      else if (!missing && fps > target * 1.1 && quality.scale < quality.maxScale) quality.scale = Math.min(quality.maxScale, quality.scale + 0.05);
      if (quality.scale !== prev) resize();
    } else if (quality.scale !== quality.maxScale) {
      quality.scale = quality.maxScale;
      resize();
    }
    ui.perf = { fps, refresh, p95, cpu: perf.cpu / perf.frames, sim: perf.simMs / perf.frames, units: world.aliveCount, pieces: renderer.count, scale: quality.scale, cache: imageCacheBytes() / 1048576 };
    perf.frames = 0; perf.cpu = 0; perf.simMs = 0; perf.last = now; perf.intervals = [];
  }

  function frame(now: number) {
    if (!running) return;
    tick(now);
    requestAnimationFrame(frame);
  }
  ui.loading = false;
  requestAnimationFrame(frame);

  // Outils de développement (console), absents du build de production
  if (import.meta.env.DEV) Object.assign(window, {
    __battle: battle,
    __cam: cam,
    __renderer: renderer,
    __fog: fog,
    __advance(seconds = 1) {
      const steps = Math.round(seconds / DT);
      for (let s = 0; s < steps; s++) tick(last + DT * 1000);
      last = performance.now();
    },
    /** Simulation Rust (true, par défaut) ou TypeScript (false), à partir de la prochaine bataille. */
    __useRust(on = true) {
      chooseRust(on);
      console.info(`simulation ${on ? 'Rust (WebAssembly)' : 'TypeScript'} à partir de la prochaine bataille`);
    },
    /** Simulation de la bataille en cours. */
    __sim: wasm ? 'Rust (WebAssembly)' : 'TypeScript',
    /**
     * Déterminisme : rejoue la bataille en cours dans une copie (même graine, mêmes ordres,
     * même nombre de pas) et compare les empreintes. true si elles sont identiques. La copie est
     * en TypeScript : avec la simulation Rust, c'est aussi la comparaison des deux versions.
     */
    __replayCheck() {
      const saved = random.state;
      const twin = new StageBattle(data, atlas, setup.stage, setup.hero, setup.formation, (n) => setup.bonus?.[n], battle.seed);
      twin.replay(battle.commands, battle.steps);
      random.state = saved;
      const a = battle.checksum(), b = twin.checksum();
      console.info(`pas ${battle.steps}, ${battle.commands.length} ordres, graine ${battle.seed} : ${a === b ? 'identique' : `DIFFÉRENT (${a} ≠ ${b})`}`);
      return a === b;
    },
    /**
     * Bataille de référence pour la version Rust : rejoue la bataille en cours (vraies
     * animations) et télécharge reference-<niveau>.json (données, graine, ordres, empreinte
     * tous les 100 pas). À copier dans references/ : `cargo test` (sim/) la rejoue.
     */
    __simReference() {
      const saved = random.state;
      const twin = new StageBattle(data, atlas, setup.stage, setup.hero, setup.formation, (n) => setup.bonus?.[n], battle.seed);
      const sums: number[] = [];
      let c = 0;
      while (twin.steps < battle.steps) {
        while (c < battle.commands.length && battle.commands[c].step <= twin.steps) twin.apply(battle.commands[c++]);
        twin.step();
        if (twin.steps % 100 === 0) sums.push(twin.checksum());
      }
      random.state = saved;
      const steps = sums.length * 100;
      const json = JSON.stringify([{ setup: simSetup(twin), seed: battle.seed, steps, commands: battle.commands.filter((x) => x.step < steps), checksums: sums }]);
      const link = document.createElement('a');
      link.href = URL.createObjectURL(new Blob([json], { type: 'application/json' }));
      link.download = `reference-${setup.stage}.json`;
      link.click();
      console.info(`${steps} pas, ${sums.length} empreintes : ${link.download}`);
    },
  });

  /** Arrête la bataille et retire tout ce qu'elle a ajouté. */
  function dispose() {
    if (!running) return;
    running = false;
    engine.dispose();
    abort.abort();
    hud.active = false;
    menus.hud = null;
    // les ennemis et les effets propres à ce niveau sont oubliés ; l'armée du joueur reste en mémoire
    releaseUnpinned();
    cursorLayer.remove();
    for (const b of bands) b.remove();
    closeMenu();
    ui.battleEnd = null;
    canvas.style.display = 'none';
    canvas.style.cursor = '';
  }
  return dispose;
}
