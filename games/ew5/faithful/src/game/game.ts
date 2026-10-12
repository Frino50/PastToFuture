// Écran de bataille : simulation à pas fixe (30/s), rendu à la fréquence de l'écran avec
// interpolation, caméra, commandes du joueur, interface d'origine (battle_mc), sons,
// menu (battle_menu_mc), fin de bataille (clear_mc / defeat_mc puis battle_result_mc).
// Reprend Battle.as, BattleSystem.as, BattleControlPlayer.as, PlayerUnit.as, PlayerSpell.as.
import { audio } from 'flash-toolkit/runtime/audio';
import type { InstancedRenderer, View } from 'flash-toolkit/runtime/renderer';
import { loadUnitAtlas, PAGE } from 'flash-toolkit/runtime/unitData';
import type { Clip, FlashUi, TextNode } from 'flash-toolkit/runtime/flash';
import type { ScreenLayer } from '../ui/screen';
import { ui } from '../ui/store';
import { Background, drawUnits, healthBarArt, type DrawOptions } from './drawWorld';
import { buildGlyphSheet, DamageTexts } from './damageText';
import { playCutscene } from '../ui/cutscene';
import { Weather } from './weather';
import { buildFogImage, Fog } from './fog';
import type { GameData, PlayerBonus } from './gameData';
import type { Save } from './save';
import { requiredAssets, StageBattle } from './stage';
import { DT } from './world';

