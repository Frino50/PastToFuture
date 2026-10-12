package Game.System.StatDef
{
   public class CharAbilityStat
   {
      
      public var id:int = 0;
      
      public var name_id:String = "";
      
      public var name_str:String = "";
      
      public var desc:String = "";
      
      public var rank:int = 0;
      
      public var health:int = 0;
      
      public var attack:int = 0;
      
      public var attack_building:int = 0;
      
      public var attack_elemental:String = "";
      
      public var resist_strike:int = 0;
      
      public var resist_slash:int = 0;
      
      public var resist_pierce:int = 0;
      
      public var resist_magic:int = 0;
      
      public var speed:Number = 0;
      
      public var pop:int = 0;
      
      public var damage_mult:Number = 0;
      
      public var defense_mult:Number = 0;
      
      public var health_boost:Number = 0;
      
      public var health_regen:Number = 0;
      
      public var spell_manacost:int = 0;
      
      public function CharAbilityStat(param1:int = 0)
      {
         super();
         this.init(param1);
      }
      
      public function init(param1:int = 0) : *
      {
         this.id = param1;
         this.name_id = "";
         this.name_str = "none";
         this.desc = "none";
         this.rank = 0;
         this.health = 0;
         this.attack = 0;
         this.attack_building = 0;
         this.attack_elemental = "";
         this.resist_strike = 0;
         this.resist_slash = 0;
         this.resist_pierce = 0;
         this.resist_magic = 0;
         this.speed = 0;
         this.pop = 0;
         this.damage_mult = 0;
         this.defense_mult = 0;
         this.health_boost = 0;
         this.health_regen = 0;
         this.spell_manacost = 0;
         switch(this.id)
         {
            case 1:
               this.name_id = "p_hp10";
               this.name_str = "Health + 10";
               this.desc = "Add 10 points to maximum health";
               this.health = 10;
               this.rank = 1;
               break;
            case 2:
               this.name_id = "p_hp50";
               this.name_str = "Health + 50";
               this.desc = "Add 50 points to maximum health";
               this.health = 50;
               this.rank = 2;
               break;
            case 3:
               this.name_id = "p_hp100";
               this.name_str = "Health + 100";
               this.desc = "Add 100 points to maximum health";
               this.health = 100;
               this.rank = 4;
               break;
            case 4:
               this.name_id = "p_hp250";
               this.name_str = "Health + 250";
               this.desc = "Add 250 points to maximum health";
               this.health = 250;
               this.rank = 6;
               break;
            case 5:
               this.name_id = "p_hp500";
               this.name_str = "Health + 500";
               this.desc = "Add 500 points to maximum health";
               this.health = 500;
               this.rank = 10;
               break;
            case 6:
               this.name_id = "p_atk5";
               this.name_str = "Attack + 5";
               this.desc = "Add 5 points to maximum attack";
               this.attack = 5;
               this.rank = 2;
               break;
            case 7:
               this.name_id = "p_atk10";
               this.name_str = "Attack + 10";
               this.desc = "Add 10 points to maximum attack";
               this.attack = 10;
               this.rank = 3;
               break;
            case 8:
               this.name_id = "p_atk20";
               this.name_str = "Attack + 20";
               this.desc = "Add 20 points to maximum attack";
               this.attack = 20;
               this.rank = 5;
               break;
            case 9:
               this.name_id = "p_atk50";
               this.name_str = "Attack + 50";
               this.desc = "Add 50 points to maximum attack";
               this.attack = 50;
               this.rank = 9;
               break;
            case 10:
               this.name_id = "p_atk100";
               this.name_str = "Attack + 100";
               this.desc = "Add 100 points to maximum attack";
               this.attack = 100;
               this.rank = 15;
               break;
            case 11:
               this.name_id = "p_hp5x";
               this.name_str = "Health + 5%";
               this.desc = "Boost maximum health 5 %";
               this.health_boost = 0.05;
               this.rank = 2;
               break;
            case 12:
               this.name_id = "p_hp10x";
               this.name_str = "Health + 10%";
               this.desc = "Boost maximum health 10 %";
               this.health_boost = 0.1;
               this.rank = 4;
               break;
            case 13:
               this.name_id = "p_hp15x";
               this.name_str = "Health + 15%";
               this.desc = "Boost maximum health 15 %";
               this.health_boost = 0.15;
               this.rank = 6;
               break;
            case 14:
               this.name_id = "p_hp20x";
               this.name_str = "Health + 20%";
               this.desc = "Boost maximum health 20 %";
               this.health_boost = 0.2;
               this.rank = 8;
               break;
            case 15:
               this.name_id = "p_hp25x";
               this.name_str = "Health + 25%";
               this.desc = "Boost maximum health 25 %";
               this.health_boost = 0.25;
               this.rank = 10;
               break;
            case 16:
               this.name_id = "p_dmg5x";
               this.name_str = "Damage + 5%";
               this.desc = "Boost damage 5 %";
               this.damage_mult = 0.05;
               this.rank = 3;
               break;
            case 17:
               this.name_id = "p_dmg10x";
               this.name_str = "Damage + 10%";
               this.desc = "Boost damage 10 %";
               this.damage_mult = 0.1;
               this.rank = 5;
               break;
            case 18:
               this.name_id = "p_dmg15x";
               this.name_str = "Damage + 15%";
               this.desc = "Boost damage 15 %";
               this.damage_mult = 0.15;
               this.rank = 7;
               break;
            case 19:
               this.name_id = "p_dmg20x";
               this.name_str = "Damage + 20%";
               this.desc = "Boost damage 20 %";
               this.damage_mult = 0.2;
               this.rank = 9;
               break;
            case 20:
               this.name_id = "p_dmg25x";
               this.name_str = "Damage + 25%";
               this.desc = "Boost damage 25 %";
               this.damage_mult = 0.25;
               this.rank = 11;
               break;
            case 21:
               this.name_id = "p_rdm5x";
               this.name_str = "Defense + 5%";
               this.desc = "Reduce damage 5 %";
               this.defense_mult = 0.05;
               this.rank = 4;
               break;
            case 22:
               this.name_id = "p_rdm10x";
               this.name_str = "Defense + 10%";
               this.desc = "Reduce damage 10 %";
               this.defense_mult = 0.1;
               this.rank = 6;
               break;
            case 23:
               this.name_id = "p_rdm15x";
               this.name_str = "Defense + 15%";
               this.desc = "Reduce damage 15 %";
               this.defense_mult = 0.15;
               this.rank = 8;
               break;
            case 24:
               this.name_id = "p_rdm20x";
               this.name_str = "Defense + 20%";
               this.desc = "Reduce damage 20 %";
               this.defense_mult = 0.2;
               this.rank = 10;
               break;
            case 25:
               this.name_id = "p_rdm25x";
               this.name_str = "Defense + 25%";
               this.desc = "Reduce damage 25 %";
               this.defense_mult = 0.25;
               this.rank = 12;
               break;
            case 26:
               this.name_id = "p_strike";
               this.name_str = "Resist strike";
               this.desc = "Resist strike attack";
               this.resist_strike = 1;
               this.rank = 20;
               break;
            case 27:
               this.name_id = "p_slash";
               this.name_str = "Resist slash";
               this.desc = "Resist slash attack";
               this.resist_slash = 1;
               this.rank = 20;
               break;
            case 28:
               this.name_id = "p_pierce";
               this.name_str = "Resist pierce";
               this.desc = "Resist pierce attack";
               this.resist_pierce = 1;
               this.rank = 20;
               break;
            case 29:
               this.name_id = "p_magic";
               this.name_str = "Resist magic";
               this.desc = "Resist magic attack";
               this.resist_magic = 1;
               this.rank = 20;
               break;
            case 30:
               this.name_id = "p_fire";
               this.name_str = "Add fire";
               this.desc = "Add fire attack";
               this.attack_elemental = "fire";
               this.rank = 15;
               break;
            case 31:
               this.name_id = "p_ice";
               this.name_str = "Add ice";
               this.desc = "Add ice attack";
               this.attack_elemental = "ice";
               this.rank = 15;
               break;
            case 32:
               this.name_id = "p_thunder";
               this.name_str = "Add thunder";
               this.desc = "Add thunder attack";
               this.attack_elemental = "thunder";
               this.rank = 15;
               break;
            case 33:
               this.name_id = "p_dark";
               this.name_str = "Add dark";
               this.desc = "Add dark attack";
               this.attack_elemental = "dark";
               this.rank = 15;
               break;
            case 34:
               this.name_id = "p_poison";
               this.name_str = "Add poison";
               this.desc = "Add poison attack";
               this.attack_elemental = "poison";
               this.rank = 15;
               break;
            case 35:
               this.name_id = "p_offensive";
               this.name_str = "Power+";
               this.desc = "Damage + 25%, health + 25%";
               this.damage_mult = 0.25;
               this.health_boost = 0.25;
               this.rank = 40;
               break;
            case 36:
               this.name_id = "p_defensive";
               this.name_str = "Defense+";
               this.desc = "Reduce damage + 25%, health + 25%";
               this.defense_mult = 0.25;
               this.health_boost = 0.25;
               this.rank = 40;
               break;
            case 37:
               this.name_id = "p_haste";
               this.name_str = "Speed+";
               this.desc = "Faster unit movement";
               this.speed = 1;
               this.rank = 30;
               break;
            case 38:
               this.name_id = "p_resist";
               this.name_str = "Resist+";
               this.desc = "Resist strike, slash, pierce, magic";
               this.resist_strike = 1;
               this.resist_slash = 1;
               this.resist_pierce = 1;
               this.resist_magic = 1;
               this.rank = 100;
               break;
            case 39:
               this.name_id = "p_regen";
               this.name_str = "Regen+";
               this.desc = "Regen health +";
               this.health_regen = 100;
               this.rank = 25;
               break;
            case 40:
               this.name_id = "p_berserk";
               this.name_str = "Power++";
               this.desc = "Damage + 75%, health - 25%";
               this.damage_mult = 0.75;
               this.health_boost = -0.25;
               this.rank = 50;
               break;
            case 41:
               this.name_id = "p_guardian";
               this.name_str = "Defense++";
               this.desc = "Health + 75%, damage - 25%";
               this.health_boost = 0.75;
               this.damage_mult = -0.25;
               this.rank = 50;
               break;
            case 42:
               this.name_id = "p_destroyer";
               this.name_str = "Destroyer";
               this.desc = "High damage to building";
               this.attack_building = 500;
               this.rank = 20;
               break;
            case 43:
               this.name_id = "p_special";
               this.name_str = "Special";
               this.desc = "???";
               this.attack_building = 500;
               this.health_boost = 0.5;
               this.damage_mult = 0.5;
               this.defense_mult = 0.5;
               this.resist_strike = 1;
               this.resist_slash = 1;
               this.resist_pierce = 1;
               this.resist_magic = 1;
               this.rank = 180;
               break;
            case 46:
               this.name_id = "p_pop1";
               this.name_str = "Max Pop + 1";
               this.desc = "Maximum unit population + 1";
               this.pop = 1;
               this.rank = 4;
               break;
            case 47:
               this.name_id = "p_pop2";
               this.name_str = "Max Pop + 2";
               this.desc = "Maximum unit population + 2";
               this.pop = 2;
               this.rank = 8;
               break;
            case 48:
               this.name_id = "p_pop3";
               this.name_str = "Max Pop + 3";
               this.desc = "Maximum unit population + 3";
               this.pop = 3;
               this.rank = 12;
               break;
            case 49:
               this.name_id = "p_pop4";
               this.name_str = "Max Pop + 4";
               this.desc = "Maximum unit population + 4";
               this.pop = 4;
               this.rank = 16;
               break;
            case 50:
               this.name_id = "p_pop5";
               this.name_str = "Max Pop + 5";
               this.desc = "Maximum unit population + 5";
               this.pop = 5;
               this.rank = 20;
               break;
            case 51:
               this.name_id = "s_firstaid";
               this.name_str = "First Aid";
               this.desc = "Self healing (hero only)";
               this.spell_manacost = 18;
               this.rank = 1;
               break;
            case 52:
               this.name_id = "s_heal";
               this.name_str = "Heal";
               this.desc = "Heal spell Lv1";
               this.spell_manacost = 22;
               this.rank = 5;
               break;
            case 53:
               this.name_id = "s_heal2";
               this.name_str = "Mega Heal";
               this.desc = "Heal spell Lv2";
               this.spell_manacost = 27;
               this.rank = 7;
               break;
            case 54:
               this.name_id = "s_heal3";
               this.name_str = "Giga Heal";
               this.desc = "Heal spell Lv3";
               this.spell_manacost = 32;
               this.rank = 9;
               break;
            case 55:
               this.name_id = "s_heal4";
               this.name_str = "Omega Heal";
               this.desc = "Heal spell Lv4";
               this.spell_manacost = 40;
               this.rank = 12;
               break;
            case 56:
               this.name_id = "s_heal5";
               this.name_str = "Tera Heal";
               this.desc = "Heal spell Lv5";
               this.spell_manacost = 45;
               this.rank = 15;
               break;
            case 57:
               this.name_id = "s_rage";
               this.name_str = "Rage";
               this.desc = "Temporary increase attack power";
               this.spell_manacost = 25;
               this.rank = 8;
               break;
            case 58:
               this.name_id = "s_shield";
               this.name_str = "Shield";
               this.desc = "Temporary increase defense";
               this.spell_manacost = 25;
               this.rank = 8;
               break;
            case 59:
               this.name_id = "s_regen";
               this.name_str = "Regen";
               this.desc = "Temporary increase regeneration";
               this.spell_manacost = 25;
               this.rank = 8;
               break;
            case 60:
               this.name_id = "s_arrow";
               this.name_str = "Rain of Arrow";
               this.desc = "Shoot rain of arrows";
               this.spell_manacost = 35;
               this.rank = 6;
               break;
            case 61:
               this.name_id = "s_fire";
               this.name_str = "Volcanic Burst";
               this.desc = "Fire spell Lv1";
               this.spell_manacost = 25;
               this.rank = 5;
               break;
            case 62:
               this.name_id = "s_fire2";
               this.name_str = "3x Volcanic Burst";
               this.desc = "Fire spell Lv2";
               this.spell_manacost = 32;
               this.rank = 7;
               break;
            case 63:
               this.name_id = "s_fire3";
               this.name_str = "5x Volcanic Burst";
               this.desc = "Fire spell Lv3";
               this.spell_manacost = 40;
               this.rank = 9;
               break;
            case 64:
               this.name_id = "s_ice";
               this.name_str = "Ice Blast";
               this.desc = "Ice spell Lv1";
               this.spell_manacost = 34;
               this.rank = 6;
               break;
            case 65:
               this.name_id = "s_ice2";
               this.name_str = "Super Ice Blast";
               this.desc = "Ice spell Lv2";
               this.spell_manacost = 45;
               this.rank = 8;
               break;
            case 66:
               this.name_id = "s_thunder";
               this.name_str = "Thunder Storm";
               this.desc = "Thunder spell";
               this.spell_manacost = 40;
               this.rank = 7;
               break;
            case 67:
               this.name_id = "s_tornado";
               this.name_str = "Tornado";
               this.desc = "Tornado spell";
               this.spell_manacost = 52;
               this.rank = 11;
               break;
            case 68:
               this.name_id = "s_poison";
               this.name_str = "Poison Cloud";
               this.desc = "Poison spell";
               this.spell_manacost = 30;
               this.rank = 8;
               break;
            case 69:
               this.name_id = "s_meteor";
               this.name_str = "Meteor";
               this.desc = "Meteor spell Lv1";
               this.spell_manacost = 55;
               this.rank = 15;
               break;
            case 70:
               this.name_id = "s_meteor2";
               this.name_str = "Meteor lv2";
               this.desc = "Meteor spell Lv2";
               this.spell_manacost = 75;
               this.rank = 20;
               break;
            case 71:
               this.name_id = "b_towerarrow";
               this.name_str = "Tower Arrow";
               this.desc = "Build Arrow Tower (Attack)";
               this.spell_manacost = 32;
               this.rank = 12;
               break;
            case 72:
               this.name_id = "b_towerfire";
               this.name_str = "Tower Fire";
               this.desc = "Build Fire Tower (Attack)";
               this.spell_manacost = 35;
               this.rank = 12;
               break;
            case 73:
               this.name_id = "b_towerice";
               this.name_str = "Tower Ice";
               this.desc = "Build Ice Tower (Attack)";
               this.spell_manacost = 38;
               this.rank = 12;
               break;
            case 74:
               this.name_id = "b_towerthunder";
               this.name_str = "Tower Thunder";
               this.desc = "Build Thunder Tower (Attack)";
               this.spell_manacost = 38;
               this.rank = 12;
               break;
            case 75:
               this.name_id = "b_altar";
               this.name_str = "Altar";
               this.desc = "Build Altar (Healing)";
               this.spell_manacost = 40;
               this.rank = 14;
               break;
            case 76:
               this.name_id = "b_wall";
               this.name_str = "Wall";
               this.desc = "Build Wall";
               this.spell_manacost = 32;
               this.rank = 11;
               break;
            case 77:
               this.name_id = "b_castle";
               this.name_str = "Castle Defense";
               this.desc = "Build Castle Defense (Attack+Healing)";
               this.spell_manacost = 80;
               this.rank = 25;
         }
      }
      
      public function initNameID(param1:String = "") : Boolean
      {
         var _loc2_:int = 0;
         _loc2_ = 1;
         while(_loc2_ <= 80)
         {
            this.init(_loc2_);
            if(param1 == this.name_id)
            {
               return true;
            }
            _loc2_++;
         }
         this.init(0);
         return false;
      }
      
      public function isSpellType() : Boolean
      {
         if(this.name_id == "s_firstaid" || this.name_id == "s_heal" || this.name_id == "s_heal2" || this.name_id == "s_heal3" || this.name_id == "s_heal4" || this.name_id == "s_heal5" || this.name_id == "s_rage" || this.name_id == "s_shield" || this.name_id == "s_regen" || this.name_id == "s_arrow" || this.name_id == "s_fire" || this.name_id == "s_fire2" || this.name_id == "s_fire3" || this.name_id == "s_ice" || this.name_id == "s_ice2" || this.name_id == "s_thunder" || this.name_id == "s_tornado" || this.name_id == "s_poison" || this.name_id == "s_meteor" || this.name_id == "s_meteor2")
         {
            return true;
         }
         return false;
      }
      
      public function isBuildType() : Boolean
      {
         if(this.name_id == "b_towerarrow" || this.name_id == "b_towerfire" || this.name_id == "b_towerice" || this.name_id == "b_towerthunder" || this.name_id == "b_castle" || this.name_id == "b_altar" || this.name_id == "b_wall")
         {
            return true;
         }
         return false;
      }
   }
}

