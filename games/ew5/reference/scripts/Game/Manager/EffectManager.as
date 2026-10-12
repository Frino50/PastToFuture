package Game.Manager
{
   import flash.events.Event;
   
   public class EffectManager
   {
      
      private var mGF:* = null;
      
      private var shake_y:Number = 0;
      
      private var shake_fric:Number = 0.98;
      
      public function EffectManager(param1:*)
      {
         super();
         this.mGF = param1;
         this.mGF.contSCROLLS.addEventListener(Event.ENTER_FRAME,this.shakeHandle,false,0,true);
      }
      
      public function clear() : *
      {
         this.mGF.destroyObjectInContainer(this.mGF.contBLOODSPLAT);
         this.mGF.destroyObjectInContainer(this.mGF.contEFFECT);
         this.mGF.destroyObjectInContainer(this.mGF.contINFO);
      }
      
      public function shakeGroundEffect(param1:int = 20) : *
      {
         this.shake_y = param1;
      }
      
      private function shakeHandle(param1:Event) : void
      {
         if(this.shake_y != 0)
         {
            this.shake_y = this.shake_y * 0.9 * -1;
            this.mGF.contSCROLLS.y = this.shake_y;
            if(this.shake_y < 1 && this.shake_y > -1)
            {
               this.shake_y = 0;
            }
         }
      }
      
      public function playTransition() : *
      {
      }
      
      public function setBloodTrail(param1:int = 0, param2:int = 0, param3:int = 2, param4:Number = 1) : *
      {
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            return;
         }
      }
      
      public function setSmoke(param1:int = 0, param2:int = 0) : *
      {
      }
      
      public function setBurn(param1:int = 0, param2:int = 0, param3:int = 2) : *
      {
      }
      
      public function setElectricShock(param1:int = 0, param2:int = 0, param3:int = 0) : *
      {
      }
      
      public function bloodSpurt(param1:String = "red", param2:int = 0, param3:int = 0, param4:int = 1, param5:* = null) : *
      {
         var _loc6_:* = undefined;
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            return;
         }
         if(param1 == "red")
         {
            _loc6_ = new blood_spurt_mc();
         }
         else if(param1 == "purple")
         {
            _loc6_ = new blood_spurt_purple_mc();
         }
         else
         {
            if(param1 != "black")
            {
               return;
            }
            _loc6_ = new blood_spurt_black_mc();
         }
         _loc6_.init(this.mGF,param2,param3,param4,param5);
      }
      
      public function bloodSpurt2(param1:String = "red", param2:int = 0, param3:int = 0, param4:int = 1, param5:* = null) : *
      {
         var _loc6_:* = undefined;
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            return;
         }
         if(param1 == "red")
         {
            _loc6_ = new blood_spurt2_mc();
         }
         else if(param1 == "purple")
         {
            _loc6_ = new blood_spurt2_purple_mc();
         }
         else
         {
            if(param1 != "black")
            {
               return;
            }
            _loc6_ = new blood_spurt2_black_mc();
         }
         _loc6_.init(this.mGF,param2,param3,param4,param5);
      }
      
      public function bloodSplat(param1:String = "red", param2:int = 0, param3:int = 0) : *
      {
         var _loc4_:* = undefined;
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            return;
         }
         if(param1 == "red")
         {
            _loc4_ = new blood_splat_mc();
         }
         else if(param1 == "purple")
         {
            _loc4_ = new blood_splat_purple_mc();
         }
         else
         {
            if(param1 != "black")
            {
               return;
            }
            _loc4_ = new blood_splat_black_mc();
         }
         _loc4_.init(this.mGF,param2,param3);
      }
      
      public function bloodExplode(param1:String = "red", param2:int = 0, param3:int = 0) : *
      {
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            return;
         }
         var _loc4_:* = new blood_explode_mc();
         _loc4_.init(this.mGF,param2,param3,1);
      }
      
      public function spawnEffect(param1:int = 0, param2:int = 0, param3:Number = 1) : *
      {
         var _loc4_:* = new sf_spawn_mc();
         _loc4_.init(this.mGF,param1,param2,param3);
      }
      
      public function slashEffect(param1:int = 0, param2:int = 0, param3:Number = 1, param4:int = 1) : *
      {
         var _loc5_:* = new hit_slash_mc();
         _loc5_.init(this.mGF,param1,param2,param3 + Math.random() * 0.2);
         _loc5_.rotation = -20 + Math.random() * 40;
         _loc5_.scaleX *= param4;
      }
      
      public function fatalEffect(param1:int = 0, param2:int = 0, param3:Number = 1, param4:int = 1) : *
      {
         var _loc5_:* = new hit_fatal_mc();
         _loc5_.init(this.mGF,param1,param2,param3 + Math.random() * 0.2);
         _loc5_.rotation = -20 + Math.random() * 40;
         _loc5_.scaleX *= param4;
      }
      
      public function pierceEffect(param1:int = 0, param2:int = 0, param3:Number = 1, param4:int = 1) : *
      {
         var _loc5_:* = new hit_pierce_mc();
         _loc5_.init(this.mGF,param1,param2,param3 + Math.random() * 0.2);
         _loc5_.rotation = -20 + Math.random() * 40;
         _loc5_.scaleX *= param4;
      }
      
      public function crushEffect(param1:int = 0, param2:int = 0, param3:Number = 1, param4:int = 1) : *
      {
         var _loc5_:* = new hit_crush_mc();
         _loc5_.init(this.mGF,param1,param2,param3 + Math.random() * 0.2);
         _loc5_.rotation = -20 + Math.random() * 40;
         _loc5_.scaleX *= param4;
      }
      
      public function strikeEffect(param1:int = 0, param2:int = 0, param3:Number = 1, param4:int = 1) : *
      {
         var _loc5_:* = new hit_strike_mc();
         _loc5_.init(this.mGF,param1,param2,param3 + Math.random() * 0.2);
         _loc5_.rotation = -20 + Math.random() * 40;
         _loc5_.scaleX *= param4;
      }
      
      public function impactEffect(param1:int = 0, param2:int = 0, param3:Number = 1, param4:int = 1) : *
      {
         var _loc5_:* = new hit_impact_mc();
         _loc5_.init(this.mGF,param1,param2,param3 - 0.4 + Math.random() * 0.8);
         _loc5_.rotation = -20 + Math.random() * 40;
         _loc5_.scaleX *= param4;
      }
      
      public function bodyBreakPart(param1:String = "", param2:int = 0, param3:int = 0) : *
      {
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            return;
         }
         var _loc4_:* = null;
         var _loc5_:* = null;
         var _loc6_:* = null;
         switch(param1)
         {
            case "anubis":
               _loc4_ = new anubis_part0();
               _loc5_ = new anubis_part1();
               _loc6_ = new anubis_part2();
               break;
            case "elf":
               _loc4_ = new archer_part0();
               _loc5_ = new archer_part1();
               _loc6_ = new archer_part2();
               break;
            case "hobbit":
               _loc4_ = new hobbit_part0();
               _loc5_ = new hobbit_part1();
               _loc6_ = new hobbit_part2();
               break;
            case "dwarf":
               _loc4_ = new dwarf_part0();
               _loc5_ = new dwarf_part1();
               _loc6_ = new dwarf_part2();
               break;
            case "vampire":
               _loc4_ = new vampire_part0();
               _loc5_ = new vampire_part1();
               _loc6_ = new vampire_part2();
               break;
            case "imp":
               _loc4_ = new imp_part0();
               _loc5_ = new imp_part1();
               _loc6_ = new imp_part2();
               break;
            case "valkyrie":
               _loc4_ = new valkyrie_part0();
               _loc5_ = new valkyrie_part1();
               _loc6_ = new valkyrie_part2();
               break;
            case "cavalry":
               _loc4_ = new cavalry_part0();
               _loc5_ = new cavalry_part1();
               _loc6_ = new cavalry_part2();
               break;
            case "centaurion":
               _loc4_ = new centaur_part0();
               _loc5_ = new centaur_part1();
               _loc6_ = new centaur_part2();
               break;
            case "dwarfenginer":
               _loc4_ = new dwarfenginer_part0();
               _loc5_ = new dwarfenginer_part1();
               _loc6_ = new dwarfenginer_part2();
               break;
            case "goblin":
               _loc4_ = new goblin_part0();
               _loc5_ = new goblin_part1();
               _loc6_ = new goblin_part2();
               break;
            case "succubus":
               _loc4_ = new succubus_part0();
               _loc5_ = new succubus_part1();
               _loc6_ = new succubus_part2();
               break;
            case "tank":
               _loc4_ = new tank_part0();
               _loc5_ = new tank_part1();
               _loc6_ = new tank_part2();
               break;
            case "taurus":
               _loc4_ = new taurus_part0();
               _loc5_ = new taurus_part1();
               _loc6_ = new taurus_part2();
               break;
            case "witch":
               _loc4_ = new witch_part0();
               _loc5_ = new witch_part1();
               _loc6_ = new witch_part2();
               break;
            case "wizard":
               _loc4_ = new wizard_part0();
               _loc5_ = new wizard_part1();
               _loc6_ = new wizard_part2();
         }
         if(_loc4_)
         {
            _loc4_.init(this.mGF,param2,param3);
         }
         if(_loc5_)
         {
            _loc5_.init(this.mGF,param2,param3);
         }
         if(_loc6_)
         {
            _loc6_.init(this.mGF,param2,param3);
         }
      }
   }
}

