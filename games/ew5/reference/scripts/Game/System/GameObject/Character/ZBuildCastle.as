package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class ZBuildCastle extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      internal var GROUP:int = 82;
      
      internal var MAX_UNIT:int = 10;
      
      internal var spamCounter:int = 120;
      
      public function ZBuildCastle()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
         trace("DESTROY WALL !!");
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      public function getTotalSpawn() : int
      {
         var _loc2_:* = undefined;
         var _loc1_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:* = mGF.contUNIT.numChildren;
         _loc3_ = 0;
         while(_loc3_ < _loc4_)
         {
            _loc2_ = mGF.contUNIT.getChildAt(_loc3_);
            if(Boolean(_loc2_.isAlignmentAs(getAlignment())) && _loc2_.getGroup() == this.GROUP)
            {
               _loc1_++;
            }
            _loc3_++;
         }
         return _loc1_;
      }
      
      private function spamUnit() : *
      {
         var _loc1_:* = undefined;
         this.spamCounter = Math.max(this.spamCounter - 1,0);
         if(this.spamCounter <= 0)
         {
            this.spamCounter = 24 * (4 + Math.random() * 4);
            if(this.getTotalSpawn() < this.MAX_UNIT)
            {
               if(getAlignment() == "ally")
               {
                  _loc1_ = bSys.charMgr.createUnitObject("ally","hobbit",this.x - 50 + Math.random() * 100,"unit");
                  _loc1_.setEffect("spawn");
                  _loc1_.setGroup(this.GROUP);
                  _loc1_.commandMove("ally",this.GROUP,this.x + (100 + Math.random() * 100));
               }
               else
               {
                  _loc1_ = bSys.charMgr.createUnitObject("enemy","goblin",this.x - 50 + Math.random() * 100,"unit");
                  _loc1_.setEffect("spawn");
                  _loc1_.setGroup(this.GROUP);
                  _loc1_.commandMove("enemy",this.GROUP,this.x - (100 + Math.random() * 100));
               }
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 40)
            {
               if(setHitRegen(50))
               {
                  trace("CASTLEX REGEN !!!");
               }
            }
            this.spamUnit();
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

