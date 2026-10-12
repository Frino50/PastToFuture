package Game.System.StatDef
{
   public class CharBaseStat
   {
      
      public var id:int = 0;
      
      public var name_id:String = "";
      
      public var name_str:String = "";
      
      public var desc:String = "";
      
      public var rank:int = 0;
      
      public var pop:int = 1;
      
      public var health:int = 100;
      
      public var blood_color:String = "red";
      
      public var unit_size:String = "medium";
      
      public var enable_hit:Boolean = true;
      
      public var enable_move:Boolean = true;
      
      public var attack:int = 0;
      
      public var attack_type:String = "";
      
      public var attack_elemental:String = "";
      
      public var attack_target_alignment:String = "normal";
      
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
      
      public var ability_name_id_1:String = "";
      
      public var ability_name_id_2:String = "";
      
      public var ability_name_id_3:String = "";
      
      public var ability_name_id_4:String = "";
      
      public var ability_name_id_5:String = "";
      
      public var ability_name_id_6:String = "";
      
      public var ability_name_id_7:String = "";
      
      public var ability_name_id_8:String = "";
      
      public var ability_name_id_9:String = "";
      
      public function CharBaseStat(param1:int = 0)
      {
         super();
         this.init(param1);
      }
      
      private function Identity(param1:String = "", param2:String = "", param3:String = "", param4:int = 0) : *
      {
         this.name_id = param1;
         this.name_str = param2;
         this.desc = param3;
         this.rank = param4;
      }
      
      private function Status(param1:int = 1, param2:int = 10, param3:String = "medium", param4:String = "red", param5:Boolean = true, param6:Boolean = true) : *
      {
         this.pop = param1;
         this.health = param2;
         this.unit_size = param3;
         this.blood_color = param4;
         this.enable_hit = param5;
         this.enable_move = param6;
      }
      
      private function Attack(param1:int = 0, param2:String = "", param3:String = "", param4:String = "") : *
      {
         this.attack = param1;
         this.attack_type = param2;
         this.attack_elemental = param3;
         this.attack_target_alignment = param4;
      }
      
      private function Resistance(param1:int = 0, param2:int = 0, param3:int = 0, param4:int = 0) : *
      {
         this.resist_strike = param1;
         this.resist_slash = param2;
         this.resist_pierce = param3;
         this.resist_magic = param4;
      }
      
      private function Guard(param1:Number = 0, param2:Number = 0, param3:Number = 0, param4:Number = 0, param5:Number = 0, param6:Number = 0, param7:Number = 0) : *
      {
         this.guard_stun = param1;
         this.guard_fly = param2;
         this.guard_fatality = param3;
         this.guard_burn = param4;
         this.guard_freeze = param5;
         this.guard_shock = param6;
         this.guard_poison = param7;
      }
      
      private function Speed(param1:Number = 1, param2:Number = 2, param3:Number = 2) : *
      {
         this.speed = param1;
         this.wait_action = param2;
         this.wait_spawn = param3;
      }
      
      private function Ability(param1:String = "", param2:String = "", param3:String = "", param4:String = "", param5:String = "", param6:String = "", param7:String = "", param8:String = "", param9:String = "") : *
      {
         this.ability_name_id_1 = param1;
         this.ability_name_id_2 = param2;
         this.ability_name_id_3 = param3;
         this.ability_name_id_4 = param4;
         this.ability_name_id_5 = param5;
         this.ability_name_id_6 = param6;
         this.ability_name_id_7 = param7;
         this.ability_name_id_8 = param8;
         this.ability_name_id_9 = param9;
      }
      
      public function init(param1:int = 1) : *
      {
         this.id = param1;
         switch(this.id)
         {
            case 1:
               this.Identity("heroknight","Viegraf the Red","Haven Heroes",10);
               this.Status(1,1700,"big","red");
               this.Attack(50,"slash","","normal");
               this.Resistance(0,1,0,0);
               this.Guard(0.9,999,999,0.9,0.9,0.9,0.9);
               this.Speed(3,3,2);
               this.Ability("s_firstaid","s_shield","s_thunder","p_atk20","p_hp250","p_atk100","b_wall","p_hp500","p_pierce");
               break;
            case 2:
               this.Identity("heroqueen","Queen Etheriea","Necropolis Heroes",10);
               this.Status(1,1500,"big","red");
               this.Attack(50,"pierce","","normal");
               this.Resistance(0,0,1,0);
               this.Guard(0.9,999,999,0.9,0.9,0.9,0.9);
               this.Speed(2,4,2);
               this.Ability("s_regen","s_ice","s_heal3","p_atk20","p_atk20","p_atk100","b_altar","p_hp500","p_magic");
               break;
            case 3:
               this.Identity("herodemon","Skull Knight Warrior","Underworld Heroes",10);
               this.Status(1,1700,"big","red");
               this.Attack(70,"strike","","normal");
               this.Resistance(1,0,0,0);
               this.Guard(0.9,999,999,0.9,0.9,0.9,0.9);
               this.Speed(3,2,2);
               this.Ability("s_firstaid","s_rage","s_fire","p_atk50","p_hp250","p_atk100","b_castle","p_hp500","p_slash");
               break;
            case 10:
               this.Identity("hobbit","Little Hobbit","Haven unit",1);
               this.Status(8,80,"small","red");
               this.Attack(15,"strike","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0,0,0,0.2,0.2,0.2,0.2);
               this.Speed(1.5,2,3);
               this.Ability("p_hp10","p_atk5","p_pop2","s_heal","p_atk10","p_pop2","p_atk20","p_pop4","p_hp50");
               break;
            case 11:
               this.Identity("dwarf","Dwarf Defender","Haven unit",2);
               this.Status(4,250,"medium","red");
               this.Attack(35,"strike","","normal");
               this.Resistance(0,0,0,-1);
               this.Guard(0.4,0.6,0.6,0.4,0.4,1,0.4);
               this.Speed(1,3,3.5);
               this.Ability("p_hp50","p_atk10","p_pop2","p_hp50","p_atk20","p_pop4","p_atk20","p_hp50","b_towerarrow");
               break;
            case 12:
               this.Identity("elf","Elf Hunter","Haven unit",2);
               this.Status(6,120,"medium","red");
               this.Attack(20,"pierce","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.2,0.5,0.5,0.5,0.5,0.5,0.5);
               this.Speed(1.5,3.5,4);
               this.Ability("p_atk5","p_hp10","p_atk10","p_hp10","p_pop2","p_atk20","s_arrow","p_hp50","p_pop4");
               break;
            case 13:
               this.Identity("wizard","Elderly Wizard","Haven unit",3);
               this.Status(2,90,"medium","red");
               this.Attack(40,"magic","dark","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.2,0.5,0.5,0.5,0.5,0.5,0.5);
               this.Speed(1,5,7);
               this.Ability("p_atk5","p_hp10","p_atk10","p_hp10","p_pop1","p_hp50","s_heal2","p_atk50","b_altar");
               break;
            case 14:
               this.Identity("valkyrie","Amazon","Haven unit",4);
               this.Status(3,350,"medium","red");
               this.Attack(80,"slash","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.5,0.6,0.6,0.8,0.8,0.8,0.8);
               this.Speed(2,3,5);
               this.Ability("p_atk10","p_pop1","p_atk20","p_pop1","p_hp50","p_pop2","p_hp100","p_atk50","s_heal2");
               break;
            case 15:
               this.Identity("cavalry","Paladin","Haven unit",4);
               this.Status(2,700,"big","red");
               this.Attack(50,"pierce","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.7,0.7,0.7,0.8,0.9,0.9,0.8);
               this.Speed(3,3.5,6);
               this.Ability("p_atk10","p_pop1","p_atk10","p_hp50","p_pop2","p_atk50","s_shield","p_hp50","p_hp250");
               break;
            case 16:
               this.Identity("centaurion","Centaurion","Necropolis unit",2);
               this.Status(4,250,"big","red");
               this.Attack(40,"pierce","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.4,0.5,0.5,0.5,0.5,0.5,0.5);
               this.Speed(2,4,5);
               this.Ability("p_hp10","p_atk20","p_pop1","p_atk20","p_hp50","p_pop1","b_towerarrow","p_pop1","p_pop1");
               break;
            case 17:
               this.Identity("witch","Witch","Necropolis unit",3);
               this.Status(2,80,"medium","red");
               this.Attack(45,"magic","poison","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.2,0.5,0.5,0.5,0.5,0.5,0.5);
               this.Speed(1.6,5,7);
               this.Ability("p_atk5","p_hp10","p_atk10","p_hp10","p_pop1","p_hp50","s_thunder","p_atk50","b_altar");
               break;
            case 18:
               this.Identity("vampire","Vampire Warrior","Necropolis unit",4);
               this.Status(5,150,"medium","red");
               this.Attack(50,"strike","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.2,0.4,0.4,0.4,0.4,0.4,0.4);
               this.Speed(2.5,3.5,3.5);
               this.Ability("p_hp10","p_pop1","p_atk20","p_pop2","p_hp50","p_atk20","s_regen","p_atk50","p_hp100");
               break;
            case 19:
               this.Identity("anubis","Anubis Spawn","Necropolis unit",5);
               this.Status(4,400,"medium","red");
               this.Attack(70,"pierce","","normal");
               this.Resistance(1,0,0,0);
               this.Guard(0.5,0.5,0.8,0.8,0.8,0.8,0.8);
               this.Speed(1,3,6);
               this.Ability("p_atk10","p_pop1","p_atk20","p_pop1","p_pop2","p_atk20","s_rage","p_hp50","p_hp250");
               break;
            case 20:
               this.Identity("goblin","Goblin","Underworld unit",1);
               this.Status(10,65,"small","red");
               this.Attack(20,"pierce","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.2,0.2,0.2,0.2,0.2,0.2,0.2);
               this.Speed(2,2,3);
               this.Ability("p_hp10","p_atk20","p_pop2","p_hp10","p_atk20","p_pop2","s_rage","p_pop2","p_hp50");
               break;
            case 21:
               this.Identity("succubus","Succubus","Underworld unit",3);
               this.Status(2,95,"medium","red");
               this.Attack(60,"magic","fire","normal");
               this.Resistance(0,0,-1,0);
               this.Guard(0.2,0.5,0.5,0.5,0.5,0.5,0.5);
               this.Speed(1.8,5,7);
               this.Ability("p_atk5","p_hp10","p_atk20","p_hp10","p_pop1","p_hp50","s_fire2","p_atk50","b_altar");
               break;
            case 22:
               this.Identity("troll","Troll","Underworld unit",4);
               this.Status(2,410,"medium","red");
               this.Attack(60,"strike","","normal");
               this.Resistance(0,0,0,-1);
               this.Guard(0.6,0.8,0.8,0.6,0.6,0.6,0.6);
               this.Speed(1.5,3,4);
               this.Ability("p_hp10","p_pop1","p_atk20","p_pop1","p_hp100","p_atk50","b_wall","p_pop2","p_hp100");
               break;
            case 23:
               this.Identity("gorila","Gorilla","Underworld unit",4);
               this.Status(2,400,"big","red");
               this.Attack(50,"strike","","normal");
               this.Resistance(0,0,-1,0);
               this.Guard(0.6,0.8,0.8,0.6,0.6,0.6,0.6);
               this.Speed(2,3,5);
               this.Ability("p_hp50","p_pop1","p_atk20","p_pop1","p_hp50","p_atk50","b_towerfire","p_pop1","p_hp100");
               break;
            case 24:
               this.Identity("beastrider","Hell Raider","Underworld unit",4);
               this.Status(2,700,"big","red");
               this.Attack(50,"magic","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.6,0.5,0.8,0.8,0.8,0.8,0.8);
               this.Speed(2.5,3.5,6);
               this.Ability("p_hp50","p_pop2","p_atk50","p_pop1","p_hp100","p_atk50","b_wall","p_hp100","s_poison");
               break;
            case 25:
               this.Identity("dwarfenginer","Dwarf Engineer","Underworld unit",1);
               this.Status(6,50,"small","red");
               this.Attack(30,"pierce","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(0.2,0.2,0.2,0.2,0.2,0.2,0.2);
               this.Speed(1.2,3,3);
               this.Ability("p_atk5","p_atk10","p_pop2","p_hp50","p_atk10","p_pop4","p_atk20","p_pop4","p_hp50");
               break;
            case 26:
               this.Identity("bomber","Bomber","Underworld unit",1);
               this.Status(4,1,"small","red");
               this.Attack(30,"strike","","normal");
               this.Resistance(0,0,0,0);
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(2.5,2,5);
               this.Ability("p_atk10","p_atk20","p_pop2","p_atk10","p_atk20","p_pop2","p_atk10","p_atk20","p_pop2");
               break;
            case 27:
               this.Identity("taurus","Taurus Oxen","Haven unit",2);
               this.Status(6,350,"medium","red");
               this.Attack(35,"strike","","normal");
               this.Resistance(0,0,0,-1);
               this.Guard(0.3,0.6,0.6,0.6,0.6,0.6,0.6);
               this.Speed(1,3,4);
               this.Ability("p_hp50","p_atk20","p_pop2","p_atk10","p_atk50","p_pop2","s_rage","p_pop2","p_hp50");
               break;
            case 28:
               this.Identity("tank","Tank","Haven unit",2);
               this.Status(1,500,"medium","red");
               this.Attack(60,"strike","","normal");
               this.Resistance(0,0,0,-1);
               this.Guard(0.4,0.6,0.6,1,1,1,1);
               this.Speed(0.8,6,8);
               this.Ability("p_atk10","p_atk20","p_hp100","p_pop1","p_atk50","p_hp100","p_atk20","p_pop1","p_hp100");
               break;
            case 50:
               this.Identity("lamia","Lamia","Necropolis unit",6);
               this.Status(1,3200,"huge","purple",true,true);
               this.Attack(270,"pierce","","normal");
               this.Resistance(-1,0,0,0);
               this.Guard(0.8,1,999,0.8,0.9,0.9,0.9);
               this.Speed(1.4,5,15);
               this.Ability("p_atk20","p_hp250","p_atk50","p_hp250","p_pop1","p_atk50","s_heal3","s_thunder","s_tornado");
               break;
            case 51:
               this.Identity("golem","Golem","Necropolis unit",7);
               this.Status(1,6000,"huge","black",false,true);
               this.Attack(300,"strike","","normal");
               this.Resistance(0,0,1,-1);
               this.Guard(1,1,999,1,1,1,1);
               this.Speed(0,4,20);
               this.Ability("p_hp50","p_atk20","p_hp250","p_hp100","p_atk50","p_pop1","s_shield","s_meteor","b_wall");
               break;
            case 52:
               this.Identity("lich","Death","Necropolis unit",8);
               this.Status(1,6600,"huge","purple",false,true);
               this.Attack(350,"slash","","normal");
               this.Resistance(-1,0,0,0);
               this.Guard(1,1,999,1,1,1,1);
               this.Speed(2,7,30);
               this.Ability("p_hp50","p_atk20","p_hp100","p_atk20","p_hp100","p_atk50","s_tornado","s_meteor","s_meteor2");
               break;
            case 53:
               this.Identity("tiger","White Tiger","Underworld unit",7);
               this.Status(1,7200,"huge","red",false,true);
               this.Attack(220,"strike","","normal");
               this.Resistance(0,-1,0,0);
               this.Guard(1,1,999,1,1,1,1);
               this.Speed(5,6,30);
               this.Ability("p_atk20","p_atk50","p_hp500","p_atk20","p_atk50","p_atk100","s_rage","s_ice","p_hp500");
               break;
            case 54:
               this.Identity("phoenix","Legendary Phoenix","Underworld unit",7);
               this.Status(1,7500,"huge","red",false,true);
               this.Attack(280,"pierce","fire","normal");
               this.Resistance(0,0,0,-1);
               this.Guard(1,1,1,1,1,1,1);
               this.Speed(2,8,40);
               this.Ability("p_atk20","p_atk50","s_heal4","p_atk50","p_hp500","p_hp500","s_fire","s_fire2","s_fire3");
               break;
            case 55:
               this.Identity("angel","Divine Angel","Haven unit",7);
               this.Status(1,8000,"huge","red",false,true);
               this.Attack(350,"slash","","normal");
               this.Resistance(0,0,0,2);
               this.Guard(1,1,1,1,1,1,1);
               this.Speed(1,7,60);
               this.Ability("p_atk20","p_atk50","p_atk100","p_hp500","p_hp500","s_heal5","s_tornado","s_ice2","s_meteor2");
               break;
            case 56:
               this.Identity("gaia","Iron Fortress","Haven titan",9);
               this.Status(1,13000,"huge","black",false,true);
               this.Attack(300,"pierce","","normal");
               this.Resistance(-1,-1,2,-1);
               this.Guard(1,1,1,1,1,1,1);
               this.Speed(2,7,80);
               this.Ability("p_atk50","p_atk100","p_hp500","p_hp500","p_hp500","b_towerarrow","b_towerfire","b_towerice","b_towerthunder");
               break;
            case 57:
               this.Identity("diablos","Earth Dragon","Necropolis titan",9);
               this.Status(1,12000,"huge","red",false,true);
               this.Attack(400,"strike","","normal");
               this.Resistance(0,0,0,-1);
               this.Guard(1,1,1,1,1,1,1);
               this.Speed(0,7,80);
               this.Ability("p_atk50","p_atk50","p_atk50","p_hp500","p_hp500","p_hp500","s_shield","s_thunder","s_heal3");
               break;
            case 58:
               this.Identity("dragon","Black Dragon","Necropolis titan",9);
               this.Status(1,10500,"huge","red",false,true);
               this.Attack(400,"strike","","normal");
               this.Resistance(-1,0,0,0);
               this.Guard(1,1,1,1,1,1,1);
               this.Speed(1.2,7,80);
               this.Ability("p_atk50","p_atk50","p_atk100","p_hp500","p_hp500","p_hp500","s_rage","s_fire2","s_meteor");
               break;
            case 59:
               this.Identity("devil","Inferno","Underworld titan",9);
               this.Status(1,8999,"huge","red",false,true);
               this.Attack(366,"slash","","normal");
               this.Resistance(0,-1,0,0);
               this.Guard(1,1,999,1,1,1,1);
               this.Speed(1.5,8,90);
               this.Ability("p_atk50","p_atk100","p_hp500","p_atk50","p_atk100","p_hp500","s_rage","s_fire3","b_towerfire");
               break;
            case 60:
               this.Identity("baal","Lord Of Hell","Underworld titan",9);
               this.Status(1,18499,"huge","red",false,true);
               this.Attack(549,"slash","","normal");
               this.Resistance(-1,-1,-1,-1);
               this.Guard(1,1,999,1,1,1,1);
               this.Speed(1,10,120);
               this.Ability("p_atk50","p_atk100","p_hp500","p_atk50","p_atk100","p_hp500","p_atk50","p_atk100","p_hp500");
               break;
            case 80:
               this.Identity("towerarrow","Tower of Arrow","Building",10);
               this.Status(1,2000,"huge","",false,false);
               this.Attack(50,"pierce","","normal");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,1,0);
               break;
            case 81:
               this.Identity("towerfire","Tower of Fire","Building",10);
               this.Status(1,3000,"huge","",false,false);
               this.Attack(150,"strike","","fire");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,3,0);
               break;
            case 82:
               this.Identity("towerice","Tower of Ice","Building",10);
               this.Status(1,3000,"huge","",false,false);
               this.Attack(200,"strike","","ice");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,3,0);
               break;
            case 83:
               this.Identity("towerthunder","Tower of Thunder","Building",10);
               this.Status(1,3000,"huge","",false,false);
               this.Attack(200,"strike","","thunder");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,3,0);
               break;
            case 84:
               this.Identity("wall","Defensive Wall","Building",10);
               this.Status(1,6000,"huge","",false,false);
               this.Attack(0,"","","normal");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,5,0);
               break;
            case 85:
               this.Identity("altar","Healing Altar","Building",10);
               this.Status(1,2000,"huge","red",false,false);
               this.Attack(0,"","","support");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,4,0);
               break;
            case 86:
               this.Identity("portal","Portal","Building",10);
               this.Status(1,4000,"huge","",false,false);
               this.Attack(0,"","","normal");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,4,0);
               break;
            case 87:
               this.Identity("castle","Castle","Building",10);
               this.Status(1,9000,"huge","",false,false);
               this.Attack(0,"","","support");
               this.Guard(999,999,999,999,999,999,999);
               this.Speed(0,2,0);
               break;
            default:
               this.Identity();
               this.Status();
               this.Resistance();
               this.Guard();
               this.Speed();
               this.Ability();
         }
      }
      
      public function initNameID(param1:String = "") : Boolean
      {
         var _loc2_:int = 0;
         _loc2_ = 1;
         while(_loc2_ <= 100)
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

