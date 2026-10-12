package Game.System.StatDef
{
   public class CharItemStat
   {
      
      public var id:int = 0;
      
      public var name_id:String = "";
      
      public var name_str:String = "";
      
      public var desc:String = "";
      
      public var rank:int = 0;
      
      public var ability_id:int = 0;
      
      public var ability_name_id:String = "";
      
      public function CharItemStat(param1:int = 0)
      {
         super();
         this.init(param1);
      }
      
      public function init(param1:int = 0) : *
      {
         this.id = param1;
         this.name_id = "";
         this.name_str = "";
         this.desc = "";
         this.rank = 0;
         this.ability_name_id = "";
         switch(this.id)
         {
            case 1:
               this.name_id = "itm_swordcopper";
               this.name_str = "Copper Sword";
               this.desc = "Damage + 5%";
               this.rank = 1;
               this.ability_name_id = "p_dmg5x";
               break;
            case 2:
               this.name_id = "itm_swordsilver";
               this.name_str = "Silver Sword";
               this.desc = "Damage + 10%";
               this.rank = 2;
               this.ability_name_id = "p_dmg10x";
               break;
            case 3:
               this.name_id = "itm_swordgold";
               this.name_str = "Gold Sword";
               this.desc = "Damage + 15%";
               this.rank = 3;
               this.ability_name_id = "p_dmg15x";
               break;
            case 4:
               this.name_id = "itm_swordplatinum";
               this.name_str = "Platinum Sword";
               this.desc = "Damage + 20%";
               this.rank = 4;
               this.ability_name_id = "p_dmg20x";
               break;
            case 5:
               this.name_id = "itm_shieldcopper";
               this.name_str = "Copper Shield";
               this.desc = "Reduce damage + 5%";
               this.rank = 1;
               this.ability_name_id = "p_rdm5x";
               break;
            case 6:
               this.name_id = "itm_shieldsilver";
               this.name_str = "Silver Shield";
               this.desc = "Reduce damage + 10%";
               this.rank = 2;
               this.ability_name_id = "p_rdm10x";
               break;
            case 7:
               this.name_id = "itm_shieldgold";
               this.name_str = "Gold Shield";
               this.desc = "Reduce damage + 15%";
               this.rank = 3;
               this.ability_name_id = "p_rdm15x";
               break;
            case 8:
               this.name_id = "itm_shieldplatinum";
               this.name_str = "Platinum Shield";
               this.desc = "Reduce damage + 20%";
               this.rank = 4;
               this.ability_name_id = "p_rdm20x";
               break;
            case 9:
               this.name_id = "itm_armorcopper";
               this.name_str = "Copper Armor";
               this.desc = "Health + 5%";
               this.rank = 1;
               this.ability_name_id = "p_hp5x";
               break;
            case 10:
               this.name_id = "itm_armorsilver";
               this.name_str = "Silver Armor";
               this.desc = "Health + 10%";
               this.rank = 2;
               this.ability_name_id = "p_hp10x";
               break;
            case 11:
               this.name_id = "itm_armorgold";
               this.name_str = "Gold Armor";
               this.desc = "Health + 15%";
               this.rank = 3;
               this.ability_name_id = "p_hp15x";
               break;
            case 12:
               this.name_id = "itm_armorplatinum";
               this.name_str = "Platinum Armor";
               this.desc = "Health + 20%";
               this.rank = 4;
               this.ability_name_id = "p_hp20x";
               break;
            case 13:
               this.name_id = "itm_runefire";
               this.name_str = "Fire Rune";
               this.desc = "Fire elemental attack";
               this.rank = 3;
               this.ability_name_id = "p_fire";
               break;
            case 14:
               this.name_id = "itm_runeice";
               this.name_str = "Ice Rune";
               this.desc = "Ice elemental attack";
               this.rank = 3;
               this.ability_name_id = "p_ice";
               break;
            case 15:
               this.name_id = "itm_runethunder";
               this.name_str = "Thunder Rune";
               this.desc = "Thunder elemental attack";
               this.rank = 3;
               this.ability_name_id = "p_thunder";
               break;
            case 16:
               this.name_id = "itm_runedark";
               this.name_str = "Dark Rune";
               this.desc = "Dark elemental attack";
               this.rank = 3;
               this.ability_name_id = "p_dark";
               break;
            case 17:
               this.name_id = "itm_runepoison";
               this.name_str = "Poison Rune";
               this.desc = "Poison elemental attack";
               this.rank = 3;
               this.ability_name_id = "p_poison";
               break;
            case 18:
               this.name_id = "itm_ringstrike";
               this.name_str = "Ring of Strike";
               this.desc = "Resist strike attack";
               this.rank = 3;
               this.ability_name_id = "p_strike";
               break;
            case 19:
               this.name_id = "itm_ringslash";
               this.name_str = "Ring of Slash";
               this.desc = "Resist slash attack";
               this.rank = 3;
               this.ability_name_id = "p_slash";
               break;
            case 20:
               this.name_id = "itm_ringpierce";
               this.name_str = "Ring of Pierce";
               this.desc = "Resist pierce attack";
               this.rank = 3;
               this.ability_name_id = "p_pierce";
               break;
            case 21:
               this.name_id = "itm_ringmagic";
               this.name_str = "Ring of Magic";
               this.desc = "Resist magic attack";
               this.rank = 3;
               this.ability_name_id = "p_magic";
               break;
            case 22:
               this.name_id = "itm_power";
               this.name_str = "Hercule\'s Grip";
               this.desc = "Damage + 25%, health + 25%";
               this.rank = 3;
               this.ability_name_id = "p_offensive";
               break;
            case 23:
               this.name_id = "itm_guard";
               this.name_str = "Turtle Shield";
               this.desc = "Reduce damage + 25%, health + 25%";
               this.rank = 3;
               this.ability_name_id = "p_defensive";
               break;
            case 24:
               this.name_id = "itm_speed";
               this.name_str = "Flaming Chariot";
               this.desc = "Speed boost";
               this.rank = 3;
               this.ability_name_id = "p_haste";
               break;
            case 25:
               this.name_id = "itm_resist";
               this.name_str = "Omega Seal";
               this.desc = "Resist strike, slash, pierce, magic";
               this.rank = 3;
               this.ability_name_id = "p_resist";
               break;
            case 26:
               this.name_id = "itm_regen";
               this.name_str = "Phoenix Badge";
               this.desc = "Regen health +";
               this.rank = 3;
               this.ability_name_id = "p_regen";
               break;
            case 27:
               this.name_id = "itm_berserk";
               this.name_str = "Devil\'s Pact";
               this.desc = "Damage + 75%, health - 25%";
               this.rank = 3;
               this.ability_name_id = "p_berserk";
               break;
            case 28:
               this.name_id = "itm_guardian";
               this.name_str = "Super Robo Suit";
               this.desc = "Health + 75%, damage - 25%";
               this.rank = 3;
               this.ability_name_id = "p_guardian";
               break;
            case 29:
               this.name_id = "itm_destroyer";
               this.name_str = "Portable Mjolnir";
               this.desc = "High damage to building";
               this.rank = 3;
               this.ability_name_id = "p_destroyer";
               break;
            case 30:
               this.name_id = "itm_special";
               this.name_str = "Artlogic\'s Badge";
               this.desc = "Grants awesome skill!?";
               this.rank = 3;
               this.ability_name_id = "p_special";
         }
         var _loc2_:* = new CharAbilityStat(0);
         _loc2_.initNameID(this.ability_name_id);
         this.ability_id = _loc2_.id;
      }
      
      public function initNameID(param1:String = "") : Boolean
      {
         var _loc2_:int = 0;
         _loc2_ = 1;
         while(_loc2_ <= 30)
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
   }
}

