package Game.System.GameObject.Character
{
   import Game.System.StatDef.*;
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class ZBuildPortal extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public var UNIT_SPAWN_NAME:String = "hobbit";
      
      public var UNIT_LEVEL:int = 1;
      
      private var GROUP:int = 77;
      
      private var MOVE_TO:int = 100;
      
      private var MAX_UNIT:int = 10;
      
      public function ZBuildPortal()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
         trace("DESTROY PORTAL!!");
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         if(getAlignment() == "ally")
         {
            this.GROUP = 77;
            this.MOVE_TO = 3600;
         }
         else
         {
            this.GROUP = 66;
            this.MOVE_TO = 0;
         }
      }
      
      private function getTotalSpawn() : int
      {
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         var _loc1_:int = 0;
         var _loc2_:int = int(mGF.contUNIT.numChildren);
         _loc4_ = 0;
         while(_loc4_ < _loc2_)
         {
            _loc3_ = mGF.contUNIT.getChildAt(_loc4_);
            if(clip != _loc3_)
            {
               if(Boolean(_loc3_.isTypeAs("unit")) && _loc3_.getAlignment() == getAlignment())
               {
                  if(_loc3_.getGroup() == this.GROUP)
                  {
                     _loc1_++;
                  }
               }
            }
            _loc4_++;
         }
         return _loc1_;
      }
      
      private function spamUnit() : *
      {
         var _loc2_:int = 0;
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         var _loc1_:int = this.getTotalSpawn();
         if(_loc1_ < this.MAX_UNIT)
         {
            bSys.charMgr.createEnemyUnitWave(this.UNIT_SPAWN_NAME,this.UNIT_LEVEL,this.x - 50 + Math.random() * 100,0,this.GROUP);
         }
         if(_loc1_ >= this.MAX_UNIT * 0.5)
         {
            _loc2_ = 0;
            _loc4_ = mGF.contUNIT.numChildren;
            _loc2_ = 0;
            while(_loc2_ < _loc4_)
            {
               _loc3_ = mGF.contUNIT.getChildAt(_loc2_);
               _loc3_.commandMove("enemy",this.GROUP,100);
               _loc2_++;
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 8)
            {
               this.spamUnit();
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

