package Game.System.GameObject
{
   import Game.System.StatDef.*;
   
   public class SpellMgr
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      public function SpellMgr(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
      }
      
      public function destroy() : *
      {
         this.mGF.destroyObjectInContainer(this.mGF.contEFFECT);
         this.bSys = null;
         this.mGF = null;
      }
      
      public function init() : *
      {
      }
      
      public function summonSpell(param1:String = "", param2:int = 0) : Boolean
      {
         var _loc3_:Boolean = false;
         switch(param1)
         {
            case "s_firstaid":
               this.createFirstAid(param2);
               _loc3_ = true;
               break;
            case "s_heal":
               this.createHeal(param2);
               _loc3_ = true;
               break;
            case "s_heal2":
               this.createHeal2(param2);
               _loc3_ = true;
               break;
            case "s_heal3":
               this.createHeal3(param2);
               _loc3_ = true;
               break;
            case "s_heal4":
               this.createHeal4(param2);
               _loc3_ = true;
               break;
            case "s_heal5":
               this.createHeal5(param2);
               _loc3_ = true;
               break;
            case "s_rage":
               this.createRage(param2);
               _loc3_ = true;
               break;
            case "s_shield":
               this.createShield(param2);
               _loc3_ = true;
               break;
            case "s_regen":
               this.createRegen(param2);
               _loc3_ = true;
               break;
            case "s_arrow":
               this.createRainOfArrow(param2);
               _loc3_ = true;
               break;
            case "s_fire":
               this.createFire(param2);
               _loc3_ = true;
               break;
            case "s_fire2":
               this.createFire2(param2);
               _loc3_ = true;
               break;
            case "s_fire3":
               this.createFire3(param2);
               _loc3_ = true;
               break;
            case "s_ice":
               this.createIce(param2);
               _loc3_ = true;
               break;
            case "s_ice2":
               this.createIce2(param2);
               _loc3_ = true;
               break;
            case "s_thunder":
               this.createThunder(param2);
               _loc3_ = true;
               break;
            case "s_tornado":
               this.createTornado(param2);
               _loc3_ = true;
               break;
            case "s_poison":
               this.createPoison(param2);
               _loc3_ = true;
               break;
            case "s_meteor":
               this.createMeteorShower(param2);
               _loc3_ = true;
               break;
            case "s_meteor2":
               this.createMeteorShower2(param2);
               _loc3_ = true;
               break;
            case "b_towerarrow":
               this.createTowerArrow(param2);
               _loc3_ = true;
               break;
            case "b_towerfire":
               this.createTowerFire(param2);
               _loc3_ = true;
               break;
            case "b_towerice":
               this.createTowerIce(param2);
               _loc3_ = true;
               break;
            case "b_towerthunder":
               this.createTowerThunder(param2);
               _loc3_ = true;
               break;
            case "b_altar":
               this.createAltar(param2);
               _loc3_ = true;
               break;
            case "b_wall":
               this.createWall(param2);
               _loc3_ = true;
               break;
            case "b_castle":
               this.createCastle(param2);
               _loc3_ = true;
         }
         return _loc3_;
      }
      
      private function createRainOfArrow(param1:int = 0) : *
      {
         var _loc2_:int = 0;
         _loc2_ = 0;
         while(_loc2_ <= 50)
         {
            this.createArrow(param1 - 50 + Math.random() * 100);
            _loc2_++;
         }
      }
      
      private function createArrow(param1:int = 0) : *
      {
         var _loc2_:* = new spell_arrow_mc();
         _loc2_.init(this.mGF,this.bSys,param1);
      }
      
      private function createFire(param1:int = 0, param2:int = 0) : *
      {
         var _loc3_:* = new spell_fire_mc();
         _loc3_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY(),1,param2);
      }
      
      private function createFire2(param1:int = 0) : *
      {
         this.createFire(param1 - 100,20);
         this.createFire(param1);
         this.createFire(param1 + 100,40);
      }
      
      private function createFire3(param1:int = 0) : *
      {
         this.createFire(param1 - 200,60);
         this.createFire(param1 - 100,20);
         this.createFire(param1);
         this.createFire(param1 + 100,40);
         this.createFire(param1 + 200,80);
      }
      
      private function createIce(param1:int = 0) : *
      {
         var _loc2_:* = new spell_ice_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createIce2(param1:int = 0) : *
      {
         var _loc2_:* = new spell_ice_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY(),2);
      }
      
      private function createThunder(param1:int = 0) : *
      {
         var _loc2_:* = new spell_thunder_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createPoison(param1:int = 0) : *
      {
         var _loc2_:* = new spell_poison_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createTornado(param1:int = 0) : *
      {
         var _loc2_:* = new spell_tornado_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createMeteor(param1:int = 0, param2:int = 0) : *
      {
         var _loc3_:* = new spell_meteor_mc();
         _loc3_.init(this.mGF,this.bSys,param1,1,param2);
      }
      
      private function createMeteorShower(param1:int = 0) : *
      {
         this.createMeteor(param1 - 50 + Math.random() * 100,0);
         this.createMeteor(param1 - 50 + Math.random() * 100,20);
         this.createMeteor(param1 - 50 + Math.random() * 100,40);
      }
      
      private function createMeteorShower2(param1:int = 0) : *
      {
         this.createMeteor(param1 - 50 + Math.random() * 100,0);
         this.createMeteor(param1 - 50 + Math.random() * 100,20);
         this.createMeteor(param1 - 50 + Math.random() * 100,40);
         this.createMeteor(param1 - 50 + Math.random() * 100,60);
         this.createMeteor(param1 - 50 + Math.random() * 100,80);
         this.createMeteor(param1 - 50 + Math.random() * 100,100);
      }
      
      private function createFirstAid(param1:int = 0) : *
      {
         var _loc2_:* = new spell_firstaid_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createHeal(param1:int = 0) : *
      {
         var _loc2_:* = new spell_heal_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
         _loc2_.setPower(100);
      }
      
      private function createHeal2(param1:int = 0) : *
      {
         var _loc2_:* = new spell_heal_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
         _loc2_.setPower(320);
      }
      
      private function createHeal3(param1:int = 0) : *
      {
         var _loc2_:* = new spell_heal_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
         _loc2_.setPower(750);
      }
      
      private function createHeal4(param1:int = 0) : *
      {
         var _loc2_:* = new spell_heal_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
         _loc2_.setPower(1600);
      }
      
      private function createHeal5(param1:int = 0) : *
      {
         var _loc2_:* = new spell_heal_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
         _loc2_.setPower(3500);
      }
      
      private function createRegen(param1:int = 0) : *
      {
         var _loc2_:* = new spell_regen_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createRage(param1:int = 0) : *
      {
         var _loc2_:* = new spell_rage_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createShield(param1:int = 0) : *
      {
         var _loc2_:* = new spell_shield_mc();
         _loc2_.init(this.mGF,param1,this.bSys.bgMgr.getFloorY());
      }
      
      private function createTowerArrow(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","towerarrow",param1,"object");
      }
      
      private function createTowerFire(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","towerfire",param1,"object");
      }
      
      private function createTowerIce(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","towerice",param1,"object");
      }
      
      private function createTowerThunder(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","towerthunder",param1,"object");
      }
      
      private function createAltar(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","altar",param1,"object");
      }
      
      private function createWall(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","wall",param1,"object");
      }
      
      private function createCastle(param1:int = 0) : *
      {
         this.bSys.charMgr.createUnitObject("ally","castle",param1,"object");
      }
      
      public function update() : *
      {
      }
   }
}

