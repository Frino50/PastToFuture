package Game.System.GameObject
{
   import Game.System.GameObject.Character.*;
   import Game.System.StatDef.*;
   
   public class CharacterMgr
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      public function CharacterMgr(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
      }
      
      public function destroy() : *
      {
         this.mGF.destroyObjectInContainer(this.mGF.contUNIT);
         this.bSys = null;
         this.mGF = null;
      }
      
      public function init() : *
      {
      }
      
      public function createUnitObject(param1:String = "ally", param2:String = "", param3:int = 0, param4:String = "unit") : Object
      {
         var _loc5_:* = null;
         var _loc6_:* = new CharTotalStat(0);
         var _loc7_:String = param2;
         switch(param2)
         {
            case "heroknight":
               _loc5_ = new heroknight_mc();
               break;
            case "heroqueen":
               _loc5_ = new heroqueen_mc();
               break;
            case "herodemon":
               _loc5_ = new herodemon_mc();
               break;
            case "hobbit":
               _loc5_ = new hobbit_mc();
               break;
            case "dwarf":
               _loc5_ = new dwarf_mc();
               break;
            case "elf":
               _loc5_ = new elf_mc();
               break;
            case "wizard":
               _loc5_ = new wizard_mc();
               break;
            case "valkyrie":
               _loc5_ = new valkyrie_mc();
               break;
            case "cavalry":
               _loc5_ = new cavalry_mc();
               break;
            case "centaurion":
               _loc5_ = new centaurion_mc();
               break;
            case "witch":
               _loc5_ = new witch_mc();
               break;
            case "vampire":
               _loc5_ = new vampire_mc();
               break;
            case "anubis":
               _loc5_ = new anubis_mc();
               break;
            case "goblin":
               _loc5_ = new goblin_mc();
               break;
            case "succubus":
               _loc5_ = new succubus_mc();
               break;
            case "troll":
               _loc5_ = new troll_mc();
               break;
            case "gorila":
               _loc5_ = new gorila_mc();
               break;
            case "beastrider":
               _loc5_ = new beastrider_mc();
               break;
            case "dwarfenginer":
               _loc5_ = new dwarfenginer_mc();
               break;
            case "bomber":
               _loc5_ = new bomber_mc();
               break;
            case "taurus":
               _loc5_ = new taurus_mc();
               break;
            case "tank":
               _loc5_ = new tank_mc();
               break;
            case "angel":
               _loc5_ = new angel_mc();
               break;
            case "gaia":
               _loc5_ = new guardian_mc();
               break;
            case "lamia":
               _loc5_ = new lamia_mc();
               break;
            case "golem":
               _loc5_ = new golem_mc();
               break;
            case "lich":
               _loc5_ = new lich_mc();
               break;
            case "diablos":
               _loc5_ = new diablos_mc();
               break;
            case "dragon":
               _loc5_ = new dragon_mc();
               break;
            case "tiger":
               _loc5_ = new tiger_mc();
               break;
            case "devil":
               _loc5_ = new devil_mc();
               break;
            case "baal":
               _loc5_ = new baal_mc();
               break;
            case "phoenix":
               _loc5_ = new phoenix_mc();
               break;
            case "imp":
               _loc5_ = new imp_mc();
               _loc7_ = "goblin";
               break;
            case "goblinred":
               _loc5_ = new goblin_red_mc();
               _loc7_ = "goblin";
               break;
            case "goblingreen":
               _loc5_ = new goblin_green_mc();
               _loc7_ = "goblin";
               break;
            case "goblinblue":
               _loc5_ = new goblin_blue_mc();
               _loc7_ = "goblin";
               break;
            case "goblinyellow":
               _loc5_ = new goblin_yellow_mc();
               _loc7_ = "goblin";
               break;
            case "goblinpink":
               _loc5_ = new goblin_pink_mc();
               _loc7_ = "goblin";
               break;
            case "tigerevil":
               _loc5_ = new tigerevil_mc();
               _loc7_ = "tiger";
               break;
            case "angelevil":
               _loc5_ = new angelevil_mc();
               _loc7_ = "angel";
               break;
            case "towerarrow":
               _loc5_ = new tower_arrow_mc();
               break;
            case "towerfire":
               _loc5_ = new tower_fire_mc();
               break;
            case "towerice":
               _loc5_ = new tower_ice_mc();
               break;
            case "towerthunder":
               _loc5_ = new tower_thunder_mc();
               break;
            case "wall":
               _loc5_ = new wall_mc();
               break;
            case "wall2":
               _loc5_ = new wall2_mc();
               _loc7_ = "wall";
               break;
            case "castle":
               _loc5_ = new castle_player_mc();
               _loc7_ = "castle";
               break;
            case "castle2":
               _loc5_ = new castle_enemy_mc();
               _loc7_ = "castle";
               break;
            case "altar":
               _loc5_ = new altar_player_mc();
               _loc7_ = "altar";
               break;
            case "altar2":
               _loc5_ = new altar_enemy_mc();
               _loc7_ = "altar";
               break;
            case "portal":
               _loc5_ = new portal_castle_mc();
               _loc7_ = "portal";
               break;
            case "portal2":
               _loc5_ = new portal_castle2_mc();
               _loc7_ = "portal";
               break;
            case "portal3":
               _loc5_ = new portal_castle3_mc();
               _loc7_ = "portal";
               break;
            case "portalcave":
               _loc5_ = new portal_cave_mc();
               _loc7_ = "portal";
               break;
            case "portalhell":
               _loc5_ = new portal_hell_mc();
               _loc7_ = "portal";
               break;
            case "portalwarp":
               _loc5_ = new portal_warp_mc();
               _loc7_ = "portal";
         }
         if(_loc5_)
         {
            _loc6_.initNameID(_loc7_);
            if(param1 == "ally")
            {
               _loc6_.unlockAbilityPlayer(this.mGF.datMgr);
            }
            _loc5_.init(this.mGF,this.bSys,_loc6_,param3,param4,param1);
         }
         return _loc5_;
      }
      
      public function createPlayerUnit(param1:String = "unit", param2:String = "", param3:int = 0, param4:int = 0) : *
      {
         var _loc5_:* = this.createUnitObject("ally",param2,-100,param1);
         _loc5_.setEffect("spawn");
         _loc5_.setGroup(param4);
         _loc5_.commandMove("ally",param4,param3);
      }
      
      public function createPlayerUnitNPC(param1:String = "", param2:int = 0, param3:int = 0, param4:int = 40) : *
      {
         var _loc5_:* = this.createUnitObject("ally",param1,param3,"npc");
         _loc5_.setGroup(param4);
         _loc5_.setHealth(param2);
      }
      
      public function createEnemyUnit(param1:String = "unit", param2:String = "", param3:int = 0, param4:int = 0, param5:int = 0, param6:int = 0, param7:int = 0, param8:String = "", param9:Number = 1) : *
      {
         var _loc10_:* = this.createUnitObject("enemy",param2,param3,param1);
         if(param4 != 0)
         {
            _loc10_.setPosition(_loc10_.x,param4);
         }
         _loc10_.setEffect("spawn");
         _loc10_.setGroup(param5);
         _loc10_.setHealth(param6);
         _loc10_.setAttack(param7);
         _loc10_.setElement(param8);
         _loc10_.setScaleMult(param9);
      }
      
      public function createEnemyPortal(param1:String = "", param2:int = 0, param3:int = 0, param4:int = 0, param5:int = 0, param6:String = "peon", param7:int = 1) : *
      {
         var _loc8_:* = this.createUnitObject("enemy",param1,param2,"object");
         _loc8_.setGroup(param3);
         _loc8_.setHealth(param4);
         _loc8_.setAttack(param5);
         _loc8_.UNIT_SPAWN_NAME = param6;
         _loc8_.UNIT_LEVEL = param7;
      }
      
      public function createEnemyUnitType(param1:String = "", param2:int = 0, param3:int = 0, param4:int = 80) : *
      {
         switch(param1)
         {
            case "hobbit":
               this.createEnemyUnit("unit","hobbit",param2,param3,param4,0,0,"",1);
               break;
            case "hobbit2":
               this.createEnemyUnit("unit","hobbit",param2,param3,param4,100,35,"",1);
               break;
            case "hobbit3":
               this.createEnemyUnit("unit","hobbit",param2,param3,param4,140,50,"",1);
               break;
            case "hobbitX":
               this.createEnemyUnit("unit","hobbit",param2,param3,param4,350,90,"",1.2);
               break;
            case "dwarf":
               this.createEnemyUnit("unit","dwarf",param2,param3,param4,0,0,"",1);
               break;
            case "dwarf2":
               this.createEnemyUnit("unit","dwarf",param2,param3,param4,300,70,"",1);
               break;
            case "dwarf3":
               this.createEnemyUnit("unit","dwarf",param2,param3,param4,350,85,"",1);
               break;
            case "dwarfX":
               this.createEnemyUnit("unit","dwarf",param2,param3,param4,850,150,"",1.2);
               break;
            case "elf":
               this.createEnemyUnit("unit","elf",param2,param3,param4,0,0,"",1);
               break;
            case "elf2":
               this.createEnemyUnit("unit","elf",param2,param3,param4,150,35,"",1);
               break;
            case "elf3":
               this.createEnemyUnit("unit","elf",param2,param3,param4,190,55,"",1);
               break;
            case "wizard":
               this.createEnemyUnit("unit","wizard",param2,param3,param4,0,0,"",1);
               break;
            case "wizard2":
               this.createEnemyUnit("unit","wizard",param2,param3,param4,70,35,"",1);
               break;
            case "wizard3":
               this.createEnemyUnit("unit","wizard",param2,param3,param4,100,55,"",1);
               break;
            case "valkyrie":
               this.createEnemyUnit("unit","valkyrie",param2,param3,param4,0,0,"",1);
               break;
            case "valkyrie2":
               this.createEnemyUnit("unit","valkyrie",param2,param3,param4,370,100,"",1);
               break;
            case "valkyrie3":
               this.createEnemyUnit("unit","valkyrie",param2,param3,param4,440,135,"",1);
               break;
            case "cavalry":
               this.createEnemyUnit("unit","cavalry",param2,param3,param4,0,0,"",1);
               break;
            case "cavalry2":
               this.createEnemyUnit("unit","cavalry",param2,param3,param4,700,80,"",1);
               break;
            case "cavalry3":
               this.createEnemyUnit("unit","cavalry",param2,param3,param4,900,120,"",1);
               break;
            case "centaurion":
               this.createEnemyUnit("unit","centaurion",param2,param3,param4,0,0,"",1);
               break;
            case "centaurion2":
               this.createEnemyUnit("unit","centaurion",param2,param3,param4,300,60,"",1);
               break;
            case "centaurion3":
               this.createEnemyUnit("unit","centaurion",param2,param3,param4,350,80,"",1);
               break;
            case "witch":
               this.createEnemyUnit("unit","witch",param2,param3,param4,0,0,"",1);
               break;
            case "witch2":
               this.createEnemyUnit("unit","witch",param2,param3,param4,100,55,"",1);
               break;
            case "witch3":
               this.createEnemyUnit("unit","witch",param2,param3,param4,150,110,"",1);
               break;
            case "vampire":
               this.createEnemyUnit("unit","vampire",param2,param3,param4,0,0,"",1);
               break;
            case "vampire2":
               this.createEnemyUnit("unit","vampire",param2,param3,param4,180,90,"",1);
               break;
            case "vampire3":
               this.createEnemyUnit("unit","vampire",param2,param3,param4,210,140,"",1);
               break;
            case "anubis":
               this.createEnemyUnit("unit","anubis",param2,param3,param4,0,0,"",1);
               break;
            case "anubis2":
               this.createEnemyUnit("unit","anubis",param2,param3,param4,450,100,"",1);
               break;
            case "anubis3":
               this.createEnemyUnit("unit","anubis",param2,param3,param4,650,120,"",1);
               break;
            case "anubisX":
               this.createEnemyUnit("unit","anubis",param2,param3,param4,1050,200,"",1.2);
               break;
            case "anubisX2":
               this.createEnemyUnit("unit","anubis",param2,param3,param4,2050,400,"",1.5);
               break;
            case "goblin":
               this.createEnemyUnit("unit","goblin",param2,param3,param4,0,0,"",1);
               break;
            case "goblin2":
               this.createEnemyUnit("unit","goblin",param2,param3,param4,90,40,"",1);
               break;
            case "goblin3":
               this.createEnemyUnit("unit","goblin",param2,param3,param4,135,60,"",1);
               break;
            case "goblinX":
               this.createEnemyUnit("unit","goblin",param2,param3,param4,300,100,"",1.2);
               break;
            case "goblinRed":
               this.createEnemyUnit("unit","imp",param2,param3,param4,350,120,"",1);
               break;
            case "goblinRedX":
               this.createEnemyUnit("unit","imp",param2,param3,param4,1250,350,"",1.2);
               break;
            case "succubus":
               this.createEnemyUnit("unit","succubus",param2,param3,param4,0,0,"",1);
               break;
            case "succubus2":
               this.createEnemyUnit("unit","succubus",param2,param3,param4,100,100,"",1);
               break;
            case "succubus3":
               this.createEnemyUnit("unit","succubus",param2,param3,param4,160,140,"",1);
               break;
            case "troll":
               this.createEnemyUnit("unit","troll",param2,param3,param4,0,0,"",1);
               break;
            case "troll2":
               this.createEnemyUnit("unit","troll",param2,param3,param4,400,95,"",1);
               break;
            case "troll3":
               this.createEnemyUnit("unit","troll",param2,param3,param4,520,130,"",1);
               break;
            case "trollX":
               this.createEnemyUnit("unit","troll",param2,param3,param4,1120,130,"",1.2);
               break;
            case "trollX2":
               this.createEnemyUnit("unit","troll",param2,param3,param4,2320,310,"",1.5);
               break;
            case "gorila":
               this.createEnemyUnit("unit","gorila",param2,param3,param4,0,0,"",1);
               break;
            case "gorila2":
               this.createEnemyUnit("unit","gorila",param2,param3,param4,500,100,"",1);
               break;
            case "gorila3":
               this.createEnemyUnit("unit","gorila",param2,param3,param4,600,130,"",1);
               break;
            case "beastrider":
               this.createEnemyUnit("unit","beastrider",param2,param3,param4,0,0,"",1);
               break;
            case "beastrider2":
               this.createEnemyUnit("unit","beastrider",param2,param3,param4,600,110,"",1);
               break;
            case "beastrider3":
               this.createEnemyUnit("unit","beastrider",param2,param3,param4,750,160,"",1);
               break;
            case "beastriderX":
               this.createEnemyUnit("unit","beastrider",param2,param3,param4,1650,330,"",1.2);
               break;
            case "dwarfenginer":
               this.createEnemyUnit("unit","dwarfenginer",param2,param3,param4,0,0,"",1);
               break;
            case "dwarfenginer2":
               this.createEnemyUnit("unit","dwarfenginer",param2,param3,param4,100,50,"",1);
               break;
            case "dwarfenginer3":
               this.createEnemyUnit("unit","dwarfenginer",param2,param3,param4,150,70,"",1);
               break;
            case "bomber":
               this.createEnemyUnit("unit","bomber",param2,param3,param4,0,0,"",1);
               break;
            case "bomber2":
               this.createEnemyUnit("unit","bomber",param2,param3,param4,0,80,"",1);
               break;
            case "bomber3":
               this.createEnemyUnit("unit","bomber",param2,param3,param4,0,120,"",1);
               break;
            case "bomberX":
               this.createEnemyUnit("unit","bomber",param2,param3,param4,0,300,"",1.2);
               break;
            case "bomberX2":
               this.createEnemyUnit("unit","bomber",param2,param3,param4,0,900,"",1.5);
               break;
            case "taurus":
               this.createEnemyUnit("unit","taurus",param2,param3,param4,0,0,"",1);
               break;
            case "taurus2":
               this.createEnemyUnit("unit","taurus",param2,param3,param4,250,80,"",1);
               break;
            case "taurus3":
               this.createEnemyUnit("unit","taurus",param2,param3,param4,300,135,"",1);
               break;
            case "taurusX":
               this.createEnemyUnit("unit","taurus",param2,param3,param4,800,190,"",1.2);
               break;
            case "taurusX2":
               this.createEnemyUnit("unit","taurus",param2,param3,param4,1600,320,"",1.5);
               break;
            case "tank":
               this.createEnemyUnit("unit","tank",param2,param3,param4,0,0,"",1);
               break;
            case "tank2":
               this.createEnemyUnit("unit","tank",param2,param3,param4,650,90,"",1);
               break;
            case "tank3":
               this.createEnemyUnit("unit","tank",param2,param3,param4,800,140,"",1);
               break;
            case "lamia":
               this.createEnemyUnit("unit","lamia",param2,param3,param4,1600,180,"",1);
               break;
            case "lamia2":
               this.createEnemyUnit("unit","lamia",param2,param3,param4,1900,230,"",1);
               break;
            case "lamia3":
               this.createEnemyUnit("unit","lamia",param2,param3,param4,2400,300,"",1);
               break;
            case "lamiaX":
               this.createEnemyUnit("unit","lamia",param2,param3,param4,3000,420,"",1.2);
               break;
            case "golem":
               this.createEnemyUnit("unit","golem",param2,param3,param4,2200,210,"",1);
               break;
            case "golem2":
               this.createEnemyUnit("unit","golem",param2,param3,param4,2800,240,"",1);
               break;
            case "golem2":
               this.createEnemyUnit("unit","golem",param2,param3,param4,3200,320,"",1);
               break;
            case "golemX":
               this.createEnemyUnit("unit","golem",param2,param3,param4,4000,440,"",1.2);
               break;
            case "golemX2":
               this.createEnemyUnit("unit","golem",param2,param3,param4,6000,600,"",1.5);
         }
      }
      
      private function randomEnemyUnit(param1:String = "", param2:String = "", param3:String = "", param4:String = "", param5:String = "") : String
      {
         var _loc6_:Number = Math.random();
         if(_loc6_ <= 0.2)
         {
            return param1;
         }
         if(_loc6_ > 0.2 && _loc6_ <= 0.4)
         {
            return param2;
         }
         if(_loc6_ > 0.4 && _loc6_ <= 0.6)
         {
            return param3;
         }
         if(_loc6_ > 0.6 && _loc6_ <= 0.8)
         {
            return param4;
         }
         return param5;
      }
      
      public function createEnemyUnitWave(param1:String = "peon", param2:int = 1, param3:int = 0, param4:int = 0, param5:int = 90) : *
      {
         if(param1 == "peon")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("hobbit","hobbit","hobbit","goblin","dwarfenginer"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("hobbit","hobbit2","goblin","goblin2","dwarfenginer"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("hobbit2","hobbit2","hobbit3","goblin2","dwarfenginer2"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("hobbit2","hobbit3","goblin2","goblin3","dwarfenginer2"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("hobbit3","hobbitX","goblin","goblinX","dwarfenginer3"),param3,param4,param5);
            }
         }
         else if(param1 == "goblin")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("goblin","goblin","goblin","goblin","goblin2"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("goblin","goblin","goblin2","goblin2","goblin2"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("goblin2","goblin2","goblin2","goblin3","goblin3"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("goblin2","goblin2","goblin3","goblinX","goblinRed"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("goblin3","goblin3","goblinX","goblinRed","goblinRedX"),param3,param4,param5);
            }
         }
         else if(param1 == "mystic")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("vampire","vampire","vampire","wizard","witch"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("vampire","vampire2","succubus","wizard2","witch"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("vampire2","vampire3","succubus2","wizard2","witch2"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("vampire2","vampire3","succubus2","wizard2","witch3"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("vampire3","vampire3","succubus3","wizard3","witch3"),param3,param4,param5);
            }
         }
         else if(param1 == "bomber")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("bomber","bomber","bomber","dwarfenginer","dwarfenginer"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("bomber","bomber2","bomber2","dwarfenginer2","tank"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("bomber2","bomber2","bomber3","dwarfenginer2","dwarfenginer3"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("bomber2","bomber3","bomberX","dwarfenginer3","tank2"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("bomber3","bomberX","bomberX2","bomber3","tank3"),param3,param4,80);
            }
         }
         else if(param1 == "archer")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("elf","elf","elf","centaurion","centaurion"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("elf","elf2","elf2","centaurion","centaurion2"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("elf","elf2","elf3","centaurion2","centaurion2"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("elf2","elf3","elf3","centaurion2","centaurion3"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("elf3","elf3","elf3","centaurion3","centaurion3"),param3,param4,param5);
            }
         }
         else if(param1 == "brute")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurus","taurus","troll","troll","gorila"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurus","taurus2","troll","troll2","gorila"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurus2","taurus2","troll2","troll3","gorila2"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurus2","taurus3","troll3","troll3","gorila2"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurus3","taurusX","troll3","trollX","gorila3"),param3,param4,param5);
            }
         }
         else if(param1 == "cavalry")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("cavalry","cavalry","cavalry","beastrider","beastrider"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("cavalry","cavalry2","cavalry2","beastrider","beastrider2"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("cavalry2","cavalry2","cavalry3","beastrider2","beastrider2"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("cavalry2","cavalry3","cavalry3","beastrider2","beastrider3"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("cavalry3","cavalry3","cavalry3","beastrider3","beastriderX"),param3,param4,param5);
            }
         }
         else if(param1 == "warrior")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("valkyrie","valkyrie","vampire","vampire","anubis"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("valkyrie","valkyrie2","vampire","vampire2","anubis2"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("valkyrie2","valkyrie2","vampire2","anubis2","anubis3"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("valkyrie2","valkyrie3","vampire3","anubis3","anubis3"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("valkyrie3","valkyrie3","anubis3","anubisX","anubisX2"),param3,param4,param5);
            }
         }
         else if(param1 == "giant")
         {
            if(param2 == 1)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurusX","troll3","trollX","golem","lamia"),param3,param4,param5);
            }
            else if(param2 == 2)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurusX","troll3","trollX","golem2","lamia2"),param3,param4,param5);
            }
            else if(param2 == 3)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurusX","troll3","trollX","golem2","lamia2"),param3,param4,param5);
            }
            else if(param2 == 4)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurusX","trollX","trollX2","golem3","lamia3"),param3,param4,param5);
            }
            else if(param2 == 5)
            {
               this.createEnemyUnitType(this.randomEnemyUnit("taurusX2","trollX","trollX2","golem3","golemX"),param3,param4,param5);
            }
         }
      }
      
      public function update() : *
      {
      }
   }
}

