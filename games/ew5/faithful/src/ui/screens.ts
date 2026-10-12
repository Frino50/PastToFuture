// Enchaînement des écrans, comme le jeu d'origine :
//   écran titre (Cover.as) → choix du héros (CoverHeroSelect.as) → [prologue] →
//   carte du monde (WorldMap.as) → zone (WorldMapArea1..4.as) → confirmation
//   (WorldMapAreaConfirm.as) → bataille → résultats → carte du monde.
//   Depuis la carte : formation (WorldMapFormation.as), compétences, objets.
import { audio } from 'flash-toolkit/runtime/audio';
import { startBattle, type AppContext } from '../game/game';
import { totalStats, type GameData } from '../game/gameData';
import { ACHIEVEMENTS, type Save } from '../game/save';
import type { Clip, TextNode } from 'flash-toolkit/runtime/flash';
import { playCutscene, showInfo } from './cutscene';
import { ui } from './store';

/** Thème musical de chaque héros (SoundManager.playBgmHeroTheme1..3). */
const heroTheme = (hero: number) => `bgm_hero_theme_${hero}`;

/** WorldMap.quitClick : une phrase au hasard. */
const QUIT_TEXTS = [
  'Doing homework ?',
  'Hitting the bunk already? Good night comrades!',
  'Hey comrades, our fight is still not finished yet. Are you sure about that?',
  'Our fights are almost done... should we really take a break?',
  "Finished already? Don't forget about us, okay?",
];

/** CharTotalStat.getResistanceStr */
function resistStr(v: number) {
  return ({ 0: 'normal', 1: 'strong', 2: 'block', [-1]: 'weak', [-2]: 'vulnerable', [-3]: 'death' } as Record<number, string>)[v] ?? 'undefined';
}

const setText = (clip: Clip, name: string, v: string | number) => { clip.get<TextNode>(name).text = String(v); };

