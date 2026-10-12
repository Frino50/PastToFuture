package Game.System.Battle
{
   public class BattleControlEnemy
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var eWave:*;
      
      private var eWave2:*;
      
      private var eWave3:*;
      
      public function BattleControlEnemy(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
      }
      
      public function destroy() : *
      {
      }
      
      public function init() : *
      {
         this.eWave = new EnemyWave(this.mGF,this.bSys);
         this.eWave2 = new EnemyWave(this.mGF,this.bSys);
         this.eWave3 = new EnemyWave(this.mGF,this.bSys);
         switch(this.bSys.battle_stage)
         {
            case 1:
               this.initStage1();
               break;
            case 2:
               this.initStage2();
               break;
            case 3:
               this.initStage3();
               break;
            case 4:
               this.initStage4();
               break;
            case 5:
               this.initStage5();
               break;
            case 6:
               this.initStage6();
               break;
            case 7:
               this.initStage7();
               break;
            case 8:
               this.initStage8();
               break;
            case 9:
               this.initStage9();
               break;
            case 10:
               this.initStage10();
               break;
            case 11:
               this.initStage11();
               break;
            case 12:
               this.initStage12();
               break;
            case 31:
               this.initExtra1();
               break;
            case 32:
               this.initExtra2();
               break;
            case 33:
               this.initExtra3();
               break;
            case 34:
               this.initExtra4();
               break;
            case 35:
               this.initExtra5();
               break;
            case 36:
               this.initExtra6();
               break;
            case 37:
               this.initExtra7();
               break;
            case 38:
               this.initExtra8();
               break;
            case 51:
               this.initTrial1();
               break;
            case 52:
               this.initTrial2();
               break;
            case 53:
               this.initTrial3();
               break;
            case 54:
               this.initTrial4();
               break;
            case 55:
               this.initTrial5();
               break;
            default:
               this.initStage1();
         }
      }
      
      public function initTutorial() : *
      {
      }
      
      public function initStage1() : *
      {
         this.bSys.battle_stage = 1;
         this.bSys.bgMgr.setupBackground("forest",0);
         this.bSys.bgMgr.setLengthArea(1400);
         this.bSys.charMgr.createEnemyUnit("boss","troll",1300,0,50,2250,90);
         this.bSys.charMgr.createEnemyPortal("portalcave",1000,53,1500,0,"goblin",1);
         this.eWave.init("peon",1,5);
         this.bSys.battle_exp_reward = 15;
         this.bSys.battle_unit_reward = "elf";
         this.bSys.battle_item_reward = "itm_swordcopper";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 1 start .... ");
      }
      
      public function initStage2() : *
      {
         this.bSys.battle_stage = 2;
         this.bSys.bgMgr.setupBackground("forest",0);
         this.bSys.bgMgr.setLengthArea(2000);
         this.bSys.charMgr.createEnemyUnit("boss","wizard",1600,0,50,1900,100);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1500,0,50,1600,50);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1550,0,50,1600,50);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",800,0,50,800,30);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",850,0,50,850,40);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",900,0,50,800,50);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",900);
         this.eWave.init("peon",1,4);
         this.bSys.battle_exp_reward = 20;
         this.bSys.battle_unit_reward = "wizard";
         this.bSys.battle_item_reward = "itm_shieldcopper";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 2 start .... ");
      }
      
      public function initStage3() : *
      {
         this.bSys.battle_stage = 3;
         this.bSys.bgMgr.setupBackground("ruin",2);
         this.bSys.bgMgr.setLengthArea(1400);
         this.bSys.charMgr.createEnemyUnit("boss","beastrider",1300,0,50,3500,190,"poison",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1200,0,50,500,60);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1150,0,50,500,60);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",800,0,100);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",850,0,100);
         this.bSys.charMgr.createEnemyPortal("portalcave",1000,53,1200,0,"goblin",2);
         this.eWave.init("peon",1,4);
         this.bSys.battle_exp_reward = 25;
         this.bSys.battle_unit_reward = "taurus";
         this.bSys.battle_item_reward = "itm_armorcopper";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 3 start .... ");
      }
      
      public function initStage4() : *
      {
         this.bSys.battle_stage = 4;
         this.bSys.bgMgr.setupBackground("sand",0);
         this.bSys.bgMgr.setLengthArea(2000);
         this.bSys.charMgr.createEnemyUnit("boss","anubis",1800,0,50,5000,300,"",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1750,0,50,2500,100);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1700,0,50,2500,100);
         this.bSys.charMgr.createEnemyUnit("unit","valkyrie",1200,0,50,3500,140);
         this.bSys.charMgr.createEnemyUnit("unit","valkyrie",1300,0,50,3500,140);
         this.bSys.charMgr.createEnemyPortal("portalcave",1000,53,1500,0,"goblin",2);
         this.eWave.init("peon",1,3);
         this.bSys.battle_exp_reward = 30;
         this.bSys.battle_unit_reward = "valkyrie";
         this.bSys.battle_item_reward = "itm_swordsilver";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 4 start .... ");
      }
      
      public function initStage5() : *
      {
         this.bSys.battle_stage = 5;
         this.bSys.bgMgr.setupBackground("ice",0);
         this.bSys.bgMgr.setLengthArea(3000);
         this.bSys.charMgr.createEnemyUnit("boss","centaurion",2500,0,50,3500,180,"poison",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","elf",2450,0,50,800,30);
         this.bSys.charMgr.createEnemyUnit("unit","elf",2400,0,50,800,30);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1150,0,50,700,30);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1200,0,50,700,30);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1250,0,50,700,30);
         this.bSys.charMgr.createEnemyUnit("unit","witch",1300,0,50,1500,70);
         this.bSys.charMgr.createEnemyUnit("unit","centaurion",1750,0,50,900,50);
         this.bSys.charMgr.createEnemyUnit("unit","centaurion",1700,0,50,900,50);
         this.bSys.charMgr.createEnemyUnit("object","towerice",2700,0,50,3000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1600,0,50,2000);
         this.bSys.charMgr.createEnemyPortal("portal",1200,53,1500,0,"peon",2);
         this.eWave.init("archer",1,15);
         this.bSys.battle_exp_reward = 35;
         this.bSys.battle_unit_reward = "centaurion";
         this.bSys.battle_item_reward = "itm_shieldsilver";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 5 start .... ");
      }
      
      public function initStage6() : *
      {
         this.bSys.battle_stage = 6;
         this.bSys.bgMgr.setupBackground("village",0);
         this.bSys.bgMgr.setLengthArea(3000);
         this.bSys.charMgr.createEnemyUnit("boss","lamia",2500,0,50,12000,470,"ice",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",2450,0,50,5000,190,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",2400,0,50,5000,190,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","hobbit",1150,0,50,1500,80);
         this.bSys.charMgr.createEnemyUnit("unit","hobbit",1200,0,50,1500,80);
         this.bSys.charMgr.createEnemyUnit("unit","hobbit",1250,0,50,1500,80);
         this.bSys.charMgr.createEnemyUnit("unit","hobbit",1300,0,50,3500,80,"",1.2);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1600,0,50,4000);
         this.bSys.charMgr.createEnemyPortal("portal",1200,53,1500,0,"peon",3);
         this.bSys.battle_exp_reward = 40;
         this.bSys.battle_unit_reward = "hobbit";
         this.bSys.battle_item_reward = "itm_armorsilver";
         this.mGF.soundMgr.playBgmBattle2();
         trace("STAGE 6 start .... ");
      }
      
      public function initStage7() : *
      {
         this.bSys.battle_stage = 7;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(3000);
         this.bSys.charMgr.createEnemyUnit("boss","imp",2600,0,50,9500,350,"fire",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","troll",2250,0,50,6000,220,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","troll",2300,0,50,6000,220,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",1150,0,50,4500,180);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",1200,0,50,4500,180);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",1250,0,50,7500,320,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1300,0,50,3000,80);
         this.bSys.charMgr.createEnemyUnit("object","towerfire",1700,0,50,4000);
         this.bSys.charMgr.createEnemyUnit("object","wall",2350,0,50,9000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1200,53,4500,0,"goblin",2);
         this.bSys.charMgr.createEnemyPortal("portalwarp",2000,53,8000,0,"bomber",2);
         this.eWave.init("goblin",2,3);
         this.bSys.battle_exp_reward = 45;
         this.bSys.battle_unit_reward = "goblin";
         this.bSys.battle_item_reward = "itm_swordgold";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 7 start .... ");
      }
      
      public function initStage8() : *
      {
         this.bSys.battle_stage = 8;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(2000);
         this.bSys.charMgr.createEnemyUnit("boss","phoenix",1800,0,50,45000,250,"fire",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",1050,0,50,6000,240,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",1100,0,50,6000,240,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,1000,90);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1500,0,50,1200,100);
         this.bSys.charMgr.createEnemyUnit("object","altar2",1800,0,50,7000);
         this.eWave.init("brute",2,10);
         this.bSys.battle_exp_reward = 50;
         this.bSys.battle_unit_reward = "troll";
         this.bSys.battle_item_reward = "itm_shieldgold";
         this.mGF.soundMgr.playBgmBattle2();
         trace("STAGE 8 start .... ");
      }
      
      public function initStage9() : *
      {
         this.bSys.battle_stage = 9;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","beastrider",3500,0,50,16500,320,"poison",1.6);
         this.bSys.charMgr.createEnemyUnit("unit","beastrider",3400,0,50,9000,240,"poison",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","beastrider",3300,0,50,9000,240,"poison",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",2700,0,50,1500,190);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1200,0,50,1500,110);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1150,0,50,1500,110);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",1000,0,50,3000);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",950,0,50,3000);
         this.bSys.charMgr.createEnemyUnit("unit","troll",2200,0,50,8000,250,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",2450,0,50,4500,150);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",2500,0,50,5000,150);
         this.bSys.charMgr.createEnemyUnit("object","altar2",1000,0,50,7000);
         this.bSys.charMgr.createEnemyUnit("object","altar2",2700,0,50,8000);
         this.bSys.charMgr.createEnemyUnit("object","wall",2300,0,50,10000);
         this.bSys.charMgr.createEnemyUnit("object","wall",2900,0,50,10000);
         this.bSys.charMgr.createEnemyUnit("object","towerfire",2600,0,50,6000);
         this.eWave.init("goblin",2,4);
         this.eWave2.init("brute",2,10);
         this.bSys.battle_exp_reward = 55;
         this.bSys.battle_unit_reward = "dwarfenginer";
         this.bSys.battle_item_reward = "itm_armorgold";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 9 start .... ");
      }
      
      public function initStage10() : *
      {
         this.bSys.battle_stage = 10;
         this.bSys.bgMgr.setupBackground("ruin",2);
         this.bSys.bgMgr.setLengthArea(1600);
         this.bSys.charMgr.createEnemyUnit("boss","lich",1500,0,50,29000,660,"poison",1.4);
         this.bSys.charMgr.createEnemyUnit("object","altar2",1450,0,50,7000);
         this.bSys.charMgr.createEnemyPortal("portal",1000,53,20000,0,"warrior",3);
         this.bSys.charMgr.createEnemyPortal("portal2",1500,53,30000,0,"warrior",3);
         this.bSys.battle_exp_reward = 60;
         this.bSys.battle_unit_reward = "vampire";
         this.bSys.battle_item_reward = "itm_swordplatinum";
         this.mGF.soundMgr.playBgmBattle();
         this.bSys.x_fog = 3600;
         trace("STAGE 10 start .... ");
      }
      
      public function initStage11() : *
      {
         this.bSys.battle_stage = 11;
         this.bSys.bgMgr.setupBackground("ruin",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","tiger",3500,0,50,18000,290,"poison",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","cavalry",3400,0,50,8000,250,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","cavalry",3300,0,50,8000,250,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","vampire",1200,0,50,1500,200,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","vampire",1150,0,50,1500,200,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","troll",1000,0,50,3000);
         this.bSys.charMgr.createEnemyUnit("unit","troll",950,0,50,3000);
         this.bSys.charMgr.createEnemyUnit("unit","beastrider",2200,0,50,8500,240,"poison",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","beastrider",2150,0,50,8500,230,"poison",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","witch",2450,0,50,1500,150);
         this.bSys.charMgr.createEnemyUnit("unit","witch",2500,0,50,1500,140);
         this.bSys.charMgr.createEnemyUnit("object","wall",2300,0,50,8000);
         this.bSys.charMgr.createEnemyUnit("object","towerfire",2600,0,50,6000);
         this.eWave.init("goblin",2,3);
         this.eWave2.init("cavalry",2,7);
         this.bSys.battle_exp_reward = 65;
         this.bSys.battle_unit_reward = "cavalry";
         this.bSys.battle_item_reward = "itm_shieldplatinum";
         this.mGF.soundMgr.playBgmBattle();
         trace("STAGE 11 start .... ");
      }
      
      public function initStage12() : *
      {
         this.bSys.battle_stage = 12;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","baal",3400,0,50,65000,1150,"fire");
         this.bSys.charMgr.createEnemyUnit("unit","beastrider",3100,0,50,11500,350,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","beastrider",3000,0,50,11500,350,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",3200,0,50,1500,100);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1500,0,50,8000,300,"",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1450,0,50,8000,300,"",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1400,0,50,8000,300,"",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","golem",1600,0,50,11000,380,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",2200,0,50,8000,420,"",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",2450,0,50,1500,200);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",2500,0,50,1500,200);
         this.bSys.charMgr.createEnemyUnit("object","wall",2300,0,50,8000);
         this.bSys.charMgr.createEnemyPortal("portal2",1200,53,4000,0,"cavalry",2);
         this.bSys.charMgr.createEnemyPortal("portal3",3200,53,30000,0,"giant",1);
         this.eWave.init("goblin",3,2);
         this.eWave2.init("brute",3,6);
         this.bSys.x_fog = 3600;
         this.bSys.charMgr.createPlayerUnitNPC("angel",8000,600);
         this.bSys.battle_exp_reward = 70;
         this.bSys.battle_unit_reward = "beastrider";
         this.bSys.battle_item_reward = "itm_armorplatinum";
         this.mGF.soundMgr.playBgmBattle2();
         trace("STAGE 12 start .... ");
      }
      
      public function initExtra1() : *
      {
         this.bSys.battle_stage = 13;
         this.bSys.bgMgr.setupBackground("forest",0);
         this.bSys.bgMgr.setLengthArea(3000);
         this.bSys.charMgr.createEnemyUnit("boss","witch",2800,0,50,5500,1090,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","elf",2450,0,50,2000,230);
         this.bSys.charMgr.createEnemyUnit("unit","elf",2400,0,50,2000,230);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1150,0,50,2000,230);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1200,0,50,2000,230);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1250,0,50,2000,230);
         this.bSys.charMgr.createEnemyUnit("unit","witch",1800,0,50,3000,230);
         this.bSys.charMgr.createEnemyUnit("unit","witch",1850,0,50,3000,230);
         this.bSys.charMgr.createEnemyUnit("unit","witch",2100,0,50,3500,330);
         this.bSys.charMgr.createEnemyUnit("unit","centaurion",1300,0,50,6500,390);
         this.bSys.charMgr.createEnemyUnit("object","wall2",2300,0,50,57000);
         this.bSys.charMgr.createEnemyUnit("object","wall",1000,0,50,27000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1800,0,50,10000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",2000,0,50,10000);
         this.bSys.charMgr.createEnemyUnit("object","altar2",2850,0,50,15000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1200,53,22000,0,"peon",3);
         this.eWave.init("peon",5,2);
         this.eWave2.init("archer",5,5);
         this.eWave3.init("mystic",5,10);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "witch";
         this.bSys.battle_item_reward = "itm_ringmagic";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 1 start .... ");
      }
      
      public function initExtra2() : *
      {
         this.bSys.battle_stage = 14;
         this.bSys.bgMgr.setupBackground("forest",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","vampire",3400,0,50,32000,950,"dark",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","vampire",2450,0,50,15000,330,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","vampire",2400,0,50,15000,330,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","vampire",1150,0,50,15000,230,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","vampire",1200,0,50,15000,230,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","vampire",1250,0,50,15000,230,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","vampire",1300,0,50,19500,400,"dark",1.2);
         this.bSys.charMgr.createEnemyUnit("object","wall",2800,0,50,15000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1600,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerfire",1800,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerice",2000,0,50,14000);
         this.bSys.charMgr.createEnemyPortal("portal",1200,53,12000,0,"peon",3);
         this.bSys.charMgr.createEnemyPortal("portal2",3000,53,15000,0,"mystic",4);
         this.eWave.init("peon",5,2);
         this.eWave2.init("archer",5,5);
         this.eWave3.init("mystic",5,7);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "gorila";
         this.bSys.battle_item_reward = "itm_ringstrike";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 2 start .... ");
      }
      
      public function initExtra3() : *
      {
         this.bSys.battle_stage = 15;
         this.bSys.bgMgr.setupBackground("sand",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","diablos",3000,0,50,93000,1310,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","lamia",2450,0,50,25000,930,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","lamia",2400,0,50,25000,930,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","centaurion",1050,0,50,4000,230);
         this.bSys.charMgr.createEnemyUnit("unit","centaurion",1100,0,50,4000,230);
         this.bSys.charMgr.createEnemyUnit("unit","centaurion",1150,0,50,4000,230);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1600,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",1800,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","anubis",2000,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1600,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1800,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",2000,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","wall",2650,0,50,15000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1200,53,12000,0,"warrior",4);
         this.eWave.init("peon",5,2);
         this.eWave2.init("warrior",5,4);
         this.eWave3.init("archer",5,6);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "anubis";
         this.bSys.battle_item_reward = "itm_ringslash";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 3 start .... ");
      }
      
      public function initExtra4() : *
      {
         this.bSys.battle_stage = 16;
         this.bSys.bgMgr.setupBackground("ice",1);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","dwarf",3000,0,50,71000,1050,"thunder",3);
         this.bSys.charMgr.createEnemyUnit("unit","dwarf",2450,0,50,15000,730,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","dwarf",2400,0,50,15000,730,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","dwarf",1350,0,50,10000,330,"",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","dwarf",1300,0,50,10000,330,"",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","dwarf",1350,0,50,10000,330,"",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1600,0,50,3000,230);
         this.bSys.charMgr.createEnemyUnit("unit","elf",1800,0,50,3000,230);
         this.bSys.charMgr.createEnemyUnit("unit","elf",2000,0,50,3000,230);
         this.bSys.charMgr.createEnemyUnit("object","towerice",1600,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerice",1800,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerice",2000,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","wall",2650,0,50,15000);
         this.bSys.charMgr.createEnemyUnit("object","wall",1550,0,50,15000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1100,53,12000,0,"warrior",4);
         this.eWave.init("peon",4,3);
         this.eWave2.init("warrior",5,5);
         this.eWave3.init("bomber",5,8);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "dwarf";
         this.bSys.battle_item_reward = "itm_ringpierce";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 4 start .... ");
      }
      
      public function initExtra5() : *
      {
         this.bSys.battle_stage = 17;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","dragon",3000,0,50,80000,1410,"fire",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","tank",2450,0,50,10000,630);
         this.bSys.charMgr.createEnemyUnit("unit","tank",2400,0,50,10000,630);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,3000,430);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1400,0,50,3000,430);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,3000,430);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1600,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1800,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",2000,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1600,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",1800,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","towerarrow",2000,0,50,14000);
         this.bSys.charMgr.createEnemyUnit("object","wall",2650,0,50,15000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1200,53,12000,0,"warrior",4);
         this.eWave.init("peon",4,2);
         this.eWave2.init("brute",5,5);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "tank";
         this.bSys.battle_item_reward = "itm_runepoison";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 5 start .... ");
      }
      
      public function initExtra6() : *
      {
         this.bSys.battle_stage = 18;
         this.bSys.bgMgr.setupBackground("sand",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","goblinred",3000,0,50,55000,350,"fire");
         this.bSys.charMgr.createEnemyUnit("unit","goblingreen",2840,0,50,50000,350,"poison");
         this.bSys.charMgr.createEnemyUnit("unit","goblinblue",2860,0,50,40000,350,"ice");
         this.bSys.charMgr.createEnemyUnit("unit","goblinyellow",2880,0,50,30000,350,"thunder");
         this.bSys.charMgr.createEnemyUnit("unit","goblinpink",2900,0,50,25000,350,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2500,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2400,0,50,1,8999,"",1.9);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2300,0,50,1,7999,"",1.8);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2200,0,50,1,6999,"",1.7);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2000,0,50,1,5999,"",1.6);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1800,0,50,1,4999,"",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1600,0,50,1,3999,"",1.4);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1400,0,50,1,2999,"",1.3);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1200,0,50,1,1999,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1000,0,50,1,999,"",1.1);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",800,0,50,1,666,"",1);
         this.eWave.init("peon",4,1);
         this.eWave2.init("bomber",5,2);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "bomber";
         this.bSys.battle_item_reward = "itm_runethunder";
         this.mGF.soundMgr.playBgmBattle3();
         trace("EXTRA 6 start .... ");
      }
      
      public function initExtra7() : *
      {
         this.bSys.battle_stage = 19;
         this.bSys.bgMgr.setupBackground("ice",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","angelevil",3500,0,50,55000,950,"fire",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","lich",2300,0,50,45000,999,"poison",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","lich",2900,0,50,45000,999,"poison",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,4000,430);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1400,0,50,4000,430);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,4000,430);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1600,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1800,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",2000,0,50,5000,630,"",1.2);
         this.bSys.charMgr.createEnemyUnit("object","wall",2650,0,50,15000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1500,53,12000,0,"warrior",4);
         this.eWave.init("peon",4,2);
         this.eWave2.init("mystic",5,7);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "lich";
         this.bSys.battle_item_reward = "itm_runedark";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 7 start .... ");
      }
      
      public function initExtra8() : *
      {
         this.bSys.battle_stage = 20;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","devil",3500,0,50,65000,1150,"fire",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",2950,0,50,5000,999,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",2900,0,50,5000,999,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,3000,430);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1400,0,50,3000,430);
         this.bSys.charMgr.createEnemyUnit("unit","succubus",1450,0,50,3000,430);
         this.bSys.charMgr.createEnemyUnit("unit","lamia",1600,0,50,25000,830,"ice",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","lamia",2000,0,50,25000,830,"ice",1.5);
         this.bSys.charMgr.createEnemyUnit("unit","lamia",2400,0,50,25000,830,"ice",1.5);
         this.bSys.charMgr.createEnemyUnit("object","wall",2650,0,50,15000);
         this.bSys.charMgr.createEnemyPortal("portalcave",1500,53,12000,0,"brute",4);
         this.eWave.init("peon",4,2);
         this.eWave2.init("mystic",5,5);
         this.bSys.battle_exp_reward = 80;
         this.bSys.battle_unit_reward = "succubus";
         this.bSys.battle_item_reward = "itm_runefire";
         this.mGF.soundMgr.playBgmBattle();
         trace("EXTRA 8 start .... ");
      }
      
      public function initTrial1() : *
      {
         this.bSys.battle_stage = 21;
         this.bSys.bgMgr.setupBackground("forest",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","golem",3400,0,50,260000,6450,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",2450,0,50,19000,330,"",1.8);
         this.bSys.charMgr.createEnemyUnit("unit","taurus",2400,0,50,19000,330,"",1.8);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1150,0,50,8000,230);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1200,0,50,8000,230);
         this.bSys.charMgr.createEnemyUnit("unit","gorila",1250,0,50,8000,230);
         this.bSys.charMgr.createEnemyUnit("unit","troll",1300,0,50,26500,490,"",1.5);
         this.bSys.charMgr.createEnemyUnit("object","wall",2700,0,50,35000);
         this.bSys.charMgr.createEnemyPortal("portal",1200,53,22000,0,"peon",3);
         this.bSys.charMgr.createEnemyPortal("portalwarp",3000,53,35000,0,"brute",4);
         this.eWave.init("goblin",5,1);
         this.eWave2.init("peon",5,2);
         this.eWave3.init("brute",5,10);
         this.bSys.battle_exp_reward = 100;
         this.bSys.battle_unit_reward = "lamia";
         this.bSys.battle_item_reward = "itm_runeice";
         this.mGF.soundMgr.playBgmBattle2();
         trace("TRIAL 1 start .... ");
      }
      
      public function initTrial2() : *
      {
         this.bSys.battle_stage = 22;
         this.bSys.bgMgr.setupBackground("ice",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","gaia",3400,0,50,240000,1050,"",1.2);
         this.bSys.charMgr.createEnemyUnit("unit","goblinred",2800,0,50,90000,950,"fire");
         this.bSys.charMgr.createEnemyUnit("unit","goblingreen",2840,0,50,70000,850,"poison");
         this.bSys.charMgr.createEnemyUnit("unit","goblinblue",2860,0,50,60000,750,"ice");
         this.bSys.charMgr.createEnemyUnit("unit","goblinyellow",2880,0,50,50000,650,"thunder");
         this.bSys.charMgr.createEnemyUnit("unit","goblinpink",2900,0,50,40000,550,"dark");
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2500,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2300,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",2100,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1900,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1700,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1500,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1300,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",1100,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",900,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyUnit("unit","bomber",700,0,50,1,9999,"",2);
         this.bSys.charMgr.createEnemyPortal("portal",1200,53,32000,0,"peon",5);
         this.bSys.charMgr.createEnemyPortal("portal2",2000,53,35000,0,"bomber",5);
         this.bSys.charMgr.createEnemyUnit("object","wall2",3200,0,50,20000);
         this.bSys.charMgr.createEnemyUnit("object","castle2",2900,0,50,50000);
         this.eWave.init("peon",5,1);
         this.eWave2.init("bomber",5,4);
         this.eWave3.init("giant",5,10);
         this.bSys.battle_exp_reward = 100;
         this.bSys.battle_unit_reward = "diablos";
         this.bSys.battle_item_reward = "itm_power";
         this.mGF.soundMgr.playBgmBattle3();
         trace("TRIAL 2 start .... ");
      }
      
      public function initTrial3() : *
      {
         this.bSys.battle_stage = 23;
         this.bSys.bgMgr.setupBackground("lava",0);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","baal",3400,0,50,235000,3950,"fire",1);
         this.bSys.charMgr.createEnemyUnit("unit","baal",3200,0,50,65000,1950,"fire",0.8);
         this.bSys.charMgr.createEnemyUnit("unit","baal",3000,0,50,35000,950,"fire",0.5);
         this.bSys.charMgr.createEnemyUnit("unit","baal",2900,0,50,25000,450,"fire",0.3);
         this.bSys.charMgr.createEnemyUnit("object","wall",1800,0,50,35000);
         this.bSys.charMgr.createEnemyPortal("portalhell",2400,53,120000,0,"giant",5);
         this.eWave.init("goblin",5,1);
         this.eWave2.init("goblin",5,3);
         this.eWave3.init("giant",5,7);
         var _loc1_:* = this.bSys.charMgr.createUnitObject("ally","phoenix",1100,"unit");
         _loc1_.setGroup(40);
         _loc1_.setPosition(600,_loc1_.y);
         this.bSys.battle_exp_reward = 100;
         this.bSys.battle_unit_reward = "phoenix";
         this.bSys.battle_item_reward = "itm_guard";
         this.bSys.x_fog = 3600;
         this.mGF.soundMgr.playBgmBattle2();
         trace("TRIAL 3 start .... ");
      }
      
      public function initTrial4() : *
      {
         this.bSys.battle_stage = 24;
         this.bSys.bgMgr.setupBackground("ruin",3);
         this.bSys.bgMgr.setLengthArea(3600);
         this.bSys.charMgr.createEnemyUnit("boss","tigerevil",3400,0,50,158000,1920,"poison",1.6);
         this.bSys.charMgr.createPlayerUnitNPC("angel",25000,1600);
         this.bSys.charMgr.createPlayerUnitNPC("goblinred",9000,900);
         this.bSys.charMgr.createPlayerUnitNPC("goblingreen",9000,850);
         this.bSys.charMgr.createPlayerUnitNPC("goblinblue",9000,820);
         this.bSys.charMgr.createPlayerUnitNPC("goblinyellow",9000,780);
         this.bSys.charMgr.createPlayerUnitNPC("goblinpink",9000,760);
         this.bSys.battle_exp_reward = 100;
         this.bSys.battle_unit_reward = "angel";
         this.bSys.battle_item_reward = "itm_speed";
         this.eWave.init("goblin",1,15);
         this.mGF.soundMgr.playBgmBattle2();
         trace("TRIAL 4 start .... ");
      }
      
      public function initTrial5() : *
      {
         this.bSys.battle_stage = 25;
         this.bSys.bgMgr.setupBackground("ruin",2);
         this.bSys.bgMgr.setLengthArea(1600);
         this.bSys.charMgr.createEnemyUnit("boss","valkyrie",1400,0,50,55000,1900,"dark",1.1);
         this.bSys.battle_exp_reward = 100;
         this.bSys.battle_unit_reward = "";
         this.bSys.battle_item_reward = "itm_guardian";
         this.mGF.soundMgr.playBgmBattle3();
         this.bSys.x_fog = 3600;
         trace("TRIAL 5 start .... ");
      }
      
      public function update() : *
      {
         if(this.mGF.isPaused)
         {
            return;
         }
         if(this.eWave)
         {
            this.eWave.update();
         }
         if(this.eWave2)
         {
            this.eWave2.update();
         }
         if(this.eWave3)
         {
            this.eWave3.update();
         }
      }
   }
}

