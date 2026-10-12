package Game.System.StatDef
{
   public class CharTotalStat
   {
      
      public var id:int = 0;
      
      public var name_id:String = "";
      
      public var name_str:String = "";
      
      public var desc:String = "";
      
      public var rank:int = 0;
      
      public var exp:int = 0;
      
      public var pop:int = 1;
      
      public var health:int = 100;
      
      public var health_regen:Number = 0;
      
      public var blood_color:String = "red";
      
      public var unit_size:String = "medium";
      
      public var enable_hit:Boolean = true;
      
      public var enable_move:Boolean = true;
      
      public var attack:int = 0;
      
      public var attack_building:int = 0;
      
      public var attack_type:String = "";
      
      public var attack_elemental:String = "";
      
      public var attack_target_alignment:String = "normal";
      
      public var reduce_damage:Number = 0;
      
      public var resist_strike:int = 0;
      
      public var resist_slash:int = 0;
      
      public var resist_pierce:int = 0;
      
      public var resist_magic:int = 0;
      
      public var guard_stun:Number = 0;
      
      public var guard_burn:Number = 0;
      
      public var guard_freeze:Number = 0;
      
      public var guard_shock:Number = 0;
      
      public var guard_poison:Number = 0;
      
      public var guard_fly:Number = 0;
      
      public var guard_fatality:Number = 0;
      
      public var speed:Number = 1;
      
      public var wait_action:Number = 2;
      
      public var wait_spawn:Number = 2;
      
      public var unit_spell1_id:int = 0;
      
      public var unit_spell2_id:int = 0;
      
      public var unit_spell3_id:int = 0;
      
      public var unit_spell4_id:int = 0;
      
      public var unit_ability1_id:int = 0;
      
      public var unit_ability2_id:int = 0;
      
      public var unit_ability3_id:int = 0;
      
      public var unit_ability4_id:int = 0;
      
      public var unit_ability5_id:int = 0;
      
      public var unit_ability6_id:int = 0;
      
      public var unit_ability7_id:int = 0;
      
      public var unit_ability8_id:int = 0;
      
      public var unit_ability9_id:int = 0;
      
      public var unit_item_ability_id:int = 0;
      
      public function CharTotalStat(param1:int = 0)
      {
         super();
         this.init(param1);
      }
      
      public function init(param1:int = 1) : *
      {
         var _loc2_:* = new CharBaseStat(param1);
         this.id = _loc2_.id;
         this.name_id = _loc2_.name_id;
         this.name_str = _loc2_.name_str;
         this.desc = _loc2_.desc;
         this.rank = _loc2_.rank;
         this.exp = 0;
         this.health = 0;
         this.attack = 0;
         this.attack_building = 0;
         this.attack_type = "";
         this.attack_elemental = "";
         this.attack_target_alignment = "normal";
         this.reduce_damage = 0;
         this.resist_strike = 0;
         this.resist_slash = 0;
         this.resist_pierce = 0;
         this.resist_magic = 0;
         this.guard_stun = 0;
         this.guard_burn = 0;
         this.guard_freeze = 0;
         this.guard_shock = 0;
         this.guard_poison = 0;
         this.guard_fly = 0;
         this.guard_fatality = 0;
         this.enable_hit = true;
         this.speed = 0;
         this.enable_hit = true;
         this.enable_move = true;
         this.wait_action = 0;
         this.wait_spawn = 0;
         this.blood_color = "red";
         this.unit_size = "medium";
         this.unit_spell1_id = 0;
         this.unit_spell2_id = 0;
         this.unit_spell3_id = 0;
         this.unit_spell4_id = 0;
         var _loc3_:* = new CharAbilityStat(this.unit_ability1_id);
         var _loc4_:* = new CharAbilityStat(this.unit_ability2_id);
         var _loc5_:* = new CharAbilityStat(this.unit_ability3_id);
         var _loc6_:* = new CharAbilityStat(this.unit_ability4_id);
         var _loc7_:* = new CharAbilityStat(this.unit_ability5_id);
         var _loc8_:* = new CharAbilityStat(this.unit_ability6_id);
         var _loc9_:* = new CharAbilityStat(this.unit_ability7_id);
         var _loc10_:* = new CharAbilityStat(this.unit_ability8_id);
         var _loc11_:* = new CharAbilityStat(this.unit_ability9_id);
         var _loc12_:* = new CharAbilityStat(this.unit_item_ability_id);
         this.pop = _loc2_.pop + _loc3_.pop + _loc4_.pop + _loc5_.pop + _loc6_.pop + _loc7_.pop + _loc8_.pop + _loc9_.pop + _loc10_.pop + _loc11_.pop + _loc12_.pop;
         var _loc13_:Number = 0;
         this.health = _loc2_.health + _loc3_.health + _loc4_.health + _loc5_.health + _loc6_.health + _loc7_.health + _loc8_.health + _loc9_.health + _loc10_.health + _loc11_.health + _loc12_.health;
         _loc13_ = _loc3_.health_boost + _loc4_.health_boost + _loc5_.health_boost + _loc6_.health_boost + _loc7_.health_boost + _loc8_.health_boost + _loc9_.health_boost + _loc10_.health_boost + _loc11_.health_boost + _loc12_.health_boost;
         this.health += this.health * _loc13_;
         this.health_regen = _loc3_.health_regen + _loc4_.health_regen + _loc5_.health_regen + _loc6_.health_regen + _loc7_.health_regen + _loc8_.health_regen + _loc9_.health_regen + _loc10_.health_regen + _loc11_.health_regen + _loc12_.health_regen;
         this.attack = _loc2_.attack + _loc3_.attack + _loc4_.attack + _loc5_.attack + _loc6_.attack + _loc7_.attack + _loc8_.attack + _loc9_.attack + _loc10_.attack + _loc11_.attack + _loc12_.attack;
         _loc13_ = _loc3_.damage_mult + _loc4_.damage_mult + _loc5_.damage_mult + _loc6_.damage_mult + _loc7_.damage_mult + _loc8_.damage_mult + _loc9_.damage_mult + _loc10_.damage_mult + _loc11_.damage_mult + _loc12_.damage_mult;
         this.attack += this.attack * _loc13_;
         this.attack_building = _loc3_.attack_building + _loc4_.attack_building + _loc5_.attack_building + _loc6_.attack_building + _loc7_.attack_building + _loc8_.attack_building + _loc9_.attack_building + _loc10_.attack_building + _loc11_.attack_building + _loc12_.attack_building;
         this.attack_type = _loc2_.attack_type;
         this.attack_target_alignment = _loc2_.attack_target_alignment;
         this.attack_elemental = _loc2_.attack_elemental;
         if(_loc3_.attack_elemental != "")
         {
            this.attack_elemental = _loc3_.attack_elemental;
         }
         if(_loc4_.attack_elemental != "")
         {
            this.attack_elemental = _loc4_.attack_elemental;
         }
         if(_loc5_.attack_elemental != "")
         {
            this.attack_elemental = _loc5_.attack_elemental;
         }
         if(_loc6_.attack_elemental != "")
         {
            this.attack_elemental = _loc6_.attack_elemental;
         }
         if(_loc7_.attack_elemental != "")
         {
            this.attack_elemental = _loc7_.attack_elemental;
         }
         if(_loc8_.attack_elemental != "")
         {
            this.attack_elemental = _loc8_.attack_elemental;
         }
         if(_loc9_.attack_elemental != "")
         {
            this.attack_elemental = _loc9_.attack_elemental;
         }
         if(_loc10_.attack_elemental != "")
         {
            this.attack_elemental = _loc10_.attack_elemental;
         }
         if(_loc11_.attack_elemental != "")
         {
            this.attack_elemental = _loc11_.attack_elemental;
         }
         if(_loc12_.attack_elemental != "")
         {
            this.attack_elemental = _loc12_.attack_elemental;
         }
         this.reduce_damage = _loc3_.defense_mult + _loc4_.defense_mult + _loc5_.defense_mult + _loc6_.defense_mult + _loc7_.defense_mult + _loc8_.defense_mult + _loc9_.defense_mult + _loc10_.defense_mult + _loc11_.defense_mult + _loc12_.defense_mult;
         this.resist_strike = _loc2_.resist_strike;
         if(_loc3_.resist_strike != 0)
         {
            this.resist_strike = _loc3_.resist_strike;
         }
         if(_loc4_.resist_strike != 0)
         {
            this.resist_strike = _loc4_.resist_strike;
         }
         if(_loc5_.resist_strike != 0)
         {
            this.resist_strike = _loc5_.resist_strike;
         }
         if(_loc6_.resist_strike != 0)
         {
            this.resist_strike = _loc6_.resist_strike;
         }
         if(_loc7_.resist_strike != 0)
         {
            this.resist_strike = _loc7_.resist_strike;
         }
         if(_loc8_.resist_strike != 0)
         {
            this.resist_strike = _loc8_.resist_strike;
         }
         if(_loc9_.resist_strike != 0)
         {
            this.resist_strike = _loc9_.resist_strike;
         }
         if(_loc10_.resist_strike != 0)
         {
            this.resist_strike = _loc10_.resist_strike;
         }
         if(_loc11_.resist_strike != 0)
         {
            this.resist_strike = _loc11_.resist_strike;
         }
         if(_loc12_.resist_strike != 0 && _loc12_.resist_strike > this.resist_strike)
         {
            this.resist_strike = _loc12_.resist_strike;
         }
         this.resist_slash = _loc2_.resist_slash;
         if(_loc3_.resist_slash != 0)
         {
            this.resist_slash = _loc3_.resist_slash;
         }
         if(_loc4_.resist_slash != 0)
         {
            this.resist_slash = _loc4_.resist_slash;
         }
         if(_loc5_.resist_slash != 0)
         {
            this.resist_slash = _loc5_.resist_slash;
         }
         if(_loc6_.resist_slash != 0)
         {
            this.resist_slash = _loc6_.resist_slash;
         }
         if(_loc7_.resist_slash != 0)
         {
            this.resist_slash = _loc7_.resist_slash;
         }
         if(_loc8_.resist_slash != 0)
         {
            this.resist_slash = _loc8_.resist_slash;
         }
         if(_loc9_.resist_slash != 0)
         {
            this.resist_slash = _loc9_.resist_slash;
         }
         if(_loc10_.resist_slash != 0)
         {
            this.resist_slash = _loc10_.resist_slash;
         }
         if(_loc11_.resist_slash != 0)
         {
            this.resist_slash = _loc11_.resist_slash;
         }
         if(_loc12_.resist_slash != 0 && _loc12_.resist_slash > this.resist_slash)
         {
            this.resist_slash = _loc12_.resist_slash;
         }
         this.resist_pierce = _loc2_.resist_pierce;
         if(_loc3_.resist_pierce != 0)
         {
            this.resist_pierce = _loc3_.resist_pierce;
         }
         if(_loc4_.resist_pierce != 0)
         {
            this.resist_pierce = _loc4_.resist_pierce;
         }
         if(_loc5_.resist_pierce != 0)
         {
            this.resist_pierce = _loc5_.resist_pierce;
         }
         if(_loc6_.resist_pierce != 0)
         {
            this.resist_pierce = _loc6_.resist_pierce;
         }
         if(_loc7_.resist_pierce != 0)
         {
            this.resist_pierce = _loc7_.resist_pierce;
         }
         if(_loc8_.resist_pierce != 0)
         {
            this.resist_pierce = _loc8_.resist_pierce;
         }
         if(_loc9_.resist_pierce != 0)
         {
            this.resist_pierce = _loc9_.resist_pierce;
         }
         if(_loc10_.resist_pierce != 0)
         {
            this.resist_pierce = _loc10_.resist_pierce;
         }
         if(_loc11_.resist_pierce != 0)
         {
            this.resist_pierce = _loc11_.resist_pierce;
         }
         if(_loc12_.resist_pierce != 0 && _loc12_.resist_pierce > this.resist_pierce)
         {
            this.resist_pierce = _loc12_.resist_pierce;
         }
         this.resist_magic = _loc2_.resist_magic;
         if(_loc3_.resist_magic != 0)
         {
            this.resist_magic = _loc3_.resist_magic;
         }
         if(_loc4_.resist_magic != 0)
         {
            this.resist_magic = _loc4_.resist_magic;
         }
         if(_loc5_.resist_magic != 0)
         {
            this.resist_magic = _loc5_.resist_magic;
         }
         if(_loc6_.resist_magic != 0)
         {
            this.resist_magic = _loc6_.resist_magic;
         }
         if(_loc7_.resist_magic != 0)
         {
            this.resist_magic = _loc7_.resist_magic;
         }
         if(_loc8_.resist_magic != 0)
         {
            this.resist_magic = _loc8_.resist_magic;
         }
         if(_loc9_.resist_magic != 0)
         {
            this.resist_magic = _loc9_.resist_magic;
         }
         if(_loc10_.resist_magic != 0)
         {
            this.resist_magic = _loc10_.resist_magic;
         }
         if(_loc11_.resist_magic != 0)
         {
            this.resist_magic = _loc11_.resist_magic;
         }
         if(Boolean(_loc12_.resist_magic) && _loc12_.resist_magic > this.resist_magic)
         {
            this.resist_magic = _loc12_.resist_magic;
         }
         this.guard_stun = _loc2_.guard_stun;
         this.guard_burn = _loc2_.guard_burn;
         this.guard_freeze = _loc2_.guard_freeze;
         this.guard_shock = _loc2_.guard_shock;
         this.guard_poison = _loc2_.guard_poison;
         this.guard_fly = _loc2_.guard_fly;
         this.guard_fatality = _loc2_.guard_fatality;
         this.speed = _loc2_.speed + _loc3_.speed + _loc4_.speed + _loc5_.speed + _loc6_.speed + _loc7_.speed + _loc8_.speed + _loc9_.speed + _loc10_.speed + _loc11_.speed + _loc12_.speed;
         this.wait_action = _loc2_.wait_action;
         this.wait_spawn = _loc2_.wait_spawn;
         this.enable_hit = _loc2_.enable_hit;
         this.enable_move = _loc2_.enable_move;
         this.blood_color = _loc2_.blood_color;
         this.unit_size = _loc2_.unit_size;
         this.assignSpell(_loc3_.id);
         this.assignSpell(_loc4_.id);
         this.assignSpell(_loc5_.id);
         this.assignSpell(_loc6_.id);
         this.assignSpell(_loc7_.id);
         this.assignSpell(_loc8_.id);
         this.assignSpell(_loc9_.id);
         this.assignSpell(_loc10_.id);
         this.assignSpell(_loc11_.id);
      }
      
      public function initNameID(param1:String = "") : *
      {
         var _loc2_:* = new CharBaseStat();
         _loc2_.initNameID(param1);
         this.init(_loc2_.id);
      }
      
      public function unlockAbility() : *
      {
         var _loc1_:* = new CharBaseStat(this.id);
         var _loc2_:* = new CharAbilityStat();
         var _loc3_:* = new CharAbilityStat();
         var _loc4_:* = new CharAbilityStat();
         var _loc5_:* = new CharAbilityStat();
         var _loc6_:* = new CharAbilityStat();
         var _loc7_:* = new CharAbilityStat();
         var _loc8_:* = new CharAbilityStat();
         var _loc9_:* = new CharAbilityStat();
         var _loc10_:* = new CharAbilityStat();
         _loc2_.initNameID(_loc1_.ability_name_id_1);
         _loc3_.initNameID(_loc1_.ability_name_id_2);
         _loc4_.initNameID(_loc1_.ability_name_id_3);
         _loc5_.initNameID(_loc1_.ability_name_id_4);
         _loc6_.initNameID(_loc1_.ability_name_id_5);
         _loc7_.initNameID(_loc1_.ability_name_id_6);
         _loc8_.initNameID(_loc1_.ability_name_id_7);
         _loc9_.initNameID(_loc1_.ability_name_id_8);
         _loc10_.initNameID(_loc1_.ability_name_id_9);
         this.unit_ability1_id = _loc2_.id;
         this.unit_ability2_id = _loc3_.id;
         this.unit_ability3_id = _loc4_.id;
         this.unit_ability4_id = _loc5_.id;
         this.unit_ability5_id = _loc6_.id;
         this.unit_ability6_id = _loc7_.id;
         this.unit_ability7_id = _loc8_.id;
         this.unit_ability8_id = _loc9_.id;
         this.unit_ability9_id = _loc10_.id;
         this.unit_item_ability_id = 0;
         this.init(this.id);
         trace(_loc2_.name_id + "-" + _loc3_.name_id + "-" + _loc4_.name_id + "-" + _loc5_.name_id + "-" + _loc6_.name_id + "-" + _loc7_.name_id + "-" + _loc8_.name_id + "-" + _loc9_.name_id + "-" + _loc10_.name_id);
      }
      
      public function unlockAbilityPlayer(param1:*) : *
      {
         this.unit_ability1_id = param1.unitGetValue(this.id,"ability1");
         this.unit_ability2_id = param1.unitGetValue(this.id,"ability2");
         this.unit_ability3_id = param1.unitGetValue(this.id,"ability3");
         this.unit_ability4_id = param1.unitGetValue(this.id,"ability4");
         this.unit_ability5_id = param1.unitGetValue(this.id,"ability5");
         this.unit_ability6_id = param1.unitGetValue(this.id,"ability6");
         this.unit_ability7_id = param1.unitGetValue(this.id,"ability7");
         this.unit_ability8_id = param1.unitGetValue(this.id,"ability8");
         this.unit_ability9_id = param1.unitGetValue(this.id,"ability9");
         var _loc2_:* = new CharItemStat(param1.unitGetValue(this.id,"item"));
         this.unit_item_ability_id = _loc2_.ability_id;
         this.init(this.id);
      }
      
      public function getTotalHP() : int
      {
         var _loc1_:* = new CharBaseStat(this.id);
         var _loc2_:* = new CharAbilityStat(this.unit_ability1_id);
         var _loc3_:* = new CharAbilityStat(this.unit_ability2_id);
         var _loc4_:* = new CharAbilityStat(this.unit_ability3_id);
         var _loc5_:* = new CharAbilityStat(this.unit_ability4_id);
         var _loc6_:* = new CharAbilityStat(this.unit_ability5_id);
         var _loc7_:* = new CharAbilityStat(this.unit_ability6_id);
         var _loc8_:* = new CharAbilityStat(this.unit_ability7_id);
         var _loc9_:* = new CharAbilityStat(this.unit_ability8_id);
         var _loc10_:* = new CharAbilityStat(this.unit_ability9_id);
         var _loc11_:int = _loc1_.health + _loc2_.health + _loc3_.health + _loc4_.health + _loc5_.health + _loc6_.health + _loc7_.health + _loc8_.health + _loc9_.health + _loc10_.health;
         var _loc12_:Number = _loc2_.health_boost + _loc3_.health_boost + _loc4_.health_boost + _loc5_.health_boost + _loc6_.health_boost + _loc7_.health_boost + _loc8_.health_boost + _loc9_.health_boost + _loc10_.health_boost;
         return _loc11_ + _loc11_ * _loc12_;
      }
      
      public function getTotalATK() : int
      {
         var _loc1_:* = new CharBaseStat(this.id);
         var _loc2_:* = new CharAbilityStat(this.unit_ability1_id);
         var _loc3_:* = new CharAbilityStat(this.unit_ability2_id);
         var _loc4_:* = new CharAbilityStat(this.unit_ability3_id);
         var _loc5_:* = new CharAbilityStat(this.unit_ability4_id);
         var _loc6_:* = new CharAbilityStat(this.unit_ability5_id);
         var _loc7_:* = new CharAbilityStat(this.unit_ability6_id);
         var _loc8_:* = new CharAbilityStat(this.unit_ability7_id);
         var _loc9_:* = new CharAbilityStat(this.unit_ability8_id);
         var _loc10_:* = new CharAbilityStat(this.unit_ability9_id);
         var _loc11_:int = _loc1_.attack + _loc2_.attack + _loc3_.attack + _loc4_.attack + _loc5_.attack + _loc6_.attack + _loc7_.attack + _loc8_.attack + _loc9_.attack + _loc10_.attack;
         var _loc12_:Number = _loc2_.damage_mult + _loc3_.damage_mult + _loc4_.damage_mult + _loc5_.damage_mult + _loc6_.damage_mult + _loc7_.damage_mult + _loc8_.damage_mult + _loc9_.damage_mult + _loc10_.damage_mult;
         return _loc11_ + _loc11_ * _loc12_;
      }
      
      public function getResistanceStr(param1:int = 0) : String
      {
         if(param1 == 0)
         {
            return String("normal");
         }
         if(param1 == 1)
         {
            return String("strong");
         }
         if(param1 == 2)
         {
            return String("block");
         }
         if(param1 == -1)
         {
            return String("weak");
         }
         if(param1 == -2)
         {
            return String("vulnerable");
         }
         if(param1 == -3)
         {
            return String("death");
         }
         return String("undefined");
      }
      
      private function assignSpell(param1:int = 0) : *
      {
         var _loc2_:* = new CharAbilityStat(param1);
         if(Boolean(_loc2_.isSpellType()) || Boolean(_loc2_.isBuildType()))
         {
            if(this.unit_spell1_id == 0)
            {
               this.unit_spell1_id = param1;
               return;
            }
            if(this.unit_spell2_id == 0)
            {
               this.unit_spell2_id = param1;
               return;
            }
            if(this.unit_spell3_id == 0)
            {
               this.unit_spell3_id = param1;
               return;
            }
            if(this.unit_spell4_id == 0)
            {
               this.unit_spell4_id = param1;
               return;
            }
         }
      }
   }
}