export interface AppContext {
  canvas: HTMLCanvasElement;
  renderer: InstancedRenderer;
  flash: FlashUi;
  hudHost: HTMLElement;
  screen: ScreenLayer;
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

/** Sélection : -1 = héros, 0..5 = emplacements d'unités. */
const HERO = -1;
const MARCH_X = 3500;
const RETREAT_X = 100;
/** BattleControlPlayer : 24 × 5 images entre l'animation de fin et l'écran de résultats. */
const RESULT_DELAY = (24 * 5) / 22;

/** Lance une bataille ; onExit est appelé quand le joueur ferme l'écran de résultats. */
export async function startBattle(ctx: AppContext, setup: GameSetup, onExit: () => void): Promise<() => void> {
  const { canvas, renderer, flash, hudHost, screen, data, save } = ctx;
  const abort = new AbortController();
  const on = <K extends keyof WindowEventMap>(t: Window | HTMLElement, type: K, fn: (e: WindowEventMap[K]) => void, opts: AddEventListenerOptions = {}) =>
    t.addEventListener(type, fn as EventListener, { ...opts, signal: abort.signal });

  // Chargement par niveau : seulement les unités, effets, sorts et décor utiles
  ui.loading = true;
  const allSpells = Object.values(setup.spells).flat();
  const need = requiredAssets(data, setup.stage, setup.hero, setup.formation, allSpells);
  // planche des chiffres de dégâts, dans la police du jeu (xscale), rangée avec le reste
  const glyphSheet = await buildGlyphSheet(flash.fontFamily(3463) ?? 'sans-serif');
  const atlas = await loadUnitAtlas('/assets', need.symbols, need.background, [glyphSheet.bitmap, await buildFogImage()]);
  renderer.setSheets(PAGE, atlas.layers, atlas.sheets);
  console.info(`Niveau ${setup.stage} : ${atlas.units.size} symboles, ${atlas.layers} page(s) de texture, décor « ${need.background} »`);
  const battle = new StageBattle(data, atlas, setup.stage, setup.hero, setup.formation, (n) => setup.bonus?.[n]);
  const world = battle.world;
  const background = new Background(atlas);
  const texts = new DamageTexts(glyphSheet.glyphs, atlas.extras[0]);
  const fog = new Fog(atlas.extras[1], battle.stage.id);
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

  // --- Interface d'origine ----------------------------------------------------------
  const hud: Clip = flash.create('battle_mc');
  hudHost.appendChild(hud.el);
  hud.find('scrollmap')!.visible = false; // bandes de défilement au bord de l'écran Flash
  hud.find('areaclick')!.visible = false; // le clic sur le terrain est géré par le canvas
  const danger = hud.get('danger');
  danger.visible = false;
  const heroUi = hud.get('hero');
  heroUi.get('icon').gotoAndStop(battle.heroType.num);
  const slotUi = [1, 2, 3, 4, 5, 6].map((n) => hud.get(`unit${n}`));
  slotUi.forEach((s, n) => {
    const slot = battle.slots[n];
    s.visible = !!slot;
    if (slot) s.get('icon').gotoAndStop(slot.type.num);
  });
  const spellUi = [1, 2, 3, 4].map((n) => hud.get(`spell${n}`));
  const manaBar = hud.get('mana.bar');
  const manaVal = hud.get<TextNode>('mana.val');

  // Échelle de l'interface : la scène Flash fait 700 px de large, la barre du bas 160 px de haut
  function layoutHud() {
    const s = Math.min(window.innerWidth / 700, (window.innerHeight * 0.3) / 160);
    hud.el.style.transform = `translate(${(window.innerWidth - 700 * s) / 2}px, ${window.innerHeight - 476 * s}px) scale(${s})`;
    return s;
  }
  let hudScale = layoutHud();

  // --- Sélection et commandes ---------------------------------------------------------
  const selected = new Set<number>();
  let spellSel: { name: string; cost: number } | null = null;
  let shownSpells: { name: string; cost: number }[] = [];

  function refreshSelection() {
    heroUi.get('select').visible = selected.has(HERO);
    slotUi.forEach((s, n) => { if (battle.slots[n]) s.get('select').visible = selected.has(n); });
    // Sorts de la dernière unité sélectionnée (showSpellList)
    const last = [...selected].at(-1);
    const type = last === undefined ? null : last === HERO ? battle.heroType : battle.slots[last]?.type;
    const names = type ? setup.spells[type.id] ?? [] : [];
    shownSpells = names.slice(0, 4).map((name) => ({ name, cost: data.abilities.find((a) => a.name_id === name)?.spell_manacost ?? 0 }));
    spellUi.forEach((s, n) => {
      const sp = shownSpells[n];
      s.visible = !!sp;
      if (!sp) return;
      const ab = data.abilities.find((a) => a.name_id === sp.name)!;
      s.get('icon').gotoAndStop(ab.id);
      s.get<TextNode>('mana').text = String(sp.cost);
      s.get('select').visible = spellSel?.name === sp.name;
    });
    canvas.style.cursor = '';
  }
  function toggle(sel: number) {
    spellSel = null;
    if (selected.has(sel)) selected.delete(sel); else selected.add(sel);
    refreshSelection();
  }
  function command(x: number) {
    for (const s of selected) battle.setFlag(s, x);
    selected.clear();
    refreshSelection();
  }
  function castSpell(x: number) {
    if (!spellSel || battle.mana < spellSel.cost) return;
    if (battle.castSpell(spellSel.name, x)) battle.mana -= spellSel.cost;
    spellSel = null;
    refreshSelection();
  }

  heroUi.get('btn').onClick(() => toggle(HERO));
  slotUi.forEach((s, n) => { if (battle.slots[n]) s.get('btn').onClick(() => toggle(n)); });
  spellUi.forEach((s, n) => s.get('btn').onClick(() => {
    const sp = shownSpells[n];
    if (!sp || battle.mana < sp.cost) return;
    spellSel = spellSel?.name === sp.name ? null : sp;
    refreshSelection();
  }));
  const all = () => [HERO, ...battle.slots.map((_, n) => n)];
  hud.get('btn_forward').onClick(() => all().forEach((s) => battle.setFlag(s, MARCH_X)));
  hud.get('btn_retreat').onClick(() => all().forEach((s) => battle.setFlag(s, RETREAT_X)));
  hud.get('btn_forward2').onClick(() => { selected.forEach((s) => battle.setFlag(s, MARCH_X)); selected.clear(); refreshSelection(); });
  hud.get('btn_retreat2').onClick(() => { selected.forEach((s) => battle.setFlag(s, RETREAT_X)); selected.clear(); refreshSelection(); });
  hud.get('btn_menu').onClick(() => openMenu());
  refreshSelection();

  // --- Menu de bataille (battle_menu_mc) ------------------------------------------------
  let paused = false;
  let speed = 1;
  let menu: Clip | null = null;
  function openMenu() {
    if (menu || ending) return;
    paused = true;
    menu = flash.create('battle_menu_mc');
    screen.show(menu, { dim: false });
    const boost = menu.get('speedBoost');
    boost.gotoAndStop(speed > 1 ? 2 : 1);
    boost.onClick(() => { speed = speed > 1 ? 1 : 4; boost.gotoAndStop(speed > 1 ? 2 : 1); });
    menu.get('btn_resume').onClick(closeMenu);
    // quitClick : affiche directement les résultats (comptés comme une défaite)
    menu.get('btn_quit').onClick(() => { closeMenu(); showResult(false); });
  }
  function closeMenu() {
    if (!menu) return;
    screen.hide(menu);
    menu = null;
    paused = false;
  }

  // --- Fin de bataille ------------------------------------------------------------------
  let ending = false;
  let endTimer = -1;
  let endClip: Clip | null = null;
  function beginEnding() {
    ending = true;
    selected.clear(); spellSel = null; refreshSelection();
    // clear_mc / defeat_mc, puis les résultats 24 × 5 images plus tard
    endClip = flash.create(battle.result === 'win' ? 'clear_mc' : 'defeat_mc');
    screen.show(endClip, { dim: false, passThrough: true });
    endClip.play({ loop: false });
    endTimer = RESULT_DELAY;
  }
  function showResult(win: boolean) {
    ending = true;
    if (endClip) { screen.hide(endClip); endClip = null; }
    // BattleResult : première victoire au niveau 12 → fin du héros (avant de compter la victoire)
    const finale = win && battle.stage.id === 12 && save.stageValue(12) === 0;
    const r = save.applyResult(battle.stage, win, world.kills[0]);
    audio.playBgm(win ? 'bgm_win' : 'bgm_lose', false);
    const res = flash.create('battle_result_mc');
    res.get<TextNode>('exp').text = String(r.exp);
    res.get<TextNode>('exp2').text = String(r.bonus);
    res.get<TextNode>('item').text = r.unlockText;
    res.get<TextNode>('item2').text = r.itemText;
    screen.show(res, { dim: true });
    res.get('btn_close').onClick(() => { screen.hide(res); dispose(); onExit(); });
    if (finale) {
      const hero = save.data.heroId;
      audio.playBgm(`bgm_hero_theme_${hero}`);
      playCutscene(flash, screen, `ending_hero${hero}_mc`);
    }
  }

  // BattleControlPlayer : aide de la toute première bataille (ingame_help_mc, 5 parties),
  // jeu en pause pendant la lecture
  if (save.data.helpBattle === 0) {
    const help = flash.create('ingame_help_mc');
    screen.show(help);
    paused = true;
    help.gotoAndPlay(1);
    const done = () => { screen.hide(help); paused = false; save.data.helpBattle = 1; save.write(); };
    const NEXT: Record<string, string> = { part_1: 'part_2', part_2: 'part_3', part_3: 'part_4', part_4: 'part_5' };
    help.get('btn_next').onClick(() => {
      const label = help.currentLabel ?? '';
      if (help.currentFrame >= help.totalFrames || label === 'part_5' || !NEXT[label]) done();
      else help.gotoAndPlay(NEXT[label]);
    });
  }

  // --- Caméra -----------------------------------------------------------------------
  const MIN_ZOOM = 0.3, MAX_ZOOM = 4;
  /**
   * Cadrage fixe, comme l'écran Flash d'origine (pas de zoom) : de y = 0 (haut) à y = 380
   * au-dessus de la barre, mis à l'échelle de la fenêtre.
   */
  function fitHeight() {
    const visible = Math.max(100, window.innerHeight - 100 * hudScale);
    cam.zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, visible / 380));
    cam.y = -320 + window.innerHeight / cam.zoom / 2;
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
    const hudTop = window.innerHeight - 100 * hudScale;
    cam.y = 60 - (hudTop - window.innerHeight / 2) / cam.zoom;
  }
  const screenToWorld = (sx: number, sy: number) => ({
    x: (sx - window.innerWidth / 2) / cam.zoom + cam.x,
    y: (sy - window.innerHeight / 2) / cam.zoom + cam.y,
  });

  // --- Résolution dynamique -----------------------------------------------------------
  const quality = { scale: 1, maxScale: Math.min(window.devicePixelRatio || 1, 2) };
  quality.scale = quality.maxScale;
  function resize() {
    const w = Math.max(1, Math.round(window.innerWidth * quality.scale));
    const h = Math.max(1, Math.round(window.innerHeight * quality.scale));
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
  }
  // au redimensionnement (et au premier affichage, quand le panneau était masqué) : on recadre la hauteur
  on(window, 'resize', () => { resize(); hudScale = layoutHud(); fitHeight(); clampCamera(); });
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
  //   P : menu · M : vitesse × 4 · S : le héros recule
  const selectOnly = (list: number[]) => {
    selected.clear(); spellSel = null;
    for (const s of list) if (s === HERO || battle.slots[s]) selected.add(s);
    refreshSelection();
  };
  const moveSelected = (x: number) => { selected.forEach((s) => battle.setFlag(s, x)); selected.clear(); spellSel = null; refreshSelection(); };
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
      case 'KeyX': all().forEach((s) => battle.setFlag(s, MARCH_X)); break;
      case 'KeyZ': all().forEach((s) => battle.setFlag(s, RETREAT_X)); break;
      case 'KeyC': selectOnly(battle.slots.map((_, n) => n)); break;
      case 'KeyV': selectOnly(all()); break;
      case 'KeyN': moveSelected(MARCH_X); break;
      case 'KeyB': moveSelected(RETREAT_X); break;
      case 'KeyS': selectOnly([HERO]); moveSelected(RETREAT_X); break;
      case 'KeyP': openMenu(); break;
      case 'KeyM': speed = speed > 1 ? 1 : 4; break;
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
      b.style.width = `${40 * hudScale}px`;
      b.style.height = `${Math.max(0, window.innerHeight - 160 * hudScale)}px`;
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
  const cursorClip = flash.create('cursor_mc');
  const cursorDisable = cursorClip.find('disable')!; // repère barré dans le brouillard
  cursorLayer.appendChild(cursorClip.el);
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
        battle.step();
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
      cursorClip.gotoAndStop(spellSel ? 'spell' : 'unit');
      cursorDisable.visible = fog.inside(screenToWorld(mouse.x, 0).x);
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
    heroUi.get('life.bar').scaleX = battle.heroHp();
    battle.slots.forEach((s, n) => {
      const el = slotUi[n];
      const count = world.groupCount[s.group];
      el.get<TextNode>('total').text = `${count}/${s.type.pop}`;
      const delay = s.type.spawnDelay * 24 / 22;
      el.get('spawn.bar').scaleX = count >= s.type.pop ? 1 : Math.max(0, Math.min(1, 1 - s.timer / delay));
    });
    manaVal.text = String(Math.floor(battle.mana));
    manaBar.scaleX = battle.mana / battle.manaMax;
    spellUi.forEach((s, n) => { if (shownSpells[n]) s.alpha = battle.mana >= shownSpells[n].cost ? 1 : 0.45; });
    danger.visible = !battle.result && battle.heroHp() < 0.4;
  }

  function updatePerf(now: number) {
    const secs = (now - perf.last) / 1000;
    const fps = perf.frames / secs;
    const iv = perf.intervals.sort((a, b) => a - b);
    const p95 = iv[Math.floor(iv.length * 0.95)] ?? 0;
    const refresh = 1000 / (iv[Math.floor(iv.length * 0.1)] || 16.7);
    if (ui.autoQuality) {
      const missing = fps < refresh * 0.9;
      if (missing && quality.scale > 0.5) quality.scale = Math.max(0.5, quality.scale - 0.15);
      else if (!missing && fps > refresh * 0.97 && quality.scale < quality.maxScale) quality.scale = Math.min(quality.maxScale, quality.scale + 0.05);
    } else {
      quality.scale = quality.maxScale;
    }
    ui.perf = { fps, refresh, p95, cpu: perf.cpu / perf.frames, sim: perf.simMs / perf.frames, units: world.aliveCount, pieces: renderer.count, scale: quality.scale };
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
    __hud: hud,
    __fog: fog,
    __advance(seconds = 1) {
      const steps = Math.round(seconds / DT);
      for (let s = 0; s < steps; s++) tick(last + DT * 1000);
      last = performance.now();
    },
  });

  /** Arrête la bataille et retire tout ce qu'elle a ajouté. */
  function dispose() {
    if (!running) return;
    running = false;
    abort.abort();
    hud.el.remove();
    cursorLayer.remove();
    for (const b of bands) b.remove();
    if (menu) screen.hide(menu);
    if (endClip) screen.hide(endClip);
    canvas.style.display = 'none';
    canvas.style.cursor = '';
  }
  return dispose;
}