export function startApp(ctx: AppContext) {
  const { flash, screen, save, data } = ctx;
  let current: Clip | null = null;

  function setScreen(clip: Clip) {
    screen.clear();
    current = clip;
    screen.show(clip, { base: true });
  }

  // --- Petits outils de l'original (UtilityManager) ----------------------------------

  /** messagePop : message en haut de l'écran qui s'efface (100 images, fondu sur les 20 dernières). */
  function messagePop(text: string, life = 100) {
    const pop = flash.create('msg_pop_mc');
    setText(pop, 'msg', text);
    screen.show(pop, { passThrough: true });
    const fade = Math.min(20, life);
    pop.el.style.transition = `opacity ${fade / 22}s linear ${(life - fade) / 22}s`;
    requestAnimationFrame(() => { pop.el.style.opacity = '0'; });
    setTimeout(() => screen.hide(pop), (life / 22) * 1000);
  }

  /** confirmDialogYesNo : boîte Oui / Non centrée sur (350, 250). */
  function confirmYesNo(title: string, desc: string, onYes: () => void) {
    const dlg = flash.create('confirm_dialog_yesno_mc');
    setText(dlg, 'title', title);
    setText(dlg, 'desc', desc);
    screen.show(dlg);
    dlg.x = 350 - Math.round(dlg.width / 2);
    dlg.y = 250 - Math.round(dlg.height / 2);
    dlg.get('btn_yes').onClick(() => { screen.hide(dlg); onYes(); });
    dlg.get('btn_no').onClick(() => screen.hide(dlg));
  }

  /** CutScene : une page par stop() de la timeline ; Suivant / Fermer. */
  const cutscene = (symbol: string) => playCutscene(flash, screen, symbol);

  // --- Écran titre et choix du héros ------------------------------------------------

  function showCover() {
    ctx.canvas.style.display = 'none';
    audio.playBgm('bgm_cover');
    const cover = flash.create('cover_mc');
    setScreen(cover);
    cover.get('btn_newgame').onClick(showHeroSelect);
    // « Continue » ne fait rien dans l'original (continueClick est vide)
    cover.get('btn_continue').onClick(() => {});
  }

  function showHeroSelect() {
    const sel = flash.create('cover_hero_select_mc');
    setScreen(sel);
    const heroes = [1, 2, 3].map((n) => sel.get(`heroes_${n}`));
    const start = sel.get('btn_start'), erase = sel.get('btn_erase');
    let hero = 0;
    const reset = () => {
      hero = 0;
      heroes.forEach((h) => { h.gotoAndStop(1); setText(h, 'stat', ''); });
      start.visible = erase.visible = false;
    };
    reset();
    heroes.forEach((h, k) => h.onClick(() => {
      reset();
      hero = k + 1;
      h.gotoAndStop(2);
      start.visible = true;
      // chaque héros a son emplacement de sauvegarde (EW5_SAVE_01..03)
      if (save.load(hero)) {
        erase.visible = true;
        setText(h, 'stat', `Progress ${save.progress()} %`);
      }
      audio.playBgm(heroTheme(hero));
    }));
    erase.onClick(() => confirmYesNo('Confirmation', 'Delete data ?', () => { if (hero) save.erase(hero); reset(); }));
    sel.get('btn_back').onClick(showCover);
    start.onClick(() => {
      if (!hero) return;
      const isNew = !erase.visible;
      if (isNew) {
        save.equipStarting();
        save.write();
      }
      applyVolumes();
      showWorldMap();
      if (isNew) cutscene(`prologue_hero${hero}_mc`);
    });
  }

  // --- Carte du monde -----------------------------------------------------------------

  /** Boutons communs de la carte et des zones. */
  function wireCommon(clip: Clip) {
    clip.find('btn_save')?.onClick(() => { save.write(); messagePop('saving completed ...'); });
    clip.find('btn_formation')?.onClick(() => showFormation());
    clip.find('btn_quit')?.onClick(() => {
      const desc = QUIT_TEXTS[Math.min(4, Math.floor(Math.random() * 5))];
      confirmYesNo('Confirmation', desc, showCover);
    });
    clip.find('btn_achievement')?.onClick(showAchievements);
    clip.find('btn_option')?.onClick(showOptions);
    clip.find('btn_credit')?.onClick(showCredits);
    clip.find('btn_help')?.onClick(() => console.info('btn_help : écran pas encore reproduit'));
  }

  /** GameFramework.achievementCheck : au plus un succès débloqué par appel, annoncé par un message. */
  function achievementCheck() {
    const n = save.achievementUpdate();
    if (n > 0) save.write();
    if (n > 0) messagePop(`Achievement ${n} [${ACHIEVEMENTS[n - 1].name}] Unlocked!`);
  }

  // --- Succès, options, crédits (WorldMapAchievement / Option / Credit.as) ------------

  function showAchievements() {
    const a = flash.create('worldmap_achievement_mc');
    screen.show(a);
    let sel = 0;
    const update = () => {
      for (let n = 1; n <= 10; n++) {
        const slot = a.get(`slot${n}`);
        slot.get('icon').gotoAndStop(n);
        slot.get('select').visible = sel === n;
        slot.get('icon').alpha = save.achievement(n) > 0 ? 1 : 0.3;
      }
      const ach = ACHIEVEMENTS[sel - 1];
      const kills = sel === 5 ? ` (kills ${save.totalKill})` : '';
      setText(a, 'info', ach ? `${ach.name} - ${ach.desc}${kills} \nReward : ${ach.reward}` : '');
    };
    for (let n = 1; n <= 10; n++) a.get(`slot${n}`).onClick(() => { sel = n; update(); });
    a.get('btn_back').onClick(() => screen.hide(a));
    update();
  }

  function showOptions() {
    const o = flash.create('worldmap_option_mc');
    screen.show(o);
    const LEVELS = ['off', 'low', 'med', 'high'];
    const update = () => {
      LEVELS.forEach((l, v) => {
        o.get(`bgm_${l}`).gotoAndStop(save.data.bgmVolume === v ? 2 : 1);
        o.get(`se_${l}`).gotoAndStop(save.data.seVolume === v ? 2 : 1);
      });
      o.get('blood_on').gotoAndStop(save.showBlood ? 2 : 1);
      o.get('blood_off').gotoAndStop(save.showBlood ? 1 : 2);
      o.get('health_on').gotoAndStop(save.showHealthBar ? 2 : 1);
      o.get('health_off').gotoAndStop(save.showHealthBar ? 1 : 2);
    };
    LEVELS.forEach((l, v) => {
      o.get(`bgm_${l}`).onClick(() => { save.data.bgmVolume = v; update(); applyVolumes(); });
      o.get(`se_${l}`).onClick(() => { save.data.seVolume = v; update(); applyVolumes(); });
    });
    o.get('blood_on').onClick(() => { save.showBlood = true; update(); });
    o.get('blood_off').onClick(() => { save.showBlood = false; update(); });
    o.get('health_on').onClick(() => { save.showHealthBar = true; update(); });
    o.get('health_off').onClick(() => { save.showHealthBar = false; update(); });
    o.get('btn_back').onClick(() => { screen.hide(o); save.write(); });
    update();
  }

  function showCredits() {
    const c = flash.create('worldmap_credit_mc');
    screen.show(c);
    c.get('btn_back').onClick(() => screen.hide(c));
  }

  function showWorldMap() {
    ctx.canvas.style.display = 'none';
    audio.playBgm('bgm_worldmap');
    const map = flash.create('worldmap_mc');
    setScreen(map);
    wireCommon(map);
    achievementCheck();
    if (save.data.helpBattle === 1 && save.stageValue(1) >= 1) {
      showInfo(flash, screen, 'worldmap_first_popup_mc');
      save.data.helpBattle = 2;
      save.write();
    } else if (save.data.helpBattle === 2 && save.stageValue(12) === 1) {
      // après la première victoire au niveau 12 (et sa cinématique de fin)
      showInfo(flash, screen, 'worldmap_ending_note_mc');
      save.data.helpBattle = 3;
      save.write();
    }
    // WorldMap.init : zones 2, 3, 4 après les niveaux 3, 6, 9
    const unlock = [true, save.stageValue(3) >= 1, save.stageValue(6) >= 1, save.stageValue(9) >= 1];
    for (let a = 1; a <= 4; a++) {
      const area = map.get(`area${a}`);
      area.visible = unlock[a - 1];
      area.onClick(() => showArea(a));
    }
  }

  function showArea(a: number) {
    const area = flash.create(`worldmap_area${a}_mc`);
    setScreen(area);
    wireCommon(area);
    area.get('btn_back').onClick(showWorldMap);
    const nodes = data.worldMap.find((m) => m.area === a)?.nodes ?? [];
    for (const n of nodes) {
      const node = area.find(n.button);
      if (!node) continue;
      node.visible = save.unlocked(n.unlock);
      const clear = node.find('clear');
      if (clear) clear.visible = save.stageValue(n.stage) >= 1;
      node.play({ loop: true });
      node.onClick(() => confirm(n.stage, n.title, n.desc, n.target));
    }
  }

  /** WorldMapAreaConfirm : titre, description, objectif, Oui / Non. */
  function confirm(stage: number, title: string, desc: string, target: string) {
    const dlg = flash.create('worldmap_area_confirm_mc');
    setText(dlg, 'title', title);
    setText(dlg, 'desc', desc);
    setText(dlg, 'target', target);
    screen.show(dlg, { dim: true });
    dlg.get('btn_no').onClick(() => screen.hide(dlg));
    dlg.get('btn_yes').onClick(() => {
      screen.hide(dlg);
      void launch(stage);
    });
  }

  async function launch(stage: number) {
    const hero = save.heroName();
    const formation = save.formation();
    const spells: Record<string, string[]> = {};
    const bonus: Record<string, ReturnType<Save['bonus']>> = {};
    for (const u of [hero, ...formation]) {
      spells[u] = save.spellsOf(u);
      bonus[u] = save.bonus(u);
    }
    // Comme l'original (pas d'écran de chargement) : la carte reste affichée pendant le
    // chargement du niveau, puis la bataille la remplace d'un coup.
    const before = screen.shown.map((x) => x.clip);
    try {
      await startBattle(ctx, { stage, hero, formation, spells, bonus }, showWorldMap);
    } catch (e) {
      console.error(e);
      ui.error = e instanceof Error ? e.message : String(e);
      ui.loading = false;
    }
    for (const c of before) screen.hide(c);
    current = null;
  }

  // --- Formation (WorldMapFormation.as) -----------------------------------------------

  function showFormation() {
    const f = flash.create('worldmap_formation_mc');
    screen.show(f);
    audio.playBgm(heroTheme(save.data.heroId));
    // pages des unités débloquables (updateView)
    const PAGES = [
      [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21],
      [22, 23, 24, 25, 26, 27, 28, 0, 0, 0, 0, 0],
      [50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 0],
    ];
    let page = 1;
    let equipNum = 0, equipId = 0, slotNum = 0, slotId = 0;
    const equipNodes = [f.get('hero'), ...[1, 2, 3, 4, 5, 6].map((n) => f.get(`equip${n}`))];
    const slotNodes = Array.from({ length: 12 }, (_, k) => f.get(`slot${k + 1}`));

    const equipIdOf = (n: number) => (n === 99 ? save.data.heroId : save.data.equip[n - 1] ?? 0);

    /** unitEquipParsing / unitSlotParsing : icône, sélection, objet, compétence à apprendre. */
    function parse(node: Clip, id: number, selected: boolean, stat?: number) {
      const icon = node.get('icon'), item = node.get('item');
      icon.visible = id > 0;
      icon.alpha = 1;
      item.alpha = 1;
      node.get('select').visible = false;
      item.visible = false;
      if (id > 0) {
        icon.gotoAndStop(id);
        if (selected) node.get('select').visible = true;
        if (stat !== undefined) {
          const a = stat <= 0 ? 0 : stat === 2 ? 0.5 : 1;
          icon.alpha = a;
          item.alpha = a;
        }
        if (save.unit(id).item > 0) item.visible = true;
      }
      node.get('learn').visible = surplusExp(data, save, id);
      node.el.style.cursor = id > 0 ? 'pointer' : '';
    }

    function update() {
      parse(equipNodes[0], save.data.heroId, equipNum === 99);
      for (let n = 1; n <= 6; n++) parse(equipNodes[n], equipIdOf(n), equipNum === n);
      PAGES[page - 1].forEach((id, k) => parse(slotNodes[k], id, slotNum === k + 1, id > 0 ? save.unit(id).stat : 0));
      setText(f, 'page', `Page ${page} / 3`);
      for (const b of ['btn_acc', 'btn_skill', 'btn_equip', 'btn_remove']) f.get(b).visible = false;
      if (equipNum === 99) f.get('btn_acc').visible = f.get('btn_skill').visible = true;
      else if (equipNum > 0) f.get('btn_acc').visible = f.get('btn_skill').visible = f.get('btn_remove').visible = true;
      else if (slotNum > 0) f.get('btn_acc').visible = f.get('btn_skill').visible = f.get('btn_equip').visible = true;
    }

    const selectEquip = (n: number) => {
      equipNum = equipId = 0;
      const id = equipIdOf(n);
      if (id > 0) { equipNum = n; equipId = id; slotNum = slotId = 0; }
      update();
    };
    const selectSlot = (k: number) => {
      slotNum = 0;
      const id = PAGES[page - 1][k - 1];
      if (id > 0 && save.unit(id).stat === 1) { slotNum = k; slotId = id; equipNum = equipId = 0; }
      update();
    };
    const turnPage = (d: number) => {
      page = ((page - 1 + d + 3) % 3) + 1;
      slotNum = slotId = equipNum = equipId = 0;
      update();
    };
    const unitSelected = () => Math.max(equipId, slotId);

    equipNodes[0].onClick(() => selectEquip(99));
    for (let n = 1; n <= 6; n++) equipNodes[n].onClick(() => selectEquip(n));
    slotNodes.forEach((s, k) => s.onClick(() => selectSlot(k + 1)));
    f.get('btn_prev').onClick(() => turnPage(-1));
    f.get('btn_next').onClick(() => turnPage(1));
    f.get('btn_equip').onClick(() => {
      if (slotNum > 0) {
        const free = save.data.equip.indexOf(0);
        if (free >= 0) {
          save.data.equip[free] = slotId;
          save.unit(slotId).stat = 2;
          slotNum = slotId = 0;
        } else messagePop('no equip slot available !');
      }
      update();
    });
    f.get('btn_remove').onClick(() => {
      if (equipId > 0 && equipNum >= 1 && equipNum <= 6) {
        save.data.equip[equipNum - 1] = 0;
        save.unit(equipId).stat = 1;
        equipNum = equipId = 0;
      } else messagePop('empty slot !');
      update();
    });
    f.get('btn_skill').onClick(() => showSkills(unitSelected(), update));
    f.get('btn_acc').onClick(() => showAccessories(unitSelected(), update));
    f.get('btn_help').onClick(showFormationHelp);
    f.get('btn_close').onClick(() => {
      screen.hide(f);
      achievementCheck();
      save.write(); // requestSave
      audio.playBgm('bgm_worldmap');
    });
    update();
    if (!save.data.helpFormation) {
      save.data.helpFormation = 1;
      showFormationHelp();
    }
  }

  function showFormationHelp() {
    const h = flash.create('worldmap_formation_help_mc');
    screen.show(h);
    h.gotoAndPlay(1);
    h.get('btn_close').onClick(() => screen.hide(h));
  }

  /** Statistiques affichées d'une unité (CharTotalStat + unlockAbilityPlayer). */
  function showStats(clip: Clip, unitId: number) {
    const row = data.units.find((u) => u.id === unitId);
    if (!row) return;
    const st = totalStats(data, row, save.bonus(row.name_id));
    setText(clip, 'unit_name', row.name_str);
    setText(clip, 'unit_hp', st.health);
    setText(clip, 'unit_atk', st.attack);
    setText(clip, 'unit_atktype', row.attack_type);
    setText(clip, 'unit_spd', st.pop);
    for (const r of ['strike', 'slash', 'pierce', 'magic']) setText(clip, `unit_${r}`, resistStr(st.resist[r]));
  }

  function unitHeader(clip: Clip, unitId: number) {
    const u = clip.get('unit');
    u.get('icon').gotoAndStop(unitId);
    for (const n of ['select', 'item', 'learn']) u.get(n).visible = false;
  }

  // --- Compétences (WorldMapFormationSkill.as) ----------------------------------------

  function showSkills(unitId: number, onClose: () => void) {
    const row = data.units.find((u) => u.id === unitId);
    if (!row) return;
    const sk = flash.create('worldmap_formation_skill_mc');
    screen.show(sk);
    // CharTotalStat.unlockAbility : les 9 compétences possibles de l'unité
    const abilityIds = row.abilities.map((n) => data.abilities.find((a) => a.name_id === n)?.id ?? 0);
    let slotNum = 0, slotId = 0;
    const nodes = Array.from({ length: 9 }, (_, k) => sk.get(`skill${k + 1}`));

    function update() {
      const learned = save.unit(unitId).abilities;
      unitHeader(sk, unitId);
      setText(sk, 'info', '');
      if (slotNum > 0) {
        const ab = data.abilities.find((a) => a.id === slotId);
        if (ab) setText(sk, 'info', `[${ab.name_str}] ${ab.desc}` + (ab.spell_manacost && /^s_/.test(ab.name_id) ? ` (cost:${ab.spell_manacost}mp)` : ''));
      }
      nodes.forEach((node, k) => {
        const icon = node.get('icon');
        icon.visible = false;
        node.get('select').visible = false;
        icon.alpha = 1;
        setText(node, 'cost', '');
        node.el.style.cursor = '';
        // la 1re compétence de chaque ligne de 3 est toujours accessible, les suivantes après la précédente
        const has = learned[k] ?? 0;
        const prev = k % 3 === 0 ? 999 : learned[k - 1] ?? 0;
        const id = abilityIds[k] ?? 0;
        const ab = data.abilities.find((a) => a.id === id);
        if (has > 0 || prev > 0) {
          if (id > 0) icon.gotoAndStop(id);
          icon.visible = true;
          node.el.style.cursor = 'pointer';
          if (slotNum === k + 1) node.get('select').visible = true;
          if (has > 0) setText(node, 'cost', 'MAX');
          else { icon.alpha = 0.5; setText(node, 'cost', (ab?.rank ?? 0) * 15); }
        }
      });
      showStats(sk, unitId);
      setText(sk, 'exp', `${save.unit(unitId).exp} exp`);
      sk.get('btn_learn').visible = slotNum > 0 && (learned[slotNum - 1] ?? 0) === 0;
    }

    nodes.forEach((node, k) => node.onClick(() => {
      slotNum = slotId = 0;
      if (node.get('icon').visible) { slotNum = k + 1; slotId = abilityIds[k] ?? 0; }
      update();
    }));
    sk.get('btn_learn').onClick(() => {
      if (slotNum <= 0) return;
      const u = save.unit(unitId);
      const cost = (data.abilities.find((a) => a.id === slotId)?.rank ?? 0) * 15;
      if (u.exp >= cost) {
        u.abilities[slotNum - 1] = slotId;
        u.exp = Math.max(u.exp - cost, 0);
        slotNum = slotId = 0;
      } else messagePop('not enough exp!');
      update();
    });
    sk.get('btn_close').onClick(() => { screen.hide(sk); onClose(); });
    update();
  }

  // --- Objets (WorldMapFormationAcc.as) -----------------------------------------------

  function showAccessories(unitId: number, onClose: () => void) {
    const row = data.units.find((u) => u.id === unitId);
    if (!row) return;
    const acc = flash.create('worldmap_formation_acc_mc');
    screen.show(acc);
    let page = 1, equipNum = 0, equipId = 0, slotNum = 0, slotId = 0;
    const slots = Array.from({ length: 12 }, (_, k) => acc.get(`slot${k + 1}`));
    const equip1 = acc.get('equip1');
    // itemGetValue : 0 jamais trouvé, 1 trouvé mais aucun en réserve, n = n - 1 en réserve
    const count = (id: number) => save.data.items[id - 1] ?? 0;
    const setCount = (id: number, v: number) => { save.data.items[id - 1] = Math.min(Math.max(v, 0), 99); };
    const item = (id: number) => data.items.find((it) => it.id === id);
    const abilityOfItem = (id: number) => data.abilities.find((a) => a.name_id === item(id)?.ability_name_id);

    function update() {
      const worn = save.unit(unitId).item;
      unitHeader(acc, unitId);
      const icon = equip1.get('icon');
      icon.visible = worn > 0;
      if (worn > 0) icon.gotoAndStop(worn);
      equip1.get('select').visible = equipNum === 1;
      equip1.el.style.cursor = worn > 0 ? 'pointer' : '';
      slots.forEach((s, k) => {
        const id = (page - 1) * 12 + k + 1;
        const v = count(id);
        const ic = s.get('icon');
        ic.visible = v >= 1;
        ic.alpha = v > 1 ? 1 : 0.3;
        s.get('select').visible = v > 1 && slotNum === k + 1;
        setText(s, 'total', v >= 1 ? v - 1 : '');
        if (v >= 1) ic.gotoAndStop(id);
        s.el.style.cursor = v > 1 ? 'pointer' : '';
      });
      setText(acc, 'page', `Page ${page} / 3`);
      acc.get('btn_equip').visible = equipNum === 0 && slotNum > 0;
      acc.get('btn_remove').visible = equipNum > 0;

      showStats(acc, unitId);
      const cur = item(worn), sel = item(slotId);
      setText(acc, 'unit_info', `${cur?.name_str ?? ''}\n${cur?.desc ?? ''}`);
      setText(acc, 'item_info', sel ? `${sel.name_str}. ${sel.desc}` : '');
      // écarts : getTotalHP / getTotalATK (sans objet) × (bonus de l'objet choisi − bonus de l'objet porté)
      const base = totalStats(data, row!, { abilities: save.unit(unitId).abilities, item: 0 });
      const a0 = abilityOfItem(worn), a1 = abilityOfItem(slotId);
      const dHp = Math.trunc(base.health * (a1?.health_boost ?? 0) - base.health * (a0?.health_boost ?? 0));
      const dAtk = Math.trunc(base.attack * (a1?.damage_mult ?? 0) - base.attack * (a0?.damage_mult ?? 0));
      const dPop = (a1?.pop ?? 0) - (a0?.pop ?? 0);
      const signed = (v: number) => (v === 0 ? '' : v > 0 ? `+${v}` : String(v));
      const none = equipId === 0 && slotId === 0;
      setText(acc, 'add_hp', none ? '' : signed(dHp));
      setText(acc, 'add_atk', none ? '' : signed(dAtk));
      setText(acc, 'add_spd', none ? '' : signed(dPop));
      if (none) setText(acc, 'item_info', '');
    }

    equip1.onClick(() => {
      const worn = save.unit(unitId).item;
      equipId = equipNum = 0;
      if (worn > 0) { equipId = worn; equipNum = 1; slotNum = slotId = 0; }
      update();
    });
    slots.forEach((s, k) => s.onClick(() => {
      slotNum = 0;
      const id = (page - 1) * 12 + k + 1;
      if (count(id) > 1) { slotNum = k + 1; slotId = id; equipId = equipNum = 0; }
      update();
    }));
    acc.get('btn_equip').onClick(() => {
      if (slotNum > 0) {
        const u = save.unit(unitId);
        if (u.item > 0) setCount(u.item, count(u.item) + 1);
        setCount(slotId, count(slotId) - 1);
        u.item = slotId;
        slotNum = slotId = 0;
      }
      update();
    });
    acc.get('btn_remove').onClick(() => {
      if (equipNum > 0) {
        const u = save.unit(unitId);
        if (equipId > 0) {
          u.item = 0;
          setCount(equipId, count(equipId) + 1);
        }
        equipNum = equipId = 0;
      }
      update();
    });
    const turn = (d: number) => { page = ((page - 1 + d + 3) % 3) + 1; slotNum = slotId = 0; update(); };
    acc.get('btn_prev').onClick(() => turn(-1));
    acc.get('btn_next').onClick(() => turn(1));
    acc.get('btn_close').onClick(() => { screen.hide(acc); onClose(); });
    update();
  }

  function applyVolumes() {
    // Réglages d'origine du volume (DataManager : bgm_volume 1, se_volume 3)
    audio.bgmLevel = save.data.bgmVolume;
    audio.sfxLevel = save.data.seVolume;
    audio.applyLevels();
  }

  // Outils de développement : lancer une bataille, aller à un écran, sauvegarde
  if (import.meta.env.DEV) Object.assign(window, {
    __save: save,
    // partie terminée à 100 % pour les 3 héros (niveaux, succès, unités, compétences, objets),
    // enregistrée, puis la page est rechargée
    __finishGame: () => {
      for (const hero of [1, 2, 3]) {
        if (!save.load(hero)) save.equipStarting();
        save.completeAll();
        save.write();
      }
      location.reload();
    },
    __launch: launch,
    __map: showWorldMap,
    __cover: showCover,
    __formation: showFormation,
    __options: showOptions,
    __achievements: showAchievements,
    __credits: showCredits,
    __cutscene: cutscene,
    __screen: () => current,
    __layer: screen,
  });

  applyVolumes();
  showCover();
}

/**
 * WorldMapFormation.testSurplusExp : l'unité a-t-elle assez d'expérience pour apprendre
 * une compétence accessible (la première non apprise de chaque ligne de 3) ?
 */
function surplusExp(data: GameData, save: Save, unitId: number): boolean {
  if (unitId <= 0) return false;
  const row = data.units.find((u) => u.id === unitId);
  if (!row) return false;
  const u = save.unit(unitId);
  for (let line = 0; line < 9; line += 3) {
    for (let k = line; k < line + 3; k++) {
      if ((u.abilities[k] ?? 0) > 0) continue;
      const name = row.abilities[k];
      if (!name) break;
      const ab = data.abilities.find((a) => a.name_id === name);
      if (u.exp >= (ab?.rank ?? 0) * 15) return true;
      break;
    }
  }
  return false;
}

