package Game.Manager
{
   import flash.net.SharedObject;
   
   public class DataManager
   {
      
      public var gameVersion:String = "Ver 1.05";
      
      public var saveFileName:String = "EDEF_SAVE";
      
      public var bgm_volume:int = 1;
      
      public var se_volume:int = 1;
      
      public var game_completed:int = 0;
      
      public var game_save_counter:int = 0;
      
      public var stat_money:int = 0;
      
      public var stat_total_battle:int = 0;
      
      public var opt_show_health_bar:int = 1;
      
      public var opt_show_blood:int = 1;
      
      public var help_battle:int = 0;
      
      public var help_formation:int = 0;
      
      public var mission_stage:int = 1;
      
      public var heroknight_competed:int = 0;
      
      public var heroqueen_competed:int = 0;
      
      public var herodemon_competed:int = 0;
      
      public var hero_select_id:int = 1;
      
      public var unit_equip1_id:int = 0;
      
      public var unit_equip2_id:int = 0;
      
      public var unit_equip3_id:int = 0;
      
      public var unit_equip4_id:int = 0;
      
      public var unit_equip5_id:int = 0;
      
      public var unit_equip6_id:int = 0;
      
      public var total_kill:int = 0;
      
      public var unit_heroknight:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_heroqueen:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_herodemon:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_hobbit:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_dwarf:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_elf:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_wizard:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_cavalry:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_valkyrie:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_centaurion:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_witch:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_vampire:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_anubis:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_goblin:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_succubus:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_troll:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_gorila:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_beastrider:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_dwarfenginer:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_bomber:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_taurus:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_tank:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_lamia:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_golem:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_lich:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_tiger:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_phoenix:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_angel:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_gaia:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_diablos:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_dragon:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_devil:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var unit_baal:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var item_inv:String = "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var achiev_stat:String = "0,0,0,0,0,0,0,0,0,0";
      
      public var stage_normal_stat:String = "0,0,0,0,0,0,0,0,0,0,0,0";
      
      public var stage_extra_stat:String = "0,0,0,0,0,0,0,0";
      
      public var stage_trial_stat:String = "0,0,0,0,0";
      
      private var dat_unit_heroknight:*;
      
      private var dat_unit_heroqueen:*;
      
      private var dat_unit_herodemon:*;
      
      private var dat_unit_hobbit:*;
      
      private var dat_unit_dwarf:*;
      
      private var dat_unit_elf:*;
      
      private var dat_unit_wizard:*;
      
      private var dat_unit_cavalry:*;
      
      private var dat_unit_valkyrie:*;
      
      private var dat_unit_centaurion:*;
      
      private var dat_unit_witch:*;
      
      private var dat_unit_vampire:*;
      
      private var dat_unit_anubis:*;
      
      private var dat_unit_goblin:*;
      
      private var dat_unit_succubus:*;
      
      private var dat_unit_troll:*;
      
      private var dat_unit_gorila:*;
      
      private var dat_unit_beastrider:*;
      
      private var dat_unit_dwarfenginer:*;
      
      private var dat_unit_bomber:*;
      
      private var dat_unit_taurus:*;
      
      private var dat_unit_tank:*;
      
      private var dat_unit_lamia:*;
      
      private var dat_unit_golem:*;
      
      private var dat_unit_lich:*;
      
      private var dat_unit_tiger:*;
      
      private var dat_unit_phoenix:*;
      
      private var dat_unit_angel:*;
      
      private var dat_unit_gaia:*;
      
      private var dat_unit_diablos:*;
      
      private var dat_unit_dragon:*;
      
      private var dat_unit_devil:*;
      
      private var dat_unit_baal:*;
      
      private var dat_item_inv:*;
      
      private var dat_achiev_stat:*;
      
      private var dat_stage_normal_stat:*;
      
      private var dat_stage_extra_stat:*;
      
      private var dat_stage_trial_stat:*;
      
      public function DataManager()
      {
         super();
      }
      
      public function resetGameData() : *
      {
         this.bgm_volume = 1;
         this.se_volume = 3;
         this.game_completed = 0;
         this.game_save_counter = 0;
         this.stat_money = 0;
         this.stat_total_battle = 0;
         this.opt_show_health_bar = 1;
         this.opt_show_blood = 1;
         this.help_battle = 0;
         this.help_formation = 0;
         this.achiev_stat = "0,0,0,0,0,0,0,0,0,0";
         this.stage_normal_stat = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.stage_extra_stat = "0,0,0,0,0,0,0,0";
         this.stage_trial_stat = "0,0,0,0,0";
         this.item_inv = "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
         this.mission_stage = 1;
         this.unit_equip1_id = 0;
         this.unit_equip2_id = 0;
         this.unit_equip3_id = 0;
         this.unit_equip4_id = 0;
         this.unit_equip5_id = 0;
         this.unit_equip6_id = 0;
         this.total_kill = 0;
         this.unit_heroknight = "0,0,0,51,0,0,0,0,0,0,0,0";
         this.unit_heroqueen = "0,0,0,59,0,0,0,0,0,0,0,0";
         this.unit_herodemon = "0,0,0,51,0,0,0,0,0,0,0,0";
         this.unit_hobbit = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_dwarf = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_elf = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_wizard = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_cavalry = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_valkyrie = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_centaurion = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_witch = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_vampire = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_anubis = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_goblin = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_succubus = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_troll = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_gorila = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_beastrider = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_dwarfenginer = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_bomber = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_taurus = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_tank = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_lamia = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_golem = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_lich = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_tiger = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_phoenix = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_angel = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_gaia = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_diablos = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_dragon = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_devil = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.unit_baal = "0,0,0,0,0,0,0,0,0,0,0,0";
         this.loadArrayStringData();
         trace(" reset data ... ");
      }
      
      public function cheatMode() : *
      {
         this.stat_money = 900000;
      }
      
      public function getStageClear() : int
      {
         var _loc1_:int = 0;
         var _loc2_:int = 25;
         var _loc3_:int = 0;
         _loc3_ = 0;
         while(_loc3_ < 12)
         {
            if(this.stageGetValue("normal",_loc3_ + 1) >= 1)
            {
               _loc1_++;
            }
            _loc3_++;
         }
         _loc3_ = 0;
         while(_loc3_ < 8)
         {
            if(this.stageGetValue("extra",_loc3_ + 1) >= 1)
            {
               _loc1_++;
            }
            _loc3_++;
         }
         _loc3_ = 0;
         while(_loc3_ < 5)
         {
            if(this.stageGetValue("trial",_loc3_ + 1) >= 1)
            {
               _loc1_++;
            }
            _loc3_++;
         }
         return _loc1_ * 100 / _loc2_;
      }
      
      public function getStageNormalClear() : int
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         _loc2_ = 0;
         while(_loc2_ < 12)
         {
            if(this.stageGetValue("normal",_loc2_ + 1) >= 1)
            {
               _loc1_++;
            }
            _loc2_++;
         }
         return _loc1_;
      }
      
      public function getStageExtraClear() : int
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         _loc2_ = 0;
         while(_loc2_ < 8)
         {
            if(this.stageGetValue("extra",_loc2_ + 1) >= 1)
            {
               _loc1_++;
            }
            _loc2_++;
         }
         return _loc1_;
      }
      
      public function getStageTrialClear() : int
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         _loc2_ = 0;
         while(_loc2_ < 5)
         {
            if(this.stageGetValue("trial",_loc2_ + 1) >= 1)
            {
               _loc1_++;
            }
            _loc2_++;
         }
         return _loc1_;
      }
      
      public function registerTotalKill() : *
      {
         this.total_kill = Math.min(this.total_kill + 1,9999999);
         trace("total kill " + this.total_kill);
      }
      
      public function unitSetValue(param1:int = 1, param2:String = "", param3:int = 0) : *
      {
         var _loc4_:int = 0;
         switch(param2)
         {
            case "stat":
               _loc4_ = 0;
               break;
            case "exp":
               _loc4_ = 1;
               break;
            case "item":
               _loc4_ = 2;
               break;
            case "ability1":
               _loc4_ = 3;
               break;
            case "ability2":
               _loc4_ = 4;
               break;
            case "ability3":
               _loc4_ = 5;
               break;
            case "ability4":
               _loc4_ = 6;
               break;
            case "ability5":
               _loc4_ = 7;
               break;
            case "ability6":
               _loc4_ = 8;
               break;
            case "ability7":
               _loc4_ = 9;
               break;
            case "ability8":
               _loc4_ = 10;
               break;
            case "ability9":
               _loc4_ = 11;
         }
         switch(param1)
         {
            case 1:
               this.dat_unit_heroknight[_loc4_] = param3;
               break;
            case 2:
               this.dat_unit_heroqueen[_loc4_] = param3;
               break;
            case 3:
               this.dat_unit_herodemon[_loc4_] = param3;
               break;
            case 10:
               this.dat_unit_hobbit[_loc4_] = param3;
               break;
            case 11:
               this.dat_unit_dwarf[_loc4_] = param3;
               break;
            case 12:
               this.dat_unit_elf[_loc4_] = param3;
               break;
            case 13:
               this.dat_unit_wizard[_loc4_] = param3;
               break;
            case 14:
               this.dat_unit_valkyrie[_loc4_] = param3;
               break;
            case 15:
               this.dat_unit_cavalry[_loc4_] = param3;
               break;
            case 16:
               this.dat_unit_centaurion[_loc4_] = param3;
               break;
            case 17:
               this.dat_unit_witch[_loc4_] = param3;
               break;
            case 18:
               this.dat_unit_vampire[_loc4_] = param3;
               break;
            case 19:
               this.dat_unit_anubis[_loc4_] = param3;
               break;
            case 20:
               this.dat_unit_goblin[_loc4_] = param3;
               break;
            case 21:
               this.dat_unit_succubus[_loc4_] = param3;
               break;
            case 22:
               this.dat_unit_troll[_loc4_] = param3;
               break;
            case 23:
               this.dat_unit_gorila[_loc4_] = param3;
               break;
            case 24:
               this.dat_unit_beastrider[_loc4_] = param3;
               break;
            case 25:
               this.dat_unit_dwarfenginer[_loc4_] = param3;
               break;
            case 26:
               this.dat_unit_bomber[_loc4_] = param3;
               break;
            case 27:
               this.dat_unit_taurus[_loc4_] = param3;
               break;
            case 28:
               this.dat_unit_tank[_loc4_] = param3;
               break;
            case 50:
               this.dat_unit_lamia[_loc4_] = param3;
               break;
            case 51:
               this.dat_unit_golem[_loc4_] = param3;
               break;
            case 52:
               this.dat_unit_lich[_loc4_] = param3;
               break;
            case 53:
               this.dat_unit_tiger[_loc4_] = param3;
               break;
            case 54:
               this.dat_unit_phoenix[_loc4_] = param3;
               break;
            case 55:
               this.dat_unit_angel[_loc4_] = param3;
               break;
            case 56:
               this.dat_unit_gaia[_loc4_] = param3;
               break;
            case 57:
               this.dat_unit_diablos[_loc4_] = param3;
               break;
            case 58:
               this.dat_unit_dragon[_loc4_] = param3;
               break;
            case 59:
               this.dat_unit_devil[_loc4_] = param3;
               break;
            case 60:
               this.dat_unit_baal[_loc4_] = param3;
         }
      }
      
      public function unitGetValue(param1:int = 1, param2:String = "") : int
      {
         var _loc3_:int = 0;
         switch(param2)
         {
            case "stat":
               _loc3_ = 0;
               break;
            case "exp":
               _loc3_ = 1;
               break;
            case "item":
               _loc3_ = 2;
               break;
            case "ability1":
               _loc3_ = 3;
               break;
            case "ability2":
               _loc3_ = 4;
               break;
            case "ability3":
               _loc3_ = 5;
               break;
            case "ability4":
               _loc3_ = 6;
               break;
            case "ability5":
               _loc3_ = 7;
               break;
            case "ability6":
               _loc3_ = 8;
               break;
            case "ability7":
               _loc3_ = 9;
               break;
            case "ability8":
               _loc3_ = 10;
               break;
            case "ability9":
               _loc3_ = 11;
         }
         var _loc4_:int = 0;
         switch(param1)
         {
            case 1:
               _loc4_ = int(this.dat_unit_heroknight[_loc3_]);
               break;
            case 2:
               _loc4_ = int(this.dat_unit_heroqueen[_loc3_]);
               break;
            case 3:
               _loc4_ = int(this.dat_unit_herodemon[_loc3_]);
               break;
            case 10:
               _loc4_ = int(this.dat_unit_hobbit[_loc3_]);
               break;
            case 11:
               _loc4_ = int(this.dat_unit_dwarf[_loc3_]);
               break;
            case 12:
               _loc4_ = int(this.dat_unit_elf[_loc3_]);
               break;
            case 13:
               _loc4_ = int(this.dat_unit_wizard[_loc3_]);
               break;
            case 14:
               _loc4_ = int(this.dat_unit_valkyrie[_loc3_]);
               break;
            case 15:
               _loc4_ = int(this.dat_unit_cavalry[_loc3_]);
               break;
            case 16:
               _loc4_ = int(this.dat_unit_centaurion[_loc3_]);
               break;
            case 17:
               _loc4_ = int(this.dat_unit_witch[_loc3_]);
               break;
            case 18:
               _loc4_ = int(this.dat_unit_vampire[_loc3_]);
               break;
            case 19:
               _loc4_ = int(this.dat_unit_anubis[_loc3_]);
               break;
            case 20:
               _loc4_ = int(this.dat_unit_goblin[_loc3_]);
               break;
            case 21:
               _loc4_ = int(this.dat_unit_succubus[_loc3_]);
               break;
            case 22:
               _loc4_ = int(this.dat_unit_troll[_loc3_]);
               break;
            case 23:
               _loc4_ = int(this.dat_unit_gorila[_loc3_]);
               break;
            case 24:
               _loc4_ = int(this.dat_unit_beastrider[_loc3_]);
               break;
            case 25:
               _loc4_ = int(this.dat_unit_dwarfenginer[_loc3_]);
               break;
            case 26:
               _loc4_ = int(this.dat_unit_bomber[_loc3_]);
               break;
            case 27:
               _loc4_ = int(this.dat_unit_taurus[_loc3_]);
               break;
            case 28:
               _loc4_ = int(this.dat_unit_tank[_loc3_]);
               break;
            case 50:
               _loc4_ = int(this.dat_unit_lamia[_loc3_]);
               break;
            case 51:
               _loc4_ = int(this.dat_unit_golem[_loc3_]);
               break;
            case 52:
               _loc4_ = int(this.dat_unit_lich[_loc3_]);
               break;
            case 53:
               _loc4_ = int(this.dat_unit_tiger[_loc3_]);
               break;
            case 54:
               _loc4_ = int(this.dat_unit_phoenix[_loc3_]);
               break;
            case 55:
               _loc4_ = int(this.dat_unit_angel[_loc3_]);
               break;
            case 56:
               _loc4_ = int(this.dat_unit_gaia[_loc3_]);
               break;
            case 57:
               _loc4_ = int(this.dat_unit_diablos[_loc3_]);
               break;
            case 58:
               _loc4_ = int(this.dat_unit_dragon[_loc3_]);
               break;
            case 59:
               _loc4_ = int(this.dat_unit_devil[_loc3_]);
               break;
            case 60:
               _loc4_ = int(this.dat_unit_baal[_loc3_]);
         }
         return _loc4_;
      }
      
      public function itemSetValue(param1:int = 0, param2:int = 0) : *
      {
         if(param1 < this.item_inv.length)
         {
            this.dat_item_inv[param1 - 1] = param2;
         }
      }
      
      public function itemGetValue(param1:int = 0) : int
      {
         if(param1 < this.item_inv.length)
         {
            return this.dat_item_inv[param1 - 1];
         }
         return 0;
      }
      
      public function getItemArray() : Object
      {
         return this.dat_item_inv;
      }
      
      public function achievSetValue(param1:int = 0, param2:int = 0) : *
      {
         if(param1 < this.achiev_stat.length)
         {
            this.dat_achiev_stat[param1 - 1] = param2;
         }
      }
      
      public function achievGetValue(param1:int = 0) : int
      {
         if(param1 < this.achiev_stat.length)
         {
            return this.dat_achiev_stat[param1 - 1];
         }
         return 0;
      }
      
      private function stageNormalSetValue(param1:int = 0, param2:int = 0) : *
      {
         if(param1 < this.stage_normal_stat.length)
         {
            this.dat_stage_normal_stat[param1 - 1] = param2;
         }
      }
      
      private function stageNormalGetValue(param1:int = 0) : int
      {
         if(param1 < this.stage_normal_stat.length)
         {
            return this.dat_stage_normal_stat[param1 - 1];
         }
         return 0;
      }
      
      private function stageExtraSetValue(param1:int = 0, param2:int = 0) : *
      {
         if(param1 < this.stage_extra_stat.length)
         {
            this.dat_stage_extra_stat[param1 - 1] = param2;
         }
      }
      
      private function stageExtraGetValue(param1:int = 0) : int
      {
         if(param1 < this.stage_extra_stat.length)
         {
            return this.dat_stage_extra_stat[param1 - 1];
         }
         return 0;
      }
      
      private function stageTrialSetValue(param1:int = 0, param2:int = 0) : *
      {
         if(param1 < this.stage_trial_stat.length)
         {
            this.dat_stage_trial_stat[param1 - 1] = param2;
         }
      }
      
      private function stageTrialGetValue(param1:int = 0) : int
      {
         if(param1 < this.stage_trial_stat.length)
         {
            return this.dat_stage_trial_stat[param1 - 1];
         }
         return 0;
      }
      
      public function stageSetValue(param1:String = "normal", param2:int = 0, param3:int = 0) : *
      {
         if(param1 == "extra")
         {
            this.stageExtraSetValue(param2,param3);
         }
         else if(param1 == "trial")
         {
            this.stageTrialSetValue(param2,param3);
         }
         else
         {
            this.stageNormalSetValue(param2,param3);
         }
      }
      
      public function stageGetValue(param1:String = "normal", param2:int = 0) : int
      {
         if(param1 == "extra")
         {
            return this.stageExtraGetValue(param2);
         }
         if(param1 == "trial")
         {
            return this.stageTrialGetValue(param2);
         }
         return this.stageNormalGetValue(param2);
      }
      
      private function parseSetIntValue(param1:String = "", param2:int = 1, param3:int = 0) : String
      {
         var _loc8_:int = 0;
         var _loc4_:String = param1;
         var _loc5_:* = _loc4_.split(",");
         var _loc6_:String = "";
         var _loc7_:int = (_loc4_.length + 1) * 0.5;
         if(_loc7_ >= param2)
         {
            _loc5_[param2 - 1] = String(param3);
            _loc8_ = 0;
            _loc8_ = 0;
            while(_loc8_ < _loc7_)
            {
               _loc6_ += _loc5_[_loc8_];
               if(_loc8_ < _loc7_ - 1)
               {
                  _loc6_ += String(",");
               }
               _loc8_++;
            }
         }
         if(_loc6_ == "")
         {
            return _loc4_;
         }
         return _loc6_;
      }
      
      private function parseGetIntValue(param1:String = "", param2:int = 1) : int
      {
         var _loc5_:* = undefined;
         var _loc6_:int = 0;
         trace(param1 + "  ID" + param2);
         var _loc3_:String = param1;
         var _loc4_:int = (_loc3_.length + 1) * 0.5;
         if(_loc4_ >= param2)
         {
            _loc5_ = _loc3_.split(",");
            return int(_loc5_[param2 - 1]);
         }
         return 0;
      }
      
      public function getTotalUnitUnlock() : int
      {
         var _loc1_:int = 0;
         if(this.dat_unit_hobbit[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_dwarf[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_elf[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_wizard[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_cavalry[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_valkyrie[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_centaurion[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_witch[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_vampire[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_anubis[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_goblin[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_succubus[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_troll[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_gorila[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_beastrider[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_dwarfenginer[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_bomber[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_taurus[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_tank[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_lamia[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_golem[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_lich[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_tiger[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_phoenix[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_angel[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_gaia[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_diablos[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_dragon[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_devil[0] > 0)
         {
            _loc1_++;
         }
         if(this.dat_unit_baal[0] > 0)
         {
            _loc1_++;
         }
         return _loc1_;
      }
      
      public function achievementUpdate() : int
      {
         if(this.stageGetValue("normal",6) > 0)
         {
            if(this.dat_achiev_stat[0] <= 0)
            {
               this.dat_achiev_stat[0] = 2;
               this.itemSetValue(29,2);
               return 1;
            }
         }
         if(this.stageGetValue("normal",12) > 0)
         {
            if(this.dat_achiev_stat[1] <= 0)
            {
               this.dat_achiev_stat[1] = 2;
               this.itemSetValue(26,2);
               return 2;
            }
         }
         if(this.stageGetValue("extra",1) > 0 && this.stageGetValue("extra",2) > 0 && this.stageGetValue("extra",3) > 0 && this.stageGetValue("extra",4) > 0 && this.stageGetValue("extra",5) > 0 && this.stageGetValue("extra",6) > 0 && this.stageGetValue("extra",7) > 0 && this.stageGetValue("extra",8) > 0)
         {
            if(this.dat_achiev_stat[2] <= 0)
            {
               this.dat_achiev_stat[2] = 2;
               if(this.dat_unit_dragon[0] <= 0)
               {
                  this.dat_unit_dragon[0] = 1;
               }
               return 3;
            }
         }
         if(this.stageGetValue("trial",1) > 0 && this.stageGetValue("trial",2) > 0 && this.stageGetValue("trial",3) > 0 && this.stageGetValue("trial",4) > 0 && this.stageGetValue("trial",5) > 0)
         {
            if(this.dat_achiev_stat[3] <= 0)
            {
               this.dat_achiev_stat[3] = 2;
               if(this.dat_unit_baal[0] <= 0)
               {
                  this.dat_unit_baal[0] = 1;
               }
               return 4;
            }
         }
         if(this.total_kill >= 5000)
         {
            if(this.dat_achiev_stat[4] <= 0)
            {
               this.dat_achiev_stat[4] = 2;
               if(this.dat_unit_tiger[0] <= 0)
               {
                  this.dat_unit_tiger[0] = 1;
               }
               return 5;
            }
         }
         var _loc1_:Boolean = this.unitGetValue(1,"ability1") > 0 && this.unitGetValue(1,"ability2") > 0 && this.unitGetValue(1,"ability3") > 0 && this.unitGetValue(1,"ability4") > 0 && this.unitGetValue(1,"ability5") > 0 && this.unitGetValue(1,"ability6") > 0 && this.unitGetValue(1,"ability7") > 0 && this.unitGetValue(1,"ability8") > 0 && this.unitGetValue(1,"ability9") > 0;
         var _loc2_:Boolean = this.unitGetValue(2,"ability1") > 0 && this.unitGetValue(2,"ability2") > 0 && this.unitGetValue(2,"ability3") > 0 && this.unitGetValue(2,"ability4") > 0 && this.unitGetValue(2,"ability5") > 0 && this.unitGetValue(2,"ability6") > 0 && this.unitGetValue(2,"ability7") > 0 && this.unitGetValue(2,"ability8") > 0 && this.unitGetValue(2,"ability9") > 0;
         var _loc3_:Boolean = this.unitGetValue(3,"ability1") > 0 && this.unitGetValue(3,"ability2") > 0 && this.unitGetValue(3,"ability3") > 0 && this.unitGetValue(3,"ability4") > 0 && this.unitGetValue(3,"ability5") > 0 && this.unitGetValue(3,"ability6") > 0 && this.unitGetValue(3,"ability7") > 0 && this.unitGetValue(3,"ability8") > 0 && this.unitGetValue(3,"ability9") > 0;
         if(this.hero_select_id == 1 && _loc1_ || this.hero_select_id == 2 && _loc2_ || this.hero_select_id == 3 && _loc3_)
         {
            if(this.dat_achiev_stat[5] <= 0)
            {
               this.dat_achiev_stat[5] = 2;
               if(this.dat_unit_golem[0] <= 0)
               {
                  this.dat_unit_golem[0] = 1;
               }
               return 6;
            }
         }
         if(this.stageTrialGetValue(3) > 0)
         {
            if(this.dat_achiev_stat[6] <= 0)
            {
               this.dat_achiev_stat[6] = 2;
               if(this.dat_unit_gaia[0] <= 0)
               {
                  this.dat_unit_gaia[0] = 1;
               }
               return 7;
            }
         }
         if(this.stageTrialGetValue(5) > 0)
         {
            if(this.dat_achiev_stat[7] <= 0)
            {
               this.dat_achiev_stat[7] = 2;
               if(this.dat_unit_devil[0] <= 0)
               {
                  this.dat_unit_devil[0] = 1;
               }
               return 8;
            }
         }
         if(this.getTotalUnitUnlock() >= 20)
         {
            if(this.dat_achiev_stat[8] <= 0)
            {
               this.dat_achiev_stat[8] = 2;
               this.itemSetValue(25,2);
               return 9;
            }
         }
         if(this.getTotalUnitUnlock() >= 30)
         {
            if(this.dat_achiev_stat[9] <= 0)
            {
               this.dat_achiev_stat[9] = 2;
               this.itemSetValue(30,2);
               return 10;
            }
         }
         return 0;
      }
      
      private function mergeArrayString(param1:*) : String
      {
         var _loc2_:String = "";
         var _loc3_:int = 0;
         _loc3_ = 0;
         while(_loc3_ < param1.length)
         {
            _loc2_ += String(param1[_loc3_]);
            if(_loc3_ < param1.length - 1)
            {
               _loc2_ += String(",");
            }
            _loc3_++;
         }
         return _loc2_;
      }
      
      private function saveArrayStringData() : *
      {
         this.unit_heroknight = this.mergeArrayString(this.dat_unit_heroknight);
         this.unit_heroqueen = this.mergeArrayString(this.dat_unit_heroqueen);
         this.unit_herodemon = this.mergeArrayString(this.dat_unit_herodemon);
         this.unit_hobbit = this.mergeArrayString(this.dat_unit_hobbit);
         this.unit_dwarf = this.mergeArrayString(this.dat_unit_dwarf);
         this.unit_elf = this.mergeArrayString(this.dat_unit_elf);
         this.unit_wizard = this.mergeArrayString(this.dat_unit_wizard);
         this.unit_cavalry = this.mergeArrayString(this.dat_unit_cavalry);
         this.unit_valkyrie = this.mergeArrayString(this.dat_unit_valkyrie);
         this.unit_centaurion = this.mergeArrayString(this.dat_unit_centaurion);
         this.unit_witch = this.mergeArrayString(this.dat_unit_witch);
         this.unit_vampire = this.mergeArrayString(this.dat_unit_vampire);
         this.unit_anubis = this.mergeArrayString(this.dat_unit_anubis);
         this.unit_goblin = this.mergeArrayString(this.dat_unit_goblin);
         this.unit_succubus = this.mergeArrayString(this.dat_unit_succubus);
         this.unit_troll = this.mergeArrayString(this.dat_unit_troll);
         this.unit_gorila = this.mergeArrayString(this.dat_unit_gorila);
         this.unit_beastrider = this.mergeArrayString(this.dat_unit_beastrider);
         this.unit_dwarfenginer = this.mergeArrayString(this.dat_unit_dwarfenginer);
         this.unit_bomber = this.mergeArrayString(this.dat_unit_bomber);
         this.unit_taurus = this.mergeArrayString(this.dat_unit_taurus);
         this.unit_tank = this.mergeArrayString(this.dat_unit_tank);
         this.unit_lamia = this.mergeArrayString(this.dat_unit_lamia);
         this.unit_golem = this.mergeArrayString(this.dat_unit_golem);
         this.unit_lich = this.mergeArrayString(this.dat_unit_lich);
         this.unit_tiger = this.mergeArrayString(this.dat_unit_tiger);
         this.unit_phoenix = this.mergeArrayString(this.dat_unit_phoenix);
         this.unit_angel = this.mergeArrayString(this.dat_unit_angel);
         this.unit_gaia = this.mergeArrayString(this.dat_unit_gaia);
         this.unit_diablos = this.mergeArrayString(this.dat_unit_diablos);
         this.unit_dragon = this.mergeArrayString(this.dat_unit_dragon);
         this.unit_devil = this.mergeArrayString(this.dat_unit_devil);
         this.unit_baal = this.mergeArrayString(this.dat_unit_baal);
         this.item_inv = this.mergeArrayString(this.dat_item_inv);
         this.achiev_stat = this.mergeArrayString(this.dat_achiev_stat);
         this.stage_normal_stat = this.mergeArrayString(this.dat_stage_normal_stat);
         this.stage_extra_stat = this.mergeArrayString(this.dat_stage_extra_stat);
         this.stage_trial_stat = this.mergeArrayString(this.dat_stage_trial_stat);
      }
      
      private function loadArrayStringData() : *
      {
         this.dat_unit_heroknight = this.unit_heroknight.split(",");
         this.dat_unit_heroqueen = this.unit_heroqueen.split(",");
         this.dat_unit_herodemon = this.unit_herodemon.split(",");
         this.dat_unit_hobbit = this.unit_hobbit.split(",");
         this.dat_unit_dwarf = this.unit_dwarf.split(",");
         this.dat_unit_elf = this.unit_elf.split(",");
         this.dat_unit_wizard = this.unit_wizard.split(",");
         this.dat_unit_cavalry = this.unit_cavalry.split(",");
         this.dat_unit_valkyrie = this.unit_valkyrie.split(",");
         this.dat_unit_centaurion = this.unit_centaurion.split(",");
         this.dat_unit_witch = this.unit_witch.split(",");
         this.dat_unit_vampire = this.unit_vampire.split(",");
         this.dat_unit_anubis = this.unit_anubis.split(",");
         this.dat_unit_goblin = this.unit_goblin.split(",");
         this.dat_unit_succubus = this.unit_succubus.split(",");
         this.dat_unit_troll = this.unit_troll.split(",");
         this.dat_unit_gorila = this.unit_gorila.split(",");
         this.dat_unit_beastrider = this.unit_beastrider.split(",");
         this.dat_unit_dwarfenginer = this.unit_dwarfenginer.split(",");
         this.dat_unit_bomber = this.unit_bomber.split(",");
         this.dat_unit_taurus = this.unit_taurus.split(",");
         this.dat_unit_tank = this.unit_tank.split(",");
         this.dat_unit_lamia = this.unit_lamia.split(",");
         this.dat_unit_golem = this.unit_golem.split(",");
         this.dat_unit_lich = this.unit_lich.split(",");
         this.dat_unit_tiger = this.unit_tiger.split(",");
         this.dat_unit_phoenix = this.unit_phoenix.split(",");
         this.dat_unit_angel = this.unit_angel.split(",");
         this.dat_unit_gaia = this.unit_gaia.split(",");
         this.dat_unit_diablos = this.unit_diablos.split(",");
         this.dat_unit_dragon = this.unit_dragon.split(",");
         this.dat_unit_devil = this.unit_devil.split(",");
         this.dat_unit_baal = this.unit_baal.split(",");
         this.dat_item_inv = this.item_inv.split(",");
         this.dat_achiev_stat = this.achiev_stat.split(",");
         this.dat_stage_normal_stat = this.stage_normal_stat.split(",");
         this.dat_stage_extra_stat = this.stage_extra_stat.split(",");
         this.dat_stage_trial_stat = this.stage_trial_stat.split(",");
      }
      
      public function saveData() : *
      {
         var _loc1_:SharedObject = SharedObject.getLocal(this.saveFileName);
         this.saveArrayStringData();
         _loc1_.data.game_save_counter = new int(Math.min(this.game_save_counter + 1,99));
         _loc1_.data.game_completed = new int(this.game_completed);
         _loc1_.data.bgm_volume = new Number(this.bgm_volume);
         _loc1_.data.se_volume = new Number(this.se_volume);
         _loc1_.data.stat_money = new int(this.stat_money);
         _loc1_.data.stat_total_battle = new int(this.stat_total_battle);
         _loc1_.data.opt_show_health_bar = new int(this.opt_show_health_bar);
         _loc1_.data.opt_show_blood = new int(this.opt_show_blood);
         _loc1_.data.help_battle = new int(this.help_battle);
         _loc1_.data.help_formation = new int(this.help_formation);
         _loc1_.data.mission_stage = new int(this.mission_stage);
         _loc1_.data.heroknight_competed = new int(this.heroknight_competed);
         _loc1_.data.heroqueen_competed = new int(this.heroqueen_competed);
         _loc1_.data.herodemon_competed = new int(this.herodemon_competed);
         _loc1_.data.hero_select_id = new int(this.hero_select_id);
         _loc1_.data.unit_equip1_id = new int(this.unit_equip1_id);
         _loc1_.data.unit_equip2_id = new int(this.unit_equip2_id);
         _loc1_.data.unit_equip3_id = new int(this.unit_equip3_id);
         _loc1_.data.unit_equip4_id = new int(this.unit_equip4_id);
         _loc1_.data.unit_equip5_id = new int(this.unit_equip5_id);
         _loc1_.data.unit_equip6_id = new int(this.unit_equip6_id);
         _loc1_.data.total_kill = new int(this.total_kill);
         _loc1_.data.unit_heroknight = new String(this.unit_heroknight);
         _loc1_.data.unit_heroqueen = new String(this.unit_heroqueen);
         _loc1_.data.unit_herodemon = new String(this.unit_herodemon);
         _loc1_.data.unit_hobbit = new String(this.unit_hobbit);
         _loc1_.data.unit_dwarf = new String(this.unit_dwarf);
         _loc1_.data.unit_elf = new String(this.unit_elf);
         _loc1_.data.unit_wizard = new String(this.unit_wizard);
         _loc1_.data.unit_cavalry = new String(this.unit_cavalry);
         _loc1_.data.unit_valkyrie = new String(this.unit_valkyrie);
         _loc1_.data.unit_centaurion = new String(this.unit_centaurion);
         _loc1_.data.unit_witch = new String(this.unit_witch);
         _loc1_.data.unit_vampire = new String(this.unit_vampire);
         _loc1_.data.unit_anubis = new String(this.unit_anubis);
         _loc1_.data.unit_goblin = new String(this.unit_goblin);
         _loc1_.data.unit_succubus = new String(this.unit_succubus);
         _loc1_.data.unit_troll = new String(this.unit_troll);
         _loc1_.data.unit_gorila = new String(this.unit_gorila);
         _loc1_.data.unit_beastrider = new String(this.unit_beastrider);
         _loc1_.data.unit_dwarfenginer = new String(this.unit_dwarfenginer);
         _loc1_.data.unit_bomber = new String(this.unit_bomber);
         _loc1_.data.unit_taurus = new String(this.unit_taurus);
         _loc1_.data.unit_tank = new String(this.unit_tank);
         _loc1_.data.unit_lamia = new String(this.unit_lamia);
         _loc1_.data.unit_golem = new String(this.unit_golem);
         _loc1_.data.unit_lich = new String(this.unit_lich);
         _loc1_.data.unit_tiger = new String(this.unit_tiger);
         _loc1_.data.unit_phoenix = new String(this.unit_phoenix);
         _loc1_.data.unit_angel = new String(this.unit_angel);
         _loc1_.data.unit_gaia = new String(this.unit_gaia);
         _loc1_.data.unit_diablos = new String(this.unit_diablos);
         _loc1_.data.unit_dragon = new String(this.unit_dragon);
         _loc1_.data.unit_devil = new String(this.unit_devil);
         _loc1_.data.unit_baal = new String(this.unit_baal);
         _loc1_.data.item_inv = new String(this.item_inv);
         _loc1_.data.achiev_stat = new String(this.achiev_stat);
         _loc1_.data.stage_normal_stat = new String(this.stage_normal_stat);
         _loc1_.data.stage_extra_stat = new String(this.stage_extra_stat);
         _loc1_.data.stage_trial_stat = new String(this.stage_trial_stat);
         _loc1_.flush();
         trace("save data ..... ok");
      }
      
      public function loadData() : Boolean
      {
         var _loc1_:SharedObject = SharedObject.getLocal(this.saveFileName);
         this.game_save_counter = _loc1_.data.game_save_counter;
         if(this.game_save_counter <= 0)
         {
            trace("load data .... failed !!");
            return false;
         }
         this.game_completed = _loc1_.data.game_completed;
         this.bgm_volume = _loc1_.data.bgm_volume;
         this.se_volume = _loc1_.data.se_volume;
         this.stat_money = _loc1_.data.stat_money;
         this.stat_total_battle = _loc1_.data.stat_total_battle;
         this.opt_show_health_bar = _loc1_.data.opt_show_health_bar;
         this.opt_show_blood = _loc1_.data.opt_show_blood;
         this.help_battle = _loc1_.data.help_battle;
         this.help_formation = _loc1_.data.help_formation;
         this.mission_stage = _loc1_.data.mission_stage;
         this.heroknight_competed = _loc1_.data.heroknight_competed;
         this.heroqueen_competed = _loc1_.data.heroqueen_competed;
         this.herodemon_competed = _loc1_.data.herodemon_competed;
         this.hero_select_id = _loc1_.data.hero_select_id;
         this.unit_equip1_id = _loc1_.data.unit_equip1_id;
         this.unit_equip2_id = _loc1_.data.unit_equip2_id;
         this.unit_equip3_id = _loc1_.data.unit_equip3_id;
         this.unit_equip4_id = _loc1_.data.unit_equip4_id;
         this.unit_equip5_id = _loc1_.data.unit_equip5_id;
         this.unit_equip6_id = _loc1_.data.unit_equip6_id;
         this.total_kill = _loc1_.data.total_kill;
         this.unit_heroknight = _loc1_.data.unit_heroknight;
         this.unit_heroqueen = _loc1_.data.unit_heroqueen;
         this.unit_herodemon = _loc1_.data.unit_herodemon;
         this.unit_hobbit = _loc1_.data.unit_hobbit;
         this.unit_dwarf = _loc1_.data.unit_dwarf;
         this.unit_elf = _loc1_.data.unit_elf;
         this.unit_wizard = _loc1_.data.unit_wizard;
         this.unit_cavalry = _loc1_.data.unit_cavalry;
         this.unit_valkyrie = _loc1_.data.unit_valkyrie;
         this.unit_centaurion = _loc1_.data.unit_centaurion;
         this.unit_witch = _loc1_.data.unit_witch;
         this.unit_vampire = _loc1_.data.unit_vampire;
         this.unit_anubis = _loc1_.data.unit_anubis;
         this.unit_goblin = _loc1_.data.unit_goblin;
         this.unit_succubus = _loc1_.data.unit_succubus;
         this.unit_troll = _loc1_.data.unit_troll;
         this.unit_gorila = _loc1_.data.unit_gorila;
         this.unit_beastrider = _loc1_.data.unit_beastrider;
         this.unit_dwarfenginer = _loc1_.data.unit_dwarfenginer;
         this.unit_bomber = _loc1_.data.unit_bomber;
         this.unit_taurus = _loc1_.data.unit_taurus;
         this.unit_tank = _loc1_.data.unit_tank;
         this.unit_lamia = _loc1_.data.unit_lamia;
         this.unit_golem = _loc1_.data.unit_golem;
         this.unit_lich = _loc1_.data.unit_lich;
         this.unit_tiger = _loc1_.data.unit_tiger;
         this.unit_phoenix = _loc1_.data.unit_phoenix;
         this.unit_angel = _loc1_.data.unit_angel;
         this.unit_gaia = _loc1_.data.unit_gaia;
         this.unit_diablos = _loc1_.data.unit_diablos;
         this.unit_dragon = _loc1_.data.unit_dragon;
         this.unit_devil = _loc1_.data.unit_devil;
         this.unit_baal = _loc1_.data.unit_baal;
         this.item_inv = _loc1_.data.item_inv;
         this.achiev_stat = _loc1_.data.achiev_stat;
         this.stage_normal_stat = _loc1_.data.stage_normal_stat;
         this.stage_extra_stat = _loc1_.data.stage_extra_stat;
         this.stage_trial_stat = _loc1_.data.stage_trial_stat;
         this.loadArrayStringData();
         trace("load data ..... ok");
         return true;
      }
      
      public function deleteData() : *
      {
         this.resetGameData();
         this.game_save_counter = -1;
         this.saveData();
      }
   }
}

